//! Proves the bundled SQLite build has FTS5 through the session schema.

use ndp_library::{Library, LibraryFilter, SearchKind, SongRecord};

#[test]
fn bundled_sqlite_supports_fts5_through_the_session_schema()
-> Result<(), Box<dyn std::error::Error>> {
    let lib = Library::session()?;
    lib.upsert_songs(&[SongRecord {
        id: "s1".into(),
        library_id: 1,
        title: "Blue Train".into(),
        ..SongRecord::default()
    }])?;

    // The schema's own FTS table accepts MATCH queries.
    lib.transaction(|tx| {
        let title: String = tx.query_row(
            "SELECT title FROM songs_fts WHERE songs_fts MATCH ?1",
            ["blue"],
            |row| row.get(0),
        )?;
        assert_eq!(title, "Blue Train");
        Ok(())
    })?;

    // And the library search path finds the row.
    let r = lib.search("blue", &LibraryFilter::all(), SearchKind::Songs, 5)?;
    assert_eq!(r.songs.len(), 1);
    Ok(())
}
