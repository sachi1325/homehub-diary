use super::{
    encryption::{decrypt_data, encrypt_data},
    password::{derive_key, protect_profile_key, unlock_profile_key},
    profile_key::generate_profile_key,
    recovery::{
        generate_recovery_key,
        protect_profile_key_with_recovery,
        unlock_profile_key_with_recovery,
    },
};

#[test]
fn password_derives_a_32_byte_key() {
    let password = "test-password";
    let salt = [7u8; 16];

    let key = derive_key(password, &salt).unwrap();

    assert_eq!(key.len(), 32);
}

#[test]
fn same_password_and_salt_produce_same_key() {
    let salt = [7u8; 16];

    let key1 = derive_key("test-password", &salt).unwrap();
    let key2 = derive_key("test-password", &salt).unwrap();

    assert_eq!(*key1, *key2);
}

#[test]
fn encrypted_data_can_be_decrypted() {
    let key = [42u8; 32];
    let original = b"My private diary entry";

    let (nonce, ciphertext) = encrypt_data(&key, original).unwrap();
    let decrypted = decrypt_data(&key, &nonce, &ciphertext).unwrap();

    assert_eq!(decrypted, original);
}

#[test]
fn modified_ciphertext_cannot_be_decrypted() {
    let key = [42u8; 32];
    let original = b"My private diary entry";

    let (nonce, mut ciphertext) = encrypt_data(&key, original).unwrap();

    ciphertext[0] ^= 1;

    let result = decrypt_data(&key, &nonce, &ciphertext);

    assert!(result.is_err());
}
#[test]
fn profile_key_generation_produces_random_values() {
    let (key1, salt1) = generate_profile_key();
    let (key2, salt2) = generate_profile_key();

    assert_eq!(key1.len(), 32);
    assert_eq!(salt1.len(), 16);

    assert_ne!(key1, key2);
    assert_ne!(salt1, salt2);
}
#[test]
fn password_can_protect_and_unlock_profile_key() {
    let (original_key, _) = generate_profile_key();

    let (salt, nonce, encrypted_key) =
        protect_profile_key(&original_key, "my-test-password").unwrap();

    let recovered_key = unlock_profile_key(
        "my-test-password",
        &salt,
        &nonce,
        &encrypted_key,
    )
    .unwrap();

    assert_eq!(*recovered_key, *original_key);
}

#[test]
fn incorrect_password_cannot_unlock_profile_key() {
    let (original_key, _) = generate_profile_key();

    let (salt, nonce, encrypted_key) =
        protect_profile_key(&original_key, "correct-password").unwrap();

    let result = unlock_profile_key(
        "incorrect-password",
        &salt,
        &nonce,
        &encrypted_key,
    );

    assert!(result.is_err());
}
#[test]
fn recovery_key_can_unlock_profile_key() {
    let (original_key, _) = generate_profile_key();
    let recovery_key = generate_recovery_key();

    let (nonce, encrypted_key) =
        protect_profile_key_with_recovery(
            &original_key,
            &recovery_key,
        ).unwrap();

    let recovered_key = unlock_profile_key_with_recovery(
        &recovery_key,
        &nonce,
        &encrypted_key,
    ).unwrap();

    assert_eq!(*recovered_key, *original_key);
}

#[test]
fn incorrect_recovery_key_cannot_unlock_profile_key() {
    let (original_key, _) = generate_profile_key();

    let recovery_key = generate_recovery_key();
    let wrong_recovery_key = generate_recovery_key();

    let (nonce, encrypted_key) =
        protect_profile_key_with_recovery(
            &original_key,
            &recovery_key,
        ).unwrap();

    let result = unlock_profile_key_with_recovery(
        &wrong_recovery_key,
        &nonce,
        &encrypted_key,
    );

    assert!(result.is_err());
}