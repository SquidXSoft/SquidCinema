use tauri::Manager;
mod commands;
mod database;
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
 tauri::Builder::default().setup(|app| { database::initialize(app.handle()).map_err(std::io::Error::other)?;
 let c=database::connect(app.handle()).map_err(std::io::Error::other)?;
 let mut stmt=c.prepare("SELECT path FROM library_folders").map_err(std::io::Error::other)?;
 let paths=stmt.query_map([],|r|r.get::<_,String>(0)).map_err(std::io::Error::other)?;
 for path in paths { let path=path.map_err(std::io::Error::other)?; let p=std::path::PathBuf::from(path); if p.is_dir(){ app.asset_protocol_scope().allow_directory(p,true).map_err(std::io::Error::other)?; } }
 Ok(()) })
 .plugin(tauri_plugin_dialog::init())
 .invoke_handler(tauri::generate_handler![commands::add_media_files,commands::list_profiles,commands::create_profile,commands::update_profile,commands::delete_profile,commands::list_library_folders,commands::add_library_folder,commands::remove_library_folder,commands::list_media,commands::remove_media,commands::toggle_watchlist,commands::list_watchlist,commands::create_collection,commands::list_collections,commands::delete_collection,commands::media_counts,commands::get_playback_progress,commands::save_playback_progress,commands::get_profile_preferences,commands::save_profile_preferences,commands::update_collection_details,commands::add_media_to_collection,commands::remove_media_from_collection,commands::list_collection_media,commands::get_daily_suggestion,commands::reroll_daily_suggestion,commands::set_media_thumbnail,commands::extract_thumbnail_candidates,commands::get_collection_details,commands::rename_collection])
 .run(tauri::generate_context!()).expect("error while running SquidCinema");
}
