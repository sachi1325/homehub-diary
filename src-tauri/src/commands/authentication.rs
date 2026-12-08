use super::ProfileKeyStore;
use crate::crypto::password::unlock_profile_key;
use tauri::State;
use zeroize::Zeroizing;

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

#[tauri::command]
pub fn unlock_profile(
    app: tauri::AppHandle,
    profile_id: String,
    password: String,
    state: State<'_, ProfileKeyStore>,
) -> Result<(), String> {
    let password = Zeroizing::new(password);

    let stored_profile = 
      crate::database::profiles::load_profile_record(&app, &profile_id)?;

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
