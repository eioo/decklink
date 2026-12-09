mod commands;
pub mod discovery;
pub mod steam;
pub mod storage;

use commands::discovery::DiscoveryState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(DiscoveryState::default())
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_info,
            commands::steam::list_steam_targets,
            commands::discovery::roots::list_scan_roots,
            commands::discovery::roots::add_scan_root,
            commands::discovery::roots::remove_scan_root,
            commands::discovery::scan::start_scan,
            commands::discovery::scan::get_scan_status,
            commands::discovery::scan::cancel_scan,
            commands::discovery::library::list_library,
            commands::discovery::library::add_manual_executable,
            commands::discovery::library::update_candidate,
            commands::discovery::library::remove_manual_candidate
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
