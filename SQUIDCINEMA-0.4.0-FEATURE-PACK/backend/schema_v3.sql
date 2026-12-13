-- SquidCinema schema v3 — idempotent migration
CREATE TABLE IF NOT EXISTS profile_preferences (
  profile_id INTEGER PRIMARY KEY REFERENCES profiles(id) ON DELETE CASCADE,
  language TEXT NOT NULL DEFAULT 'fr',
  volume REAL NOT NULL DEFAULT 1.0 CHECK(volume >= 0 AND volume <= 1),
  subtitle_language TEXT NOT NULL DEFAULT 'auto',
  audio_language TEXT NOT NULL DEFAULT 'auto',
  playback_speed REAL NOT NULL DEFAULT 1.0 CHECK(playback_speed BETWEEN 0.25 AND 4.0),
  autoplay INTEGER NOT NULL DEFAULT 1,
  show_file_extensions INTEGER NOT NULL DEFAULT 0,
  primary_color TEXT NOT NULL DEFAULT '#8B5CF6',
  secondary_color TEXT NOT NULL DEFAULT '#22D3EE',
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE IF NOT EXISTS collection_details (
  collection_id INTEGER PRIMARY KEY REFERENCES collections(id) ON DELETE CASCADE,
  description TEXT NOT NULL DEFAULT '',
  artwork_path TEXT
);
CREATE TABLE IF NOT EXISTS collection_media (
  collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
  media_id INTEGER NOT NULL REFERENCES media_items(id) ON DELETE CASCADE,
  added_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY(collection_id, media_id)
);
CREATE TABLE IF NOT EXISTS daily_suggestions (
  profile_id INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  suggestion_date TEXT NOT NULL,
  media_id INTEGER NOT NULL REFERENCES media_items(id) ON DELETE CASCADE,
  PRIMARY KEY(profile_id, suggestion_date)
);
CREATE TABLE IF NOT EXISTS media_artwork (
  media_id INTEGER PRIMARY KEY REFERENCES media_items(id) ON DELETE CASCADE,
  thumbnail_path TEXT NOT NULL,
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
INSERT OR IGNORE INTO schema_migrations(version) VALUES(3);
