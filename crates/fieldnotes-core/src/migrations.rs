use rusqlite::{Connection, TransactionBehavior, params};

use crate::error::CoreError;
use crate::types::now_utc_rfc3339;

struct Migration {
    version: i64,
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "0001_initial",
        sql: include_str!("../migrations/0001_initial.sql"),
    },
    Migration {
        version: 2,
        name: "0002_observations",
        sql: include_str!("../migrations/0002_observations.sql"),
    },
    Migration {
        version: 3,
        name: "0003_inbox_items",
        sql: include_str!("../migrations/0003_inbox_items.sql"),
    },
    Migration {
        version: 4,
        name: "0004_reports",
        sql: include_str!("../migrations/0004_reports.sql"),
    },
    Migration {
        version: 5,
        name: "0005_collation",
        sql: include_str!("../migrations/0005_collation.sql"),
    },
];

pub fn apply_migrations(conn: &mut Connection) -> Result<(), CoreError> {
    // Use BEGIN IMMEDIATE so concurrent openers (app + MCP) queue on busy_timeout
    // instead of failing on a deferred read-to-write lock upgrade.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;

    for migration in MIGRATIONS {
        let already_applied: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = ?1)",
            params![migration.version],
            |row| row.get(0),
        )?;
        if !already_applied {
            tx.execute_batch(migration.sql)?;
            let now = now_utc_rfc3339()?;
            tx.execute(
                "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
                params![migration.version, migration.name, now],
            )?;
        }
    }

    tx.commit()?;
    Ok(())
}
