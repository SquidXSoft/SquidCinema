# SquidCinema Architecture

## Frontend
React + TypeScript + Vite. The navigation sections are connected to library/profile/settings views.

## Backend
Tauri 2 commands in Rust. SQLite stores profiles, library folders, indexed media, watchlists and collections.

## Scanner
Recursive filesystem scanner for common video and audio extensions. It indexes paths and basic file names; it does not modify original media. Folder category can be selected at import.

## Data
Database lives in the Tauri app data directory under `database/squidcinema.db`. Original media stays in its source folders.
