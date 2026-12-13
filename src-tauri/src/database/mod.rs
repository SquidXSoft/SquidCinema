use rusqlite::Connection;
use std::{fs, path::PathBuf};
use tauri::Manager;

pub fn database_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let dir = base.join("database");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("squidcinema.db"))
}
pub fn connect(app: &tauri::AppHandle) -> Result<Connection, String> {
    let connection = Connection::open(database_path(app)?).map_err(|e| e.to_string())?;
    connection.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL;").map_err(|e| e.to_string())?;
    Ok(connection)
}
pub fn initialize(app: &tauri::AppHandle) -> Result<(), String> {
    let c = connect(app)?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations(version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
    CREATE TABLE IF NOT EXISTS profiles(id INTEGER PRIMARY KEY AUTOINCREMENT,name TEXT NOT NULL UNIQUE COLLATE NOCASE,avatar TEXT NOT NULL DEFAULT '🦑',kind TEXT NOT NULL DEFAULT 'Standard' CHECK(kind IN ('Administrator','Standard','Child')),pin_hash TEXT,created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
    CREATE TABLE IF NOT EXISTS library_folders(id INTEGER PRIMARY KEY AUTOINCREMENT,path TEXT NOT NULL UNIQUE,category TEXT NOT NULL DEFAULT 'all',added_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
    CREATE TABLE IF NOT EXISTS media_items(id INTEGER PRIMARY KEY AUTOINCREMENT,path TEXT NOT NULL UNIQUE,title TEXT NOT NULL,category TEXT NOT NULL,extension TEXT NOT NULL,modified_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
    CREATE TABLE IF NOT EXISTS watchlist(profile_id INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,media_id INTEGER NOT NULL REFERENCES media_items(id) ON DELETE CASCADE,added_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,PRIMARY KEY(profile_id,media_id));
    CREATE TABLE IF NOT EXISTS collections(id INTEGER PRIMARY KEY AUTOINCREMENT,profile_id INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,name TEXT NOT NULL,created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,UNIQUE(profile_id,name));
    CREATE TABLE IF NOT EXISTS playback_progress(profile_id INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,media_id INTEGER NOT NULL REFERENCES media_items(id) ON DELETE CASCADE,position_seconds REAL NOT NULL DEFAULT 0,duration_seconds REAL NOT NULL DEFAULT 0,updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,PRIMARY KEY(profile_id,media_id));
    INSERT OR IGNORE INTO schema_migrations(version) VALUES(1);
    INSERT OR IGNORE INTO schema_migrations(version) VALUES(2);
    CREATE TABLE IF NOT EXISTS profile_preferences(profile_id INTEGER PRIMARY KEY REFERENCES profiles(id) ON DELETE CASCADE, language TEXT NOT NULL DEFAULT 'fr', volume REAL NOT NULL DEFAULT 1.0, subtitle_language TEXT NOT NULL DEFAULT 'auto', audio_language TEXT NOT NULL DEFAULT 'auto', playback_speed REAL NOT NULL DEFAULT 1.0, autoplay INTEGER NOT NULL DEFAULT 1, primary_color TEXT NOT NULL DEFAULT '#8B5CF6', secondary_color TEXT NOT NULL DEFAULT '#22D3EE');
    CREATE TABLE IF NOT EXISTS collection_details(collection_id INTEGER PRIMARY KEY REFERENCES collections(id) ON DELETE CASCADE, description TEXT NOT NULL DEFAULT '', artwork_path TEXT);
    CREATE TABLE IF NOT EXISTS collection_media(collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE, media_id INTEGER NOT NULL REFERENCES media_items(id) ON DELETE CASCADE, PRIMARY KEY(collection_id,media_id));
    CREATE TABLE IF NOT EXISTS daily_suggestions(profile_id INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE, suggestion_date TEXT NOT NULL, media_id INTEGER NOT NULL REFERENCES media_items(id) ON DELETE CASCADE, PRIMARY KEY(profile_id,suggestion_date));
    CREATE TABLE IF NOT EXISTS media_artwork(media_id INTEGER PRIMARY KEY REFERENCES media_items(id) ON DELETE CASCADE, thumbnail_path TEXT NOT NULL);
    INSERT OR IGNORE INTO schema_migrations(version) VALUES(3);") .map_err(|e| e.to_string())?;
    Ok(())
}
