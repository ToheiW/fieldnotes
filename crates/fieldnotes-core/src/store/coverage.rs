use rusqlite::params;

use crate::error::CoreError;
use crate::store::Store;
use crate::types::{ClassId, CoverageRadarEntry, CoverageStatus, Student, StudentId, YearMonth};

impl Store {
    /// Computes monthly Coverage Radar entries for all active Students in `class_id`,
    /// sorted lowest-count first with case-insensitive alphabetical tie-breaking.
    pub fn list_coverage_radar(
        &self,
        class_id: ClassId,
        month: YearMonth,
    ) -> Result<Vec<CoverageRadarEntry>, CoreError> {
        self.get_class(class_id)?;
        let target = self.get_settings()?.coverage_radar_target;
        let start = format!("{month}-01T00:00:00Z");
        let end_exclusive = format!("{}-01T00:00:00Z", month.next());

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
                    ) AS observation_count
             FROM students s
             WHERE s.class_id = ?1 AND s.active = 1
             ORDER BY observation_count ASC, lower(s.short_name) ASC, s.id ASC",
        )?;

        let rows = stmt.query_map(params![class_id.get(), start, end_exclusive], |row| {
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
            Ok(CoverageRadarEntry {
                student,
                observation_count,
                target,
                status: CoverageStatus::classify(observation_count, target),
            })
        })?;

        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }
        Ok(entries)
    }
}
