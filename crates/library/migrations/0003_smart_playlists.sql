-- Smart playlists keep their rules next to the playlist, so the app can open
-- the editor without asking the server again. `rules` is the server's JSON.
ALTER TABLE playlists ADD COLUMN smart INTEGER NOT NULL DEFAULT 0;
ALTER TABLE playlists ADD COLUMN rules TEXT;
