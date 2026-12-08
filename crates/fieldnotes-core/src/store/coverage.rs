use rusqlite::params;

use crate::error::CoreError;
use crate::store::Store;
use crate::types::{
    ClassId, CoverageRadarEntry, CoverageStatus, ReportId, ReportStatus, Student, StudentId,
    StudentWithCoverage, YearMonth,
};

impl Store {
    /// Computes monthly Coverage Radar entries for all active Students in `class_id`,
    /// sorted lowest-count first with case-insensitive alphabetical tie-breaking.
    pub fn list_coverage_radar(
        &self,
        class_id: ClassId,
        month: YearMonth,
    ) -> Result<Vec<CoverageRadarEntry>, CoreError> {
        let entries = self.list_students_with_coverage(class_id, month)?;
        Ok(entries
            .into_iter()
            .map(|entry| CoverageRadarEntry {
                student: entry.student,
                observation_count: entry.observation_count,
                target: entry.target,
                status: entry.coverage_status,
            })
            .collect())
    }

    /// Computes monthly Coverage Radar counts/status combined with each active Student's
    /// Report status (`todo`, `draft`, `done`) for `month`.
    pub fn list_students_with_coverage(
        &self,
        class_id: ClassId,
        month: YearMonth,
    ) -> Result<Vec<StudentWithCoverage>, CoreError> {
        self.get_class(class_id)?;
        let target = self.get_settings()?.coverage_radar_target;
        let start = format!("{month}-01T00:00:00Z");
        let end_exclusive = format!("{}-01T00:00:00Z", month.next());
        let month_str = month.to_string();

        let mut stmt = self.conn.prepare(
            "SELECT s.id, s.class_id, s.full_name, s.short_name, s.nickname,
                    s.pronouns, s.avatar_color, s.active, s.created_at, s.updated_at,
                    (
                        SELECT COUNT(DISTINCT o.id)
                        FROM observation_students os
                        INNER JOIN observations o ON o.id = os.observation_id
                        WHERE os.student_id = s.id
                          AND o.class_id = ?1
                          AND o.observed_at >= ?2
                          AND o.observed_at < ?3
                          AND NOT EXISTS (
                              SELECT 1
                              FROM collation_group_observations cgo
                              INNER JOIN collation_groups cg ON cg.id = cgo.group_id
                              WHERE cgo.observation_id = o.id
                                AND cgo.student_id = s.id
                                AND cgo.month = ?4
                                AND cg.group_type = 'duplicate_cluster'
                          )
                    ) AS observation_count,
                    r.id AS report_id,
                    r.status AS report_status,
                    COALESCE(r.teacher_edited, 0) AS teacher_edited
             FROM students s
             LEFT JOIN reports r
                ON r.student_id = s.id AND r.month = ?4
             WHERE s.class_id = ?1 AND s.active = 1
             ORDER BY observation_count ASC, lower(s.short_name) ASC, s.id ASC",
        )?;

        let rows = stmt.query_map(
            params![class_id.get(), start, end_exclusive, month_str],
            |row| {
                let student = Student {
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
                };
                let count_raw: i64 = row.get(10)?;
                let observation_count = u32::try_from(count_raw).unwrap_or(0);
                let report_id: Option<i64> = row.get(11)?;
                let report_status_raw: Option<String> = row.get(12)?;
                let teacher_edited = row.get::<_, i64>(13)? != 0;

                Ok((
                    student,
                    observation_count,
                    report_id.map(ReportId::new),
                    report_status_raw,
                    teacher_edited,
                ))
            },
        )?;

        let mut entries = Vec::new();
        for row in rows {
            let (student, observation_count, report_id, report_status_raw, teacher_edited) = row?;
            let report_status = match report_status_raw {
                Some(raw) => raw.parse::<ReportStatus>()?,
                None => ReportStatus::Todo,
            };
            entries.push(StudentWithCoverage {
                student,
                observation_count,
                target,
                coverage_status: CoverageStatus::classify(observation_count, target),
                report_status,
                report_id,
                teacher_edited,
            });
        }
        Ok(entries)
    }
}
