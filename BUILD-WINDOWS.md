# SquidCinema 0.4.0 — Windows MSI build

Requirements: Windows 10/11 x64, Node.js 22, npm 10+, Rust stable + Cargo, and WebView2 Runtime.

```powershell
npm ci
npm run typecheck
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
npm run tauri:build -- --bundles msi
```

The installer is emitted under `src-tauri/target/release/bundle/msi/`. Distribution is MSI-only.

## FFmpeg thumbnails

Install a Windows FFmpeg build and ensure `ffmpeg.exe` is available on `PATH`. The thumbnail tool extracts five frames to SquidCinema's application-data `artwork` directory. It does not modify the source media. If FFmpeg is not installed, the app displays an actionable error.

## Release validation

Test a clean install and upgrade over an existing version; profile preference persistence; palette persistence per profile; collection create/rename/delete, description, artwork and membership; daily suggestion and reroll; thumbnail extraction and selection; safe media removal; and playback progress. Confirm the MSI is the only distributed installer artifact.
