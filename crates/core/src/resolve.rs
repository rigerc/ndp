//! Turning a [`QueueSource`] into songs, and evaluating smart playlist rules
//! against the local library.

use std::sync::Arc;

use ndp_library::{Library, LibraryFilter, SongRow};
use ndp_navidrome::NativeApi;
use ndp_smart::{CompileOptions, Criteria, SqlValue, compile};
use rusqlite::types::Value;

use crate::command::QueueSource;
use crate::ctx::Ctx;
use crate::dto::SongInfo;
use crate::error::{CoreError, Result};
use crate::queue::{QueueSourceInfo, SourceKind};

fn sql_values(params: Vec<SqlValue>) -> Vec<Value> {
    params
        .into_iter()
        .map(|p| match p {
            SqlValue::Null => Value::Null,
            SqlValue::Integer(i) => Value::Integer(i),
            SqlValue::Real(r) => Value::Real(r),
            SqlValue::Text(t) => Value::Text(t),
        })
        .collect()
}

fn options(filter: &LibraryFilter, count_only: bool, page_limit: Option<u32>) -> CompileOptions {
    CompileOptions {
        now: jiff::Timestamp::now(),
        library_ids: filter.library_ids.clone(),
        count_only,
        page_limit,
    }
}

/// The songs matching `criteria`, in the rules' sort order. `page_limit`
/// caps the rows (the preview's 50).
pub(crate) fn evaluate(
    library: &Library,
    criteria: &Criteria,
    filter: &LibraryFilter,
    page_limit: Option<u32>,
) -> Result<Vec<SongRow>> {
    let query = compile(criteria, &options(filter, false, page_limit))
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    Ok(library.query_smart(&query.sql, sql_values(query.params))?)
}

/// How many songs match `criteria` (before `page_limit`, after the rules' own
/// limit).
pub(crate) fn count(library: &Library, criteria: &Criteria, filter: &LibraryFilter) -> Result<i64> {
    // `count_smart` wraps the query in its own COUNT(*), so ask for the ids.
    let query = compile(criteria, &options(filter, false, None))
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    Ok(library.count_smart(&query.sql, sql_values(query.params))?)
}

/// Songs and a description of where they came from.
pub(crate) struct Resolved {
    pub rows: Vec<SongRow>,
    pub source: QueueSourceInfo,
}

fn info(kind: SourceKind, id: Option<String>, name: Option<String>) -> QueueSourceInfo {
    QueueSourceInfo { kind, id, name }
}

pub(crate) async fn resolve(ctx: &Arc<Ctx>, source: QueueSource) -> Result<Resolved> {
    let filter = ctx.library_filter();
    // Smart playlists read their rules from the server first.
    let rules = if let QueueSource::SmartPlaylist { id } = &source {
        fetch_rules(ctx, id).await
    } else {
        None
    };
    let library = ctx.library.clone();
    tokio::task::spawn_blocking(move || resolve_local(&library, &filter, source, rules))
        .await
        .map_err(CoreError::internal)?
}

async fn fetch_rules(ctx: &Arc<Ctx>, id: &str) -> Option<Criteria> {
    Criteria::from_value(fetch_raw_rules(ctx, id).await?).ok()
}

/// The server's rules JSON for a smart playlist, unchanged. `None` for a
/// regular playlist, or when the native API is unavailable.
pub(crate) async fn fetch_raw_rules(ctx: &Arc<Ctx>, id: &str) -> Option<serde_json::Value> {
    let session = ctx.session()?;
    let native = session.server.native()?;
    native.playlist(id).await.ok()?.rules
}

fn playlist_name(library: &Library, id: &str) -> Option<String> {
    library
        .playlists()
        .ok()?
        .into_iter()
        .find(|p| p.id == id)
        .map(|p| p.name)
}

fn resolve_local(
    library: &Library,
    filter: &LibraryFilter,
    source: QueueSource,
    rules: Option<Criteria>,
) -> Result<Resolved> {
    let resolved = match source {
        QueueSource::Album { id } => {
            let (album, rows) = library
                .album_with_songs(&id)?
                .ok_or_else(|| CoreError::NotFound(format!("album {id}")))?;
            Resolved {
                rows,
                source: info(SourceKind::Album, Some(id), Some(album.name)),
            }
        }
        QueueSource::Playlist { id } => Resolved {
            rows: library.playlist_songs(&id)?,
            source: info(
                SourceKind::Playlist,
                Some(id.clone()),
                playlist_name(library, &id),
            ),
        },
        QueueSource::SmartPlaylist { id } => {
            let local = rules.and_then(|c| evaluate(library, &c, filter, None).ok());
            let rows = match local {
                Some(rows) => rows,
                // No readable rules, or rules we cannot run here: use what
                // the server evaluated at the last sync.
                None => library.playlist_songs(&id)?,
            };
            Resolved {
                rows,
                source: info(
                    SourceKind::SmartPlaylist,
                    Some(id.clone()),
                    playlist_name(library, &id),
                ),
            }
        }
        QueueSource::SmartCriteria { criteria, name } => Resolved {
            rows: evaluate(library, &criteria, filter, None)?,
            source: info(SourceKind::SmartPlaylist, None, name),
        },
        QueueSource::Songs { ids, name } => Resolved {
            rows: library.songs_by_ids(&ids)?,
            source: info(SourceKind::Songs, None, name),
        },
        QueueSource::Artist { id } => {
            let mut rows = Vec::new();
            for album in library.artist_albums(&id, filter)? {
                if let Some((_, songs)) = library.album_with_songs(&album.id)? {
                    rows.extend(songs);
                }
            }
            let name = library
                .artists(filter)?
                .into_iter()
                .find(|a| a.id == id)
                .map(|a| a.name);
            Resolved {
                rows,
                source: info(SourceKind::Artist, Some(id), name),
            }
        }
    };
    Ok(resolved)
}

/// The first `limit` matches and the total count, for the editor preview.
pub(crate) fn preview(
    library: &Library,
    criteria: &Criteria,
    filter: &LibraryFilter,
    limit: u32,
) -> Result<(i64, Vec<SongInfo>)> {
    let total = count(library, criteria, filter)?;
    let rows = evaluate(library, criteria, filter, Some(limit))?;
    Ok((total, rows.iter().map(SongInfo::from).collect()))
}
