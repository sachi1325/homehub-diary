use std::collections::HashMap;
use std::sync::Mutex;
use rusqlite::params;
use std::time::{SystemTime, UNIX_EPOCH};
use rusqlite::Connection;


use crate::crypto::profile_key::generate_profile_key;
use crate::crypto::password::unlock_profile_key;
use tauri::State;
use zeroize::Zeroizing;
use crate::crypto::password::protect_profile_key;
use crate::crypto::recovery::{
    generate_recovery_key,
    protect_profile_key_with_recovery,
};
use tauri::Manager;
use crate::crypto::recovery_code::format_recovery_key;

#[derive(Clone)]
pub struct StoredProfile {
    pub password_salt: [u8; 16],
    pub password_nonce: [u8; 24],
    pub encrypted_profile_key: Vec<u8>,
    pub recovery_nonce: [u8; 24],
    pub encrypted_recovery_key: Vec<u8>,
}

/// Holds encryption keys for profiles that are currently unlocked.
pub struct ProfileKeyStore {
    pub keys: Mutex<HashMap<String, Zeroizing<[u8; 32]>>>,
    pub profiles: Mutex<HashMap<String, StoredProfile>>,
}

impl ProfileKeyStore {
    pub fn new() -> Self {
        Self {
            keys: Mutex::new(HashMap::new()),
            profiles: Mutex::new(HashMap::new()),
        }
    }
}

fn get_database_path(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;

    std::fs::create_dir_all(&app_data_dir)
        .map_err(|e| e.to_string())?;

    Ok(app_data_dir.join("homehub.db"))
}

fn open_database(app: &tauri::AppHandle) -> Result<Connection, String> {
    let database_path = get_database_path(app)?;

    Connection::open(database_path)
        .map_err(|e| format!("Could not open HomeHub database: {}", e))
}

#[tauri::command]
pub fn get_rust_database_path(
    app: tauri::AppHandle,
) -> Result<String, String> {
    let path = get_database_path(&app)?;
    Ok(path.display().to_string())
}

fn save_profile_record(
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
                password_salt,
                password_nonce,
                encrypted_profile_key,
                recovery_nonce,
                encrypted_recovery_key,
                created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                profile_id,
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

#[tauri::command]
pub fn crypto_status() -> String {
    "HomeHub crypto backend is ready".to_string()
}

#[derive(serde::Serialize)]
pub struct CreateProfileResult {
    pub profile_id: String,
    pub recovery_code: String,
}

#[tauri::command]
pub fn create_profile(
    app: tauri::AppHandle,
    password: String,
    state: State<'_, ProfileKeyStore>,
) -> Result<CreateProfileResult, String> {
    let password = Zeroizing::new(password);
    let (encryption_key, _salt) = generate_profile_key();

    let (password_salt, password_nonce, encrypted_profile_key) =
        protect_profile_key(&encryption_key, password.as_str())?;

    let recovery_key = generate_recovery_key();
    let recovery_code = format_recovery_key(&recovery_key);

    let (recovery_nonce, encrypted_recovery_key) =
        protect_profile_key_with_recovery(&encryption_key, &recovery_key)?;

    let profile_id = uuid::Uuid::new_v4().to_string();

    let stored_profile = StoredProfile {
        password_salt,
        password_nonce,
        encrypted_profile_key,
        recovery_nonce,
        encrypted_recovery_key,
    };

    let mut profiles = state
        .profiles
        .lock()
        .map_err(|_| "Could not access profile storage".to_string())?;

    let mut keys = state
        .keys
        .lock()
        .map_err(|_| "Could not access profile key storage".to_string())?;

    save_profile_record(&app, &profile_id, &stored_profile)?;

    profiles.insert(profile_id.clone(), stored_profile);
    keys.insert(profile_id.clone(), encryption_key);

    Ok(CreateProfileResult {
        profile_id,
        recovery_code,
    })
}


#[tauri::command]
pub fn unlock_profile(
    profile_id: String,
    password: String,
    state: State<'_, ProfileKeyStore>,
) -> Result<(), String> {
    let password = Zeroizing::new(password);

    let stored_profile = {
        let profiles = state
            .profiles
            .lock()
            .map_err(|_| "Could not access profile storage".to_string())?;

        profiles
            .get(&profile_id)
            .cloned()
            .ok_or_else(|| "Profile not found".to_string())?
    };

    let encryption_key = unlock_profile_key(
        password.as_str(),
        &stored_profile.password_salt,
        &stored_profile.password_nonce,
        &stored_profile.encrypted_profile_key,
    )?;

    let mut keys = state
        .keys
        .lock()
        .map_err(|_| "Could not access profile key storage".to_string())?;

    keys.insert(profile_id, encryption_key);

    Ok(())
}

#[tauri::command]
pub fn lock_profile(
    profile_id: String,
    state: State<'_, ProfileKeyStore>,
) -> Result<(), String> {
    let mut keys = state
        .keys
        .lock()
        .map_err(|_| "Could not access profile key storage".to_string())?;

    keys.remove(&profile_id);

    Ok(())
}