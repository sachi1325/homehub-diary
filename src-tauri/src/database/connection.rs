use rusqlite::Connection;
use tauri::Manager;

use super::schema::initialize_schema;
use std::time::Duration;

pub(super) fn get_database_path(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;

    std::fs::create_dir_all(&app_data_dir)
        .map_err(|e| e.to_string())?;

    Ok(app_data_dir.join("homehub.db"))
}

pub(crate) fn open_database(app: &tauri::AppHandle) -> Result<Connection, String> {
  let database_path = get_database_path(app)?;

  let mut connection = Connection::open(database_path)
    .map_err(|e| format!("Could not open HomeHub database: {}", e))?;

  connection
    .busy_timeout(Duration::from_secs(5))
    .map_err(|e| format!("Could not set database timeout: {}", e))?;

  connection
    .execute_batch("PRAGMA foreign_keys = ON;")
    .map_err(|e| format!("Could not enable foreign keys: {}", e))?;

  initialize_schema(&mut connection)?;

  Ok(connection)
}