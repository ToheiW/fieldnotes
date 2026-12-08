use serde::{Deserialize, Serialize};

use super::ids::{ClassId, DomainTagId, ReportId, StudentId};
use super::reports::ReportStatus;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Class {
    pub id: ClassId,
    pub name: String,
    pub academic_year: String,
    pub archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateClass {
    pub name: String,
    pub academic_year: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateClass {
    pub name: String,
    pub academic_year: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Student {
    pub id: StudentId,
    pub class_id: ClassId,
    pub full_name: String,
    pub short_name: String,
    pub nickname: Option<String>,
    pub pronouns: String,
    pub avatar_color: String,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateStudent {
    pub class_id: ClassId,
    pub full_name: String,
    pub short_name: String,
    pub nickname: Option<String>,
    pub pronouns: String,
    pub avatar_color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateStudent {
    pub full_name: String,
    pub short_name: String,
    pub nickname: Option<String>,
    pub pronouns: String,
    pub avatar_color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpsertStudent {
    pub full_name: String,
    pub short_name: String,
    /// `None` preserves existing nickname on update; `Some(None)` clears it; `Some(Some(v))` sets it.
    pub nickname: Option<Option<String>>,
    pub pronouns: Option<String>,
    pub avatar_color: Option<String>,
    pub active: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainTag {
    pub id: DomainTagId,
    pub name: String,
    pub color_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub coverage_radar_target: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverageStatus {
    Zero,
    Low,
    Good,
}

impl CoverageStatus {
    #[must_use]
    pub const fn classify(count: u32, target: u32) -> Self {
        if count == 0 {
            Self::Zero
        } else if count < target {
            Self::Low
        } else {
            Self::Good
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageRadarEntry {
    pub student: Student,
    pub observation_count: u32,
    pub target: u32,
    pub status: CoverageStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudentWithCoverage {
    pub student: Student,
    pub observation_count: u32,
    pub target: u32,
    pub coverage_status: CoverageStatus,
    pub report_status: ReportStatus,
    pub report_id: Option<ReportId>,
    pub teacher_edited: bool,
}
