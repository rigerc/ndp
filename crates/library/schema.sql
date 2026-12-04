-- Segue session library schema. See SCHEMA.md for the smart playlist contract.
--
-- The catalog lives in an in-memory database for one session, so there are no
-- migrations: this file is applied once when the library is created.

CREATE TABLE libraries (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    path TEXT
);

CREATE TABLE artists (
    rid         INTEGER PRIMARY KEY,
    id          TEXT NOT NULL UNIQUE,
    name        TEXT NOT NULL,
    sort_name   TEXT,
    cover_art   TEXT,
    rating      INTEGER NOT NULL DEFAULT 0,
    loved       INTEGER NOT NULL DEFAULT 0,
    mbz_artist_id TEXT
);
CREATE INDEX idx_artists_name ON artists (name COLLATE NOCASE);

CREATE TABLE albums (
    rid               INTEGER PRIMARY KEY,
    id                TEXT NOT NULL UNIQUE,
    library_id        INTEGER NOT NULL DEFAULT 1,
    name              TEXT NOT NULL,
    sort_name         TEXT,
    artist            TEXT,
    artist_id         TEXT,
    year              INTEGER,
    date              TEXT,
    genre             TEXT,
    compilation       INTEGER NOT NULL DEFAULT 0,
    song_count        INTEGER NOT NULL DEFAULT 0,
    duration          REAL NOT NULL DEFAULT 0,
    size              INTEGER NOT NULL DEFAULT 0,
    cover_art         TEXT,
    created_at        TEXT,
    updated_at        TEXT,
    play_count        INTEGER NOT NULL DEFAULT 0,
    last_played       TEXT,
    rating            INTEGER NOT NULL DEFAULT 0,
    loved             INTEGER NOT NULL DEFAULT 0,
    mbz_album_id      TEXT
);
CREATE INDEX idx_albums_library ON albums (library_id);
CREATE INDEX idx_albums_artist ON albums (artist_id);
CREATE INDEX idx_albums_created ON albums (created_at);

CREATE TABLE songs (
    rid                  INTEGER PRIMARY KEY,
    id                   TEXT NOT NULL UNIQUE,
    library_id           INTEGER NOT NULL DEFAULT 1,
    title                TEXT NOT NULL,
    album                TEXT,
    album_id             TEXT,
    artist               TEXT,
    artist_id            TEXT,
    album_artist         TEXT,
    genre                TEXT,
    track_number         INTEGER,
    disc_number          INTEGER,
    disc_subtitle        TEXT,
    year                 INTEGER,
    date                 TEXT,
    original_year        INTEGER,
    original_date        TEXT,
    release_year         INTEGER,
    release_date         TEXT,
    size                 INTEGER,
    compilation          INTEGER NOT NULL DEFAULT 0,
    created_at           TEXT,
    updated_at           TEXT,
    comment              TEXT,
    lyrics               TEXT,
    sort_title           TEXT,
    sort_album           TEXT,
    sort_artist          TEXT,
    sort_album_artist    TEXT,
    album_comment        TEXT,
    catalog_number       TEXT,
    path                 TEXT,
    suffix               TEXT,
    duration             REAL,
    bitrate              INTEGER,
    bit_depth            INTEGER,
    sample_rate          INTEGER,
    bpm                  INTEGER,
    channels             INTEGER,
    has_cover_art        INTEGER NOT NULL DEFAULT 0,
    cover_art            TEXT,
    play_count           INTEGER NOT NULL DEFAULT 0,
    last_played          TEXT,
    rating               INTEGER NOT NULL DEFAULT 0,
    rated_at             TEXT,
    loved                INTEGER NOT NULL DEFAULT 0,
    loved_at             TEXT,
    mbz_recording_id     TEXT,
    mbz_release_track_id TEXT,
    mbz_album_id         TEXT,
    mbz_album_artist_id  TEXT,
    mbz_artist_id        TEXT,
    mbz_release_group_id TEXT,
    rg_track_gain        REAL,
    rg_track_peak        REAL,
    rg_album_gain        REAL,
    rg_album_peak        REAL,
    missing              INTEGER NOT NULL DEFAULT 0,
    missing_since        TEXT
);
CREATE INDEX idx_songs_album ON songs (album_id);
CREATE INDEX idx_songs_artist ON songs (artist_id);
CREATE INDEX idx_songs_library ON songs (library_id);
CREATE INDEX idx_songs_title ON songs (title COLLATE NOCASE);
CREATE INDEX idx_songs_updated ON songs (updated_at);
CREATE INDEX idx_songs_created ON songs (created_at);
CREATE INDEX idx_songs_genre ON songs (genre COLLATE NOCASE);

CREATE TABLE song_tags (
    song_id TEXT NOT NULL,
    name    TEXT NOT NULL,
    value   TEXT NOT NULL
);
CREATE INDEX idx_song_tags_song ON song_tags (song_id);
CREATE INDEX idx_song_tags_name ON song_tags (name, value COLLATE NOCASE);
-- Smart playlist rules look up one song's tag by name and value
-- (`EXISTS ... WHERE t.song_id = s.id AND t.name = ? AND t.value = ?`).
-- Without this index SQLite walks every tag with that name for each song,
-- which is quadratic on a large library.
CREATE INDEX idx_song_tags_lookup ON song_tags (song_id, name, value COLLATE NOCASE);

CREATE TABLE playlists (
    rid        INTEGER PRIMARY KEY,
    id         TEXT NOT NULL UNIQUE,
    name       TEXT NOT NULL,
    public     INTEGER NOT NULL DEFAULT 0,
    owner      TEXT,
    comment    TEXT,
    song_count INTEGER NOT NULL DEFAULT 0,
    duration   REAL NOT NULL DEFAULT 0,
    created_at TEXT,
    updated_at TEXT,
    -- Smart playlists keep their rules next to the playlist, so the app can
    -- open the editor without asking the server again. `rules` is the
    -- server's JSON.
    smart      INTEGER NOT NULL DEFAULT 0,
    rules      TEXT
);

CREATE TABLE playlist_songs (
    playlist_id TEXT NOT NULL,
    position    INTEGER NOT NULL,
    song_id     TEXT NOT NULL,
    PRIMARY KEY (playlist_id, position)
);
CREATE INDEX idx_playlist_songs_song ON playlist_songs (song_id);

CREATE TABLE sync_state (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE artwork_cache (
    cover_id  TEXT NOT NULL,
    size      INTEGER NOT NULL,   -- longest edge in pixels; 0 is the original
    path      TEXT NOT NULL,
    bytes     INTEGER NOT NULL,
    last_used INTEGER NOT NULL,   -- logical clock: highest value is most recent
    PRIMARY KEY (cover_id, size)
);
CREATE INDEX idx_artwork_lru ON artwork_cache (last_used);

CREATE TABLE outbox (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    kind       TEXT NOT NULL,
    payload    TEXT NOT NULL,
    subject_id TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    attempts   INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_outbox_subject ON outbox (subject_id);

-- The contract view for smart playlists. Column names are fixed by SCHEMA.md.
CREATE VIEW smart_songs AS
SELECT
    s.id, s.library_id, s.title, s.album, s.album_id, s.artist, s.artist_id,
    s.album_artist, s.genre, s.track_number, s.disc_number, s.disc_subtitle,
    s.year, s.date, s.original_year, s.original_date, s.release_year,
    s.release_date, s.size, s.compilation, s.created_at, s.updated_at,
    s.comment, s.lyrics, s.sort_title, s.sort_album, s.sort_artist,
    s.sort_album_artist, s.album_comment, s.catalog_number, s.path, s.suffix,
    s.duration, s.bitrate, s.bit_depth, s.sample_rate, s.bpm, s.channels,
    s.has_cover_art, s.play_count, s.last_played, s.rating, s.rated_at,
    s.loved, s.loved_at,
    COALESCE(al.rating, 0)      AS album_rating,
    COALESCE(al.loved, 0)       AS album_loved,
    COALESCE(al.play_count, 0)  AS album_play_count,
    al.last_played              AS album_last_played,
    COALESCE(ar.rating, 0)      AS artist_rating,
    COALESCE(ar.loved, 0)       AS artist_loved,
    s.mbz_recording_id, s.mbz_release_track_id, s.mbz_album_id,
    s.mbz_album_artist_id, s.mbz_artist_id, s.mbz_release_group_id,
    s.rg_track_gain, s.rg_track_peak, s.rg_album_gain, s.rg_album_peak
FROM songs s
LEFT JOIN albums al ON al.id = s.album_id
LEFT JOIN artists ar ON ar.id = s.artist_id
WHERE s.missing = 0;

-- Full text search. One table per entity, rowid = the entity's rid.
CREATE VIRTUAL TABLE songs_fts USING fts5(
    title, artist, album, album_artist, genre,
    tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3'
);
CREATE VIRTUAL TABLE albums_fts USING fts5(
    name, artist, genre,
    tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3'
);
CREATE VIRTUAL TABLE artists_fts USING fts5(
    name,
    tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3'
);
CREATE VIRTUAL TABLE playlists_fts USING fts5(
    name,
    tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3'
);

CREATE TRIGGER songs_fts_ai AFTER INSERT ON songs WHEN new.missing = 0 BEGIN
    INSERT INTO songs_fts (rowid, title, artist, album, album_artist, genre)
    VALUES (new.rid, new.title, new.artist, new.album, new.album_artist, new.genre);
END;
CREATE TRIGGER songs_fts_au AFTER UPDATE OF title, artist, album, album_artist, genre, missing ON songs BEGIN
    DELETE FROM songs_fts WHERE rowid = old.rid;
    INSERT INTO songs_fts (rowid, title, artist, album, album_artist, genre)
    SELECT new.rid, new.title, new.artist, new.album, new.album_artist, new.genre
    WHERE new.missing = 0;
END;
CREATE TRIGGER songs_fts_ad AFTER DELETE ON songs BEGIN
    DELETE FROM songs_fts WHERE rowid = old.rid;
END;

CREATE TRIGGER albums_fts_ai AFTER INSERT ON albums BEGIN
    INSERT INTO albums_fts (rowid, name, artist, genre)
    VALUES (new.rid, new.name, new.artist, new.genre);
END;
CREATE TRIGGER albums_fts_au AFTER UPDATE OF name, artist, genre ON albums BEGIN
    DELETE FROM albums_fts WHERE rowid = old.rid;
    INSERT INTO albums_fts (rowid, name, artist, genre)
    VALUES (new.rid, new.name, new.artist, new.genre);
END;
CREATE TRIGGER albums_fts_ad AFTER DELETE ON albums BEGIN
    DELETE FROM albums_fts WHERE rowid = old.rid;
END;

CREATE TRIGGER artists_fts_ai AFTER INSERT ON artists BEGIN
    INSERT INTO artists_fts (rowid, name) VALUES (new.rid, new.name);
END;
CREATE TRIGGER artists_fts_au AFTER UPDATE OF name ON artists BEGIN
    DELETE FROM artists_fts WHERE rowid = old.rid;
    INSERT INTO artists_fts (rowid, name) VALUES (new.rid, new.name);
END;
CREATE TRIGGER artists_fts_ad AFTER DELETE ON artists BEGIN
    DELETE FROM artists_fts WHERE rowid = old.rid;
END;

CREATE TRIGGER playlists_fts_ai AFTER INSERT ON playlists BEGIN
    INSERT INTO playlists_fts (rowid, name) VALUES (new.rid, new.name);
END;
CREATE TRIGGER playlists_fts_au AFTER UPDATE OF name ON playlists BEGIN
    DELETE FROM playlists_fts WHERE rowid = old.rid;
    INSERT INTO playlists_fts (rowid, name) VALUES (new.rid, new.name);
END;
CREATE TRIGGER playlists_fts_ad AFTER DELETE ON playlists BEGIN
    DELETE FROM playlists_fts WHERE rowid = old.rid;
END;
