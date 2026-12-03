# GPUI Navidrome Players: Patterns and Findings

Dec 3, 2026 · @Bond

## Summary

All six projects are active Rust codebases with commits between 4 Nov and 3 Dec 2026, and all reach Navidrome through the Subsonic or OpenSubsonic API. Findings come from shallow clones of each repo's default branch, read on 3 Dec 2026.

- **Almost nobody runs stock GPUI.** Only Still uses plain `gpui` 0.2.2 from crates.io. Sonora and kōan pin their own Zed forks, Navia vendors Zed with 18 patches, and Hiphile and Mélodie use `gpui-kit` with the "GPUI Fast" variant.
- **The UI is a thin shell over a GPUI-free core.** Five of six keep playback, sync and library logic in crates that never import GPUI. All five reuse that core from another front end: a SwiftUI, Compose or Android app, a TUI, or a CLI.
- **The audio stack has converged.** Five decode with Symphonia, four write to the device with cpal, and three resample with rubato. Mélodie is the outlier and plays through libmpv in a daemon.
- **A local SQLite copy of the library is the norm.** Five of six sync the server into SQLite and search it locally. Still is the exception and queries the server live.
- **The original list has three errors.** Navia's macOS app is SwiftUI, not GPUI. Sonora treats Navidrome as one of nine sources. Mélodie's GPUI window now ships. Two more entries are vague or dated (see Corrections).

## At a glance

Sonora and kōan are the largest and most active, both with commits on 3 Dec 2026. Still is the smallest: one crate with a flat \`src/\` folder, against 33 crates in Sonora and 34 in Hiphile.

| Project | Scope | GPUI source | GPUI app platforms | Audio path | Local library | License | Last commit |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [Sonora](https://github.com/sonorahq/sonora) | Streaming client for 9 sources; Subsonic is one | Own fork, `sonorahq/gpui`, pinned git rev | macOS, Linux, Windows | Symphonia and rodio (both forked), cpal | SQLite (state and cache) | GPL-3.0 | 3 Dec 2026 |
| [kōan](https://github.com/radiosilence/koan) | Player, server, TUI and apps on one core | Own fork, `radiosilence/zed` branch `koan` | macOS, Linux; iOS target in progress | Symphonia, rtrb ring buffer, CoreAudio or cpal; bit-perfect | SQLite with FTS5 | AGPL-3.0 | 3 Dec 2026 |
| [Navia](https://github.com/davekai/navia) | Navidrome-first client | Vendored Zed at a pinned rev, 18 patches | Linux (Wayland), Windows; macOS app is SwiftUI | Symphonia, rubato, cpal; AirPlay 2 out | SQLite with FTS5 | GPL-3.0 | 22 Nov 2026 |
| [Still](https://github.com/alex-hjkl/still) | Keyboard-first Navidrome player | Stock `gpui` 0.2.2 from crates.io | macOS first; Linux and Windows CI builds | rodio (Symphonia), `stream-download` | None; last 32 pages kept in memory | No license file | 20 Nov 2026 |
| [Hiphile](https://github.com/heisannn/hiphile) | Audiophile Navidrome client and CLI | `gpui-kit` 0.9.1 on GPUI Fast | macOS (developed), Windows; Linux untested | Symphonia, cpal or CoreAudio, rubato plus r8brain and soxr ports; DSD | SQLite | MIT | 11 Nov 2026 |
| [Mélodie](https://github.com/KristenJestin/melodie) | Linux daemon, CLI and window | `gpui-kit` 0.7.3 on GPUI Fast | Linux x86\_64 | libmpv inside a daemon | SQLite | AGPL-3.0 | 4 Nov 2026 |

## Project notes

### Sonora

- Navidrome is one provider crate (`subsonic`, built on a forked `opensubsonic` crate). The others are Spotify, YouTube, Apple Music, Tidal, Deezer, Jellyfin, Plex and local files.
- `AGENTS.md` fixes the dependency direction. `state` and `views` see only the traits in `music`, and only `main.rs` names a concrete provider.
- One `engine` plays every provider. A provider implements `engine::Fetch`, and `sound` and `engine` build at `opt-level = 3` even in debug.
- `logic` has no GPUI, so the Android app links the same play-order and station rules.

### kōan

- Eight crates around one engine: `koan-core`, a `koan-runtime` facade, a server (GraphQL, Subsonic REST, MCP), UniFFI bindings, a TUI, a CLI, and the GPUI app with its own design system crate, `koan-kit`.
- kōan can be the Subsonic server itself, and its desktop app also works against Navidrome.
- The GPUI fork stops the display link after 3 idle frames on macOS and X11, and paces shader animation at 33 or 66 ms. The spectrum bars are painted by the window root so lists are not re-laid out at the analyser's rate.
- The README calls the iOS app "the same GPUI app", and `koan-gui` has `platform/ios.rs`. `ARCHITECTURE.md` still lists a SwiftUI app for iOS and tvOS, so the move looks unfinished.

### Navia

- GPUI draws only the Linux (Wayland only) and Windows app. The macOS app is SwiftUI with AppKit lists, linked to the core through a UniFFI xcframework.
- Both apps share design tokens with matching names (`theme.rs` and `Tokens.swift`) and one set of translations.
- The client tries Navidrome's own API first, then OpenSubsonic, then plain Subsonic. It records server capabilities and sends credentials by POST when `formPost` is offered.
- The 18 GPUI patches add backdrop blur, rounded clips, grouped filters, Wayland layer-shell placement and DirectX fixes.

### Still

- One crate on stock GPUI 0.2.2, which makes it the easiest codebase to read as a reference.
- Three-column browsing (parent, current, preview) with Vim keys, and a `--demo` mode that runs without a server.
- Each `LibraryLoader` owns one request and its cancellation and drops stale results. A second loader fetches the preview column after 150 ms.
- No offline mode, playlists or repeat, and media keys work on macOS only. The repo has no license file, so its code is not licensed for reuse.

### Hiphile

- 34 crates, partway through moving all non-drawing logic into GPUI-free crates (plan dated 9 Nov 2026). `script/check-gpui-free` enforces it, and the goal is a UniFFI mobile app.
- The deepest audio path of the six: ported r8brain and soxr resamplers, DSD over DoP on macOS, exclusive mode (Core Audio hog mode, WASAPI) and crossfeed.
- A `gpui-host` crate delivers core events on GPUI's foreground executor, so tests can run `run_until_parked` before checking views.

### Mélodie

- A daemon owns libmpv, MPRIS and the queue. The CLI and the window are clients over a Unix socket with one event per line, so closing the window never stops playback.
- The library syncs into SQLite every 30 minutes, and mixes are computed locally after Symfonium's method.
- `docs/gui-toolkit.md` benchmarks the stack. Both builds held 165 fps, and GPUI Fast roughly halved main-thread time for an idle frame (0.29 ms against 0.55 ms).
- The window now ships in each release archive, although the GitHub description still says it is "on the way".

## Patterns

The projects were written separately but made the same seven choices. Each is listed with the projects that show it.

### 1. GPUI is pinned or patched, never tracked

Every project freezes its GPUI version. Sonora and kōan pin a fork by git revision, Navia downloads Zed at a fixed revision and applies its own patches, and Still and Mélodie pin exact versions (`=0.2.2`, `=0.7.3`). The forks add what a music player needs and Zed does not: idle windows that request no frames (kōan), blur and rounded clips (Navia), and cheaper idle frames (GPUI Fast).

### 2. A GPUI-free core under a thin GPUI shell

| Project | Core crates without GPUI | Other front ends on the same core |
| --- | --- | --- |
| Sonora | `music`, `logic`, `sound`, `engine` | Android app (links `logic`) |
| kōan | `koan-core`, `koan-runtime` | TUI, server, SwiftUI tvOS app, Compose Android app |
| Navia | `navia-core` | SwiftUI macOS app |
| Hiphile | `hiphile-core`, `playback`, `session` and others | CLI; mobile app planned |
| Mélodie | `melodie-core` and the daemon | CLI, MPRIS |
| Still | None; models kept free of GPUI where practical | None |

Three enforce the split with tooling or written rules: Hiphile's `check-gpui-free` script, Sonora's dependency graph in `AGENTS.md`, and kōan's crate rules in `ARCHITECTURE.md`.

### 3. Audio runs on its own threads

No project decodes or writes audio on GPUI's executors. kōan, Sonora and Hiphile hand samples to the output callback through the lock-free `rtrb` ring buffer, and Navia uses `ringbuf`. Sonora, kōan, Navia and Hiphile implement gapless playback themselves, and kōan and Hiphile switch the device's sample rate to match each file.

### 4. The library lives locally

Five projects sync the server into SQLite, then browse and search without the network. kōan and Navia use SQLite FTS5 for search, and kōan and Hiphile add `nucleo` fuzzy matching. After the first sync, updates fetch only what changed.

### 5. Tokio sits beside GPUI's executor

Five projects run network work on a Tokio runtime and post results back to GPUI entities. Hiphile hides the choice behind its own `executor` trait so core crates test on either. Mélodie avoids async entirely and uses blocking `ureq` in the daemon.

### 6. Each OS gets its own media integration

Linux uses MPRIS through `zbus` or `mpris-server` (Sonora, Navia, Mélodie). macOS uses `objc2` bindings to MediaPlayer (Still, kōan) or `souvlaki` (kōan, Hiphile). Windows uses `souvlaki` or the `windows` crate (Navia, Sonora, Hiphile). Sonora, Hiphile and Navia also post Discord Rich Presence.

### 7. Secrets go to the OS keychain

Still, Navia, Hiphile and Mélodie store the password or token in the platform credential store. Still does it through GPUI's own `cx.write_credentials`, which needs no extra crate. kōan is the exception and keeps credentials out of the Keychain on purpose.

## Differences and trade-offs

The projects split on six decisions. Each one buys something and costs something.

| Decision | One way | The other way | What it costs |
| --- | --- | --- | --- |
| GPUI source | Fork or patches (Sonora, kōan, Navia) | Published crate (Still, Hiphile, Mélodie) | Forks need rebasing on every Zed update. Still's old `gpui` 0.2.2 already forces a pinned `libc` to build. |
| UI per platform | GPUI everywhere (Sonora, Still, Hiphile; kōan moving iOS over) | Native UI where GPUI is weak (Navia's SwiftUI Mac app) | Navia maintains two UIs and keeps their tokens and translations in step by hand and script. |
| Where audio runs | In the app process (five projects) | A separate daemon (Mélodie) | The daemon survives closing the window and serves many clients, but needs a socket protocol and system libmpv. kōan argues against it: a daemon adds a port, auth and a second SQLite writer. |
| Server scope | Navidrome first (Navia, Still, Hiphile, Mélodie) | Many providers behind traits (Sonora; kōan is any OpenSubsonic) | Navia can use Navidrome-only features such as smart-playlist rules. Sonora gets breadth but codes to the common subset. |
| Library data | Local SQLite copy (five projects) | Live server queries (Still) | Still needs no sync code but has no offline mode, and every view waits on the network. |
| Signal path | Bit-perfect, no resampling (kōan) | Resample and process (Hiphile, Navia, Sonora) | Bit-perfect rules out crossfade across rates and DSP. Hiphile notes that songs at different rates cannot crossfade unless a fixed rate is set. |

## Takeaways

If you are building a GPUI Navidrome player, these six projects suggest a default stack and three ways to avoid wasted work.

- **Read Still to learn GPUI, read Sonora or Hiphile for structure.** Still is one crate on stock GPUI with clear loader and cancellation code. Sonora's `AGENTS.md` and Hiphile's `extraction.md` show how to keep GPUI out of the core.
- **Choose the GPUI source first.** `gpui-kit` with GPUI Fast comes from crates.io, is switched on by a Cargo feature, and can fall back to upstream. Fork only for a platform feature you need, as Navia did for blur.
- **Default audio stack:** Symphonia to decode, rubato to resample, cpal to output, and an `rtrb` ring buffer between a dedicated decode thread and the device callback.
- **Sync to SQLite and probe the server.** Use Navidrome's own API where it exists and fall back to OpenSubsonic, as Navia's `capabilities` module does.
- **Budget frames.** Mélodie measured 12 to 14% of a core for an animation redrawn every frame, so tick the progress bar instead. kōan's fork shows idle windows can request no frames at all.
- **Check the license before copying code.** Hiphile (MIT) is the only permissive one. Sonora and Navia are GPL-3.0, kōan and Mélodie are AGPL-3.0, and Still has no license.

### Corrections to the original list

| Project | Original list said | The repo shows |
| --- | --- | --- |
| Navia | GPUI client on Linux, macOS and Windows | GPUI on Linux (Wayland only) and Windows; the macOS app is SwiftUI |
| Sonora | Native client for Navidrome and Subsonic | A multi-source client; Subsonic is one of nine providers |
| Mélodie | GPUI window still in progress | The window ships in each release archive |
| kōan | Cited GitHub title calls it a bit-perfect terminal player | The list's own description is right; the title is dated. It is now an AGPL-3.0 player, server and GPUI desktop app |
| Still | Linux package; one listing calls it macOS-oriented | macOS-first; CI builds macOS, Linux and Windows, and Windows runtime is untested |

## Sources

Repos were shallow-cloned on 3 Dec 2026. Star counts were not rechecked; the 3.2k figure for Sonora comes from the original list.

- [Sonora](https://github.com/sonorahq/sonora) and its [AGENTS.md](https://github.com/sonorahq/sonora/blob/main/AGENTS.md)
- [kōan](https://github.com/radiosilence/koan) and its [ARCHITECTURE.md](https://github.com/radiosilence/koan/blob/main/ARCHITECTURE.md)
- [Navia](https://github.com/davekai/navia), its [architecture doc](https://github.com/davekai/navia/blob/main/docs/architecture.md) and [GPUI patch notes](https://github.com/davekai/navia/blob/main/vendor/gpui/README.md)
- [Still](https://github.com/alex-hjkl/still) and its [architecture doc](https://github.com/alex-hjkl/still/blob/main/docs/architecture.md)
- [Hiphile](https://github.com/heisannn/hiphile) and its [core extraction plan](https://github.com/heisannn/hiphile/blob/main/docs/core/extraction.md)
- [Mélodie](https://github.com/KristenJestin/melodie) and its [GUI toolkit study](https://github.com/KristenJestin/melodie/blob/dev/docs/gui-toolkit.md)
