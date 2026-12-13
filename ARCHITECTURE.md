# SquidCinema architecture — 0.1.0

## Product boundaries

SquidCinema is an independent desktop application. It does not share runtime code or release artifacts with SquidLauncher.

## Layers

1. **React presentation layer** — screens, navigation, profile selector, translations and design system.
2. **Tauri command boundary** — narrow, typed frontend-to-Rust operations.
3. **Rust application layer** — profile, library, scanner, metadata, playback and backup modules (introduced incrementally).
4. **Persistence layer** — SQLite for structured application data; local filesystem for cached artwork, logs and backups.
5. **Media layer** — planned mpv/libmpv playback and FFmpeg-based media inspection/transcoding tasks where licensing and distribution permit.

## 0.1.0 implemented commands

- `list_profiles`: returns local profile records.
- `create_profile`: validates and creates a local profile.

## Data principles

- Original media files remain in their existing folders.
- The application database and cache live in the per-user application data directory.
- Removing an application profile must not remove media files.
- Destructive library cleanup must be explicit and recoverable.
- Database schema changes must be delivered as versioned migrations.

## Security principles

- Do not store profile PINs in plaintext. PIN setup is not implemented in 0.1.0.
- External metadata providers and plugins must be treated as untrusted inputs.
- Plugin permissions, signature/trust policy and API key storage must be designed before enabling third-party plugin execution.
- Do not use unrestricted filesystem access from the frontend; expose scoped Rust commands instead.
