use std::collections::HashSet;

use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};

use crate::error::CoreError;
use crate::store::Store;
use crate::types::{
    ClassId, ObservationId, Report, ReportId, ReportStatus, SaveReportDraft, StudentId, YearMonth,
    now_utc_rfc3339,
};

impl Store {
    pub fn get_report(
        &self,
        student_id: StudentId,
        month: YearMonth,
    ) -> Result<Option<Report>, CoreError> {
        self.get_student(student_id)?;
        let month_str = month.to_string();
        let row = self
            .conn
            .query_row(
                "SELECT id, student_id, month, status, draft_text, teacher_edited, updated_at
                 FROM reports
                 WHERE student_id = ?1 AND month = ?2",
                params![student_id.get(), month_str],
                map_report_base,
            )
            .optional()?;

        match row {
            Some(base) => Ok(Some(self.hydrate_report(base?)?)),
            None => Ok(None),
        }
    }

    pub fn get_previous_report(
        &self,
        student_id: StudentId,
        month: YearMonth,
    ) -> Result<Option<Report>, CoreError> {
        self.get_report(student_id, month.prev())
    }

    pub fn list_reports_for_class(
        &self,
        class_id: ClassId,
        month: YearMonth,
    ) -> Result<Vec<Report>, CoreError> {
        self.get_class(class_id)?;
        let month_str = month.to_string();
        let mut stmt = self.conn.prepare(
            "SELECT r.id, r.student_id, r.month, r.status, r.draft_text, r.teacher_edited, r.updated_at
             FROM reports r
             INNER JOIN students s ON s.id = r.student_id
             WHERE s.class_id = ?1 AND r.month = ?2
             ORDER BY lower(s.short_name) ASC, s.id ASC",
        )?;
        let rows = stmt.query_map(params![class_id.get(), month_str], map_report_base)?;
        let mut bases = Vec::new();
        for row in rows {
            bases.push(row??);
        }
        let mut reports = Vec::with_capacity(bases.len());
        for base in bases {
            reports.push(self.hydrate_report(base)?);
        }
        Ok(reports)
    }

    /// MCP-facing report draft writer. Never sets status to `done`, replaces
    /// `report_observations` strictly for this Report, and rejects overwriting a
    /// `done` Report or `teacher_edited` Draft unless `input.force` is true.
    pub fn save_report_draft(&mut self, input: &SaveReportDraft) -> Result<Report, CoreError> {
        self.get_student(input.student_id)?;
        let month_str = input.month.to_string();
        let now = now_utc_rfc3339()?;
        let used_ids = deduplicate_observation_ids(&input.used_observation_ids);

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        validate_observations_belong_to_student(&tx, input.student_id, &used_ids)?;

        let existing = query_report_in_tx(&tx, input.student_id, &month_str)?;
        let report_id = match existing {
            Some(report) => {
                if !input.force {
                    if report.status == ReportStatus::Done {
                        return Err(CoreError::ReportOverwriteConflict {
                            report_id: report.id,
                            student_id: report.student_id,
                            month: report.month,
                            status: report.status,
                            teacher_edited: report.teacher_edited,
                            reason: "report is marked done",
                        });
                    }
                    if report.status == ReportStatus::Draft && report.teacher_edited {
                        return Err(CoreError::ReportOverwriteConflict {
                            report_id: report.id,
                            student_id: report.student_id,
                            month: report.month,
                            status: report.status,
                            teacher_edited: report.teacher_edited,
                            reason: "report draft has been edited by the teacher",
                        });
                    }
                }
                tx.execute(
                    "UPDATE reports
                     SET status = 'draft', draft_text = ?1, teacher_edited = 0, updated_at = ?2
                     WHERE id = ?3",
                    params![input.draft_text, now, report.id.get()],
                )?;
                report.id
            }
            None => {
                tx.execute(
                    "INSERT INTO reports (student_id, month, status, draft_text, teacher_edited, updated_at)
                     VALUES (?1, ?2, 'draft', ?3, 0, ?4)",
                    params![input.student_id.get(), month_str, input.draft_text, now],
                )?;
                ReportId::new(tx.last_insert_rowid())
            }
        };

        tx.execute(
            "DELETE FROM report_observations WHERE report_id = ?1",
            params![report_id.get()],
        )?;
        for obs_id in used_ids {
            tx.execute(
                "INSERT INTO report_observations (report_id, observation_id) VALUES (?1, ?2)",
                params![report_id.get(), obs_id.get()],
            )?;
        }

        tx.commit()?;
        self.get_report(input.student_id, input.month)?
            .ok_or(CoreError::NotFound {
                entity: "report",
                id: report_id.get(),
            })
    }

    /// Teacher-facing editor auto-save in Report Studio. Marks `teacher_edited = true`
    /// and transitions `todo` reports with non-empty text to `draft`.
    pub fn save_teacher_report_draft(
        &mut self,
        student_id: StudentId,
        month: YearMonth,
        draft_text: &str,
    ) -> Result<Report, CoreError> {
        self.get_student(student_id)?;
        let month_str = month.to_string();
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let existing = query_report_in_tx(&tx, student_id, &month_str)?;

        let report_id = match existing {
            Some(report) => {
                let next_status = match report.status {
                    ReportStatus::Todo if !draft_text.trim().is_empty() => ReportStatus::Draft,
                    other => other,
                };
                tx.execute(
                    "UPDATE reports
                     SET status = ?1, draft_text = ?2, teacher_edited = 1, updated_at = ?3
                     WHERE id = ?4",
                    params![next_status.as_str(), draft_text, now, report.id.get()],
                )?;
                report.id
            }
            None => {
                let status = if draft_text.trim().is_empty() {
                    ReportStatus::Todo
                } else {
                    ReportStatus::Draft
                };
                tx.execute(
                    "INSERT INTO reports (student_id, month, status, draft_text, teacher_edited, updated_at)
                     VALUES (?1, ?2, ?3, ?4, 1, ?5)",
                    params![student_id.get(), month_str, status.as_str(), draft_text, now],
                )?;
                ReportId::new(tx.last_insert_rowid())
            }
        };

        tx.commit()?;
        self.get_report(student_id, month)?
            .ok_or(CoreError::NotFound {
                entity: "report",
                id: report_id.get(),
            })
    }

    /// Explicit teacher status transition (e.g. marking a Report `Done` or reopening `Done` -> `Draft`).
    pub fn set_report_status(
        &mut self,
        student_id: StudentId,
        month: YearMonth,
        status: ReportStatus,
    ) -> Result<Report, CoreError> {
        self.get_student(student_id)?;
        let month_str = month.to_string();
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let existing = query_report_in_tx(&tx, student_id, &month_str)?;

        let report_id = match existing {
            Some(report) => {
                tx.execute(
                    "UPDATE reports SET status = ?1, updated_at = ?2 WHERE id = ?3",
                    params![status.as_str(), now, report.id.get()],
                )?;
                report.id
            }
            None => {
                tx.execute(
                    "INSERT INTO reports (student_id, month, status, draft_text, teacher_edited, updated_at)
                     VALUES (?1, ?2, ?3, '', 0, ?4)",
                    params![student_id.get(), month_str, status.as_str(), now],
                )?;
                ReportId::new(tx.last_insert_rowid())
            }
        };

        tx.commit()?;
        self.get_report(student_id, month)?
            .ok_or(CoreError::NotFound {
                entity: "report",
                id: report_id.get(),
            })
    }

    /// Marks or unmarks an Observation as `Used ✓` strictly for this Student's Report in `month`.
    pub fn toggle_observation_used(
        &mut self,
        student_id: StudentId,
        month: YearMonth,
        observation_id: ObservationId,
        used: bool,
    ) -> Result<Report, CoreError> {
        self.get_student(student_id)?;
        let month_str = month.to_string();
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        validate_observations_belong_to_student(&tx, student_id, &[observation_id])?;

        let existing = query_report_in_tx(&tx, student_id, &month_str)?;
        let report_id = match existing {
            Some(report) => {
                tx.execute(
                    "UPDATE reports SET updated_at = ?1 WHERE id = ?2",
                    params![now, report.id.get()],
                )?;
                report.id
            }
            None => {
                tx.execute(
                    "INSERT INTO reports (student_id, month, status, draft_text, teacher_edited, updated_at)
                     VALUES (?1, ?2, 'todo', '', 0, ?3)",
                    params![student_id.get(), month_str, now],
                )?;
                ReportId::new(tx.last_insert_rowid())
            }
        };

        if used {
            tx.execute(
                "INSERT OR IGNORE INTO report_observations (report_id, observation_id)
                 VALUES (?1, ?2)",
                params![report_id.get(), observation_id.get()],
            )?;
        } else {
            tx.execute(
                "DELETE FROM report_observations
                 WHERE report_id = ?1 AND observation_id = ?2",
                params![report_id.get(), observation_id.get()],
            )?;
        }

        tx.commit()?;
        self.get_report(student_id, month)?
            .ok_or(CoreError::NotFound {
                entity: "report",
                id: report_id.get(),
            })
    }

    fn hydrate_report(&self, mut report: Report) -> Result<Report, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT observation_id
             FROM report_observations
             WHERE report_id = ?1
             ORDER BY observation_id ASC",
        )?;
        let rows = stmt.query_map(params![report.id.get()], |row| {
            Ok(ObservationId::new(row.get(0)?))
        })?;
        for row in rows {
            report.used_observation_ids.push(row?);
        }
        Ok(report)
    }
}

fn query_report_in_tx(
    tx: &Transaction<'_>,
    student_id: StudentId,
    month_str: &str,
) -> Result<Option<Report>, CoreError> {
    let row = tx
        .query_row(
            "SELECT id, student_id, month, status, draft_text, teacher_edited, updated_at
             FROM reports
             WHERE student_id = ?1 AND month = ?2",
            params![student_id.get(), month_str],
            map_report_base,
        )
        .optional()?;
    match row {
        Some(parsed) => Ok(Some(parsed?)),
        None => Ok(None),
    }
}

fn map_report_base(row: &rusqlite::Row<'_>) -> rusqlite::Result<Result<Report, CoreError>> {
    let id = ReportId::new(row.get(0)?);
    let student_id = StudentId::new(row.get(1)?);
    let month_raw: String = row.get(2)?;
    let status_raw: String = row.get(3)?;
    let draft_text: String = row.get(4)?;
    let teacher_edited = row.get::<_, i64>(5)? != 0;
    let updated_at: String = row.get(6)?;

    Ok((|| {
        let month = month_raw.parse::<YearMonth>()?;
        let status = status_raw.parse::<ReportStatus>()?;
        Ok(Report {
            id,
            student_id,
            month,
            status,
            draft_text,
            teacher_edited,
            updated_at,
            used_observation_ids: Vec::new(),
        })
    })())
}

fn deduplicate_observation_ids(ids: &[ObservationId]) -> Vec<ObservationId> {
    let mut seen = HashSet::new();
    let mut deduped = Vec::new();
    for &id in ids {
        if seen.insert(id) {
            deduped.push(id);
        }
    }
    deduped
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
