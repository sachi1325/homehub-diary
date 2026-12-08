use rusqlite::Connection;

const LATEST_SCHEMA_VERSION: i64 = 1;

pub(super) fn initialize_schema(connection: &mut Connection) -> Result<(), String> {
  connection.execute_batch(
    "
    CREATE TABLE IF NOT EXISTS schema_migrations (
      version INTEGER PRIMARY KEY NOT NULL,
      applied_at TEXT NOT NULL
    );
    "
  ).map_err(|e| format!("Could not initialize migration history: {}", e))?;

  let current_version = get_current_version(connection)?;

  validate_migration_history(connection)?;

  if current_version > LATEST_SCHEMA_VERSION {
    return Err(format!(
      "Database schema version {} is newer than this app supports ({}). Please update HomeHub Diary.",
      current_version,
      LATEST_SCHEMA_VERSION
    ));
  }

  let has_existing_tables: bool = connection.query_row(
    "SELECT EXISTS(
      SELECT 1 FROM sqlite_master
      WHERE type = 'table'
      AND name IN ('profiles', 'diary_entries')
    )",
    [],
    |row| row.get(0),
  ).map_err(|e| format!("Could not inspect existing database: {}", e))?;

  if current_version == 0 && has_existing_tables {
    return Err(
      "Existing database has no migration history. Refusing to modify it automatically.".to_string()
    );
  }

  run_migrations(&mut *connection)?;

  Ok(())
}

fn get_current_version(connection: &Connection) -> Result<i64, String> {
  connection.query_row(
    "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
    [],
    |row| row.get(0)
  ).map_err(|e| format!("Could not read schema version: {}", e))
}

fn validate_migration_history(connection: &Connection) -> Result<(), String> {
  let mut statement = connection.prepare(
    "SELECT version FROM schema_migrations ORDER BY version"
  ).map_err(|e| format!("Could not inspect migration history: {}", e))?;

  let versions = statement.query_map([], |row| row.get::<_, i64>(0))
    .map_err(|e| format!("Could not read migration history: {}", e))?;

  let mut expected_version = 1;

  for version in versions {
    let version = version
      .map_err(|e| format!("Could not read migration version: {}", e))?;

    if version != expected_version {
      return Err(format!(
        "Migration history is incomplete: expected version {}, found {}.",
        expected_version,
        version
      ));
    }

    expected_version += 1;
  }

  Ok(())
}

fn record_migration(
  connection: &Connection,
  version: i64
) -> Result<(), String> {
  connection.execute(
    "INSERT INTO schema_migrations (version, applied_at)
     VALUES (?1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
    [version],
  ).map_err(|e| format!("Could not record migration {}: {}", version, e))?;

  Ok(())
}

fn migration_1(connection: &Connection) -> Result<(), String> {
  connection.execute_batch(
    "
    CREATE TABLE IF NOT EXISTS profiles (
      id TEXT PRIMARY KEY NOT NULL,
      name TEXT NOT NULL DEFAULT '',
      password_salt BLOB NOT NULL,
      password_nonce BLOB NOT NULL,
      encrypted_profile_key BLOB NOT NULL,
      recovery_nonce BLOB NOT NULL,
      encrypted_recovery_key BLOB NOT NULL,
      created_at TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS diary_entries (
      id TEXT PRIMARY KEY NOT NULL,
      profile_id TEXT NOT NULL,
      format_version INTEGER NOT NULL DEFAULT 1,
      nonce BLOB NOT NULL,
      encrypted_data BLOB NOT NULL,
      FOREIGN KEY (profile_id) REFERENCES profiles(id)
    );

    CREATE INDEX IF NOT EXISTS idx_diary_entries_profile_id
    ON diary_entries(profile_id);
    "
  ).map_err(|e| format!("Could not apply migration 1: {}", e))?;

  Ok(())
}

fn run_migrations(connection: &mut Connection) -> Result<(), String> {
  let mut current_version = get_current_version(connection)?;

  if current_version > LATEST_SCHEMA_VERSION {
    return Err(format!(
      "Database schema version {} is newer than this app supports ({}). Please update HomeHub Diary.",
      current_version,
      LATEST_SCHEMA_VERSION
    ));
  }

  while current_version < LATEST_SCHEMA_VERSION {
    let next_version = current_version + 1;

    let transaction = connection.transaction()
      .map_err(|e| format!("Could not begin migration {}: {}", next_version, e))?;

    match next_version {
      1 => migration_1(&transaction)?,
      _ => return Err(format!(
        "No migration is defined for schema version {}.",
        next_version
      )),
    }

    record_migration(&transaction, next_version)?;

    transaction.commit()
      .map_err(|e| format!("Could not commit migration {}: {}", next_version, e))?;

    current_version = next_version;
  }

  Ok(())
}

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;