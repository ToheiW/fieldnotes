//! Core domain types, SQLite persistence, and business invariants for FieldNotes.

pub mod error;
pub mod migrations;
pub mod parser;
pub mod store;
pub mod types;

pub use error::CoreError;
pub use parser::{
    CaptureTrigger, ParsedQuickCapture, active_capture_trigger, apply_student_completion,
    apply_tag_completion, parse_quick_capture,
};
pub use store::{DB_PATH_ENV, Store, resolve_db_path};
pub use types::{
    AppSettings, Class, ClassId, CollationGroup, CollationGroupType, CoverageRadarEntry,
    CoverageStatus, CreateClass, CreateInboxItem, CreateObservation, CreateStudent, DomainTag,
    DomainTagId, GroupId, GroupObservations, InboxItem, InboxItemId, InboxItemSource, Observation,
    ObservationFilter, ObservationGroupRef, ObservationId, Report, ReportId, ReportStatus,
    SaveReportDraft, Student, StudentId, StudentWithCoverage, UpdateClass, UpdateObservation,
    UpdateStudent, UpsertStudent, YearMonth, normalize_date_or_timestamp, normalize_utc_rfc3339,
    now_utc_rfc3339,
};
