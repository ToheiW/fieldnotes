use rusqlite::{OptionalExtension, TransactionBehavior, params};

use crate::error::CoreError;
use crate::store::Store;
use crate::types::{DomainTag, DomainTagId};

const DEFAULT_TAG_COLOR: &str = "stone";

impl Store {
    pub fn list_domain_tags(&self) -> Result<Vec<DomainTag>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, color_token
             FROM domain_tags
             ORDER BY lower(name) ASC, id ASC",
        )?;
        let rows = stmt.query_map([], map_domain_tag)?;
        let mut tags = Vec::new();
        for row in rows {
            tags.push(row?);
        }
        Ok(tags)
    }

    pub fn get_domain_tag(&self, id: DomainTagId) -> Result<DomainTag, CoreError> {
        self.conn
            .query_row(
                "SELECT id, name, color_token FROM domain_tags WHERE id = ?1",
                params![id.get()],
                map_domain_tag,
            )
            .optional()?
            .ok_or(CoreError::NotFound {
                entity: "domain_tag",
                id: id.get(),
            })
    }

    pub fn create_domain_tag(
        &mut self,
        name: &str,
        color_token: &str,
    ) -> Result<DomainTag, CoreError> {
        let normalized_name = normalize_tag_name(name)?;
        let token = normalize_color_token(color_token);

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let res = tx.execute(
            "INSERT INTO domain_tags (name, color_token) VALUES (?1, ?2)",
            params![normalized_name, token],
        );
        if let Err(err) = res {
            return Err(map_tag_unique_error(err, &normalized_name));
        }
        let id = DomainTagId::new(tx.last_insert_rowid());
        tx.commit()?;
        self.get_domain_tag(id)
    }

    pub fn update_domain_tag(
        &mut self,
        id: DomainTagId,
        name: &str,
        color_token: &str,
    ) -> Result<DomainTag, CoreError> {
        let normalized_name = normalize_tag_name(name)?;
        let token = normalize_color_token(color_token);

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let res = tx.execute(
            "UPDATE domain_tags SET name = ?1, color_token = ?2 WHERE id = ?3",
            params![normalized_name, token, id.get()],
        );
        let updated = match res {
            Ok(count) => count,
            Err(err) => return Err(map_tag_unique_error(err, &normalized_name)),
        };
        if updated == 0 {
            return Err(CoreError::NotFound {
                entity: "domain_tag",
                id: id.get(),
            });
        }
        tx.commit()?;
        self.get_domain_tag(id)
    }

    pub fn delete_domain_tag(&mut self, id: DomainTagId) -> Result<(), CoreError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let deleted = tx.execute("DELETE FROM domain_tags WHERE id = ?1", params![id.get()])?;
        if deleted == 0 {
            return Err(CoreError::NotFound {
                entity: "domain_tag",
                id: id.get(),
            });
        }
        tx.commit()?;
        Ok(())
    }

    pub fn get_or_create_domain_tag(&mut self, name: &str) -> Result<DomainTag, CoreError> {
        let normalized_name = normalize_tag_name(name)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let existing: Option<DomainTag> = tx
            .query_row(
                "SELECT id, name, color_token FROM domain_tags WHERE lower(name) = lower(?1)",
                params![normalized_name],
                map_domain_tag,
            )
            .optional()?;
        if let Some(tag) = existing {
            tx.commit()?;
            return Ok(tag);
        }
        tx.execute(
            "INSERT INTO domain_tags (name, color_token) VALUES (?1, ?2)",
            params![normalized_name, DEFAULT_TAG_COLOR],
        )?;
        let id = DomainTagId::new(tx.last_insert_rowid());
        tx.commit()?;
        self.get_domain_tag(id)
    }
}

fn map_domain_tag(row: &rusqlite::Row<'_>) -> rusqlite::Result<DomainTag> {
    Ok(DomainTag {
        id: DomainTagId::new(row.get(0)?),
        name: row.get(1)?,
        color_token: row.get(2)?,
    })
}

fn normalize_tag_name(name: &str) -> Result<String, CoreError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(CoreError::Validation(
            "domain tag name cannot be empty".to_owned(),
        ));
    }
    Ok(trimmed.to_owned())
}

fn normalize_color_token(token: &str) -> String {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        DEFAULT_TAG_COLOR.to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn map_tag_unique_error(err: rusqlite::Error, name: &str) -> CoreError {
    if matches!(
        err,
        rusqlite::Error::SqliteFailure(code, _)
            if code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE
    ) {
        CoreError::DuplicateDomainTag {
            name: name.to_owned(),
        }
    } else {
        CoreError::Database(err)
    }
}
