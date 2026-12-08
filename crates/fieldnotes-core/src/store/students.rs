use rusqlite::{OptionalExtension, TransactionBehavior, params};

use crate::error::CoreError;
use crate::store::Store;
use crate::types::{
    ClassId, CreateStudent, Student, StudentId, UpdateStudent, UpsertStudent, now_utc_rfc3339,
};

const DEFAULT_AVATAR_COLOR: &str = "sage";

impl Store {
    pub fn list_students(
        &self,
        class_id: ClassId,
        include_inactive: bool,
    ) -> Result<Vec<Student>, CoreError> {
        let sql = if include_inactive {
            "SELECT id, class_id, full_name, short_name, nickname, pronouns, avatar_color, active, created_at, updated_at
             FROM students
             WHERE class_id = ?1
             ORDER BY active DESC, lower(short_name) ASC, id ASC"
        } else {
            "SELECT id, class_id, full_name, short_name, nickname, pronouns, avatar_color, active, created_at, updated_at
             FROM students
             WHERE class_id = ?1 AND active = 1
             ORDER BY lower(short_name) ASC, id ASC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map(params![class_id.get()], map_student)?;
        let mut students = Vec::new();
        for row in rows {
            students.push(row?);
        }
        Ok(students)
    }

    pub fn get_student(&self, id: StudentId) -> Result<Student, CoreError> {
        self.conn
            .query_row(
                "SELECT id, class_id, full_name, short_name, nickname, pronouns, avatar_color, active, created_at, updated_at
                 FROM students
                 WHERE id = ?1",
                params![id.get()],
                map_student,
            )
            .optional()?
            .ok_or(CoreError::NotFound {
                entity: "student",
                id: id.get(),
            })
    }

    pub fn create_student(&mut self, input: &CreateStudent) -> Result<Student, CoreError> {
        self.get_class(input.class_id)?;
        let full_name = normalize_required(&input.full_name, "full_name")?;
        let short_name = normalize_required(&input.short_name, "short_name")?;
        let nickname = normalize_optional(input.nickname.as_deref());
        let pronouns = input.pronouns.trim().to_owned();
        let avatar_color = normalize_avatar_color(&input.avatar_color);
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let insert_res = tx.execute(
            "INSERT INTO students (class_id, full_name, short_name, nickname, pronouns, avatar_color, active, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?8)",
            params![
                input.class_id.get(),
                full_name,
                short_name,
                nickname,
                pronouns,
                avatar_color,
                now,
                now
            ],
        );
        if let Err(err) = insert_res {
            return Err(map_student_unique_error(err, input.class_id, &short_name));
        }
        let id = StudentId::new(tx.last_insert_rowid());
        tx.commit()?;
        self.get_student(id)
    }

    pub fn update_student(
        &mut self,
        id: StudentId,
        input: &UpdateStudent,
    ) -> Result<Student, CoreError> {
        let existing = self.get_student(id)?;
        let full_name = normalize_required(&input.full_name, "full_name")?;
        let short_name = normalize_required(&input.short_name, "short_name")?;
        let nickname = normalize_optional(input.nickname.as_deref());
        let pronouns = input.pronouns.trim().to_owned();
        let avatar_color = normalize_avatar_color(&input.avatar_color);
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let update_res = tx.execute(
            "UPDATE students
             SET full_name = ?1, short_name = ?2, nickname = ?3, pronouns = ?4, avatar_color = ?5, updated_at = ?6
             WHERE id = ?7",
            params![
                full_name,
                short_name,
                nickname,
                pronouns,
                avatar_color,
                now,
                id.get()
            ],
        );
        if let Err(err) = update_res {
            return Err(map_student_unique_error(
                err,
                existing.class_id,
                &short_name,
            ));
        }
        tx.commit()?;
        self.get_student(id)
    }

    pub fn set_student_active(
        &mut self,
        id: StudentId,
        active: bool,
    ) -> Result<Student, CoreError> {
        let now = now_utc_rfc3339()?;
        let active_flag: i64 = i64::from(active);

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let updated = tx.execute(
            "UPDATE students SET active = ?1, updated_at = ?2 WHERE id = ?3",
            params![active_flag, now, id.get()],
        )?;
        if updated == 0 {
            return Err(CoreError::NotFound {
                entity: "student",
                id: id.get(),
            });
        }
        tx.commit()?;
        self.get_student(id)
    }

    /// Creates or updates students within `class_id` keyed by case-insensitive `short_name`.
    pub fn upsert_students(
        &mut self,
        class_id: ClassId,
        inputs: &[UpsertStudent],
    ) -> Result<Vec<Student>, CoreError> {
        self.get_class(class_id)?;
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut upserted_ids = Vec::with_capacity(inputs.len());

        for input in inputs {
            let full_name = normalize_required(&input.full_name, "full_name")?;
            let short_name = normalize_required(&input.short_name, "short_name")?;
            let nickname = normalize_optional(input.nickname.as_deref());

            let existing: Option<(i64, String, String, i64)> = tx
                .query_row(
                    "SELECT id, pronouns, avatar_color, active
                     FROM students
                     WHERE class_id = ?1 AND lower(short_name) = lower(?2)",
                    params![class_id.get(), short_name],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .optional()?;

            if let Some((existing_id, old_pronouns, old_avatar, old_active)) = existing {
                let pronouns = input
                    .pronouns
                    .as_deref()
                    .map(|p| p.trim().to_owned())
                    .unwrap_or(old_pronouns);
                let avatar_color = input
                    .avatar_color
                    .as_deref()
                    .map(normalize_avatar_color)
                    .unwrap_or(old_avatar);
                let active_flag = input.active.map(i64::from).unwrap_or(old_active);

                tx.execute(
                    "UPDATE students
                     SET full_name = ?1, short_name = ?2, nickname = ?3, pronouns = ?4, avatar_color = ?5, active = ?6, updated_at = ?7
                     WHERE id = ?8",
                    params![
                        full_name,
                        short_name,
                        nickname,
                        pronouns,
                        avatar_color,
                        active_flag,
                        now,
                        existing_id
                    ],
                )?;
                upserted_ids.push(StudentId::new(existing_id));
            } else {
                let pronouns = input
                    .pronouns
                    .as_deref()
                    .map(|p| p.trim().to_owned())
                    .unwrap_or_default();
                let avatar_color = input
                    .avatar_color
                    .as_deref()
                    .map(normalize_avatar_color)
                    .unwrap_or_else(|| DEFAULT_AVATAR_COLOR.to_owned());
                let active_flag = i64::from(input.active.unwrap_or(true));

                tx.execute(
                    "INSERT INTO students (class_id, full_name, short_name, nickname, pronouns, avatar_color, active, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![
                        class_id.get(),
                        full_name,
                        short_name,
                        nickname,
                        pronouns,
                        avatar_color,
                        active_flag,
                        now,
                        now
                    ],
                )?;
                upserted_ids.push(StudentId::new(tx.last_insert_rowid()));
            }
        }

        tx.commit()?;

        let mut results = Vec::with_capacity(upserted_ids.len());
        for id in upserted_ids {
            results.push(self.get_student(id)?);
        }
        Ok(results)
    }
}

fn map_student(row: &rusqlite::Row<'_>) -> rusqlite::Result<Student> {
    Ok(Student {
        id: StudentId::new(row.get(0)?),
        class_id: ClassId::new(row.get(1)?),
        full_name: row.get(2)?,
        short_name: row.get(3)?,
        nickname: row.get(4)?,
        pronouns: row.get(5)?,
        avatar_color: row.get(6)?,
        active: row.get::<_, i64>(7)? != 0,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn map_student_unique_error(
    err: rusqlite::Error,
    class_id: ClassId,
    short_name: &str,
) -> CoreError {
    if is_unique_constraint(&err) {
        CoreError::DuplicateShortName {
            class_id: class_id.get(),
            short_name: short_name.to_owned(),
        }
    } else {
        CoreError::Database(err)
    }
}

fn is_unique_constraint(err: &rusqlite::Error) -> bool {
    matches!(
        err,
        rusqlite::Error::SqliteFailure(code, _)
            if code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE
    )
}

fn normalize_required(value: &str, field: &str) -> Result<String, CoreError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(CoreError::Validation(format!("{field} cannot be empty")));
    }
    Ok(trimmed.to_owned())
}

fn normalize_optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

fn normalize_avatar_color(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        DEFAULT_AVATAR_COLOR.to_owned()
    } else {
        trimmed.to_owned()
    }
}
