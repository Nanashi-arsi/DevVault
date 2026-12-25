//! SQLite storage: connection setup, migrations, and repository implementations.

mod cards;
mod schema;

use std::path::Path;

use rusqlite::{params, Connection};

use crate::domain::Tag;
use crate::error::{CoreError, CoreResult};
use crate::repositories::TagRepository;

/// Owns the SQLite connection. Foreign keys are enforced on every connection.
pub struct SqliteStore {
    conn: Connection,
}

impl SqliteStore {
    pub fn open(path: impl AsRef<Path>) -> CoreResult<Self> {
        Self::from_connection(Connection::open(path)?)
    }

    /// Opens an SQLCipher database with a passphrase. Returns `InvalidKey` for a wrong passphrase.
    pub fn open_encrypted(path: impl AsRef<Path>, passphrase: &str) -> CoreResult<Self> {
        ensure_sqlcipher()?;
        let conn = Connection::open(path)?;
        apply_key(&conn, passphrase)?;
        verify_key(&conn)?;
        Self::from_connection(conn)
    }

    pub fn open_in_memory() -> CoreResult<Self> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(mut conn: Connection) -> CoreResult<Self> {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
        migrate(&mut conn)?;
        Ok(Self { conn })
    }

    pub fn health_check(&self) -> CoreResult<()> {
        self.conn.query_row("SELECT 1", [], |_| Ok(()))?;
        Ok(())
    }

    /// Raw connection access for diagnostics and tests.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}

/// Whether this build includes SQLCipher. Set by the `sqlcipher` cargo feature.
pub fn sqlcipher_available() -> bool {
    cfg!(feature = "sqlcipher")
}

const NO_SQLCIPHER: &str = "this build has no SQLCipher support; build with the sqlcipher feature";

fn ensure_sqlcipher() -> CoreResult<()> {
    if sqlcipher_available() {
        Ok(())
    } else {
        Err(CoreError::Validation(NO_SQLCIPHER.into()))
    }
}

fn apply_key(conn: &Connection, passphrase: &str) -> CoreResult<()> {
    let escaped = passphrase.replace('\'', "''");
    conn.execute_batch(&format!("PRAGMA key = '{escaped}';"))?;
    Ok(())
}

/// Reads the schema with the key applied. Fails for a wrong key. Also confirms SQLCipher is linked.
fn verify_key(conn: &Connection) -> CoreResult<()> {
    if conn
        .query_row("PRAGMA cipher_version", [], |row| row.get::<_, String>(0))
        .is_err()
    {
        return Err(CoreError::Validation(NO_SQLCIPHER.into()));
    }
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get::<_, i64>(0))
        .map(|_| ())
        .map_err(|_| CoreError::InvalidKey)
}

/// Writes an encrypted copy of a plain database to `target`. The source file is not modified.
pub fn encrypt_copy(source: impl AsRef<Path>, target: impl AsRef<Path>, passphrase: &str) -> CoreResult<()> {
    ensure_sqlcipher()?;
    let target = target
        .as_ref()
        .to_str()
        .ok_or_else(|| CoreError::Validation("target path is not valid UTF-8".into()))?;
    let conn = Connection::open(source)?;
    let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    conn.execute("ATTACH DATABASE ?1 AS encrypted KEY ?2", params![target, passphrase])?;
    conn.query_row("SELECT sqlcipher_export('encrypted')", [], |_| Ok(()))?;
    conn.execute_batch(&format!("PRAGMA encrypted.user_version = {version};"))?;
    conn.execute_batch("DETACH DATABASE encrypted;")?;
    Ok(())
}

fn migrate(conn: &mut Connection) -> CoreResult<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version < 1 {
        let tx = conn.transaction()?;
        tx.execute_batch(schema::SCHEMA_V1)?;
        tx.execute_batch("PRAGMA user_version = 1;")?;
        tx.commit()?;
    }
    Ok(())
}

impl TagRepository for SqliteStore {
    fn list_tags(&self) -> CoreResult<Vec<Tag>> {
        let mut stmt = self.conn.prepare("SELECT id, name FROM tag ORDER BY name")?;
        let rows = stmt.query_map([], |row| {
            Ok(Tag {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?;
        let mut tags = Vec::new();
        for row in rows {
            tags.push(row?);
        }
        Ok(tags)
    }
}
