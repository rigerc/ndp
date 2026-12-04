# Session library: no local catalog

Status: decided on 4 December 2026. Supersedes [library scanning](library-scan.md).

## Decision

Segue stops keeping a library on disk. The catalog lives for the length of a
session in an **in-memory SQLite database**, filled from the server when the
account connects and reloaded on request. Nothing about the library is written
to disk; signing out or quitting throws it away.

The `/rest` surface moves to the [`opensubsonic`](https://crates.io/crates/opensubsonic)
crate (0.7.1). The hand-written Subsonic client, the sync engine, the outbox and
the prune/watermark machinery are deleted. The native `/api` client stays only
for smart playlist rules.

The UI keeps its synchronous queries, sorts, facets, FTS search and smart
playlist preview, because the in-memory database has the same schema and the
same `Library` methods. Only the thing that fills it changes.

Four choices settle the edges: the catalog is in-memory SQLite, artwork stays
in a disk cache, smart playlists keep using Navidrome's own API, and there is
no refresh timer. Two smaller calls follow: `formPost`-only servers are out of
scope, and the crate is wrapped thinly rather than kept beside a second client.
All six are recorded under [decisions taken](#decisions-taken).

## Why

The product no longer promises offline use or a local copy. That removes the
reason for the hardest parts of the current design:

| Requirement gone | Code that exists only for it |
| --- | --- |
| Read the library with the server down | `library.sqlite3`, path handling, read-only reader pool, WAL |
| Catch up after being offline | watermark, delta refresh, `getScanStatus` gate, album fingerprints |
| Survive an interrupted walk | full-walk cursor, page replay, backoff, partial markers |
| Queue writes made offline | `outbox` table, `core/src/outbox.rs`, retry worker |
| Keep deletions right | prune, short-listing guard, missing markers, 24 h full walk |

The current scan is correct for what it was asked to do, but it is a lot of
machinery for a stretch of time (minutes) that no longer has a user-facing
meaning.

A second reason is failure surface. The crash that started this work came from
walking a large `/api/song` table past offset 50,000 on Navidrome 0.64.2. A
session load can use the standard `search3` listing, which returns 200 at
offset 50,500 on the same version (measured against the fixture), and never
needs the native listing at all.

## What Sonora does

Sonora is the closest prior art: it keeps no server catalog on disk. Each
shelf loads its parts from the provider into memory, pages of 500, and a reload
re-reads the server. It has no delta, prune, cursor or outbox, and its request
count for this library is about 230 per reload.

We keep one thing Sonora does not need: SQL. The screens already speak in
sorts, filters, facets and smart-playlist rules, and those are SQL-shaped.
Replacing SQLite with hand-written Rust collections would mean rebuilding
query, search, facets and the smart evaluator for no user-visible gain. An
in-memory SQLite database gives the same behavior with no file.

## opensubsonic 0.7.1

Checked on 4 December 2026 against `M0Rf30/opensubsonic-rs` `main` and the
published 0.7.1 crate.

| Fact | Value |
| --- | --- |
| Version | 0.7.1, published 30 Nov 2026 |
| License | Apache-2.0 or MIT |
| MSRV / edition | 1.85 / 2024 (this workspace: 1.100 / 2024) |
| HTTP | `reqwest` 0.13, same major as this workspace |
| Runtime | runtime-agnostic async; no tokio dependency outside dev |
| Auth | `Auth::token`, `Auth::api_key`, `Auth::plain` |
| Client | `Clone`, `with_client_name`, `with_api_version`, `with_http_client` |
| Errors | `Error::Api` with `SubsonicErrorCode` (`NotFound`, `WrongCredentials`, `NotAuthorized`, …) |
| Coverage | ~80 endpoints, including every `/rest` call Segue makes |

Calls we need, all present:

| Segue call | Crate method |
| --- | --- |
| `ping`, server name/version | `ping`, `server_info` |
| OpenSubsonic extensions | `get_open_subsonic_extensions` |
| music folders | `get_music_folders` |
| album list | `get_album_list2` (+ `music_folder_id`) |
| album with songs | `get_album` |
| search | `search3` (+ `music_folder_id`) |
| artists | `get_artists` |
| playlists | `get_playlists`, `get_playlist`, `create_playlist`, `update_playlist`, `delete_playlist` |
| cover | `get_cover_art` (bytes), `cover_art_url` |
| stream | `stream_url`, `stream_chunked`, `get_transcode_stream_url` |
| lyrics | `get_lyrics_by_song_id`, `get_lyrics` |
| scrobble / now playing | `scrobble`, `report_playback` |
| star / rating | `star`, `unstar`, `set_rating` |
| play queue | `get_play_queue`, `save_play_queue` |

Gaps and how the plan handles them:

1. **No native `/api`.** Smart playlist rules live only there. Keep
   `crates/navidrome/src/native.rs` for `/api/playlist` create/update/delete and
   the rules field. Everything else leaves it.
2. **`ScanStatus` has only `scanning` and `count`.** The gate on `lastScan` is
   not needed once there is no refresh timer; the session load runs on connect
   and on request. Ignore the gap for now.
3. **No `formPost`.** Segue currently posts credentials when the server lists
   the extension. Navidrome accepts GET; drop `formPost` and say so in the
   account settings help.
4. **No retry or backoff.** The crate is one request per call. Wrap page reads
   in a small retry helper (three attempts, 250 ms × attempt), the same policy
   the native client uses today.
5. **Young crate.** 0.7.x, single maintainer, twelve stars. Pin the minor
   version and keep our wrapper thin so a fork or a return to the old client is
   a contained change.
6. **Smaller model differences.** `AlbumId3.duration` is integer seconds,
   `Child` has no `sort_album`/`sort_artist`, and there is no `updatedAt` on
   Subsonic songs. Map what exists and leave the rest `NULL`. A smart rule on
   `datemodified` stops matching; `dateadded`, mood, genre and composer still
   work. This is listed as a feature delta below.

## Target architecture

```
Navidrome /rest  ──opensubsonic::Client──┐
Navidrome /api   ──native (playlists)───┤
                                        ▼
                              load.rs (paged, retried)
                                        │ upserts
                                        ▼
                         Library (SQLite, :memory:, session)
                                        │
                     core queries ──────┴──────► app views, remote, smart
```

### The load

1. `getMusicFolders` → libraries.
2. `getArtists` (one call per selected folder, or one when unscoped) → artists.
3. `getAlbumList2(alphabeticalByName)`, 500 a page → albums.
4. `search3("")`, 500 a page, `artistCount=0`, `albumCount=0` → songs. Song
   tags come from `genres`, `moods` and `displayComposer`; that keeps smart
   rules on genre, mood and composer working without the native listing.
   This needs an OpenSubsonic server that answers an empty query with the whole
   library, as Navidrome does; a plain Subsonic server without it cannot be
   read in bulk and is out of scope for now.
5. `getPlaylists`, then `getPlaylist` per playlist → playlists and entries.
6. `/api/playlist` when the native API answers → `smart` flag and rules.
7. One SQL pass to fill album `size` and recompute `song_count`/`duration`, as
   today's `refresh_album_totals` does.

Each page is upserted as it arrives, so the sidebar counts and the first rows
appear while later pages are still loading. On a failure the load stops, keeps
what arrived, and reports the error with a Retry action.

Request budget for 97,574 songs and 14,635 albums:

| Call | Requests |
| --- | --- |
| folders, artists | 2 |
| `getAlbumList2` | 30 |
| `search3` | 196 |
| playlists | 1 + one per playlist |
| smart rules | 1 |
| **total** | **~230 + playlists** |

That is about 65× fewer than the 14,900 requests the first implementation
made, and the same shape as Sonora.

### Refresh

- On connect and account change: load.
- On the user's Refresh action: reload.
- After a mutation that changes the listing (playlist create/delete, adding
  songs): reload the affected part, not the world.
- No timer. A session left open for days keeps what it loaded until the user
  refreshes; the account menu shows "Loaded 14:32" so that is visible.

A reload upserts into the live database and then deletes rows not seen in the
pass, in one transaction at the end, so the UI never goes blank. There is no
`missing` state to keep: a row that is gone is gone.

### Writes

The outbox is deleted. Ratings, loves and scrobbles talk to the server
directly:

- Love/rating: update the in-memory row, call the server, and on failure put
  the old value back and show the error. No retry queue.
- Scrobble: call `scrobble(submission=true)` from a background task; a failure
  is logged and dropped. Now-playing stays `submission=false`.
- Play counts: increment the in-memory row when the scrobble is submitted; the
  next reload takes the server's numbers.

### Smart playlists

`ndp-smart` stays as it is. It compiles rules to SQL and the preview runs
against the session database, so nothing changes in the editor. Creating and
updating a smart playlist still uses `/api/playlist`, because Subsonic has no
rules field.

### Artwork

Cover files are a derived cache, not library data. They stay on disk under the
existing cache directory, keyed by cover ID and size and decoded with `image`.
The cache is capped as it is today and cleared at startup, when the session
begins; covers are fetched again on demand.

### What is deleted

| File or module | Disposition |
| --- | --- |
| `crates/library/src/sync.rs` | deleted; replaced by `core/src/load.rs` |
| `crates/core/src/catalog.rs` | deleted; mapping moves into `load.rs` |
| `crates/core/src/sync.rs` | replaced by `core/src/load.rs` |
| `crates/core/src/outbox.rs` | deleted |
| `Library::open(path)`, `default_path`, reader pool, WAL | deleted; one in-memory connection |
| `sync_state`, `outbox` tables and their methods | deleted |
| `prune_songs`, `album_fingerprints`, `present_song_ids`, watermark helpers | deleted |
| `ndp_navidrome::subsonic` client, types, tests | deleted; replaced by the crate |
| `native.rs` song/scan queries | deleted; playlist calls stay |
| `SyncKind::Full/Incremental`, backoff keys, cursor keys | deleted |

Schema and `rusqlite` stay, because the session catalog is SQL. `rusqlite_migration`
can go too: with no old files to upgrade, the schema is created once from a
single `schema.sql`.

## Phases

Sizes follow the implementation plan: S under a day, M a few days, L a week.

### R0 — Crate spike (S)

Add `opensubsonic = "0.7"` to `ndp-navidrome`. Build a small harness against
the Docker fixture: token auth, API key auth, `search3` with moods, album list,
playlists, cover bytes, stream URL through the existing `stream-download`
reader.

*Done when* the harness loads the fixture's 40 songs and plays one through the
crate's `stream_url`; a `constants`/notes file records the exact methods and
the two gaps (no native, no `formPost`).

### R1 — Session library (M)

- `Library::session()` opens `:memory:` and creates the schema from one file.
- Remove file opening, reader pool, WAL, `sync_state`, `outbox`, prune and
  fingerprint methods.
- Delete `library/src/sync.rs` and its tests.
- Add `core/src/load.rs` with the paged loader, page retries, stall detection
  (an all-seen page stops the walk) and end-of-load reconciliation.
- Keep `upsert_*`, queries, FTS, smart SQL, artwork.

*Done when* a fixture load fills the same counts as today, a second load into
the same DB replaces rows without a blank screen, and no `library.sqlite3` is
created anywhere.

### R2 — Core rewiring (M)

- `Ctx` holds the session library and a `loading` flag; there is no `Syncer`.
- Connect and account switch start a load; sign-out drops the library.
- `SyncKind` becomes `LoadKind::{Initial, Refresh}`; sidebar phases are
  `folders → artists → albums → songs → playlists → ready`.
- Delete the outbox worker; writes call the server and roll back on failure.
- Scrobbles send directly; `record_play` is a session-row update.
- Playlist commands reload playlists instead of calling `refresh_playlists`
  through the old syncer.

*Done when* the app starts with no server and shows Connect, connecting loads
the library progressively, and a failed write shows an error and leaves the
old value.

### R3 — opensubsonic swap (M, can run beside R2)

- Replace `Server::subsonic()` with a thin wrapper around
  `opensubsonic::Client`.
- Map `opensubsonic::Error` into `CoreError`/`ndp_navidrome::Error`.
- Rebuild the client with `Auth::api_key` when the account has a key and the
  server lists `apiKeyAuthentication`; otherwise `Auth::token`.
- Pass our shared `reqwest::Client` through `with_http_client`.
- Port covers, lyrics, stream URL, scrobble, stars, ratings, queue.
- Delete the old client, wire types and tests; add mapping tests against the
  fixture's JSON.
- Keep `native.rs` for `/api/playlist`.

*Done when* the fixture e2e passes on 0.65.0 and 0.64.2 with only the crate for
`/rest`, and an account with an API key authenticates.

### R4 — UI and remote (S–M)

- "Syncing" becomes "Loading"; "Last synced" becomes "Loaded".
- Remove offline copy, offline banners and outbox mentions.
- Empty and error states: no library until the first load finishes.
- The remote answers "library not loaded" instead of serving an empty catalog.

*Done when* every screen renders from a fresh session and the phone remote
browses after the desktop finishes loading.

### R5 — Docs, tests, measurements (S)

- Replace `library-scan.md`'s guidance with this record; keep the old record
  marked superseded.
- Reconcile the implementation plan with what landed (2.3, 2.10, 3.1, 3.2,
  testing table, decisions).
- Measure on the real 97,574-song library: request count, load duration, RSS,
  and first-rows latency.
- Add a test that asserts no file appears under the data directory after a
  load.

## Test plan

| Layer | Test |
| --- | --- |
| `library` | in-memory schema; upsert and query parity with today's rows; no file created |
| `core::load` | page walk stops on empty page; stops on an all-seen page; retries a failed page; reconciliation deletes vanished rows |
| `core` | write-through rating rolls back on a server error; scrobble sends once; sign-out empties the catalog |
| `smart` | preview on a session database (unchanged) |
| fixture e2e | load, refresh, search, play, playlist create/delete, smart create/update, rating/love, queue save/restore — on 0.65.0 and 0.64.2 |
| performance | 100,000-song synthetic load: first rows under 1 s, full load under 30 s, RSS under 400 MB |

## Decisions taken

| Question | Decision |
| --- | --- |
| In-memory SQLite or a pure-Rust catalog? | **In-memory SQLite.** It keeps sorts, facets, FTS and the smart SQL with no rewrite; the database is a session cache, never a file. |
| Where does artwork live? | **Disk cache.** Keyed by cover ID and size, capped and cleared at startup. It is derived data, not the library. |
| Keep smart playlist editing? | **Yes, through Navidrome's API.** Rules are read from `/api/playlist` and written back there; previews still run over the session catalog with `ndp-smart`. Subsonic has no rules field, so dropping `/api` would make the feature read-only. |
| Refresh timer? | **No timer.** Load on connect, on the user's Refresh, and after a mutation that changes the listing. The account menu shows when the catalog was loaded. |
| `formPost`-only servers? | **Dropped.** Navidrome accepts GET; the account help says so. |
| A hand-written client as a fallback? | **No.** The wrapper stays thin and the crate is pinned; a fork is contained if 0.7 churns. |

## Risks

- **Load time at startup.** ~230 sequential requests. Mitigation: pages land as
  they arrive, so the UI is usable early; measure and add two or three
  concurrent streams if needed. The SQLite writer stays single.
- **Memory.** SQLite plus FTS for 97k songs is the unknown. Measure in R1; if
  it is too large, drop the FTS tables and use the server's `search3` for the
  palette.
- **FTS build cost.** Triggers index every inserted row. If a full load spends
  seconds there, load with triggers off and build the FTS tables once at the
  end.
- **Crate maturity.** 0.7.x, one maintainer. Pin `0.7`, wrap it, and keep the
  wire-mapping tests so a regression is visible.
- **Lost fields.** No `updatedAt`, no arbitrary tags, no `sort_album` on
  `Child`. Rules on `datemodified` stop matching; custom tags outside
  genre/mood/composer are not visible to smart rules.
- **Product change.** Launching without a server now shows Connect instead of a
  stale library. This is the intended behavior; the release notes must say so.
