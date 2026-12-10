use fieldnotes_core::{
    AppSettings, Class, ClassId, CoverageRadarEntry, DomainTag, DomainTagId, InboxItem,
    InboxItemId, Observation, ObservationId, Report, Student, StudentId, StudentWithCoverage,
    YearMonth,
};

use super::daily_log::{DailyLogSection, ObservationEditState};
use super::filters::{DailyLogFilterState, SearchState};
use super::quick_capture::QuickCaptureState;
use super::report_studio::{
    McpSyncStatus, ReportStudioState, ReportStudioStudentData, progress_counts,
};
use super::unsorted::InboxTriageState;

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
    pub initial_loaded: bool,
    pub mode: AppMode,
    pub daily_log_section: DailyLogSection,
    pub current_month: YearMonth,
    pub active_month: YearMonth,
    pub class_menu_open: bool,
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
    pub confirming_delete_observation_id: Option<ObservationId>,
    pub confirming_dismiss_inbox_id: Option<InboxItemId>,
    pub confirming_delete_tag_id: Option<DomainTagId>,
    pub triaging_inbox: Option<InboxTriageState>,
    pub mcp_sync: McpSyncStatus,
    pub status_error: Option<String>,
}

impl AppState {
    #[must_use]
    pub fn new(initial_month: YearMonth) -> Self {
        Self {
            initial_loaded: false,
            mode: AppMode::DailyLog,
            daily_log_section: DailyLogSection::AllObservations,
            current_month: initial_month,
            active_month: initial_month,
            class_menu_open: false,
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
            confirming_delete_observation_id: None,
            confirming_dismiss_inbox_id: None,
            confirming_delete_tag_id: None,
            triaging_inbox: None,
            mcp_sync: McpSyncStatus::Synced,
            status_error: None,
        }
    }

    /// Applies a loaded `WorkspaceSnapshot` and returns `true` if the open Report Studio
    /// editor buffer changed from disk and needs to be synced into the UI input widget.
    pub fn apply_snapshot(&mut self, snapshot: WorkspaceSnapshot) -> bool {
        self.initial_loaded = true;
        self.classes = snapshot.classes;
        self.active_class_id = snapshot.active_class_id;
        self.students = snapshot.students;
        self.domain_tags = snapshot.domain_tags;
        self.settings = snapshot.settings;
        self.observations = snapshot.observations;
        self.coverage_radar = snapshot.coverage_radar;
        self.report_roster = snapshot.report_roster;
        self.reports = snapshot.reports;
        let editor_changed = self
            .report_studio
            .reconcile_with_snapshot(&self.report_roster, &self.reports);
        if let Some(selected_id) = self.daily_log_filter.selected_student_id
            && !self.students.iter().any(|s| s.id == selected_id)
        {
            self.daily_log_filter.clear_student();
        }
        self.daily_log_filter
            .selected_tag_ids
            .retain(|id| self.domain_tags.iter().any(|t| t.id == *id));
        if let Some(confirm_id) = self.confirming_delete_observation_id
            && !self.observations.iter().any(|o| o.id == confirm_id)
        {
            self.confirming_delete_observation_id = None;
        }
        if let Some(confirm_id) = self.confirming_delete_tag_id
            && !self.domain_tags.iter().any(|t| t.id == confirm_id)
        {
            self.confirming_delete_tag_id = None;
        }
        self.inbox_items = snapshot.inbox_items;
        if let Some(confirm_id) = self.confirming_dismiss_inbox_id
            && !self.inbox_items.iter().any(|item| item.id == confirm_id)
        {
            self.confirming_dismiss_inbox_id = None;
        }
        if let Some(triaging) = &self.triaging_inbox
            && !self
                .inbox_items
                .iter()
                .any(|item| item.id == triaging.inbox_item_id)
        {
            self.triaging_inbox = None;
        }
        self.status_error = None;
        editor_changed
    }

    pub fn set_mode(&mut self, mode: AppMode) {
        self.mode = mode;
        self.class_menu_open = false;
        self.confirming_delete_observation_id = None;
        self.confirming_dismiss_inbox_id = None;
    }

    pub fn toggle_class_menu(&mut self) {
        self.class_menu_open = !self.class_menu_open;
    }

    pub fn close_class_menu(&mut self) {
        self.class_menu_open = false;
    }

    pub fn set_daily_log_section(&mut self, section: DailyLogSection) {
        self.daily_log_section = section;
        if section != DailyLogSection::Unsorted {
            self.triaging_inbox = None;
            self.confirming_dismiss_inbox_id = None;
        }
        if section != DailyLogSection::AllObservations {
            self.confirming_delete_observation_id = None;
        }
    }

    pub fn select_class(&mut self, class_id: ClassId) {
        self.active_class_id = Some(class_id);
        self.class_menu_open = false;
        self.editing_student_id = None;
        self.editing_observation = None;
        self.confirming_delete_observation_id = None;
        self.confirming_dismiss_inbox_id = None;
        self.confirming_delete_tag_id = None;
        self.daily_log_filter.clear_student();
        self.search.clear();
        self.triaging_inbox = None;
        self.report_studio.clear_selection();
    }

    pub fn prev_month(&mut self) {
        self.active_month = self.active_month.prev();
        self.class_menu_open = false;
        self.editing_observation = None;
        self.confirming_delete_observation_id = None;
        self.report_studio.reset_for_month_change();
    }

    pub fn next_month(&mut self) {
        self.active_month = self.active_month.next();
        self.class_menu_open = false;
        self.editing_observation = None;
        self.confirming_delete_observation_id = None;
        self.report_studio.reset_for_month_change();
    }

    pub fn jump_to_current_month(&mut self) {
        self.active_month = self.current_month;
        self.class_menu_open = false;
        self.editing_observation = None;
        self.confirming_delete_observation_id = None;
        self.report_studio.reset_for_month_change();
    }

    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.settings_open = true;
        self.settings_tab = tab;
        self.class_menu_open = false;
        self.confirming_delete_observation_id = None;
        self.confirming_dismiss_inbox_id = None;
        self.confirming_delete_tag_id = None;
        self.quick_capture.close();
        self.status_error = None;
    }

    pub fn close_settings(&mut self) {
        self.settings_open = false;
        self.editing_student_id = None;
        self.editing_tag_id = None;
        self.confirming_delete_tag_id = None;
    }

    pub fn set_settings_tab(&mut self, tab: SettingsTab) {
        self.settings_tab = tab;
        self.editing_student_id = None;
        self.editing_tag_id = None;
        self.confirming_delete_tag_id = None;
        self.status_error = None;
    }

    pub fn open_quick_capture(&mut self) {
        self.settings_open = false;
        self.class_menu_open = false;
        self.confirming_delete_observation_id = None;
        self.confirming_dismiss_inbox_id = None;
        self.confirming_delete_tag_id = None;
        self.quick_capture.open();
    }

    pub fn close_quick_capture(&mut self) {
        self.quick_capture.close();
    }

    pub fn begin_edit_observation(&mut self, obs: &Observation) {
        self.confirming_delete_observation_id = None;
        self.editing_observation = Some(ObservationEditState::from_observation(obs));
    }

    pub fn cancel_edit_observation(&mut self) {
        self.editing_observation = None;
    }

    pub fn request_delete_observation(&mut self, id: ObservationId) {
        self.confirming_delete_observation_id = Some(id);
    }

    pub fn cancel_delete_observation(&mut self) {
        self.confirming_delete_observation_id = None;
    }

    pub fn request_dismiss_inbox_item(&mut self, id: InboxItemId) {
        self.confirming_dismiss_inbox_id = Some(id);
    }

    pub fn cancel_dismiss_inbox_item(&mut self) {
        self.confirming_dismiss_inbox_id = None;
    }

    pub fn request_delete_tag(&mut self, id: DomainTagId) {
        self.confirming_delete_tag_id = Some(id);
    }

    pub fn cancel_delete_tag(&mut self) {
        self.confirming_delete_tag_id = None;
    }

    pub fn begin_triage_inbox_item(&mut self, item: &InboxItem, today_iso: &str) {
        self.confirming_dismiss_inbox_id = None;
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
        self.initial_loaded = true;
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
    pub fn active_students_owned(&self) -> Vec<Student> {
        self.students.iter().filter(|s| s.active).cloned().collect()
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

    pub fn apply_report_studio_student_data(&mut self, data: ReportStudioStudentData) -> bool {
        if data.month != self.active_month {
            return false;
        }
        self.report_studio.apply_student_data(data)
    }
}
