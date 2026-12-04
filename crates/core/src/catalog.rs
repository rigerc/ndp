//! Adapts the Navidrome clients to `ndp_library::CatalogSource`.
//!
//! The trait is blocking, so every call runs the async client with
//! `Handle::block_on`. The adapter is created inside `spawn_blocking`, which
//! is a thread where blocking on the runtime is allowed.
//!
//! * A full walk pages `getAlbumList2` for albums and one bulk song listing for
//!   songs. The bulk listing is native `/api/song` when the server has it and
//!   `search3` with an empty query otherwise; `getAlbum` is never called once
//!   per album.
//! * A refresh asks `getScanStatus` for the last scan's time, reads the album
//!   list, and calls `getAlbum` only for albums whose entry moved.
//! * Incremental song reads need `/api/song` sorted by `updatedAt`; without it
//!   the album list alone is the refresh.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use ndp_library::{
    AlbumRecord, CatalogSource, LibraryRecord, PlaylistRecord, SongPage, SongRecord, SourceError,
    SourceResult,
};
use ndp_navidrome::native::{NativeSong, SongQuery, SongSort, SortOrder};
use ndp_navidrome::subsonic::types::{Album, ScanStatus, Song};
use ndp_navidrome::subsonic::{AlbumListQuery, AlbumListType, SearchQuery};
use ndp_navidrome::{NativeApi, NativeError};
use tokio::runtime::Handle;

use crate::session::Session;

/// Page size for the native listings.
const NATIVE_PAGE: u32 = 500;

#[derive(Default)]
struct State {
    libraries: Vec<LibraryRecord>,
    /// Which library the album paging is in, and the offset inside it.
    cursor: (usize, u32),
    /// The global offset the next album page starts at.
    next_offset: u32,
    album_library: HashMap<String, i64>,
    updated: Option<(String, Vec<SongRecord>)>,
    /// The last `getScanStatus` answer, so one sync asks once. The outer
    /// option says "asked"; the inner one is `None` when the server has no
    /// such endpoint.
    scan: Option<Option<ScanStatus>>,
}

/// A [`CatalogSource`] over a live [`Session`].
pub(crate) struct NavidromeCatalog {
    session: Arc<Session>,
    handle: Handle,
    state: Mutex<State>,
}

impl NavidromeCatalog {
    pub fn new(session: Arc<Session>, handle: Handle) -> Self {
        Self {
            session,
            handle,
            state: Mutex::new(State::default()),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn first_library_id(&self) -> i64 {
        self.state().libraries.first().map_or(1, |l| l.id)
    }

    /// The newest `updatedAt` on the server, for songs whose listing carries
    /// no timestamp (the plain Subsonic path).
    fn newest_change(&self) -> Option<String> {
        let native = self.session.server.native()?;
        let mut query = SongQuery::new(1);
        query.order = SortOrder::Descending;
        let page = self.handle.block_on(native.songs(&query)).ok()?;
        page.items.into_iter().next().map(|s| s.updated_at)
    }

    /// `getScanStatus`, asked once per catalog instance. `None` when the server
    /// does not implement it.
    fn scan_status(&self) -> SourceResult<Option<ScanStatus>> {
        if let Some(status) = self.state().scan.clone() {
            return Ok(status);
        }
        match self
            .handle
            .block_on(self.session.server.subsonic().scan_status())
        {
            Ok(status) => {
                self.state().scan = Some(Some(status.clone()));
                Ok(Some(status))
            }
            Err(ndp_navidrome::Error::Unavailable(_)) => {
                self.state().scan = Some(None);
                Ok(None)
            }
            Err(other) => Err(other.into()),
        }
    }

    fn native_songs_page(&self, offset: u32, size: u32) -> Option<SourceResult<SongPage>> {
        let native = self.session.server.native()?;
        let mut query = SongQuery::new(size.max(1));
        query.offset = offset;
        // `title` is the only sort whose column is not joined in twice, so it
        // is the one that still pages past 50,000 rows on Navidrome 0.64
        // (issues #6285 and #6289). `updatedAt` and `id` answer 500 there.
        query.sort = SongSort::Title;
        query.order = SortOrder::Ascending;
        let page = match self.handle.block_on(native.songs(&query)) {
            Ok(page) => page,
            Err(NativeError::Unavailable(reason)) => {
                tracing::info!(%reason, "native song listing unavailable; using search3");
                return None;
            }
            Err(other) => return Some(Err(Box::new(other) as SourceError)),
        };
        let library = self.first_library_id();
        Some(Ok(SongPage {
            songs: page
                .items
                .iter()
                .map(|s| native_song_record(s, library))
                .collect(),
            total: page.total,
        }))
    }
}

impl CatalogSource for NavidromeCatalog {
    fn libraries(&self) -> SourceResult<Vec<LibraryRecord>> {
        let folders = self
            .handle
            .block_on(self.session.server.subsonic().music_folders());
        let mut libs: Vec<LibraryRecord> = folders
            .unwrap_or_default()
            .into_iter()
            .filter_map(|f| {
                Some(LibraryRecord {
                    id: f.id.parse().ok()?,
                    name: f.name,
                    path: None,
                })
            })
            .collect();
        if libs.is_empty() {
            libs.push(LibraryRecord {
                id: 1,
                name: "Library".into(),
                path: None,
            });
        }
        self.state().libraries.clone_from(&libs);
        Ok(libs)
    }

    fn albums_page(&self, offset: u32, size: u32) -> SourceResult<Vec<AlbumRecord>> {
        {
            let mut st = self.state();
            if offset == 0 {
                st.cursor = (0, 0);
                st.next_offset = 0;
            } else if offset != st.next_offset {
                // The syncer only restarts at zero; anything else means a
                // caller lost its place, so start the walk over.
                tracing::warn!(offset, expected = st.next_offset, "album paging restarted");
                st.cursor = (0, 0);
                st.next_offset = 0;
            }
        }
        let sub = self.session.server.subsonic();
        loop {
            let (lib, local, multi) = {
                let st = self.state();
                let Some(lib) = st.libraries.get(st.cursor.0).cloned() else {
                    return Ok(Vec::new());
                };
                (lib, st.cursor.1, st.libraries.len() > 1)
            };
            let mut query = AlbumListQuery::new(AlbumListType::AlphabeticalByName, size);
            query.offset = local;
            if multi {
                query.music_folder_id = Some(lib.id.to_string());
            }
            let albums = self.handle.block_on(sub.album_list2(&query))?;
            let mut st = self.state();
            if albums.is_empty() {
                st.cursor = (st.cursor.0 + 1, 0);
                continue;
            }
            st.cursor.1 += albums.len() as u32;
            st.next_offset = offset + albums.len() as u32;
            for a in &albums {
                st.album_library.insert(a.id.clone(), lib.id);
            }
            return Ok(albums.iter().map(|a| album_record(a, lib.id)).collect());
        }
    }

    fn album_songs(&self, album_id: &str) -> SourceResult<Vec<SongRecord>> {
        let library_id = self
            .state()
            .album_library
            .get(album_id)
            .copied()
            .unwrap_or_else(|| self.first_library_id());
        let album = match self
            .handle
            .block_on(self.session.server.subsonic().album(album_id))
        {
            Ok(album) => album,
            // Removed between listing and reading: nothing to sync, not an error.
            Err(ndp_navidrome::Error::NotFound(_)) => return Ok(Vec::new()),
            Err(other) => return Err(other.into()),
        };
        Ok(album
            .song
            .iter()
            .map(|s| song_record(s, library_id))
            .collect())
    }

    fn songs_page(&self, offset: u32, size: u32) -> SourceResult<Option<SongPage>> {
        if let Some(page) = self.native_songs_page(offset, size) {
            return page.map(Some);
        }
        let sub = self.session.server.subsonic();
        let mut query = SearchQuery::new("");
        query.artist_count = 0;
        query.album_count = 0;
        query.song_count = size.max(1);
        query.song_offset = offset;
        let result = match self.handle.block_on(sub.search3(&query)) {
            Ok(result) => result,
            Err(ndp_navidrome::Error::Unavailable(_)) => return Ok(None),
            Err(other) => return Err(other.into()),
        };
        let library = self.first_library_id();
        Ok(Some(SongPage {
            songs: result
                .song
                .iter()
                .map(|s| song_record(s, library))
                .collect(),
            // `search3` reports no total, so the walk trusts its own count.
            total: None,
        }))
    }

    fn songs_updated_since(
        &self,
        since: &str,
        offset: u32,
        size: u32,
    ) -> SourceResult<Option<Vec<SongRecord>>> {
        let Some(native) = self.session.server.native() else {
            return Ok(None);
        };
        let stale = {
            let st = self.state();
            offset == 0 || st.updated.as_ref().is_none_or(|(s, _)| s != since)
        };
        if stale {
            let fetched = self
                .handle
                .block_on(ndp_navidrome::native::songs_updated_since(
                    native,
                    since,
                    NATIVE_PAGE,
                    false,
                ));
            let songs = match fetched {
                Ok(songs) => songs,
                Err(NativeError::Unavailable(reason)) => {
                    tracing::info!(%reason, "incremental sync unavailable");
                    return Ok(None);
                }
                Err(other) => return Err(Box::new(other) as SourceError),
            };
            let default_lib = self.first_library_id();
            let records = songs
                .iter()
                .map(|s| native_song_record(s, default_lib))
                .collect();
            self.state().updated = Some((since.to_owned(), records));
        }
        let st = self.state();
        let all = st.updated.as_ref().map_or(&[][..], |(_, v)| v.as_slice());
        let start = (offset as usize).min(all.len());
        let end = (start + size as usize).min(all.len());
        Ok(Some(all[start..end].to_vec()))
    }

    fn scan_marker(&self) -> SourceResult<Option<String>> {
        Ok(self
            .scan_status()?
            .and_then(|status| status.last_scan)
            .filter(|s| !s.is_empty()))
    }

    fn scan_busy(&self) -> SourceResult<bool> {
        Ok(self.scan_status()?.is_some_and(|status| status.scanning))
    }

    fn newest_change(&self) -> SourceResult<Option<String>> {
        Ok(self.newest_change())
    }

    fn playlists(&self) -> SourceResult<Vec<PlaylistRecord>> {
        let sub = self.session.server.subsonic();
        let list = self.handle.block_on(sub.playlists())?;
        // The native API says which playlists are smart and what their rules
        // are. Without it every playlist is shown as a regular one.
        let rules: HashMap<String, serde_json::Value> = match self.session.server.native() {
            Some(native) => match self.handle.block_on(native.playlists()) {
                Ok(all) => all
                    .into_iter()
                    .filter_map(|p| p.rules.map(|r| (p.id, r)))
                    .collect(),
                Err(error) => {
                    tracing::info!(%error, "smart playlist rules unavailable");
                    Default::default()
                }
            },
            None => Default::default(),
        };
        let mut out = Vec::with_capacity(list.len());
        for p in list {
            let smart_rules = rules.get(&p.id).filter(|r| !r.is_null());
            let full = match self.handle.block_on(sub.playlist(&p.id)) {
                Ok(full) => full,
                // Deleted while the list was being read.
                Err(ndp_navidrome::Error::NotFound(_)) => continue,
                Err(other) => return Err(other.into()),
            };
            out.push(PlaylistRecord {
                id: p.id,
                name: p.name,
                public: p.public.unwrap_or(false),
                owner: p.owner,
                comment: p.comment,
                created_at: p.created,
                updated_at: p.changed,
                song_ids: full.entry.into_iter().map(|s| s.id).collect(),
                smart: smart_rules.is_some(),
                rules: smart_rules.map(|r| r.to_string()),
            });
        }
        Ok(out)
    }
}

fn album_record(a: &Album, library_id: i64) -> AlbumRecord {
    AlbumRecord {
        id: a.id.clone(),
        library_id,
        name: a.name.clone(),
        sort_name: a.sort_name.clone(),
        artist: a.display_artist.clone().or_else(|| a.artist.clone()),
        artist_id: a.artist_id.clone(),
        year: a.year.map(i64::from),
        genre: a
            .genre
            .clone()
            .or_else(|| a.genres.first().map(|g| g.name.clone())),
        compilation: a.is_compilation.unwrap_or(false),
        song_count: a.song_count.map_or(0, i64::from),
        duration: a.duration.map_or(0.0, f64::from),
        cover_art: a.cover_art.clone(),
        created_at: a.created.clone(),
        play_count: a.play_count.map_or(0, |n| n as i64),
        last_played: a.played.clone(),
        rating: a.user_rating.map_or(0, i64::from),
        loved: a.starred.is_some(),
        mbz_album_id: a.music_brainz_id.clone(),
        ..AlbumRecord::default()
    }
}

fn song_record(s: &Song, library_id: i64) -> SongRecord {
    let rg = s.replay_gain.clone().unwrap_or_default();
    SongRecord {
        id: s.id.clone(),
        library_id,
        title: s.title.clone(),
        album: s.album.clone(),
        album_id: s.album_id.clone(),
        artist: s.display_artist.clone().or_else(|| s.artist.clone()),
        artist_id: s.artist_id.clone(),
        album_artist: s.display_album_artist.clone(),
        genre: s
            .genre
            .clone()
            .or_else(|| s.genres.first().map(|g| g.name.clone())),
        track_number: s.track.map(i64::from),
        disc_number: s.disc_number.map(i64::from),
        year: s.year.map(i64::from),
        size: s.size.map(|v| v as i64),
        created_at: s.created.clone(),
        comment: s.comment.clone(),
        path: s.path.clone(),
        suffix: s.suffix.clone(),
        duration: s.duration.map(f64::from),
        bitrate: s.bit_rate.map(i64::from),
        bit_depth: s.bit_depth.map(i64::from),
        sample_rate: s.sampling_rate.map(i64::from),
        bpm: s.bpm.map(i64::from),
        channels: s.channel_count.map(i64::from),
        has_cover_art: s.cover_art.is_some(),
        cover_art: s.cover_art.clone(),
        play_count: s.play_count.map_or(0, |n| n as i64),
        last_played: s.played.clone(),
        rating: s.user_rating.map_or(0, i64::from),
        loved: s.starred.is_some(),
        mbz_recording_id: s.music_brainz_id.clone(),
        rg_track_gain: rg.track_gain,
        rg_track_peak: rg.track_peak,
        rg_album_gain: rg.album_gain,
        rg_album_peak: rg.album_peak,
        tags: genre_tags(s.genres.iter().map(|g| g.name.as_str()), s.genre.as_deref()),
        ..SongRecord::default()
    }
}

/// The `genre` tag rows for a song. Smart-playlist rules on `genre` match the
/// `song_tags` table, so without these rows they never match locally. Other tags
/// are not delivered by the sources yet.
fn genre_tags<'a>(
    genres: impl Iterator<Item = &'a str>,
    primary: Option<&str>,
) -> Vec<(String, String)> {
    let mut names: Vec<&str> = genres.filter(|g| !g.is_empty()).collect();
    if names.is_empty() {
        names.extend(primary.filter(|g| !g.is_empty()));
    }
    names
        .into_iter()
        .map(|g| ("genre".to_owned(), g.to_owned()))
        .collect()
}

/// Every native tag as `(lower-case name, value)` rows for `song_tags`.
fn native_tags(tags: &std::collections::BTreeMap<String, Vec<String>>) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = tags
        .iter()
        .flat_map(|(name, values)| {
            let name = name.to_lowercase();
            values
                .iter()
                .filter(|v| !v.is_empty())
                .map(move |v| (name.clone(), v.clone()))
        })
        .collect();
    // Tag names arrive in the server's spelling, so sort after lower-casing.
    rows.sort();
    rows
}

fn native_song_record(s: &NativeSong, default_library: i64) -> SongRecord {
    let opt = |v: &str| (!v.is_empty()).then(|| v.to_owned());
    SongRecord {
        id: s.id.clone(),
        library_id: s.library_id.map_or(default_library, i64::from),
        title: s.title.clone(),
        album: opt(&s.album),
        album_id: opt(&s.album_id),
        artist: opt(&s.artist),
        artist_id: opt(&s.artist_id),
        album_artist: opt(&s.album_artist),
        genre: opt(&s.genre),
        track_number: s.track_number.map(i64::from),
        disc_number: s.disc_number.map(i64::from),
        year: s.year.map(i64::from),
        size: Some(s.size as i64),
        created_at: opt(&s.created_at),
        updated_at: opt(&s.updated_at),
        path: opt(&s.path),
        suffix: opt(&s.suffix),
        duration: Some(s.duration),
        bitrate: s.bit_rate.map(i64::from),
        bit_depth: s.bit_depth.map(i64::from),
        sample_rate: s.sample_rate.map(i64::from),
        channels: s.channels.map(i64::from),
        has_cover_art: true,
        // Navidrome serves the album art for a `mf-` id when the file has none.
        cover_art: Some(format!("mf-{}", s.id)),
        play_count: s.play_count.map_or(0, |n| n as i64),
        last_played: s.play_date.clone(),
        rating: s.rating.map_or(0, i64::from),
        loved: s.starred,
        rg_track_gain: s.rg_track_gain,
        rg_track_peak: s.rg_track_peak,
        rg_album_gain: s.rg_album_gain,
        rg_album_peak: s.rg_album_peak,
        tags: {
            let all = native_tags(&s.tags);
            if all.is_empty() {
                genre_tags(std::iter::empty(), Some(&s.genre))
            } else {
                all
            }
        },
        ..SongRecord::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_record_maps_flags_and_cover() {
        let native = NativeSong {
            id: "s1".into(),
            title: "T".into(),
            starred: true,
            rating: Some(4),
            duration: 12.5,
            updated_at: "2026-01-01T00:00:00Z".into(),
            ..NativeSong::default()
        };
        let r = native_song_record(&native, 7);
        assert_eq!(r.library_id, 7);
        assert!(r.loved);
        assert_eq!(r.rating, 4);
        assert_eq!(r.cover_art.as_deref(), Some("mf-s1"));
        assert_eq!(r.album, None);
        assert!(r.tags.is_empty());
        let jazz = NativeSong {
            genre: "Jazz".into(),
            ..NativeSong::default()
        };
        assert_eq!(
            native_song_record(&jazz, 1).tags,
            vec![("genre".to_owned(), "Jazz".to_owned())]
        );
        assert_eq!(r.updated_at.as_deref(), Some("2026-01-01T00:00:00Z"));
    }

    #[test]
    fn native_record_writes_every_tag_in_lower_case() {
        let mut tags = std::collections::BTreeMap::new();
        tags.insert(
            "Mood".to_owned(),
            vec!["Calm".to_owned(), "Warm".to_owned()],
        );
        tags.insert("genre".to_owned(), vec!["Jazz".to_owned()]);
        tags.insert("composer".to_owned(), vec![String::new()]);
        let song = NativeSong {
            genre: "Jazz".into(),
            tags,
            ..NativeSong::default()
        };
        assert_eq!(
            native_song_record(&song, 1).tags,
            vec![
                ("genre".to_owned(), "Jazz".to_owned()),
                ("mood".to_owned(), "Calm".to_owned()),
                ("mood".to_owned(), "Warm".to_owned()),
            ]
        );
    }

    #[test]
    fn subsonic_record_maps_replay_gain_and_star() {
        let song = Song {
            id: "s".into(),
            title: "T".into(),
            starred: Some("2026-01-01T00:00:00Z".into()),
            replay_gain: Some(ndp_navidrome::subsonic::types::ReplayGain {
                track_gain: Some(-3.0),
                ..Default::default()
            }),
            ..Song::default()
        };
        let r = song_record(&song, 2);
        assert!(r.loved);
        assert_eq!(r.rg_track_gain, Some(-3.0));
        assert_eq!(r.library_id, 2);
    }
}
