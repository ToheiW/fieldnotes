use rusqlite::types::Value as SqlValue;
use rusqlite::{params, params_from_iter};

use crate::error::CoreError;
use crate::store::Store;
use crate::store::helpers::map_student;
use crate::types::{
    ClassId, CollationGroupType, DomainTag, DomainTagId, GroupId, Observation, ObservationGroupRef,
    ObservationId, StudentId, YearMonth,
};

impl Store {
    pub(super) fn hydrate_observation(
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
        let student_rows = student_stmt.query_map(params![obs.id.get()], map_student)?;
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

        obs.used_by_student_ids = self.load_used_by_student_ids(obs.id, month_scope)?;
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

    fn load_used_by_student_ids(
        &self,
        obs_id: ObservationId,
        month_scope: Option<YearMonth>,
    ) -> Result<Vec<StudentId>, CoreError> {
        let mut ids = Vec::new();
        if let Some(month) = month_scope {
            let month_str = month.to_string();
            let mut used_stmt = self.conn.prepare(
                "SELECT DISTINCT r.student_id
                 FROM report_observations ro
                 INNER JOIN reports r ON r.id = ro.report_id
                 WHERE ro.observation_id = ?1 AND r.month = ?2
                 ORDER BY r.student_id ASC",
            )?;
            let used_rows = used_stmt.query_map(params![obs_id.get(), month_str], |row| {
                Ok(StudentId::new(row.get(0)?))
            })?;
            for row in used_rows {
                ids.push(row?);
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
                .query_map(params![obs_id.get()], |row| Ok(StudentId::new(row.get(0)?)))?;
            for row in used_rows {
                ids.push(row?);
            }
        }
        Ok(ids)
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

pub(super) fn map_observation_base(row: &rusqlite::Row<'_>) -> rusqlite::Result<Observation> {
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
