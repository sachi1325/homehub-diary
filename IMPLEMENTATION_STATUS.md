# HomeHub Diary — Implementation Status

**Last updated:** 9 December 2026  
**Repository:** https://github.com/sachi1325/homehub-diary  
**Status:** Active development

## 1. Purpose

This document records the actual implementation status of HomeHub Diary.

It distinguishes:
- Implemented: functionality present in the code.
- Tested: functionality manually or automatically verified.
- Partially implemented: some functionality exists, but the complete feature is unfinished.
- Planned: agreed future functionality not yet implemented.
- Undecided: design choices that have not been finalized.

This document should be updated whenever a meaningful feature is implemented or tested.

## 2. Technology Stack

| Component | Technology | Status |
|---|---|---|
| Desktop application | Tauri 2 | Implemented |
| Frontend | React + TypeScript | Implemented |
| Backend | Rust | Implemented |
| Local database | SQLite | Implemented |
| Database access | rusqlite | Implemented |
| Rich text editor | Tiptap | Implemented |
| Encryption | XChaCha20-Poly1305 | Basic implementation |
| Password key derivation | Argon2id | Implemented |
| Unique identifiers | UUID v4 | Implemented |
| File selection | Tauri dialog plugin | Implemented |
| Version control | Git + GitHub | Configured |

## 3. Implemented Features

### 3.1 Profile Management

- Create multiple independent profiles.
- Assign a profile name.
- Store profiles separately in the local database.
- List existing profiles.
- Select a profile.
- Unlock profiles using their passwords.
- Lock the previous profile when switching profiles.
- Display a recovery code during profile creation.

**Tested:** Profile creation, profile selection, password unlock and profile switching.

**Limitations:** Complete recovery-code unlock and recovery-code regeneration workflows are not yet implemented.

### 3.2 Diary Entries

- Create diary entries.
- Edit existing entries.
- Delete entries.
- Associate entries with dates.
- Store title, mood and content.
- Support multiple entries on the same date.
- Persist entries in SQLite.
- Encrypt diary entry data before database storage.

**Tested:** Create, edit, delete and persistence after restarting the application.

### 3.3 Rich Text Editing

The Tiptap editor supports:

- Bold
- Italic
- Underline
- Headings
- Bullet lists
- Numbered lists
- Links
- Undo and redo

Rich-text content is stored as serialized Tiptap JSON.

Legacy plain-text content is also supported by the content-reading helper.

**Tested:** Basic rich-text toolbar functionality and saving entries.

### 3.4 Multiple Mood Tracking

Status: Implemented and tested.

- [x] Select multiple predefined moods.
- [x] Add multiple custom moods.
- [x] Remove individual selected moods.
- [x] Feelings Wheel external reference link.
- [x] Save and reload multiple moods.
- [x] Preserve moods when editing existing entries.
- [x] Maintain compatibility with existing single-mood entries.
- [x] No database migration required.

Storage format:

- Comma-separated string in the existing `mood` field.

Known limitation:

- Custom mood names containing commas are not reliably supported.

### 3.5 Calendar

- Display monthly calendar.
- Navigate between months.
- Select dates.
- Show markers for dates containing diary entries.
- Display entries associated with a selected date.
- Start a new entry for a selected date.

**Tested:** Calendar navigation and date selection.

### 3.6 Dashboard

- Display total diary entry count.
- Display the five most recent entries.
- Provide access to diary entries.

**Tested:** Dashboard displays saved entries.

### 3.7 All Entries

- Display diary entries in a paginated list.
- Show five entries per page.
- Navigate between pages.
- Display entry count.
- Sort entries newest-first in the frontend.

**Known limitation:** The backend query currently orders records by entry ID descending. UUID ordering is not chronological. Proper chronological database ordering and pagination should be addressed in future work.

### 3.8 JSON Export

- Export diary entries as readable JSON.
- Export decrypted entry content.
- Preserve title, mood, content, dates and timestamps.
- Preserve Tiptap JSON as structured JSON.
- Preserve plain-text content as a string.
- Select an export destination using a file dialog.

Export format:

- Format identifier: `HomeHubDiary`
- Format version: `1`
- Entries are included in the export.
- Profile metadata is not included.

This is a diary-entry export, not a complete encrypted profile backup.

**Tested:** Export functionality.

### 3.9 JSON Import

- Select a JSON export file.
- Validate the export format identifier and version.
- Import entries into the currently unlocked profile.
- Generate new UUIDs for imported entries.
- Encrypt imported content using the destination profile's encryption key.
- Bind encryption to the destination profile ID and newly generated entry ID.
- Preserve entry content and timestamps.
- Execute the import within a database transaction.
- Refresh the application entry list after import.

**Tested:** Importing entries into another profile and verifying persistence after restarting the application.

**Known limitations:**
- Deep validation of imported Tiptap structures is incomplete.
- Date and timestamp validation is incomplete.
- Import size and entry-count limits exist, but further validation is needed.
- Export file-writing path restrictions need a security review.

## 4. Database Implementation

### Local database

- SQLite.
- Accessed through Rust and rusqlite.
- Foreign-key enforcement enabled.
- Five-second database busy timeout.
- Database initialization occurs through the Rust database connection layer.

### Database migrations

A versioned migration foundation has been implemented.

It includes:
- `schema_migrations` table.
- Sequential migration validation.
- Transactional migrations.
- Rejection of newer unsupported database versions.
- Rejection of pre-existing unversioned databases rather than silently modifying them.

Migration tests cover:
1. Fresh database initialization.
2. Repeated initialization.
3. Incomplete migration history.
4. Unversioned database rejection.
5. Newer database version rejection.

**Tested:** Five schema migration tests passed.

### Current database organization

```text
src-tauri/src/database/
├── mod.rs
├── connection.rs
├── schema.rs
├── schema_tests.rs
├── profiles.rs
└── diary.rs
```

## 5. Encryption Implementation

### Implemented

- XChaCha20-Poly1305 authenticated encryption.
- Random 24-byte nonce for encryption.
- Argon2id password-based key derivation.
- Random 32-byte profile encryption key.
- Password-derived key wraps the profile encryption key.
- Encryption associated data binds the profile ID and diary entry ID.
- Profile encryption keys are retained in Rust-side memory.
- Frontend does not directly receive the raw profile encryption key.

### Current Argon2id parameters

| Parameter | Value |
|---|---|
| Algorithm | Argon2id |
| Version | 1.3 |
| Memory | 19,456 KiB |
| Iterations | 2 |
| Parallelism | 1 |
| Output | 32 bytes |

### Recovery implementation

- Recovery-code generation code exists.
- Recovery code is displayed during profile creation.
- Recovery-related cryptographic modules exist.

**Incomplete:** Complete recovery-code unlock, regeneration, wrapper replacement and recovery testing.

### Encryption test status

Twelve crypto tests passed in earlier development testing.

This is not a formal security audit.

## 6. Git and Repository

- Git initialized locally.
- GitHub remote configured.
- Repository: `sachi1325/homehub-diary`.
- Main branch created.
- Initial commit pushed successfully.
- GitHub CLI installed and authenticated.
- Root `.gitignore` includes exclusions for generated files, local databases, environment files, private keys and personal diary exports.
- Rust build artifacts and generated Tauri schemas are excluded.

Future development workflow:

```bash
git add .
git commit -m "Describe the change"
git push
```

Before committing, inspect staged files and ensure private data is not included.

## 7. Partially Implemented Features

| Feature | Current status |
|---|---|
| Profile security | Password unlock works; recovery flow incomplete |
| Encryption | Basic diary encryption works; complete security lifecycle pending |
| Entry pagination | Frontend pagination works; backend ordering needs improvement |
| Search | Sidebar entry exists; functionality not implemented |
| Favourites | Sidebar entry exists; functionality not implemented |
| Archive | Sidebar entry exists; functionality not implemented |
| Settings | Sidebar entry exists; functionality not implemented |
| Attachments | Not implemented |
| Recovery unlock | Not implemented |
| Password change | Not implemented |
| Recovery regeneration | Not implemented |

## 8. Planned Features

### Diary functionality
- Search diary entries.
- Favourites and highlights.
- Archive functionality.
- Tags and categories.
- Photo and file attachments.
- Improved search and filtering.
- Yearly statistics.
- On This Day.
- Optional reminders.

### Security
- Complete recovery-code workflow.
- Password change.
- Recovery-code regeneration.
- Secure key lifecycle management.
- Key rotation.
- Encrypted attachments.
- Security review.

### Synchronization and storage
- NAS synchronization service.
- PostgreSQL or alternative central storage.
- Multi-device synchronization.
- Conflict handling.
- Deletion and retention policies.
- Remote access through a private network.

### Backup
- Independent backup system.
- Backup retention.
- Restore process.
- Restore testing.

### Platforms
- macOS first.
- Windows and Linux next.
- Android and iOS later.
- Browser access is optional and not a prerequisite.

## 9. Important Technical Limitations

1. The current application is not yet a complete end-to-end encrypted multi-device system.
2. Local encrypted diary storage is implemented, but NAS synchronization is not.
3. JSON export contains decrypted diary content and must be treated as sensitive.
4. Recovery functionality is incomplete.
5. Key rotation is not implemented.
6. Encrypted attachments are not implemented.
7. Rollback protection for synchronized encrypted records is not implemented.
8. Backup and restore procedures are not implemented.
9. Database and record-format upgrade procedures require further development.
10. A formal security audit has not been performed.

## 10. Update Rules

Whenever a feature is developed:

1. Update its implementation status.
2. Record whether it was tested.
3. Record known limitations.
4. Update the design document if architecture or requirements change.
5. Do not mark a feature as implemented merely because it has been designed.
6. Record important decisions and their rationale.