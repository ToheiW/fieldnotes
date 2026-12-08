use thiserror::Error;

use crate::types::{
    Class, ClassId, GroupId, ObservationId, ReportId, ReportStatus, StudentId, YearMonth,
};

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
    DuplicateShortName {
        class_id: ClassId,
        short_name: String,
    },

    #[error("domain tag '{name}' already exists")]
    DuplicateDomainTag { name: String },

    #[error("no active class exists; create a class first")]
    NoActiveClass,

    #[error("multiple active classes exist; specify class_id explicitly")]
    AmbiguousActiveClass(Vec<Class>),

    #[error(
        "cannot overwrite report {report_id} for student {student_id} in {month}: {reason}; pass force=true to override"
    )]
    ReportOverwriteConflict {
        report_id: ReportId,
        student_id: StudentId,
        month: YearMonth,
        status: ReportStatus,
        teacher_edited: bool,
        reason: &'static str,
    },

    #[error(
        "cannot modify collation for student {student_id} in {month}: {reason}; pass force=true to override"
    )]
    CollationConflict {
        student_id: StudentId,
        month: YearMonth,
        group_id: Option<GroupId>,
        observation_ids: Vec<ObservationId>,
        reason: &'static str,
    },

    #[error("could not determine macOS Application Support directory")]
    DataDirectoryUnavailable,

    #[error("timestamp formatting error: {0}")]
    TimeFormat(String),
}
