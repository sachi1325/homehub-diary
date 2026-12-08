
use serde::Deserialize;
use serde_json::Value;

use tauri::{AppHandle, State};
use rusqlite::params;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::commands::{get_profile_key, ProfileKeyStore};
use crate::crypto::encryption::encrypt_data_with_aad;
use crate::database::connection::open_database;
use crate::database::diary::DiaryEntry;


#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiaryImport {
    format: String,
    format_version: u32,
    entries: Vec<ImportEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImportEntry {
    title: String,
    mood: String,
    content: Value,
    entry_date: String,
    created_at: String,
    updated_at: String,
}


fn convert_import_content(content: Value) -> Result<String, String> {
  match content {
    Value::String(text) => Ok(text),
    Value::Object(_) => {
      serde_json::to_string(&content)
        .map_err(|e| format!("Could not convert rich-text content: {}", e))
    }
    _ => Err("Diary entry content must be text or a rich-text object.".to_string()),
  }
}


fn validate_import(data: &DiaryImport) -> Result<(), String> {
  if data.format != "HomeHubDiary" {
    return Err("This is not a HomeHub Diary export file.".to_string());
  }

  if data.format_version != 1 {
    return Err("This diary export version is not supported.".to_string());
  }

  Ok(())
}


fn build_diary_aad(profile_id: &str, entry_id: &str) -> Vec<u8> {
    let mut aad = b"HomeHubDiary:Entry:v1".to_vec();

    aad.extend_from_slice(&(profile_id.len() as u64).to_be_bytes());
    aad.extend_from_slice(profile_id.as_bytes());

    aad.extend_from_slice(&(entry_id.len() as u64).to_be_bytes());
    aad.extend_from_slice(entry_id.as_bytes());

    aad
}


fn encrypt_import_entry(
    profile_id: &str,
    key: &[u8; 32],
    imported: ImportEntry,
) -> Result<(String, [u8; 24], Vec<u8>), String> {
  let entry_id = Uuid::new_v4().to_string();

  let entry = DiaryEntry {
    id: entry_id.clone(),
    title: imported.title,
    mood: imported.mood,
    content: convert_import_content(imported.content)?,
    entry_date: imported.entry_date,
    created_at: imported.created_at,
    updated_at: imported.updated_at,
  };

  let plaintext = serde_json::to_vec(&entry)
    .map_err(|e| format!("Could not encode diary entry: {}", e))?;

  let aad = build_diary_aad(profile_id, &entry_id);

  let (nonce, encrypted_data) =
    encrypt_data_with_aad(key, &plaintext, &aad)?;

  Ok((entry_id, nonce, encrypted_data))
}


#[tauri::command]
pub fn import_diary_json(
    app: AppHandle,
    state: State<'_, ProfileKeyStore>,
    profile_id: String,
    file_path: String,
) -> Result<usize, String> {
    // Get the unlocked profile's encryption key.
  let key = get_profile_key(&state, &profile_id)?;

  // Check the file size before reading it.
  let metadata = std::fs::metadata(&file_path)
    .map_err(|e| format!("Could not access import file: {}", e))?;

  if metadata.len() > 50 * 1024 * 1024 {
    return Err("Import file is too large (maximum 50 MB).".to_string());
  }

  let json = std::fs::read_to_string(&file_path)
    .map_err(|e| format!("Could not read import file: {}", e))?;

  let data: DiaryImport = serde_json::from_str(&json)
    .map_err(|e| format!("Invalid diary export file: {}", e))?;

  validate_import(&data)?;

  if data.entries.len() > 100_000 {
    return Err("The import contains too many diary entries.".to_string());
  }

  let imported_count = data.entries.len();

  // Open the database and begin an all-or-nothing transaction.
  let mut connection = open_database(&app)?;
  let transaction = connection.transaction()
    .map_err(|e| format!("Could not start import transaction: {}", e))?;

  for imported in data.entries {
    let (entry_id, nonce, encrypted_data) =
      encrypt_import_entry(&profile_id, &key, imported)?;

    transaction.execute(
      "INSERT INTO diary_entries
        (id, profile_id, format_version, nonce, encrypted_data)
        VALUES (?1, ?2, 1, ?3, ?4)",
      params![
          entry_id,
          profile_id,
          nonce.to_vec(),
          encrypted_data
      ],
    )
    .map_err(|e| format!("Could not import diary entry: {}", e))?;
  }

  transaction.commit()
    .map_err(|e| format!("Could not finish diary import: {}", e))?;

  Ok(imported_count)
}
