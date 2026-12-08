mod classes;
mod collation;
mod coverage;
mod domain_tags;
mod helpers;
mod inbox_items;
mod observations;
mod reports;
mod settings;
mod students;

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::error::CoreError;
use crate::migrations::apply_migrations;

pub const DB_PATH_ENV: &str = "FIELDNOTES_DB_PATH";

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open_default() -> Result<Self, CoreError> {
        let path = resolve_db_path()?;
        Self::open_path(&path)
    }

    pub fn open_path(path: &Path) -> Result<Self, CoreError> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        Self::from_connection(conn)
    }

    pub fn open_in_memory() -> Result<Self, CoreError> {
        let conn = Connection::open_in_memory()?;
        Self::from_connection(conn)
    }

    fn from_connection(mut conn: Connection) -> Result<Self, CoreError> {
        apply_pragmas(&conn)?;
        apply_migrations(&mut conn)?;
        Ok(Self { conn })
    }

    /// Returns SQLite's `PRAGMA data_version`, which increments only when another
    /// connection commits a write to the database file.
    pub fn data_version(&self) -> Result<i64, CoreError> {
        let version: i64 = self
            .conn
            .pragma_query_value(None, "data_version", |row| row.get(0))?;
        Ok(version)
    }
}

pub fn resolve_db_path() -> Result<PathBuf, CoreError> {
    if let Some(override_path) = std::env::var_os(DB_PATH_ENV)
        && !override_path.is_empty()
    {
        return Ok(PathBuf::from(override_path));
    }
    let data_dir = dirs::data_dir().ok_or(CoreError::DataDirectoryUnavailable)?;
    Ok(data_dir.join("FieldNotes").join("fieldnotes.db"))
}

fn apply_pragmas(conn: &Connection) -> Result<(), CoreError> {
    // busy_timeout must run before journal_mode = WAL so concurrent openers wait
    // instead of failing immediately with SQLITE_BUSY.
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;
         PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;",
    )?;
    Ok(())
}
