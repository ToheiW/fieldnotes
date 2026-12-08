use std::collections::{HashMap, HashSet};

use fieldnotes_core::{
    CollationGroup, CollationGroupType, GroupId, Observation, Report, ReportStatus, StudentId,
    StudentWithCoverage, YearMonth,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressionSummaryEdit {
    pub group_id: GroupId,
    pub summary_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollatedGroupView {
    pub group: CollationGroup,
    pub observations: Vec<Observation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CollatedEvidence {
    pub progressions: Vec<CollatedGroupView>,
    pub standalone: Vec<Observation>,
    pub duplicate_clusters: Vec<CollatedGroupView>,
}

#[derive(Debug, Clone)]
pub struct ReportStudioStudentData {
    pub student_id: StudentId,
    pub month: YearMonth,
    pub report: Option<Report>,
    pub previous_report: Option<Report>,
    pub evidence: Vec<Observation>,
    pub collation_groups: Vec<CollationGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum McpSyncStatus {
    #[default]
    Synced,
    Syncing,
    SyncedAt(String),
}

impl McpSyncStatus {
    pub fn mark_syncing(&mut self) {
        *self = Self::Syncing;
    }

    pub fn mark_synced(&mut self, time_label: impl Into<String>) {
        let label = time_label.into();
        if label.trim().is_empty() {
            *self = Self::Synced;
        } else {
            *self = Self::SyncedAt(label);
        }
    }

    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Synced => "MCP Synced".to_owned(),
            Self::Syncing => "Syncing…".to_owned(),
            Self::SyncedAt(at) => format!("MCP Synced · {at}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalReportConflict {
    pub disk_draft_text: String,
    pub disk_status: ReportStatus,
    pub disk_updated_at: String,
}

#[derive(Debug, Clone, Default)]
pub struct ReportStudioState {
    pub selected_student_id: Option<StudentId>,
    pub student_search_query: String,
    pub compare_prev_month: bool,
    pub draft_text: String,
    pub last_saved_text: String,
    pub disk_updated_at: Option<String>,
    pub external_conflict: Option<ExternalReportConflict>,
    pub auto_save_status: AutoSaveStatus,
    pub copied_feedback: bool,
    pub previous_report: Option<Report>,
    pub student_evidence: Vec<Observation>,
    pub collation_groups: Vec<CollationGroup>,
    pub expanded_duplicate_clusters: HashSet<GroupId>,
    pub editing_progression_summary: Option<ProgressionSummaryEdit>,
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
        self.disk_updated_at = existing_report.map(|r| r.updated_at.clone());
        self.external_conflict = None;
        self.auto_save_status = AutoSaveStatus::Idle;
        self.copied_feedback = false;
        self.previous_report = None;
        self.student_evidence.clear();
        self.collation_groups.clear();
        self.expanded_duplicate_clusters.clear();
        self.editing_progression_summary = None;
    }

    pub fn clear_selection(&mut self) {
        self.selected_student_id = None;
        self.draft_text.clear();
        self.last_saved_text.clear();
        self.disk_updated_at = None;
        self.external_conflict = None;
        self.auto_save_status = AutoSaveStatus::Idle;
        self.copied_feedback = false;
        self.previous_report = None;
        self.student_evidence.clear();
        self.collation_groups.clear();
        self.expanded_duplicate_clusters.clear();
        self.editing_progression_summary = None;
    }

    pub fn reset_for_month_change(&mut self) {
        self.last_saved_text.clear();
        self.draft_text.clear();
        self.disk_updated_at = None;
        self.external_conflict = None;
        self.auto_save_status = AutoSaveStatus::Idle;
        self.previous_report = None;
        self.student_evidence.clear();
        self.collation_groups.clear();
        self.expanded_duplicate_clusters.clear();
        self.editing_progression_summary = None;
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
        self.external_conflict = None;
        if self.draft_text == saved_text {
            self.auto_save_status = AutoSaveStatus::Saved;
        } else {
            self.auto_save_status = AutoSaveStatus::Unsaved;
        }
    }

    pub fn mark_saved_report(&mut self, report: &Report) {
        self.disk_updated_at = Some(report.updated_at.clone());
        self.mark_saved(&report.draft_text);
    }

    /// Advances the tracked `disk_updated_at` after a non-text report mutation
    /// (such as toggling `Used ✓` or changing report status) so subsequent reloads
    /// do not misclassify our own timestamp bump as an external draft conflict.
    pub fn acknowledge_disk_metadata(&mut self, report: &Report) {
        if self.selected_student_id == Some(report.student_id)
            && report.draft_text == self.last_saved_text
        {
            self.disk_updated_at = Some(report.updated_at.clone());
        }
    }

    /// Surfaces an external conflict detected during an optimistic draft save.
    pub fn record_external_conflict(&mut self, disk_report: &Report) {
        self.external_conflict = Some(ExternalReportConflict {
            disk_draft_text: disk_report.draft_text.clone(),
            disk_status: disk_report.status,
            disk_updated_at: disk_report.updated_at.clone(),
        });
        self.auto_save_status = AutoSaveStatus::Unsaved;
    }

    /// Adopts the externally committed disk draft, clears the conflict banner and dirty flag,
    /// and returns the adopted text so the UI can sync the editor buffer.
    pub fn resolve_conflict_reload(&mut self) -> Option<String> {
        let conflict = self.external_conflict.take()?;
        self.draft_text.clone_from(&conflict.disk_draft_text);
        self.last_saved_text = conflict.disk_draft_text;
        self.disk_updated_at = if conflict.disk_updated_at.is_empty() {
            None
        } else {
            Some(conflict.disk_updated_at)
        };
        self.auto_save_status = AutoSaveStatus::Saved;
        Some(self.draft_text.clone())
    }

    /// Dismisses the conflict banner while preserving the teacher's unsaved buffer as dirty
    /// so it will be persisted on the next save.
    pub fn resolve_conflict_keep_mine(&mut self) {
        let Some(conflict) = self.external_conflict.take() else {
            return;
        };
        // Advance the acknowledged disk baseline so redundant reloads of the same
        // external commit do not re-trigger the banner, while keeping `is_dirty()` true.
        self.last_saved_text = conflict.disk_draft_text;
        self.disk_updated_at = if conflict.disk_updated_at.is_empty() {
            None
        } else {
            Some(conflict.disk_updated_at)
        };
        self.auto_save_status = if self.is_dirty() {
            AutoSaveStatus::Unsaved
        } else {
            AutoSaveStatus::Saved
        };
    }

    pub fn toggle_compare_prev_month(&mut self) {
        self.compare_prev_month = !self.compare_prev_month;
    }

    pub fn mark_copied(&mut self) {
        self.copied_feedback = true;
    }

    pub fn toggle_duplicate_cluster_expanded(&mut self, group_id: GroupId) {
        if !self.expanded_duplicate_clusters.remove(&group_id) {
            self.expanded_duplicate_clusters.insert(group_id);
        }
    }

    #[must_use]
    pub fn is_duplicate_cluster_expanded(&self, group_id: GroupId) -> bool {
        self.expanded_duplicate_clusters.contains(&group_id)
    }

    pub fn begin_edit_progression_summary(&mut self, group: &CollationGroup) {
        self.editing_progression_summary = Some(ProgressionSummaryEdit {
            group_id: group.id,
            summary_text: group.summary_text.clone().unwrap_or_default(),
        });
    }

    pub fn cancel_edit_progression_summary(&mut self) {
        self.editing_progression_summary = None;
    }

    #[must_use]
    pub fn collated_evidence(&self) -> CollatedEvidence {
        partition_student_evidence(&self.student_evidence, &self.collation_groups)
    }

    /// Returns `true` if `self.draft_text` was updated from disk and the editor widget
    /// should be synchronized with the new buffer.
    pub fn apply_student_data(&mut self, data: ReportStudioStudentData) -> bool {
        if self.selected_student_id != Some(data.student_id) {
            return false;
        }
        self.previous_report = data.previous_report;
        self.student_evidence = data.evidence;
        self.collation_groups = data.collation_groups;
        self.expanded_duplicate_clusters
            .retain(|gid| self.collation_groups.iter().any(|g| g.id == *gid));
        if let Some(editing) = &self.editing_progression_summary
            && !self
                .collation_groups
                .iter()
                .any(|g| g.id == editing.group_id)
        {
            self.editing_progression_summary = None;
        }
        self.reconcile_disk_report(data.report.as_ref())
    }

    /// Returns `true` if `self.draft_text` changed (either because a new Student was
    /// auto-selected or because a clean open draft was updated from disk).
    pub fn reconcile_with_snapshot(
        &mut self,
        roster: &[StudentWithCoverage],
        reports: &[Report],
    ) -> bool {
        let valid_selection = self
            .selected_student_id
            .filter(|id| roster.iter().any(|entry| entry.student.id == *id));

        if let Some(selected_id) = valid_selection {
            let disk_report = reports.iter().find(|r| r.student_id == selected_id);
            self.reconcile_disk_report(disk_report)
        } else if let Some(first) = roster.first() {
            let report = reports.iter().find(|r| r.student_id == first.student.id);
            self.select_student(first.student.id, report);
            true
        } else {
            let had_text = !self.draft_text.is_empty();
            self.clear_selection();
            had_text
        }
    }

    fn reconcile_disk_report(&mut self, disk_report: Option<&Report>) -> bool {
        let disk_text = disk_report
            .map(|r| r.draft_text.as_str())
            .unwrap_or_default();
        let disk_updated_at = disk_report.map(|r| r.updated_at.as_str());

        if !self.is_dirty() {
            let changed = self.draft_text != disk_text;
            self.draft_text = disk_text.to_owned();
            self.last_saved_text = disk_text.to_owned();
            self.disk_updated_at = disk_updated_at.map(str::to_owned);
            self.external_conflict = None;
            return changed;
        }

        let disk_text_changed = disk_text != self.last_saved_text;
        if disk_text_changed && disk_text != self.draft_text {
            let (status, updated_at) = disk_report.map_or_else(
                || (ReportStatus::Todo, String::new()),
                |r| (r.status, r.updated_at.clone()),
            );
            self.external_conflict = Some(ExternalReportConflict {
                disk_draft_text: disk_text.to_owned(),
                disk_status: status,
                disk_updated_at: updated_at,
            });
        } else if !disk_text_changed {
            self.disk_updated_at = disk_updated_at.map(str::to_owned);
        }
        false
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

/// Partitions a Student's monthly evidence into Progressions (constituent Observations
/// ordered chronologically), standalone ungrouped Observations/Quotes, and Duplicate Clusters.
#[must_use]
pub fn partition_student_evidence(
    evidence: &[Observation],
    groups: &[CollationGroup],
) -> CollatedEvidence {
    let obs_by_id: HashMap<_, _> = evidence.iter().map(|o| (o.id, o)).collect();
    let mut grouped_ids = HashSet::new();
    let mut progressions = Vec::new();
    let mut duplicate_clusters = Vec::new();

    for group in groups {
        let mut members: Vec<Observation> = group
            .observation_ids
            .iter()
            .filter_map(|id| obs_by_id.get(id).copied().cloned())
            .collect();
        if members.is_empty() {
            continue;
        }
        members.sort_by(|a, b| {
            a.observed_at
                .cmp(&b.observed_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        for obs in &members {
            grouped_ids.insert(obs.id);
        }
        let view = CollatedGroupView {
            group: group.clone(),
            observations: members,
        };
        match group.group_type {
            CollationGroupType::Progression => progressions.push(view),
            CollationGroupType::DuplicateCluster => duplicate_clusters.push(view),
        }
    }

    let standalone = evidence
        .iter()
        .filter(|obs| !grouped_ids.contains(&obs.id))
        .cloned()
        .collect();

    CollatedEvidence {
        progressions,
        standalone,
        duplicate_clusters,
    }
}
