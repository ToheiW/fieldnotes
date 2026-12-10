use std::collections::HashSet;

use fieldnotes_core::{
    ClassId, CoreError, CreateObservation, InboxItem, InboxItemId, InboxItemSource, Student,
    StudentId, parse_quick_capture,
};
use time::OffsetDateTime;

use crate::state::QuickCaptureDateChoice;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriageDraftObservation {
    pub raw_text: String,
    pub student_ids: Vec<StudentId>,
    pub tags: Vec<String>,
    pub is_quote: bool,
    pub is_milestone: bool,
    pub starred: bool,
    pub context_text: String,
    pub date_choice: QuickCaptureDateChoice,
    pub custom_date: String,
}

impl TriageDraftObservation {
    #[must_use]
    pub fn new(raw_text: String, default_custom_date: &str) -> Self {
        Self {
            raw_text,
            student_ids: Vec::new(),
            tags: Vec::new(),
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: String::new(),
            date_choice: QuickCaptureDateChoice::Today,
            custom_date: default_custom_date.to_owned(),
        }
    }

    pub fn toggle_student(&mut self, id: StudentId) {
        if let Some(pos) = self.student_ids.iter().position(|s| *s == id) {
            self.student_ids.remove(pos);
        } else {
            self.student_ids.push(id);
        }
    }

    pub fn toggle_tag(&mut self, name: &str) {
        if let Some(pos) = self.tags.iter().position(|t| t.eq_ignore_ascii_case(name)) {
            self.tags.remove(pos);
        } else {
            self.tags.push(name.to_owned());
        }
    }

    /// Returns `true` when the draft has non-empty observation text and at least one
    /// Student attached via selected chips or inline `@mention`.
    #[must_use]
    pub fn is_ready_with_text(&self, raw_text: &str, students: &[Student]) -> bool {
        let parsed = parse_quick_capture(raw_text, students);
        let has_student = !self.student_ids.is_empty() || !parsed.student_ids.is_empty();
        has_student && !parsed.clean_text.trim().is_empty()
    }

    #[must_use]
    pub fn is_ready(&self, students: &[Student]) -> bool {
        self.is_ready_with_text(&self.raw_text, students)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboxTriageState {
    pub inbox_item_id: InboxItemId,
    pub original_text: String,
    drafts: Vec<TriageDraftObservation>,
    pub active_draft_index: usize,
    pub error: Option<String>,
}

impl InboxTriageState {
    #[must_use]
    pub fn new(item: &InboxItem, today_iso: &str) -> Self {
        Self {
            inbox_item_id: item.id,
            original_text: item.raw_text.clone(),
            drafts: vec![TriageDraftObservation::new(
                item.raw_text.clone(),
                today_iso,
            )],
            active_draft_index: 0,
            error: None,
        }
    }

    #[must_use]
    pub fn drafts(&self) -> &[TriageDraftObservation] {
        &self.drafts
    }

    #[must_use]
    pub fn active_draft(&self) -> Option<&TriageDraftObservation> {
        let idx = self
            .active_draft_index
            .min(self.drafts.len().saturating_sub(1));
        self.drafts.get(idx)
    }

    pub fn active_draft_mut(&mut self) -> Option<&mut TriageDraftObservation> {
        let idx = self
            .active_draft_index
            .min(self.drafts.len().saturating_sub(1));
        self.drafts.get_mut(idx)
    }

    pub fn add_split(&mut self, today_iso: &str) {
        self.drafts
            .push(TriageDraftObservation::new(String::new(), today_iso));
        self.active_draft_index = self.drafts.len().saturating_sub(1);
        self.error = None;
    }

    pub fn remove_split(&mut self, index: usize) {
        if self.drafts.len() <= 1 || index >= self.drafts.len() {
            return;
        }
        self.drafts.remove(index);
        if self.active_draft_index >= self.drafts.len() {
            self.active_draft_index = self.drafts.len().saturating_sub(1);
        }
        self.error = None;
    }

    pub fn select_draft(&mut self, index: usize) {
        if index < self.drafts.len() {
            self.active_draft_index = index;
            self.error = None;
        }
    }

    pub fn set_error(&mut self, message: impl Into<String>) {
        self.error = Some(message.into());
    }

    pub fn clear_error(&mut self) {
        self.error = None;
    }

    /// Checks whether the draft at `index` is ready to submit, substituting
    /// `active_live_text` for the currently focused draft so readiness updates live.
    #[must_use]
    pub fn is_draft_ready(
        &self,
        index: usize,
        active_live_text: &str,
        students: &[Student],
    ) -> bool {
        let Some(draft) = self.drafts.get(index) else {
            return false;
        };
        let text = if index == self.active_draft_index {
            active_live_text
        } else {
            &draft.raw_text
        };
        draft.is_ready_with_text(text, students)
    }

    pub fn build_observations(
        &self,
        class_id: ClassId,
        students: &[Student],
        now_local: OffsetDateTime,
    ) -> Result<Vec<CreateObservation>, CoreError> {
        if self.drafts.is_empty() {
            return Err(CoreError::Validation(
                "Add at least one Observation or dismiss this Inbox Item".to_owned(),
            ));
        }

        let mut results = Vec::with_capacity(self.drafts.len());
        for (idx, draft) in self.drafts.iter().enumerate() {
            let label = format!("Observation #{}", idx + 1);
            let parsed = parse_quick_capture(&draft.raw_text, students);

            let mut merged_students = Vec::new();
            let mut seen_students = HashSet::new();
            for &id in &draft.student_ids {
                if seen_students.insert(id) {
                    merged_students.push(id);
                }
            }
            for id in parsed.student_ids {
                if seen_students.insert(id) {
                    merged_students.push(id);
                }
            }

            if merged_students.is_empty() {
                return Err(CoreError::Validation(format!(
                    "{label}: attach at least one Student"
                )));
            }
            if parsed.clean_text.trim().is_empty() {
                return Err(CoreError::Validation(format!(
                    "{label}: observation text cannot be empty"
                )));
            }

            let mut merged_tags = Vec::new();
            let mut seen_tags_lower = HashSet::new();
            for tag in draft.tags.iter().cloned().chain(parsed.tag_names) {
                let trimmed = tag.trim().to_owned();
                if !trimmed.is_empty() && seen_tags_lower.insert(trimmed.to_lowercase()) {
                    merged_tags.push(trimmed);
                }
            }

            let context_text = {
                let trimmed = draft.context_text.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed.to_owned())
                }
            };

            let observed_at = draft
                .date_choice
                .resolve_observed_at(&draft.custom_date, now_local)?;

            results.push(CreateObservation {
                class_id,
                raw_text: parsed.clean_text,
                student_ids: merged_students,
                is_quote: draft.is_quote,
                is_milestone: draft.is_milestone,
                starred: draft.starred,
                context_text,
                observed_at: Some(observed_at),
                tags: merged_tags,
            });
        }

        Ok(results)
    }
}

#[must_use]
pub const fn inbox_source_label(source: InboxItemSource) -> &'static str {
    match source {
        InboxItemSource::QuickCapture => "Quick Capture",
        InboxItemSource::ManualPaste => "Manual Paste",
        InboxItemSource::Mcp => "MCP Ingest",
    }
}
