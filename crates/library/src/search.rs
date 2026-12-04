//! Offline search: FTS5 prefix candidates re-ranked with `nucleo`.

use nucleo::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo::{Config, Matcher, Utf32Str};
use rusqlite::params;

use crate::db::Library;
use crate::error::Result;
use crate::model::{AlbumRow, ArtistRow, PlaylistRow, SongRow};
use crate::query::LibraryFilter;

/// Which groups to search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchKind {
    /// Every group.
    #[default]
    All,
    /// Songs only.
    Songs,
    /// Albums only.
    Albums,
    /// Artists only.
    Artists,
    /// Playlists only.
    Playlists,
}

/// Search hits grouped by kind, best first. Groups not searched are empty.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchResults {
    /// Matching songs.
    pub songs: Vec<SongRow>,
    /// Matching albums.
    pub albums: Vec<AlbumRow>,
    /// Matching artists.
    pub artists: Vec<ArtistRow>,
    /// Matching playlists.
    pub playlists: Vec<PlaylistRow>,
}

/// How many FTS candidates are fetched per requested result before re-ranking.
///
/// Candidates come in index order, without `ORDER BY rank`: sorting every hit
/// by BM25 costs 10 to 25 ms when a short prefix matches tens of thousands of
/// songs, which blows the 20 ms budget. A generous candidate pool re-ranked by
/// `nucleo` gives better ordering for the typed text anyway, and longer
/// queries narrow the pool until it holds every hit.
const CANDIDATE_FACTOR: u32 = 50;
const MIN_CANDIDATES: u32 = 1000;

/// Builds an FTS5 query from user input: every alphanumeric run becomes a
/// quoted prefix term, so no input can inject FTS syntax. `None` when the
/// input has no searchable characters.
pub fn fts_query(input: &str) -> Option<String> {
    let terms: Vec<String> = input
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| format!("\"{t}\"*"))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

struct Ranker {
    pattern: Pattern,
    matcher: Matcher,
    buf: Vec<char>,
}

impl Ranker {
    fn new(query: &str) -> Self {
        Self {
            pattern: Pattern::new(
                query,
                CaseMatching::Ignore,
                Normalization::Smart,
                AtomKind::Fuzzy,
            ),
            matcher: Matcher::new(Config::DEFAULT),
            buf: Vec::new(),
        }
    }

    /// Scores `haystack`; candidates the fuzzy matcher rejects keep a score of
    /// zero so FTS matches are never dropped (FTS already proved the prefixes).
    fn score(&mut self, haystack: &str) -> u32 {
        self.pattern
            .score(Utf32Str::new(haystack, &mut self.buf), &mut self.matcher)
            .unwrap_or(0)
    }

    /// Sorts by descending score; equal scores prefer the shorter text (a
    /// closer match), then keep index order.
    fn rank<T>(&mut self, items: Vec<T>, text: impl Fn(&T) -> String, limit: usize) -> Vec<T> {
        let mut scored: Vec<(u32, usize, T)> = items
            .into_iter()
            .map(|i| {
                let t = text(&i);
                (self.score(&t), t.chars().count(), i)
            })
            .collect();
        scored.sort_by_key(|(s, len, _)| (std::cmp::Reverse(*s), *len));
        scored.into_iter().take(limit).map(|(_, _, i)| i).collect()
    }
}

impl Library {
    /// Searches songs, albums, artists and playlists from the local copy.
    /// Works offline. `limit_per_group` caps each group.
    pub fn search(
        &self,
        query: &str,
        library: &LibraryFilter,
        kind: SearchKind,
        limit_per_group: u32,
    ) -> Result<SearchResults> {
        let mut out = SearchResults::default();
        let Some(fts) = fts_query(query) else {
            return Ok(out);
        };
        let mut ranker = Ranker::new(query);
        let limit = limit_per_group as usize;
        let cand = (limit_per_group * CANDIDATE_FACTOR).max(MIN_CANDIDATES);
        let want = |k| kind == SearchKind::All || kind == k;

        self.read(|c| {
            if want(SearchKind::Songs) {
                let sql = format!(
                    "SELECT {} FROM songs_fts f JOIN songs s ON s.rid = f.rowid
                     WHERE songs_fts MATCH ?1 AND {} LIMIT ?2",
                    SongRow::COLUMNS,
                    library.sql("s.library_id")
                );
                let rows: Vec<SongRow> = c
                    .prepare_cached(&sql)?
                    .query_map(params![fts, cand], SongRow::from_row)?
                    .collect::<Result<_, _>>()?;
                out.songs = ranker.rank(
                    rows,
                    |s| {
                        format!(
                            "{} {} {}",
                            s.title,
                            s.artist.as_deref().unwrap_or(""),
                            s.album.as_deref().unwrap_or("")
                        )
                    },
                    limit,
                );
            }
            if want(SearchKind::Albums) {
                let sql = format!(
                    "SELECT {} FROM albums_fts f JOIN albums a ON a.rid = f.rowid
                     WHERE albums_fts MATCH ?1 AND {} LIMIT ?2",
                    AlbumRow::COLUMNS,
                    library.sql("a.library_id")
                );
                let rows: Vec<AlbumRow> = c
                    .prepare_cached(&sql)?
                    .query_map(params![fts, cand], AlbumRow::from_row)?
                    .collect::<Result<_, _>>()?;
                out.albums = ranker.rank(
                    rows,
                    |a| format!("{} {}", a.name, a.artist.as_deref().unwrap_or("")),
                    limit,
                );
            }
            if want(SearchKind::Artists) {
                let scope = match &library.library_ids {
                    None => "1".to_owned(),
                    Some(_) => format!(
                        "(EXISTS (SELECT 1 FROM albums al WHERE al.artist_id = ar.id AND {}) \
                         OR EXISTS (SELECT 1 FROM songs s WHERE s.artist_id = ar.id AND s.missing = 0 AND {}))",
                        library.sql("al.library_id"),
                        library.sql("s.library_id")
                    ),
                };
                let sql = format!(
                    "SELECT ar.id, ar.name, ar.cover_art, ar.rating, ar.loved,
                       (SELECT COUNT(*) FROM albums al WHERE al.artist_id = ar.id),
                       (SELECT COUNT(*) FROM songs s WHERE s.artist_id = ar.id AND s.missing = 0)
                     FROM artists_fts f JOIN artists ar ON ar.rid = f.rowid
                     WHERE artists_fts MATCH ?1 AND {scope} LIMIT ?2"
                );
                let rows: Vec<ArtistRow> = c
                    .prepare_cached(&sql)?
                    .query_map(params![fts, cand], |r| {
                        Ok(ArtistRow {
                            id: r.get(0)?,
                            name: r.get(1)?,
                            cover_art: r.get(2)?,
                            rating: r.get(3)?,
                            loved: r.get(4)?,
                            album_count: r.get(5)?,
                            song_count: r.get(6)?,
                        })
                    })?
                    .collect::<Result<_, _>>()?;
                out.artists = ranker.rank(rows, |a| a.name.clone(), limit);
            }
            if want(SearchKind::Playlists) {
                let rows: Vec<PlaylistRow> = c
                    .prepare_cached(
                        "SELECT p.id, p.name, p.public, p.owner, p.song_count, p.duration, p.smart, p.rules
                         FROM playlists_fts f JOIN playlists p ON p.rid = f.rowid
                         WHERE playlists_fts MATCH ?1 LIMIT ?2",
                    )?
                    .query_map(params![fts, cand], |r| {
                        Ok(PlaylistRow {
                            id: r.get(0)?,
                            name: r.get(1)?,
                            public: r.get(2)?,
                            owner: r.get(3)?,
                            song_count: r.get(4)?,
                            duration: r.get(5)?,
                            smart: r.get(6)?,
                            rules: r.get(7)?,
                        })
                    })?
                    .collect::<Result<_, _>>()?;
                out.playlists = ranker.rank(rows, |p| p.name.clone(), limit);
            }
            Ok(())
        })?;
        Ok(out)
    }
}
