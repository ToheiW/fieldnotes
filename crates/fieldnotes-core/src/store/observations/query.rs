use rusqlite::params_from_iter;
use rusqlite::types::Value as SqlValue;

use crate::error::CoreError;
use crate::store::Store;
use crate::types::{
    ClassId, Observation, ObservationFilter, StudentId, YearMonth, normalize_date_or_timestamp,
};

use super::hydration::map_observation_base;

const PRIOR_ROLLOVER_TAIL_DAYS: u8 = 7;

impl Store {
    pub fn list_observations(
        &self,
        filter: &ObservationFilter,
    ) -> Result<Vec<Observation>, CoreError> {
        let (sql, bound) = build_list_observations_sql(filter)?;

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(bound), map_observation_base)?;
        let mut bases = Vec::new();
        for row in rows {
            bases.push(row?);
        }

        let mut observations = Vec::with_capacity(bases.len());
        for base in bases {
            let hydrated = self.hydrate_observation(base, filter.student_id, filter.month)?;
            let keep = if filter.include_used {
                true
            } else if filter.student_id.is_some() {
                !hydrated.used_in_report
            } else {
                // Class-wide view: keep shared observations if any linked student hasn't used it yet.
                hydrated
                    .students
                    .iter()
                    .any(|s| !hydrated.used_by_student_ids.contains(&s.id))
            };
            if keep {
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
}

fn build_list_observations_sql(
    filter: &ObservationFilter,
) -> Result<(String, Vec<SqlValue>), CoreError> {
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
        append_month_clause(
            &mut sql,
            &mut bound,
            month,
            filter.include_prior_unused,
            filter.student_id,
        );
    }

    append_date_bounds(
        &mut sql,
        &mut bound,
        filter.since.as_deref(),
        filter.until.as_deref(),
    )?;

    if filter.starred_only {
        sql.push_str(" AND o.starred = 1");
    }

    if !filter.include_duplicates
        && let Some(month) = filter.month
    {
        append_duplicate_exclusion_clause(&mut sql, &mut bound, month, filter.student_id);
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
        append_search_clauses(&mut sql, &mut bound, raw_query);
    }

    sql.push_str(" ORDER BY o.observed_at DESC, o.id DESC");
    Ok((sql, bound))
}

fn append_month_clause(
    sql: &mut String,
    bound: &mut Vec<SqlValue>,
    month: YearMonth,
    include_prior_unused: bool,
    student_id: Option<StudentId>,
) {
    let start = format!("{month}-01T00:00:00Z");
    let end_exclusive = format!("{}-01T00:00:00Z", month.next());
    bound.push(SqlValue::Text(start));
    let start_idx = bound.len();
    bound.push(SqlValue::Text(end_exclusive));
    let end_idx = bound.len();

    if !include_prior_unused {
        sql.push_str(&format!(
            " AND o.observed_at >= ?{start_idx} AND o.observed_at < ?{end_idx}"
        ));
        return;
    }

    let prev_month = month.prev();
    bound.push(SqlValue::Text(format!("{prev_month}-01T00:00:00Z")));
    let prev_start_idx = bound.len();
    bound.push(SqlValue::Text(prev_month.to_string()));
    let prev_month_idx = bound.len();
    bound.push(SqlValue::Text(
        prev_month.tail_window_start_utc(PRIOR_ROLLOVER_TAIL_DAYS),
    ));
    let tail_start_idx = bound.len();
    bound.push(SqlValue::Text(month.to_string()));
    let month_str_idx = bound.len();

    let student_guard = if let Some(sid) = student_id {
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
}

fn append_date_bounds(
    sql: &mut String,
    bound: &mut Vec<SqlValue>,
    since: Option<&str>,
    until: Option<&str>,
) -> Result<(), CoreError> {
    if let Some(since_raw) = since
        && !since_raw.trim().is_empty()
    {
        let normalized = normalize_date_or_timestamp(since_raw, false)?;
        bound.push(SqlValue::Text(normalized));
        sql.push_str(&format!(" AND o.observed_at >= ?{}", bound.len()));
    }

    if let Some(until_raw) = until
        && !until_raw.trim().is_empty()
    {
        let normalized = normalize_date_or_timestamp(until_raw, true)?;
        bound.push(SqlValue::Text(normalized));
        sql.push_str(&format!(" AND o.observed_at <= ?{}", bound.len()));
    }
    Ok(())
}

fn append_duplicate_exclusion_clause(
    sql: &mut String,
    bound: &mut Vec<SqlValue>,
    month: YearMonth,
    student_id: Option<StudentId>,
) {
    bound.push(SqlValue::Text(month.to_string()));
    let dup_month_idx = bound.len();
    if let Some(sid) = student_id {
        bound.push(SqlValue::Integer(sid.get()));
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

fn append_search_clauses(sql: &mut String, bound: &mut Vec<SqlValue>, raw_query: &str) {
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
            other => escaped.push(other),
        }
    }
    escaped
}
