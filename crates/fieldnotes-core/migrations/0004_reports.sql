-- Monthly Reports and per-Report Used Observation links.

CREATE TABLE reports (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    student_id INTEGER NOT NULL REFERENCES students(id) ON DELETE RESTRICT,
    month TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'todo' CHECK (status IN ('todo', 'draft', 'done')),
    draft_text TEXT NOT NULL DEFAULT '',
    teacher_edited INTEGER NOT NULL DEFAULT 0 CHECK (teacher_edited IN (0, 1)),
    updated_at TEXT NOT NULL,
    UNIQUE (student_id, month)
);

CREATE INDEX idx_reports_month_student
    ON reports(month, student_id);

CREATE TABLE report_observations (
    report_id INTEGER NOT NULL REFERENCES reports(id) ON DELETE CASCADE,
    observation_id INTEGER NOT NULL REFERENCES observations(id) ON DELETE CASCADE,
    PRIMARY KEY (report_id, observation_id)
);

CREATE INDEX idx_report_observations_observation
    ON report_observations(observation_id, report_id);
