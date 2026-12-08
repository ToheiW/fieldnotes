use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::format_description::well_known::Rfc3339;
use time::{Date, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

use crate::error::CoreError;

macro_rules! define_id {
    ($name:ident) => {
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub i64);

        impl $name {
            #[must_use]
            pub const fn new(value: i64) -> Self {
                Self(value)
            }

            #[must_use]
            pub const fn get(self) -> i64 {
                self.0
            }
        }

        impl From<i64> for $name {
            fn from(value: i64) -> Self {
                Self(value)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

define_id!(ClassId);
define_id!(StudentId);
define_id!(ObservationId);
define_id!(InboxItemId);
define_id!(ReportId);
define_id!(DomainTagId);
define_id!(GroupId);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YearMonth {
    year: u16,
    month: u8,
}

impl YearMonth {
    pub fn new(year: u16, month: u8) -> Result<Self, CoreError> {
        if !(1..=12).contains(&month) || !(1900..=9999).contains(&year) {
            return Err(CoreError::InvalidYearMonth(format!("{year:04}-{month:02}")));
        }
        Ok(Self { year, month })
    }

    #[must_use]
    pub const fn year(self) -> u16 {
        self.year
    }

    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    #[must_use]
    pub const fn prev(self) -> Self {
        if self.month == 1 {
            Self {
                year: self.year.saturating_sub(1),
                month: 12,
            }
        } else {
            Self {
                year: self.year,
                month: self.month - 1,
            }
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        if self.month == 12 {
            Self {
                year: self.year.saturating_add(1),
                month: 1,
            }
        } else {
            Self {
                year: self.year,
                month: self.month + 1,
            }
        }
    }

    #[must_use]
    pub fn display_label(self) -> String {
        let month_name = match self.month {
            1 => "Jan",
            2 => "Feb",
            3 => "Mar",
            4 => "Apr",
            5 => "May",
            6 => "Jun",
            7 => "Jul",
            8 => "Aug",
            9 => "Sep",
            10 => "Oct",
            11 => "Nov",
            12 => "Dec",
            _ => "???",
        };
        format!("{month_name} {}", self.year)
    }

    /// Returns the inclusive UTC RFC 3339 start timestamp for the last `days` calendar
    /// days of this month (used as the fallback late-month rollover tail window).
    #[must_use]
    pub fn tail_window_start_utc(self, days: u8) -> String {
        let month_enum = Month::try_from(self.month).unwrap_or(Month::January);
        let days_in_month = time::util::days_in_month(month_enum, i32::from(self.year));
        let span = days.clamp(1, days_in_month);
        let start_day = days_in_month - span + 1;
        format!(
            "{:04}-{:02}-{:02}T00:00:00Z",
            self.year, self.month, start_day
        )
    }
}

impl fmt::Display for YearMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

impl FromStr for YearMonth {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();
        if bytes.len() != 7 || bytes[4] != b'-' {
            return Err(CoreError::InvalidYearMonth(s.to_owned()));
        }
        let year = s[0..4]
            .parse::<u16>()
            .map_err(|_| CoreError::InvalidYearMonth(s.to_owned()))?;
        let month = s[5..7]
            .parse::<u8>()
            .map_err(|_| CoreError::InvalidYearMonth(s.to_owned()))?;
        Self::new(year, month)
    }
}

impl Serialize for YearMonth {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for YearMonth {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        raw.parse::<Self>().map_err(serde::de::Error::custom)
    }
}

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
    pub nickname: Option<String>,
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

pub fn now_utc_rfc3339() -> Result<String, CoreError> {
    let dt = OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .map_err(|err| CoreError::TimeFormat(err.to_string()))?;
    dt.format(&Rfc3339)
        .map_err(|err| CoreError::TimeFormat(err.to_string()))
}

/// Normalizes an RFC 3339 timestamp to whole-second UTC (`YYYY-MM-DDTHH:MM:SSZ`)
/// so SQLite string comparisons match chronological order.
pub fn normalize_utc_rfc3339(raw: &str) -> Result<String, CoreError> {
    let trimmed = raw.trim();
    let parsed = OffsetDateTime::parse(trimmed, &Rfc3339).map_err(|err| {
        CoreError::Validation(format!("invalid RFC 3339 timestamp '{trimmed}': {err}"))
    })?;
    let utc = parsed
        .to_offset(UtcOffset::UTC)
        .replace_nanosecond(0)
        .map_err(|err| CoreError::TimeFormat(err.to_string()))?;
    utc.format(&Rfc3339)
        .map_err(|err| CoreError::TimeFormat(err.to_string()))
}

/// Parses either a full RFC 3339 timestamp or a `YYYY-MM-DD` date bound into UTC RFC 3339.
/// When `end_of_day` is true, plain dates expand to `23:59:59Z`; otherwise `00:00:00Z`.
pub fn normalize_date_or_timestamp(raw: &str, end_of_day: bool) -> Result<String, CoreError> {
    let trimmed = raw.trim();
    if trimmed.len() == 10 && trimmed.as_bytes()[4] == b'-' && trimmed.as_bytes()[7] == b'-' {
        let year = trimmed[0..4]
            .parse::<i32>()
            .map_err(|_| CoreError::Validation(format!("invalid date '{trimmed}'")))?;
        let month_num = trimmed[5..7]
            .parse::<u8>()
            .map_err(|_| CoreError::Validation(format!("invalid date '{trimmed}'")))?;
        let day = trimmed[8..10]
            .parse::<u8>()
            .map_err(|_| CoreError::Validation(format!("invalid date '{trimmed}'")))?;
        let month = Month::try_from(month_num)
            .map_err(|_| CoreError::Validation(format!("invalid date '{trimmed}'")))?;
        let date = Date::from_calendar_date(year, month, day)
            .map_err(|_| CoreError::Validation(format!("invalid date '{trimmed}'")))?;
        let time = if end_of_day {
            Time::from_hms(23, 59, 59)
        } else {
            Time::from_hms(0, 0, 0)
        }
        .map_err(|err| CoreError::TimeFormat(err.to_string()))?;
        let dt = PrimitiveDateTime::new(date, time).assume_utc();
        return dt
            .format(&Rfc3339)
            .map_err(|err| CoreError::TimeFormat(err.to_string()));
    }
    normalize_utc_rfc3339(trimmed)
}
