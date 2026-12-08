use thiserror::Error;

use crate::types::Class;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid year-month '{0}': expected YYYY-MM with month 01..=12")]
    InvalidYearMonth(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("{entity} not found: {id}")]
    NotFound { entity: &'static str, id: i64 },

    #[error("short_name '{short_name}' already exists in class {class_id}")]
    DuplicateShortName { class_id: i64, short_name: String },

    #[error("domain tag '{name}' already exists")]
    DuplicateDomainTag { name: String },

    #[error("no active class exists; create a class first")]
    NoActiveClass,

    #[error("multiple active classes exist; specify class_id explicitly")]
    AmbiguousActiveClass(Vec<Class>),

    #[error("could not determine macOS Application Support directory")]
    DataDirectoryUnavailable,

    #[error("timestamp formatting error: {0}")]
    TimeFormat(String),
}
