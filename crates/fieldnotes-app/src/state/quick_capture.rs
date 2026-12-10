use std::collections::HashSet;

use fieldnotes_core::{
    CaptureTrigger, ClassId, CoreError, CreateInboxItem, CreateObservation, DomainTag,
    InboxItemSource, Student, StudentId, active_capture_trigger, parse_quick_capture,
};
use time::format_description::well_known::Rfc3339;
use time::{Date, Duration, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuickCaptureDateChoice {
    #[default]
    Today,
    Yesterday,
    Custom,
}

impl QuickCaptureDateChoice {
    pub fn resolve_observed_at(
        self,
        custom_date_input: &str,
        now_local: OffsetDateTime,
    ) -> Result<String, CoreError> {
        let target = match self {
            Self::Today => now_local,
            Self::Yesterday => now_local - Duration::days(1),
            Self::Custom => parse_custom_local_date(custom_date_input, now_local.offset())?,
        };
        let utc = target
            .to_offset(UtcOffset::UTC)
            .replace_nanosecond(0)
            .map_err(|err| CoreError::TimeFormat(err.to_string()))?;
        utc.format(&Rfc3339)
            .map_err(|err| CoreError::TimeFormat(err.to_string()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuickCaptureSubmission {
    Observation(CreateObservation),
    InboxItem(CreateInboxItem),
}

#[derive(Debug, Clone, Default)]
pub struct QuickCaptureState {
    pub open: bool,
    pub selected_student_ids: Vec<StudentId>,
    pub selected_tag_names: Vec<String>,
    pub is_quote: bool,
    pub is_milestone: bool,
    pub starred: bool,
    pub date_choice: QuickCaptureDateChoice,
    pub autocomplete_index: usize,
    pub error: Option<String>,
}

impl QuickCaptureState {
    pub fn open(&mut self) {
        self.open = true;
        self.selected_student_ids.clear();
        self.selected_tag_names.clear();
        self.is_quote = false;
        self.is_milestone = false;
        self.starred = false;
        self.date_choice = QuickCaptureDateChoice::Today;
        self.autocomplete_index = 0;
        self.error = None;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.autocomplete_index = 0;
        self.error = None;
    }

    pub fn reset_autocomplete_index(&mut self) {
        self.autocomplete_index = 0;
    }

    pub fn move_autocomplete_next(&mut self, len: usize) {
        if len > 0 {
            self.autocomplete_index = (self.autocomplete_index + 1) % len;
        }
    }

    pub fn move_autocomplete_prev(&mut self, len: usize) {
        if len > 0 {
            self.autocomplete_index = (self.autocomplete_index + len - 1) % len;
        }
    }

    pub fn toggle_student(&mut self, id: StudentId) {
        if let Some(pos) = self.selected_student_ids.iter().position(|s| *s == id) {
            self.selected_student_ids.remove(pos);
        } else {
            self.selected_student_ids.push(id);
        }
    }

    pub fn toggle_tag(&mut self, name: &str) {
        if let Some(pos) = self
            .selected_tag_names
            .iter()
            .position(|t| t.eq_ignore_ascii_case(name))
        {
            self.selected_tag_names.remove(pos);
        } else {
            self.selected_tag_names.push(name.to_owned());
        }
    }

    pub fn toggle_quote(&mut self) {
        self.is_quote = !self.is_quote;
    }

    pub fn toggle_milestone(&mut self) {
        self.is_milestone = !self.is_milestone;
    }

    pub fn toggle_starred(&mut self) {
        self.starred = !self.starred;
    }

    pub fn set_date_choice(&mut self, choice: QuickCaptureDateChoice) {
        self.date_choice = choice;
    }

    pub fn set_error(&mut self, message: impl Into<String>) {
        self.error = Some(message.into());
    }

    pub fn clear_error(&mut self) {
        self.error = None;
    }

    /// Merges chip-selected tags and inline `#tag` mentions in stable order,
    /// deduplicating case-insensitively.
    #[must_use]
    pub fn merged_tag_names(&self, parsed_tag_names: &[String]) -> Vec<String> {
        let mut merged = Vec::new();
        let mut seen_lower = HashSet::new();
        for tag in self
            .selected_tag_names
            .iter()
            .chain(parsed_tag_names.iter())
        {
            let trimmed = tag.trim();
            if !trimmed.is_empty() && seen_lower.insert(trimmed.to_lowercase()) {
                merged.push(trimmed.to_owned());
            }
        }
        merged
    }

    /// Returns inline `#tag` names that do not yet exist in `existing_tags`,
    /// deduplicated case-insensitively for live auto-create preview pills.
    #[must_use]
    pub fn unknown_parsed_tags(
        parsed_tag_names: &[String],
        existing_tags: &[DomainTag],
    ) -> Vec<String> {
        let mut seen_lower = HashSet::new();
        let mut unknown = Vec::new();
        for name in parsed_tag_names {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let exists = existing_tags
                .iter()
                .any(|tag| tag.name.eq_ignore_ascii_case(trimmed));
            if !exists && seen_lower.insert(trimmed.to_lowercase()) {
                unknown.push(trimmed.to_owned());
            }
        }
        unknown
    }

    /// Builds either a `CreateObservation` (when at least one Student is attached
    /// via `@mention` or quick-tap chip) or a `CreateInboxItem` (`source = quick_capture`)
    /// when zero Students are attached.
    pub fn build_submission(
        &self,
        class_id: ClassId,
        raw_input: &str,
        context_input: &str,
        custom_date_input: &str,
        students: &[Student],
        now_local: OffsetDateTime,
    ) -> Result<QuickCaptureSubmission, CoreError> {
        let trimmed_raw = raw_input.trim();
        if trimmed_raw.is_empty() {
            return Err(CoreError::Validation(
                "Note text cannot be empty".to_owned(),
            ));
        }

        let parsed = parse_quick_capture(trimmed_raw, students);

        let mut merged_students = Vec::new();
        let mut seen_students = HashSet::new();
        for &id in &self.selected_student_ids {
            if seen_students.insert(id) {
                merged_students.push(id);
            }
        }
        for id in parsed.student_ids {
            if seen_students.insert(id) {
                merged_students.push(id);
            }
        }

        let timestamp = self
            .date_choice
            .resolve_observed_at(custom_date_input, now_local)?;

        if merged_students.is_empty() {
            return Ok(QuickCaptureSubmission::InboxItem(CreateInboxItem {
                class_id,
                raw_text: trimmed_raw.to_owned(),
                source: InboxItemSource::QuickCapture,
                captured_at: Some(timestamp),
            }));
        }

        if parsed.clean_text.trim().is_empty() {
            return Err(CoreError::Validation(
                "Observation text cannot be empty".to_owned(),
            ));
        }

        let merged_tags = self.merged_tag_names(&parsed.tag_names);

        let context_text = {
            let trimmed = context_input.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_owned())
            }
        };

        Ok(QuickCaptureSubmission::Observation(CreateObservation {
            class_id,
            raw_text: parsed.clean_text,
            student_ids: merged_students,
            is_quote: self.is_quote,
            is_milestone: self.is_milestone,
            starred: self.starred,
            context_text,
            observed_at: Some(timestamp),
            tags: merged_tags,
        }))
    }

    pub fn build_create_observation(
        &self,
        class_id: ClassId,
        raw_input: &str,
        context_input: &str,
        custom_date_input: &str,
        students: &[Student],
        now_local: OffsetDateTime,
    ) -> Result<CreateObservation, CoreError> {
        match self.build_submission(
            class_id,
            raw_input,
            context_input,
            custom_date_input,
            students,
            now_local,
        )? {
            QuickCaptureSubmission::Observation(obs) => Ok(obs),
            QuickCaptureSubmission::InboxItem(_) => Err(CoreError::Validation(
                "Tag at least one Student via @mention or quick-tap chip".to_owned(),
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutocompleteSuggestions {
    None,
    Students(Vec<Student>),
    Tags(Vec<DomainTag>),
}

impl AutocompleteSuggestions {
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            Self::None => 0,
            Self::Students(items) => items.len(),
            Self::Tags(items) => items.len(),
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[must_use]
pub fn autocomplete_candidates(
    raw_input: &str,
    students: &[Student],
    tags: &[DomainTag],
) -> AutocompleteSuggestions {
    match active_capture_trigger(raw_input) {
        None => AutocompleteSuggestions::None,
        Some(CaptureTrigger::Student(query)) => {
            let q = query.to_lowercase();
            let matches: Vec<Student> = students
                .iter()
                .filter(|s| {
                    s.active
                        && (q.is_empty()
                            || s.short_name.to_lowercase().contains(&q)
                            || s.full_name.to_lowercase().contains(&q)
                            || s.nickname
                                .as_deref()
                                .is_some_and(|n| n.to_lowercase().contains(&q)))
                })
                .take(6)
                .cloned()
                .collect();
            if matches.is_empty() {
                AutocompleteSuggestions::None
            } else {
                AutocompleteSuggestions::Students(matches)
            }
        }
        Some(CaptureTrigger::Tag(query)) => {
            let q = query.to_lowercase();
            let matches: Vec<DomainTag> = tags
                .iter()
                .filter(|t| q.is_empty() || t.name.to_lowercase().contains(&q))
                .take(6)
                .cloned()
                .collect();
            if matches.is_empty() {
                AutocompleteSuggestions::None
            } else {
                AutocompleteSuggestions::Tags(matches)
            }
        }
    }
}

fn parse_custom_local_date(raw: &str, offset: UtcOffset) -> Result<OffsetDateTime, CoreError> {
    let trimmed = raw.trim();
    if trimmed.len() != 10 || trimmed.as_bytes()[4] != b'-' || trimmed.as_bytes()[7] != b'-' {
        return Err(CoreError::Validation(format!(
            "invalid custom date '{trimmed}': expected YYYY-MM-DD"
        )));
    }
    let year = trimmed[0..4]
        .parse::<i32>()
        .map_err(|_| CoreError::Validation(format!("invalid custom date '{trimmed}'")))?;
    let month_num = trimmed[5..7]
        .parse::<u8>()
        .map_err(|_| CoreError::Validation(format!("invalid custom date '{trimmed}'")))?;
    let day = trimmed[8..10]
        .parse::<u8>()
        .map_err(|_| CoreError::Validation(format!("invalid custom date '{trimmed}'")))?;
    let month = Month::try_from(month_num)
        .map_err(|_| CoreError::Validation(format!("invalid custom date '{trimmed}'")))?;
    let date = Date::from_calendar_date(year, month, day)
        .map_err(|_| CoreError::Validation(format!("invalid custom date '{trimmed}'")))?;
    let noon = Time::from_hms(12, 0, 0).map_err(|err| CoreError::TimeFormat(err.to_string()))?;
    Ok(PrimitiveDateTime::new(date, noon).assume_offset(offset))
}
