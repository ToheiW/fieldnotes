use std::str::FromStr;

use rusqlite::{OptionalExtension, TransactionBehavior, params};

use crate::error::CoreError;
use crate::store::Store;
use crate::store::observations::insert_observation_in_tx;
use crate::types::{
    ClassId, CreateInboxItem, CreateObservation, InboxItem, InboxItemId, InboxItemSource,
    Observation, normalize_utc_rfc3339, now_utc_rfc3339,
};

impl Store {
    pub fn create_inbox_item(&mut self, input: &CreateInboxItem) -> Result<InboxItem, CoreError> {
        self.get_class(input.class_id)?;
        let raw_text = input.raw_text.trim();
        if raw_text.is_empty() {
            return Err(CoreError::Validation(
                "inbox item text cannot be empty".to_owned(),
            ));
        }

        let captured_at = match input.captured_at.as_deref() {
            Some(ts) if !ts.trim().is_empty() => normalize_utc_rfc3339(ts)?,
            _ => now_utc_rfc3339()?,
        };

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO inbox_items (class_id, raw_text, source, captured_at, resolved_at)
             VALUES (?1, ?2, ?3, ?4, NULL)",
            params![
                input.class_id.get(),
                raw_text,
                input.source.as_str(),
                captured_at
            ],
        )?;
        let id = InboxItemId::new(tx.last_insert_rowid());
        tx.commit()?;

        self.get_inbox_item(id)
    }

    pub fn get_inbox_item(&self, id: InboxItemId) -> Result<InboxItem, CoreError> {
        self.conn
            .query_row(
                "SELECT id, class_id, raw_text, source, captured_at, resolved_at
                 FROM inbox_items
                 WHERE id = ?1",
                params![id.get()],
                map_inbox_item_row,
            )
            .optional()?
            .ok_or(CoreError::NotFound {
                entity: "inbox_item",
                id: id.get(),
            })
    }

    pub fn list_inbox_items(
        &self,
        class_id: ClassId,
        include_resolved: bool,
    ) -> Result<Vec<InboxItem>, CoreError> {
        self.get_class(class_id)?;
        let sql = if include_resolved {
            "SELECT id, class_id, raw_text, source, captured_at, resolved_at
             FROM inbox_items
             WHERE class_id = ?1
             ORDER BY captured_at DESC, id DESC"
        } else {
            "SELECT id, class_id, raw_text, source, captured_at, resolved_at
             FROM inbox_items
             WHERE class_id = ?1 AND resolved_at IS NULL
             ORDER BY captured_at DESC, id DESC"
        };

        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map(params![class_id.get()], map_inbox_item_row)?;
        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }
        Ok(items)
    }

    pub fn count_unresolved_inbox_items(&self, class_id: ClassId) -> Result<u32, CoreError> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM inbox_items WHERE class_id = ?1 AND resolved_at IS NULL",
            params![class_id.get()],
            |row| row.get(0),
        )?;
        Ok(u32::try_from(count).unwrap_or(u32::MAX))
    }

    pub fn resolve_inbox_item(&mut self, id: InboxItemId) -> Result<InboxItem, CoreError> {
        let now = now_utc_rfc3339()?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let updated = tx.execute(
            "UPDATE inbox_items
             SET resolved_at = COALESCE(resolved_at, ?1)
             WHERE id = ?2",
            params![now, id.get()],
        )?;
        if updated == 0 {
            return Err(CoreError::NotFound {
                entity: "inbox_item",
                id: id.get(),
            });
        }
        tx.commit()?;
        self.get_inbox_item(id)
    }

    /// Atomically converts/splits an unresolved Inbox Item into one or more Observations
    /// and marks the Inbox Item resolved in a single `BEGIN IMMEDIATE` transaction.
    pub fn triage_inbox_item(
        &mut self,
        id: InboxItemId,
        observations: &[CreateObservation],
    ) -> Result<(InboxItem, Vec<Observation>), CoreError> {
        if observations.is_empty() {
            return Err(CoreError::Validation(
                "triaging an inbox item requires at least one observation; use resolve_inbox_item to dismiss".to_owned(),
            ));
        }

        let item = self.get_inbox_item(id)?;
        if item.resolved_at.is_some() {
            return Err(CoreError::Validation(format!(
                "inbox item {} is already resolved",
                id.get()
            )));
        }

        for obs in observations {
            if obs.class_id != item.class_id {
                return Err(CoreError::Validation(format!(
                    "observation class {} does not match inbox item class {}",
                    obs.class_id.get(),
                    item.class_id.get()
                )));
            }
        }

        let now = now_utc_rfc3339()?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;

        let mut created_ids = Vec::with_capacity(observations.len());
        for obs in observations {
            created_ids.push(insert_observation_in_tx(&tx, obs)?);
        }

        let updated = tx.execute(
            "UPDATE inbox_items
             SET resolved_at = ?1
             WHERE id = ?2 AND resolved_at IS NULL",
            params![now, id.get()],
        )?;
        if updated == 0 {
            return Err(CoreError::Validation(format!(
                "inbox item {} is already resolved",
                id.get()
            )));
        }

        tx.commit()?;

        let resolved = self.get_inbox_item(id)?;
        let mut created = Vec::with_capacity(created_ids.len());
        for obs_id in created_ids {
            created.push(self.get_observation(obs_id)?);
        }
        Ok((resolved, created))
    }
}

fn map_inbox_item_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<InboxItem> {
    let source_raw: String = row.get(3)?;
    let source = InboxItemSource::from_str(&source_raw).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(3, rusqlite::types::Type::Text, Box::new(err))
    })?;
    Ok(InboxItem {
        id: InboxItemId::new(row.get(0)?),
        class_id: ClassId::new(row.get(1)?),
        raw_text: row.get(2)?,
        source,
        captured_at: row.get(4)?,
        resolved_at: row.get(5)?,
    })
}
