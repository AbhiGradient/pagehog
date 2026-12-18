CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE recent_documents (
    id INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE,
    last_opened INTEGER NOT NULL,
    page_count INTEGER NOT NULL
);

CREATE INDEX idx_recent_documents_last_opened ON recent_documents (last_opened DESC);

CREATE TABLE operations (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL,
    started_at INTEGER NOT NULL,
    finished_at INTEGER,
    status TEXT NOT NULL,
    summary TEXT NOT NULL DEFAULT ''
);

CREATE TABLE nup_presets (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    json TEXT NOT NULL
);

CREATE TABLE annotation_prefs (
    tool TEXT PRIMARY KEY,
    json TEXT NOT NULL
);
