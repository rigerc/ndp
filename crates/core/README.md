# ndp-core

The GPUI-free backbone of Segue. The desktop app and the phone-remote server
are thin clients of one `CoreHandle`. See the crate docs (`cargo doc -p
ndp-core --open`) for the API; this file records decisions that do not belong
in code comments.

## Accounts and credentials

- The password is always kept in the `SecretStore`, as one JSON value under
  `server:<url>:<user>` (`{"password", "apiKey"?, "grantSecret"?}`). The
  settings file keeps only the non-secret record (URL, user, auth kind, grant
  id).
- `/rest` authenticates with the salted token, or with an API key when the user
  supplied one and the server lists `apiKeyAuthentication`. `ndp-navidrome`
  cannot create API keys, so core never generates one.
- When the server has `/api/v1` with password login, core creates a grant named
  `Segue on <device>` and stores its secret too. **Whether a grant secret
  authenticates `/rest` or `/api` is untested**: the fixture servers
  (Navidrome 0.64 and 0.65) have no `/api/v1`. Until it is known, separate
  credentials stay in use for everything except the v1 capability list.
- At start, saved credentials reconnect in the background. An unreachable
  server gives `AccountState::Offline` and retries with back-off (5 s up to
  5 min); a rejected password gives `AccountState::Error` and stops. The local
  library, search and queue work in both states.
- Sign-out deletes the secret, revokes the grant (best effort), clears the
  queue and keeps the synced library.

- `AccountCommand::ListGrants` and `RevokeGrant` use the v1 grants API and need
  `ServerCapabilities::v1_grants`; without it they answer `Unavailable`. They
  are covered by wiremock tests only, because no fixture server has `/api/v1`.

## Smart playlists

- `PlaylistInfo::smart` and the library's `playlists.smart` / `playlists.rules`
  columns come from the native `/api/playlist` at playlist sync. If that call
  fails the playlists still sync, without rules.
- Songs get every tag in `song_tags` (lower-case names) from the native
  `/api/song` `tags` map, so rules on `genre`, `mood`, `composer` and custom
  tags match locally. A full sync reads that listing once up front, because
  `getAlbum` carries only genres. Without the native API only `genre` rows
  (from the Subsonic `genres` list) exist, and rules on other tags match
  nothing offline.
- `smart_preview` counts the whole match, not just the rows it returns.

## Sync

- First connect runs a full sync; later connects and every 15 minutes run an
  incremental one. Subsonic songs carry no `updatedAt`, so after a full sync
  core sets the incremental watermark to the newest `updatedAt` that the native
  `/api/song` listing showed *before* the sync began.
- Without the native API (no password, or `/api` gone) incremental sync falls
  back to a full sync.

## Playback

- The engine cannot decode Opus (Symphonia 0.6 has no Opus codec), so the
  transcode fallback asks for `mp3` for lossy sources and `flac` otherwise,
  not `opus` as the plan says.
- `savePlayQueue` runs every 30 s while playing and on shutdown, and carries at
  most 500 songs around the current one. The full queue is also written to
  `<data_dir>/queue.json` and restored (stopped, at the saved position) on the
  next start.

## Tests

```text
cargo test -p ndp-core                                  # offline
export DOCKER_CONTEXT=default
export $(tool/navidrome-fixture.sh up | grep '^NDP_')
cargo test -p ndp-core --test e2e -- --ignored --nocapture
tool/navidrome-fixture.sh down
```
