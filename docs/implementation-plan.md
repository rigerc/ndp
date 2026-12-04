# Implementation plan: Segue desktop player and Android remote

Dec 3, 2026

This plan turns the [architecture plan](plan-gpui-navidrome-desktop-player-with-android-remote.md)
and the [Segue mockups](mockups-v2/README.md) into ordered work packages. Each
package names the crates it touches, what it delivers, and how we know it is
done. Phases keep the five milestones from the architecture plan.

## Where we start

The repository already covers most of milestone 1:

| Done | Where |
| --- | --- |
| Nine-crate Cargo workspace with pinned `gpui-kit` 0.12.0 | `Cargo.toml`, `crates/*` |
| CI on Ubuntu, macOS and Windows, plus the Flutter job | `.github/workflows/ci.yml` |
| Check that only `app` and `ui` reach GPUI | `tool/check-gpui-boundary.py`, run by `tool/verify.sh` |
| An empty desktop window titled from `project.json` | `crates/app/src/main.rs`, `crates/ui/src/lib.rs` |
| Flutter shell with localization and tests | `android/lib/main.dart` |
| `ndp-audio` at `opt-level = 3` in debug | root `Cargo.toml` |

Every library crate is an empty `lib.rs` with staged dependencies. `ndp-remote`
and `ndp-smart` have no dependencies yet.

## Changes to the architecture plan

The workspace and the mockups have moved on from the supplied plan in four
places. This plan follows the workspace.

1. **Android is Flutter, not Kotlin and Compose.** The remote API client is
   generated as Dart (`openapi-generator`, `dart-dio`) instead of Kotlin. The
   media session uses `audio_service` with remote playback info, so the lock
   screen and volume keys drive the desktop. The phase 4 spike confirmed this
   and added one step: the app plays a one-second silent clip so Android
   sends it the media buttons (see
   [the decision record](decisions/android-media-session.md)).
2. **`souvlaki` replaces `mpris-server`.** The `platform` crate already uses
   `souvlaki` with its `zbus` backend, which provides MPRIS on Linux. One crate
   covers all three systems.
3. **Pairing has a typed code as well as a QR code.** The mockups show a
   six-digit code (`482 913`) next to the QR code and a list of desktops found
   on the network. Package 4.3 adds a proof that ties the typed code to the
   certificate, and the user confirms a short fingerprint on both screens
   before the phone sends it.
4. **The product name is Segue.** The mockups and brand kit use it, but
   `project.json` still says "Navidrome Desktop Player". Package 1.2 updates
   `project.json`, and every view reads the name from there.
5. **There is no local library copy.** The supplied plan kept the catalog on
   disk for offline use and smart previews. Segue reads it from the server into
   an in-memory session catalog instead, so there is no sync, prune, outbox or
   offline mode. Smart previews still run locally against that session copy.
   Package 2.3 and [the decision record](decisions/session-library.md) carry
   the details.

## Screens to build

Each screen in the mockups maps to one view and one phase. Screens marked *not
in mockups* are needed but have no design yet; they reuse the existing
components.

| Screen | Mockup route | View | Data | Phase |
| --- | --- | --- | --- | --- |
| Shell: sidebar, top bar, player bar, queue panel | all desktop routes | `app::shell` | playback, queue, sync status, playlists | 2 |
| Server sign-in *(not in mockups)* | — | `app::views::connect` | probe, login | 2 |
| Home | `#home` | `app::views::home` | featured album, recently added, smart playlists | 2 |
| Albums | `#albums` | `app::views::albums` | album grid, filters, sort | 2 |
| Songs | `#songs` | `app::views::songs` | virtual table, column picker, sort | 2 |
| Search palette | `#search` | `app::views::search` | FTS5 and fuzzy search | 2 |
| Now Playing | `#now-playing` | `app::views::now_playing` | cover, love, rating, synced lyrics, audio quality | 2 (love, rating and lyrics in 3) |
| Smart playlist editor | `#smart-playlist` | `app::views::smart_playlist` | rule tree, live preview, save | 3 |
| Phone remote settings | `#settings` | `app::views::remote_settings` | toggle, QR, code, devices | 4 |
| Account and library settings *(not in mockups)* | — | `app::views::settings` | grants, libraries, output, ReplayGain | 3 |
| Phone: Now playing | `#phone-playing` | `android/lib/features/playing` | state stream, transport, queue, lyrics | 4 |
| Phone: Library | `#phone-library` | `android/lib/features/library` | search, playlists, albums, artists, mini player | 4 |
| Phone: Add a desktop | `#phone-pair` | `android/lib/features/pairing` | scanner, code entry, mDNS list | 4 |

Details from the mockups that each view must keep:

- The top bar breadcrumb starts with the library filter (**All libraries**), so
  multiple libraries live there.
- The sidebar shows the library's loading status at the bottom and lists smart
  playlists, including ones saved in this session.
- The queue panel appears only on Home and Now Playing. It shows **After this
  album** when a source continues the queue.
- The player bar shows the output device (**Desk DAC**) next to the volume.
- The search palette opens with Ctrl+K or Cmd+K. It has result tabs (All,
  Songs, Albums, Artists, Playlists), arrow-key selection, and three actions:
  Enter plays, Ctrl+Enter plays next, Shift+Enter adds to the queue.
- The Songs table can hide columns, sorts by clicking a header, and highlights
  the playing song. Its column choice persists.
- Albums filter by genre, decade, format and 24-bit, and sort by recently
  added, title or year.
- The seek bar is a waveform of bars. Version 1 draws bars seeded from the song
  ID; real peaks are a phase 5 option.

## Core design

These decisions shape every phase, so they are fixed before phase 2 starts.

### Command bus and state

`ndp-core` owns one Tokio multi-thread runtime and one command loop. The UI and
the remote server hold a `CoreHandle`:

```rust
pub struct CoreHandle {
    commands: tokio::sync::mpsc::Sender<Envelope>,
    state: StateWatchers,              // one watch::Receiver per slice
    events: tokio::sync::broadcast::Sender<Event>,
}

pub enum Command {
    Player(PlayerCommand),             // play, pause, toggle, next, previous, seek, volume, mode
    Queue(QueueCommand),               // add next or last, remove, move, replace from a source
    Song(SongCommand),                 // love, rate
    Library(LibraryCommand),           // reload, set library filter
    Playlist(PlaylistCommand),         // create, update, delete, export .nsp
    Output(OutputCommand),             // select device
    Remote(RemoteCommand),             // enable, new pairing code, revoke device
}
```

- **State slices:** `Playback` (play state plus a position anchor: position,
  instant, rate), `NowPlaying`, `Queue` (with a version number), `Library`
  (sync status, libraries, filter), `Settings`, `Account`, `Remote`.
- **Events carry a sequence number** assigned in `core`. The last 512 events
  stay in a ring buffer, so the remote server's `?since=<seq>` replay is a read
  of that buffer, not a second implementation.
- Every command returns `Result<_, CoreError>`. `CoreError` is a `thiserror`
  enum that both the UI and the remote server's `problem+json` mapping use.

### GPUI bridge

The `app` crate has a `bridge` module. It spawns a foreground task that awaits
the core's watch and broadcast receivers (they work without a Tokio context)
and updates GPUI entities. Position updates reach views at most four times a
second. Views draw the playhead from the anchor between updates, following the
frame budget lessons from Mélodie and kōan. Tests drive the bridge with
`run_until_parked`, as Hiphile's `gpui-host` does.

### Crate dependency order

```text
smart ──► library ──► core ◄── audio
              ▲        ▲  ▲
navidrome ────┘        │  └── platform
                       │
          ui ◄── app ──┴── remote
```

`smart` depends on nothing in the workspace. `library` uses `smart` to compile
rules to SQL. `core` composes `navidrome`, `library`, `audio` and `platform`.
`remote` depends only on `core`. `app` wires `core`, `remote`, `platform` and
`ui` together.

## Phase 1: Foundations (finish)

| # | Package | Crates | Size |
| --- | --- | --- | --- |
| 1.1 | Engine benchmark | `app` | S |
| 1.2 | Segue identity and design tokens | `ui`, `project.json` | M |
| 1.3 | Navidrome test fixture | `tool/`, CI | M |

**1.1 Engine benchmark.** Add a `--bench-view` flag that opens a 50,000-row
virtual list and a 2,000-cover grid. Scroll each for 30 seconds under
`gpui-pre` and then `gpui-fast`, and record frame times and idle CPU on all
three systems. Write the result and the chosen engine to
`docs/decisions/gpui-engine.md`.
*Done when* the decision record exists and the chosen feature is set in
`crates/app/Cargo.toml`.

**1.2 Segue identity and design tokens.** Set `project.json` `name` to Segue.
Port `mockups-v2/assets/segue/tokens.css` and the colors in `styles.css` to
`ui::theme` as Rust constants. Bundle Inter and its license through the app's
asset source. Convert the icon paths in `mockups-v2/library.js` to SVG files
under `crates/ui/assets/icons/`. Build the shared components with a gallery
view behind `--gallery`: `IconButton`, `ActionButton`, `TrackMeta`, `Cover`,
`Transport`, `VolumeSlider`, `WaveSeek`, `AlbumCard`, `PlaylistRow`,
`FilterBar`, `Panel`, `DeviceRow`, `Dialog`, `Tabs`, `StarRating`.
*Done when* the gallery matches the mockups side by side, in dark mode, at
100% and 200% scale.

**1.3 Navidrome test fixture.** Add `tool/navidrome-fixture.sh`. It generates a
small tagged library with `ffmpeg` (about 40 short tracks across 8 albums, two
libraries, some 24-bit FLAC, Opus, and one file Symphonia cannot decode),
starts a pinned Navidrome image in Docker, creates an admin user, and prints
the URL. A CI job on Linux runs integration tests against the two latest
Navidrome releases. Integration tests skip unless `NDP_NAVIDROME_URL` is set.
*Done when* `cargo test -p ndp-navidrome -- --ignored` passes against both
versions in CI.

**Exit:** the engine choice is written down, and the component gallery matches
the mockups.

## Phase 2: Playing music

| # | Package | Crates | Size | Needs |
| --- | --- | --- | --- | --- |
| 2.1 | Navidrome clients and capability probe | `navidrome` | L | 1.3 |
| 2.2 | Accounts and credentials | `platform`, `core` | M | 2.1 |
| 2.3 | Session library and loader | `library`, `core`, `navidrome` | L | 2.1 |
| 2.4 | Search | `library` | M | 2.3 |
| 2.5 | Audio engine | `audio` | XL | — |
| 2.6 | Queue and playback controller | `core` | L | 2.5 |
| 2.7 | Core facade and GPUI bridge | `core`, `app` | M | 2.6 |
| 2.8 | Desktop shell and views | `ui`, `app` | XL | 1.2, 2.7 |
| 2.9 | Media keys and Now Playing | `platform` | M | 2.7 |
| 2.10 | Scrobbling and now playing | `core`, `navidrome` | S | 2.6 |

**2.1 Navidrome clients.** Three clients behind one `Server` type:

- `subsonic`: wraps the `opensubsonic` crate for `/rest`. Authenticates with
  `apiKey` when the account has a key and the server lists the extension,
  otherwise with a salted token. Servers that only accept POST are out of
  scope; Navidrome accepts GET.
- `native`: `/api` behind a `NativeApi` trait with back-off. Each call returns
  `Unavailable` instead of an error the app must handle, so a server change
  turns off a feature.
- `v1`: `/api/v1` types written from `docs/api-1.json`. Every enum keeps an
  `Unknown(String)` variant.

`Server::probe` calls `GET /api/v1/server`, falls back to Subsonic `ping` on
404, then merges `/api/v1/capabilities` and `getOpenSubsonicExtensions` into a
`Capabilities` struct. Features check `Capabilities`, never the version.
*Done when* probe, login, `getAlbumList2`, `getAlbum`, `search3`, `stream` and
`getCoverArt` pass against the fixture, and a wiremock test shows a 404 from
`/api/v1` falls back cleanly.

**2.2 Accounts and credentials.** Create one API v1 grant per device, named
after the host. Store the grant secret and the Subsonic credential in the OS
keychain through `keyring`. The account record (server URL, user, grant ID) is
kept in the settings file under the `directories` config path. Answer the open
question in the architecture plan: test whether a grant secret authenticates
`/rest` and `/api`, and record the answer in `docs/decisions/`.
*Done when* the app restarts without asking for a password on all three
systems.

**2.3 Session library and loader.** The catalog lives in an in-memory SQLite
database for the length of a session; nothing is written to disk. A load reads
folders and artists, pages `getAlbumList2` 500 at a time for every folder the
account can see so each album carries its library id, then reads songs with
one unscoped `search3` and an empty query, 500 a page; each song takes its
library id from its album. The library filter is a local SQL filter, never a
narrower load. Song tags come from `genres`, `moods` and `displayComposer`, so
smart rules on genre, mood and composer work without the native listing. Each
page lands as it arrives and fills the sidebar; a reload upserts and then
drops rows the server no longer has, in one final transaction, so the screen
never blanks. A load runs when the account connects and when the user asks for
one; there is no refresh timer. There is no delta, prune, cursor, watermark,
outbox or 15-minute tick. About 260 requests for 97,000 songs in two folders,
and the `/rest` calls move to the `opensubsonic` crate. The architecture, the
crate evaluation, the comparison with other clients and the phases are in
[the decision record](decisions/session-library.md). Artwork goes to a disk
cache keyed by cover ID and size, decoded with `image`, capped and cleared at
startup.
*Status:* implemented on 5 December 2026. Measured on a synthetic 100,000-song
load: 3.3 s and 169 MB RSS over 223 pages; first rows appear while later pages
load. *Done when* a 100,000-song server fills a fresh session in under 30
seconds and under 400 MB, a reload never shows an empty library, no
`library.sqlite3` is created, and launching without a server shows Connect
instead of a stale catalog.

**2.4 Search.** An FTS5 table over title, artist, album and genre, updated by
triggers. The search palette queries FTS5 for prefix matches, ranks the top
results with `nucleo`, and groups them as Songs, Albums, Artists and
Playlists. Every query takes the library filter.
*Done when* a query returns in under 20 ms on a generated 100,000-song
database, and search only reads the session catalog.

**2.5 Audio engine.** Threads, not async:

- A **decode thread** opens a source, probes it with Symphonia, resamples with
  `rubato` when the file rate differs from the device rate, applies
  ReplayGain, and writes `f32` frames to an `rtrb` ring buffer.
- The **cpal callback** reads the ring buffer and writes silence on underrun.
  It never allocates or locks.
- **Sources** are `stream-download` over `/rest/stream`, with a temp-file
  store so seeking works. When the probe fails, the source retries once with
  server transcoding (`format=flac`, or `mp3` for lossy files). Symphonia 0.6
  has no Opus decoder, so Opus files always take this path.
- **Gapless:** the controller hands over the next source before the current
  one ends. The decode thread opens it early and writes its frames straight
  after the last frame of the current track, trimming encoder delay and
  padding from the codec parameters.
- **Position** comes from frames the callback has consumed, sent as an anchor
  on play, pause, seek and track change.
- Output devices are listed and switched through cpal.

Test with a null output that consumes frames on a timer, so CI needs no sound
card.
*Done when* a gapless test album plays with no inserted silence (checked by
comparing rendered null-output frames with the concatenated decoded files),
seek lands within 50 ms, and a 44.1 kHz to 96 kHz change plays at the right
pitch on all three systems.

**2.6 Queue and playback controller.** The queue is a list of song IDs, a
current index, shuffle order and repeat mode, plus the source it came from
(album, playlist, smart playlist or search). Every change bumps the version and
emits a patch event. The controller turns queue and player commands into
engine calls, pre-loads the next track for gapless, and saves the queue with
`savePlayQueue` every 30 seconds and on exit. On start it offers to restore the
server's saved queue.
*Done when* property tests over random command sequences keep the queue,
shuffle order and current index consistent.

**2.7 Core facade and GPUI bridge.** Implement `CoreHandle`, the state slices,
the event ring buffer, and the `app::bridge` module described in Core design.
*Done when* a GPUI test sends `Player(Toggle)` and sees the view update after
`run_until_parked`.

**2.8 Desktop shell and views.** Build the shell, sign-in, Home, Albums, Songs,
Now Playing (cover, title and audio quality) and the search palette from the
Screens table. Album grids and the songs table use virtual lists. Home's
featured album is the most recently added album with artwork. Keyboard: Space
toggles playback, Ctrl or Cmd+K opens search, and arrow keys move through
lists.
*Done when* each view matches its mockup and the shell keeps 60 fps while
scrolling 100,000 songs.

**2.9 Media keys and Now Playing.** `souvlaki` with the window handle from GPUI
on Windows, MPRIS on Linux, and Now Playing on macOS. Media keys send the same
commands as the transport buttons. Artwork goes from the disk cache as a file
URL.
*Done when* play, pause, next and previous work from each system's media
controls.

**2.10 Scrobbling.** Send `scrobble` with `submission=false` when a track
starts and `true` after half its length or four minutes. A submission is one
call from a background task; there is no offline queue.
*Done when* a finished track appears in Navidrome's play history.

**Exit:** an album plays gapless on all three systems, and search works from
the session catalog.

## Phase 3: Navidrome depth

| # | Package | Crates | Size | Needs |
| --- | --- | --- | --- | --- |
| 3.1 | Ratings, loves and play counts | `core`, `library`, `app` | S | 2.8 |
| 3.2 | Playlists | `navidrome`, `library`, `app` | M | 2.8 |
| 3.3 | Synced lyrics | `navidrome`, `app` | S | 2.8 |
| 3.4 | Multiple libraries | `library`, `app` | S | 2.3 |
| 3.5 | Smart playlist model | `smart` | M | — |
| 3.6 | Rules to SQL | `smart`, `library` | M | 3.5, 2.3 |
| 3.7 | Smart playlist editor | `app` | L | 3.6 |
| 3.8 | Save and export | `navidrome`, `core` | M | 3.5 |
| 3.9 | Settings: account, libraries, output, ReplayGain | `app` | M | 2.2 |

**3.1 Ratings, loves and play counts.** Update the session row first so the
view changes at once, then call `star`, `unstar` and `setRating`. A failed
write puts the old value back and shows the error; there is no retry queue.
Play counts move when the scrobble is submitted and are corrected by the next
load. The love button and the five-star group on Now Playing come from the
mockup.

**3.2 Playlists.** Load regular playlists, show them in the sidebar, and add
"Add to playlist" to song and album menus. Create, update and delete call
`/rest`; add songs in batches of 150 so the URL stays under a proxy's limit,
and reload the playlist list after a change.

**3.3 Synced lyrics.** `getLyricsBySongId` when listed, otherwise
`getLyrics`. The current line follows the playhead anchor. Show "Lyrics are
unavailable for this track." when there are none, as the mockup does.

**3.4 Multiple libraries.** The breadcrumb's **All libraries** opens a picker.
The loader always reads every folder (albums per folder so each carries its
library id, songs unscoped) and the picker filters the session catalog
locally; it never narrows the load. The filter also applies to lists, search
and smart playlist preview, and is kept in settings.

**3.5 Smart playlist model.** Implement `Criteria`, `Expr`, `Field` and `Op`
from the architecture plan, with hand-written serde for Navidrome's
`{"op": {"field": value}}` shape. Keep a field catalog grouped for the picker,
with a value type for each field (text, number, date, boolean, rating,
playlist). Unknown operators and fields keep their raw JSON.
*Done when* round-trip tests over our own `.nsp` fixtures produce identical
JSON, and a fuzz target finds no input that serializes differently from how it
parsed.

**3.6 Rules to SQL.** Compile `Criteria` to a parameterised SQL query over the
library tables. Implement all 17 operators, sort including `random`, `limit`
and `limit_percent`. Rules with unknown parts return `Unsupported`, and the
editor shows that the preview is unavailable instead of guessing.
*Done when* for each operator, a test compares local results with what the
fixture Navidrome returns for the same rule.

**3.7 Smart playlist editor.** Build the mockup's layout: name, **Match all
rules**, an optional nested **Match any** group, sort, song limit and
visibility, with a live preview of the match count and the first 50 songs.
Then add what the mockup leaves out: deeper nesting, operators filtered by
field type, typed value inputs (date picker, number, stars, playlist picker),
limit as a percentage, a **JSON** tab with validation, and the four templates
from the architecture plan. Warn when an `inPlaylist` target is private.
*Done when* the preview updates within 100 ms of a keystroke on a 100,000-song
library.

**3.8 Save and export.** Offer smart editing only when the server answers
Navidrome's `/api/playlist`; save through `POST` and `PUT` with the `rules`
object. A 401, 403, 404, 409 or 422 is shown as the refusal it is. When the
native API is unavailable, offer an `.nsp` export instead. New playlists
appear in the sidebar at once, as in the mockup.

**3.9 Settings.** Server and account details, the list of API v1 grants with
Revoke, the library filter default, the output device, and ReplayGain mode
(track, album or off).

**Exit:** a smart playlist made in the app shows the same songs in Navidrome's
web UI.

## Phase 4: Phone remote

| # | Package | Crates | Size | Needs |
| --- | --- | --- | --- | --- |
| 4.1 | Remote server and TLS | `remote` | M | 2.7 |
| 4.2 | Endpoints and OpenAPI spec | `remote` | L | 4.1 |
| 4.3 | Discovery and pairing | `remote`, `core` | M | 4.1 |
| 4.4 | Events WebSocket | `remote` | M | 4.2 |
| 4.5 | Phone remote settings view | `app` | S | 4.3 |
| 4.6 | Dart client generation | `android`, CI | S | 4.2 |
| 4.7 | Media session spike | `android` | S | — |
| 4.8 | Android app | `android` | XL | 4.4, 4.6, 4.7 |

**4.1 Remote server.** Add `axum`, `tokio-rustls`, `rcgen`, `mdns-sd`,
`utoipa`, `sha2`, `hmac` and `qrcode` to `ndp-remote`. On first enable, make a
self-signed certificate and store it in the config directory. Listen on a
configurable port, by default only while **Enable remote** is on.

**4.2 Endpoints and spec.** Implement the endpoint table from the architecture
plan. Each handler calls `CoreHandle` and maps `CoreError` to
`application/problem+json`. Scopes are checked per route. Artwork is served
from the library's disk cache. `utoipa` builds the spec, which is committed as
`crates/remote/openapi.json`. A test fails when the generated spec differs
from the committed file. WebSocket event payloads are spec components too, so
the Dart client gets their models.

**4.3 Discovery and pairing.** Advertise `_segue._tcp` with the name, port and
certificate fingerprint in TXT records. Pairing codes are six digits, last two
minutes, work once, and are replaced after five wrong attempts. Pairing
requests are limited to ten a minute per address.

The two pairing paths:

- **QR:** the code holds the address, port, SHA-256 fingerprint and code. The
  phone pins the fingerprint.
- **Typed code:** the phone takes the address and fingerprint from mDNS, then
  sends `proof = HMAC-SHA256(code, fingerprint_seen || phone_nonce)` instead
  of the code. The desktop checks the proof against its own fingerprint, so a
  device on the network that spoofs mDNS and relays the request cannot pair.
  The proof alone is not enough: anyone who captures it can try all
  million codes offline. So before sending it, the phone shows the first
  eight characters of the fingerprint (`AB12 CD34`) and the user checks that
  the desktop shows the same. The same check covers entering an address by
  hand, for example over a VPN.

`POST /pair` returns a 32-byte device token with scopes (`control`,
`library:read`, `playlists:write`). The desktop stores only its SHA-256 hash
with the device name and last-seen time.

**4.4 Events.** `GET /events` upgrades to a WebSocket, sends a snapshot, then
forwards core events grouped as `playback`, `nowPlaying`, `queue` and
`library`. `?since=<seq>` replays from the core ring buffer, or sends a fresh
snapshot when the sequence is too old. Ping every 20 seconds.
*Done when* a test drops the socket, changes the queue three times, reconnects
with `since`, and receives exactly those three events.

**4.5 Phone remote settings view.** Build the mockup's settings page: the
**Enable remote** toggle, the QR code and spaced six-digit code, **Visible as
<host>**, and **Paired devices** with last-seen times and Revoke. Showing the
page creates a fresh code. Turning the remote off stops the server and
advertisement.

**4.6 Dart client.** Generate `android/packages/segue_remote_api` from the
committed spec with `openapi-generator` (`dart-dio`). CI regenerates it and
fails on any difference.

**4.7 Media session spike.** *Done: `audio_service` works, with a silent
clip to claim the media buttons.* Build a throwaway `audio_service` handler with
remote playback info and confirm on Android 10 and 15 that lock-screen
buttons, the notification, Bluetooth buttons and the volume keys reach a fake
remote. If remote volume does not work, use a small Kotlin `MediaSessionService`
with a `VolumeProviderCompat` behind a method channel. Record the outcome in
`docs/decisions/android-media-session.md`.

**4.8 Android app.** Riverpod for state, `go_router` for the three tabs, and
the Segue tokens as a Material 3 theme.

- **Connection:** a pinned `HttpClient` that compares the certificate's
  SHA-256 with the stored fingerprint, used by Dio and the WebSocket. The
  device token goes in `flutter_secure_storage` (Android Keystore). The app
  reconnects with `since` after network changes and backs off when the
  desktop is unreachable.
- **Now playing:** cover, title, love, waveform seek moved locally between
  anchors, transport, desktop volume, and **Queue** and **Lyrics** panels.
- **Library:** desktop search, **Playlists**, **Albums** and **Artists** tabs,
  recently added when the search is empty, a read-only rules view for smart
  playlists, and the mini player.
- **Add a desktop:** QR scanning with `mobile_scanner`, typed code entry,
  and the **On this network** list from mDNS (`nsd`).
- **Header:** **Connected to <desktop>** with a status dot, and a desktop
  switcher when more than one is paired.
- **Media session:** from 4.7, run by a foreground service only while
  connected.

Widget tests run against a fake client. An integration test runs against a
desktop started headless in CI with the null audio output.

**Exit:** the phone pairs by QR, controls playback from the lock screen, and
recovers after Wi-Fi drops.

## Phase 5: Polish

| # | Package | Crates | Size |
| --- | --- | --- | --- |
| 5.1 | Smart playlist editing on the phone | `remote`, `android` | M |
| 5.2 | ~~Offline downloads~~ (dropped) | — | — |
| 5.3 | Mini player window | `app` | M |
| 5.4 | Real waveform peaks | `audio`, `library` | M |
| 5.5 | Signed installers and auto-update | CI, `tool/` | L |
| 5.6 | Signed Android release | CI, `android` | S |

- **5.1** adds `POST` and `PUT /playlists` with rules to the remote API and
  reuses the desktop's field catalog through `GET /capabilities`.
- **5.2** **Dropped**: the library is a session cache, so there is nothing to
  pin for offline play. The package is removed from the phase.
- **5.3** is a small always-on-top window with cover, transport and seek.
- **5.4** computes peaks while a track plays, caches them by song ID, and
  replaces the seeded bars.
- **5.5** builds signed `.dmg`, MSI and AppImage or Flatpak packages from
  `release.yml`, with an update check against GitHub releases.
- **5.6** signs the APK and app bundle with the template's signing setup.

**Exit:** signed builds ship for all three desktop systems and the Android app.

## Work that runs in parallel

After phase 1, three tracks can run at the same time:

- **Data:** 2.1 → 2.2 → 2.3 → 2.4, then 3.4, 3.5 → 3.6.
- **Audio:** 2.5 → 2.6 → 2.10, then 2.9 once 2.7 lands.
- **UI:** 1.2, then 2.8 against a fake `CoreHandle` until 2.7 lands.

The smart playlist model (3.5) and the media session spike (4.7) depend on
nothing and can start at any time.

## Testing

| Layer | How |
| --- | --- |
| `smart` | Unit and round-trip tests, a `cargo-fuzz` target, operator parity tests against the fixture |
| `navidrome` | `wiremock` unit tests; integration tests against the Docker fixture on two Navidrome versions |
| `library` | In-memory schema; query and smart-preview parity with the generated 100,000-song database; no file written |
| `core` | Property tests over random command sequences; loader paging, retry, stall and reconciliation tests |
| `audio` | Null output in CI; gapless frame comparison; seek accuracy; rate-change tests |
| `remote` | Handler tests with `axum::Router` and a fake core; pairing proof and rate-limit tests; spec drift test |
| `app` and `ui` | GPUI tests with `run_until_parked`; gallery screenshots compared by eye per release |
| Android | Widget tests with a fake client; an integration test against a headless desktop |

`tool/verify.sh` stays the single desktop check. The fixture tests run as a
separate CI job because they need Docker.

## Decisions to make

| Question | Needed by | Default if nobody decides |
| --- | --- | --- |
| Rename to Segue in `project.json`, the binary and the Android label? | 1.2 | Yes |
| Does an API v1 grant authenticate `/rest` and `/api`? | 2.2 | Test it in 2.2; keep separate credentials until it does |
| Keep a local library or read it from the server each session? | 2.3 | Decided: session-only in-memory catalog ([record](decisions/session-library.md)) |
| Where does the artwork cache live? | 2.3 | Decided: disk cache, capped and cleared at startup ([record](decisions/session-library.md)) |
| Refresh the library on a timer? | 2.3 | Decided: no; connect, manual Refresh, and after own changes |
| Keep smart playlist editing? | 3.7 | Decided: yes; rules through Navidrome's `/api`, preview over the session catalog ([record](decisions/session-library.md)) |
| Linux: support X11 as well as Wayland? | 2.9 | Both, since `gpui-kit` builds X11 by default |
| `audio_service` or native Kotlin for the media session? | 4.8 | Decided: `audio_service` plus a silent clip ([record](decisions/android-media-session.md)) |
| `gpui-pre` or `gpui-fast`? | 2.8 | Decided on Linux: `gpui-pre` ([record](decisions/gpui-engine.md)); macOS and Windows still to measure |
| Linux package: AppImage, Flatpak or both? | 5.5 | Decided: AppImage and `.deb` |
| When do offline downloads (5.2) come back? | — | Not planned: there is no local library |

## Release cadence

Each phase exit is a release made with `tool/release.py prepare`, with a
`CHANGELOG.md` entry in plain sentences: 0.2.0 plays music, 0.3.0 adds smart
playlists, 0.4.0 adds the phone remote, and 1.0.0 ships signed builds.
