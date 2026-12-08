use fieldnotes_core::{
    Observation, Report, ReportStatus, StudentId, StudentWithCoverage, YearMonth,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutoSaveStatus {
    #[default]
    Idle,
    Unsaved,
    Saving,
    Saved,
}

impl AutoSaveStatus {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Idle => "",
            Self::Unsaved => "Unsaved changes",
            Self::Saving => "Saving…",
            Self::Saved => "Saved",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ReportStudioStudentData {
    pub student_id: StudentId,
    pub month: YearMonth,
    pub report: Option<Report>,
    pub previous_report: Option<Report>,
    pub evidence: Vec<Observation>,
}

#[derive(Debug, Clone, Default)]
pub struct ReportStudioState {
    pub selected_student_id: Option<StudentId>,
    pub student_search_query: String,
    pub compare_prev_month: bool,
    pub draft_text: String,
    pub last_saved_text: String,
    pub auto_save_status: AutoSaveStatus,
    pub copied_feedback: bool,
    pub previous_report: Option<Report>,
    pub student_evidence: Vec<Observation>,
}

impl ReportStudioState {
    pub fn set_student_search(&mut self, query: impl Into<String>) {
        self.student_search_query = query.into();
    }

    #[must_use]
    pub fn word_count(&self) -> usize {
        count_words(&self.draft_text)
    }

    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.draft_text != self.last_saved_text
    }

    pub fn select_student(&mut self, student_id: StudentId, existing_report: Option<&Report>) {
        self.selected_student_id = Some(student_id);
        let text = existing_report
            .map(|r| r.draft_text.clone())
            .unwrap_or_default();
        self.draft_text.clone_from(&text);
        self.last_saved_text = text;
        self.auto_save_status = AutoSaveStatus::Idle;
        self.copied_feedback = false;
        self.previous_report = None;
        self.student_evidence.clear();
    }

    pub fn clear_selection(&mut self) {
        self.selected_student_id = None;
        self.draft_text.clear();
        self.last_saved_text.clear();
        self.auto_save_status = AutoSaveStatus::Idle;
        self.copied_feedback = false;
        self.previous_report = None;
        self.student_evidence.clear();
    }

    pub fn on_draft_text_changed(&mut self, next_text: String) {
        self.draft_text = next_text;
        self.copied_feedback = false;
        self.auto_save_status = if self.is_dirty() {
            AutoSaveStatus::Unsaved
        } else {
            AutoSaveStatus::Saved
        };
    }

    pub fn mark_saving(&mut self) {
        self.auto_save_status = AutoSaveStatus::Saving;
    }

    pub fn mark_saved(&mut self, saved_text: &str) {
        self.last_saved_text = saved_text.to_owned();
        if self.draft_text == saved_text {
            self.auto_save_status = AutoSaveStatus::Saved;
        } else {
            self.auto_save_status = AutoSaveStatus::Unsaved;
        }
    }

    pub fn toggle_compare_prev_month(&mut self) {
        self.compare_prev_month = !self.compare_prev_month;
    }

    pub fn mark_copied(&mut self) {
        self.copied_feedback = true;
    }

    pub fn apply_student_data(&mut self, data: ReportStudioStudentData) {
        if self.selected_student_id != Some(data.student_id) {
            return;
        }
        self.previous_report = data.previous_report;
        self.student_evidence = data.evidence;
        if !self.is_dirty() {
            let text = data.report.map(|r| r.draft_text).unwrap_or_default();
            self.draft_text.clone_from(&text);
            self.last_saved_text = text;
        }
    }

    pub fn reconcile_with_snapshot(
        &mut self,
        roster: &[StudentWithCoverage],
        reports: &[Report],
    ) -> bool {
        let valid_selection = self
            .selected_student_id
            .filter(|id| roster.iter().any(|entry| entry.student.id == *id));

        if let Some(selected_id) = valid_selection {
            if !self.is_dirty() {
                let text = reports
                    .iter()
                    .find(|r| r.student_id == selected_id)
                    .map(|r| r.draft_text.clone())
                    .unwrap_or_default();
                self.draft_text.clone_from(&text);
                self.last_saved_text = text;
            }
            false
        } else if let Some(first) = roster.first() {
            let report = reports.iter().find(|r| r.student_id == first.student.id);
            self.select_student(first.student.id, report);
            true
        } else {
            self.clear_selection();
            false
        }
    }

    #[must_use]
    pub fn filter_roster<'a>(
        &self,
        roster: &'a [StudentWithCoverage],
    ) -> Vec<&'a StudentWithCoverage> {
        let query = self.student_search_query.trim().to_lowercase();
        if query.is_empty() {
            return roster.iter().collect();
        }
        roster
            .iter()
            .filter(|entry| {
                entry.student.full_name.to_lowercase().contains(&query)
                    || entry.student.short_name.to_lowercase().contains(&query)
                    || entry
                        .student
                        .nickname
                        .as_deref()
                        .is_some_and(|nick| nick.to_lowercase().contains(&query))
            })
            .collect()
    }
}

#[must_use]
pub fn progress_counts(roster: &[StudentWithCoverage]) -> (usize, usize) {
    let done = roster
        .iter()
        .filter(|entry| entry.report_status == ReportStatus::Done)
        .count();
    (done, roster.len())
}

#[must_use]
pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}
