# Changelog

## 0.4.0 — Personalization Update
- Ajout de la suppression individuelle des médias depuis leur carte.
- Deux choix explicites : retirer de SquidCinema en conservant le fichier, ou supprimer aussi le fichier original du disque.
- Suppression des références SQLite associées (watchlist et progression) grâce aux clés étrangères.
- Distribution Windows configurée pour produire uniquement un installateur MSI.

## 0.3.0 — Video Playback
- Lecteur vidéo intégré WebView avec sauvegarde de progression.
- Bibliothèque locale et watchlist.

## 0.4.0 — Personalization Update

- Added profile-specific preferences persisted in SQLite: language, default volume, subtitle/audio language, playback speed, autoplay, and primary/secondary UI colors.
- Added color picker controls and preset palette in Settings.
- Added Home daily media suggestion with a temporary alternate pick and Watchlist action.
- Expanded collections with rename, description, custom artwork path, media membership, and membership display.
- Added five-frame video thumbnail extraction through FFmpeg, candidate selection, local storage, and poster display in the media grid.
- Kept media removal confirmation with source-file retention as the default choice.
- Added SQLite schema migration v3 and Tauri commands for the new features.
- Windows distribution remains MSI-only.

### Runtime note
FFmpeg must be installed and available on PATH for thumbnail extraction. The app reports a clear error when FFmpeg is unavailable. Original media files are never modified by thumbnail generation.
