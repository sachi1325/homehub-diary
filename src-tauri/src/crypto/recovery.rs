use rand::RngExt;
use zeroize::Zeroizing;

use super::encryption::{encrypt_data, decrypt_data};

/// Generates a random 32-byte recovery key.
pub fn generate_recovery_key() -> Zeroizing<[u8; 32]> {
    let mut recovery_key = Zeroizing::new([0u8; 32]);

    rand::rng().fill(&mut *recovery_key);

    recovery_key
}

/// Protects the profile encryption key using the recovery key.
pub fn protect_profile_key_with_recovery(
    encryption_key: &[u8; 32],
    recovery_key: &[u8; 32],
) -> Result<([u8; 24], Vec<u8>), String> {
    encrypt_data(recovery_key, encryption_key)
}

/// Unlocks the profile encryption key using the recovery key.
pub fn unlock_profile_key_with_recovery(
    recovery_key: &[u8; 32],
    nonce: &[u8; 24],
    encrypted_key: &[u8],
) -> Result<Zeroizing<[u8; 32]>, String> {
    let decrypted_key = Zeroizing::new(
        decrypt_data(recovery_key, nonce, encrypted_key)?
    );

    let key_array: [u8; 32] = decrypted_key
        .as_slice()
        .try_into()
        .map_err(|_| "Invalid profile encryption key length".to_string())?;

    Ok(Zeroizing::new(key_array))
}