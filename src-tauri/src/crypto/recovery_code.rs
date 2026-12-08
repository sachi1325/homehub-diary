use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

const HUMAN_ALPHABET: &[u8; 32] =
    b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

const STANDARD_ALPHABET: &[u8; 32] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Converts a 32-byte recovery key into a readable recovery code.
pub fn format_recovery_key(
    recovery_key: &[u8; 32],
) -> String {
    let checksum = Sha256::digest(recovery_key);

    // Combine the recovery key with its first 3 checksum bytes.
    let mut payload = Vec::with_capacity(35);
    payload.extend_from_slice(recovery_key);
    payload.extend_from_slice(&checksum[..3]);

    // Encode the 35 bytes using Base32.
    let encoded = data_encoding::BASE32_NOPAD.encode(&payload);

    // Replace the standard Base32 alphabet with our readable alphabet.
    let translated: String = encoded
        .bytes()
        .map(|byte| {
            let index = STANDARD_ALPHABET
                .iter()
                .position(|&symbol| symbol == byte)
                .expect("Base32 produced an unexpected character");

            HUMAN_ALPHABET[index] as char
        })
        .collect();

    // Divide 56 characters into seven groups of eight.
    translated
        .as_bytes()
        .chunks(8)
        .map(|chunk| std::str::from_utf8(chunk).unwrap())
        .collect::<Vec<_>>()
        .join("-")
}

/// Validates a recovery code and retrieves its original key.
pub fn parse_recovery_key(
    code: &str,
) -> Result<Zeroizing<[u8; 32]>, String> {
    // Remove separators and whitespace, and normalize case.
    let normalized: String = code
        .chars()
        .filter(|character| *character != '-' && !character.is_ascii_whitespace())
        .map(|character| character.to_ascii_uppercase())
        .collect();

    if normalized.len() != 56 {
        return Err("Invalid recovery code length".to_string());
    }

    // Translate the human-friendly alphabet back to Base32.
    let standard: String = normalized
        .bytes()
        .map(|byte| {
            let index = HUMAN_ALPHABET
                .iter()
                .position(|&symbol| symbol == byte)
                .ok_or_else(|| "Invalid character in recovery code".to_string())?;

            Ok(STANDARD_ALPHABET[index] as char)
        })
        .collect::<Result<String, String>>()?;

    let decoded = Zeroizing::new(
        data_encoding::BASE32_NOPAD
            .decode(standard.as_bytes())
            .map_err(|_| "Invalid recovery code".to_string())?
    );

    if decoded.len() != 35 {
        return Err("Invalid recovery code data".to_string());
    }

    let mut key = Zeroizing::new([0u8; 32]);
    key.copy_from_slice(&decoded[..32]);

    // Recalculate and verify the checksum.
    let checksum = Sha256::digest(&*key);

    if decoded[32..35] != checksum[..3] {
        return Err("Recovery code checksum does not match".to_string());
    }

    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::recovery::generate_recovery_key;

    #[test]
    fn recovery_key_can_be_formatted_and_parsed() {
        let original_key = generate_recovery_key();

        let code = format_recovery_key(&original_key);
        let recovered_key = parse_recovery_key(&code).unwrap();

        assert_eq!(*original_key, *recovered_key);
    }

    #[test]
    fn recovery_code_has_seven_groups() {
        let key = generate_recovery_key();

        let code = format_recovery_key(&key);
        let groups: Vec<&str> = code.split('-').collect();

        assert_eq!(groups.len(), 7);

        for group in groups {
            assert_eq!(group.len(), 8);
        }
    }

    #[test]
    fn modified_recovery_code_is_rejected() {
        let key = generate_recovery_key();

        let mut code = format_recovery_key(&key);

        let replacement = if code.starts_with('A') { 'B' } else { 'A' };
        code.replace_range(0..1, &replacement.to_string());

        assert!(parse_recovery_key(&code).is_err());
    }
}