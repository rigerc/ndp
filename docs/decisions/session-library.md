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

## What other clients do

Read on 4 December 2026 from Sonora, navidrome-rs, subsonic-duplicates and
Hiphile, with muscx and smyx checked for how they talk to a server.

| Project | Catalog | Bulk read | Refresh | Smart playlists |
| --- | --- | --- | --- | --- |
| Sonora | `Vec`s in memory, no DB | `getAlbumList2` 500 a page + `search3("")` 500 a page | when a shelf loads, or on request | `/api/playlist`, gated to Navidrome ≥ 0.64 |
| navidrome-rs | none; per-screen calls | albums 500 a page; tracks on `getAlbum` when an album opens | when a screen loads | none |
| subsonic-duplicates | `Vec` in memory | `search3("")` 500 a page, stops on a short page | one-shot | none |
| Hiphile | SQLite file per server, `generation` column | albums and artists 500 a page; album songs fetched lazily and flagged `songs_cached` | `getScanStatus`, 24 h stale fallback | none |
| Segue (this plan) | SQLite `:memory:` | albums per folder + one unscoped `search3` | connect, manual, own changes | `/api/playlist`, gated |

Sonora is the closest prior art: it keeps no server catalog on disk, each
shelf loads its parts from the provider into memory, and a reload re-reads the
server. It has no delta, prune, cursor or outbox, and its request count for
this library is about 230 per reload.

Hiphile shows the other end: a SQLite file per server, a `generation` column
instead of a delete pass, and album songs cached only when an album is opened.
Its catalog outlives a session; we take the schema and the lazy idea without
the file.

We keep SQL where Sonora keeps `Vec`s. The screens already speak in sorts,
filters, facets and smart-playlist rules, and those are SQL-shaped. Replacing
SQLite with hand-written Rust collections would mean rebuilding query, search,
facets and the smart evaluator for no user-visible gain. An in-memory SQLite
database gives the same behavior with no file.

### What we take from them

- **`search3` is the right song source.** It carries `playCount`, `userRating`
  and the OpenSubsonic tags, which `getAlbum` omits on some servers
  (subsonic-duplicates makes the same call for the same reason).
- **Only an empty page ends a walk.** Sonora's `Paged` also tracks ids and
  stops when a page repeats, which catches a server that ignores `offset`; the
  loader does both.
- **Gate smart playlists on the server.** Sonora only offers editing on
  Navidrome ≥ 0.64, the contract it verified, and maps 401/403/404/409/422 to
  specific messages. Segue should do the same instead of assuming `/api`.
- **Chunk big playlist writes.** Sonora sends playlist ids as a form body when
  the server lists `formPost`, because a long list overflows a GET URL. Segue
  drops `formPost`, so adding songs must batch ids; 150 per request keeps the
  URL under the 8 KB a proxy such as nginx accepts, the ceiling Sonora uses
  for its subtitle lookups.
- **Do not take the fork.** Sonora runs `sonorahq/opensubsonic-rs` because it
  needs several `musicFolderId` values in one request. Paging albums per
  folder (below) avoids that patch and keeps the upstream crate.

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

### Generating a client instead

`cargo-progenitor` 0.17.0 (OpenAPI 3.0, reqwest 0.13) was tried on 4 December
2026. It produces a compiling client, but not one that fits either API:

| Spec | Result | Why not |
| --- | --- | --- |
| OpenSubsonic `openapi/openapi.json` (87 paths) | bundles to a 443 KB document; generates a 19,586-line crate that compiles | auth is not generated (the `u`/`t`/`s`/`apiKey` query parameters are left to `ClientHooks`); a failed call is an HTTP 200 response enum variant, not `Err`; one `musicFolderId`; every path is emitted twice for GET and POST |
| Navidrome `api/bundled/openapi.json` (10 `/api/v1` paths) | generates a 1,588-line crate that compiles | `bearerAuth` is ignored, so token handling is still hand-written; our v1 client is 439 lines and covers the four calls we make |
| Navidrome native `/api` | no specification exists | nothing to generate from |

Two practical costs on top: the OpenSubsonic spec must be bundled first (it is
split into relative `$ref` files), and `cargo-progenitor` needs a nightly
rustfmt because its formatter settings use unstable options.

Keep `opensubsonic` for `/rest` and the hand-written v1 and native clients. If
a spec-driven client is ever wanted, generate it once as a vendored crate (not
in `build.rs`), prune the POST paths, and add the auth and envelope-to-error
wrapper that generation cannot supply.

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
2. `getArtists` once, unscoped. Artists carry no library id; the views scope
   them through their albums and songs.
3. `getAlbumList2(alphabeticalByName)`, 500 a page, once per selected folder,
   so every album row carries the right `library_id`.
4. `search3("")`, 500 a page, `artistCount=0`, `albumCount=0` → songs. One
   unscoped pass when every folder is selected; one pass per folder when the
   account is scoped to a subset. Each song takes its `library_id` from its
   album, which step 3 already wrote. Tags come from `genres`, `moods` and
   `displayComposer`, so smart rules on genre, mood and composer work without
   the native listing. This needs an OpenSubsonic server that answers an empty
   query with the whole library, as Navidrome does; a plain Subsonic server
   without it cannot be read in bulk and is out of scope for now.
5. `getPlaylists`, then `getPlaylist` per playlist → playlists and entries.
6. `/api/playlist` when the native API answers → `smart` flag and rules.
7. One SQL pass to fill album `size` and recompute `song_count`/`duration`, as
   today's `refresh_album_totals` does.

Each page is upserted as it arrives, so the sidebar counts and the first rows
appear while later pages are still loading. On a failure the load stops, keeps
what arrived, and reports the error with a Retry action.

Request budget for 97,574 songs and 14,635 albums in two folders:

| Call | Requests |
| --- | --- |
| folders | 1 |
| artists | 1 |
| `getAlbumList2`, per folder | 60 |
| `search3`, unscoped | 196 |
| playlists | 1 + one per playlist |
| smart rules | 1 |
| **total** | **~260 + playlists** |

A subset of folders means `search3` per folder instead of one pass; two
folders then cost about 450 requests. That is still more than 50× fewer than
the 14,900 requests the first implementation made, and close to Sonora's
shape.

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

Editing is offered only when the server is a Navidrome that answers
`/api/playlist`; Sonora gates the same feature at 0.64, the contract it
verified. A refusal is shown as what it is: 401 the sign-in, 403 someone else's
playlist, 404 a deleted one, 409 a server-managed playlist, 422 rules the
server could not read. When the API is missing, the editor still previews and
exports `.nsp`, but saving goes through the export path.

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
the Docker fixture: token auth, API key auth, `search3` with moods,
`getAlbumList2` per folder, playlists, cover bytes, stream URL through the
existing `stream-download` reader.

*Done when* the harness loads the fixture's 40 songs and plays one through the
crate's `stream_url`; it confirms the workspace's rustls provider matches the
crate's default feature (both aws-lc-rs here), that `search3` carries
`playCount`/`userRating`, and that per-folder album pages give each song the
right library id on 0.65.0 and 0.64.2. A notes file records the methods and the
gaps (no native API, no `formPost`, one `musicFolderId` per request, no
`lastScan` in `ScanStatus`).

### R1 — Session library (M)

- `Library::session()` opens `:memory:` and creates the schema from one file.
- Remove file opening, reader pool, WAL, `sync_state`, `outbox`, prune and
  fingerprint methods.
- Delete `library/src/sync.rs` and its tests.
- Add `core/src/load.rs` with the paged loader, page retries, stall detection
  (an all-seen page stops the walk), per-folder album pages, the album join
  that fills `songs.library_id`, and end-of-load reconciliation.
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

- **Load time at startup.** ~260 sequential requests for two folders, ~450
  when a subset is scoped. Mitigation: pages land as they arrive, so the UI is
  usable early; measure and add two or three concurrent streams if needed. The
  SQLite writer stays single.
- **Library ids.** `search3` has no library id, so songs take theirs from
  their album, which means the album pages must load first. A song whose album
  is not in the list keeps the only selected library's id; with several
  folders it is logged and skipped rather than guessed.
- **Playlist writes without `formPost`.** Long id lists can pass a proxy's URL
  limit. Batch `songIdToAdd`/`songId` at 150 ids per request, under the 8 KB a
  proxy such as nginx accepts by default.
- **Memory.** SQLite plus FTS for 97k songs is the unknown. Measure in R1; if
  it is too large, drop the FTS tables and use the server's `search3` for the
  palette.
- **FTS build cost.** Triggers index every inserted row. If a full load spends
  seconds there, load with triggers off and build the FTS tables once at the
  end.
- **Crate maturity.** 0.7.x, one maintainer, and few published users: Sonora
  runs a fork for multi-folder requests, navidrome-rs and subsonic-duplicates
  wrap the crate, muscx and smyx hand-roll their own. Pin `0.7`, wrap it, keep
  the wire-mapping tests, and stay on upstream by paging albums per folder.
- **Lost fields.** No `updatedAt`, no arbitrary tags, no `sort_album` on
  `Child`. Rules on `datemodified` stop matching; custom tags outside
  genre/mood/composer are not visible to smart rules.
- **Product change.** Launching without a server now shows Connect instead of a
  stale library. This is the intended behavior; the release notes must say so.

## Spike results (R0)

Run on 4 December 2026 against the Docker fixture, `opensubsonic` 0.7.1 with
the crate's default `rustls` feature. The harness is
`crates/navidrome/tests/opensubsonic.rs`, an `#[ignore]`d test that reads
`NDP_NAVIDROME_URL`, `NDP_NAVIDROME_USER` and `NDP_NAVIDROME_PASSWORD` the same
way `crates/core/tests/e2e.rs` does:

```text
DOCKER_CONTEXT=default tool/navidrome-fixture.sh up --version X > /tmp/fixture.env
. /tmp/fixture.env
cargo test -p ndp-navidrome --test opensubsonic -- --ignored --nocapture
tool/navidrome-fixture.sh down
```

It passes on 0.65.0 and 0.64.2. The existing hand-written client is untouched;
the crate is added beside it so R3 can swap it.

### Methods exercised

`Client::new(url, Auth::token(user, pass))` + `with_client_name("Segue")`,
`ping`, `server_info`, `get_open_subsonic_extensions`, `get_scan_status`,
`get_music_folders`, `get_album_list2(AlbumListType::AlphabeticalByName,
&AlbumListOptions)`, `search3("", &Search3Options)`, `set_rating`, `scrobble`,
`get_playlists(None)`, `get_cover_art(id, Some(300))`, `stream_url` and
`stream`. `Auth::api_key("k").params()` is checked for `("apiKey", "k")` in a
second, non-ignored unit test so it runs without Docker.

### Fixture counts

| Fact | 0.65.0 | 0.64.2 |
| --- | --- | --- |
| `server_info().server_version` | `0.65.0 (b2debbb3)` | `0.64.2 (10114574)` |
| `server_type` / `open_subsonic` | `navidrome` / true | `navidrome` / true |
| OpenSubsonic extensions | 8, including `apiKeyAuthentication` | 7, without `apiKeyAuthentication` |
| Music folders | 2: `Music Library` (1), `Archive` (2) | same |
| Albums per folder | 4 + 4 = 8 | same |
| `search3("")` pages | one page of 40, then empty | same |
| Songs, all joined to an album page | 40 | 40 |
| Moods | 10 `Calm`, 5 `Upbeat` | same |
| `playCount` / `userRating` on a fresh library | 0/40, 0/40 (`None`) | same |
| After `setRating(4)` + `scrobble` | `playCount=1`, `userRating=4` | same |
| `get_playlists(None)` | empty `Vec` | same |
| `get_cover_art(.., Some(300))` | 69,228 bytes, not JSON | 69,228 bytes, not JSON |
| `stream_url` + `stream` | non-empty, not JSON | same |

Every song's `album_id` was present in the per-folder album map, so the loader
can assign each song its `library_id` from its album without guessing.

One correction to the expected shape: Navidrome omits `playCount` and
`userRating` while they are zero, and both are `Option` in the crate. A fresh
fixture therefore has `None` everywhere; after rating and scrobbling one song
through the same client, `search3` returns `Some(1)` and `Some(4)` for it. The
fields are carried, but the loader must treat `None` as zero.

### TLS provider

`cargo tree -i aws-lc-rs --locked` resolves `aws-lc-rs` 1.19.0 through
`rustls` 0.23.48 → `hyper-rustls` → `reqwest` 0.13.5 → `opensubsonic` 0.7.1.
`cargo tree -i ring --locked` shows `ring` 0.17.14 only under `rcgen` 0.14.10
in `ndp-remote`. The crate's default `rustls` feature is `reqwest/rustls`, the
same provider this workspace already uses, so no feature change is needed and
`rustls-no-provider` is not used.

### Gaps confirmed

- **No native `/api`.** Unchanged: `native.rs` still has to keep
  `/api/playlist` and its rules field.
- **No `formPost`.** The crate only issues GET requests. Navidrome accepts
  them, so the decision to drop `formPost` stands.
- **One `musicFolderId` per request.** `get_album_list2` and `search3` take a
  single `Option<String>`; there is no multi-folder parameter. Paging albums
  per folder, as the plan does, avoids the fork Sonora carries.
- **`ScanStatus` has no `lastScan`.** The type is only `scanning` and
  `count`; `get_scan_status` returns `ScanStatus { scanning: false,
  count: Some(40) }` after the fixture scan. No refresh gate is needed.
- **`MusicFolder.id` is `i64`.** The loader has to stringify it for
  `musicFolderId`, which takes `impl Into<String>`.
- **0.64.2 does not advertise `apiKeyAuthentication`.** The extension appears
  only on 0.65.0, so the R3 rule (use a key only when the server lists it)
  already produces the right behavior on both versions.
