# Windows MSI build

Run on a Windows 10/11 x64 machine or GitHub Actions Windows runner:

```powershell
npm ci
npm run typecheck
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
npm run tauri:build -- --bundles msi
```

The Tauri config already targets MSI only. Verify that the output exists under
`src-tauri/target/release/bundle/msi/`. Test install, launch, media import, playback, DB migration,
thumbnail extraction with the bundled FFmpeg executable, and uninstall behavior.

FFmpeg is an external runtime dependency unless you bundle a Windows sidecar. For redistribution,
bundle a licensed FFmpeg build and include its notices. Never assume a system FFmpeg installation.
