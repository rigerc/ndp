# Agent lessons

Append only.

- When opening a GPUI Kit window with `cx.new`, import the `AppContext` trait explicitly if using selective imports.
- GPUI's application callback needs owned values. Move a title parsed from local JSON into the callback.
- Check the Git index and HEAD after `bd init`. This version auto-committed unrelated skill files during parallel setup. Undo only the init commit while preserving the working tree.
- Use `cargo tree --target <triple>` to verify the active GPUI backend. The lockfile and raw metadata can retain inactive GPUI Fast packages.
- Docker on this machine needs `DOCKER_CONTEXT=default`; the Docker Desktop context's socket is absent.
- Navidrome rate-limits `POST /auth/login` (5 per window). Integration tests must reuse one native client and its JWT.
- Navidrome 0.64 and 0.65 return 500 for an `updated_at` filter on native `/api/song` and 404 for `/api/v1`. Sort by `updatedAt` descending and stop at the cutoff instead.
- Subsonic reports a bad password or unknown song as JSON with HTTP 200, even from `stream`. Preflight streams with a 1-byte range request.
- Symphonia 0.6 has no `FormatOptions::enable_gapless`; gapless trimming is `AudioDecoderOptions { gapless: true }`. `next_packet()` returns `Ok(None)` at end of stream, and accurate seeks need the caller to drop frames between `required_ts` and `actual_ts`.
- FTS5 `ORDER BY rank` is too slow for short prefixes on 100k rows. Fetch a candidate pool and re-rank with nucleo (`Pattern::new(.., AtomKind::Fuzzy)` for raw user input).
- Never use `INSERT OR REPLACE` on rows with FTS triggers; it changes the rowid. Use `ON CONFLICT DO UPDATE`.
- GPUI cannot load variable woff2 fonts, and `svg()` renders as a single-colour mask, so CSS-variable fills in SVGs do not draw.
- With CTEs or subqueries in a select list, bound `?` parameters follow their order in the SQL text, not the order the code builds them.
- Screenshots of the desktop app need an unlocked session; check for a lock screen before launching.
- Set `CARGO_TARGET_DIR` to an absolute path. A relative one used from inside a crate directory creates a stray `crates/<crate>/target/`.
- Symphonia 0.6.1 has no Opus decoder. Transcode fallbacks must request `mp3` or `flac`, never `opus`.
- `EXPLAIN` on an empty table hides bad plans. The smart-rule tag lookup was quadratic on 100k songs until `song_tags(song_id, name, value)` got an index; run large-data timing tests before trusting a query.
- souvlaki on Linux needs `attach` before `set_metadata` or `set_playback`, and its D-Bus thread panics instead of returning an error when no session bus exists.
- `keyring` 4 dropped the v2/v3 per-platform features; its default `v1` feature selects Secret Service, Keychain and Credential Manager.
- Android routes media keys to the app that last played local audio. A remote-only `audio_service` session must play a short silent clip to receive them.
- Core futures that touch Tokio resources must run on the core's runtime (`ctx.rt.spawn`). A future awaited on GPUI's executor panics with "no reactor running" otherwise.
- `utoipa` does not register schemas that are only used by `IntoParams` query structs. List them under `components(schemas(..))`; `crates/remote/tests/openapi.rs` checks every `$ref` resolves.
- `pkill -f <name>` matches the calling shell's own command line. Use `pkill -x ndp` or a bracket pattern such as `headles[s]`.
- `tool/navidrome-fixture.sh down` without `--version` stops every fixture, including other agents'.
- In Flutter `testWidgets` (fake async), `await subscription.cancel()` can hang; use `unawaited(...)`.
- gpui-component `Input` consumes up and down; handle them with `capture_action` in a palette. `uniform_list` rows need `.w_full()`.
- GPUI SVG icons do not inherit text colour; set icon colours explicitly.
- A test that asserts a count of exactly 1 can pass while the code is wrong. Use fixtures where the expected count is larger than any cap.
- Sync mappers must fill `song_tags`, or local smart rules on tags (genre included) silently match nothing.
- GPUI `on_mouse_down_out` ignores absolutely positioned children outside the element's bounds; use a full-window backdrop for menus with submenus.
- Before synthetic input (ydotool, hyprctl) confirm the app window is focused, and prefer keyboard navigation. Input can land in the user's other windows.
- cargo-packager 0.11.8 needs `"name"` in its config, writes `AppRun` with mode 0744 that appimagetool rejects, and its bundled `strip` fails on new system libraries (`NO_STRIP=1`).
- Do not run two `flutter` builds in the same project at once; it reports spurious missing plugins.
- A translucent window stacks alpha when a parent and child both paint `t.canvas`; paint each token in one region only, and keep dialogs and inputs on the opaque `*_solid` tokens. A `#[serde(default)]` struct still fails the whole file on a bad enum value; wrap fields in a lenient `deserialize_with`.
- In Python, `open(p, 'w').write(open(p).read())` truncates the file before the read and leaves it empty. Never rewrite a file in one expression; read into a variable first.
- gpui-component's window root paints `theme.tokens.background`, not `theme.colors.background`. Edit colours through `Theme::update`, which keeps the render tokens in step; `Theme::global_mut` leaves the stock opaque background under the whole window.
