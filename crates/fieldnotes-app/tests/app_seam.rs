#![allow(clippy::unwrap_used, clippy::expect_used)]

use fieldnotes_app::db_actor::{DbActor, load_workspace_snapshot};
use fieldnotes_app::state::{AppMode, AppState, SettingsTab};
use fieldnotes_core::{CreateClass, CreateStudent, Store, YearMonth};

#[test]
fn pure_view_model_handles_mode_month_class_and_settings_transitions() {
    let mut state = AppState::new(YearMonth::new(2026, 4).unwrap());
    assert_eq!(state.mode, AppMode::DailyLog);
    assert_eq!(state.active_month.to_string(), "2026-04");
    assert!(!state.settings_open);

    state.set_mode(AppMode::ReportStudio);
    assert_eq!(state.mode, AppMode::ReportStudio);

    state.prev_month();
    assert_eq!(state.active_month.to_string(), "2026-03");
    state.next_month();
    state.next_month();
    assert_eq!(state.active_month.to_string(), "2026-05");

    state.open_settings(SettingsTab::Students);
    assert!(state.settings_open);
    assert_eq!(state.settings_tab, SettingsTab::Students);

    state.set_settings_tab(SettingsTab::Preferences);
    assert_eq!(state.settings_tab, SettingsTab::Preferences);

    state.close_settings();
    assert!(!state.settings_open);
}

#[test]
fn db_actor_executes_off_thread_wal_roundtrips_and_detects_external_writes() {
    let dir =
        std::env::temp_dir().join(format!("fieldnotes-app-actor-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let db_path = dir.join("fieldnotes.db");

    let actor = DbActor::spawn_path(db_path.clone()).unwrap();

    // Create a class and student through the flume DB actor.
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

    actor
        .execute(move |store| {
            store.create_student(&CreateStudent {
                class_id: class.id,
                full_name: "Mia Lin".to_owned(),
                short_name: "Mia".to_owned(),
                nickname: None,
                pronouns: "she/her".to_owned(),
                avatar_color: "lavender".to_owned(),
            })
        })
        .recv()
        .unwrap()
        .unwrap();

    let v1 = actor
        .execute(|store| store.data_version())
        .recv()
        .unwrap()
        .unwrap();

    let snapshot = actor
        .execute(move |store| load_workspace_snapshot(store, Some(class.id)))
        .recv()
        .unwrap()
        .unwrap();

    let mut state = AppState::new(YearMonth::new(2026, 4).unwrap());
    state.apply_snapshot(snapshot);
    assert_eq!(state.active_class_id, Some(class.id));
    assert_eq!(state.active_students().len(), 1);
    assert_eq!(state.settings.coverage_radar_target, 3);
    assert_eq!(state.domain_tags.len(), 6);

    // Simulate an external fieldnotes-mcp write on a second WAL connection.
    let mut external_store = Store::open_path(&db_path).unwrap();
    external_store.set_coverage_radar_target(5).unwrap();

    let v2 = actor
        .execute(|store| store.data_version())
        .recv()
        .unwrap()
        .unwrap();
    assert_ne!(v1, v2);

    let refreshed = actor
        .execute(move |store| load_workspace_snapshot(store, Some(class.id)))
        .recv()
        .unwrap()
        .unwrap();
    state.apply_snapshot(refreshed);
    assert_eq!(state.settings.coverage_radar_target, 5);

    let _ = std::fs::remove_dir_all(&dir);
}
