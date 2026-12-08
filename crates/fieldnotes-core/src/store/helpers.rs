use std::collections::HashSet;

use rusqlite::{Transaction, params};

use crate::error::CoreError;
use crate::types::{ClassId, ObservationId, Student, StudentId};

pub(super) fn map_student(row: &rusqlite::Row<'_>) -> rusqlite::Result<Student> {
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

pub(super) fn is_unique_constraint(err: &rusqlite::Error) -> bool {
    matches!(
        err,
        rusqlite::Error::SqliteFailure(code, _)
            if code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE
    )
}

pub(super) fn normalize_required(value: &str, field: &str) -> Result<String, CoreError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(CoreError::Validation(format!("{field} cannot be empty")));
    }
    Ok(trimmed.to_owned())
}

pub(super) fn normalize_optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

pub(super) fn normalize_color_or_default(value: &str, default: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        default.to_owned()
    } else {
        trimmed.to_owned()
    }
}

pub(super) fn deduplicate_observation_ids(ids: &[ObservationId]) -> Vec<ObservationId> {
    let mut seen = HashSet::new();
    let mut deduped = Vec::new();
    for &id in ids {
        if seen.insert(id) {
            deduped.push(id);
        }
    }
    deduped
}

pub(super) fn validate_observations_belong_to_student(
    tx: &Transaction<'_>,
    student_id: StudentId,
    observation_ids: &[ObservationId],
) -> Result<(), CoreError> {
    for &obs_id in observation_ids {
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM observations WHERE id = ?1)",
            params![obs_id.get()],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(CoreError::NotFound {
                entity: "observation",
                id: obs_id.get(),
            });
        }
        let linked: bool = tx.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM observation_students
                WHERE observation_id = ?1 AND student_id = ?2
            )",
            params![obs_id.get(), student_id.get()],
            |row| row.get(0),
        )?;
        if !linked {
            return Err(CoreError::Validation(format!(
                "observation {} is not linked to student {}",
                obs_id.get(),
                student_id.get()
            )));
        }
    }
    Ok(())
}
