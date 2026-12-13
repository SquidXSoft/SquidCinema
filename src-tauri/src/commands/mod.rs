use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}};
use tauri::{AppHandle, Manager};
use crate::database;

#[derive(Debug, Serialize)] #[serde(rename_all="camelCase")]
pub struct Profile { pub id:i64, pub name:String, pub avatar:String, pub kind:String, pub pin_enabled:bool, pub created_at:String }
#[derive(Debug, Serialize)] #[serde(rename_all="camelCase")]
pub struct LibraryFolder { pub id:i64, pub path:String, pub category:String, pub added_at:String }
#[derive(Debug, Serialize)] #[serde(rename_all="camelCase")]
pub struct MediaItem { pub id:i64, pub path:String, pub title:String, pub category:String, pub extension:String, pub thumbnail_path:Option<String> }
#[derive(Debug, Serialize)] #[serde(rename_all="camelCase")]
pub struct Collection { pub id:i64, pub name:String, pub created_at:String, pub description:String, pub artwork_path:Option<String> }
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
pub fn add_media_files(app:AppHandle,paths:Vec<String>,category:String)->Result<usize,String>{
    if paths.is_empty(){return Ok(0)}
    let c=database::connect(&app)?;
    let tx=c.unchecked_transaction().map_err(|e|e.to_string())?;
    let mut count=0usize;
    for raw in paths {
        let input=PathBuf::from(raw.trim());
        if !input.is_file(){continue}
        let canonical=fs::canonicalize(&input).map_err(|e|e.to_string())?;
        let ext=canonical.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
        let detected=classify(&ext).ok_or_else(||format!("Format non pris en charge : {ext}"))?;
        let chosen=if category=="all" {detected} else {category.as_str()};
        let title=canonical.file_stem().and_then(|x|x.to_str()).unwrap_or("Média").to_string();
        let file_path=canonical.to_string_lossy().to_string();
        if let Some(parent)=canonical.parent(){app.asset_protocol_scope().allow_directory(parent,true).map_err(|e|e.to_string())?;}
        if tx.execute("INSERT OR IGNORE INTO media_items(path,title,category,extension) VALUES(?1,?2,?3,?4)",params![file_path,title,chosen,ext]).map_err(|e|e.to_string())?>0 {count+=1;}
    }
    tx.commit().map_err(|e|e.to_string())?;
    Ok(count)
}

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
pub fn list_media(app:AppHandle,category:String,query:String)->Result<Vec<MediaItem>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT id,path,title,category,extension,(SELECT thumbnail_path FROM media_artwork WHERE media_id=media_items.id) FROM media_items WHERE (?1='all' OR category=?1) AND title LIKE ?2 ORDER BY title COLLATE NOCASE").map_err(|e|e.to_string())?;let rows=s.query_map(params![category,format!("%{}%",query)],|r|Ok(MediaItem{id:r.get(0)?,path:r.get(1)?,title:r.get(2)?,category:r.get(3)?,extension:r.get(4)?,thumbnail_path:r.get(5)?})).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}
#[tauri::command]
pub fn toggle_watchlist(app:AppHandle,profile_id:i64,media_id:i64)->Result<bool,String>{let c=database::connect(&app)?;let exists:i64=c.query_row("SELECT COUNT(*) FROM watchlist WHERE profile_id=?1 AND media_id=?2",params![profile_id,media_id],|r|r.get(0)).map_err(|e|e.to_string())?;if exists>0{c.execute("DELETE FROM watchlist WHERE profile_id=?1 AND media_id=?2",params![profile_id,media_id]).map_err(|e|e.to_string())?;Ok(false)}else{c.execute("INSERT INTO watchlist(profile_id,media_id) VALUES(?1,?2)",params![profile_id,media_id]).map_err(|e|e.to_string())?;Ok(true)}}
#[tauri::command]
pub fn list_watchlist(app:AppHandle,profile_id:i64)->Result<Vec<MediaItem>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT m.id,m.path,m.title,m.category,m.extension,(SELECT thumbnail_path FROM media_artwork WHERE media_id=m.id) FROM media_items m JOIN watchlist w ON w.media_id=m.id WHERE w.profile_id=?1 ORDER BY w.added_at DESC").map_err(|e|e.to_string())?;let rows=s.query_map([profile_id],|r|Ok(MediaItem{id:r.get(0)?,path:r.get(1)?,title:r.get(2)?,category:r.get(3)?,extension:r.get(4)?,thumbnail_path:r.get(5)?})).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}
#[tauri::command]
pub fn create_collection(app:AppHandle,profile_id:i64,name:String)->Result<Collection,String>{let n=name.trim();if n.is_empty(){return Err("Le nom de la collection est requis.".into())}let c=database::connect(&app)?;c.execute("INSERT INTO collections(profile_id,name) VALUES(?1,?2)",params![profile_id,n]).map_err(|e|e.to_string())?;let id=c.last_insert_rowid();c.query_row("SELECT id,name,created_at,'',NULL FROM collections WHERE id=?1",[id],|r|Ok(Collection{id:r.get(0)?,name:r.get(1)?,created_at:r.get(2)?,description:r.get(3)?,artwork_path:r.get(4)?})).map_err(|e|e.to_string())}
#[tauri::command]
pub fn list_collections(app:AppHandle,profile_id:i64)->Result<Vec<Collection>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT c.id,c.name,c.created_at,COALESCE(d.description,''),d.artwork_path FROM collections c LEFT JOIN collection_details d ON d.collection_id=c.id WHERE c.profile_id=?1 ORDER BY c.name").map_err(|e|e.to_string())?;let rows=s.query_map([profile_id],|r|Ok(Collection{id:r.get(0)?,name:r.get(1)?,created_at:r.get(2)?,description:r.get(3)?,artwork_path:r.get(4)?})).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}
#[tauri::command]
pub fn delete_collection(app:AppHandle,id:i64)->Result<(),String>{let c=database::connect(&app)?;c.execute("DELETE FROM collections WHERE id=?1",[id]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command]
pub fn media_counts(app:AppHandle)->Result<Vec<(String,i64)>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT category,COUNT(*) FROM media_items GROUP BY category").map_err(|e|e.to_string())?;let rows=s.query_map([],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}

#[tauri::command]
pub fn get_playback_progress(app:AppHandle,profile_id:i64,media_id:i64)->Result<Option<PlaybackProgress>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT position_seconds,duration_seconds FROM playback_progress WHERE profile_id=?1 AND media_id=?2").map_err(|e|e.to_string())?;let mut rows=s.query(params![profile_id,media_id]).map_err(|e|e.to_string())?;if let Some(r)=rows.next().map_err(|e|e.to_string())?{Ok(Some(PlaybackProgress{position_seconds:r.get(0).map_err(|e|e.to_string())?,duration_seconds:r.get(1).map_err(|e|e.to_string())?}))}else{Ok(None)}}
#[tauri::command]
pub fn save_playback_progress(app:AppHandle,profile_id:i64,media_id:i64,position_seconds:f64,duration_seconds:f64)->Result<(),String>{if !position_seconds.is_finite()||!duration_seconds.is_finite()||position_seconds<0.0||duration_seconds<0.0{return Err("Progression de lecture invalide.".into())}let c=database::connect(&app)?;c.execute("INSERT INTO playback_progress(profile_id,media_id,position_seconds,duration_seconds,updated_at) VALUES(?1,?2,?3,?4,CURRENT_TIMESTAMP) ON CONFLICT(profile_id,media_id) DO UPDATE SET position_seconds=excluded.position_seconds,duration_seconds=excluded.duration_seconds,updated_at=CURRENT_TIMESTAMP",params![profile_id,media_id,position_seconds,duration_seconds]).map_err(|e|e.to_string())?;Ok(())}


#[derive(Debug, Serialize, serde::Deserialize, Clone)]
#[serde(rename_all="camelCase")]
pub struct ProfilePreferences { pub profile_id:i64, pub language:String, pub volume:f64, pub subtitle_language:String, pub audio_language:String, pub playback_speed:f64, pub autoplay:bool, pub primary_color:String, pub secondary_color:String }
#[tauri::command]
pub fn get_profile_preferences(app:AppHandle,profile_id:i64)->Result<ProfilePreferences,String>{let c=database::connect(&app)?;c.execute("INSERT OR IGNORE INTO profile_preferences(profile_id) VALUES(?1)",[profile_id]).map_err(|e|e.to_string())?;c.query_row("SELECT profile_id,language,volume,subtitle_language,audio_language,playback_speed,autoplay,primary_color,secondary_color FROM profile_preferences WHERE profile_id=?1",[profile_id],|r|Ok(ProfilePreferences{profile_id:r.get(0)?,language:r.get(1)?,volume:r.get(2)?,subtitle_language:r.get(3)?,audio_language:r.get(4)?,playback_speed:r.get(5)?,autoplay:r.get::<_,i64>(6)?!=0,primary_color:r.get(7)?,secondary_color:r.get(8)?})).map_err(|e|e.to_string())}
#[tauri::command]
pub fn save_profile_preferences(app:AppHandle,preferences:ProfilePreferences)->Result<(),String>{if !(0.0..=1.0).contains(&preferences.volume)||!(0.25..=4.0).contains(&preferences.playback_speed){return Err("Valeur de volume ou vitesse invalide.".into())}for c in [&preferences.primary_color,&preferences.secondary_color]{if c.len()!=7||!c.starts_with('#')||!c[1..].chars().all(|x|x.is_ascii_hexdigit()){return Err("Couleur HEX invalide.".into())}}let c=database::connect(&app)?;c.execute("INSERT INTO profile_preferences(profile_id,language,volume,subtitle_language,audio_language,playback_speed,autoplay,primary_color,secondary_color) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(profile_id) DO UPDATE SET language=excluded.language,volume=excluded.volume,subtitle_language=excluded.subtitle_language,audio_language=excluded.audio_language,playback_speed=excluded.playback_speed,autoplay=excluded.autoplay,primary_color=excluded.primary_color,secondary_color=excluded.secondary_color",params![preferences.profile_id,preferences.language,preferences.volume,preferences.subtitle_language,preferences.audio_language,preferences.playback_speed,preferences.autoplay as i64,preferences.primary_color,preferences.secondary_color]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command]
pub fn update_collection_details(app:AppHandle,collection_id:i64,description:String,artwork_path:Option<String>)->Result<(),String>{if let Some(ref path)=artwork_path{let file=Path::new(path);if !file.is_file(){return Err("Fichier d’affiche introuvable.".into())}if let Some(parent)=file.parent(){app.asset_protocol_scope().allow_directory(parent,true).map_err(|e|e.to_string())?;}}let c=database::connect(&app)?;c.execute("INSERT INTO collection_details(collection_id,description,artwork_path) VALUES(?1,?2,?3) ON CONFLICT(collection_id) DO UPDATE SET description=excluded.description,artwork_path=excluded.artwork_path",params![collection_id,description,artwork_path]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command]
pub fn add_media_to_collection(app:AppHandle,collection_id:i64,media_id:i64)->Result<(),String>{let c=database::connect(&app)?;c.execute("INSERT OR IGNORE INTO collection_media(collection_id,media_id) VALUES(?1,?2)",params![collection_id,media_id]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command]
pub fn remove_media_from_collection(app:AppHandle,collection_id:i64,media_id:i64)->Result<(),String>{let c=database::connect(&app)?;c.execute("DELETE FROM collection_media WHERE collection_id=?1 AND media_id=?2",params![collection_id,media_id]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command]
pub fn list_collection_media(app:AppHandle,collection_id:i64)->Result<Vec<MediaItem>,String>{let c=database::connect(&app)?;let mut s=c.prepare("SELECT m.id,m.path,m.title,m.category,m.extension,(SELECT thumbnail_path FROM media_artwork WHERE media_id=m.id) FROM media_items m JOIN collection_media cm ON cm.media_id=m.id WHERE cm.collection_id=?1 ORDER BY m.title COLLATE NOCASE").map_err(|e|e.to_string())?;let rows=s.query_map([collection_id],|r|Ok(MediaItem{id:r.get(0)?,path:r.get(1)?,title:r.get(2)?,category:r.get(3)?,extension:r.get(4)?,thumbnail_path:r.get(5)?})).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}
#[tauri::command]
pub fn get_daily_suggestion(app:AppHandle,profile_id:i64)->Result<Option<MediaItem>,String>{let c=database::connect(&app)?;let date:String=c.query_row("SELECT date('now','localtime')",[],|r|r.get(0)).map_err(|e|e.to_string())?;let id:Option<i64>=c.query_row("SELECT media_id FROM daily_suggestions WHERE profile_id=?1 AND suggestion_date=?2",params![profile_id,date],|r|r.get(0)).optional().map_err(|e|e.to_string())?;let id=if let Some(id)=id{id}else{let id:Option<i64>=c.query_row("SELECT id FROM media_items WHERE category!='music' ORDER BY random() LIMIT 1",[],|r|r.get(0)).optional().map_err(|e|e.to_string())?;let Some(id)=id else{return Ok(None)};c.execute("INSERT OR REPLACE INTO daily_suggestions(profile_id,suggestion_date,media_id) VALUES(?1,?2,?3)",params![profile_id,date,id]).map_err(|e|e.to_string())?;id};c.query_row("SELECT id,path,title,category,extension,(SELECT thumbnail_path FROM media_artwork WHERE media_id=media_items.id) FROM media_items WHERE id=?1",[id],|r|Ok(MediaItem{id:r.get(0)?,path:r.get(1)?,title:r.get(2)?,category:r.get(3)?,extension:r.get(4)?,thumbnail_path:r.get(5)?})).optional().map_err(|e|e.to_string())}
#[tauri::command]
pub fn reroll_daily_suggestion(app:AppHandle,profile_id:i64)->Result<Option<MediaItem>,String>{let c=database::connect(&app)?;let current:Option<i64>=c.query_row("SELECT media_id FROM daily_suggestions WHERE profile_id=?1 AND suggestion_date=date('now','localtime')",[profile_id],|r|r.get(0)).optional().map_err(|e|e.to_string())?;let id:Option<i64>=c.query_row("SELECT id FROM media_items WHERE category!='music' AND (?1 IS NULL OR id!=?1) ORDER BY random() LIMIT 1",[current],|r|r.get(0)).optional().map_err(|e|e.to_string())?;let Some(id)=id else{return Ok(None)};c.query_row("SELECT id,path,title,category,extension,(SELECT thumbnail_path FROM media_artwork WHERE media_id=media_items.id) FROM media_items WHERE id=?1",[id],|r|Ok(MediaItem{id:r.get(0)?,path:r.get(1)?,title:r.get(2)?,category:r.get(3)?,extension:r.get(4)?,thumbnail_path:r.get(5)?})).optional().map_err(|e|e.to_string())}
#[tauri::command]
pub fn set_media_thumbnail(app:AppHandle,media_id:i64,thumbnail_path:String)->Result<(),String>{if !Path::new(&thumbnail_path).is_file(){return Err("La miniature sélectionnée est introuvable.".into())}let c=database::connect(&app)?;c.execute("INSERT INTO media_artwork(media_id,thumbnail_path) VALUES(?1,?2) ON CONFLICT(media_id) DO UPDATE SET thumbnail_path=excluded.thumbnail_path",params![media_id,thumbnail_path]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command]
pub fn extract_thumbnail_candidates(app:AppHandle,media_id:i64)->Result<Vec<String>,String>{use std::process::Command;let c=database::connect(&app)?;let source:String=c.query_row("SELECT path FROM media_items WHERE id=?1",[media_id],|r|r.get(0)).map_err(|e|e.to_string())?;if !Path::new(&source).is_file(){return Err("Le fichier vidéo source est introuvable.".into())}let output=app.path().app_data_dir().map_err(|e|e.to_string())?.join("artwork").join(format!("media-{media_id}"));fs::create_dir_all(&output).map_err(|e|e.to_string())?;app.asset_protocol_scope().allow_directory(&output,true).map_err(|e|e.to_string())?;let probe=Command::new("ffmpeg").args(["-hide_banner","-i",&source,"-f","null","-"]).output().map_err(|e|format!("FFmpeg est requis et doit être accessible dans PATH: {e}"))?;let stderr=String::from_utf8_lossy(&probe.stderr);let duration=stderr.lines().find_map(|l|l.split("Duration: ").nth(1).and_then(|v|v.get(..8)).and_then(|v|{let a:Vec<f64>=v.split(':').filter_map(|x|x.parse().ok()).collect();if a.len()==3{Some(a[0]*3600.0+a[1]*60.0+a[2])}else{None}})).ok_or("Impossible de lire la durée de la vidéo.")?;let mut paths=Vec::new();for i in 0..5{let sec=duration*((i+1) as f64/6.0);let out=output.join(format!("candidate-{}.jpg",i+1));let status=Command::new("ffmpeg").args(["-y","-ss",&format!("{sec:.3}"),"-i",&source,"-frames:v","1","-q:v","2"]).arg(&out).status().map_err(|e|e.to_string())?;if !status.success(){return Err(format!("Échec de génération de l'image {}",i+1))}paths.push(out.to_string_lossy().to_string())}Ok(paths)}

#[derive(Debug,Serialize)]
#[serde(rename_all="camelCase")]
pub struct CollectionDetails { pub description:String, pub artwork_path:Option<String> }
#[tauri::command]
pub fn get_collection_details(app:AppHandle,collection_id:i64)->Result<CollectionDetails,String>{let c=database::connect(&app)?;c.execute("INSERT OR IGNORE INTO collection_details(collection_id) VALUES(?1)",[collection_id]).map_err(|e|e.to_string())?;c.query_row("SELECT description,artwork_path FROM collection_details WHERE collection_id=?1",[collection_id],|r|Ok(CollectionDetails{description:r.get(0)?,artwork_path:r.get(1)?})).map_err(|e|e.to_string())}

#[tauri::command]
pub fn rename_collection(app:AppHandle,collection_id:i64,name:String)->Result<(),String>{let n=name.trim();if n.is_empty()||n.chars().count()>48{return Err("Le nom doit contenir entre 1 et 48 caractères.".into())}let c=database::connect(&app)?;c.execute("UPDATE collections SET name=?1 WHERE id=?2",params![n,collection_id]).map_err(|e|e.to_string())?;Ok(())}
