use super::{ProfileKeyStore, StoredProfile};
use crate::database::profiles::save_profile_record;

use crate::crypto::profile_key::generate_profile_key;
use crate::crypto::password::protect_profile_key;
use crate::crypto::recovery::{
    generate_recovery_key,
    protect_profile_key_with_recovery,
};
use crate::crypto::recovery_code::format_recovery_key;

use tauri::State;
use zeroize::Zeroizing;

#[derive(serde::Serialize)]
pub struct CreateProfileResult {
    pub profile_id: String,
    pub recovery_code: String,
}

#[tauri::command]
pub fn create_profile(
    app: tauri::AppHandle,
    name: String,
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
        name,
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
pub fn list_profiles(
    app: tauri::AppHandle,
) -> Result<Vec<(String, String)>, String> {
    crate::database::profiles::list_profiles(&app)
}