# Frontend wiring checklist

The current `App.tsx` is a compact shell. Keep its existing navigation, profile flow, media grid,
watchlist, playback progress and safe media-removal UI. Wire the feature API in the appropriate
existing views as follows.

## Profile preferences
When a profile is selected, call `featureApi.getPreferences(profile.id)`. Render controls for
language, volume (0–1), subtitle/audio language, playback speed (0.25–4), autoplay, file extensions,
and primary/secondary colors. Save with `featureApi.savePreferences({...})`. Apply colors to the
application root as CSS custom properties (`--accent-primary`, `--accent-secondary`), and persist
only the HEX values in SQLite. Provide palette swatches plus native `<input type="color">`.

## Collections
For each collection, load `featureApi.collectionMedia(collection.id)`. Add controls for description
and artwork path using `updateCollection`. Add/remove media through `addToCollection` and
`removeFromCollection`. Display membership count from the returned media list. Collection
deletion already exists in the base source.

## Daily suggestion
On Home, call `featureApi.dailySuggestion(activeProfile.id)`. Render the returned media as a
suggestion card. The `rerollSuggestion` action returns a temporary alternative and intentionally
does not replace the persisted daily choice. Add the chosen item to Watchlist with the existing
`toggle_watchlist` command.

## Five-frame thumbnails
Expose a "Créer une miniature" action per video. Ask for the FFmpeg executable path (or resolve
the bundled sidecar path), then call `thumbnailCandidates(media.id, ffmpegPath)`. Show all five
candidate images using `localPreviewUrl(path)`. When selected, call `chooseThumbnail(media.id,path)`.
The original media path is never written to or modified. Store generated candidates in app data,
not beside the source video.

## Media deletion
The base project already includes a confirmation-based `remove_media` command. Keep "Retirer de
SquidCinema" as the default action. Only pass `deleteFile: true` after a second explicit confirmation.
