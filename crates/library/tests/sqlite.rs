use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

#[test]
fn bundled_sqlite_supports_fts5_migrations() -> Result<(), Box<dyn std::error::Error>> {
    let mut connection = Connection::open_in_memory()?;
    let migrations = Migrations::new(vec![M::up(
        "CREATE VIRTUAL TABLE tracks_fts USING fts5(title);",
    )]);
    migrations.to_latest(&mut connection)?;

    connection.execute("INSERT INTO tracks_fts (title) VALUES (?1)", ["Blue Train"])?;
    let title: String = connection.query_row(
        "SELECT title FROM tracks_fts WHERE tracks_fts MATCH ?1",
        ["blue"],
        |row| row.get(0),
    )?;
    assert_eq!(title, "Blue Train");
    Ok(())
}
