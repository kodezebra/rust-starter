use crate::error::Result;
use rusqlite::Connection;
use std::path::Path;

/// Open the host database with the settings every product here needs:
/// WAL for concurrent readers, a busy timeout for local write contention.
pub fn open(path: &Path) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "busy_timeout", 5000)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(conn)
}

/// Product schema + the shared `lan-net` device registry.
pub fn init_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(include_str!("migrations/0001_notes.sql"))?;
    lan_net::registry::init_devices(conn)?;
    Ok(())
}
