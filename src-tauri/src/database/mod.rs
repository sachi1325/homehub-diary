pub mod diary;
pub mod profiles;

pub(crate) mod connection;
mod schema;

#[tauri::command]
pub fn get_rust_database_path(
  app: tauri::AppHandle,
) -> Result<String, String> {
  let path = connection::get_database_path(&app)?;
  Ok(path.display().to_string())
}