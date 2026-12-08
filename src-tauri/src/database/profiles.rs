use rusqlite::{params, OptionalExtension};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::commands::StoredProfile;
use super::connection::open_database;

pub(crate) fn save_profile_record(
    app: &tauri::AppHandle,
    profile_id: &str,
    profile: &StoredProfile,
) -> Result<(), String> {
    let connection = open_database(app)?;

    let created_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs()
        .to_string();

    connection
        .execute(
            "INSERT INTO profiles (
                id,
                name,
                password_salt,
                password_nonce,
                encrypted_profile_key,
                recovery_nonce,
                encrypted_recovery_key,
                created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                profile_id,
                &profile.name,
                &profile.password_salt[..],
                &profile.password_nonce[..],
                &profile.encrypted_profile_key,
                &profile.recovery_nonce[..],
                &profile.encrypted_recovery_key,
                created_at,
            ],
        )
        .map_err(|e| format!("Could not save profile: {}", e))?;

    Ok(())
}


pub(crate) fn load_profile_record(
    app: &tauri::AppHandle,
    profile_id: &str,
) -> Result<StoredProfile, String> {
    let connection = open_database(app)?;

    let record = connection
        .query_row(
            "SELECT
                name,
                password_salt,
                password_nonce,
                encrypted_profile_key,
                recovery_nonce,
                encrypted_recovery_key
             FROM profiles
             WHERE id = ?1",
            [profile_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,  // name
                    row.get::<_, Vec<u8>>(1)?, // password_salt
                    row.get::<_, Vec<u8>>(2)?, // password_nonce
                    row.get::<_, Vec<u8>>(3)?, // encrypted_profile_key
                    row.get::<_, Vec<u8>>(4)?, // recovery_nonce
                    row.get::<_, Vec<u8>>(5)?, // encrypted_recovery_key
                ))
            },
        )
        .optional()
        .map_err(|e| format!("Could not load profile: {}", e))?
        .ok_or_else(|| "Profile was not found.".to_string())?;

    let name = record.0;

    let password_salt = record.1.try_into()
      .map_err(|_| "Invalid password salt length".to_string())?;

    let password_nonce = record.2.try_into()
      .map_err(|_| "Invalid password nonce length".to_string())?;

    let recovery_nonce = record.4.try_into()
      .map_err(|_| "Invalid recovery nonce length".to_string())?;

    if record.3.len() < 16 {
      return Err("Invalid encrypted profile key.".to_string());
    }

    if record.5.len() < 16 {
      return Err("Invalid encrypted recovery key.".to_string());
    }

    Ok(StoredProfile {
      name,
      password_salt,
      password_nonce,
      encrypted_profile_key: record.3,
      recovery_nonce,
      encrypted_recovery_key: record.5,
    })
}

pub(crate) fn list_profiles(
    app: &tauri::AppHandle,
) -> Result<Vec<(String, String)>, String> {
  let connection = open_database(app)?;

  let mut statement = connection
    .prepare("SELECT id, name FROM profiles ORDER BY created_at ASC")
    .map_err(|e| format!("Could not prepare profile query: {}", e))?;

  let rows = statement
    .query_map([], |row| {
      Ok((
        row.get::<_, String>(0)?,
        row.get::<_, String>(1)?,
      ))
    })
    .map_err(|e| format!("Could not query profiles: {}", e))?;

  let mut profiles = Vec::new();

  for row in rows {
    profiles.push(
        row.map_err(|e| format!("Could not read profile: {}", e))?
    );
  }

  Ok(profiles)
}