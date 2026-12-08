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
        .execute(move |store| {
            load_workspace_snapshot(store, Some(class.id), YearMonth::new(2026, 4).unwrap())
        })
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
        .execute(move |store| {
            load_workspace_snapshot(store, Some(class.id), YearMonth::new(2026, 4).unwrap())
        })
        .recv()
        .unwrap()
        .unwrap();
    state.apply_snapshot(refreshed);
    assert_eq!(state.settings.coverage_radar_target, 5);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn quick_capture_view_model_backdating_autocomplete_and_daily_log_grouping() {
    use fieldnotes_app::state::{
        AutocompleteSuggestions, QuickCaptureDateChoice, autocomplete_candidates,
        group_observations_by_date,
    };
    use fieldnotes_core::CreateObservation;
    use time::{Date, Month, PrimitiveDateTime, Time, UtcOffset};

    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let leo = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Leo Chen".to_owned(),
            short_name: "Leo C.".to_owned(),
            nickname: Some("Lulu".to_owned()),
            pronouns: "he/him".to_owned(),
            avatar_color: "sky".to_owned(),
        })
        .unwrap();
    let mia = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Mia Lin".to_owned(),
            short_name: "Mia".to_owned(),
            nickname: None,
            pronouns: "she/her".to_owned(),
            avatar_color: "lavender".to_owned(),
        })
        .unwrap();
    let tags = store.list_domain_tags().unwrap();
    let students = vec![leo.clone(), mia.clone()];

    // Autocomplete suggestions for @ and #.
    match autocomplete_candidates("Played with @lu", &students, &tags) {
        AutocompleteSuggestions::Students(matches) => {
            assert_eq!(matches.len(), 1);
            assert_eq!(matches[0].id, leo.id);
        }
        other => panic!("expected student suggestions, got {other:?}"),
    }
    match autocomplete_candidates("Zipped coat #se", &students, &tags) {
        AutocompleteSuggestions::Tags(matches) => {
            assert_eq!(matches.len(), 1);
            assert_eq!(matches[0].name, "Self-Help");
        }
        other => panic!("expected tag suggestions, got {other:?}"),
    }

    // Quick capture state transitions + backdating (Today, Yesterday, Custom).
    let mut state = AppState::new(YearMonth::new(2026, 4).unwrap());
    state.open_quick_capture();
    assert!(state.quick_capture.open);
    state.quick_capture.toggle_student(mia.id);
    state.quick_capture.toggle_quote();
    state.quick_capture.toggle_milestone();
    state.quick_capture.toggle_starred();
    state
        .quick_capture
        .set_date_choice(QuickCaptureDateChoice::Yesterday);

    let now_utc = PrimitiveDateTime::new(
        Date::from_calendar_date(2026, Month::April, 15).unwrap(),
        Time::from_hms(10, 0, 0).unwrap(),
    )
    .assume_utc();

    let payload = state
        .quick_capture
        .build_create_observation(
            n2.id,
            "\"Look at our bridge!\" with @\"Leo C.\" #Social #\"Block Play\"",
            "Block Corner",
            "",
            &students,
            now_utc,
        )
        .unwrap();
    assert_eq!(payload.student_ids, vec![mia.id, leo.id]);
    assert_eq!(payload.raw_text, "\"Look at our bridge!\" with Leo C.");
    assert!(payload.is_quote);
    assert!(payload.is_milestone);
    assert!(payload.starred);
    assert_eq!(payload.context_text.as_deref(), Some("Block Corner"));
    assert_eq!(payload.observed_at.as_deref(), Some("2026-04-14T10:00:00Z"));
    assert_eq!(payload.tags, vec!["Social", "Block Play"]);

    // Custom date backdating.
    state
        .quick_capture
        .set_date_choice(QuickCaptureDateChoice::Custom);
    let custom_payload = state
        .quick_capture
        .build_create_observation(
            n2.id,
            "@Mia painted flowers",
            "",
            "2026-04-02",
            &students,
            now_utc,
        )
        .unwrap();
    assert_eq!(
        custom_payload.observed_at.as_deref(),
        Some("2026-04-02T12:00:00Z")
    );

    // Daily Log date grouping: Today, Yesterday, and Calendar date; multi-student card appears once.
    let obs_today = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Shared snacks happily.".to_owned(),
            student_ids: vec![leo.id, mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-15T09:00:00Z".to_owned()),
            tags: vec!["Social".to_owned()],
        })
        .unwrap();
    let obs_yesterday = store.create_observation(&payload).unwrap();
    let obs_older = store.create_observation(&custom_payload).unwrap();

    let snapshot =
        load_workspace_snapshot(&store, Some(n2.id), YearMonth::new(2026, 4).unwrap()).unwrap();
    assert_eq!(snapshot.observations.len(), 3);

    let today_date = now_utc.date();
    let groups = group_observations_by_date(&snapshot.observations, today_date, UtcOffset::UTC);
    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0].label, "Today");
    assert_eq!(groups[0].observations.len(), 1);
    assert_eq!(groups[0].observations[0].id, obs_today.id);
    assert_eq!(groups[0].observations[0].students.len(), 2);

    assert_eq!(groups[1].label, "Yesterday");
    assert_eq!(groups[1].observations[0].id, obs_yesterday.id);

    assert_eq!(groups[2].label, "Apr 2, 2026");
    assert_eq!(groups[2].observations[0].id, obs_older.id);

    // Inline edit state lifecycle.
    state.begin_edit_observation(&obs_today);
    assert_eq!(
        state.editing_observation.as_ref().map(|e| e.observation_id),
        Some(obs_today.id)
    );
    state.cancel_edit_observation();
    assert!(state.editing_observation.is_none());
}

#[test]
fn quick_capture_zero_student_routes_to_inbox_and_unsorted_triage_view_model_splits_atomically() {
    use fieldnotes_app::state::{DailyLogSection, QuickCaptureDateChoice, QuickCaptureSubmission};
    use fieldnotes_core::{CreateInboxItem, InboxItemSource};
    use time::{Date, Month, PrimitiveDateTime, Time};

    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let mia = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Mia Lin".to_owned(),
            short_name: "Mia".to_owned(),
            nickname: None,
            pronouns: "she/her".to_owned(),
            avatar_color: "lavender".to_owned(),
        })
        .unwrap();
    let leo = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Leo Chen".to_owned(),
            short_name: "Leo C.".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "sky".to_owned(),
        })
        .unwrap();
    let students = vec![mia.clone(), leo.clone()];

    let now_utc = PrimitiveDateTime::new(
        Date::from_calendar_date(2026, Month::April, 15).unwrap(),
        Time::from_hms(10, 0, 0).unwrap(),
    )
    .assume_utc();

    let mut state = AppState::new(YearMonth::new(2026, 4).unwrap());
    state.open_quick_capture();

    // Zero students -> routes to InboxItem(source = QuickCapture) instead of failing validation.
    let submission = state
        .quick_capture
        .build_submission(
            n2.id,
            "Found a ladybug near the sandpit #Inquiry",
            "",
            "",
            &students,
            now_utc,
        )
        .unwrap();
    let quick_inbox_input = match submission {
        QuickCaptureSubmission::InboxItem(item) => item,
        QuickCaptureSubmission::Observation(_) => {
            panic!("expected InboxItem when zero students are attached")
        }
    };
    assert_eq!(quick_inbox_input.source, InboxItemSource::QuickCapture);
    assert_eq!(
        quick_inbox_input.raw_text,
        "Found a ladybug near the sandpit #Inquiry"
    );
    assert_eq!(
        quick_inbox_input.captured_at.as_deref(),
        Some("2026-04-15T10:00:00Z")
    );

    let quick_item = store.create_inbox_item(&quick_inbox_input).unwrap();
    let paste_item = store
        .create_inbox_item(&CreateInboxItem {
            class_id: n2.id,
            raw_text: "Mia poured her own water. Leo said 'The clouds are racing!'".to_owned(),
            source: InboxItemSource::ManualPaste,
            captured_at: Some("2026-04-15T11:00:00Z".to_owned()),
        })
        .unwrap();

    let snap1 =
        load_workspace_snapshot(&store, Some(n2.id), YearMonth::new(2026, 4).unwrap()).unwrap();
    state.apply_snapshot(snap1);
    assert_eq!(state.unresolved_inbox_count(), 2);
    assert!(state.observations.is_empty());

    // Switch to Unsorted section and begin triaging the pasted dump into 2 Observations.
    state.set_daily_log_section(DailyLogSection::Unsorted);
    assert_eq!(state.daily_log_section, DailyLogSection::Unsorted);

    state.begin_triage_inbox_item(&paste_item, "2026-04-15");
    {
        let triage = state.triaging_inbox.as_mut().unwrap();
        assert_eq!(triage.inbox_item_id, paste_item.id);
        assert_eq!(triage.drafts.len(), 1);

        // Configure split #1 (Mia, Milestone, Self-Help, Yesterday).
        let d0 = triage.active_draft_mut();
        d0.raw_text = "Poured her own water without spilling.".to_owned();
        d0.toggle_student(mia.id);
        d0.toggle_tag("Self-Help");
        d0.is_milestone = true;
        d0.context_text = "Snack Table".to_owned();
        d0.date_choice = QuickCaptureDateChoice::Yesterday;

        // Add split #2 (Leo, Quote, Starred, Custom date, @mention in text).
        triage.add_split("2026-04-15");
        assert_eq!(triage.drafts.len(), 2);
        assert_eq!(triage.active_draft_index, 1);
        let d1 = triage.active_draft_mut();
        d1.raw_text = "@\"Leo C.\" \"The clouds are racing!\" #Language".to_owned();
        d1.is_quote = true;
        d1.starred = true;
        d1.date_choice = QuickCaptureDateChoice::Custom;
        d1.custom_date = "2026-04-12".to_owned();
    }

    let payloads = state
        .triaging_inbox
        .as_ref()
        .unwrap()
        .build_observations(n2.id, &students, now_utc)
        .unwrap();
    assert_eq!(payloads.len(), 2);
    assert_eq!(payloads[0].student_ids, vec![mia.id]);
    assert_eq!(
        payloads[0].observed_at.as_deref(),
        Some("2026-04-14T10:00:00Z")
    );
    assert!(payloads[0].is_milestone);
    assert_eq!(payloads[1].student_ids, vec![leo.id]);
    assert_eq!(payloads[1].raw_text, "\"The clouds are racing!\"");
    assert_eq!(
        payloads[1].observed_at.as_deref(),
        Some("2026-04-12T12:00:00Z")
    );
    assert!(payloads[1].is_quote);
    assert!(payloads[1].starred);
    assert_eq!(payloads[1].tags, vec!["Language"]);

    let (resolved, created) = store.triage_inbox_item(paste_item.id, &payloads).unwrap();
    assert!(resolved.resolved_at.is_some());
    assert_eq!(created.len(), 2);

    // Dismissing the quick capture item drops unresolved count to 0.
    store.resolve_inbox_item(quick_item.id).unwrap();

    let snap2 =
        load_workspace_snapshot(&store, Some(n2.id), YearMonth::new(2026, 4).unwrap()).unwrap();
    state.apply_snapshot(snap2);
    assert_eq!(state.unresolved_inbox_count(), 0);
    assert_eq!(state.observations.len(), 2);
}
