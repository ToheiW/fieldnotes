-- Initial schema for Classes, Students, Domain Tags, and App Settings.

CREATE TABLE classes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    academic_year TEXT NOT NULL,
    archived INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE students (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    class_id INTEGER NOT NULL REFERENCES classes(id) ON DELETE RESTRICT,
    full_name TEXT NOT NULL,
    short_name TEXT NOT NULL,
    nickname TEXT,
    pronouns TEXT NOT NULL DEFAULT '',
    avatar_color TEXT NOT NULL DEFAULT 'sage',
    active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX idx_students_class_short_name
    ON students(class_id, lower(short_name));

CREATE INDEX idx_students_class_active
    ON students(class_id, active);

CREATE TABLE domain_tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    color_token TEXT NOT NULL DEFAULT 'stone'
);

CREATE UNIQUE INDEX idx_domain_tags_name
    ON domain_tags(lower(name));

CREATE TABLE app_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- Pre-seed editable starter Domain Tags.
INSERT INTO domain_tags (name, color_token) VALUES
    ('Self-Help', 'sage'),
    ('Social', 'coral'),
    ('Inquiry', 'sky'),
    ('Language', 'lavender'),
    ('Motor', 'amber'),
    ('Numeracy', 'teal');

-- Pre-seed default Coverage Radar monthly target.
INSERT INTO app_settings (key, value) VALUES
    ('coverage_radar_target', '3');
