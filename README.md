# SquidCinema

A local-first media center by Squid Software.

## Development

Requirements: Node.js 20+, npm 10+, Rust stable, and the Tauri Windows prerequisites (Microsoft C++ Build Tools and WebView2).

```powershell
npm ci
npm run tauri:dev
```

## Production build

```powershell
npm run typecheck
npm run tauri:build
```

## Version 0.2.0

This release adds SQLite-backed local media indexing, folder scanning, per-profile watchlists and collections, profile management, library statistics, and functional navigation.

### Adding media

Open Settings or Home, choose **Add media folder**, select a category (or automatic detection), and enter the full Windows folder path. The scanner indexes common video and audio formats recursively. It does not move or modify original files.

### Current limitations

- Movie/show identification is currently folder-category based; automatic title/episode metadata matching is not implemented yet.
- The integrated playback engine, playback progress, PIN verification, parental restrictions, and collection-to-media assignment are not implemented yet.
- Folder paths are entered manually in this release.
