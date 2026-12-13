import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import type { ProfilePreferences, DailySuggestion } from './featureTypes';

export const featureApi = {
  getPreferences: (profileId: number) =>
    invoke<ProfilePreferences>('get_profile_preferences', { profileId }),
  savePreferences: (preferences: ProfilePreferences) =>
    invoke<void>('save_profile_preferences', { preferences }),
  updateCollection: (collectionId: number, description: string, artworkPath?: string | null) =>
    invoke<void>('update_collection_details', { collectionId, description, artworkPath }),
  addToCollection: (collectionId: number, mediaId: number) =>
    invoke<void>('add_media_to_collection', { collectionId, mediaId }),
  removeFromCollection: (collectionId: number, mediaId: number) =>
    invoke<void>('remove_media_from_collection', { collectionId, mediaId }),
  collectionMedia: (collectionId: number) =>
    invoke<DailySuggestion[]>('list_collection_media', { collectionId }),
  dailySuggestion: (profileId: number) =>
    invoke<DailySuggestion | null>('get_daily_suggestion', { profileId }),
  rerollSuggestion: (profileId: number) =>
    invoke<DailySuggestion | null>('reroll_daily_suggestion', { profileId }),
  thumbnailCandidates: (mediaId: number, ffmpegPath: string) =>
    invoke<string[]>('extract_thumbnail_candidates', { mediaId, ffmpegPath }),
  chooseThumbnail: (mediaId: number, path: string) =>
    invoke<void>('set_media_thumbnail', { mediaId, thumbnailPath: path }),
};
export const localPreviewUrl = (path: string) => convertFileSrc(path);
