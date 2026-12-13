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

## Version 0.3.0

This release adds SQLite-backed local media indexing, folder scanning, per-profile watchlists and collections, profile management, library statistics, and functional navigation.

### Adding media

Open Settings or Home, choose **Add media folder**, select a category (or automatic detection), and enter the full Windows folder path. The scanner indexes common video and audio formats recursively. It does not move or modify original files.

### Current limitations

- Movie/show identification is currently folder-category based; automatic title/episode metadata matching is not implemented yet.
- The integrated playback engine, playback progress, PIN verification, parental restrictions, and collection-to-media assignment are not implemented yet.
- Folder paths are entered manually in this release.


## Integrated playback (0.3.0)
SquidCinema now includes an in-app HTML5 video player backed by the Windows WebView2 media pipeline. Playback position is saved per profile and restored when the same item is opened again. The player supports formats and codecs available to WebView2 on the target Windows installation; MP4 with H.264 video and AAC audio is the safest baseline. MKV/AVI containers and some codecs may not be supported by WebView2 yet.

Windows packaging targets the MSI installer. Build with `npm ci`, `npm run typecheck`, then `npm run tauri:build` on Windows with the Tauri/WiX prerequisites installed.
