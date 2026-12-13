# SquidCinema 0.4.0 — Feature integration pack

This pack is intended to be copied into the SquidCinema Tauri 2 + React/TypeScript project.
It is an integration layer, not a compiled Windows installer. The existing source archive did
not contain a complete 0.4.0 implementation, so these files provide the missing feature
contracts, SQLite migration, Rust command implementations and React integration reference.

## Included
- Persistent per-profile preferences and theme colors (SQLite).
- Collection descriptions, artwork and membership (SQLite).
- Daily suggestion selection per profile, with temporary reroll and Watchlist action.
- Five-frame thumbnail workflow using FFmpeg (Rust command; user selects a generated frame).
- Safe media removal: library-only by default; permanent file deletion is explicit.
- MSI-only Tauri bundling guidance.

## Apply
1. Copy `backend/feature_commands.rs` into `src-tauri/src/commands/feature_commands.rs`.
2. Add `pub mod feature_commands;` to `src-tauri/src/commands/mod.rs` (or `commands.rs` if that is your module layout).
3. Apply `backend/schema_v3.sql` to the SQLite database during initialization. The SQL uses `CREATE TABLE IF NOT EXISTS` and is safe to re-run.
4. Add the command names listed in `backend/REGISTER_COMMANDS.txt` to `tauri::generate_handler![]`.
5. Copy `frontend/featureApi.ts` and `frontend/featureTypes.ts` into `src/features/squidcinema04/`.
6. Follow `docs/FRONTEND_WIRING.md` to connect your existing UI components.
7. Ensure FFmpeg is available to the app (bundled sidecar or configured executable path). Do not assume it is installed on every Windows PC.
8. Run `npm ci`, `npm run typecheck`, `npm run build`, then `cargo check` and `cargo tauri build --bundles msi` on Windows.

## Important
- The generated thumbnail workflow never modifies the source video.
- `remove_media` defaults to keeping the source file. Permanent deletion is a separate explicit choice.
- Daily suggestions are stable per profile/day. "Another suggestion" is a temporary reroll and does not overwrite the daily pick.
- This pack does not claim a successful build. A real Windows MSI must be produced and tested on a Windows runner.
