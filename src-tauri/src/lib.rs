// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

mod crypto;
mod commands;
mod database;
mod data_transfer;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {

  tauri::Builder::default()
      .manage(commands::ProfileKeyStore::new())
      .plugin(tauri_plugin_opener::init())
      .plugin(tauri_plugin_dialog::init())
      .invoke_handler(tauri::generate_handler![greet,
        commands::crypto_status,
        commands::profiles::create_profile,
        commands::profiles::list_profiles,
        commands::authentication::unlock_profile,
        commands::authentication::lock_profile,
        database::get_rust_database_path,
        database::diary::save_diary_entry,
        database::diary::get_diary_entries,
        database::diary::get_diary_entry_count,
        database::diary::delete_diary_entry,
        data_transfer::export::export_profile_json,
        data_transfer::export::write_export_file,
        data_transfer::export::export_profile_json,
        data_transfer::export::write_export_file,
        data_transfer::import::import_diary_json,])
      .run(tauri::generate_context!())
      .expect("error while running tauri application");
}
