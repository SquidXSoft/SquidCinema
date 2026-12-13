use rusqlite::params;
use serde::Serialize;
use tauri::AppHandle;
use crate::database;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: i64,
    pub name: String,
    pub avatar: String,
    pub kind: String,
    pub pin_enabled: bool,
    pub created_at: String,
}

#[tauri::command]
pub fn list_profiles(app: AppHandle) -> Result<Vec<Profile>, String> {
    let connection = database::connect(&app)?;
    let mut statement = connection.prepare("SELECT id, name, avatar, kind, pin_hash IS NOT NULL, created_at FROM profiles ORDER BY id ASC").map_err(|e| e.to_string())?;
    let rows = statement.query_map([], |row| Ok(Profile {
        id: row.get(0)?, name: row.get(1)?, avatar: row.get(2)?, kind: row.get(3)?, pin_enabled: row.get(4)?, created_at: row.get(5)?,
    })).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_profile(app: AppHandle, name: String, avatar: String, kind: String) -> Result<Profile, String> {
    let clean_name = name.trim();
    if clean_name.is_empty() || clean_name.chars().count() > 32 { return Err("Profile name must contain between 1 and 32 characters.".into()); }
    if !["Administrator", "Standard", "Child"].contains(&kind.as_str()) { return Err("Invalid profile type.".into()); }
    let connection = database::connect(&app)?;
    connection.execute("INSERT INTO profiles(name, avatar, kind) VALUES (?1, ?2, ?3)", params![clean_name, avatar, kind]).map_err(|e| {
        if e.to_string().contains("UNIQUE") { "A profile with this name already exists.".to_string() } else { e.to_string() }
    })?;
    let id = connection.last_insert_rowid();
    let mut statement = connection.prepare("SELECT id, name, avatar, kind, pin_hash IS NOT NULL, created_at FROM profiles WHERE id = ?1").map_err(|e| e.to_string())?;
    statement.query_row([id], |row| Ok(Profile {
        id: row.get(0)?, name: row.get(1)?, avatar: row.get(2)?, kind: row.get(3)?, pin_enabled: row.get(4)?, created_at: row.get(5)?,
    })).map_err(|e| e.to_string())
}
