use rusqlite::{OptionalExtension, TransactionBehavior, params};

use crate::error::CoreError;
use crate::store::Store;
use crate::types::AppSettings;

const COVERAGE_RADAR_TARGET_KEY: &str = "coverage_radar_target";
const DEFAULT_COVERAGE_RADAR_TARGET: u32 = 3;

impl Store {
    pub fn get_settings(&self) -> Result<AppSettings, CoreError> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                params![COVERAGE_RADAR_TARGET_KEY],
                |row| row.get(0),
            )
            .optional()?;

        let coverage_radar_target = match raw {
            Some(value) => value
                .parse::<u32>()
                .unwrap_or(DEFAULT_COVERAGE_RADAR_TARGET)
                .max(1),
            None => DEFAULT_COVERAGE_RADAR_TARGET,
        };

        Ok(AppSettings {
            coverage_radar_target,
        })
    }

    pub fn set_coverage_radar_target(&mut self, target: u32) -> Result<AppSettings, CoreError> {
        if target == 0 {
            return Err(CoreError::Validation(
                "coverage_radar_target must be at least 1".to_owned(),
            ));
        }

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![COVERAGE_RADAR_TARGET_KEY, target.to_string()],
        )?;
        tx.commit()?;
        self.get_settings()
    }
}
