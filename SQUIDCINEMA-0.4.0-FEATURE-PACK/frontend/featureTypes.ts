export type ProfilePreferences = {
  profileId: number; language: 'fr' | 'en'; volume: number;
  subtitleLanguage: string; audioLanguage: string; playbackSpeed: number;
  autoplay: boolean; showFileExtensions: boolean;
  primaryColor: string; secondaryColor: string;
};
export type CollectionDetails = { description: string; artworkPath?: string | null };
export type ThumbnailCandidate = { path: string; previewUrl: string };
export type DailySuggestion = { id: number; path: string; title: string; category: string; extension: string };
