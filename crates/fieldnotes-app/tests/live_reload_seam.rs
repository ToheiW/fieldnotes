#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fieldnotes_app::db_actor::DbActor;
use fieldnotes_app::watcher::DbWatcher;
use fieldnotes_core::{
    CreateClass, CreateInboxItem, CreateObservation, CreateStudent, InboxItemSource, Store,
};

fn unique_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("fieldnotes-{label}-{}-{nanos}", std::process::id()))
}

#[test]
fn wal_concurrent_begin_immediate_contention_between_db_actor_and_external_connection() {
    let dir = unique_temp_dir("wal-contention");
    let db_path = dir.join("fieldnotes.db");

    let actor = DbActor::spawn_path(db_path.clone()).unwrap();
    let (class_id, student_id) = actor
        .execute(|store| {
            let class = store.create_class(&CreateClass {
                name: "N2".to_owned(),
                academic_year: "2026-27".to_owned(),
            })?;
            let student = store.create_student(&CreateStudent {
                class_id: class.id,
                full_name: "Mia Lin".to_owned(),
                short_name: "Mia".to_owned(),
                nickname: None,
                pronouns: "she/her".to_owned(),
                avatar_color: "lavender".to_owned(),
            })?;
            Ok((class.id, student.id))
        })
        .recv()
        .unwrap()
        .unwrap();

    // Stand in for `fieldnotes-mcp` committing concurrently on a second WAL connection.
    let mcp_path = db_path.clone();
    let mcp_writer = std::thread::spawn(move || {
        let mut external = Store::open_path(&mcp_path).unwrap();
        for i in 0..20 {
            external
                .create_observation(&CreateObservation {
                    class_id,
                    raw_text: format!("External MCP observation #{i}"),
                    student_ids: vec![student_id],
                    is_quote: false,
                    is_milestone: false,
                    starred: false,
                    context_text: None,
                    observed_at: Some(format!("2026-04-15T10:{i:02}:00Z")),
                    tags: vec!["Social".to_owned()],
                })
                .unwrap();
        }
    });

    // Concurrently write from the desktop app's flume DB actor.
    for i in 0..20 {
        actor
            .execute(move |store| {
                store.create_observation(&CreateObservation {
                    class_id,
                    raw_text: format!("Desktop app observation #{i}"),
                    student_ids: vec![student_id],
                    is_quote: false,
                    is_milestone: false,
                    starred: false,
                    context_text: None,
                    observed_at: Some(format!("2026-04-15T11:{i:02}:00Z")),
                    tags: vec!["Inquiry".to_owned()],
                })
            })
            .recv()
            .unwrap()
            .unwrap();
    }

    mcp_writer.join().unwrap();

    let total = actor
        .execute(move |store| {
            store.list_observations(&fieldnotes_core::ObservationFilter {
                class_id,
                ..Default::default()
            })
        })
        .recv()
        .unwrap()
        .unwrap();
    assert_eq!(total.len(), 40);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn db_actor_data_version_ignores_self_writes_and_emits_event_on_external_commit() {
    let dir = unique_temp_dir("data-version");
    let db_path = dir.join("fieldnotes.db");

    let actor = DbActor::spawn_path(db_path.clone()).unwrap();
    let external_rx = actor.subscribe_external_changes();

    let class = actor
        .execute(|store| {
            store.create_class(&CreateClass {
                name: "N2".to_owned(),
                academic_year: "2026-27".to_owned(),
            })
        })
        .recv()
        .unwrap()
        .unwrap();

    // Self-writes must NOT advance PRAGMA data_version or emit an ExternalChangeEvent.
    let changed_after_self = actor.check_external_changes().recv().unwrap().unwrap();
    assert!(!changed_after_self);
    assert!(external_rx.try_recv().is_err());

    // External commit on a second SQLite connection MUST advance PRAGMA data_version.
    let mut external = Store::open_path(&db_path).unwrap();
    external
        .create_inbox_item(&CreateInboxItem {
            class_id: class.id,
            raw_text: "Voice memo from MCP".to_owned(),
            source: InboxItemSource::Mcp,
            captured_at: Some("2026-04-15T12:00:00Z".to_owned()),
        })
        .unwrap();

    let changed_after_external = actor.check_external_changes().recv().unwrap().unwrap();
    assert!(changed_after_external);
    let event = external_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    assert!(event.data_version > 1);

    // Subsequent check without another external commit must NOT re-emit.
    let changed_again = actor.check_external_changes().recv().unwrap().unwrap();
    assert!(!changed_again);
    assert!(external_rx.try_recv().is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn debounced_fs_watcher_detects_external_wal_commit_and_ignores_self_writes_and_noise() {
    let dir = unique_temp_dir("fs-watcher");
    let db_path = dir.join("fieldnotes.db");

    let actor = DbActor::spawn_path(db_path.clone()).unwrap();
    let external_rx = actor.subscribe_external_changes();
    let _watcher = DbWatcher::start(&db_path, actor.clone(), Duration::from_millis(50)).unwrap();

    // Unrelated file in the same directory must not trigger a reload event.
    std::fs::write(dir.join("unrelated.txt"), "noise").unwrap();
    assert!(
        external_rx
            .recv_timeout(Duration::from_millis(200))
            .is_err()
    );

    // Self-write through the DB actor touches the WAL file, but PRAGMA data_version
    // stays unchanged, so no reload event is emitted.
    let class = actor
        .execute(|store| {
            store.create_class(&CreateClass {
                name: "N2".to_owned(),
                academic_year: "2026-27".to_owned(),
            })
        })
        .recv()
        .unwrap()
        .unwrap();
    assert!(
        external_rx
            .recv_timeout(Duration::from_millis(250))
            .is_err()
    );

    // External commit from a second connection (fieldnotes-mcp) triggers the debounced
    // watcher -> DB actor PRAGMA data_version check -> ExternalChangeEvent.
    let mut external = Store::open_path(&db_path).unwrap();
    external
        .create_inbox_item(&CreateInboxItem {
            class_id: class.id,
            raw_text: "Transcript ingested by MCP".to_owned(),
            source: InboxItemSource::Mcp,
            captured_at: Some("2026-04-15T12:30:00Z".to_owned()),
        })
        .unwrap();

    let event = external_rx
        .recv_timeout(Duration::from_secs(3))
        .expect("watcher should emit ExternalChangeEvent after external WAL commit");
    assert!(event.data_version > 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn external_reload_refreshes_all_views_and_clean_or_unopened_report_drafts() {
    use fieldnotes_app::db_actor::{load_report_studio_student, load_workspace_snapshot};
    use fieldnotes_app::state::AppState;
    use fieldnotes_core::{CollationGroupType, GroupObservations, SaveReportDraft, YearMonth};

    let dir = unique_temp_dir("external-reload-clean");
    let db_path = dir.join("fieldnotes.db");
    let april = YearMonth::new(2026, 4).unwrap();

    let actor = DbActor::spawn_path(db_path.clone()).unwrap();
    let (n2, lucas, mia) = actor
        .execute(|store| {
            let n2 = store.create_class(&CreateClass {
                name: "N2".to_owned(),
                academic_year: "2026-27".to_owned(),
            })?;
            let lucas = store.create_student(&CreateStudent {
                class_id: n2.id,
                full_name: "Lucas Chen".to_owned(),
                short_name: "Lucas".to_owned(),
                nickname: None,
                pronouns: "he/him".to_owned(),
                avatar_color: "sky".to_owned(),
            })?;
            let mia = store.create_student(&CreateStudent {
                class_id: n2.id,
                full_name: "Mia Lin".to_owned(),
                short_name: "Mia".to_owned(),
                nickname: None,
                pronouns: "she/her".to_owned(),
                avatar_color: "lavender".to_owned(),
            })?;
            Ok((n2, lucas, mia))
        })
        .recv()
        .unwrap()
        .unwrap();

    let initial_snap = actor
        .execute(move |store| load_workspace_snapshot(store, Some(n2.id), april))
        .recv()
        .unwrap()
        .unwrap();
    let mut state = AppState::new(april);
    state.apply_snapshot(initial_snap);
    state.select_report_student(lucas.id);
    assert!(!state.report_studio.is_dirty());

    // Simulate external `fieldnotes-mcp` committing Observations, Inbox Item,
    // Progression, Duplicate Cluster, and Report drafts for both Students.
    let mut external = Store::open_path(&db_path).unwrap();
    let obs1 = external
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas tried zipping his coat with help.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-03T09:00:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();
    let obs2 = external
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas zipped his coat all by himself!".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: true,
            starred: true,
            context_text: None,
            observed_at: Some("2026-04-14T09:00:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();
    let obs_dup = external
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas zipped coat independently.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-14T09:05:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();
    external
        .create_inbox_item(&CreateInboxItem {
            class_id: n2.id,
            raw_text: "Unsorted voice note from playground.".to_owned(),
            source: InboxItemSource::Mcp,
            captured_at: Some("2026-04-15T10:00:00Z".to_owned()),
        })
        .unwrap();
    external
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![obs1.id, obs2.id],
            summary_text: Some("Growing coat-zipping independence.".to_owned()),
            force: false,
        })
        .unwrap();
    external
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::DuplicateCluster,
            observation_ids: vec![obs_dup.id],
            summary_text: None,
            force: false,
        })
        .unwrap();
    external
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: april,
            draft_text: "Lucas built wonderful self-help independence in April.".to_owned(),
            used_observation_ids: vec![obs1.id, obs2.id],
            force: false,
        })
        .unwrap();
    external
        .save_report_draft(&SaveReportDraft {
            student_id: mia.id,
            month: april,
            draft_text: "Mia was joyful and engaged throughout April.".to_owned(),
            used_observation_ids: vec![],
            force: false,
        })
        .unwrap();

    // Reload through the DB actor.
    assert!(actor.check_external_changes().recv().unwrap().unwrap());
    let (reloaded_snap, reloaded_student) = actor
        .execute(move |store| {
            let snap = load_workspace_snapshot(store, Some(n2.id), april)?;
            let student = load_report_studio_student(store, n2.id, lucas.id, april)?;
            Ok((snap, student))
        })
        .recv()
        .unwrap()
        .unwrap();

    let snapshot_synced_editor = state.apply_snapshot(reloaded_snap);
    let student_synced_editor = state.apply_report_studio_student_data(reloaded_student);
    assert!(snapshot_synced_editor || student_synced_editor);

    // Daily Log, Unsorted badge, Coverage Radar, Report Studio checklist, Collation,
    // clean open draft, and unopened draft all reflect the external commit.
    assert_eq!(state.observations.len(), 3);
    assert_eq!(state.unresolved_inbox_count(), 1);
    let lucas_radar = state
        .coverage_radar
        .iter()
        .find(|e| e.student.id == lucas.id)
        .unwrap();
    assert_eq!(lucas_radar.observation_count, 2); // excludes folded duplicate
    assert_eq!(state.report_roster.len(), 2);
    let collated = state.report_studio.collated_evidence();
    assert_eq!(collated.progressions.len(), 1);
    assert_eq!(collated.duplicate_clusters.len(), 1);
    assert_eq!(
        state.report_studio.draft_text,
        "Lucas built wonderful self-help independence in April."
    );
    assert!(!state.report_studio.is_dirty());
    assert!(state.report_studio.external_conflict.is_none());

    // Selecting Mia later loads her unopened external draft cleanly.
    state.select_report_student(mia.id);
    assert_eq!(
        state.report_studio.draft_text,
        "Mia was joyful and engaged throughout April."
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dirty_open_report_conflict_banner_reload_and_keep_mine_transitions() {
    use fieldnotes_app::db_actor::{load_report_studio_student, load_workspace_snapshot};
    use fieldnotes_app::state::{AppState, AutoSaveStatus, McpSyncStatus};
    use fieldnotes_core::{SaveReportDraft, YearMonth};

    let dir = unique_temp_dir("conflict-banner");
    let db_path = dir.join("fieldnotes.db");
    let april = YearMonth::new(2026, 4).unwrap();

    let mut store = Store::open_path(&db_path).unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let lucas = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Lucas Chen".to_owned(),
            short_name: "Lucas".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "sky".to_owned(),
        })
        .unwrap();
    store
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: april,
            draft_text: "Initial MCP draft.".to_owned(),
            used_observation_ids: vec![],
            force: false,
        })
        .unwrap();

    let mut state = AppState::new(april);
    let snap0 = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    let student0 = load_report_studio_student(&store, n2.id, lucas.id, april).unwrap();
    state.apply_snapshot(snap0);
    state.select_report_student(lucas.id);
    state.apply_report_studio_student_data(student0);

    // Teacher starts typing local unsaved edits.
    state
        .report_studio
        .on_draft_text_changed("Teacher's unsaved local edits.".to_owned());
    assert!(state.report_studio.is_dirty());
    assert!(state.report_studio.external_conflict.is_none());

    // Unrelated external commit (new Observation) must NOT trigger a conflict banner.
    let mut external = Store::open_path(&db_path).unwrap();
    external
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas painted a bright sun.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-15T09:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();
    let snap1 = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    let student1 = load_report_studio_student(&store, n2.id, lucas.id, april).unwrap();
    assert!(!state.apply_snapshot(snap1));
    assert!(!state.apply_report_studio_student_data(student1));
    assert_eq!(
        state.report_studio.draft_text,
        "Teacher's unsaved local edits."
    );
    assert!(state.report_studio.external_conflict.is_none());
    assert_eq!(state.report_studio.student_evidence.len(), 1);

    // External commit modifies Lucas's Report row on disk while teacher has unsaved edits.
    external
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: april,
            draft_text: "Externally updated MCP draft v2.".to_owned(),
            used_observation_ids: vec![],
            force: true,
        })
        .unwrap();

    let snap2 = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    let student2 = load_report_studio_student(&store, n2.id, lucas.id, april).unwrap();
    assert!(!state.apply_snapshot(snap2.clone()));
    assert!(!state.apply_report_studio_student_data(student2.clone()));

    // Teacher's buffer is preserved and the conflict banner is surfaced.
    assert_eq!(
        state.report_studio.draft_text,
        "Teacher's unsaved local edits."
    );
    assert!(state.report_studio.is_dirty());
    let conflict = state
        .report_studio
        .external_conflict
        .as_ref()
        .expect("conflict banner should appear when dirty open draft changed on disk");
    assert_eq!(conflict.disk_draft_text, "Externally updated MCP draft v2.");

    // Branch A: Clicking "Reload" adopts the disk version and clears the dirty flag.
    let mut reload_branch = state.clone();
    let adopted = reload_branch
        .report_studio
        .resolve_conflict_reload()
        .expect("reload should return disk draft text");
    assert_eq!(adopted, "Externally updated MCP draft v2.");
    assert_eq!(
        reload_branch.report_studio.draft_text,
        "Externally updated MCP draft v2."
    );
    assert!(!reload_branch.report_studio.is_dirty());
    assert!(reload_branch.report_studio.external_conflict.is_none());
    assert_eq!(
        reload_branch.report_studio.auto_save_status,
        AutoSaveStatus::Saved
    );

    // Branch B: Clicking "Keep mine" dismisses the banner, preserves the teacher's
    // edits as dirty, ignores redundant reloads of the same disk version, and persists
    // the teacher's edits on next save.
    state.report_studio.resolve_conflict_keep_mine();
    assert!(state.report_studio.external_conflict.is_none());
    assert_eq!(
        state.report_studio.draft_text,
        "Teacher's unsaved local edits."
    );
    assert!(state.report_studio.is_dirty());
    assert_eq!(
        state.report_studio.auto_save_status,
        AutoSaveStatus::Unsaved
    );

    // Applying the same snapshot again does not re-open the dismissed banner.
    assert!(!state.apply_snapshot(snap2));
    assert!(!state.apply_report_studio_student_data(student2));
    assert!(state.report_studio.external_conflict.is_none());

    // Next teacher save persists the kept edits cleanly.
    let saved_report = store
        .save_teacher_report_draft(lucas.id, april, &state.report_studio.draft_text)
        .unwrap();
    state.report_studio.mark_saved_report(&saved_report);
    assert!(!state.report_studio.is_dirty());
    assert_eq!(state.report_studio.auto_save_status, AutoSaveStatus::Saved);
    assert_eq!(
        store
            .get_report(lucas.id, april)
            .unwrap()
            .unwrap()
            .draft_text,
        "Teacher's unsaved local edits."
    );

    // MCP Synced pill state transitions.
    assert_eq!(state.mcp_sync, McpSyncStatus::Synced);
    assert_eq!(state.mcp_sync.label(), "MCP Synced");
    state.mcp_sync.mark_syncing();
    assert_eq!(state.mcp_sync, McpSyncStatus::Syncing);
    assert_eq!(state.mcp_sync.label(), "Syncing…");
    state.mcp_sync.mark_synced("14:32");
    assert_eq!(state.mcp_sync.label(), "MCP Synced · 14:32");

    let _ = std::fs::remove_dir_all(&dir);
}
