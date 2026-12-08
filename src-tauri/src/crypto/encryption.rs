use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305,
    XNonce,
};
use rand::Rng;

use rand::RngExt;

/// Encrypts data and returns (nonce, ciphertext).
pub fn encrypt_data(
    key: &[u8; 32],
    plaintext: &[u8],
) -> Result<([u8; 24], Vec<u8>), String> {
    let cipher = XChaCha20Poly1305::new(key.into());

    let mut nonce_bytes = [0u8; 24];
    rand::rng().fill(&mut nonce_bytes);

    let nonce = XNonce::from(nonce_bytes);

    let ciphertext = cipher
        .encrypt(&nonce, plaintext)
        .map_err(|_| "Encryption failed".to_string())?;

    Ok((*nonce.as_ref(), ciphertext))
}

/// Decrypts data using its nonce and encryption key.
pub fn decrypt_data(
    key: &[u8; 32],
    nonce: &[u8; 24],
    ciphertext: &[u8],
) -> Result<Vec<u8>, String> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let nonce = XNonce::from(*nonce);

    cipher
        .decrypt(&nonce, ciphertext)
        .map_err(|_| "Decryption failed: invalid key or modified data".to_string())
}

pub fn encrypt_data_with_aad(
  key: &[u8; 32],
  plaintext: &[u8],
  aad: &[u8],
) -> Result<([u8; 24], Vec<u8>), String> {
  use chacha20poly1305::aead::Payload;

  let cipher = XChaCha20Poly1305::new(key.into());

  let mut nonce = [0u8; 24];
  rand::rng().fill_bytes(&mut nonce);

  let ciphertext = cipher
    .encrypt(
      &XNonce::try_from(&nonce[..]).map_err(|_| "Invalid encryption nonce.".to_string())?,
      Payload {
        msg: plaintext,
        aad,
      },
    )
    .map_err(|e| format!("Encryption failed: {}", e))?;

  Ok((nonce, ciphertext))
}

pub fn decrypt_data_with_aad(
  key: &[u8; 32],
  nonce: &[u8; 24],
  ciphertext: &[u8],
  aad: &[u8],
) -> Result<Vec<u8>, String> {
  use chacha20poly1305::aead::Payload;

  let cipher = XChaCha20Poly1305::new(key.into());

  cipher
    .decrypt(
      &XNonce::try_from(&nonce[..]).map_err(|_| "Invalid encryption nonce.".to_string())?,
      Payload {
        msg: ciphertext,
        aad,
      },
    )
    .map_err(|_| "Decryption failed: authentication check failed.".to_string())
}