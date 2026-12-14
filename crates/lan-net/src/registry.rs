use crate::protocol::DeviceView;
use crate::Result;
use rusqlite::{params, Connection, OptionalExtension};

/// Device registry lives in the host database, owned by `lan-net`.
/// Products add their own tables next to it.
pub fn init_devices(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS lan_devices (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            token_hash TEXT NOT NULL UNIQUE,
            created_at TEXT NOT NULL,
            last_seen_at TEXT,
            revoked_at TEXT
        );",
    )?;
    Ok(())
}

#[derive(Clone, Debug)]
pub struct DeviceRecord {
    pub id: String,
    pub name: String,
}

pub fn register_device(
    conn: &Connection,
    device_id: &str,
    name: &str,
    token_hash: &str,
    now_rfc3339: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO lan_devices (id, name, token_hash, created_at, revoked_at)
         VALUES (?1, ?2, ?3, ?4, NULL)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            token_hash = excluded.token_hash,
            revoked_at = NULL",
        params![device_id, name, token_hash, now_rfc3339],
    )?;
    Ok(())
}

pub fn device_by_token_hash(conn: &Connection, token_hash: &str) -> Result<Option<DeviceRecord>> {
    let row = conn
        .query_row(
            "SELECT id, name FROM lan_devices
             WHERE token_hash = ?1 AND revoked_at IS NULL",
            params![token_hash],
            |row| {
                Ok(DeviceRecord {
                    id: row.get(0)?,
                    name: row.get(1)?,
                })
            },
        )
        .optional()?;
    Ok(row)
}

pub fn list_devices(conn: &Connection) -> Result<Vec<DeviceView>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, created_at, last_seen_at, revoked_at IS NOT NULL
         FROM lan_devices ORDER BY created_at ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(DeviceView {
            id: row.get(0)?,
            name: row.get(1)?,
            created_at: row.get(2)?,
            last_seen_at: row.get(3)?,
            revoked: row.get(4)?,
        })
    })?;
    let mut devices = Vec::new();
    for row in rows {
        devices.push(row?);
    }
    Ok(devices)
}

pub fn revoke_device(conn: &Connection, device_id: &str, now_rfc3339: &str) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE lan_devices SET revoked_at = ?2 WHERE id = ?1 AND revoked_at IS NULL",
        params![device_id, now_rfc3339],
    )?;
    Ok(changed > 0)
}

pub fn touch_device(conn: &Connection, device_id: &str, now_rfc3339: &str) -> Result<()> {
    conn.execute(
        "UPDATE lan_devices SET last_seen_at = ?2 WHERE id = ?1",
        params![device_id, now_rfc3339],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pairing::{hash_token, new_token};

    fn conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_devices(&conn).unwrap();
        conn
    }

    #[test]
    fn register_lookup_revoke_cycle() {
        let conn = conn();
        let now = "2026-01-01T00:00:00+00:00";
        let token = new_token();
        register_device(&conn, "dev-1", "Desk PC", &hash_token(&token), now).unwrap();
        let found = device_by_token_hash(&conn, &hash_token(&token))
            .unwrap()
            .expect("device");
        assert_eq!(found.id, "dev-1");
        assert_eq!(list_devices(&conn).unwrap().len(), 1);
        assert!(revoke_device(&conn, "dev-1", now).unwrap());
        assert!(device_by_token_hash(&conn, &hash_token(&token))
            .unwrap()
            .is_none());
        assert!(list_devices(&conn).unwrap()[0].revoked);
    }
}
