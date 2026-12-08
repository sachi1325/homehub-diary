CREATE TABLE IF NOT EXISTS profiles (
    id TEXT PRIMARY KEY NOT NULL,
    password_salt BLOB NOT NULL,
    password_nonce BLOB NOT NULL,
    encrypted_profile_key BLOB NOT NULL,
    recovery_nonce BLOB NOT NULL,
    encrypted_recovery_key BLOB NOT NULL,
    created_at TEXT NOT NULL
);