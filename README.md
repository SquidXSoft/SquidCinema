# SquidCinema 0.1.0

**Your entertainment. Your universe.**  
A local-first media center by Squid Software.

## 0.1.0 Foundation scope

This initial source release establishes the independent Tauri 2 + React + TypeScript + Rust application, the original dark interface, bilingual (French/English) profile selector, and a local SQLite profile store.

Included in this foundation:
- Independent application identifier: `com.squidsoftware.squidcinema`
- Windows 10/11 x64 target
- React + TypeScript + Vite frontend
- Rust/Tauri 2 backend
- SQLite database initialized in the app data directory
- Profile listing and profile creation commands
- French/English interface toggle
- Original SquidCinema dark visual identity
- Initial navigation shell for future media modules

Not implemented yet: media folder scanning, movie/TV metadata providers, playback engines, music library, backup/restore, parental PIN enforcement, update checking, and installer signing. These are planned milestones, not claimed as working features in 0.1.0.

## Requirements

- Windows 10 or Windows 11, 64-bit
- Node.js 20 or later and npm
- Rust stable toolchain
- Microsoft C++ Build Tools (MSVC)
- WebView2 Runtime
- NSIS (for the Windows installer target)

Tauri's Windows prerequisites: https://tauri.app/start/prerequisites/

## Development

```powershell
npm install
npm run tauri dev
```

Frontend-only preview (the profile database requires the Tauri runtime):

```powershell
npm run dev
```

## Build

```powershell
npm run tauri build
```

The Windows NSIS installer is generated under:

`src-tauri/target/release/bundle/nsis/`

## Data location

The application stores its SQLite database under Tauri's platform-specific application data directory, in a `database/squidcinema.db` subfolder. Media files are not copied, moved, or modified by this foundation build.

## Project structure

```text
src/                 React UI, modules, translations and styles
src-tauri/src/       Rust commands, database and application entry point
src-tauri/           Tauri configuration and Rust dependencies
assets/              App assets
```

## License and third-party notices

SquidCinema is a Squid Software project. Third-party dependencies retain their respective licenses. Before public distribution, complete a dependency/license audit and add the final product license and notices.
