pub mod focus;
pub mod migrations;
pub mod queries;

use rusqlite::{Connection, Result};
use std::sync::{Arc, Mutex};

/// Thread-safe handle to the SQLite connection.
/// Registered as Tauri managed state so commands can access it.
pub type DbState = Arc<Mutex<Connection>>;

/// Open (or create) the `now.db` file inside `app_data_dir`,
/// enable WAL mode for better concurrent read performance,
/// and run any pending schema migrations.
pub fn open(app_data_dir: &std::path::Path) -> Result<DbState> {
    let db_path = app_data_dir.join("now.db");
    let conn = Connection::open(&db_path)?;

    // WAL mode: readers don't block writers and vice-versa.
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;

    migrations::run(&conn)?;

    Ok(Arc::new(Mutex::new(conn)))
}

/// Seed a tiny example collection tree on a brand-new database so first-time
/// users see the core concept immediately. Existing workspaces are never
/// touched; the caller only invokes this when `now.db` did not exist.
pub fn seed_example_collections(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "INSERT INTO collections (parent_id, name, archived_at)
         SELECT NULL, '数学', NULL WHERE NOT EXISTS (SELECT 1 FROM collections);
         INSERT INTO collections (parent_id, name, archived_at)
         SELECT id, '线性代数', NULL FROM collections
         WHERE parent_id IS NULL AND name = '数学'
           AND NOT EXISTS (SELECT 1 FROM collections WHERE parent_id IS NOT NULL);",
    )
}
