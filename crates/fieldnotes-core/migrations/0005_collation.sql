-- Per-Student monthly Collation Groups (Progressions & Duplicate Clusters)
-- and durable teacher un-fold / removal override markers.

CREATE TABLE collation_groups (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    student_id INTEGER NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    month TEXT NOT NULL,
    group_type TEXT NOT NULL CHECK (group_type IN ('progression', 'duplicate_cluster')),
    summary_text TEXT,
    teacher_edited INTEGER NOT NULL DEFAULT 0 CHECK (teacher_edited IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_collation_groups_student_month
    ON collation_groups(student_id, month);

CREATE TABLE collation_group_observations (
    group_id INTEGER NOT NULL REFERENCES collation_groups(id) ON DELETE CASCADE,
    observation_id INTEGER NOT NULL REFERENCES observations(id) ON DELETE CASCADE,
    student_id INTEGER NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    month TEXT NOT NULL,
    PRIMARY KEY (group_id, observation_id),
    UNIQUE (student_id, month, observation_id)
);

CREATE INDEX idx_collation_group_obs_obs
    ON collation_group_observations(observation_id, student_id, month);

CREATE TABLE collation_observation_overrides (
    student_id INTEGER NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    month TEXT NOT NULL,
    observation_id INTEGER NOT NULL REFERENCES observations(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    PRIMARY KEY (student_id, month, observation_id)
);
