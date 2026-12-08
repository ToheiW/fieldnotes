use rusqlite::{OptionalExtension, TransactionBehavior, params};

use crate::error::CoreError;
use crate::store::Store;
use crate::types::{Class, ClassId, CreateClass, UpdateClass, now_utc_rfc3339};

impl Store {
    pub fn list_classes(&self, include_archived: bool) -> Result<Vec<Class>, CoreError> {
        let sql = if include_archived {
            "SELECT id, name, academic_year, archived, created_at, updated_at
             FROM classes
             ORDER BY archived ASC, academic_year DESC, name ASC, id ASC"
        } else {
            "SELECT id, name, academic_year, archived, created_at, updated_at
             FROM classes
             WHERE archived = 0
             ORDER BY academic_year DESC, name ASC, id ASC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map([], map_class)?;
        let mut classes = Vec::new();
        for row in rows {
            classes.push(row?);
        }
        Ok(classes)
    }

    pub fn get_class(&self, id: ClassId) -> Result<Class, CoreError> {
        self.conn
            .query_row(
                "SELECT id, name, academic_year, archived, created_at, updated_at
                 FROM classes
                 WHERE id = ?1",
                params![id.get()],
                map_class,
            )
            .optional()?
            .ok_or(CoreError::NotFound {
                entity: "class",
                id: id.get(),
            })
    }

    pub fn create_class(&mut self, input: &CreateClass) -> Result<Class, CoreError> {
        let name = normalize_required(&input.name, "class name")?;
        let academic_year = normalize_required(&input.academic_year, "academic_year")?;
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO classes (name, academic_year, archived, created_at, updated_at)
             VALUES (?1, ?2, 0, ?3, ?4)",
            params![name, academic_year, now, now],
        )?;
        let id = ClassId::new(tx.last_insert_rowid());
        tx.commit()?;
        self.get_class(id)
    }

    pub fn update_class(&mut self, id: ClassId, input: &UpdateClass) -> Result<Class, CoreError> {
        let name = normalize_required(&input.name, "class name")?;
        let academic_year = normalize_required(&input.academic_year, "academic_year")?;
        let now = now_utc_rfc3339()?;

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let updated = tx.execute(
            "UPDATE classes SET name = ?1, academic_year = ?2, updated_at = ?3 WHERE id = ?4",
            params![name, academic_year, now, id.get()],
        )?;
        if updated == 0 {
            return Err(CoreError::NotFound {
                entity: "class",
                id: id.get(),
            });
        }
        tx.commit()?;
        self.get_class(id)
    }

    pub fn set_class_archived(&mut self, id: ClassId, archived: bool) -> Result<Class, CoreError> {
        let now = now_utc_rfc3339()?;
        let archived_flag: i64 = i64::from(archived);

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let updated = tx.execute(
            "UPDATE classes SET archived = ?1, updated_at = ?2 WHERE id = ?3",
            params![archived_flag, now, id.get()],
        )?;
        if updated == 0 {
            return Err(CoreError::NotFound {
                entity: "class",
                id: id.get(),
            });
        }
        tx.commit()?;
        self.get_class(id)
    }

    /// Resolves an optional `class_id` using sole-active-Class default resolution.
    pub fn resolve_class_id(&self, class_id: Option<ClassId>) -> Result<ClassId, CoreError> {
        if let Some(id) = class_id {
            let class = self.get_class(id)?;
            return Ok(class.id);
        }
        let active = self.list_classes(false)?;
        match active.as_slice() {
            [] => Err(CoreError::NoActiveClass),
            [only] => Ok(only.id),
            _ => Err(CoreError::AmbiguousActiveClass(active)),
        }
    }
}

fn map_class(row: &rusqlite::Row<'_>) -> rusqlite::Result<Class> {
    Ok(Class {
        id: ClassId::new(row.get(0)?),
        name: row.get(1)?,
        academic_year: row.get(2)?,
        archived: row.get::<_, i64>(3)? != 0,
        created_at: row.get(4)?,
        updated_at: row.get(5)?,
    })
}

fn normalize_required(value: &str, field: &str) -> Result<String, CoreError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(CoreError::Validation(format!("{field} cannot be empty")));
    }
    Ok(trimmed.to_owned())
}
