pub mod artwork;
pub mod catalog;
mod commands;
pub mod discovery;
pub mod steam;
pub mod storage;

use catalog::CatalogState;
use commands::artwork::ArtworkState;
use commands::discovery::DiscoveryState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(DiscoveryState::default())
        .manage(commands::offline_import::OfflineImportState::default())
        .manage(ArtworkState::default())
        .manage(CatalogState::default())
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_info,
            commands::steam::list_steam_targets,
            commands::steam::set_steam_target,
            commands::steam::list_compatibility_tools,
            commands::steam::get_steam_live_status,
            commands::steam::close_steam,
            commands::steam::launch_steam,
            commands::steam::list_live_shortcuts,
            commands::steam::get_live_compatibility,
            commands::steam::create_live_shortcut,
            commands::steam::update_live_shortcut,
            commands::steam::remove_live_shortcut,
            commands::steam::set_live_compatibility,
            commands::steam::reset_live_compatibility,
            commands::catalog::steam_catalog_status,
            commands::catalog::steam_catalog_refresh,
            commands::catalog::steam_resolve_game,
            commands::catalog::steam_confirm_match,
            commands::catalog::steam_clear_match,
            commands::discovery::roots::list_scan_roots,
            commands::discovery::roots::add_scan_root,
            commands::discovery::roots::remove_scan_root,
            commands::discovery::scan::start_scan,
            commands::discovery::scan::get_scan_status,
            commands::discovery::scan::cancel_scan,
            commands::discovery::identity::validate_steam_identities,
            commands::discovery::library::list_library,
            commands::discovery::library::add_manual_executable,
            commands::discovery::library::update_candidate,
            commands::discovery::library::update_installation,
            commands::discovery::library::remove_manual_candidate,
            commands::offline_import::plan_offline_import,
            commands::offline_import::apply_offline_import,
            commands::offline_import::list_import_backups,
            commands::offline_import::restore_import_backup,
            commands::artwork::get_artwork_preferences,
            commands::artwork::set_official_artwork_source,
            commands::artwork::get_artwork_key_status,
            commands::artwork::set_artwork_key,
            commands::artwork::clear_artwork_key,
            commands::artwork::test_artwork_key,
            commands::artwork::search_artwork_games,
            commands::artwork::list_artwork,
            commands::artwork::apply_official_artwork,
            commands::artwork::list_candidate_artwork,
            commands::artwork::save_candidate_artwork,
            commands::artwork::clear_candidate_artwork,
            commands::artwork::apply_live_artwork
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
