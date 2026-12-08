-- Observations, Student links, and Domain Tag links.

CREATE TABLE observations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    class_id INTEGER NOT NULL REFERENCES classes(id) ON DELETE RESTRICT,
    raw_text TEXT NOT NULL,
    is_quote INTEGER NOT NULL DEFAULT 0 CHECK (is_quote IN (0, 1)),
    is_milestone INTEGER NOT NULL DEFAULT 0 CHECK (is_milestone IN (0, 1)),
    starred INTEGER NOT NULL DEFAULT 0 CHECK (starred IN (0, 1)),
    context_text TEXT,
    observed_at TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_observations_class_observed_at
    ON observations(class_id, observed_at DESC, id DESC);

CREATE TABLE observation_students (
    observation_id INTEGER NOT NULL REFERENCES observations(id) ON DELETE CASCADE,
    student_id INTEGER NOT NULL REFERENCES students(id) ON DELETE RESTRICT,
    PRIMARY KEY (observation_id, student_id)
);

CREATE INDEX idx_observation_students_student
    ON observation_students(student_id, observation_id);

CREATE TABLE observation_domain_tags (
    observation_id INTEGER NOT NULL REFERENCES observations(id) ON DELETE CASCADE,
    domain_tag_id INTEGER NOT NULL REFERENCES domain_tags(id) ON DELETE CASCADE,
    PRIMARY KEY (observation_id, domain_tag_id)
);

CREATE INDEX idx_observation_domain_tags_tag
    ON observation_domain_tags(domain_tag_id, observation_id);
