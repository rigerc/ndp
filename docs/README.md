# Project references

| File | What it covers |
| --- | --- |
| [Desktop player and Android remote plan](plan-gpui-navidrome-desktop-player-with-android-remote.md) | Architecture, crate boundaries, Navidrome integration, smart playlists, and milestones. |
| [Implementation plan](implementation-plan.md) | Ordered work packages for each milestone, mapped to the mockup screens, with done criteria and open decisions. |
| [Decision records](decisions/) | The GPUI engine choice, the Android media session approach, library scanning and the session-library refactor, with the measurements behind them. |
| [GPUI Navidrome player research](gpui-navidrome-players-patterns-and-findings.md) | Six existing players and the trade-offs behind UI, audio, sync, and platform integrations. |
| [Navidrome API v1 snapshot](api-1.json) | Navidrome’s OpenAPI 3.0.3 spec for `/api/v1`. Its operations cover server information, capabilities, and authentication and are marked alpha. |
| [Mockups export](navidrome-player-mockups.zip) | Ten artboards and their browser runtime. `canvas.json` indexes each screen and the archive README gives viewing instructions. |
| [Segue interactive mockups](mockups-v2/README.md) | Desktop player and Android remote with a shared library, playback state, and demo pairing flow. |

The mockups cover desktop Home, Now Playing, Albums, Songs, Search, Smart
Playlist Editor, and phone-remote Settings. The Android artboards cover pairing,
Now Playing, and the library.

The desktop’s planned `/remote/v1` API will have its own OpenAPI contract. The
supplied Navidrome snapshot is the reference for the desktop’s connection to
Navidrome. It carries the upstream GPL-3.0 license declaration.

## Workspace setup

- `crates/app` opens the desktop window and `crates/ui` owns its views. Cargo
  members for the seven remaining areas reserve the boundaries described in the
  plan. The verification script checks the dependency graph with all features
  enabled so those crates stay free of GPUI.
- `android/` contains the Flutter project from the
  [requested Android template](https://github.com/rigerc/android-app-template/tree/2789bd38d2bf1a0eb2c56d7b31f4dec23c7e846f).
  Its native Gradle host is in `android/android/`. This setup uses Flutter for the
  Android UI, updating the Kotlin and Compose choice recorded in the supplied
  plan. The Flutter shell retains the template’s localization, tests, and native
  signing configuration. Its application ID comes from the root `project.json`.

## Rust dependencies

| Area | Starter stack |
| --- | --- |
| [Desktop](../crates/app/Cargo.toml) | GPUI Kit 0.12.0 with its upstream `gpui-pre` 0.3.15 backend. |
| [Audio](../crates/audio/Cargo.toml) | Symphonia codecs and formats, CPAL output, rubato resampling, and an rtrb ring buffer. |
| [Navidrome](../crates/navidrome/Cargo.toml) | OpenSubsonic for `/rest`, reqwest and stream-download over Rustls, and Tokio utilities for async work. |
| [Library](../crates/library/Cargo.toml) | Bundled SQLite with FTS5, rusqlite migrations, Nucleo matching, and artwork decoding. |
| [Platform](../crates/platform/Cargo.toml) | Souvlaki media controls and keyring, using the zbus backends on Linux. |
| [Core](../crates/core/Cargo.toml) | Tokio, Serde, typed errors, tracing, crossbeam channels, randomness, and date handling. |

The [development commands](../README.md#desktop) build and run both starters.
The [release](RELEASING.md), [landing page](LANDING.md), and [media](MEDIA.md)
guides cover the repository’s publishing tools.
