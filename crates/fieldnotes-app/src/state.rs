use fieldnotes_core::{
    AppSettings, Class, ClassId, DomainTag, DomainTagId, Student, StudentId, YearMonth,
};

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
}

#[derive(Debug, Clone)]
pub struct AppState {
    pub mode: AppMode,
    pub active_month: YearMonth,
    pub classes: Vec<Class>,
    pub active_class_id: Option<ClassId>,
    pub students: Vec<Student>,
    pub domain_tags: Vec<DomainTag>,
    pub settings: AppSettings,
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    pub editing_student_id: Option<StudentId>,
    pub editing_tag_id: Option<DomainTagId>,
    pub status_error: Option<String>,
}

impl AppState {
    #[must_use]
    pub fn new(initial_month: YearMonth) -> Self {
        Self {
            mode: AppMode::DailyLog,
            active_month: initial_month,
            classes: Vec::new(),
            active_class_id: None,
            students: Vec::new(),
            domain_tags: Vec::new(),
            settings: AppSettings {
                coverage_radar_target: 3,
            },
            settings_open: false,
            settings_tab: SettingsTab::Classes,
            editing_student_id: None,
            editing_tag_id: None,
            status_error: None,
        }
    }

    pub fn apply_snapshot(&mut self, snapshot: WorkspaceSnapshot) {
        self.classes = snapshot.classes;
        self.active_class_id = snapshot.active_class_id;
        self.students = snapshot.students;
        self.domain_tags = snapshot.domain_tags;
        self.settings = snapshot.settings;
        self.status_error = None;
    }

    pub fn set_mode(&mut self, mode: AppMode) {
        self.mode = mode;
    }

    pub fn select_class(&mut self, class_id: ClassId) {
        self.active_class_id = Some(class_id);
        self.editing_student_id = None;
    }

    pub fn prev_month(&mut self) {
        self.active_month = self.active_month.prev();
    }

    pub fn next_month(&mut self) {
        self.active_month = self.active_month.next();
    }

    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.settings_open = true;
        self.settings_tab = tab;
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
}
