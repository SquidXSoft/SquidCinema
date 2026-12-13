use rusqlite::params;
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}};
use tauri::{AppHandle, Manager};
use crate::database;

#[derive(Debug, Serialize)] #[serde(rename_all="camelCase")]
pub struct Profile { pub id:i64, pub name:String, pub avatar:String, pub kind:String, pub pin_enabled:bool, pub created_at:String }
#[derive(Debug, Serialize)] #[serde(rename_all="camelCase")]
pub struct LibraryFolder { pub id:i64, pub path:String, pub category:String, pub added_at:String }
#[derive(Debug, Serialize)] #[serde(rename_all="camelCase")]
pub struct MediaItem { pub id:i64, pub path:String, pub title:String, pub category:String, pub extension:String }
#[derive(Debug, Serialize)] #[serde(rename_all="camelCase")]
pub struct Collection { pub id:i64, pub name:String, pub created_at:String }
#[derive(Debug, Serialize)] #[serde(rename_all="camelCase")]
pub struct PlaybackProgress { pub position_seconds:f64, pub duration_seconds:f64 }

#[tauri::command]
pub fn list_profiles(app:AppHandle)->Result<Vec<Profile>,String>{ let c=database::connect(&app)?; let mut s=c.prepare("SELECT id,name,avatar,kind,pin_hash IS NOT NULL,created_at FROM profiles ORDER BY id").map_err(|e|e.to_string())?; let rows=s.query_map([],|r|Ok(Profile{id:r.get(0)?,name:r.get(1)?,avatar:r.get(2)?,kind:r.get(3)?,pin_enabled:r.get(4)?,created_at:r.get(5)?})).map_err(|e|e.to_string())?; rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string()) }
#[tauri::command]
pub fn create_profile(app:AppHandle,name:String,avatar:String,kind:String)->Result<Profile,String>{ let n=name.trim(); if n.is_empty()||n.chars().count()>32{return Err("Le nom doit contenir entre 1 et 32 caractères.".into())} if !["Administrator","Standard","Child"].contains(&kind.as_str()){return Err("Type de profil invalide.".into())} let c=database::connect(&app)?; c.execute("INSERT INTO profiles(name,avatar,kind) VALUES(?1,?2,?3)",params![n,avatar,kind]).map_err(|e|e.to_string())?; let id=c.last_insert_rowid(); get_profile(&c,id) }
fn get_profile(c:&rusqlite::Connection,id:i64)->Result<Profile,String>{ c.query_row("SELECT id,name,avatar,kind,pin_hash IS NOT NULL,created_at FROM profiles WHERE id=?1",[id],|r|Ok(Profile{id:r.get(0)?,name:r.get(1)?,avatar:r.get(2)?,kind:r.get(3)?,pin_enabled:r.get(4)?,created_at:r.get(5)?})).map_err(|e|e.to_string()) }
#[tauri::command]
pub fn update_profile(app:AppHandle,id:i64,name:String,avatar:String,kind:String)->Result<Profile,String>{let n=name.trim();if n.is_empty()||n.chars().count()>32{return Err("Nom invalide.".into())}if !["Administrator","Standard","Child"].contains(&kind.as_str()){return Err("Type invalide.".into())}let c=database::connect(&app)?;c.execute("UPDATE profiles SET name=?1,avatar=?2,kind=?3 WHERE id=?4",params![n,avatar,kind,id]).map_err(|e|e.to_string())?;get_profile(&c,id)}
#[tauri::command]
pub fn delete_profile(app:AppHandle,id:i64)->Result<(),String>{let c=database::connect(&app)?;c.execute("DELETE FROM profiles WHERE id=?1",[id]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command]
pub fn list_library_folders(app:AppHandle)->Result<Vec<LibraryFolder>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT id,path,category,added_at FROM library_folders ORDER BY id DESC").map_err(|e|e.to_string())?;let rows=s.query_map([],|r|Ok(LibraryFolder{id:r.get(0)?,path:r.get(1)?,category:r.get(2)?,added_at:r.get(3)?})).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}
fn classify(ext:&str)->Option<&'static str>{match ext {"mp4"|"mkv"|"avi"|"mov"|"wmv"|"m4v"|"webm"=>Some("videos"),"mp3"|"flac"|"wav"|"aac"|"ogg"|"m4a"|"wma"=>Some("music"),_=>None}}
fn walk(path:&Path, found:&mut Vec<PathBuf>, depth:u8){if depth>12{return} let Ok(entries)=fs::read_dir(path) else{return};for entry in entries.flatten(){let p=entry.path();if p.is_dir(){walk(&p,found,depth+1)}else if p.is_file(){if let Some(ext)=p.extension().and_then(|x|x.to_str()).map(|x|x.to_ascii_lowercase()){if classify(&ext).is_some(){found.push(p)}}}}}
#[tauri::command]
pub fn add_library_folder(app:AppHandle,path:String,category:String)->Result<usize,String>{let p=PathBuf::from(path.trim());if !p.is_dir(){return Err("Ce dossier n'existe pas ou n'est pas accessible.".into())}let canonical=fs::canonicalize(&p).map_err(|e|e.to_string())?;app.asset_protocol_scope().allow_directory(&canonical,true).map_err(|e|e.to_string())?;let c=database::connect(&app)?;c.execute("INSERT OR IGNORE INTO library_folders(path) VALUES(?1)",[canonical.to_string_lossy().to_string()]).map_err(|e|e.to_string())?;let mut files=Vec::new();walk(&canonical,&mut files,0);let tx=c.unchecked_transaction().map_err(|e|e.to_string())?;let mut count=0;for file in files{let ext=file.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();let detected=classify(&ext).unwrap_or("videos");let category=if category=="all" {detected} else {category.as_str()};let title=file.file_stem().and_then(|x|x.to_str()).unwrap_or("Média").to_string();let path=file.to_string_lossy().to_string();if tx.execute("INSERT OR IGNORE INTO media_items(path,title,category,extension) VALUES(?1,?2,?3,?4)",params![path,title,category,ext]).map_err(|e|e.to_string())? > 0 {count+=1}}tx.commit().map_err(|e|e.to_string())?;Ok(count)}
#[tauri::command]
pub fn remove_library_folder(app:AppHandle,id:i64)->Result<(),String>{let c=database::connect(&app)?;let path:String=c.query_row("SELECT path FROM library_folders WHERE id=?1",[id],|r|r.get(0)).map_err(|e|e.to_string())?;c.execute("DELETE FROM library_folders WHERE id=?1",[id]).map_err(|e|e.to_string())?;c.execute("DELETE FROM media_items WHERE path LIKE ?1",[format!("{}%",path)]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command]
pub fn remove_media(app:AppHandle,id:i64,delete_file:bool)->Result<(),String>{
    let c=database::connect(&app)?;
    let path:String=c.query_row("SELECT path FROM media_items WHERE id=?1",[id],|r|r.get(0)).map_err(|e|e.to_string())?;
    if delete_file {
        let file=PathBuf::from(&path);
        if file.is_file(){ fs::remove_file(&file).map_err(|e|format!("Impossible de supprimer le fichier original: {e}"))?; }
    }
    c.execute("DELETE FROM media_items WHERE id=?1",[id]).map_err(|e|e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn list_media(app:AppHandle,category:String,query:String)->Result<Vec<MediaItem>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT id,path,title,category,extension FROM media_items WHERE (?1='all' OR category=?1) AND title LIKE ?2 ORDER BY title COLLATE NOCASE").map_err(|e|e.to_string())?;let rows=s.query_map(params![category,format!("%{}%",query)],|r|Ok(MediaItem{id:r.get(0)?,path:r.get(1)?,title:r.get(2)?,category:r.get(3)?,extension:r.get(4)?})).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}
#[tauri::command]
pub fn toggle_watchlist(app:AppHandle,profile_id:i64,media_id:i64)->Result<bool,String>{let c=database::connect(&app)?;let exists:i64=c.query_row("SELECT COUNT(*) FROM watchlist WHERE profile_id=?1 AND media_id=?2",params![profile_id,media_id],|r|r.get(0)).map_err(|e|e.to_string())?;if exists>0{c.execute("DELETE FROM watchlist WHERE profile_id=?1 AND media_id=?2",params![profile_id,media_id]).map_err(|e|e.to_string())?;Ok(false)}else{c.execute("INSERT INTO watchlist(profile_id,media_id) VALUES(?1,?2)",params![profile_id,media_id]).map_err(|e|e.to_string())?;Ok(true)}}
#[tauri::command]
pub fn list_watchlist(app:AppHandle,profile_id:i64)->Result<Vec<MediaItem>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT m.id,m.path,m.title,m.category,m.extension FROM media_items m JOIN watchlist w ON w.media_id=m.id WHERE w.profile_id=?1 ORDER BY w.added_at DESC").map_err(|e|e.to_string())?;let rows=s.query_map([profile_id],|r|Ok(MediaItem{id:r.get(0)?,path:r.get(1)?,title:r.get(2)?,category:r.get(3)?,extension:r.get(4)?})).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}
#[tauri::command]
pub fn create_collection(app:AppHandle,profile_id:i64,name:String)->Result<Collection,String>{let n=name.trim();if n.is_empty(){return Err("Le nom de la collection est requis.".into())}let c=database::connect(&app)?;c.execute("INSERT INTO collections(profile_id,name) VALUES(?1,?2)",params![profile_id,n]).map_err(|e|e.to_string())?;let id=c.last_insert_rowid();c.query_row("SELECT id,name,created_at FROM collections WHERE id=?1",[id],|r|Ok(Collection{id:r.get(0)?,name:r.get(1)?,created_at:r.get(2)?})).map_err(|e|e.to_string())}
#[tauri::command]
pub fn list_collections(app:AppHandle,profile_id:i64)->Result<Vec<Collection>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT id,name,created_at FROM collections WHERE profile_id=?1 ORDER BY name").map_err(|e|e.to_string())?;let rows=s.query_map([profile_id],|r|Ok(Collection{id:r.get(0)?,name:r.get(1)?,created_at:r.get(2)?})).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}
#[tauri::command]
pub fn delete_collection(app:AppHandle,id:i64)->Result<(),String>{let c=database::connect(&app)?;c.execute("DELETE FROM collections WHERE id=?1",[id]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command]
pub fn media_counts(app:AppHandle)->Result<Vec<(String,i64)>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT category,COUNT(*) FROM media_items GROUP BY category").map_err(|e|e.to_string())?;let rows=s.query_map([],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}

#[tauri::command]
pub fn get_playback_progress(app:AppHandle,profile_id:i64,media_id:i64)->Result<Option<PlaybackProgress>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT position_seconds,duration_seconds FROM playback_progress WHERE profile_id=?1 AND media_id=?2").map_err(|e|e.to_string())?;let mut rows=s.query(params![profile_id,media_id]).map_err(|e|e.to_string())?;if let Some(r)=rows.next().map_err(|e|e.to_string())?{Ok(Some(PlaybackProgress{position_seconds:r.get(0).map_err(|e|e.to_string())?,duration_seconds:r.get(1).map_err(|e|e.to_string())?}))}else{Ok(None)}}
#[tauri::command]
pub fn save_playback_progress(app:AppHandle,profile_id:i64,media_id:i64,position_seconds:f64,duration_seconds:f64)->Result<(),String>{if !position_seconds.is_finite()||!duration_seconds.is_finite()||position_seconds<0.0||duration_seconds<0.0{return Err("Progression de lecture invalide.".into())}let c=database::connect(&app)?;c.execute("INSERT INTO playback_progress(profile_id,media_id,position_seconds,duration_seconds,updated_at) VALUES(?1,?2,?3,?4,CURRENT_TIMESTAMP) ON CONFLICT(profile_id,media_id) DO UPDATE SET position_seconds=excluded.position_seconds,duration_seconds=excluded.duration_seconds,updated_at=CURRENT_TIMESTAMP",params![profile_id,media_id,position_seconds,duration_seconds]).map_err(|e|e.to_string())?;Ok(())}
