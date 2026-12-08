pub mod profiles;
pub mod authentication;

use std::collections::HashMap;
use std::sync::Mutex;


use zeroize::Zeroizing;


#[derive(Clone)]
pub struct StoredProfile {
  pub name: String,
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

pub fn get_profile_key(
  state: &ProfileKeyStore,
  profile_id: &str,
) -> Result<Zeroizing<[u8; 32]>, String> {
  let keys = state.keys.lock()
    .map_err(|_| "Could not access profile keys".to_string())?;

  let key = keys.get(profile_id)
    .ok_or_else(|| "Profile is locked. Unlock it first.".to_string())?;

  Ok(Zeroizing::new(**key))
}

#[tauri::command]
pub fn crypto_status() -> String {
  "HomeHub crypto backend is ready".to_string()
}

