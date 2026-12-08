use fieldnotes_core::{DomainTagId, Observation, StudentId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarFilter {
    #[default]
    AllObservations,
    Starred,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DailyLogFilterState {
    pub sidebar: SidebarFilter,
    pub selected_student_id: Option<StudentId>,
    pub selected_tag_ids: Vec<DomainTagId>,
}

impl DailyLogFilterState {
    pub fn set_sidebar(&mut self, sidebar: SidebarFilter) {
        self.sidebar = sidebar;
    }

    pub fn toggle_student(&mut self, student_id: StudentId) {
        if self.selected_student_id == Some(student_id) {
            self.selected_student_id = None;
        } else {
            self.selected_student_id = Some(student_id);
        }
    }

    pub fn clear_student(&mut self) {
        self.selected_student_id = None;
    }

    pub fn toggle_tag(&mut self, tag_id: DomainTagId) {
        if let Some(pos) = self.selected_tag_ids.iter().position(|id| *id == tag_id) {
            self.selected_tag_ids.remove(pos);
        } else {
            self.selected_tag_ids.push(tag_id);
        }
    }

    pub fn clear_tags(&mut self) {
        self.selected_tag_ids.clear();
    }

    pub fn clear_all(&mut self) {
        self.sidebar = SidebarFilter::AllObservations;
        self.selected_student_id = None;
        self.selected_tag_ids.clear();
    }

    #[must_use]
    pub fn has_active_filters(&self) -> bool {
        self.sidebar != SidebarFilter::AllObservations
            || self.selected_student_id.is_some()
            || !self.selected_tag_ids.is_empty()
    }

    #[must_use]
    pub fn matches(&self, obs: &Observation) -> bool {
        if self.sidebar == SidebarFilter::Starred && !obs.starred {
            return false;
        }
        if let Some(student_id) = self.selected_student_id
            && !obs.students.iter().any(|s| s.id == student_id)
        {
            return false;
        }
        for &tag_id in &self.selected_tag_ids {
            if !obs.domain_tags.iter().any(|t| t.id == tag_id) {
                return false;
            }
        }
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchState {
    pub query: String,
    pub results: Vec<Observation>,
    pub loading: bool,
}

impl SearchState {
    #[must_use]
    pub fn is_active(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
        if self.query.trim().is_empty() {
            self.results.clear();
            self.loading = false;
        } else {
            self.loading = true;
        }
    }

    /// Applies async search results only if they correspond to the current query,
    /// preventing stale out-of-order DB replies from overwriting newer typing.
    pub fn apply_results(&mut self, query: &str, results: Vec<Observation>) {
        if self.query == query {
            self.results = results;
            self.loading = false;
        }
    }

    pub fn clear(&mut self) {
        self.query.clear();
        self.results.clear();
        self.loading = false;
    }
}
