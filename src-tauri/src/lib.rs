mod commands;

use commands::{
    load_file, load_folder, save_translation, search_translations, validate_json,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            load_file,
            load_folder,
            save_translation,
            validate_json,
            search_translations
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
