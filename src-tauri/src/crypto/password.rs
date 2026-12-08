use rand::RngExt;
use argon2::{Algorithm, Argon2, Params, Version};
use zeroize::Zeroizing;

use super::encryption::encrypt_data;
use super::encryption::decrypt_data;

/// Derives a 256-bit encryption key from a password and a unique salt.
/// Derives a 256-bit encryption key from a password and salt.
pub fn derive_key(
    password: &str,
    salt: &[u8; 16],
) -> Result<Zeroizing<[u8; 32]>, String> {
    let params = Params::new(
        19_456,
        2,
        1,
        Some(32),
    )
    .map_err(|error| format!("Invalid Argon2 parameters: {error}"))?;

    let argon2 = Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        params,
    );

    let mut key = Zeroizing::new([0u8; 32]);

    argon2
        .hash_password_into(
            password.as_bytes(),
            salt,
            &mut *key,
        )
        .map_err(|error| format!("Key derivation failed: {error}"))?;

    Ok(key)
}

/// Protects a profile's data encryption key using a password.
pub fn protect_profile_key(
    encryption_key: &[u8; 32],
    password: &str,
) -> Result<([u8; 16], [u8; 24], Vec<u8>), String> {
    // Generate a unique salt for this profile.
    let mut salt = [0u8; 16];
    rand::rng().fill(&mut salt);

    // Derive a wrapping key from the password.
    let wrapping_key = derive_key(password, &salt)?;

    // Encrypt the profile's data encryption key.
    let (nonce, ciphertext) =
        encrypt_data(&wrapping_key, encryption_key)?;

    Ok((salt, nonce, ciphertext))
}

/// Unlocks a profile's data encryption key using its password.
pub fn unlock_profile_key(
    password: &str,
    salt: &[u8; 16],
    nonce: &[u8; 24],
    encrypted_key: &[u8],
) -> Result<Zeroizing<[u8; 32]>, String> {
    // Recreate the wrapping key from the password.
    let wrapping_key = derive_key(password, salt)?;

    // Decrypt the original profile encryption key.
    let decrypted_key = Zeroizing::new(
        decrypt_data(&wrapping_key, nonce, encrypted_key)?
    );

    let key_array: [u8; 32] = decrypted_key
        .as_slice()
        .try_into()
        .map_err(|_| "Invalid profile encryption key length".to_string())?;

    Ok(Zeroizing::new(key_array))
}