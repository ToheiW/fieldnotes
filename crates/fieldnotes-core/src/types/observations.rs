use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

use super::ids::{ClassId, DomainTagId, InboxItemId, ObservationId, StudentId};
use super::reports::ObservationGroupRef;
use super::roster::{DomainTag, Student};
use super::year_month::YearMonth;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observation {
    pub id: ObservationId,
    pub class_id: ClassId,
    pub raw_text: String,
    pub is_quote: bool,
    pub is_milestone: bool,
    pub starred: bool,
    pub context_text: Option<String>,
    pub observed_at: String,
    pub created_at: String,
    pub updated_at: String,
    pub students: Vec<Student>,
    pub domain_tags: Vec<DomainTag>,
    #[serde(default)]
    pub used_in_report: bool,
    #[serde(default)]
    pub used_by_student_ids: Vec<StudentId>,
    #[serde(default)]
    pub collation_group: Option<ObservationGroupRef>,
    #[serde(default)]
    pub collation_groups: Vec<ObservationGroupRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateObservation {
    pub class_id: ClassId,
    pub raw_text: String,
    pub student_ids: Vec<StudentId>,
    pub is_quote: bool,
    pub is_milestone: bool,
    pub starred: bool,
    pub context_text: Option<String>,
    pub observed_at: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateObservation {
    pub raw_text: String,
    pub student_ids: Vec<StudentId>,
    pub is_quote: bool,
    pub is_milestone: bool,
    pub starred: bool,
    pub context_text: Option<String>,
    pub observed_at: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationFilter {
    pub class_id: ClassId,
    pub student_id: Option<StudentId>,
    pub month: Option<YearMonth>,
    pub since: Option<String>,
    pub until: Option<String>,
    pub include_prior_unused: bool,
    pub include_used: bool,
    pub include_duplicates: bool,
    pub starred_only: bool,
    pub domain_tag_ids: Vec<DomainTagId>,
    pub search_query: Option<String>,
}

impl Default for ObservationFilter {
    fn default() -> Self {
        Self {
            class_id: ClassId::new(0),
            student_id: None,
            month: None,
            since: None,
            until: None,
            include_prior_unused: false,
            include_used: true,
            include_duplicates: true,
            starred_only: false,
            domain_tag_ids: Vec::new(),
            search_query: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InboxItemSource {
    QuickCapture,
    ManualPaste,
    Mcp,
}

impl InboxItemSource {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::QuickCapture => "quick_capture",
            Self::ManualPaste => "manual_paste",
            Self::Mcp => "mcp",
        }
    }
}

impl FromStr for InboxItemSource {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "quick_capture" => Ok(Self::QuickCapture),
            "manual_paste" => Ok(Self::ManualPaste),
            "mcp" => Ok(Self::Mcp),
            other => Err(CoreError::Validation(format!(
                "invalid inbox item source '{other}'"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxItem {
    pub id: InboxItemId,
    pub class_id: ClassId,
    pub raw_text: String,
    pub source: InboxItemSource,
    pub captured_at: String,
    pub resolved_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateInboxItem {
    pub class_id: ClassId,
    pub raw_text: String,
    pub source: InboxItemSource,
    pub captured_at: Option<String>,
}
