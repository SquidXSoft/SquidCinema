use rusqlite::Connection;
use std::{fs, path::PathBuf, result::Result};
use tauri::Manager;

pub fn database_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let database_dir = base.join("database");
    fs::create_dir_all(&database_dir).map_err(|e| e.to_string())?;
    Ok(database_dir.join("squidcinema.db"))
}

pub fn connect(app: &tauri::AppHandle) -> Result<Connection, String> {
    let path = database_path(app)?;
    let connection = Connection::open(path).map_err(|e| e.to_string())?;
    connection.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;").map_err(|e| e.to_string())?;
    Ok(connection)
}

pub fn initialize(app: &tauri::AppHandle) -> Result<(), String> {
    let connection = connect(app)?;
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        CREATE TABLE IF NOT EXISTS profiles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE COLLATE NOCASE,
            avatar TEXT NOT NULL DEFAULT '🦑',
            kind TEXT NOT NULL DEFAULT 'Standard' CHECK(kind IN ('Administrator','Standard','Child')),
            pin_hash TEXT,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        INSERT OR IGNORE INTO schema_migrations(version) VALUES (1);"
    ).map_err(|e| e.to_string())?;
    Ok(())
}
