# Library scanning: bulk pages and delta refreshes

Status: superseded by [session library](session-library.md). Kept for the
measurements and the Navidrome 0.64.2 evidence.

## Decision

A full sync reads the server in one pass: albums from `getAlbumList2` and songs
from one bulk listing, 500 rows a page. On Navidrome the bulk listing is
`/api/song` (it already carries tags, `updatedAt` and `album_id`); on a plain
Subsonic server it is `search3` with an empty query. `getAlbum` is never called
once per album.

Later syncs ask `getScanStatus` first and do nothing when `lastScan` has not
moved. When it has, they read the album list and call `getAlbum` only for the
albums whose entry changed, then read the songs whose `updatedAt` moved through
`/api/song`.

Pages pause 20 ms, carry a resume cursor in `sync_state`, and only a complete
pass may prune. A failed sync records a partial marker and backs off; it does
not start another full walk on the 15-minute tick.

## What the six reference players do

Read from their default branches on 4 December 2026. None of them walks the
library album by album.

| Project | Full walk | Refresh after a change | Guards |
| --- | --- | --- | --- |
| Navia (`crates/navia-core/src/library/sync.rs`) | `search3` empty query per library, 500 a page, artists then albums then songs | `lastScan` marker; album list; `getAlbum` only for albums whose entry moved (`songCount`, `duration`, `coverArt`); native `updatedAt` for retags | 20 ms between pages, per-page resume cursor written with the page, removal only after a complete pass with an unchanged scan marker, full walk every 24 h (7 d with song updates) |
| Sonora (`crates/subsonic/src/client.rs`) | `getAlbumList2` 500 a page, `search3` empty query 500 a page | scan on demand | stops on an empty page, detects a server that ignores offsets, caps scope checks at 100 pages |
| kōan (`crates/koan-core/src/remote/sync.rs`) | `getAlbumList2` 500 a page, `search3` empty query 500 a page | library version check skips an unchanged walk | bounded parallel pages, three attempts with backoff, one sync at a time |
| Hiphile (`crates/hiphile-core/src/library/sync.rs`) | `getAlbumList2` 500 a page, `search3` `all_songs` 500 a page | `getScanStatus` and library modification time, 24 h fallback | stores each page as it arrives, aborts if the library changed mid-walk |
| Mélodie (`crates/melodie-core/src/sync.rs`) | `search3` empty query 500 a page for artists, albums and songs | `lastScan`; recent and frequent albums, `getAlbum` only when counters moved | resumable `from:offset` cursor, partial-copy flag |
| Still (`src/library_loader.rs`) | none, live queries | — | cancellable loaders |

The shared rules: 500 rows a page, an empty page ends the walk (a short page may
be a server cap), a small delay between pages, a cursor that survives a restart,
and `getAlbum` only for albums that changed.

## What Segue did

The first implementation paged `getAlbumList2` and then called `getAlbum` once
per album (`crates/core/src/catalog.rs`, `crates/library/src/sync.rs`). On a
97,574-song, 14,635-album library that is:

| Request | Count |
| --- | --- |
| `getAlbumList2` | 30 |
| `getAlbum`, one per album | 14,635 |
| `/api/song` pages for tags | 98 |
| `/api/song` pages for prune ids | 98 |

About 14,900 requests and three passes over the song table, with no delay and
no resume. Navia reads the same library in roughly 230 requests and one pass.

## Why it changed

Three faults compounded on a large library.

1. **A failed sync never recorded success.** `sync_state` stayed empty, so the
   next launch and every 15-minute tick chose a full sync again and repeated the
   14,900 requests. The local database had all 97,574 songs and no `last_sync`,
   which is the signature of a walk that ended in the prune phase.
2. **Pruning broke on Navidrome 0.64.2.** The native song listing was sorted by
   `updatedAt` and walked past offset 50,000. Navidrome's large-offset query
   path qualifies neither column, so any sort whose column is joined in twice
   answers 500 past 50,000
   ([#6285](https://github.com/navidrome/navidrome/issues/6285), fixed in
   [#6289](https://github.com/navidrome/navidrome/pull/6289)). Measured against
   the 0.64.2 fixture, with `_start=50500`:

   | `_sort` | Answer |
   | --- | --- |
   | `updatedAt` | 500, `ambiguous column name: updated_at` |
   | `id` | 500, `ambiguous column name: id` |
   | `path` | 500, `ambiguous column name: path` |
   | `title` | 200 |

   With 97,574 songs that is page 51, so `all_song_ids` failed and took the sync
   with it. The tag pass hit the same 500 and only lost the back half of the
   tags. The bulk walk therefore sorts by `title`, the one column that still
   pages on 0.64.2.
3. **Every native list request counts the whole table.** Navidrome runs a count
   for `X-Total-Count` on each list call
   ([#5934](https://github.com/navidrome/navidrome/issues/5934)), so 196 pages
   became 196 full scans of 97,000 rows.

A server log from the same period showed `getCoverArt` answering 429 after
17.5 s, `context deadline exceeded` on artwork queue writes, and
`stat /share/Music/...: connection timed out` on artwork, transcode and lyrics,
then the container restarting. The 429s were Navidrome's web UI
(`c=NavidromeUI`, `size=300&square=true`), not Segue, and the storage timeouts
are the server's own network mount. The scan did not cause those, but the
repeat-every-15-minutes loop kept the server from recovering.

## How the scan works now

1. `getAlbumList2` for album metadata, 500 a page (the protocol cap).
2. One bulk song listing: `/api/song` pages of 1,000 sorted by `title` when the
   native API answers, otherwise `search3` with an empty query. Tags and ids
   come from the same pass, so `load_native_tags` and the separate
   `all_song_ids` scan are gone.
3. `getScanStatus` before a refresh. Unchanged `lastScan` means nothing to do;
   a scan running on the server also defers the refresh.
4. Delta refresh: the album list, `getAlbum` only for albums whose `songCount`,
   `duration` or `coverArt` moved, and `/api/song` from the newest `updatedAt`
   for retagged songs.
5. 20 ms between pages, a resume cursor per page in `sync_state`, and prune
   only after a complete pass. The walk counts unique ids against the server's
   `X-Total-Count` (or the album list's song total when the server reports no
   total) and skips the prune when the listing is short, so a paging gap can
   never mark live songs missing.
6. A failed walk leaves a partial marker and backs off instead of retrying on
   the 15-minute tick. A complete walk runs at least every 24 hours, because
   deletions are only visible in a full listing.

The count for the 97,574-song library: 30 album pages plus 98 song pages, about
128 requests for a full walk where the old code made 14,900.

## Done when

- A full sync of the 100,000-song fixture makes fewer than 200 requests.
- A second sync with an unchanged `lastScan` makes one request.
- Interrupting a sync and starting it again resumes at the saved page.
- A tag change on the server appears after one delta refresh.
- A removed file disappears after a complete walk, and never before one.

## Where it lives

- [`crates/library/src/sync.rs`](../../crates/library/src/sync.rs): the walk,
  the refresh, the cursor, the prune guard and the back-off.
- [`crates/core/src/catalog.rs`](../../crates/core/src/catalog.rs): the bulk
  listing, the scan marker and the per-album reads.
- [`crates/navidrome/src/subsonic/mod.rs`](../../crates/navidrome/src/subsonic/mod.rs):
  `getScanStatus`.
- [`crates/library/tests/library.rs`](../../crates/library/tests/library.rs):
  the walk shape, resume, unchanged-marker, short-listing and prune tests.
  The fixture test runs the same path against Navidrome 0.65.0 and 0.64.2.
