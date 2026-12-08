CREATE TABLE IF NOT EXISTS diary_entries (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL DEFAULT '',
    content TEXT NOT NULL DEFAULT '',
    mood TEXT NOT NULL DEFAULT 'Happy',
    entry_date TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_diary_entries_entry_date
ON diary_entries(entry_date);

CREATE INDEX IF NOT EXISTS idx_diary_entries_created_at
ON diary_entries(created_at);