# HomeHub Diary — Development Session Handover

**Last updated:** 9 December 2026

## 1. Project Overview

HomeHub Diary is a private, long-term personal diary application.

The application is intended to preserve personal diary entries for 10–20 years or longer.

Initial users:
- One personal profile.
- One independent profile for the user's wife.

Each profile must have its own password, encryption key and private archive.

Profiles must not share diary entries automatically.

## 2. Development Approach

The developer is a beginner and prefers step-by-step mentoring.

Follow these development rules:

1. Work on one small task at a time.
2. Explain what a proposed change does before asking the developer to make it.
3. Avoid large code dumps.
4. Provide exact file paths and commands.
5. Explain where code should be inserted or replaced.
6. Allow the developer to make the change.
7. Ask the developer to run the application or tests.
8. Review errors before proceeding.
9. Do not assume a change succeeded without confirmation.
10. Keep explanations factual and technically accurate.
11. Do not embellish feature status.
12. Do not introduce architectural changes without discussing them first.

The preferred workflow is:

**Understand → Plan → Small change → Test → Verify → Document → Commit.**

## 3. Repository and Development Environment

### GitHub

Repository:

https://github.com/sachi1325/homehub-diary

Main branch:

`main`

The initial local project has been pushed successfully.

GitHub CLI is installed and authenticated on the developer's Mac.

### Local project path

```text
/Users/swastisaxena/development/home-hub-diary/homehub-diary
```

### Development environment

| Component | Version / Environment |
|---|---|
| Operating system | macOS 26.2 |
| Hardware | Apple Silicon |
| Architecture | arm64 |
| Node.js | 26.14.0 |
| npm | 11.21.3 |
| Rust | 1.100.1 |
| Cargo | 1.100.1 |
| Git | 2.50.1 |
| Editor | Visual Studio Code |
| Xcode Command Line Tools | Installed |

### Run the application

From the project directory:

```bash
npm run tauri dev
```

### Run Rust tests

From the project directory:

```bash
cd src-tauri
cargo test
```

Return to the project root with:

```bash
cd ..
```

## 4. Technology Architecture

### Desktop application

- Tauri 2.
- React.
- TypeScript.
- Rust backend.
- SQLite local database.
- rusqlite database access.
- Tiptap rich-text editor.

### Encryption

- XChaCha20-Poly1305.
- Argon2id.
- Random 32-byte profile data encryption key.
- Random 24-byte encryption nonce.
- UUID v4 identifiers.
- Rust-side profile key storage.

### Main architectural principle

The frontend is responsible for presentation and user interaction.

Rust handles:
- Database operations.
- Encryption and decryption.
- Password-derived key operations.
- Profile key management.
- Import and export processing.

The frontend must not receive raw profile encryption keys.

## 5. Important Source-Code Structure

```text
homehub-diary/
├── src/
│   ├── components/
│   │   ├── Calendar.tsx
│   │   ├── DiaryEditor.tsx
│   │   ├── EntryList.tsx
│   │   ├── RichTextEditor.tsx
│   │   ├── Sidebar.tsx
│   │   └── profiles/
│   │       ├── CreateProfile.tsx
│   │       ├── ProfileSelector.tsx
│   │       └── UnlockProfile.tsx
│   ├── database/
│   │   ├── db.ts
│   │   └── export.ts
│   ├── pages/
│   │   ├── AllEntries.tsx
│   │   ├── Dashboard.tsx
│   │   ├── ProfilesPage.tsx
│   │   └── Welcome.tsx
│   ├── types/
│   │   └── diary.ts
│   ├── App.tsx
│   └── main.tsx
│
└── src-tauri/
    ├── migrations/
    └── src/
        ├── archive/
        ├── commands/
        ├── crypto/
        ├── data_transfer/
        ├── database/
        ├── commands_backup.rs
        ├── lib.rs
        └── main.rs
```

This is a reference structure. Always inspect the current repository before making changes.

## 6. Important Implementation Details

### Diary storage

Diary entries are serialized and encrypted before being stored.

The database stores:
- Entry ID.
- Profile ID.
- Record format version.
- Nonce.
- Encrypted data.

The diary entry structure currently includes:

```rust
pub struct DiaryEntry {
    pub id: String,
    pub title: String,
    pub mood: String,
    pub content: String,
    pub entry_date: String,
    pub created_at: String,
    pub updated_at: String,
}
```

### Encryption associated data

The current AAD format binds an encrypted entry to its profile and entry identifiers.

```text
HomeHubDiary:Entry:v1
```

The complete AAD includes length-prefixed profile ID and entry ID values.

When importing entries into another profile:
- Generate new entry IDs.
- Encrypt with the destination profile key.
- Generate AAD using the destination profile ID and new entry ID.

Do not reuse the original encrypted payload under a different profile ID.

### Rich-text storage

Tiptap JSON is serialized and stored inside the encrypted entry content.

Plain-text content is also supported.

### Multiple Mood Tracking

Implemented in `src/components/DiaryEditor.tsx`.

- Multiple predefined moods can be selected using checkboxes.
- Users can add custom moods through free-text input.
- Individual moods can be removed.
- Feelings Wheel link:
  https://www.feelingswheel.com/
- Moods are saved as a comma-separated string in the existing
  database `mood` field.
- Existing single-mood entries remain compatible.
- Editing and reopening entries preserves mood selections.
- No database migration was required.

Known limitation:

- Custom mood names containing commas are not reliably supported.

### Loading entries

The application currently loads entries in batches of 100 after profile unlock.

The reusable frontend helper is:

```tsx
async function loadProfileEntries(profileId: string) {
  const totalEntries = await getDiaryEntryCount(profileId);
  const entries: DiaryEntry[] = [];

  for (let offset = 0; offset < totalEntries; offset += 100) {
    const page = await getDiaryEntries(profileId, 100, offset);
    entries.push(...page);
  }

  setSavedEntries(entries);
}
```

### Import and export

The JSON export is readable and contains decrypted diary entries.

It is not an encrypted backup.

The import process:
- Checks format and version.
- Generates new IDs.
- Encrypts entries for the destination profile.
- Uses a database transaction.
- Refreshes the application state after import.

## 7. Agreed Security Decisions

The following decisions have been agreed in design discussions.

| Decision | Agreed approach |
|---|---|
| Profile encryption key | Separate random 32-byte DEK per profile |
| Record encryption | XChaCha20-Poly1305 |
| Password derivation | Argon2id |
| New-device authentication | Password OR recovery code |
| Recovery-code usage | Reusable until explicitly regenerated |
| NAS key storage | Store password-wrapped and recovery-wrapped DEK |
| NAS plaintext key access | Never permitted |
| Recovery regeneration | New code invalidates the old code |

### Password changes

Changing a password should rewrap the existing DEK.

It should not require re-encrypting all diary entries.

### Recovery-code regeneration

The intended process:

1. Authenticate the user.
2. Generate a new recovery code.
3. Derive the recovery wrapping key.
4. Wrap the existing DEK.
5. Persist and verify the new wrapper.
6. Invalidate the previous recovery wrapper.

Do not store plaintext recovery codes or log them.

### Lost credentials

If both the password and recovery code are lost, encrypted diary data cannot be recovered under the agreed end-to-end encryption design.

This limitation must be communicated clearly to users.

### Security decisions still requiring work

- Recovery-code entropy and derivation review.
- Key rotation.
- NAS rollback protection.
- Local device key protection.
- Secure key clearing from memory.
- Metadata visibility.
- Full security audit.

## 8. NAS and Synchronization Architecture

The intended architecture is:

```text
Desktop Client
     |
     | Encrypted records / API
     |
NAS Synchronization Service
     |
     | Encrypted storage
     |
Central Database
```

Important requirements:

- Every device maintains its own local database.
- The application must work offline.
- The NAS is a synchronization coordinator and central encrypted storage location.
- The desktop application remains a permanent client.
- The NAS service is a separate component.
- Clients communicate with the service through an API.
- Clients must not directly open a shared database file.
- NAS must not receive plaintext DEKs.
- Remote access should use a private network such as Tailscale.
- Do not expose database or administration ports publicly.

### Storage options not finalized

- SQLite for local storage.
- IndexedDB for browser storage, if browser support is developed.
- PostgreSQL on the NAS behind an API.
- CouchDB/PouchDB remains an alternative worth evaluating.

The central database and synchronization technology have not been selected.

## 9. Deletion, Conflicts and Backups

### Deletion

The intended direction is that deleting an entry on one client should not automatically and permanently delete it everywhere.

A server-authorized deletion and retention process is preferred.

NAS Trash and retention behaviour need a formal design.

### Conflict handling

Not finalized.

The last discussion considered three possibilities:

- Preserve both versions and ask the user to resolve the conflict.
- Automatically keep the most recently modified version.
- Keep the latest active version while retaining the other version in conflict history.

No final selection has been made.

### Backups

Backup and synchronization are separate systems.

The future backup system must include:
- Independent backups.
- Retention policy.
- Restore process.
- Restore testing.

A backup must not be considered reliable until restoration has been tested.

## 10. Known Technical Limitations

- Backend diary query currently orders by UUID rather than chronological entry date.
- Frontend pagination is implemented, but backend chronological pagination needs improvement.
- Search is not implemented.
- Favourites are not implemented.
- Archive is not implemented.
- Attachments are not implemented.
- Recovery unlock is incomplete.
- Password change is not implemented.
- Recovery-code regeneration is not implemented.
- NAS synchronization is not implemented.
- Conflict resolution is not implemented.
- Backup and restoration are not implemented.
- Rollback protection is not implemented.

The implementation-status document is the detailed source for feature completion.

## 11. Immediate Development Priorities

Continue in this order unless the developer changes priorities.

### Priority 1 — Complete architecture review

Continue the NAS synchronization and security design review.

The next unresolved decision is conflict handling.

Do not implement NAS synchronization before resolving:
- Conflict policy.
- Deletion semantics.
- Record versioning.
- Rollback detection.
- Offline-device behaviour.

### Priority 2 — Backup and restore design

Define:
- What is backed up.
- Whether backups contain encrypted data only.
- Backup frequency.
- Retention.
- Recovery after NAS failure.
- Recovery after device loss.
- Restore testing.

### Priority 3 — Update design documentation

Update DESIGN.md with the final decisions.

Keep IMPLEMENTATION_STATUS.md aligned with actual code.

### Priority 4 — Return to application development

Once architecture decisions are documented, select the next small application feature.

Do not start several major features simultaneously.

## 12. Documentation Rules

Maintain three authoritative documents:

### DESIGN.md
Product requirements, architecture, security decisions and roadmap.

### IMPLEMENTATION_STATUS.md
What is implemented, tested, partially implemented and pending.

### SESSION_HANDOVER.md
Development environment, source structure, development workflow, known issues and immediate next steps.

When a decision changes:
1. Update DESIGN.md.
2. Update SESSION_HANDOVER.md if the next steps change.
3. Record implementation changes in IMPLEMENTATION_STATUS.md.

## 13. Instructions for the Next Development Session

Before changing code:

1. Read all three documentation files.
2. Inspect the current GitHub repository.
3. Confirm the current branch and latest commit.
4. Inspect the relevant source files.
5. Confirm the actual implementation status.
6. Identify the next unresolved task.

Do not assume this document is more current than the code.

Ask the developer one focused question at a time when a design decision is needed.

Do not silently invent missing decisions or claim that planned functionality already exists.

The objective is to build HomeHub Diary incrementally, with maintainable code, explicit architectural decisions and tested functionality.