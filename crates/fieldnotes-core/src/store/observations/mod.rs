mod hydration;
mod query;

use std::collections::HashSet;

use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};

use crate::error::CoreError;
use crate::store::Store;
use crate::store::helpers::{normalize_optional, normalize_required};
use crate::types::{
    ClassId, CreateObservation, Observation, ObservationId, StudentId, UpdateObservation,
    normalize_utc_rfc3339, now_utc_rfc3339,
};

use self::hydration::map_observation_base;

const DEFAULT_TAG_COLOR: &str = "stone";

impl Store {
    pub fn create_observation(
        &mut self,
        input: &CreateObservation,
    ) -> Result<Observation, CoreError> {
        self.get_class(input.class_id)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let obs_id = insert_observation_in_tx(&tx, input)?;
        tx.commit()?;
        self.get_observation(obs_id)
    }

    pub fn get_observation(&self, id: ObservationId) -> Result<Observation, CoreError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, class_id, raw_text, is_quote, is_milestone, starred,
                        context_text, observed_at, created_at, updated_at
                 FROM observations
                 WHERE id = ?1",
                params![id.get()],
                map_observation_base,
            )
            .optional()?
            .ok_or(CoreError::NotFound {
                entity: "observation",
                id: id.get(),
            })?;

        self.hydrate_observation(row, None, None)
    }

    pub fn update_observation(
        &mut self,
        id: ObservationId,
        input: &UpdateObservation,
    ) -> Result<Observation, CoreError> {
        let existing = self.get_observation(id)?;
        let raw_text = normalize_required(&input.raw_text, "observation text")?;
        let student_ids = deduplicate_students(&input.student_ids)?;
        let context_text = normalize_optional(input.context_text.as_deref());
        let now = now_utc_rfc3339()?;
        let observed_at = match input.observed_at.as_deref() {
            Some(ts) if !ts.trim().is_empty() => normalize_utc_rfc3339(ts)?,
            _ => existing.observed_at.clone(),
        };

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        validate_students_in_class(&tx, existing.class_id, &student_ids)?;

        tx.execute(
            "UPDATE observations
             SET raw_text = ?1, is_quote = ?2, is_milestone = ?3, starred = ?4,
                 context_text = ?5, observed_at = ?6, updated_at = ?7
             WHERE id = ?8",
            params![
                raw_text,
                i64::from(input.is_quote),
                i64::from(input.is_milestone),
                i64::from(input.starred),
                context_text,
                observed_at,
                now,
                id.get()
            ],
        )?;

        tx.execute(
            "DELETE FROM observation_students WHERE observation_id = ?1",
            params![id.get()],
        )?;
        tx.execute(
            "DELETE FROM observation_domain_tags WHERE observation_id = ?1",
            params![id.get()],
        )?;

        link_students(&tx, id, &student_ids)?;
        link_tags_auto_create(&tx, id, &input.tags)?;

        tx.commit()?;
        self.get_observation(id)
    }

    pub fn set_observation_starred(
        &mut self,
        id: ObservationId,
        starred: bool,
    ) -> Result<Observation, CoreError> {
        let now = now_utc_rfc3339()?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let updated = tx.execute(
            "UPDATE observations SET starred = ?1, updated_at = ?2 WHERE id = ?3",
            params![i64::from(starred), now, id.get()],
        )?;
        if updated == 0 {
            return Err(CoreError::NotFound {
                entity: "observation",
                id: id.get(),
            });
        }
        tx.commit()?;
        self.get_observation(id)
    }

    pub fn delete_observation(&mut self, id: ObservationId) -> Result<(), CoreError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let deleted = tx.execute("DELETE FROM observations WHERE id = ?1", params![id.get()])?;
        if deleted == 0 {
            return Err(CoreError::NotFound {
                entity: "observation",
                id: id.get(),
            });
        }
        tx.commit()?;
        Ok(())
    }
}

pub(in crate::store) fn insert_observation_in_tx(
    tx: &Transaction<'_>,
    input: &CreateObservation,
) -> Result<ObservationId, CoreError> {
    let raw_text = normalize_required(&input.raw_text, "observation text")?;
    let student_ids = deduplicate_students(&input.student_ids)?;
    let context_text = normalize_optional(input.context_text.as_deref());
    let now = now_utc_rfc3339()?;
    let observed_at = match input.observed_at.as_deref() {
        Some(ts) if !ts.trim().is_empty() => normalize_utc_rfc3339(ts)?,
        _ => now.clone(),
    };

    validate_students_in_class(tx, input.class_id, &student_ids)?;

    tx.execute(
        "INSERT INTO observations (
            class_id, raw_text, is_quote, is_milestone, starred,
            context_text, observed_at, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            input.class_id.get(),
            raw_text,
            i64::from(input.is_quote),
            i64::from(input.is_milestone),
            i64::from(input.starred),
            context_text,
            observed_at,
            now,
            now
        ],
    )?;
    let obs_id = ObservationId::new(tx.last_insert_rowid());

    link_students(tx, obs_id, &student_ids)?;
    link_tags_auto_create(tx, obs_id, &input.tags)?;

    Ok(obs_id)
}

fn deduplicate_students(ids: &[StudentId]) -> Result<Vec<StudentId>, CoreError> {
    let mut seen = HashSet::new();
    let mut deduped = Vec::new();
    for &id in ids {
        if seen.insert(id) {
            deduped.push(id);
        }
    }
    if deduped.is_empty() {
        return Err(CoreError::Validation(
            "observation must link to at least one student".to_owned(),
        ));
    }
    Ok(deduped)
}

fn validate_students_in_class(
    tx: &Transaction<'_>,
    class_id: ClassId,
    student_ids: &[StudentId],
) -> Result<(), CoreError> {
    for &student_id in student_ids {
        let student_class: Option<i64> = tx
            .query_row(
                "SELECT class_id FROM students WHERE id = ?1",
                params![student_id.get()],
                |row| row.get(0),
            )
            .optional()?;
        match student_class {
            None => {
                return Err(CoreError::NotFound {
                    entity: "student",
                    id: student_id.get(),
                });
            }
            Some(found_class_id) if found_class_id != class_id.get() => {
                return Err(CoreError::Validation(format!(
                    "student {} does not belong to class {}",
                    student_id.get(),
                    class_id.get()
                )));
            }
            Some(_) => {}
        }
    }
    Ok(())
}

fn link_students(
    tx: &Transaction<'_>,
    obs_id: ObservationId,
    student_ids: &[StudentId],
) -> Result<(), CoreError> {
    for &student_id in student_ids {
        tx.execute(
            "INSERT INTO observation_students (observation_id, student_id) VALUES (?1, ?2)",
            params![obs_id.get(), student_id.get()],
        )?;
    }
    Ok(())
}

fn link_tags_auto_create(
    tx: &Transaction<'_>,
    obs_id: ObservationId,
    tags: &[String],
) -> Result<(), CoreError> {
    let mut seen_lower = HashSet::new();
    for raw_tag in tags {
        let trimmed = raw_tag.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_lowercase();
        if !seen_lower.insert(lower) {
            continue;
        }
        let existing_id: Option<i64> = tx
            .query_row(
                "SELECT id FROM domain_tags WHERE lower(name) = lower(?1)",
                params![trimmed],
                |row| row.get(0),
            )
            .optional()?;
        let tag_id = match existing_id {
            Some(id) => id,
            None => {
                tx.execute(
                    "INSERT INTO domain_tags (name, color_token) VALUES (?1, ?2)",
                    params![trimmed, DEFAULT_TAG_COLOR],
                )?;
                tx.last_insert_rowid()
            }
        };
        tx.execute(
            "INSERT OR IGNORE INTO observation_domain_tags (observation_id, domain_tag_id) VALUES (?1, ?2)",
            params![obs_id.get(), tag_id],
        )?;
    }
    Ok(())
}
