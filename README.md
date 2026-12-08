# HomeHub Diary

A private, local-first personal diary application built with Tauri, React, TypeScript, Rust and SQLite.

HomeHub Diary is being developed as a long-term personal diary and archive. The current development target is macOS.

## Project Status

**Active development — early stage**

The current application includes:

- Multiple independent password-protected profiles.
- Encrypted diary entry storage.
- Rich-text diary editor.
- Calendar-based entry navigation.
- Dashboard and paginated entry list.
- JSON diary export and import.
- Local SQLite database.

Features such as NAS synchronization, attachments, complete recovery workflows and automated backups are planned but not yet implemented.

See [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) for the current implementation status.

## Technology Stack

| Component | Technology |
|---|---|
| Desktop framework | Tauri 2 |
| Frontend | React |
| Language | TypeScript |
| Backend | Rust |
| Local database | SQLite |
| Database library | rusqlite |
| Rich-text editor | Tiptap |
| Encryption | XChaCha20-Poly1305 |
| Password derivation | Argon2id |

## Requirements — macOS

The current development environment uses an Apple Silicon Mac.

You will need:

- macOS
- Node.js and npm
- Rust and Cargo
- Xcode Command Line Tools
- Visual Studio Code (recommended)

The following installation instructions use Homebrew for macOS dependencies.

## 1. Install Homebrew

If Homebrew is not already installed, open Terminal and run:

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
```

Follow the installation instructions shown in Terminal.

Verify:

```bash
brew --version
```

## 2. Install Node.js

Install Node.js using Homebrew:

```bash
brew install node
```

Verify the installation:

```bash
node --version
npm --version
```

The project was developed using Node.js 26.14.0 and npm 11.21.3.

## 3. Install Rust

Install Rust using rustup:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the installation instructions.

Load the Rust environment in the current terminal:

```bash
source "$HOME/.cargo/env"
```

Verify:

```bash
rustc --version
cargo --version
```

## 4. Install Xcode Command Line Tools

Run:

```bash
xcode-select --install
```

Follow the macOS installation prompt.

Verify:

```bash
xcode-select -p
```

## 5. Install Tauri macOS dependencies

Tauri development on macOS requires Apple's development tools and WebKit support.

The system WebKit framework is provided by macOS. No separate WebKit installation is required.

Install the Rust target if it is not already available:

```bash
rustup target add aarch64-apple-darwin
```

For Intel Macs, use:

```bash
rustup target add x86_64-apple-darwin
```

## 6. Clone the Repository

Open Terminal and navigate to the directory where you want to keep your development projects.

For example:

```bash
mkdir -p ~/development
cd ~/development
```

Clone the repository:

```bash
git clone https://github.com/sachi1325/homehub-diary.git
```

Enter the project directory:

```bash
cd homehub-diary
```

## 7. Install Project Dependencies

Install the JavaScript dependencies:

```bash
npm install
```

Rust dependencies are resolved through Cargo when the Tauri application is built or run.

## 8. Run the Application

Start the application in development mode:

```bash
npm run tauri dev
```

The first run may take longer because Rust dependencies and the application need to be compiled.

Once compilation completes, the HomeHub Diary desktop application should open.

## 9. Run Tests

### Rust tests

From the project root:

```bash
cd src-tauri
cargo test
```

Return to the project root:

```bash
cd ..
```

### Frontend build check

Run:

```bash
npm run build
```

This checks the frontend TypeScript and production build process as configured by the project.

## Development Using Visual Studio Code

Visual Studio Code is the recommended editor.

Open the project:

```bash
code .
```

If the `code` command is unavailable, open Visual Studio Code and select:

**File → Open Folder → homehub-diary**

Recommended extensions are listed in:

`.vscode/extensions.json`

## Project Structure

```text
homehub-diary/
├── src/
│   ├── components/
│   ├── database/
│   ├── pages/
│   ├── types/
│   └── App.tsx
│
├── src-tauri/
│   ├── migrations/
│   └── src/
│       ├── commands/
│       ├── crypto/
│       ├── data_transfer/
│       ├── database/
│       └── lib.rs
│
├── public/
├── package.json
├── package-lock.json
├── README.md
├── DESIGN.md
├── IMPLEMENTATION_STATUS.md
└── SESSION_HANDOVER.md
```

The structure may evolve during development.

## Data and Security Notes

- Diary entries are encrypted before being stored in the local SQLite database.
- Profile encryption keys are managed by the Rust backend.
- The frontend does not directly receive raw profile encryption keys.
- JSON exports contain readable, decrypted diary content.
- JSON exports should be stored securely and must not be committed to Git.
- Recovery functionality is not yet complete.
- The current application has not undergone a formal security audit.

**Important:** This is an actively developed application. Do not rely on it as the sole storage location for important personal records. Maintain independent backups of any data you need to preserve.

## Git Workflow

To download the latest changes:

```bash
git pull
```

After making and testing code changes:

```bash
git add .
git commit -m "Describe your changes"
git push
```

Before committing, check the staged files:

```bash
git status
```

Do not commit:
- Local databases.
- Diary JSON exports.
- Passwords or recovery codes.
- Environment files containing secrets.
- Private keys or credentials.

The repository includes `.gitignore` rules for common local and sensitive files. Always inspect new files before committing.

## Documentation

The following documents describe the project:

| Document | Purpose |
|---|---|
| [DESIGN.md](DESIGN.md) | Product requirements, architecture and design decisions |
| [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) | Implemented, tested and pending functionality |
| [SESSION_HANDOVER.md](SESSION_HANDOVER.md) | Development setup and instructions for continuing work |

## Planned Platforms

Current development priority:

1. macOS desktop application.
2. Windows desktop application.
3. Linux desktop application.
4. Android and iOS applications.
5. Optional browser access.

NAS synchronization and multi-device support are planned future capabilities.

## License

No open-source license has been selected yet.

Unless and until a license is added, the repository should be treated as an all-rights-reserved project. Do not assume permission to redistribute or reuse its code.