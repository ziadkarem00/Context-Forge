mod commands;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_app_settings,
            commands::update_app_settings,
            commands::get_suggested_filename,
            commands::cancel_scan,
            commands::cancel_search,
            commands::scan_directory,
            commands::create_and_open_sample_repo,
            commands::generate_preview,
            commands::save_export_bundle,
            commands::preview_split_plan,
            commands::export_split_bundles,
            commands::get_git_diff,
            commands::search_contents,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Context Forge");
}
