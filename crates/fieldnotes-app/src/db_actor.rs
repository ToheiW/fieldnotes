use std::path::PathBuf;
use std::thread;

use fieldnotes_core::{ClassId, CoreError, ObservationFilter, Store, StudentId, YearMonth};

use crate::state::{ReportStudioStudentData, WorkspaceSnapshot};

type DbJob = Box<dyn FnOnce(&mut Store) + Send + 'static>;

/// Handle to the dedicated SQLite actor thread. Every DB call runs off GPUI's
/// render thread and returns results via a bounded `flume` channel.
#[derive(Clone)]
pub struct DbActor {
    tx: flume::Sender<DbJob>,
}

impl DbActor {
    pub fn spawn_default() -> Result<Self, CoreError> {
        let path = fieldnotes_core::resolve_db_path()?;
        Self::spawn_path(path)
    }

    pub fn spawn_path(path: PathBuf) -> Result<Self, CoreError> {
        Self::spawn_with(move || Store::open_path(&path))
    }

    pub fn spawn_in_memory() -> Result<Self, CoreError> {
        Self::spawn_with(Store::open_in_memory)
    }

    fn spawn_with<F>(open_fn: F) -> Result<Self, CoreError>
    where
        F: FnOnce() -> Result<Store, CoreError> + Send + 'static,
    {
        let (tx, rx) = flume::unbounded::<DbJob>();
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

                while let Ok(job) = rx.recv() {
                    job(&mut store);
                }
            })?;

        match init_rx.recv() {
            Ok(Ok(())) => Ok(Self { tx }),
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
        let send_res = self.tx.send(Box::new(move |store| {
            let outcome = op(store);
            let _ = reply_tx.send(outcome);
        }));
        if send_res.is_err() {
            let (err_tx, err_rx) = flume::bounded(1);
            let _ = err_tx.send(Err(CoreError::Validation(
                "database actor thread is no longer running".to_owned(),
            )));
            return err_rx;
        }
        reply_rx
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
    let coverage_radar = match active_class_id {
        Some(class_id) => store.list_coverage_radar(class_id, month)?,
        None => Vec::new(),
    };
    let report_roster = match active_class_id {
        Some(class_id) => store.list_students_with_coverage(class_id, month)?,
        None => Vec::new(),
    };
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
