//! The [`Library`] handle: the session connection, writes, outbox, raw SQL.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, Transaction, params, params_from_iter};

use crate::error::{Error, Result};
use crate::model::{
    AlbumFingerprint, AlbumRecord, ArtistRecord, LibraryRecord, PlaylistRecord, SONG_COLUMNS,
    SongFlags, SongRecord, SongRow,
};

/// The schema applied to a fresh session database.
const SCHEMA: &str = include_str!("../schema.sql");

/// Kinds of pending server writes kept in the outbox.
pub mod outbox_kind {
    /// A scrobble (play report).
    pub const SCROBBLE: &str = "scrobble";
    /// A star or unstar.
    pub const STAR: &str = "star";
    /// A rating change.
    pub const RATING: &str = "rating";
}

/// A pending server write.
#[derive(Debug, Clone, PartialEq)]
pub struct OutboxEntry {
    /// Row id, pass to [`Library::outbox_ack`].
    pub id: i64,
    /// Kind, see [`outbox_kind`].
    pub kind: String,
    /// JSON payload owned by the caller.
    pub payload: serde_json::Value,
    /// Song (or other item) the write concerns.
    pub subject_id: Option<String>,
    /// When it was queued (ISO-8601 UTC).
    pub created_at: String,
    /// Failed delivery attempts so far.
    pub attempts: i64,
}

/// The session copy of the Navidrome library.
///
/// `Library` is `Send + Sync`. It holds one in-memory SQLite connection behind
/// a mutex; reads and writes share it, so there is no pool and no file.
pub struct Library {
    conn: Mutex<Connection>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn configure(conn: &Connection) -> Result<()> {
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "temp_store", "MEMORY")?;
    Ok(())
}

impl Library {
    /// Opens a fresh in-memory database and applies the schema.
    pub fn session() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        configure(&conn)?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Runs `f` on the session connection.
    pub(crate) fn read<T>(&self, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        f(&lock(&self.conn))
    }

    /// Runs `f` on the session connection.
    pub(crate) fn write<T>(&self, f: impl FnOnce(&mut Connection) -> Result<T>) -> Result<T> {
        f(&mut lock(&self.conn))
    }

    /// Runs `f` in one write transaction (committed when `f` returns `Ok`).
    pub fn transaction<T>(&self, f: impl FnOnce(&Transaction<'_>) -> Result<T>) -> Result<T> {
        self.write(|conn| {
            let tx = conn.transaction()?;
            let out = f(&tx)?;
            tx.commit()?;
            Ok(out)
        })
    }

    /// Deletes every catalog row, leaving the schema in place.
    pub fn clear(&self) -> Result<()> {
        self.transaction(|tx| {
            // Children before parents, then the engine's own state.
            for table in [
                "playlist_songs",
                "playlists",
                "song_tags",
                "songs",
                "albums",
                "artists",
                "libraries",
                "sync_state",
                "outbox",
            ] {
                tx.execute(&format!("DELETE FROM {table}"), [])?;
            }
            Ok(())
        })
    }

    /// Current time as ISO-8601 UTC, from SQLite's clock.
    pub fn now(&self) -> Result<String> {
        self.read(|c| {
            Ok(
                c.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')", [], |r| {
                    r.get(0)
                })?,
            )
        })
    }

    // ---- sync_state ------------------------------------------------------

    /// Reads a `sync_state` value.
    pub fn state_get(&self, key: &str) -> Result<Option<String>> {
        self.read(|c| {
            Ok(
                c.query_row("SELECT value FROM sync_state WHERE key = ?1", [key], |r| {
                    r.get(0)
                })
                .optional()?,
            )
        })
    }

    /// Writes a `sync_state` value.
    pub fn state_set(&self, key: &str, value: &str) -> Result<()> {
        self.write(|c| {
            c.execute(
                "INSERT INTO sync_state (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                [key, value],
            )?;
            Ok(())
        })
    }

    /// Writes a `sync_state` timestamp `seconds` from now.
    pub fn state_set_after(&self, key: &str, seconds: i64) -> Result<()> {
        self.write(|c| {
            c.execute(
                "INSERT INTO sync_state (key, value)
                 VALUES (?1, strftime('%Y-%m-%dT%H:%M:%SZ', 'now', ?2))
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, format!("{seconds:+} seconds")],
            )?;
            Ok(())
        })
    }

    /// Removes a `sync_state` value.
    pub fn state_delete(&self, key: &str) -> Result<()> {
        self.write(|c| {
            c.execute("DELETE FROM sync_state WHERE key = ?1", [key])?;
            Ok(())
        })
    }

    // ---- upserts used by sync --------------------------------------------

    /// Replaces the set of libraries.
    pub fn upsert_libraries(&self, libraries: &[LibraryRecord]) -> Result<()> {
        self.transaction(|tx| {
            for l in libraries {
                tx.execute(
                    "INSERT INTO libraries (id, name, path) VALUES (?1, ?2, ?3)
                     ON CONFLICT(id) DO UPDATE SET name = excluded.name, path = excluded.path",
                    params![l.id, l.name, l.path],
                )?;
            }
            Ok(())
        })
    }

    /// Inserts or updates artists (name, rating and cover from the source).
    pub fn upsert_artists(&self, artists: &[ArtistRecord]) -> Result<()> {
        self.transaction(|tx| {
            let mut st = tx.prepare_cached(
                "INSERT INTO artists (id, name, sort_name, cover_art, rating, loved, mbz_artist_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET name = excluded.name,
                   sort_name = excluded.sort_name, cover_art = excluded.cover_art,
                   rating = excluded.rating, loved = excluded.loved,
                   mbz_artist_id = excluded.mbz_artist_id",
            )?;
            for a in artists {
                st.execute(params![
                    a.id,
                    a.name,
                    a.sort_name,
                    a.cover_art,
                    a.rating,
                    a.loved,
                    a.mbz_artist_id
                ])?;
            }
            Ok(())
        })
    }

    /// Inserts or updates albums, and creates artist rows for album artists
    /// that are not known yet.
    pub fn upsert_albums(&self, albums: &[AlbumRecord]) -> Result<()> {
        self.transaction(|tx| {
            let mut st = tx.prepare_cached(
                "INSERT INTO albums (id, library_id, name, sort_name, artist, artist_id, year,
                   date, genre, compilation, song_count, duration, size, cover_art, created_at,
                   updated_at, play_count, last_played, rating, loved, mbz_album_id)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21)
                 ON CONFLICT(id) DO UPDATE SET library_id = excluded.library_id,
                   name = excluded.name, sort_name = excluded.sort_name,
                   artist = excluded.artist, artist_id = excluded.artist_id,
                   year = excluded.year, date = excluded.date, genre = excluded.genre,
                   compilation = excluded.compilation, song_count = excluded.song_count,
                   duration = excluded.duration, size = excluded.size,
                   cover_art = excluded.cover_art, created_at = excluded.created_at,
                   updated_at = excluded.updated_at, play_count = excluded.play_count,
                   last_played = excluded.last_played, rating = excluded.rating,
                   loved = excluded.loved, mbz_album_id = excluded.mbz_album_id",
            )?;
            for a in albums {
                st.execute(params![
                    a.id,
                    a.library_id,
                    a.name,
                    a.sort_name,
                    a.artist,
                    a.artist_id,
                    a.year,
                    a.date,
                    a.genre,
                    a.compilation,
                    a.song_count,
                    a.duration,
                    a.size,
                    a.cover_art,
                    a.created_at,
                    a.updated_at,
                    a.play_count,
                    a.last_played,
                    a.rating,
                    a.loved,
                    a.mbz_album_id
                ])?;
                ensure_artist(tx, a.artist_id.as_deref(), a.artist.as_deref())?;
            }
            Ok(())
        })
    }

    /// Inserts or updates songs and their tags. Ratings, stars and play
    /// counts with a pending outbox write are kept (the server has not seen
    /// them yet). Albums and artists that are missing locally are created
    /// from the song fields.
    pub fn upsert_songs(&self, songs: &[SongRecord]) -> Result<()> {
        self.upsert_songs_inner(songs, false)
    }

    /// Inserts or updates songs, but leaves the tag rows of songs that already
    /// exist alone. `getAlbum` carries only genre tags, so the album refresh
    /// uses this to avoid replacing the richer tags a bulk listing wrote.
    /// New songs still get the tags this record carries.
    pub fn upsert_songs_keep_tags(&self, songs: &[SongRecord]) -> Result<()> {
        self.upsert_songs_inner(songs, true)
    }

    fn upsert_songs_inner(&self, songs: &[SongRecord], keep_tags: bool) -> Result<()> {
        self.transaction(|tx| {
            let mut st = tx.prepare_cached(song_upsert_sql())?;
            let mut exists =
                tx.prepare_cached("SELECT EXISTS (SELECT 1 FROM songs WHERE id = ?1)")?;
            let mut del_tags = tx.prepare_cached("DELETE FROM song_tags WHERE song_id = ?1")?;
            let mut ins_tag = tx.prepare_cached(
                "INSERT INTO song_tags (song_id, name, value) VALUES (?1, ?2, ?3)",
            )?;
            for s in songs {
                let fresh = !exists.query_row([&s.id], |r| r.get::<_, bool>(0))?;
                st.execute(params_from_iter(s.params()))?;
                if !keep_tags || fresh {
                    del_tags.execute([&s.id])?;
                    for (name, value) in &s.tags {
                        ins_tag.execute(params![s.id, name.to_lowercase(), value])?;
                    }
                }
                ensure_artist(tx, s.artist_id.as_deref(), s.artist.as_deref())?;
                if let Some(album_id) = &s.album_id {
                    tx.prepare_cached(
                        "INSERT OR IGNORE INTO albums (id, library_id, name, artist, artist_id,
                           year, genre, compilation, cover_art, created_at, updated_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    )?
                    .execute(params![
                        album_id,
                        s.library_id,
                        s.album.as_deref().unwrap_or(""),
                        s.album_artist.as_ref().or(s.artist.as_ref()),
                        s.artist_id,
                        s.year,
                        s.genre,
                        s.compilation,
                        s.cover_art,
                        s.created_at,
                        s.updated_at
                    ])?;
                }
            }
            Ok(())
        })
    }

    /// The album fields a refresh compares with the server's entries.
    pub fn album_fingerprints(&self) -> Result<HashMap<String, AlbumFingerprint>> {
        self.read(|c| {
            let mut st = c.prepare("SELECT id, song_count, duration, cover_art FROM albums")?;
            let rows = st.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    AlbumFingerprint {
                        song_count: r.get(1)?,
                        duration: r.get(2)?,
                        cover_art: r.get(3)?,
                    },
                ))
            })?;
            Ok(rows.collect::<std::result::Result<HashMap<_, _>, _>>()?)
        })
    }

    /// Recomputes `song_count`, `duration` and `size` of the given albums from
    /// the songs stored locally.
    pub fn refresh_album_totals(&self, album_ids: &[String]) -> Result<()> {
        self.transaction(|tx| {
            let mut st = tx.prepare_cached(
                "UPDATE albums SET
                   song_count = (SELECT COUNT(*) FROM songs WHERE album_id = albums.id AND missing = 0),
                   duration = (SELECT COALESCE(SUM(duration), 0) FROM songs WHERE album_id = albums.id AND missing = 0),
                   size = (SELECT COALESCE(SUM(size), 0) FROM songs WHERE album_id = albums.id AND missing = 0)
                 WHERE id = ?1",
            )?;
            for id in album_ids {
                st.execute([id])?;
            }
            Ok(())
        })
    }

    /// Replaces all playlists with `playlists` (and their song lists).
    pub fn replace_playlists(&self, playlists: &[PlaylistRecord]) -> Result<()> {
        self.transaction(|tx| {
            tx.execute("DELETE FROM playlist_songs", [])?;
            let mut up = tx.prepare_cached(
                "INSERT INTO playlists (id, name, public, owner, comment, song_count, duration,
                   created_at, updated_at, smart, rules)
                 VALUES (?1,?2,?3,?4,?5,?6,
                   (SELECT COALESCE(SUM(duration), 0) FROM songs WHERE id IN (SELECT value FROM json_each(?7))),
                   ?8,?9,?10,?11)
                 ON CONFLICT(id) DO UPDATE SET name = excluded.name, public = excluded.public,
                   owner = excluded.owner, comment = excluded.comment,
                   song_count = excluded.song_count, duration = excluded.duration,
                   created_at = excluded.created_at, updated_at = excluded.updated_at,
                   smart = excluded.smart, rules = excluded.rules",
            )?;
            let mut ins = tx.prepare_cached(
                "INSERT INTO playlist_songs (playlist_id, position, song_id) VALUES (?1, ?2, ?3)",
            )?;
            for p in playlists {
                let ids = serde_json::to_string(&p.song_ids)?;
                up.execute(params![
                    p.id,
                    p.name,
                    p.public,
                    p.owner,
                    p.comment,
                    p.song_ids.len() as i64,
                    ids,
                    p.created_at,
                    p.updated_at,
                    p.smart,
                    p.rules
                ])?;
                for (pos, sid) in p.song_ids.iter().enumerate() {
                    ins.execute(params![p.id, pos as i64, sid])?;
                }
            }
            let keep = serde_json::to_string(&playlists.iter().map(|p| &p.id).collect::<Vec<_>>())?;
            tx.execute(
                "DELETE FROM playlists WHERE id NOT IN (SELECT value FROM json_each(?1))",
                [keep],
            )?;
            Ok(())
        })
    }

    /// Ids of songs that are not marked missing.
    pub fn present_song_ids(&self) -> Result<Vec<String>> {
        self.read(|c| {
            let mut st = c.prepare("SELECT id FROM songs WHERE missing = 0")?;
            let ids = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
            Ok(ids)
        })
    }

    /// Marks songs not in `server_ids` as missing, removes songs that have
    /// been missing for more than a week, and drops albums and artists left
    /// without songs. Returns the number of songs newly marked missing.
    pub fn prune_songs(&self, server_ids: &[String]) -> Result<usize> {
        self.transaction(|tx| {
            tx.execute_batch(
                "CREATE TEMP TABLE IF NOT EXISTS server_ids (id TEXT PRIMARY KEY) WITHOUT ROWID;
                 DELETE FROM server_ids;",
            )?;
            {
                let mut ins = tx.prepare_cached("INSERT OR IGNORE INTO temp.server_ids VALUES (?1)")?;
                for id in server_ids {
                    ins.execute([id])?;
                }
            }
            let marked = tx.execute(
                "UPDATE songs SET missing = 1,
                   missing_since = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
                 WHERE missing = 0 AND id NOT IN (SELECT id FROM temp.server_ids)",
                [],
            )?;
            tx.execute(
                "DELETE FROM song_tags WHERE song_id IN (SELECT id FROM songs WHERE missing = 1
                   AND missing_since < strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-7 days'))",
                [],
            )?;
            tx.execute(
                "DELETE FROM songs WHERE missing = 1
                   AND missing_since < strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-7 days')",
                [],
            )?;
            tx.execute(
                "DELETE FROM albums WHERE NOT EXISTS
                   (SELECT 1 FROM songs WHERE songs.album_id = albums.id AND songs.missing = 0)",
                [],
            )?;
            tx.execute(
                "DELETE FROM artists WHERE
                   NOT EXISTS (SELECT 1 FROM albums WHERE albums.artist_id = artists.id)
                   AND NOT EXISTS (SELECT 1 FROM songs WHERE songs.artist_id = artists.id AND songs.missing = 0)",
                [],
            )?;
            tx.execute("DROP TABLE temp.server_ids", [])?;
            Ok(marked)
        })
    }

    // ---- local optimistic writes -----------------------------------------

    /// Reads the rating and star fields of a song, for a write-through rollback.
    pub fn song_flags(&self, song_id: &str) -> Result<SongFlags> {
        self.read(|c| {
            let flags = c
                .query_row(
                    "SELECT rating, rated_at, loved, loved_at FROM songs WHERE id = ?1",
                    [song_id],
                    |r| {
                        Ok(SongFlags {
                            rating: r.get(0)?,
                            rated_at: r.get(1)?,
                            loved: r.get(2)?,
                            loved_at: r.get(3)?,
                        })
                    },
                )
                .optional()?;
            flags.ok_or_else(|| Error::NotFound(song_id.to_owned()))
        })
    }

    /// Puts all four rating/star fields back, timestamps included.
    pub fn restore_flags(&self, song_id: &str, flags: &SongFlags) -> Result<()> {
        let n = self.write(|c| {
            Ok(c.execute(
                "UPDATE songs SET rating = ?2, rated_at = ?3, loved = ?4, loved_at = ?5
                 WHERE id = ?1",
                params![
                    song_id,
                    flags.rating,
                    flags.rated_at.as_deref(),
                    flags.loved,
                    flags.loved_at.as_deref()
                ],
            )?)
        })?;
        if n == 0 {
            return Err(Error::NotFound(song_id.to_owned()));
        }
        Ok(())
    }

    /// Sets a song's rating (0 to 5) locally.
    pub fn set_rating(&self, song_id: &str, rating: i64) -> Result<()> {
        if !(0..=5).contains(&rating) {
            return Err(Error::Invalid(format!("rating {rating} is not in 0..=5")));
        }
        self.write(|c| {
            let n = c.execute(
                "UPDATE songs SET rating = ?2,
                   rated_at = CASE WHEN ?2 = 0 THEN NULL ELSE strftime('%Y-%m-%dT%H:%M:%SZ', 'now') END
                 WHERE id = ?1",
                params![song_id, rating],
            )?;
            if n == 0 {
                return Err(Error::NotFound(song_id.to_owned()));
            }
            Ok(())
        })
    }

    /// Sets a song's starred flag locally.
    pub fn set_loved(&self, song_id: &str, loved: bool) -> Result<()> {
        self.write(|c| {
            let n = c.execute(
                "UPDATE songs SET loved = ?2,
                   loved_at = CASE WHEN ?2 = 0 THEN NULL ELSE strftime('%Y-%m-%dT%H:%M:%SZ', 'now') END
                 WHERE id = ?1",
                params![song_id, loved],
            )?;
            if n == 0 {
                return Err(Error::NotFound(song_id.to_owned()));
            }
            Ok(())
        })
    }

    /// Adds one play to a song (and its album) and stamps `last_played`.
    pub fn record_play(&self, song_id: &str) -> Result<()> {
        self.transaction(|tx| {
            let n = tx.execute(
                "UPDATE songs SET play_count = play_count + 1,
                   last_played = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = ?1",
                [song_id],
            )?;
            if n == 0 {
                return Err(Error::NotFound(song_id.to_owned()));
            }
            tx.execute(
                "UPDATE albums SET play_count = play_count + 1,
                   last_played = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
                 WHERE id = (SELECT album_id FROM songs WHERE id = ?1)",
                [song_id],
            )?;
            Ok(())
        })
    }

    // ---- outbox ----------------------------------------------------------

    /// Queues a server write. Returns the outbox id.
    pub fn outbox_enqueue(
        &self,
        kind: &str,
        payload: &serde_json::Value,
        subject_id: Option<&str>,
    ) -> Result<i64> {
        let payload = serde_json::to_string(payload)?;
        self.write(|c| {
            c.execute(
                "INSERT INTO outbox (kind, payload, subject_id) VALUES (?1, ?2, ?3)",
                params![kind, payload, subject_id],
            )?;
            Ok(c.last_insert_rowid())
        })
    }

    /// The oldest pending writes, oldest first.
    pub fn outbox_peek(&self, limit: u32) -> Result<Vec<OutboxEntry>> {
        self.read(|c| {
            let mut st = c.prepare(
                "SELECT id, kind, payload, subject_id, created_at, attempts
                 FROM outbox ORDER BY id LIMIT ?1",
            )?;
            let rows = st.query_map([limit], |r| {
                let payload: String = r.get(2)?;
                Ok(OutboxEntry {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    payload: serde_json::from_str(&payload).unwrap_or(serde_json::Value::Null),
                    subject_id: r.get(3)?,
                    created_at: r.get(4)?,
                    attempts: r.get(5)?,
                })
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Removes a delivered write.
    pub fn outbox_ack(&self, id: i64) -> Result<()> {
        self.write(|c| {
            c.execute("DELETE FROM outbox WHERE id = ?1", [id])?;
            Ok(())
        })
    }

    /// Records a failed delivery attempt and returns the new attempt count.
    pub fn outbox_bump_attempts(&self, id: i64) -> Result<i64> {
        self.write(|c| {
            Ok(c.query_row(
                "UPDATE outbox SET attempts = attempts + 1 WHERE id = ?1 RETURNING attempts",
                [id],
                |r| r.get(0),
            )?)
        })
    }

    /// Number of pending writes.
    pub fn outbox_len(&self) -> Result<i64> {
        self.read(|c| Ok(c.query_row("SELECT COUNT(*) FROM outbox", [], |r| r.get(0))?))
    }

    // ---- raw SQL for the smart playlist compiler -------------------------

    /// Runs smart playlist SQL (written against `smart_songs AS s`) and
    /// returns full song rows in the order the query produced. The query must
    /// select an `id` column (or `s.*`/`s.id`); other columns are ignored.
    pub fn query_smart(&self, sql: &str, params: Vec<Value>) -> Result<Vec<SongRow>> {
        let ids: Vec<String> = self.read(|c| {
            let mut st = c.prepare(sql)?;
            let idx = st
                .column_names()
                .position(|n| n.eq_ignore_ascii_case("id"))
                .unwrap_or(0);
            let ids = st
                .query_map(params_from_iter(params), |r| r.get::<_, String>(idx))?
                .collect::<Result<_, _>>()?;
            Ok(ids)
        })?;
        self.songs_by_ids(&ids)
    }

    /// Counts the rows smart playlist SQL would return.
    pub fn count_smart(&self, sql: &str, params: Vec<Value>) -> Result<i64> {
        self.read(|c| {
            let wrapped = format!("SELECT COUNT(*) FROM ({sql})");
            Ok(c.query_row(&wrapped, params_from_iter(params), |r| r.get(0))?)
        })
    }

    /// Songs for `ids`, in the order of `ids`; unknown ids are skipped.
    pub fn songs_by_ids(&self, ids: &[String]) -> Result<Vec<SongRow>> {
        self.read(|c| {
            let mut by_id: HashMap<String, SongRow> = HashMap::with_capacity(ids.len());
            for chunk in ids.chunks(500) {
                let json = serde_json::to_string(chunk)?;
                let sql = format!(
                    "SELECT {} FROM songs s WHERE s.missing = 0 AND s.id IN (SELECT value FROM json_each(?1))",
                    SongRow::COLUMNS
                );
                let mut st = c.prepare_cached(&sql)?;
                for row in st.query_map([json], SongRow::from_row)? {
                    let row = row?;
                    by_id.insert(row.id.clone(), row);
                }
            }
            Ok(ids.iter().filter_map(|id| by_id.get(id).cloned()).collect())
        })
    }
}

fn ensure_artist(tx: &Transaction<'_>, id: Option<&str>, name: Option<&str>) -> Result<()> {
    if let (Some(id), Some(name)) = (id, name) {
        tx.prepare_cached("INSERT OR IGNORE INTO artists (id, name) VALUES (?1, ?2)")?
            .execute([id, name])?;
    }
    Ok(())
}

/// Upsert SQL for songs. Fields with a pending outbox write keep their local
/// value so a sync cannot undo an optimistic edit.
fn song_upsert_sql() -> &'static str {
    static SQL: OnceLock<String> = OnceLock::new();
    SQL.get_or_init(|| {
        let cols = SONG_COLUMNS.join(", ");
        let marks = (1..=SONG_COLUMNS.len())
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let pending = |kinds: &str| {
            format!(
                "EXISTS (SELECT 1 FROM outbox WHERE outbox.subject_id = songs.id AND outbox.kind IN ({kinds}))"
            )
        };
        let sets = SONG_COLUMNS
            .iter()
            .filter(|c| **c != "id")
            .map(|c| {
                let guard = match *c {
                    "rating" | "rated_at" => Some(pending("'rating'")),
                    "loved" | "loved_at" => Some(pending("'star'")),
                    "play_count" | "last_played" => Some(pending("'scrobble'")),
                    _ => None,
                };
                match guard {
                    Some(g) => format!("{c} = CASE WHEN {g} THEN songs.{c} ELSE excluded.{c} END"),
                    None => format!("{c} = excluded.{c}"),
                }
            })
            .chain(["missing = 0".to_owned(), "missing_since = NULL".to_owned()])
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "INSERT INTO songs ({cols}) VALUES ({marks}) ON CONFLICT(id) DO UPDATE SET {sets}"
        )
    })
}

/// One `artwork_cache` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ArtworkEntry {
    pub cover_id: String,
    pub size: u32,
    pub path: PathBuf,
    pub bytes: u64,
}

impl Library {
    pub(crate) fn artwork_get(&self, cover_id: &str, size: u32) -> Result<Option<ArtworkEntry>> {
        self.read(|c| {
            Ok(c.query_row(
                "SELECT cover_id, size, path, bytes FROM artwork_cache WHERE cover_id = ?1 AND size = ?2",
                params![cover_id, size],
                artwork_row,
            )
            .optional()?)
        })
    }

    pub(crate) fn artwork_touch(&self, cover_id: &str, size: u32) -> Result<()> {
        self.write(|c| {
            c.execute(
                "UPDATE artwork_cache SET last_used = (SELECT COALESCE(MAX(last_used), 0) + 1 FROM artwork_cache)
                 WHERE cover_id = ?1 AND size = ?2",
                params![cover_id, size],
            )?;
            Ok(())
        })
    }

    pub(crate) fn artwork_put(
        &self,
        cover_id: &str,
        size: u32,
        path: &Path,
        bytes: u64,
    ) -> Result<()> {
        self.write(|c| {
            c.execute(
                "INSERT INTO artwork_cache (cover_id, size, path, bytes, last_used)
                 VALUES (?1, ?2, ?3, ?4, (SELECT COALESCE(MAX(last_used), 0) + 1 FROM artwork_cache))
                 ON CONFLICT(cover_id, size) DO UPDATE SET path = excluded.path,
                   bytes = excluded.bytes, last_used = excluded.last_used",
                params![cover_id, size, path.to_string_lossy(), bytes as i64],
            )?;
            Ok(())
        })
    }

    pub(crate) fn artwork_total_bytes(&self) -> Result<u64> {
        self.read(|c| {
            let n: i64 = c.query_row(
                "SELECT COALESCE(SUM(bytes), 0) FROM artwork_cache",
                [],
                |r| r.get(0),
            )?;
            Ok(n as u64)
        })
    }

    /// Least recently used entries first.
    pub(crate) fn artwork_lru(&self, limit: u32) -> Result<Vec<ArtworkEntry>> {
        self.read(|c| {
            let mut st = c.prepare(
                "SELECT cover_id, size, path, bytes FROM artwork_cache ORDER BY last_used LIMIT ?1",
            )?;
            Ok(st
                .query_map([limit], artwork_row)?
                .collect::<Result<_, _>>()?)
        })
    }

    pub(crate) fn artwork_remove(&self, cover_id: &str, size: u32) -> Result<()> {
        self.write(|c| {
            c.execute(
                "DELETE FROM artwork_cache WHERE cover_id = ?1 AND size = ?2",
                params![cover_id, size],
            )?;
            Ok(())
        })
    }

    pub(crate) fn artwork_clear(&self) -> Result<()> {
        self.write(|c| {
            c.execute("DELETE FROM artwork_cache", [])?;
            Ok(())
        })
    }
}

fn artwork_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<ArtworkEntry> {
    let path: String = r.get(2)?;
    let bytes: i64 = r.get(3)?;
    Ok(ArtworkEntry {
        cover_id: r.get(0)?,
        size: r.get(1)?,
        path: PathBuf::from(path),
        bytes: bytes as u64,
    })
}
