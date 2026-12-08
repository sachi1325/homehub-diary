# HomeHub Diary
## Product, Architecture and Technical Design Specification

**Document status:** Initial design specification  
**Version:** 1.0  
**Project status:** Active development  
**Current development platform:** macOS  
**Primary development approach:** Local-first application  
**Document purpose:** Record product requirements, architectural decisions, implementation status, technical constraints and future development plans.

---

# 1. Purpose and Scope

HomeHub Diary is a private, personal diary and long-term personal record-keeping application.

The application is intended to retain personal diary entries and associated information over a period of 10–20 years or longer.

The system will initially be developed as a desktop application for macOS. It is intended to expand to Windows and Linux, followed by mobile applications and potentially a browser-based client.

A Synology NAS will eventually serve as the central synchronisation and archival system.

The application must support:

- Multiple independent user profiles.
- Private diary records for each profile.
- Local data storage.
- Offline operation.
- Encryption of diary information.
- Data export and import.
- Long-term data preservation.
- Synchronisation across multiple devices.
- Independent backups and recovery.

The system is being designed so that the desktop application remains a permanent client even after the NAS infrastructure is introduced.

# 2. Product Requirements

## 2.1 Core requirements

1. A user can create an independent personal profile.
2. Each profile has its own password.
3. Each profile has its own encryption key.
4. Profiles must not automatically share diary information.
5. Multiple diary entries can be created for the same date.
6. Entries can be edited and deleted.
7. Entries can be browsed by date.
8. Entries can be searched.
9. Entries can contain formatted text.
10. Entries must remain available after application restarts.
11. Diary data must be exportable and importable.
12. The application must support offline use.
13. Future devices must be able to retrieve and decrypt their owner's records.
14. The NAS must not receive the diary's plaintext encryption keys.

## 2.2 Long-term requirements

The application is intended to function as a long-term personal archive.

The following requirements apply:

- Database migrations must be controlled and versioned.
- Encrypted records must remain readable across compatible application versions.
- Backup and restoration must be independently supported.
- Data export must not depend exclusively on the original installation.
- Synchronisation must not be treated as a substitute for backup.
- Data deletion and recovery must be handled explicitly.
- The system must support the addition of new client platforms.

# 3. User Profiles and Data Separation

## 3.1 Profile structure

The application supports separate personal profiles.

The initial intended users are two independent individuals, with the possibility of adding further profiles.

Each profile contains:

- Profile identifier.
- Profile name.
- Password-derived key information.
- Wrapped profile encryption key.
- Recovery-key information.
- Diary entries.

## 3.2 Profile privacy

Profiles must remain independent.

One profile must not automatically have access to another profile's diary entries.

Each profile has a separate randomly generated Data Encryption Key (DEK).

The application must authenticate and unlock the selected profile before allowing access to its diary data.

## 3.3 Implemented functionality

- Profile creation.
- Profile listing.
- Profile selection.
- Password-based unlocking.
- Profile switching.
- Profile-specific encryption keys.
- Recovery-code generation.
- Profile management page.

## 3.4 Future functionality

- Profile deletion.
- Password changes.
- Recovery-key-based account restoration.
- More comprehensive profile management.
- Profile-specific backup and restoration.

# 4. Application Architecture

## 4.1 Architectural approach

The application follows a local-first architecture.

Each client maintains its own local database and performs diary operations locally.

The NAS will eventually provide central storage and synchronisation services.

The desktop client will not be replaced by the NAS application.

## 4.2 Current desktop architecture

| Component | Technology | Responsibility |
|---|---|---|
| Desktop framework | Tauri 2 | Desktop application shell |
| Frontend | React | User interface |
| Language | TypeScript | Frontend implementation |
| Backend | Rust | Native operations and security-sensitive functionality |
| Local database | SQLite | Persistent diary storage |
| Encryption | XChaCha20-Poly1305 | Authenticated encryption |
| Password derivation | Argon2id | Deriving keys from passwords |
| Rich-text editor | Tiptap | Formatted diary content |

## 4.3 Current application structure

The application is separated into:

- React pages and components.
- Frontend database wrappers.
- Rust commands.
- Rust database operations.
- Rust cryptographic operations.
- Data-transfer operations.

The Rust backend is responsible for encryption and decryption of diary records.

The frontend communicates with Rust using Tauri commands.

## 4.4 Future client architecture

The intended clients are:

| Client | Intended storage |
|---|---|
| macOS desktop | SQLite |
| Windows desktop | SQLite |
| Linux desktop | SQLite |
| Android | Local database |
| iOS | Local database |
| Browser | IndexedDB |

The exact mobile and browser implementations have not been selected.

# 5. Data Storage Design

## 5.1 Local database

Each desktop installation maintains a local SQLite database.

The current database file is named:

`homehub.db`

The application stores its database inside the operating system's application data directory.

The database is accessed through the Rust backend.

## 5.2 Current database structure

The database currently contains the following principal tables:

### profiles

Stores profile information and cryptographic key-wrapping information.

### diary_entries

Stores encrypted diary records.

The diary entry table contains:

- id
- profile_id
- format_version
- nonce
- encrypted_data

The profile identifier and entry identifier are also used when constructing authenticated encryption data.

### schema_migrations

Stores the database schema migration history.

## 5.3 Diary entry structure

The current application-level diary entry structure is:

- id
- title
- mood
- content
- entryDate
- createdAt
- updatedAt

The content field currently stores either plain text or a serialized Tiptap document.
The mood field stores one or more moods as a comma-separated string. It supports both predefined and user-entered custom moods.

The database stores the complete diary entry as encrypted data rather than storing the individual diary fields as readable database columns.

## 5.4 Future database additions

The following data structures are anticipated:

- Attachment references.
- Local search indexes.
- Calendar indexes.
- Synchronisation state.
- Server-issued deletion records.
- Backup history.
- Additional migration metadata.

These structures have not yet been implemented.

# 6. Encryption and Security Design

## 6.1 Security objective

The intended security model is end-to-end encryption.

Diary information must be encrypted and decrypted on authorised client devices.

The NAS is intended to store and synchronise encrypted records without receiving the plaintext diary encryption keys.

The NAS may still have access to certain metadata, depending on the final data model.

## 6.2 Encryption algorithm

The selected authenticated encryption algorithm is:

**XChaCha20-Poly1305**

The current implementation uses:

- 256-bit encryption keys.
- 192-bit nonces.
- Authenticated encryption.
- Additional Authenticated Data (AAD).

A new random nonce is generated for each encryption operation.

## 6.3 Key hierarchy

Each profile has a randomly generated 32-byte Data Encryption Key.

The DEK is used to encrypt diary records.

The DEK is wrapped using a key derived from the profile password.

A separate recovery key can also wrap the same DEK.

This design allows password changes without re-encrypting every diary entry.

## 6.4 Password derivation

The selected password derivation algorithm is Argon2id.

Current implementation parameters:

- Memory: 19,456 KiB.
- Iterations: 2.
- Parallelism: 1.
- Output: 32 bytes.

The parameters are currently implemented but require future security review and platform performance testing.

## 6.5 Recovery

A recovery code is generated during profile creation.

The intended recovery process allows a user to regain access to the profile encryption key if the original device is lost.

Recovery functionality is not yet complete.

The recovery code must be stored separately from the device.

## 6.6 Security limitations and outstanding work

The following are not yet complete:

- Full recovery workflow.
- Password-change workflow.
- Key rotation.
- Attachment encryption.
- Encrypted search.
- Encrypted export and backup.
- Security review.
- Cross-device recovery testing.
- Synchronisation security review.

The current implementation must not be considered a fully audited security system.

# 7. Diary Editor

## 7.1 Current functionality

The diary editor supports:

- Entry title.
- Entry date.
- Mood.
- Rich-text content.
- Saving.
- Editing.
- Cancelling edits.

### 7.1.1 Mood Tracking

Each diary entry supports multiple moods.

- Users can select multiple predefined moods.
- Users can add multiple custom moods using free-text input.
- Users can remove individual selected moods.
- The Feelings Wheel is available as an external reference:
  https://www.feelingswheel.com/
- Existing single-mood entries remain compatible.

Storage:

- Moods are stored in the existing `mood` database field.
- Multiple moods are currently stored as a comma-separated string.
- No separate mood table or database migration is required.

Limitation:

- Custom mood names containing commas are not reliably supported.

## 7.2 Rich-text functionality

Tiptap is currently used as the rich-text editor.

The installed extensions support:

- Bold.
- Italic.
- Underline.
- Headings.
- Bullet lists.
- Numbered lists.
- Links.
- Undo.
- Redo.

The application stores the editor document as JSON within the diary content field.

## 7.3 Future editor functionality

Potential additions:

- Image insertion.
- File attachments.
- Tables.
- Additional text formatting.
- Improved editing experience.
- Draft autosaving.
- Entry templates.

These features are not currently implemented.

# 8. Navigation and User Interface

## 8.1 Current navigation

The sidebar currently includes:

- Dashboard.
- Calendar.
- New Entry.
- Search.
- Favourites.
- Archive.
- Profiles.
- Settings.
- All Entries.

Not all navigation destinations have complete functionality.

## 8.2 Implemented pages

### Dashboard

Displays recent diary entries and the total entry count.

### Calendar

Displays a monthly calendar and allows the user to select dates and view associated diary entries.

### All Entries

Displays diary entries in paginated form, with five entries per page.

### Profiles

Allows profile selection and profile creation.

It also provides JSON export and import functionality.

## 8.3 Future pages and features

- Search.
- Favourites.
- Archive.
- Settings.
- Advanced statistics.
- Attachment management.

# 9. Search and Organisation

## 9.1 Planned search functionality

The intended search system should support:

- Search by title.
- Search by entry content.
- Search by date.
- Search by date range.
- Search by mood.
- Search by category or tag.

Search results should provide useful text previews.

## 9.2 Encryption implications

Because diary content is encrypted, conventional database full-text search cannot directly operate on the encrypted content.

The application will need a local decrypted search index or another suitable local search mechanism.

Search indexes must be treated as derived data.

They must be rebuildable from the original encrypted diary records.

The exact search architecture remains undecided.

# 10. Attachments and Media

Attachments are planned but have not been implemented.

Potential supported attachment types:

- Photographs.
- Documents.
- Other files.

Future requirements:

1. Attachments must be associated with diary entries.
2. Attachment data must be encrypted.
3. Attachment references must be stored in the database.
4. Attachments must be synchronised across devices.
5. Attachments must be included in backup and restoration.
6. Missing or corrupted attachments must be detectable.

The attachment storage format and file-size limits remain undecided.

# 11. Data Export and Import

## 11.1 Current implementation

The application supports JSON export and import.

Export is limited to diary entries and their associated details.

Profile metadata and profile encryption keys are not included.

## 11.2 Export format

The current export structure is:

- format
- formatVersion
- exportedAt
- entries

Each entry includes:

- id
- title
- mood
- content
- entryDate
- createdAt
- updatedAt

The content field can be a plain-text JSON string or a nested rich-text JSON object.

## 11.3 Import behaviour

The import process:

1. Accepts a JSON file.
2. Validates the format identifier.
3. Validates the format version.
4. Checks the file size.
5. Checks the number of entries.
6. Requires an unlocked destination profile.
7. Generates new identifiers for imported entries.
8. Converts content into the application's internal representation.
9. Encrypts entries using the destination profile's key.
10. Inserts records inside a SQLite transaction.

The original entry identifiers are not reused.

This is necessary because the authenticated encryption data includes the profile identifier and entry identifier.

## 11.4 Import behaviour

Import adds entries to the destination profile.

It does not replace the profile's existing diary.

If the transaction fails, the import is rolled back.

## 11.5 Current limitations

The JSON export is a readable, unencrypted data-transfer format.

It is not a complete encrypted application backup.

It does not include:

- Profile information.
- Profile encryption keys.
- Recovery information.
- Attachments.
- Synchronisation history.
- Application settings.

Users must protect exported JSON files because they contain readable diary information.

# 12. Database Versioning and Migrations

## 12.1 Migration design

Database schema versioning is implemented separately from encrypted diary record format versioning.

The current database schema version is 1.

The migration history is stored in `schema_migrations`.

## 12.2 Migration rules

The following rules have been established:

1. Every database schema change must have a versioned migration.
2. Migrations must run in sequence.
3. Incomplete migration history must be rejected.
4. A database with a newer unsupported schema version must not be modified.
5. Existing unversioned databases must not be automatically modified without an explicit migration plan.
6. Migrations should use transactions wherever possible.
7. Destructive migrations require backups.
8. Migrations must be tested against copies of existing databases.
9. Original encrypted records must not be destroyed during search-index migrations.
10. Older supported encrypted record formats must remain readable.

## 12.3 Current status

The migration foundation and initial schema migration are implemented.

Automated tests cover:

- Fresh database creation.
- Repeated initialization.
- Incomplete migration history.
- Unversioned existing databases.
- Newer unsupported schema versions.

# 13. Synchronisation Architecture

## 13.1 Intended architecture

The Synology NAS will eventually act as the central synchronisation server.

It will not replace the local SQLite databases on client devices.

The intended architecture is:

Client A → NAS synchronisation service ← Client B

Each client maintains its own local database.

Each client can work offline.

When connectivity is available, clients synchronise changes with the NAS.

## 13.2 NAS responsibilities

The NAS is intended to provide:

- Central encrypted record storage.
- Client synchronisation.
- Device coordination.
- Server-side record version tracking.
- Backup integration.
- Deletion management.
- Restoration support.

The NAS must not receive profile decryption keys.

## 13.3 Synchronisation requirements

The synchronisation system must eventually handle:

- New diary entries.
- Edited diary entries.
- Multiple devices.
- Offline changes.
- Concurrent modifications.
- Attachment transfers.
- Deleted records.
- Interrupted transfers.
- Duplicate delivery.
- Network failures.
- Device registration.
- Data recovery.

## 13.4 Conflict handling

The conflict-resolution strategy has not yet been finalised.

The system must not silently discard a valid diary modification.

Possible approaches include retaining conflicting versions or presenting conflicts to the user.

The final approach requires a separate design decision.

## 13.5 Deletion policy

Deletion must be handled carefully.

The intended policy is that client-side cache removal must not automatically delete central records.

The user has indicated a preference for server-authorised deletion.

A possible design is:

1. A client submits a deletion request.
2. The NAS validates and authorises the request.
3. The NAS creates a deletion record or tombstone.
4. Clients apply only server-authorised deletion records.
5. Deleted records remain recoverable through a retention mechanism.

The precise deletion workflow remains to be finalised.

# 14. Backup and Recovery

Backup and synchronisation are separate functions.

A successful synchronisation does not guarantee that data can be recovered after accidental deletion, corruption or hardware failure.

The system will eventually require:

- Local database backups.
- NAS backups.
- Retention policies.
- Backup integrity checks.
- Restoration procedures.
- Independent encrypted archive backups.
- Recovery testing.

A device replacement must not result in loss of diary access.

A new authorised device should be able to retrieve the encrypted archive and unlock it using the appropriate password or recovery key.

The final portable encrypted archive format remains undecided.

# 15. Remote Access and Network Security

Remote NAS access is planned.

The preferred direction is private network connectivity, such as Tailscale or an equivalent private VPN solution.

The NAS should not expose its database, administration interface or internal service ports directly to the public internet.

The final remote-access architecture will be selected when NAS implementation begins.

# 16. Platform Roadmap

The intended development sequence is:

## Phase 1: macOS desktop

- Local database.
- Profile management.
- Encryption.
- Diary editor.
- Calendar.
- Entry management.
- Data export and import.

## Phase 2: Desktop application completion

- Search.
- Favourites.
- Archive.
- Settings.
- Attachments.
- Recovery.
- Password changes.
- Backup and restoration.

## Phase 3: NAS infrastructure

- NAS synchronisation service.
- Central encrypted storage.
- Device registration.
- Synchronisation protocol.
- Server-authorised deletion.
- Backup integration.

## Phase 4: Additional desktop clients

- Windows.
- Linux.
- Cross-platform testing.
- Device synchronisation.

## Phase 5: Mobile applications

- Android.
- iOS.
- Local data storage.
- Offline operation.
- Synchronisation.

## Phase 6: Browser application

A browser-based client may be developed later.

It is not a prerequisite for desktop or mobile operation.

Browser storage is not intended to replace durable NAS storage and independent backups.

# 17. Current Implementation Status

| Area | Status |
|---|---|
| Tauri desktop foundation | Implemented |
| React and TypeScript frontend | Implemented |
| Rust backend | Implemented |
| SQLite local database | Implemented |
| Schema migration foundation | Implemented |
| Profile creation | Implemented |
| Profile selection | Implemented |
| Password unlocking | Implemented |
| Profile-specific encryption | Implemented |
| Password key derivation | Implemented |
| Recovery-code generation | Implemented |
| Diary entry creation | Implemented |
| Diary editing | Implemented |
| Diary deletion | Implemented |
| Rich-text editor | Implemented |
| Dashboard | Implemented |
| Calendar | Implemented |
| All Entries page | Implemented |
| Profile management page | Implemented |
| JSON export | Implemented and tested |
| JSON import | Implemented and tested |
| Search | Planned |
| Favourites | Planned |
| Archive | Planned |
| Attachments | Planned |
| Password change | Planned |
| Complete recovery workflow | Planned |
| Encrypted backup archive | Planned |
| NAS service | Planned |
| Synchronisation | Planned |
| Windows client | Planned |
| Linux client | Planned |
| Android client | Planned |
| iOS client | Planned |
| Browser client | Optional future work |

# 18. Technical Decisions and Rationale

| Decision | Selected approach | Reason |
|---|---|---|
| Desktop framework | Tauri 2 | Native desktop application with web frontend |
| Frontend | React and TypeScript | Component-based interface and typed application code |
| Backend | Rust | Native database and cryptographic operations |
| Local database | SQLite | Embedded local storage |
| Diary encryption | XChaCha20-Poly1305 | Authenticated encryption |
| Password derivation | Argon2id | Password-based key derivation |
| Rich-text editor | Tiptap | Structured rich-text content |
| Profile key model | Separate DEK per profile | Independent encryption domains |
| Central storage | Synology NAS | Intended central archive and synchronisation point |
| Synchronisation model | Local-first | Offline operation and local data availability |
| Export format | JSON | Readable and portable diary data |
| Database migration | Versioned migrations | Controlled long-term schema evolution |
| Remote access | Private VPN | Avoid direct public exposure of NAS services |

# 19. Outstanding Design Decisions

The following decisions require further technical design before implementation.

1. Exact NAS server technology and deployment method.
2. NAS API design.
3. Synchronisation protocol.
4. Conflict-resolution rules.
5. Device registration and revocation.
6. Server-authorised deletion workflow.
7. Attachment encryption and storage.
8. Search-index encryption and rebuild strategy.
9. Password-change implementation.
10. Recovery-key restoration workflow.
11. Key rotation.
12. Portable encrypted backup format.
13. Database restoration and retention policies.
14. Mobile database and encryption implementation.
15. Browser storage and security model.
16. Diary metadata visibility on the NAS.
17. Calendar and search indexing strategy.
18. Long-term compatibility and data-format support policy.

# 20. Development Principles

The following principles govern future development.

## 20.1 Data preservation

Diary data is the primary asset.

New functionality must not compromise the integrity of existing records.

## 20.2 Separation of concerns

The user interface, database operations, encryption, synchronisation and backup systems must have clearly defined responsibilities.

## 20.3 Encryption boundaries

Plaintext diary content and raw encryption keys should remain within authorised client-side operations.

## 20.4 Version compatibility

Database schema versions and encrypted record format versions must be maintained independently.

## 20.5 Rebuildable derived data

Search and calendar indexes must be rebuildable from original records.

## 20.6 Controlled migrations

Database migrations must be versioned, tested and recoverable.

## 20.7 Offline operation

Core diary operations must not require an active NAS connection.

## 20.8 Backup independence

Synchronisation must not be treated as a backup system.

## 20.9 Explicit deletion

Deletion of central records must follow an explicit and authorised process.

## 20.10 Incremental development

New features should be introduced in manageable stages, with testing before the next stage.

---

# 21. Document Maintenance

This document is the initial technical and product baseline for HomeHub Diary.

It must be updated when:

- A major architectural decision changes.
- A new feature is implemented.
- A planned feature is abandoned.
- A new client platform is introduced.
- The encryption or key-management design changes.
- The database schema changes.
- NAS synchronisation is designed or implemented.
- Backup and recovery mechanisms are introduced.

Implementation status must reflect tested functionality rather than intended functionality.

All unresolved decisions must remain explicitly marked as unresolved until a decision is made.

**End of specification — Version 1.0**