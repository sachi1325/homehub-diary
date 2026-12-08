use rand::RngExt;
use zeroize::Zeroizing;

/// Generates a random profile encryption key and password salt.
pub fn generate_profile_key() -> (Zeroizing<[u8; 32]>, [u8; 16]) {
    let mut encryption_key = Zeroizing::new([0u8; 32]);
    let mut salt = [0u8; 16];

    let mut rng = rand::rng();

    rng.fill(&mut *encryption_key);
    rng.fill(&mut salt);

    (encryption_key, salt)
}