use std::collections::HashSet;

use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};

use crate::error::CoreError;
use crate::store::Store;
use crate::types::{
    CollationGroup, CollationGroupType, GroupId, GroupObservations, ObservationId, StudentId,
    YearMonth, now_utc_rfc3339,
};

impl Store {
    /// Creates or replaces a per-Student monthly Progression or Duplicate Cluster.
    /// Enforces at-most-one group per `(student_id, month, observation_id)` and refuses
    /// to clobber `teacher_edited` groups or un-fold/removal override markers unless
    /// `input.force` is true.
    pub fn group_observations(
        &mut self,
        input: &GroupObservations,
    ) -> Result<CollationGroup, CoreError> {
        self.get_student(input.student_id)?;
        let obs_ids = deduplicate_observation_ids(&input.observation_ids)?;
        let summary_text = normalize_optional_summary(input.summary_text.as_deref());
        let month_str = input.month.to_string();
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        validate_observations_belong_to_student(&tx, input.student_id, &obs_ids)?;

        if !input.force {
            check_override_conflicts(&tx, input.student_id, input.month, &month_str, &obs_ids)?;
            check_teacher_edited_group_conflicts(
                &tx,
                input.student_id,
                input.month,
                &month_str,
                &obs_ids,
            )?;
        } else {
            for &obs_id in &obs_ids {
                tx.execute(
                    "DELETE FROM collation_observation_overrides
                     WHERE student_id = ?1 AND month = ?2 AND observation_id = ?3",
                    params![input.student_id.get(), month_str, obs_id.get()],
                )?;
            }
        }

        // Remove overlapping memberships from prior groups for this (student, month)
        // and prune any groups that become empty.
        let mut affected_group_ids = HashSet::new();
        for &obs_id in &obs_ids {
            let existing_group_id: Option<i64> = tx
                .query_row(
                    "SELECT group_id
                     FROM collation_group_observations
                     WHERE student_id = ?1 AND month = ?2 AND observation_id = ?3",
                    params![input.student_id.get(), month_str, obs_id.get()],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(gid) = existing_group_id {
                affected_group_ids.insert(gid);
                tx.execute(
                    "DELETE FROM collation_group_observations
                     WHERE group_id = ?1 AND observation_id = ?2",
                    params![gid, obs_id.get()],
                )?;
            }
        }
        for gid in affected_group_ids {
            let remaining: i64 = tx.query_row(
                "SELECT COUNT(*) FROM collation_group_observations WHERE group_id = ?1",
                params![gid],
                |row| row.get(0),
            )?;
            if remaining == 0 {
                tx.execute("DELETE FROM collation_groups WHERE id = ?1", params![gid])?;
            }
        }

        tx.execute(
            "INSERT INTO collation_groups (
                student_id, month, group_type, summary_text, teacher_edited, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, 0, ?5, ?6)",
            params![
                input.student_id.get(),
                month_str,
                input.group_type.as_str(),
                summary_text,
                now,
                now
            ],
        )?;
        let group_id = GroupId::new(tx.last_insert_rowid());

        for &obs_id in &obs_ids {
            tx.execute(
                "INSERT INTO collation_group_observations (
                    group_id, observation_id, student_id, month
                 ) VALUES (?1, ?2, ?3, ?4)",
                params![
                    group_id.get(),
                    obs_id.get(),
                    input.student_id.get(),
                    month_str
                ],
            )?;
        }

        tx.commit()?;
        self.get_collation_group(group_id)
    }

    pub fn get_collation_group(&self, id: GroupId) -> Result<CollationGroup, CoreError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, student_id, month, group_type, summary_text,
                        teacher_edited, created_at, updated_at
                 FROM collation_groups
                 WHERE id = ?1",
                params![id.get()],
                map_group_base,
            )
            .optional()?
            .ok_or(CoreError::NotFound {
                entity: "collation_group",
                id: id.get(),
            })?;
        self.hydrate_collation_group(row?)
    }

    pub fn list_collation_groups(
        &self,
        student_id: StudentId,
        month: YearMonth,
    ) -> Result<Vec<CollationGroup>, CoreError> {
        self.get_student(student_id)?;
        let month_str = month.to_string();
        let mut stmt = self.conn.prepare(
            "SELECT id, student_id, month, group_type, summary_text,
                    teacher_edited, created_at, updated_at
             FROM collation_groups
             WHERE student_id = ?1 AND month = ?2
             ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![student_id.get(), month_str], map_group_base)?;
        let mut bases = Vec::new();
        for row in rows {
            bases.push(row??);
        }
        let mut groups = Vec::with_capacity(bases.len());
        for base in bases {
            groups.push(self.hydrate_collation_group(base)?);
        }
        Ok(groups)
    }

    /// Teacher-facing manual edit of a Progression's summary text. Marks `teacher_edited = true`
    /// so subsequent MCP re-collations preserve it unless called with `force: true`.
    pub fn update_progression_summary(
        &mut self,
        group_id: GroupId,
        summary_text: Option<&str>,
    ) -> Result<CollationGroup, CoreError> {
        let existing = self.get_collation_group(group_id)?;
        if existing.group_type != CollationGroupType::Progression {
            return Err(CoreError::Validation(format!(
                "collation group {} is not a progression",
                group_id.get()
            )));
        }
        let normalized = normalize_optional_summary(summary_text);
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE collation_groups
             SET summary_text = ?1, teacher_edited = 1, updated_at = ?2
             WHERE id = ?3",
            params![normalized, now, group_id.get()],
        )?;
        tx.commit()?;
        self.get_collation_group(group_id)
    }

    /// Teacher-facing manual override: removes an Observation from a Progression or un-folds
    /// a duplicate out of a Duplicate Cluster. Records a durable per-`(student_id, month, observation_id)`
    /// override marker and marks any remaining group `teacher_edited = true` (or deletes the group
    /// if zero Observations remain).
    pub fn remove_observation_from_group(
        &mut self,
        group_id: GroupId,
        observation_id: ObservationId,
    ) -> Result<Option<CollationGroup>, CoreError> {
        let existing = self.get_collation_group(group_id)?;
        let month_str = existing.month.to_string();
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let removed = tx.execute(
            "DELETE FROM collation_group_observations
             WHERE group_id = ?1 AND observation_id = ?2",
            params![group_id.get(), observation_id.get()],
        )?;
        if removed == 0 {
            return Err(CoreError::Validation(format!(
                "observation {} is not a member of collation group {}",
                observation_id.get(),
                group_id.get()
            )));
        }

        tx.execute(
            "INSERT OR REPLACE INTO collation_observation_overrides (
                student_id, month, observation_id, created_at
             ) VALUES (?1, ?2, ?3, ?4)",
            params![
                existing.student_id.get(),
                month_str,
                observation_id.get(),
                now
            ],
        )?;

        let remaining: i64 = tx.query_row(
            "SELECT COUNT(*) FROM collation_group_observations WHERE group_id = ?1",
            params![group_id.get()],
            |row| row.get(0),
        )?;
        if remaining == 0 {
            tx.execute(
                "DELETE FROM collation_groups WHERE id = ?1",
                params![group_id.get()],
            )?;
            tx.commit()?;
            Ok(None)
        } else {
            tx.execute(
                "UPDATE collation_groups
                 SET teacher_edited = 1, updated_at = ?1
                 WHERE id = ?2",
                params![now, group_id.get()],
            )?;
            tx.commit()?;
            Ok(Some(self.get_collation_group(group_id)?))
        }
    }

    fn hydrate_collation_group(
        &self,
        mut group: CollationGroup,
    ) -> Result<CollationGroup, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT cgo.observation_id
             FROM collation_group_observations cgo
             INNER JOIN observations o ON o.id = cgo.observation_id
             WHERE cgo.group_id = ?1
             ORDER BY o.observed_at ASC, o.id ASC",
        )?;
        let rows = stmt.query_map(params![group.id.get()], |row| {
            Ok(ObservationId::new(row.get(0)?))
        })?;
        for row in rows {
            group.observation_ids.push(row?);
        }
        Ok(group)
    }
}

fn check_override_conflicts(
    tx: &Transaction<'_>,
    student_id: StudentId,
    month: YearMonth,
    month_str: &str,
    obs_ids: &[ObservationId],
) -> Result<(), CoreError> {
    let mut blocked = Vec::new();
    for &obs_id in obs_ids {
        let has_override: bool = tx.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM collation_observation_overrides
                WHERE student_id = ?1 AND month = ?2 AND observation_id = ?3
            )",
            params![student_id.get(), month_str, obs_id.get()],
            |row| row.get(0),
        )?;
        if has_override {
            blocked.push(obs_id);
        }
    }
    if !blocked.is_empty() {
        return Err(CoreError::CollationConflict {
            student_id,
            month,
            group_id: None,
            observation_ids: blocked,
            reason: "one or more observations were manually un-folded or removed by the teacher",
        });
    }
    Ok(())
}

fn check_teacher_edited_group_conflicts(
    tx: &Transaction<'_>,
    student_id: StudentId,
    month: YearMonth,
    month_str: &str,
    obs_ids: &[ObservationId],
) -> Result<(), CoreError> {
    for &obs_id in obs_ids {
        let locked_group: Option<i64> = tx
            .query_row(
                "SELECT cg.id
                 FROM collation_group_observations cgo
                 INNER JOIN collation_groups cg ON cg.id = cgo.group_id
                 WHERE cgo.student_id = ?1
                   AND cgo.month = ?2
                   AND cgo.observation_id = ?3
                   AND cg.teacher_edited = 1",
                params![student_id.get(), month_str, obs_id.get()],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(gid) = locked_group {
            return Err(CoreError::CollationConflict {
                student_id,
                month,
                group_id: Some(GroupId::new(gid)),
                observation_ids: vec![obs_id],
                reason: "existing collation group has been edited by the teacher",
            });
        }
    }
    Ok(())
}

fn map_group_base(row: &rusqlite::Row<'_>) -> rusqlite::Result<Result<CollationGroup, CoreError>> {
    let id = GroupId::new(row.get(0)?);
    let student_id = StudentId::new(row.get(1)?);
    let month_raw: String = row.get(2)?;
    let group_type_raw: String = row.get(3)?;
    let summary_text: Option<String> = row.get(4)?;
    let teacher_edited = row.get::<_, i64>(5)? != 0;
    let created_at: String = row.get(6)?;
    let updated_at: String = row.get(7)?;

    Ok((|| {
        let month = month_raw.parse::<YearMonth>()?;
        let group_type = group_type_raw.parse::<CollationGroupType>()?;
        Ok(CollationGroup {
            id,
            student_id,
            month,
            group_type,
            summary_text,
            teacher_edited,
            created_at,
            updated_at,
            observation_ids: Vec::new(),
        })
    })())
}

fn deduplicate_observation_ids(ids: &[ObservationId]) -> Result<Vec<ObservationId>, CoreError> {
    let mut seen = HashSet::new();
    let mut deduped = Vec::new();
    for &id in ids {
        if seen.insert(id) {
            deduped.push(id);
        }
    }
    if deduped.is_empty() {
        return Err(CoreError::Validation(
            "collation group must include at least one observation".to_owned(),
        ));
    }
    Ok(deduped)
}

fn normalize_optional_summary(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

fn validate_observations_belong_to_student(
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
