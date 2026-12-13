mod commands;
mod database;
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
 tauri::Builder::default().setup(|app| { database::initialize(app.handle()).map_err(std::io::Error::other)?; Ok(()) })
 .invoke_handler(tauri::generate_handler![commands::list_profiles,commands::create_profile,commands::update_profile,commands::delete_profile,commands::list_library_folders,commands::add_library_folder,commands::remove_library_folder,commands::list_media,commands::toggle_watchlist,commands::list_watchlist,commands::create_collection,commands::list_collections,commands::delete_collection,commands::media_counts])
 .run(tauri::generate_context!()).expect("error while running SquidCinema");
}
