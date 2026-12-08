use super::*;
use rusqlite::Connection;

#[cfg(test)]
mod tests {
  use super::*;
  use rusqlite::Connection;

  #[test]
  fn fresh_database_gets_initial_migration() {
    let mut connection = Connection::open_in_memory().unwrap();

    initialize_schema(&mut connection).unwrap();

    let version = get_current_version(&connection).unwrap();
    assert_eq!(version, 1);
  }

  #[test]
  fn already_migrated_database_is_not_migrated_again() {
    let mut connection = Connection::open_in_memory().unwrap();

    initialize_schema(&mut connection).unwrap();
    initialize_schema(&mut connection).unwrap();

    let migration_count: i64 = connection.query_row(
      "SELECT COUNT(*) FROM schema_migrations",
      [],
      |row| row.get(0),
    ).unwrap();

    assert_eq!(migration_count, 1);
  }

  #[test]
  fn incomplete_migration_history_is_rejected() {
    let mut connection = Connection::open_in_memory().unwrap();

    connection.execute_batch(
      "
      CREATE TABLE schema_migrations (
        version INTEGER PRIMARY KEY NOT NULL,
        applied_at TEXT NOT NULL
      );

      INSERT INTO schema_migrations (version, applied_at)
      VALUES (1, 'test'), (3, 'test');
      "
    ).unwrap();

    let result = initialize_schema(&mut connection);

    assert!(result.is_err());
  }

  #[test]
  fn unversioned_existing_database_is_not_modified() {
    let mut connection = Connection::open_in_memory().unwrap();

    connection.execute_batch(
      "
      CREATE TABLE profiles (
        id TEXT PRIMARY KEY
      );

      INSERT INTO profiles (id) VALUES ('test-profile');
      "
    ).unwrap();

    let result = initialize_schema(&mut connection);

    assert!(result.is_err());

    let profile_count: i64 = connection.query_row(
      "SELECT COUNT(*) FROM profiles",
      [],
      |row| row.get(0),
    ).unwrap();

    assert_eq!(profile_count, 1);
  }

  #[test]
  fn newer_database_version_is_rejected() {
    let mut connection = Connection::open_in_memory().unwrap();

    connection.execute_batch(
      "
      CREATE TABLE schema_migrations (
        version INTEGER PRIMARY KEY NOT NULL,
        applied_at TEXT NOT NULL
      );

      INSERT INTO schema_migrations (version, applied_at)
      VALUES (2, 'test');
      "
    ).unwrap();

    let result = initialize_schema(&mut connection);

    assert!(result.is_err());
  }
}