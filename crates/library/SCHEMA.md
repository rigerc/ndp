# Library schema contract

`ndp-library` owns the SQLite schema. `ndp-smart` compiles smart playlist
rules to SQL against the **`smart_songs` view** and the tables listed under
"Other tables". Neither crate depends on the other for this contract; the
parity tests in package 3.6 check it.

## Value conventions

- Timestamps are ISO-8601 UTC text with a `Z` suffix, `YYYY-MM-DDTHH:MM:SSZ`,
  so they compare lexically. Missing values are `NULL`.
- Partial dates (`date`, `original_date`, `release_date`) are text as tagged:
  `YYYY`, `YYYY-MM` or `YYYY-MM-DD`.
- Booleans are `INTEGER` 0 or 1.
- `duration` is `REAL` seconds. `bitrate` is kbps. `sample_rate` is Hz.
- `rating` columns are 0 to 5 (0 means unrated).
- Text comparisons in rules are case-insensitive (`COLLATE NOCASE`).

## `smart_songs` view

One row per song that is not missing.

| Column | Type | Navidrome field |
| --- | --- | --- |
| `id` | TEXT | — |
| `library_id` | INTEGER | `library_id` |
| `title` | TEXT | `title` |
| `album` | TEXT | `album` |
| `album_id` | TEXT | — |
| `artist` | TEXT | `artist` |
| `artist_id` | TEXT | — |
| `album_artist` | TEXT | `albumartist` |
| `genre` | TEXT | `genre` (first genre; all genres are in `song_tags`) |
| `track_number` | INTEGER | `tracknumber` |
| `disc_number` | INTEGER | `discnumber` |
| `disc_subtitle` | TEXT | `discsubtitle` |
| `year` | INTEGER | `year` |
| `date` | TEXT | `date` |
| `original_year` | INTEGER | `originalyear` |
| `original_date` | TEXT | `originaldate` |
| `release_year` | INTEGER | `releaseyear` |
| `release_date` | TEXT | `releasedate` |
| `size` | INTEGER | `size` |
| `compilation` | INTEGER | `compilation` |
| `created_at` | TEXT | `dateadded` |
| `updated_at` | TEXT | `datemodified` |
| `comment` | TEXT | `comment` |
| `lyrics` | TEXT | `lyrics` |
| `sort_title` | TEXT | `sorttitle` |
| `sort_album` | TEXT | `sortalbum` |
| `sort_artist` | TEXT | `sortartist` |
| `sort_album_artist` | TEXT | `sortalbumartist` |
| `album_comment` | TEXT | `albumcomment` |
| `catalog_number` | TEXT | `catalognumber` |
| `path` | TEXT | `filepath` |
| `suffix` | TEXT | `filetype` |
| `duration` | REAL | `duration` |
| `bitrate` | INTEGER | `bitrate` |
| `bit_depth` | INTEGER | `bitdepth` |
| `sample_rate` | INTEGER | `samplerate` |
| `bpm` | INTEGER | `bpm` |
| `channels` | INTEGER | `channels` |
| `has_cover_art` | INTEGER | `hascoverart` |
| `play_count` | INTEGER | `playcount` |
| `last_played` | TEXT | `lastplayed` |
| `rating` | INTEGER | `rating` |
| `rated_at` | TEXT | `daterated` |
| `loved` | INTEGER | `loved` |
| `loved_at` | TEXT | `dateloved` |
| `album_rating` | INTEGER | `albumrating` |
| `album_loved` | INTEGER | `albumloved` |
| `album_play_count` | INTEGER | `albumplaycount` |
| `album_last_played` | TEXT | `albumlastplayed` |
| `artist_rating` | INTEGER | `artistrating` |
| `artist_loved` | INTEGER | `artistloved` |
| `mbz_recording_id` | TEXT | `mbz_recording_id` |
| `mbz_release_track_id` | TEXT | `mbz_release_track_id` |
| `mbz_album_id` | TEXT | `mbz_album_id` |
| `mbz_album_artist_id` | TEXT | `mbz_album_artist_id` |
| `mbz_artist_id` | TEXT | `mbz_artist_id` |
| `mbz_release_group_id` | TEXT | `mbz_release_group_id` |
| `rg_track_gain` | REAL | — |
| `rg_track_peak` | REAL | — |
| `rg_album_gain` | REAL | — |
| `rg_album_peak` | REAL | — |

## Other tables

- `song_tags(song_id TEXT, name TEXT, value TEXT)`: every tag value, one row
  per value. `name` is lower case (`genre`, `mood`, `grouping`, custom tags).
  A rule on a field that is not a `smart_songs` column matches through this
  table: `EXISTS (SELECT 1 FROM song_tags t WHERE t.song_id = s.id AND
  t.name = ? AND t.value ...)`.
- `playlists(id TEXT PRIMARY KEY, name TEXT, public INTEGER, ..., smart INTEGER, rules TEXT)`; `rules` is the server's JSON for a smart playlist.
- `playlist_songs(playlist_id TEXT, position INTEGER, song_id TEXT)`, used by
  `inPlaylist` and `notInPlaylist` (the value is `{"id": "<playlist id>"}`).

Queries alias the view as `s`. A library filter appends
`s.library_id IN (...)`.
