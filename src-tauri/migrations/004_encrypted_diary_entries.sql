DROP TABLE IF EXISTS diary_entries;

CREATE TABLE diary_entries (
  id TEXT PRIMARY KEY NOT NULL,
  profile_id TEXT NOT NULL,
  nonce BLOB NOT NULL,
  encrypted_data BLOB NOT NULL
);

CREATE INDEX idx_diary_entries_profile_id
ON diary_entries(profile_id);