//! Core domain types, SQLite persistence, and business invariants for FieldNotes.

pub mod error;
pub mod migrations;
pub mod store;
pub mod types;

pub use error::CoreError;
pub use store::{DB_PATH_ENV, Store, resolve_db_path};
pub use types::{
    AppSettings, Class, ClassId, CreateClass, CreateStudent, DomainTag, DomainTagId, GroupId,
    InboxItemId, ObservationId, ReportId, Student, StudentId, UpdateClass, UpdateStudent,
    UpsertStudent, YearMonth, now_utc_rfc3339,
};
