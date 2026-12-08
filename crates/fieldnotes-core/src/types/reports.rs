use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

use super::ids::{GroupId, ObservationId, ReportId, StudentId};
use super::year_month::YearMonth;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    Todo,
    Draft,
    Done,
}

impl ReportStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Draft => "draft",
            Self::Done => "done",
        }
    }

    #[must_use]
    pub const fn display_label(self) -> &'static str {
        match self {
            Self::Todo => "To Do",
            Self::Draft => "Draft",
            Self::Done => "Done",
        }
    }
}

impl FromStr for ReportStatus {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "todo" => Ok(Self::Todo),
            "draft" => Ok(Self::Draft),
            "done" => Ok(Self::Done),
            other => Err(CoreError::Validation(format!(
                "invalid report status '{other}'"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub id: ReportId,
    pub student_id: StudentId,
    pub month: YearMonth,
    pub status: ReportStatus,
    pub draft_text: String,
    pub teacher_edited: bool,
    pub updated_at: String,
    pub used_observation_ids: Vec<ObservationId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveReportDraft {
    pub student_id: StudentId,
    pub month: YearMonth,
    pub draft_text: String,
    pub used_observation_ids: Vec<ObservationId>,
    pub force: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollationGroupType {
    Progression,
    DuplicateCluster,
}

impl CollationGroupType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Progression => "progression",
            Self::DuplicateCluster => "duplicate_cluster",
        }
    }
}

impl FromStr for CollationGroupType {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "progression" => Ok(Self::Progression),
            "duplicate_cluster" => Ok(Self::DuplicateCluster),
            other => Err(CoreError::Validation(format!(
                "invalid collation group_type '{other}'"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationGroupRef {
    pub group_id: GroupId,
    pub student_id: StudentId,
    pub month: YearMonth,
    pub group_type: CollationGroupType,
    pub summary_text: Option<String>,
    pub teacher_edited: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollationGroup {
    pub id: GroupId,
    pub student_id: StudentId,
    pub month: YearMonth,
    pub group_type: CollationGroupType,
    pub summary_text: Option<String>,
    pub teacher_edited: bool,
    pub created_at: String,
    pub updated_at: String,
    pub observation_ids: Vec<ObservationId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupObservations {
    pub student_id: StudentId,
    pub month: YearMonth,
    pub group_type: CollationGroupType,
    pub observation_ids: Vec<ObservationId>,
    pub summary_text: Option<String>,
    pub force: bool,
}
