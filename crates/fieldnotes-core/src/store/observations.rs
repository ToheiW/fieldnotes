use std::collections::HashSet;

use rusqlite::types::Value as SqlValue;
use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params, params_from_iter};

use crate::error::CoreError;
use crate::store::Store;
use crate::types::{
    ClassId, CollationGroupType, CreateObservation, DomainTag, DomainTagId, GroupId, Observation,
    ObservationFilter, ObservationGroupRef, ObservationId, Student, StudentId, UpdateObservation,
    YearMonth, normalize_date_or_timestamp, normalize_utc_rfc3339, now_utc_rfc3339,
};

const DEFAULT_TAG_COLOR: &str = "stone";
const PRIOR_ROLLOVER_TAIL_DAYS: u8 = 7;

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
        let raw_text = normalize_raw_text(&input.raw_text)?;
        let student_ids = deduplicate_students(&input.student_ids)?;
        let context_text = normalize_optional_context(input.context_text.as_deref());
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

    pub fn list_observations(
        &self,
        filter: &ObservationFilter,
    ) -> Result<Vec<Observation>, CoreError> {
        let mut sql = String::from(
            "SELECT o.id, o.class_id, o.raw_text, o.is_quote, o.is_milestone, o.starred,
                    o.context_text, o.observed_at, o.created_at, o.updated_at
             FROM observations o
             WHERE o.class_id = ?1",
        );
        let mut bound: Vec<SqlValue> = vec![SqlValue::Integer(filter.class_id.get())];

        if let Some(student_id) = filter.student_id {
            bound.push(SqlValue::Integer(student_id.get()));
            sql.push_str(&format!(
                " AND EXISTS (
                    SELECT 1 FROM observation_students os
                    WHERE os.observation_id = o.id AND os.student_id = ?{}
                  )",
                bound.len()
            ));
        }

        if let Some(month) = filter.month {
            let start = format!("{month}-01T00:00:00Z");
            let end_exclusive = format!("{}-01T00:00:00Z", month.next());
            bound.push(SqlValue::Text(start.clone()));
            let start_idx = bound.len();
            bound.push(SqlValue::Text(end_exclusive));
            let end_idx = bound.len();

            if filter.include_prior_unused {
                let prev_month = month.prev();
                let prev_start = format!("{prev_month}-01T00:00:00Z");
                let prev_month_str = prev_month.to_string();
                let tail_start = prev_month.tail_window_start_utc(PRIOR_ROLLOVER_TAIL_DAYS);
                let month_str = month.to_string();

                bound.push(SqlValue::Text(prev_start));
                let prev_start_idx = bound.len();
                bound.push(SqlValue::Text(prev_month_str));
                let prev_month_idx = bound.len();
                bound.push(SqlValue::Text(tail_start));
                let tail_start_idx = bound.len();
                bound.push(SqlValue::Text(month_str));
                let month_str_idx = bound.len();

                let student_guard = if let Some(sid) = filter.student_id {
                    bound.push(SqlValue::Integer(sid.get()));
                    format!(" AND os.student_id = ?{}", bound.len())
                } else {
                    String::new()
                };

                sql.push_str(&format!(
                    " AND (
                        (o.observed_at >= ?{start_idx} AND o.observed_at < ?{end_idx})
                        OR (
                            o.observed_at >= ?{prev_start_idx}
                            AND o.observed_at < ?{start_idx}
                            AND EXISTS (
                                SELECT 1
                                FROM observation_students os
                                LEFT JOIN reports r_prev
                                    ON r_prev.student_id = os.student_id
                                   AND r_prev.month = ?{prev_month_idx}
                                WHERE os.observation_id = o.id
                                  {student_guard}
                                  AND NOT EXISTS (
                                      SELECT 1
                                      FROM report_observations ro_prev
                                      INNER JOIN reports rp ON rp.id = ro_prev.report_id
                                      WHERE ro_prev.observation_id = o.id
                                        AND rp.student_id = os.student_id
                                        AND rp.month = ?{prev_month_idx}
                                  )
                                  AND (
                                      CASE
                                          WHEN r_prev.status = 'done' AND r_prev.updated_at < ?{start_idx}
                                              THEN o.observed_at > r_prev.updated_at
                                          ELSE o.observed_at >= ?{tail_start_idx}
                                      END
                                      OR EXISTS (
                                          SELECT 1
                                          FROM report_observations ro_cur
                                          INNER JOIN reports rc ON rc.id = ro_cur.report_id
                                          WHERE ro_cur.observation_id = o.id
                                            AND rc.student_id = os.student_id
                                            AND rc.month = ?{month_str_idx}
                                      )
                                  )
                            )
                        )
                    )"
                ));
            } else {
                sql.push_str(&format!(
                    " AND o.observed_at >= ?{start_idx} AND o.observed_at < ?{end_idx}"
                ));
            }
        }

        if let Some(since) = filter.since.as_deref()
            && !since.trim().is_empty()
        {
            let normalized = normalize_date_or_timestamp(since, false)?;
            bound.push(SqlValue::Text(normalized));
            sql.push_str(&format!(" AND o.observed_at >= ?{}", bound.len()));
        }

        if let Some(until) = filter.until.as_deref()
            && !until.trim().is_empty()
        {
            let normalized = normalize_date_or_timestamp(until, true)?;
            bound.push(SqlValue::Text(normalized));
            sql.push_str(&format!(" AND o.observed_at <= ?{}", bound.len()));
        }

        if filter.starred_only {
            sql.push_str(" AND o.starred = 1");
        }

        if !filter.include_duplicates
            && let Some(month) = filter.month
        {
            bound.push(SqlValue::Text(month.to_string()));
            let dup_month_idx = bound.len();
            if let Some(student_id) = filter.student_id {
                bound.push(SqlValue::Integer(student_id.get()));
                let dup_student_idx = bound.len();
                sql.push_str(&format!(
                    " AND NOT EXISTS (
                        SELECT 1
                        FROM collation_group_observations cgo
                        INNER JOIN collation_groups cg ON cg.id = cgo.group_id
                        WHERE cgo.observation_id = o.id
                          AND cgo.student_id = ?{dup_student_idx}
                          AND cgo.month = ?{dup_month_idx}
                          AND cg.group_type = 'duplicate_cluster'
                    )"
                ));
            } else {
                sql.push_str(&format!(
                    " AND EXISTS (
                        SELECT 1
                        FROM observation_students os_dup
                        WHERE os_dup.observation_id = o.id
                          AND NOT EXISTS (
                              SELECT 1
                              FROM collation_group_observations cgo
                              INNER JOIN collation_groups cg ON cg.id = cgo.group_id
                              WHERE cgo.observation_id = o.id
                                AND cgo.student_id = os_dup.student_id
                                AND cgo.month = ?{dup_month_idx}
                                AND cg.group_type = 'duplicate_cluster'
                          )
                    )"
                ));
            }
        }

        for &tag_id in &filter.domain_tag_ids {
            bound.push(SqlValue::Integer(tag_id.get()));
            sql.push_str(&format!(
                " AND EXISTS (
                    SELECT 1 FROM observation_domain_tags odt
                    WHERE odt.observation_id = o.id AND odt.domain_tag_id = ?{}
                  )",
                bound.len()
            ));
        }

        if let Some(raw_query) = filter.search_query.as_deref() {
            for token in search_tokens(raw_query) {
                let pattern = format!("%{}%", escape_like(&token));
                bound.push(SqlValue::Text(pattern));
                let idx = bound.len();
                sql.push_str(&format!(
                    " AND (
                        lower(o.raw_text) LIKE ?{idx} ESCAPE '\\'
                        OR lower(COALESCE(o.context_text, '')) LIKE ?{idx} ESCAPE '\\'
                        OR EXISTS (
                            SELECT 1
                            FROM observation_students os
                            INNER JOIN students s ON s.id = os.student_id
                            WHERE os.observation_id = o.id
                              AND (
                                lower(s.full_name) LIKE ?{idx} ESCAPE '\\'
                                OR lower(s.short_name) LIKE ?{idx} ESCAPE '\\'
                                OR lower(COALESCE(s.nickname, '')) LIKE ?{idx} ESCAPE '\\'
                              )
                        )
                        OR EXISTS (
                            SELECT 1
                            FROM observation_domain_tags odt
                            INNER JOIN domain_tags dt ON dt.id = odt.domain_tag_id
                            WHERE odt.observation_id = o.id
                              AND lower(dt.name) LIKE ?{idx} ESCAPE '\\'
                        )
                    )"
                ));
            }
        }

        sql.push_str(" ORDER BY o.observed_at DESC, o.id DESC");

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(bound), map_observation_base)?;
        let mut bases = Vec::new();
        for row in rows {
            bases.push(row?);
        }

        let mut observations = Vec::with_capacity(bases.len());
        for base in bases {
            let hydrated = self.hydrate_observation(base, filter.student_id, filter.month)?;
            if filter.include_used || !hydrated.used_in_report {
                observations.push(hydrated);
            }
        }
        Ok(observations)
    }

    /// Searches Observations across the entire active Class across all calendar months,
    /// matching text, optional context/location, linked Student names/nicknames, and Domain Tags.
    pub fn search_observations(
        &self,
        class_id: ClassId,
        query: &str,
    ) -> Result<Vec<Observation>, CoreError> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        self.list_observations(&ObservationFilter {
            class_id,
            search_query: Some(query.to_owned()),
            ..Default::default()
        })
    }

    fn hydrate_observation(
        &self,
        mut obs: Observation,
        student_scope: Option<StudentId>,
        month_scope: Option<YearMonth>,
    ) -> Result<Observation, CoreError> {
        let mut student_stmt = self.conn.prepare(
            "SELECT s.id, s.class_id, s.full_name, s.short_name, s.nickname,
                    s.pronouns, s.avatar_color, s.active, s.created_at, s.updated_at
             FROM students s
             INNER JOIN observation_students os ON os.student_id = s.id
             WHERE os.observation_id = ?1
             ORDER BY lower(s.short_name) ASC, s.id ASC",
        )?;
        let student_rows = student_stmt.query_map(params![obs.id.get()], |row| {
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
        })?;
        for row in student_rows {
            obs.students.push(row?);
        }

        let mut tag_stmt = self.conn.prepare(
            "SELECT dt.id, dt.name, dt.color_token
             FROM domain_tags dt
             INNER JOIN observation_domain_tags odt ON odt.domain_tag_id = dt.id
             WHERE odt.observation_id = ?1
             ORDER BY lower(dt.name) ASC, dt.id ASC",
        )?;
        let tag_rows = tag_stmt.query_map(params![obs.id.get()], |row| {
            Ok(DomainTag {
                id: DomainTagId::new(row.get(0)?),
                name: row.get(1)?,
                color_token: row.get(2)?,
            })
        })?;
        for row in tag_rows {
            obs.domain_tags.push(row?);
        }

        if let Some(month) = month_scope {
            let month_str = month.to_string();
            let mut used_stmt = self.conn.prepare(
                "SELECT DISTINCT r.student_id
                 FROM report_observations ro
                 INNER JOIN reports r ON r.id = ro.report_id
                 WHERE ro.observation_id = ?1 AND r.month = ?2
                 ORDER BY r.student_id ASC",
            )?;
            let used_rows = used_stmt.query_map(params![obs.id.get(), month_str], |row| {
                Ok(StudentId::new(row.get(0)?))
            })?;
            for row in used_rows {
                obs.used_by_student_ids.push(row?);
            }
        } else {
            let mut used_stmt = self.conn.prepare(
                "SELECT DISTINCT r.student_id
                 FROM report_observations ro
                 INNER JOIN reports r ON r.id = ro.report_id
                 WHERE ro.observation_id = ?1
                 ORDER BY r.student_id ASC",
            )?;
            let used_rows = used_stmt
                .query_map(params![obs.id.get()], |row| Ok(StudentId::new(row.get(0)?)))?;
            for row in used_rows {
                obs.used_by_student_ids.push(row?);
            }
        }

        obs.used_in_report = match student_scope {
            Some(sid) => obs.used_by_student_ids.contains(&sid),
            None => !obs.used_by_student_ids.is_empty(),
        };

        obs.collation_groups =
            self.load_observation_group_refs(obs.id, student_scope, month_scope)?;
        obs.collation_group = student_scope.and_then(|sid| {
            obs.collation_groups
                .iter()
                .find(|g| g.student_id == sid)
                .cloned()
        });

        Ok(obs)
    }

    fn load_observation_group_refs(
        &self,
        obs_id: ObservationId,
        student_scope: Option<StudentId>,
        month_scope: Option<YearMonth>,
    ) -> Result<Vec<ObservationGroupRef>, CoreError> {
        let mut sql = String::from(
            "SELECT cg.id, cgo.student_id, cgo.month, cg.group_type, cg.summary_text, cg.teacher_edited
             FROM collation_group_observations cgo
             INNER JOIN collation_groups cg ON cg.id = cgo.group_id
             WHERE cgo.observation_id = ?1",
        );
        let mut bound: Vec<SqlValue> = vec![SqlValue::Integer(obs_id.get())];
        if let Some(sid) = student_scope {
            bound.push(SqlValue::Integer(sid.get()));
            sql.push_str(&format!(" AND cgo.student_id = ?{}", bound.len()));
        }
        if let Some(month) = month_scope {
            bound.push(SqlValue::Text(month.to_string()));
            sql.push_str(&format!(" AND cgo.month = ?{}", bound.len()));
        }
        sql.push_str(" ORDER BY cgo.student_id ASC, cgo.month ASC, cg.id ASC");

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(bound), |row| {
            let group_id = GroupId::new(row.get(0)?);
            let student_id = StudentId::new(row.get(1)?);
            let month_raw: String = row.get(2)?;
            let group_type_raw: String = row.get(3)?;
            let summary_text: Option<String> = row.get(4)?;
            let teacher_edited = row.get::<_, i64>(5)? != 0;
            Ok((
                group_id,
                student_id,
                month_raw,
                group_type_raw,
                summary_text,
                teacher_edited,
            ))
        })?;

        let mut refs = Vec::new();
        for row in rows {
            let (group_id, student_id, month_raw, group_type_raw, summary_text, teacher_edited) =
                row?;
            refs.push(ObservationGroupRef {
                group_id,
                student_id,
                month: month_raw.parse::<YearMonth>()?,
                group_type: group_type_raw.parse::<CollationGroupType>()?,
                summary_text,
                teacher_edited,
            });
        }
        Ok(refs)
    }
}

pub(super) fn insert_observation_in_tx(
    tx: &Transaction<'_>,
    input: &CreateObservation,
) -> Result<ObservationId, CoreError> {
    let raw_text = normalize_raw_text(&input.raw_text)?;
    let student_ids = deduplicate_students(&input.student_ids)?;
    let context_text = normalize_optional_context(input.context_text.as_deref());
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

fn map_observation_base(row: &rusqlite::Row<'_>) -> rusqlite::Result<Observation> {
    Ok(Observation {
        id: ObservationId::new(row.get(0)?),
        class_id: ClassId::new(row.get(1)?),
        raw_text: row.get(2)?,
        is_quote: row.get::<_, i64>(3)? != 0,
        is_milestone: row.get::<_, i64>(4)? != 0,
        starred: row.get::<_, i64>(5)? != 0,
        context_text: row.get(6)?,
        observed_at: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
        students: Vec::new(),
        domain_tags: Vec::new(),
        used_in_report: false,
        used_by_student_ids: Vec::new(),
        collation_group: None,
        collation_groups: Vec::new(),
    })
}

fn normalize_raw_text(raw: &str) -> Result<String, CoreError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::Validation(
            "observation text cannot be empty".to_owned(),
        ));
    }
    Ok(trimmed.to_owned())
}

fn normalize_optional_context(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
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

fn search_tokens(raw_query: &str) -> Vec<String> {
    raw_query
        .split_whitespace()
        .filter_map(|part| {
            let trimmed = part.trim_start_matches(['#', '@']);
            let effective = if trimmed.is_empty() { part } else { trimmed };
            if effective.is_empty() {
                None
            } else {
                Some(effective.to_lowercase())
            }
        })
        .collect()
}

fn escape_like(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' | '%' | '_' => {
                escaped.push('\\');
                escaped.push(ch);
            }
            _ => escaped.push(ch),
        }
    }
    escaped
}
