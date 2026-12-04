-- Smart playlist rules look up one song's tag by name and value
-- (`EXISTS ... WHERE t.song_id = s.id AND t.name = ? AND t.value = ?`).
-- Without this index SQLite walks every tag with that name for each song,
-- which is quadratic on a large library.
CREATE INDEX idx_song_tags_lookup ON song_tags (song_id, name, value COLLATE NOCASE);
