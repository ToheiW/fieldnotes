-- Unsorted Inbox Items captured without assigned Students.

CREATE TABLE inbox_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    class_id INTEGER NOT NULL REFERENCES classes(id) ON DELETE RESTRICT,
    raw_text TEXT NOT NULL,
    source TEXT NOT NULL CHECK (source IN ('quick_capture', 'manual_paste', 'mcp')),
    captured_at TEXT NOT NULL,
    resolved_at TEXT
);

CREATE INDEX idx_inbox_items_class_resolved_captured
    ON inbox_items(class_id, resolved_at, captured_at DESC, id DESC);
