use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}, process::Command};
use tauri::{AppHandle, Manager};

use crate::database;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProfilePreferences {
    pub profile_id: i64,
    pub language: String,
    pub volume: f64,
    pub subtitle_language: String,
    pub audio_language: String,
    pub playback_speed: f64,
    pub autoplay: bool,
    pub show_file_extensions: bool,
    pub primary_color: String,
    pub secondary_color: String,
}

fn ensure_v3(app: &AppHandle) -> Result<(), String> {
    let c = database::connect(app)?;
    c.execute_batch(include_str!("../../schema_v3.sql")).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_profile_preferences(app: AppHandle, profile_id: i64) -> Result<ProfilePreferences, String> {
    ensure_v3(&app)?;
    let c = database::connect(&app)?;
    c.execute("INSERT OR IGNORE INTO profile_preferences(profile_id) VALUES(?1)", [profile_id]).map_err(|e| e.to_string())?;
    c.query_row(
        "SELECT profile_id,language,volume,subtitle_language,audio_language,playback_speed,autoplay,show_file_extensions,primary_color,secondary_color FROM profile_preferences WHERE profile_id=?1",
        [profile_id],
        |r| Ok(ProfilePreferences {
            profile_id: r.get(0)?, language: r.get(1)?, volume: r.get(2)?,
            subtitle_language: r.get(3)?, audio_language: r.get(4)?, playback_speed: r.get(5)?,
            autoplay: r.get::<_, i64>(6)? != 0, show_file_extensions: r.get::<_, i64>(7)? != 0,
            primary_color: r.get(8)?, secondary_color: r.get(9)?,
        })
    ).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_profile_preferences(app: AppHandle, preferences: ProfilePreferences) -> Result<(), String> {
    if !(0.0..=1.0).contains(&preferences.volume) || !(0.25..=4.0).contains(&preferences.playback_speed) {
        return Err("Valeur de volume ou de vitesse invalide.".into());
    }
    for color in [&preferences.primary_color, &preferences.secondary_color] {
        if color.len() != 7 || !color.starts_with('#') || !color[1..].chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("Couleur HEX invalide.".into());
        }
    }
    ensure_v3(&app)?;
    let c = database::connect(&app)?;
    c.execute(
      "INSERT INTO profile_preferences(profile_id,language,volume,subtitle_language,audio_language,playback_speed,autoplay,show_file_extensions,primary_color,secondary_color,updated_at)
       VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,CURRENT_TIMESTAMP)
       ON CONFLICT(profile_id) DO UPDATE SET language=excluded.language,volume=excluded.volume,subtitle_language=excluded.subtitle_language,audio_language=excluded.audio_language,playback_speed=excluded.playback_speed,autoplay=excluded.autoplay,show_file_extensions=excluded.show_file_extensions,primary_color=excluded.primary_color,secondary_color=excluded.secondary_color,updated_at=CURRENT_TIMESTAMP",
      params![preferences.profile_id, preferences.language, preferences.volume, preferences.subtitle_language, preferences.audio_language, preferences.playback_speed, preferences.autoplay as i64, preferences.show_file_extensions as i64, preferences.primary_color, preferences.secondary_color]
    ).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn update_collection_details(app: AppHandle, collection_id: i64, description: String, artwork_path: Option<String>) -> Result<(), String> {
    ensure_v3(&app)?;
    let c = database::connect(&app)?;
    c.execute("INSERT INTO collection_details(collection_id,description,artwork_path) VALUES(?1,?2,?3) ON CONFLICT(collection_id) DO UPDATE SET description=excluded.description,artwork_path=excluded.artwork_path",
        params![collection_id, description.trim(), artwork_path]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_media_to_collection(app: AppHandle, collection_id: i64, media_id: i64) -> Result<(), String> {
    ensure_v3(&app)?;
    let c = database::connect(&app)?;
    c.execute("INSERT OR IGNORE INTO collection_media(collection_id,media_id) VALUES(?1,?2)", params![collection_id,media_id]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn remove_media_from_collection(app: AppHandle, collection_id: i64, media_id: i64) -> Result<(), String> {
    let c = database::connect(&app)?;
    c.execute("DELETE FROM collection_media WHERE collection_id=?1 AND media_id=?2", params![collection_id,media_id]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn list_collection_media(app: AppHandle, collection_id: i64) -> Result<Vec<serde_json::Value>, String> {
    let c = database::connect(&app)?;
    let mut s = c.prepare("SELECT m.id,m.path,m.title,m.category,m.extension FROM media_items m JOIN collection_media cm ON cm.media_id=m.id WHERE cm.collection_id=?1 ORDER BY m.title COLLATE NOCASE").map_err(|e| e.to_string())?;
    let rows = s.query_map([collection_id], |r| Ok(serde_json::json!({
      "id": r.get::<_,i64>(0)?, "path": r.get::<_,String>(1)?, "title": r.get::<_,String>(2)?,
      "category": r.get::<_,String>(3)?, "extension": r.get::<_,String>(4)?
    }))).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>,_>>().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_daily_suggestion(app: AppHandle, profile_id: i64) -> Result<Option<serde_json::Value>, String> {
    ensure_v3(&app)?;
    let c = database::connect(&app)?;
    let today: String = c.query_row("SELECT date('now','localtime')", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    let existing: Option<i64> = c.query_row("SELECT media_id FROM daily_suggestions WHERE profile_id=?1 AND suggestion_date=?2", params![profile_id,today], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
    let id = if let Some(id) = existing { id } else {
        let picked: Option<i64> = c.query_row("SELECT id FROM media_items WHERE category!='music' ORDER BY random() LIMIT 1", [], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
        let Some(id) = picked else { return Ok(None) };
        c.execute("INSERT OR REPLACE INTO daily_suggestions(profile_id,suggestion_date,media_id) VALUES(?1,?2,?3)", params![profile_id,today,id]).map_err(|e| e.to_string())?;
        id
    };
    c.query_row("SELECT json_object('id',id,'path',path,'title',title,'category',category,'extension',extension) FROM media_items WHERE id=?1", [id], |r| r.get(0)).optional().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reroll_daily_suggestion(app: AppHandle, profile_id: i64) -> Result<Option<serde_json::Value>, String> {
    let c = database::connect(&app)?;
    let today: String = c.query_row("SELECT date('now','localtime')", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    let current: Option<i64> = c.query_row("SELECT media_id FROM daily_suggestions WHERE profile_id=?1 AND suggestion_date=?2", params![profile_id,today], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
    let picked: Option<i64> = c.query_row("SELECT id FROM media_items WHERE category!='music' AND (?1 IS NULL OR id != ?1) ORDER BY random() LIMIT 1", [current], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
    let Some(id) = picked else { return Ok(None) };
    c.query_row("SELECT json_object('id',id,'path',path,'title',title,'category',category,'extension',extension) FROM media_items WHERE id=?1", [id], |r| r.get(0)).optional().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_media_thumbnail(app: AppHandle, media_id: i64, thumbnail_path: String) -> Result<(), String> {
    ensure_v3(&app)?;
    let path = PathBuf::from(&thumbnail_path);
    if !path.is_file() { return Err("Le fichier miniature n'existe pas.".into()); }
    let c = database::connect(&app)?;
    c.execute("INSERT INTO media_artwork(media_id,thumbnail_path,updated_at) VALUES(?1,?2,CURRENT_TIMESTAMP) ON CONFLICT(media_id) DO UPDATE SET thumbnail_path=excluded.thumbnail_path,updated_at=CURRENT_TIMESTAMP", params![media_id,thumbnail_path]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn extract_thumbnail_candidates(app: AppHandle, media_id: i64, ffmpeg_path: String) -> Result<Vec<String>, String> {
    ensure_v3(&app)?;
    if ffmpeg_path.trim().is_empty() { return Err("Chemin FFmpeg manquant.".into()); }
    let c = database::connect(&app)?;
    let source: String = c.query_row("SELECT path FROM media_items WHERE id=?1", [media_id], |r| r.get(0)).map_err(|e| e.to_string())?;
    if !Path::new(&source).is_file() { return Err("Le média source est introuvable.".into()); }
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?.join("artwork").join(format!("media-{media_id}"));
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let probe = Command::new(ffmpeg_path.trim()).args(["-hide_banner","-i",&source,"-f","null","-"]).output().map_err(|e| format!("FFmpeg n'a pas pu être lancé: {e}"))?;
    let stderr = String::from_utf8_lossy(&probe.stderr);
    let duration = stderr.lines().find_map(|line| line.split("Duration: ").nth(1).and_then(|s| s.get(..8)).and_then(|s| {
        let p: Vec<f64> = s.split(':').filter_map(|v| v.parse().ok()).collect();
        if p.len()==3 { Some(p[0]*3600.0+p[1]*60.0+p[2]) } else { None }
    })).ok_or("Impossible de déterminer la durée de la vidéo avec FFmpeg.")?;
    if duration <= 0.0 { return Err("Durée vidéo invalide.".into()); }
    let mut result = Vec::new();
    for i in 0..5 {
        let seconds = duration * ((i + 1) as f64 / 6.0);
        let out = base.join(format!("candidate-{}.jpg", i+1));
        let status = Command::new(ffmpeg_path.trim()).args(["-y","-ss",&format!("{seconds:.3}"),"-i",&source,"-frames:v","1","-q:v","2"]).arg(&out).status().map_err(|e| e.to_string())?;
        if !status.success() { return Err(format!("FFmpeg a échoué pour l'image {}.",i+1)); }
        result.push(out.to_string_lossy().to_string());
    }
    Ok(result)
}
