use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::State;
use zeroize::Zeroizing;

use crate::commands::{get_profile_key, ProfileKeyStore};
use crate::crypto::encryption::{
  decrypt_data_with_aad,
  encrypt_data_with_aad,
};

use super::connection::open_database;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiaryEntry {
  pub id: String,
  pub title: String,
  pub mood: String,
  pub content: String,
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

#[tauri::command]
pub fn save_diary_entry(
  app: tauri::AppHandle,
  state: State<'_, ProfileKeyStore>,
  profile_id: String,
  entry: DiaryEntry,
) -> Result<(), String> {
  let key = get_profile_key(&state, &profile_id)?;

  let plaintext = Zeroizing::new(
    serde_json::to_vec(&entry)
      .map_err(|e| format!("Could not serialize diary entry: {}", e))?
  );

  let aad = build_diary_aad(&profile_id, &entry.id);

  let (nonce, encrypted_data) =
    encrypt_data_with_aad(&key, &plaintext, &aad)?;
  
  let connection = open_database(&app)?;

  let rows_affected = connection.execute(
    "INSERT INTO diary_entries (
      id,
      profile_id,
      format_version,
      nonce,
      encrypted_data
    ) VALUES (?1, ?2, 1, ?3, ?4)
    ON CONFLICT(id) DO UPDATE SET
      format_version = excluded.format_version,
      nonce = excluded.nonce,
      encrypted_data = excluded.encrypted_data
    WHERE diary_entries.profile_id = excluded.profile_id",
    params![
      entry.id,
      profile_id,
      &nonce[..],
      encrypted_data,
    ],
  ).map_err(|e| format!("Could not save encrypted diary entry: {}", e))?;

  if rows_affected == 0 {
    return Err("Diary entry ID belongs to another profile.".to_string());
  }

  Ok(())
}

#[tauri::command]
pub fn get_diary_entries(
  app: tauri::AppHandle,
  state: State<'_, ProfileKeyStore>,
  profile_id: String,
  limit: u32,
  offset: u32,
) -> Result<Vec<DiaryEntry>, String> {
  if limit == 0 || limit > 100 {
    return Err("Page size must be between 1 and 100.".to_string());
  }

  let key = get_profile_key(&state, &profile_id)?;
  let connection = open_database(&app)?;

  let mut statement = connection.prepare(
    "SELECT id, profile_id, format_version, nonce, encrypted_data
     FROM diary_entries
     WHERE profile_id = ?1
     ORDER BY id DESC
     LIMIT ?2 OFFSET ?3"
  ).map_err(|e| format!("Could not prepare diary query: {}", e))?;

  let rows = statement.query_map(
    params![profile_id, limit, offset],
    |row| {
      Ok((
        row.get::<_, String>(0)?,
        row.get::<_, String>(1)?,
        row.get::<_, i64>(2)?,
        row.get::<_, Vec<u8>>(3)?,
        row.get::<_, Vec<u8>>(4)?,
      ))
    }
  ).map_err(|e| format!("Could not read diary entries: {}", e))?;

  let mut entries = Vec::new();

  for row in rows {
    let (entry_id, stored_profile_id, format_version, nonce_bytes, encrypted_data) =
      row.map_err(|e| format!("Could not read diary row: {}", e))?;

    if stored_profile_id != profile_id {
      return Err("Diary entry belongs to a different profile.".to_string());
    }

    if format_version != 1 {
      return Err(format!(
        "Unsupported diary entry format version: {}",
        format_version
      ));
    }

    let nonce: [u8; 24] = nonce_bytes
      .try_into()
      .map_err(|_| "Invalid encryption nonce.".to_string())?;

    let aad = build_diary_aad(&stored_profile_id, &entry_id);

    let plaintext = Zeroizing::new(
      decrypt_data_with_aad(
        &key,
        &nonce,
        &encrypted_data,
        &aad,
      )?
    );

    let entry: DiaryEntry = serde_json::from_slice(&plaintext)
      .map_err(|e| format!("Could not decode diary entry: {}", e))?;

    if entry.id != entry_id {
      return Err("Diary entry ID does not match its stored record.".to_string());
    }

    entries.push(entry);
  }

  Ok(entries)
}

#[tauri::command]
pub fn get_diary_entry_count(
  app: tauri::AppHandle,
  state: State<'_, ProfileKeyStore>,
  profile_id: String,
) -> Result<u64, String> {
  let _key = get_profile_key(&state, &profile_id)?;
  let connection = open_database(&app)?;

  let count: i64 = connection.query_row(
    "SELECT COUNT(*)
     FROM diary_entries
     WHERE profile_id = ?1",
    params![profile_id],
    |row| row.get(0),
  ).map_err(|e| format!("Could not count diary entries: {}", e))?;

  u64::try_from(count)
    .map_err(|e| format!("Invalid diary entry count: {}", e))
}

#[tauri::command]
pub fn delete_diary_entry(
  app: tauri::AppHandle,
  state: State<'_, ProfileKeyStore>,
  profile_id: String,
  entry_id: String,
) -> Result<(), String> {
  let _key = get_profile_key(&state, &profile_id)?;
  let connection = open_database(&app)?;

  let rows_affected = connection.execute(
    "DELETE FROM diary_entries
     WHERE id = ?1 AND profile_id = ?2",
    params![entry_id, profile_id],
  ).map_err(|e| format!("Could not delete diary entry: {}", e))?;

  if rows_affected == 0 {
    return Err("Diary entry was not found.".to_string());
  }

  Ok(())
}