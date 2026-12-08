pub mod daily_log;
pub mod filters;
pub mod quick_capture;
pub mod report_studio;
pub mod unsorted;

use fieldnotes_core::{
    AppSettings, Class, ClassId, CoverageRadarEntry, DomainTag, DomainTagId, InboxItem,
    Observation, Report, Student, StudentId, StudentWithCoverage, YearMonth,
};

pub use daily_log::{
    DailyLogDateGroup, DailyLogSection, ObservationEditState, format_local_time_label,
    group_observations_by_date,
};
pub use filters::{DailyLogFilterState, SearchState, SidebarFilter};
pub use quick_capture::{
    AutocompleteSuggestions, QuickCaptureDateChoice, QuickCaptureState, QuickCaptureSubmission,
    autocomplete_candidates,
};
pub use report_studio::{
    AutoSaveStatus, CollatedEvidence, CollatedGroupView, ProgressionSummaryEdit, ReportStudioState,
    ReportStudioStudentData, count_words, partition_student_evidence, progress_counts,
};
pub use unsorted::{InboxTriageState, TriageDraftObservation, inbox_source_label};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    DailyLog,
    ReportStudio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Classes,
    Students,
    DomainTags,
    Preferences,
}

#[derive(Debug, Clone)]
pub struct WorkspaceSnapshot {
    pub classes: Vec<Class>,
    pub active_class_id: Option<ClassId>,
    pub students: Vec<Student>,
    pub domain_tags: Vec<DomainTag>,
    pub settings: AppSettings,
    pub observations: Vec<Observation>,
    pub coverage_radar: Vec<CoverageRadarEntry>,
    pub report_roster: Vec<StudentWithCoverage>,
    pub reports: Vec<Report>,
    pub inbox_items: Vec<InboxItem>,
}

#[derive(Debug, Clone)]
pub struct AppState {
    pub mode: AppMode,
    pub daily_log_section: DailyLogSection,
    pub active_month: YearMonth,
    pub classes: Vec<Class>,
    pub active_class_id: Option<ClassId>,
    pub students: Vec<Student>,
    pub domain_tags: Vec<DomainTag>,
    pub settings: AppSettings,
    pub observations: Vec<Observation>,
    pub coverage_radar: Vec<CoverageRadarEntry>,
    pub report_roster: Vec<StudentWithCoverage>,
    pub reports: Vec<Report>,
    pub report_studio: ReportStudioState,
    pub daily_log_filter: DailyLogFilterState,
    pub search: SearchState,
    pub inbox_items: Vec<InboxItem>,
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    pub editing_student_id: Option<StudentId>,
    pub editing_tag_id: Option<DomainTagId>,
    pub quick_capture: QuickCaptureState,
    pub editing_observation: Option<ObservationEditState>,
    pub triaging_inbox: Option<InboxTriageState>,
    pub status_error: Option<String>,
}

impl AppState {
    #[must_use]
    pub fn new(initial_month: YearMonth) -> Self {
        Self {
            mode: AppMode::DailyLog,
            daily_log_section: DailyLogSection::AllObservations,
            active_month: initial_month,
            classes: Vec::new(),
            active_class_id: None,
            students: Vec::new(),
            domain_tags: Vec::new(),
            settings: AppSettings {
                coverage_radar_target: 3,
            },
            observations: Vec::new(),
            coverage_radar: Vec::new(),
            report_roster: Vec::new(),
            reports: Vec::new(),
            report_studio: ReportStudioState::default(),
            daily_log_filter: DailyLogFilterState::default(),
            search: SearchState::default(),
            inbox_items: Vec::new(),
            settings_open: false,
            settings_tab: SettingsTab::Classes,
            editing_student_id: None,
            editing_tag_id: None,
            quick_capture: QuickCaptureState::default(),
            editing_observation: None,
            triaging_inbox: None,
            status_error: None,
        }
    }

    pub fn apply_snapshot(&mut self, snapshot: WorkspaceSnapshot) {
        self.classes = snapshot.classes;
        self.active_class_id = snapshot.active_class_id;
        self.students = snapshot.students;
        self.domain_tags = snapshot.domain_tags;
        self.settings = snapshot.settings;
        self.observations = snapshot.observations;
        self.coverage_radar = snapshot.coverage_radar;
        self.report_roster = snapshot.report_roster;
        self.reports = snapshot.reports;
        self.report_studio
            .reconcile_with_snapshot(&self.report_roster, &self.reports);
        if let Some(selected_id) = self.daily_log_filter.selected_student_id
            && !self.students.iter().any(|s| s.id == selected_id)
        {
            self.daily_log_filter.clear_student();
        }
        self.daily_log_filter
            .selected_tag_ids
            .retain(|id| self.domain_tags.iter().any(|t| t.id == *id));
        self.inbox_items = snapshot.inbox_items;
        if let Some(triaging) = &self.triaging_inbox
            && !self
                .inbox_items
                .iter()
                .any(|item| item.id == triaging.inbox_item_id)
        {
            self.triaging_inbox = None;
        }
        self.status_error = None;
    }

    pub fn set_mode(&mut self, mode: AppMode) {
        self.mode = mode;
    }

    pub fn set_daily_log_section(&mut self, section: DailyLogSection) {
        self.daily_log_section = section;
        if section != DailyLogSection::Unsorted {
            self.triaging_inbox = None;
        }
    }

    pub fn select_class(&mut self, class_id: ClassId) {
        self.active_class_id = Some(class_id);
        self.editing_student_id = None;
        self.editing_observation = None;
        self.daily_log_filter.clear_student();
        self.search.clear();
        self.triaging_inbox = None;
        self.report_studio.clear_selection();
    }

    pub fn prev_month(&mut self) {
        self.active_month = self.active_month.prev();
        self.editing_observation = None;
        self.report_studio.last_saved_text.clear();
        self.report_studio.draft_text.clear();
        self.report_studio.auto_save_status = AutoSaveStatus::Idle;
        self.report_studio.previous_report = None;
        self.report_studio.student_evidence.clear();
        self.report_studio.collation_groups.clear();
        self.report_studio.expanded_duplicate_clusters.clear();
        self.report_studio.editing_progression_summary = None;
    }

    pub fn next_month(&mut self) {
        self.active_month = self.active_month.next();
        self.editing_observation = None;
        self.report_studio.last_saved_text.clear();
        self.report_studio.draft_text.clear();
        self.report_studio.auto_save_status = AutoSaveStatus::Idle;
        self.report_studio.previous_report = None;
        self.report_studio.student_evidence.clear();
        self.report_studio.collation_groups.clear();
        self.report_studio.expanded_duplicate_clusters.clear();
        self.report_studio.editing_progression_summary = None;
    }

    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.settings_open = true;
        self.settings_tab = tab;
        self.quick_capture.close();
        self.status_error = None;
    }

    pub fn close_settings(&mut self) {
        self.settings_open = false;
        self.editing_student_id = None;
        self.editing_tag_id = None;
    }

    pub fn set_settings_tab(&mut self, tab: SettingsTab) {
        self.settings_tab = tab;
        self.editing_student_id = None;
        self.editing_tag_id = None;
        self.status_error = None;
    }

    pub fn open_quick_capture(&mut self) {
        self.settings_open = false;
        self.quick_capture.open();
    }

    pub fn close_quick_capture(&mut self) {
        self.quick_capture.close();
    }

    pub fn begin_edit_observation(&mut self, obs: &Observation) {
        self.editing_observation = Some(ObservationEditState::from_observation(obs));
    }

    pub fn cancel_edit_observation(&mut self) {
        self.editing_observation = None;
    }

    pub fn begin_triage_inbox_item(&mut self, item: &InboxItem, today_iso: &str) {
        self.triaging_inbox = Some(InboxTriageState::new(item, today_iso));
    }

    pub fn cancel_triage_inbox_item(&mut self) {
        self.triaging_inbox = None;
    }

    #[must_use]
    pub fn unresolved_inbox_count(&self) -> usize {
        self.inbox_items.len()
    }

    pub fn set_error(&mut self, message: impl Into<String>) {
        self.status_error = Some(message.into());
    }

    pub fn clear_error(&mut self) {
        self.status_error = None;
    }

    #[must_use]
    pub fn active_class(&self) -> Option<&Class> {
        let id = self.active_class_id?;
        self.classes.iter().find(|c| c.id == id)
    }

    #[must_use]
    pub fn active_classes(&self) -> Vec<&Class> {
        self.classes.iter().filter(|c| !c.archived).collect()
    }

    #[must_use]
    pub fn archived_classes(&self) -> Vec<&Class> {
        self.classes.iter().filter(|c| c.archived).collect()
    }

    #[must_use]
    pub fn active_students(&self) -> Vec<&Student> {
        self.students.iter().filter(|s| s.active).collect()
    }

    #[must_use]
    pub fn inactive_students(&self) -> Vec<&Student> {
        self.students.iter().filter(|s| !s.active).collect()
    }

    #[must_use]
    pub fn selected_student(&self) -> Option<&Student> {
        let id = self.daily_log_filter.selected_student_id?;
        self.students.iter().find(|s| s.id == id)
    }

    #[must_use]
    pub fn visible_daily_log_observations(&self) -> Vec<Observation> {
        if self.search.is_active() {
            return self.search.results.clone();
        }
        self.observations
            .iter()
            .filter(|obs| self.daily_log_filter.matches(obs))
            .cloned()
            .collect()
    }

    #[must_use]
    pub fn report_studio_progress(&self) -> (usize, usize) {
        progress_counts(&self.report_roster)
    }

    #[must_use]
    pub fn filtered_report_roster(&self) -> Vec<&StudentWithCoverage> {
        self.report_studio.filter_roster(&self.report_roster)
    }

    pub fn select_report_student(&mut self, student_id: StudentId) {
        let existing = self
            .reports
            .iter()
            .find(|r| r.student_id == student_id)
            .cloned();
        self.report_studio
            .select_student(student_id, existing.as_ref());
    }

    #[must_use]
    pub fn selected_report_student(&self) -> Option<&Student> {
        let id = self.report_studio.selected_student_id?;
        self.students.iter().find(|s| s.id == id)
    }

    #[must_use]
    pub fn selected_report(&self) -> Option<&Report> {
        let id = self.report_studio.selected_student_id?;
        self.reports.iter().find(|r| r.student_id == id)
    }

    pub fn apply_report_studio_student_data(&mut self, data: ReportStudioStudentData) {
        self.report_studio.apply_student_data(data);
    }
}
