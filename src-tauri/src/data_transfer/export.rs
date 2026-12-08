use serde::Serialize;
use rusqlite::params;
use zeroize::Zeroizing;
use std::path::PathBuf;

use crate::commands::{get_profile_key, ProfileKeyStore};
use crate::crypto::encryption::decrypt_data_with_aad;
use crate::database::diary::DiaryEntry;
use crate::database::connection::open_database;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, State};


#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiaryExport {
    pub format: String,
    pub format_version: u32,
    pub exported_at: i64,
    pub entries: Vec<ExportEntry>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportEntry {
    pub id: String,
    pub title: String,
    pub mood: String,
    pub content: serde_json::Value,
    pub entry_date: String,
    pub created_at: String,
    pub updated_at: String,
}

fn build_diary_aad(profile_id: &str, entry_id: &str) -> Vec<u8> {
    let mut aad = b"HomeHubDiary:Entry:v1".to_vec();

    aad.extend_from_slice(&(profile_id.len() as u64).to_be_bytes());
    aad.extend_from_slice(profile_id.as_bytes());

    aad.extend_from_slice(&(entry_id.len() as u64).to_be_bytes());
    aad.extend_from_slice(entry_id.as_bytes());

    aad
}

fn get_export_entries(
    app: &AppHandle,
    profile_id: &str,
    key: &[u8; 32],
) -> Result<Vec<ExportEntry>, String> {
    let connection = open_database(app)?;

    let mut statement = connection
        .prepare(
            "SELECT id, profile_id, format_version, nonce, encrypted_data
             FROM diary_entries
             WHERE profile_id = ?1
             ORDER BY id DESC",
        )
        .map_err(|e| format!("Could not prepare export query: {}", e))?;

    let rows = statement
        .query_map(params![profile_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Vec<u8>>(3)?,
                row.get::<_, Vec<u8>>(4)?,
            ))
        })
        .map_err(|e| format!("Could not read export entries: {}", e))?;

    let mut entries = Vec::new();

    for row in rows {
      let (entry_id, stored_profile_id, version, nonce_bytes, encrypted_data) =
          row.map_err(|e| format!("Could not read export row: {}", e))?;

      if stored_profile_id != profile_id {
          return Err("Entry belongs to another profile.".to_string());
      }

      if version != 1 {
          return Err(format!("Unsupported entry format version: {}", version));
      }

      let nonce: [u8; 24] = nonce_bytes
          .try_into()
          .map_err(|_| "Invalid encryption nonce.".to_string())?;

      let aad = build_diary_aad(&stored_profile_id, &entry_id);

      let plaintext = Zeroizing::new(
          decrypt_data_with_aad(key, &nonce, &encrypted_data, &aad)?
      );

      let entry: DiaryEntry = serde_json::from_slice(&plaintext)
        .map_err(|e| format!("Could not decode diary entry: {}", e))?;

      if entry.id != entry_id {
          return Err("Diary entry ID does not match its stored record.".to_string());
      }

      // Convert Tiptap JSON strings into nested JSON objects.
      // Keep ordinary plain-text entries as JSON strings.
      let content = match serde_json::from_str::<serde_json::Value>(&entry.content) {
          Ok(value) if value.get("type").and_then(|v| v.as_str()) == Some("doc") => value,
          _ => serde_json::Value::String(entry.content),
      };

      entries.push(ExportEntry {
          id: entry.id,
          title: entry.title,
          mood: entry.mood,
          content,
          entry_date: entry.entry_date,
          created_at: entry.created_at,
          updated_at: entry.updated_at,
      });
    }

    Ok(entries)
}

#[tauri::command]
pub fn export_profile_json(
    app: AppHandle,
    state: State<'_, ProfileKeyStore>,
    profile_id: String,
) -> Result<String, String> {
    // Make sure the profile is unlocked.
    let key = get_profile_key(&state, &profile_id)?;

    // Read and decrypt all its diary entries.
    let entries = get_export_entries(&app, &profile_id, &key)?;

    // Record when this export was created.
    let exported_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("Could not get current time: {}", e))?
        .as_secs() as i64;

    // Assemble the complete export.
    let export = DiaryExport {
      format: "HomeHubDiary".to_string(),
      format_version: 1,
      exported_at,
      entries,
    };

    // Convert it into readable, formatted JSON.
    serde_json::to_string_pretty(&export)
        .map_err(|e| format!("Could not create JSON export: {}", e))
}

#[tauri::command]
pub fn write_export_file(
    file_path: String,
    contents: String,
) -> Result<(), String> {
    let path = PathBuf::from(file_path);

    if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
        return Err("Please choose a JSON file.".to_string());
    }

    std::fs::write(&path, contents)
        .map_err(|e| format!("Could not write export file: {}", e))
}