# Plan: GPUI Navidrome Desktop Player with Android Remote

Dec 3, 2026 · @Bond

## Summary

We build a Navidrome-first desktop player in Rust on `gpui-kit` 0.12.0 (released 30 Nov 2026), with a LAN control API that an Android app drives. The phone is a remote in v1: it controls the desktop and does not play audio itself.

- **UI:** `gpui-kit` 0.12 pins its matching GPUI release, so the app lists one UI dependency. Start on the default `gpui-pre` engine and keep the `gpui-fast` feature as a one-flag switch, decided by benchmark.
- **Core without GPUI:** playback, sync, the queue and smart playlists live in crates that never import GPUI. The UI and the remote server send the same commands to the same core.
- **Navidrome:** OpenSubsonic (`/rest`) for everything it covers, Navidrome's native `/api` for smart playlist rules, and the new API v1 (`/api/v1`) for login grants and capability discovery. API v1 is a work in progress: every operation is alpha and it only covers server info, capabilities and auth today.
- **Smart playlists:** one rule model that matches Navidrome's criteria format exactly. Rules are saved on the server and also evaluated against the local library for live previews and offline use.
- **Remote:** an HTTPS and WebSocket server inside the desktop app, found by mDNS and paired by QR code. The Android app is Kotlin and Compose, with its client generated from the remote API's OpenAPI spec.
- **Platforms:** macOS, Windows and Linux for the desktop app; Android 10 or later for the remote.

## Architecture

The desktop app is one process. A GPUI-free `core` owns all state, and both the GPUI shell and the remote server are thin clients of it.

&#91;embedded content: desktop app, Android remote and Navidrome\]

The phone never talks to Navidrome directly in v1: it asks the desktop, which answers from its local SQLite copy and passes writes such as ratings on to the server.

## Stack and crates

One Cargo workspace with nine crates, plus an `android/` Gradle project in the same repo. Only `app` and `ui` depend on GPUI, and a CI check fails the build if any other crate does.

| Crate | Job | Main dependencies | GPUI |
| --- | --- | --- | --- |
| `app` | Binary: windows, views, smart playlist editor, tray, mini player | `gpui-kit` 0.12 (`component`, `assets`) | Yes |
| `ui` | Design tokens and shared components on top of gpui-component | `gpui-kit` | Yes |
| `core` | Facade over everything below: one command bus, state slices, settings, accounts | `tokio` | No |
| `navidrome` | Clients for `/rest`, `/api` and `/api/v1`, plus the capability probe | `reqwest` (rustls), `serde` | No |
| `library` | Local SQLite copy, incremental sync, FTS5 search, local rule evaluation | `rusqlite` (bundled) | No |
| `smart` | Smart playlist rule model, JSON round-trip, rules-to-SQL compiler | `serde_json` | No |
| `audio` | Decode, resample, output, gapless joins, ReplayGain | `symphonia`, `rubato`, `cpal`, `rtrb` | No |
| `remote` | Phone API: HTTPS and WebSocket server, pairing, mDNS, OpenAPI spec | `axum`, `rcgen`, `mdns-sd`, `utoipa` | No |
| `platform` | Media keys and Now Playing, credential storage | `souvlaki`, `mpris-server`, `keyring` | No |

Symphonia with cpal is the audio stack four of the six existing GPUI Navidrome players converged on. The `audio` crate builds at `opt-level = 3` in debug builds, as Sonora does, so playback stays smooth during development.

## Navidrome integration

Navidrome exposes three APIs, and the player uses each for what only it does well. Every feature is gated on what the server reports, never on its version string.

| API | Base path | Auth | Stability | We use it for |
| --- | --- | --- | --- | --- |
| OpenSubsonic | `/rest` | API key (`apiKey`) or salted token | Stable; Subsonic 1.16.1 plus extensions | Browsing, streaming, scrobbles and now playing, stars and ratings, playlists, saved play queue, lyrics, similar songs, shares, radio |
| Native | `/api` | JWT in `X-ND-Authorization` from `/auth/login` | Built for Navidrome's web UI; may change without notice | Smart playlist rules, playlist images, song pages by `updatedAt` for incremental sync |
| API v1 | `/api/v1` | `Authorization: Bearer` grant secret with scopes | Work in progress; every operation is `alpha` | Server info before login, capabilities, listing and revoking grants, logout |

### How the client connects

1. **Probe.** `GET /api/v1/server` is public and returns the server name, version, login methods and whether setup is needed. A 404 means an older server, so the client falls back to Subsonic login.
2. **Discover.** Read `/api/v1/capabilities` and `getOpenSubsonicExtensions`. API v1 tells clients to use capabilities instead of version checks and to accept enum values they do not know, so our types keep unknown values instead of failing.
3. **Log in.** Create one API v1 grant per device, named after it, and store the secret in the OS keychain. Settings lists the grants and can revoke them. For `/rest`, prefer the OpenSubsonic `apiKey` and fall back to the salted token.
4. **Isolate native calls.** Everything on `/api` sits behind one trait with back-off and is optional, so a server change disables a feature instead of breaking the app.

### Navidrome features in scope

- Multiple libraries, with a library filter on every list and search.
- Ratings, loves and play counts, synced both ways.
- Saved play queue (`savePlayQueue`), so playback can hand off to other Navidrome clients.
- Scrobbling with now playing, queued while offline and sent later.
- Synced lyrics through `getLyricsBySongId`, ReplayGain from tags, shares and internet radio.
- Server transcoding only for formats the decoder cannot play.
- Sonic similarity (`getSonicSimilarTracks`, `findSonicPath`) shown only when the server lists that extension.

## Smart playlists

The player edits Navidrome's own smart playlists, so a playlist made here also works in the web UI and every other client. Navidrome still marks smart playlists as beta and has no editor of its own; today they come from `.nsp` files or from clients such as Feishin that save rules through the server.

### Rule model

The `smart` crate mirrors Navidrome's criteria format one to one, so rules round-trip without loss:

```rust
pub struct Criteria {
    pub expr: Expr,                 // the "all" or "any" tree
    pub sort: Option<String>,       // a field, or "random"
    pub order: Option<Order>,       // asc | desc
    pub limit: Option<u32>,
    pub limit_percent: Option<u8>,  // 1 to 100, of the matching songs
}

pub enum Expr {
    All(Vec<Expr>),
    Any(Vec<Expr>),
    Rule { op: Op, field: Field, value: serde_json::Value },
}

pub enum Field { Known(KnownField), Tag(String) } // tags include custom ones
pub enum Op { Is, IsNot, Gt, Lt, Contains, /* 17 in all */ Unknown(String) }
```

- **Operators (17):** `is`, `isNot`, `gt`, `lt`, `contains`, `notContains`, `startsWith`, `endsWith`, `inTheRange`, `before`, `after`, `inTheLast`, `notInTheLast`, `inPlaylist`, `notInPlaylist`, `isMissing`, `isPresent`.
- **Fields:** about 75 built-in fields in Navidrome's source, grouped for the picker: track, album, artist, dates, audio (bitrate, bit depth, sample rate, BPM), your stats (play count, rating, loved, last played), MusicBrainz IDs, ReplayGain and library. Any tag name is accepted as a field.
- **Unknown values** stay as raw JSON and are written back unchanged, so rules made by a newer server or client are never damaged.

A saved rule looks the same as an `.nsp` file:

```json
{
  "name": "Unplayed 70s jazz",
  "all": [
    {"is": {"genre": "Jazz"}},
    {"inTheRange": {"year": [1970, 1979]}},
    {"lt": {"playCount": 1}}
  ],
  "sort": "random",
  "limit": 100
}
```

### Where rules are saved and run

1. **On the server (default).** Create with `POST /api/playlist` and edit with `PUT /api/playlist/{id}`, both with a `rules` object. The server evaluates the playlist, so other clients see the same songs.
2. **As a file (fallback).** When the native API is missing or refuses the write, export an `.nsp` file for the server's playlists folder.
3. **Locally (preview and offline).** The `smart` crate compiles rules to SQL over the local library copy. The editor shows a live match count and the first 50 songs as you type. When online, the server's result is what plays.

Rules that use `inPlaylist` or `notInPlaylist` need the referenced playlist to be public on the server, so the editor warns when it is not.

### Editor

- Nested **All** and **Any** groups, each row a field, an operator and a typed value: date picker, number, star rating, or playlist picker for `inPlaylist`.
- Operators are filtered by field type, so `inTheLast` appears only for dates.
- Sort, order and limit as a count or a percentage, plus a **JSON** tab for direct editing with validation.
- Templates to start from: recently added, never played, top rated, forgotten favourites.
- On the phone, v1 lists and plays smart playlists and shows their rules read-only. Editing on the phone comes in phase 5.

## Phone remote API

The desktop app runs a small HTTPS server on the local network. The phone pairs once by QR code, then sends commands over HTTPS and receives state over one WebSocket. The server is off until the user turns on **Phone remote** in Settings.

We considered Navidrome's own channels and rejected them. Jukebox mode plays on the server's audio hardware, not the desktop, and the saved play queue hands off a queue but cannot control live playback.

### Discovery and pairing

1. On first use the desktop makes a self-signed certificate (`rcgen`) and listens on a configurable port.
2. It advertises itself over mDNS with its name, port and certificate fingerprint. The phone finds it with Android's `NsdManager`.
3. Pairing shows a QR code holding the address, the certificate's SHA-256 fingerprint and a short-lived one-time code. The phone pins that certificate and calls `POST /remote/v1/pair` with the code and its device name.
4. The desktop returns a device token with scopes (`control`, `library:read`, `playlists:write`), in the same style as Navidrome's API v1 grants. The phone keeps it in the Android Keystore; the desktop keeps only a hash, listed under **Settings > Devices** with a Revoke button.
5. Pairing attempts are rate-limited, and codes work once.

### Endpoints

All paths sit under `/remote/v1`. The UI and the remote server call the same `core` commands, so anything the phone does behaves exactly like the desktop button.

| Area | Method and path | Does |
| --- | --- | --- |
| Server | `GET /capabilities`, `GET /openapi.json` | What this desktop supports; the spec |
| Server | `POST /pair` | Trade a one-time code for a device token |
| State | `GET /state` | Full snapshot: playback, now playing, queue version, volume, output |
| Playback | `POST /player/{play,pause,toggle,next,previous}` | Transport controls |
| Playback | `POST /player/seek`, `PUT /player/volume`, `PUT /player/mode` | Seek, volume, shuffle and repeat |
| Queue | `GET /queue`, `POST /queue/items`, `DELETE /queue/items/{index}`, `POST /queue/move` | Read, add next or last, remove, reorder |
| Queue | `POST /queue/replace` | Play an album, playlist, smart playlist or search result from a given song |
| Library | `GET /library/search`, `GET /library/{albums,artists}/{id}` | Browse and search the desktop's local copy |
| Playlists | `GET /playlists`, `GET /playlists/{id}` | Lists, smart playlists included with their rules |
| Songs | `POST /songs/{id}/love`, `PUT /songs/{id}/rating` | Passed on to Navidrome |
| Artwork | `GET /artwork/{id}?size=` | Covers resized and cached by the desktop |
| Output | `GET /outputs`, `PUT /outputs/current` | Pick the desktop's audio device |

### Events

`GET /remote/v1/events` opens a WebSocket. It starts with a snapshot, then sends events grouped by how often they change:

- `playback`: play state plus a position anchor (position, timestamp, rate). The phone moves its own seek bar between anchors, so the desktop sends only on change instead of many times a second.
- `nowPlaying`: the current song and its artwork ID.
- `queue`: a new version number and a patch; the phone refetches if it missed a version.
- `library`: sync finished, playlists changed.

Every event has an increasing `seq`. A phone that reconnects with `?since=<seq>` gets the events it missed, or a fresh snapshot if too many passed.

### Conventions

- JSON everywhere, errors as `application/problem+json`, as Navidrome's API v1 does.
- Additive changes only within `v1`, and enums are open: clients ignore values they do not know.
- The spec is generated from the Rust handlers with `utoipa`, and CI generates the Kotlin client from it, so the two sides cannot drift.

### Android app

- Kotlin and Jetpack Compose, OkHttp for HTTPS and the WebSocket, and the generated client.
- Screens: desktop picker, Now Playing, queue, library and search, playlists.
- A Media3 `MediaSession` backed by a remote player, so the lock screen, notification, Bluetooth buttons and watch control the desktop. The volume keys change the desktop's volume.
- Reconnects when the network changes. Away from home it works over a VPN such as Tailscale or WireGuard, since it only needs an address it can reach.

## Milestones

Five phases, each ending in something you can use. The remote comes after the core is solid, because it calls the same commands.

1. **Foundations.** Workspace, CI on macOS, Windows and Linux, the GPUI-free check, and an empty `gpui-kit` window. Benchmark `gpui-pre` against `gpui-fast` on a long virtual list and a cover grid.
   - Exit: the app builds and opens on all three systems, and the engine choice is written down.
2. **Playing music.** Server probe and login, library sync into SQLite, browse and search, the audio engine with gapless joins, the queue, media keys, scrobbling.
   - Exit: an album plays gapless on all three systems, and search answers with the network off.
3. **Navidrome depth.** Ratings and loves, playlists, saved play queue, synced lyrics, multiple libraries, then smart playlists: read, local preview, editor, save through `/api`, `.nsp` export.
   - Exit: a smart playlist made in the app shows the same songs in Navidrome's web UI.
4. **Phone remote.** The `remote` crate, pairing, events, the generated Kotlin client, and the Android app with its media session.
   - Exit: the phone pairs by QR, controls playback from the lock screen, and recovers after Wi-Fi drops.
5. **Polish.** Smart playlist editing on the phone, offline downloads, mini player, signed installers and auto-update.
   - Exit: signed builds ship for all three desktop systems and the Android app.

## Risks and open questions

| Risk | Effect | Mitigation |
| --- | --- | --- |
| Navidrome's `/api` changes without notice | Saving smart playlists breaks | All native calls behind one trait, `.nsp` export as fallback, CI tests against the two latest Navidrome releases in Docker |
| API v1 is alpha | Login and capability calls change | Use it only for auth and discovery, keep Subsonic login as fallback |
| `gpui-kit` ships a minor release almost weekly (0.7.3 on 12 Oct to 0.12.0 on 30 Nov 2026) | Breaking changes while still 0.x | Pin the exact version, upgrade on a fixed schedule in its own branch |
| A control server on the LAN | Anyone on the network could try to control playback | Off by default, pinned TLS, scoped and revocable tokens, rate-limited pairing |
| mDNS blocked on some networks | The phone cannot find the desktop | The QR code carries the address, so pairing works without discovery |
| Android limits background work | The lock-screen controls stop | A foreground service runs only while connected |

### Open questions

- Does an API v1 grant secret also authenticate `/rest` and `/api`? If not, the app keeps separate credentials for each.
- Will API v1 add playlists and smart playlist rules? If so, move off `/api` as soon as they are `beta`.
- Should the phone also play music itself, with handoff between desktop and phone? Out of scope for v1.
- Linux: support X11 as well as Wayland? `gpui-kit` builds X11 by default, so the cost is mostly testing.

## Sources

Checked on 3 Dec 2026. API v1 details come from the OpenAPI spec in Navidrome's repository (commit of 2 Dec 2026), which the reference page is generated from.

- [Navidrome API v1 reference](https://www.navidrome.org/api/v1/) and [overview](https://www.navidrome.org/docs/developers/api-v1/)
- [Navidrome API v1 OpenAPI spec](https://github.com/navidrome/navidrome/blob/master/api/bundled/openapi.json)
- [Navidrome smart playlist criteria source](https://github.com/navidrome/navidrome/tree/master/model/criteria) and [native API routes](https://github.com/navidrome/navidrome/blob/master/server/nativeapi/native_api.go)
- [Navidrome smart playlists guide](https://navidrome.org/docs/usage/features/smart-playlists/)
- [Navidrome Subsonic API compatibility](https://www.navidrome.org/docs/developers/subsonic-api)
- [gpui-kit on GitHub](https://github.com/longbridge/gpui-kit) and [on crates.io](https://crates.io/crates/gpui-kit)
- [Navia's Navidrome native client](https://github.com/davekai/navia/blob/main/crates/navia-core/src/client/native.rs), a working reference for `/api` calls
