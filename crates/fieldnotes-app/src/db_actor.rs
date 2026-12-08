use std::path::{Path, PathBuf};
use std::thread;

use fieldnotes_core::{
    ClassId, CoreError, CoverageRadarEntry, ObservationFilter, Report, Store, StudentId, YearMonth,
};

use crate::state::{ReportStudioStudentData, WorkspaceSnapshot};

type DbJob = Box<dyn FnOnce(&mut Store) + Send + 'static>;

/// Emitted by the DB actor when SQLite's `PRAGMA data_version` advances due to a
/// commit from another connection (such as `fieldnotes-mcp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalChangeEvent {
    pub data_version: i64,
}

enum ActorMessage {
    Execute(DbJob),
    CheckExternalChanges {
        reply_tx: Option<flume::Sender<Result<bool, CoreError>>>,
    },
    RecordDataVersion,
    SubscribeExternalChanges(flume::Sender<ExternalChangeEvent>),
}

/// Handle to the dedicated SQLite actor thread. Every DB call runs off GPUI's
/// render thread and returns results via a bounded `flume` channel.
#[derive(Clone)]
pub struct DbActor {
    tx: flume::Sender<ActorMessage>,
    db_path: Option<PathBuf>,
}

impl DbActor {
    pub fn spawn_default() -> Result<Self, CoreError> {
        let path = fieldnotes_core::resolve_db_path()?;
        Self::spawn_path(path)
    }

    pub fn spawn_path(path: PathBuf) -> Result<Self, CoreError> {
        let open_path = path.clone();
        Self::spawn_with(Some(path), move || Store::open_path(&open_path))
    }

    pub fn spawn_in_memory() -> Result<Self, CoreError> {
        Self::spawn_with(None, Store::open_in_memory)
    }

    #[must_use]
    pub fn db_path(&self) -> Option<&Path> {
        self.db_path.as_deref()
    }

    fn spawn_with<F>(db_path: Option<PathBuf>, open_fn: F) -> Result<Self, CoreError>
    where
        F: FnOnce() -> Result<Store, CoreError> + Send + 'static,
    {
        let (tx, rx) = flume::unbounded::<ActorMessage>();
        let (init_tx, init_rx) = flume::bounded::<Result<(), CoreError>>(1);

        thread::Builder::new()
            .name("fieldnotes-db-actor".to_owned())
            .spawn(move || {
                let mut store = match open_fn() {
                    Ok(store) => {
                        let _ = init_tx.send(Ok(()));
                        store
                    }
                    Err(err) => {
                        let _ = init_tx.send(Err(err));
                        return;
                    }
                };

                let mut last_data_version = store.data_version().unwrap_or(0);
                let mut subscribers: Vec<flume::Sender<ExternalChangeEvent>> = Vec::new();

                while let Ok(msg) = rx.recv() {
                    match msg {
                        ActorMessage::Execute(job) => job(&mut store),
                        ActorMessage::CheckExternalChanges { reply_tx } => {
                            match store.data_version() {
                                Ok(current) => {
                                    let changed = current != last_data_version;
                                    if changed {
                                        last_data_version = current;
                                        let event = ExternalChangeEvent {
                                            data_version: current,
                                        };
                                        subscribers.retain(|sub| sub.send(event).is_ok());
                                    }
                                    if let Some(tx) = reply_tx {
                                        let _ = tx.send(Ok(changed));
                                    }
                                }
                                Err(err) => {
                                    if let Some(tx) = reply_tx {
                                        let _ = tx.send(Err(err));
                                    }
                                }
                            }
                        }
                        ActorMessage::RecordDataVersion => {
                            if let Ok(current) = store.data_version() {
                                last_data_version = current;
                            }
                        }
                        ActorMessage::SubscribeExternalChanges(sub_tx) => {
                            subscribers.push(sub_tx);
                        }
                    }
                }
            })?;

        match init_rx.recv() {
            Ok(Ok(())) => Ok(Self { tx, db_path }),
            Ok(Err(err)) => Err(err),
            Err(_) => Err(CoreError::Validation(
                "database actor thread terminated during startup".to_owned(),
            )),
        }
    }

    pub fn execute<T, F>(&self, op: F) -> flume::Receiver<Result<T, CoreError>>
    where
        T: Send + 'static,
        F: FnOnce(&mut Store) -> Result<T, CoreError> + Send + 'static,
    {
        let (reply_tx, reply_rx) = flume::bounded(1);
        let send_res = self.tx.send(ActorMessage::Execute(Box::new(move |store| {
            let outcome = op(store);
            let _ = reply_tx.send(outcome);
        })));
        if send_res.is_err() {
            let (err_tx, err_rx) = flume::bounded(1);
            let _ = err_tx.send(Err(CoreError::Validation(
                "database actor thread is no longer running".to_owned(),
            )));
            return err_rx;
        }
        reply_rx
    }

    /// Subscribes to external database commit notifications triggered when
    /// `PRAGMA data_version` advances on the DB actor thread.
    #[must_use]
    pub fn subscribe_external_changes(&self) -> flume::Receiver<ExternalChangeEvent> {
        let (sub_tx, sub_rx) = flume::unbounded();
        let _ = self.tx.send(ActorMessage::SubscribeExternalChanges(sub_tx));
        sub_rx
    }

    /// Queries SQLite's `PRAGMA data_version` on the DB actor thread. If another
    /// connection has committed since the last check, updates the stored version,
    /// broadcasts an `ExternalChangeEvent` to subscribers, and returns `Ok(true)`.
    pub fn check_external_changes(&self) -> flume::Receiver<Result<bool, CoreError>> {
        let (reply_tx, reply_rx) = flume::bounded(1);
        let send_res = self.tx.send(ActorMessage::CheckExternalChanges {
            reply_tx: Some(reply_tx),
        });
        if send_res.is_err() {
            let (err_tx, err_rx) = flume::bounded(1);
            let _ = err_tx.send(Err(CoreError::Validation(
                "database actor thread is no longer running".to_owned(),
            )));
            return err_rx;
        }
        reply_rx
    }

    /// Fire-and-forget trigger used by the debounced filesystem watcher.
    pub fn trigger_external_change_check(&self) {
        let _ = self
            .tx
            .send(ActorMessage::CheckExternalChanges { reply_tx: None });
    }

    /// Records the current `PRAGMA data_version` without emitting an external change
    /// event (used by manual refreshes to avoid redundant reloads).
    pub fn record_data_version(&self) {
        let _ = self.tx.send(ActorMessage::RecordDataVersion);
    }
}

/// Loads all workspace state for the active Class and reporting month (falling back
/// to the first active Class if `preferred_class_id` is absent or archived).
pub fn load_workspace_snapshot(
    store: &Store,
    preferred_class_id: Option<ClassId>,
    month: YearMonth,
) -> Result<WorkspaceSnapshot, CoreError> {
    let classes = store.list_classes(true)?;
    let active_class_id = preferred_class_id
        .filter(|id| classes.iter().any(|c| c.id == *id && !c.archived))
        .or_else(|| classes.iter().find(|c| !c.archived).map(|c| c.id));

    let students = match active_class_id {
        Some(class_id) => store.list_students(class_id, true)?,
        None => Vec::new(),
    };
    let observations = match active_class_id {
        Some(class_id) => store.list_observations(&ObservationFilter {
            class_id,
            month: Some(month),
            ..Default::default()
        })?,
        None => Vec::new(),
    };
    let report_roster = match active_class_id {
        Some(class_id) => store.list_students_with_coverage(class_id, month)?,
        None => Vec::new(),
    };
    let coverage_radar = report_roster
        .iter()
        .map(|entry| CoverageRadarEntry {
            student: entry.student.clone(),
            observation_count: entry.observation_count,
            target: entry.target,
            status: entry.coverage_status,
        })
        .collect();
    let reports = match active_class_id {
        Some(class_id) => store.list_reports_for_class(class_id, month)?,
        None => Vec::new(),
    };
    let inbox_items = match active_class_id {
        Some(class_id) => store.list_inbox_items(class_id, false)?,
        None => Vec::new(),
    };
    let domain_tags = store.list_domain_tags()?;
    let settings = store.get_settings()?;

    Ok(WorkspaceSnapshot {
        classes,
        active_class_id,
        students,
        domain_tags,
        settings,
        observations,
        coverage_radar,
        report_roster,
        reports,
        inbox_items,
    })
}

/// Loads the selected Student's Report Studio evidence (including unused late-prior-month
/// rollover Observations with per-Student `used_in_report` state) and previous month's Report.
pub fn load_report_studio_student(
    store: &Store,
    class_id: ClassId,
    student_id: StudentId,
    month: YearMonth,
) -> Result<ReportStudioStudentData, CoreError> {
    let report = store.get_report(student_id, month)?;
    let previous_report = store.get_previous_report(student_id, month)?;
    let evidence = store.list_observations(&ObservationFilter {
        class_id,
        student_id: Some(student_id),
        month: Some(month),
        include_prior_unused: true,
        include_used: true,
        include_duplicates: true,
        ..Default::default()
    })?;
    let collation_groups = store.list_collation_groups(student_id, month)?;
    Ok(ReportStudioStudentData {
        student_id,
        month,
        report,
        previous_report,
        evidence,
        collation_groups,
    })
}

/// Outcome of an optimistic teacher draft save.
#[derive(Debug, Clone)]
pub enum DraftSaveOutcome {
    Saved(Report),
    Conflict(Report),
}

/// Persists a teacher draft only if the on-disk draft text has not diverged from
/// `expected_disk_text` (preventing auto-save from silently clobbering an external
/// MCP commit that raced ahead of the filesystem watcher).
pub fn save_teacher_report_draft_checked(
    store: &mut Store,
    student_id: StudentId,
    month: YearMonth,
    draft_text: &str,
    expected_disk_text: &str,
) -> Result<DraftSaveOutcome, CoreError> {
    if let Some(existing) = store.get_report(student_id, month)?
        && existing.draft_text != expected_disk_text
        && existing.draft_text != draft_text
    {
        return Ok(DraftSaveOutcome::Conflict(existing));
    }
    let saved = store.save_teacher_report_draft(student_id, month, draft_text)?;
    Ok(DraftSaveOutcome::Saved(saved))
}
