#![allow(clippy::unwrap_used, clippy::expect_used)]

use fieldnotes_app::db_actor::{DbActor, load_workspace_snapshot};
use fieldnotes_app::state::{AppMode, AppState, SettingsTab};
use fieldnotes_core::{CreateClass, CreateStudent, Store, YearMonth};

#[test]
fn pure_view_model_handles_mode_month_class_and_settings_transitions() {
    let april = YearMonth::new(2026, 4).unwrap();
    let mut state = AppState::new(april);
    assert!(!state.initial_loaded);
    assert_eq!(state.mode, AppMode::DailyLog);
    assert_eq!(state.current_month, april);
    assert_eq!(state.active_month.to_string(), "2026-04");
    assert!(!state.class_menu_open);
    assert!(!state.settings_open);

    // Class switcher menu toggles and auto-closes across navigation and overlays.
    state.toggle_class_menu();
    assert!(state.class_menu_open);
    state.set_mode(AppMode::ReportStudio);
    assert_eq!(state.mode, AppMode::ReportStudio);
    assert!(!state.class_menu_open);

    state.toggle_class_menu();
    assert!(state.class_menu_open);
    state.prev_month();
    assert_eq!(state.active_month.to_string(), "2026-03");
    assert_eq!(state.current_month, april);
    assert!(!state.class_menu_open);

    state.next_month();
    state.next_month();
    assert_eq!(state.active_month.to_string(), "2026-05");
    assert_ne!(state.active_month, state.current_month);

    state.toggle_class_menu();
    state.jump_to_current_month();
    assert_eq!(state.active_month, april);
    assert!(!state.class_menu_open);

    state.toggle_class_menu();
    state.open_settings(SettingsTab::Students);
    assert!(state.settings_open);
    assert!(!state.class_menu_open);
    assert_eq!(state.settings_tab, SettingsTab::Students);

    state.set_settings_tab(SettingsTab::Preferences);
    assert_eq!(state.settings_tab, SettingsTab::Preferences);

    state.close_settings();
    assert!(!state.settings_open);

    state.toggle_class_menu();
    state.open_quick_capture();
    assert!(state.quick_capture.open);
    assert!(!state.class_menu_open);
    state.close_quick_capture();

    state.toggle_class_menu();
    assert!(state.class_menu_open);
    state.close_class_menu();
    assert!(!state.class_menu_open);

    // Initial load errors flip initial_loaded so the error banner surfaces instead of infinite loading.
    state.set_error("Failed to open database");
    assert!(state.initial_loaded);
    assert_eq!(
        state.status_error.as_deref(),
        Some("Failed to open database")
    );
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
    assert!(!state.initial_loaded);
    state.apply_snapshot(snapshot);
    assert!(state.initial_loaded);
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
fn coverage_radar_sidebar_filters_and_search_view_model_state() {
    use fieldnotes_app::state::SidebarFilter;
    use fieldnotes_core::{CoverageStatus, CreateObservation};

    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let k1 = store
        .create_class(&CreateClass {
            name: "K1".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();

    let amy = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Amy Wu".to_owned(),
            short_name: "Amy".to_owned(),
            nickname: None,
            pronouns: "she/her".to_owned(),
            avatar_color: "sage".to_owned(),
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

    let obs_march = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Built a rocket in March.".to_owned(),
            student_ids: vec![amy.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-03-15T09:00:00Z".to_owned()),
            tags: vec!["Inquiry".to_owned()],
        })
        .unwrap();
    let obs_mia_starred_social = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Shared blocks with a new friend.".to_owned(),
            student_ids: vec![mia.id],
            is_quote: false,
            is_milestone: false,
            starred: true,
            context_text: None,
            observed_at: Some("2026-04-10T09:00:00Z".to_owned()),
            tags: vec!["Social".to_owned()],
        })
        .unwrap();
    let obs_mia_unstarred_inquiry = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Asked why ice melts in the sun.".to_owned(),
            student_ids: vec![mia.id],
            is_quote: true,
            is_milestone: false,
            starred: false,
            context_text: Some("Garden".to_owned()),
            observed_at: Some("2026-04-12T09:00:00Z".to_owned()),
            tags: vec!["Inquiry".to_owned()],
        })
        .unwrap();

    let april = YearMonth::new(2026, 4).unwrap();
    let snapshot = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    assert_eq!(snapshot.coverage_radar.len(), 2);
    assert_eq!(snapshot.coverage_radar[0].student.id, amy.id);
    assert_eq!(snapshot.coverage_radar[0].observation_count, 0);
    assert_eq!(snapshot.coverage_radar[0].status, CoverageStatus::Zero);
    assert_eq!(snapshot.coverage_radar[1].student.id, mia.id);
    assert_eq!(snapshot.coverage_radar[1].observation_count, 2);
    assert_eq!(snapshot.coverage_radar[1].status, CoverageStatus::Low);

    let mut state = AppState::new(april);
    state.apply_snapshot(snapshot);
    assert!(!state.daily_log_filter.has_active_filters());
    assert_eq!(state.visible_daily_log_observations().len(), 2);

    let social_id = state
        .domain_tags
        .iter()
        .find(|t| t.name == "Social")
        .unwrap()
        .id;
    let inquiry_id = state
        .domain_tags
        .iter()
        .find(|t| t.name == "Inquiry")
        .unwrap()
        .id;

    // Click Amy in Coverage Radar -> 0 April observations for Amy.
    state.daily_log_filter.toggle_student(amy.id);
    assert!(state.daily_log_filter.has_active_filters());
    assert!(state.visible_daily_log_observations().is_empty());

    // Clicking Amy again clears the student filter.
    state.daily_log_filter.toggle_student(amy.id);
    assert!(!state.daily_log_filter.has_active_filters());
    assert_eq!(state.visible_daily_log_observations().len(), 2);

    // Combine Starred + Social tag -> only obs_mia_starred_social.
    state.daily_log_filter.set_sidebar(SidebarFilter::Starred);
    state.daily_log_filter.toggle_tag(social_id);
    let visible = state.visible_daily_log_observations();
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].id, obs_mia_starred_social.id);

    // Adding Inquiry tag (intersection) -> empty.
    state.daily_log_filter.toggle_tag(inquiry_id);
    assert!(state.visible_daily_log_observations().is_empty());

    // Clear all filters restores both April observations.
    state.daily_log_filter.clear_all();
    assert!(!state.daily_log_filter.has_active_filters());
    assert_eq!(state.visible_daily_log_observations().len(), 2);

    // Full-Class cross-month search overrides month feed and ignores stale replies.
    state.search.set_query("rocket");
    assert!(state.search.is_active());
    assert!(state.search.loading);
    let march_results = store.search_observations(n2.id, "rocket").unwrap();
    state.search.apply_results("stale-query", vec![]);
    assert!(state.search.loading);
    state.search.apply_results("rocket", march_results);
    assert!(!state.search.loading);
    let visible_search = state.visible_daily_log_observations();
    assert_eq!(visible_search.len(), 1);
    assert_eq!(visible_search[0].id, obs_march.id);

    // Clearing search returns to the April feed.
    state.search.clear();
    assert!(!state.search.is_active());
    assert_eq!(state.visible_daily_log_observations().len(), 2);
    assert!(
        state
            .visible_daily_log_observations()
            .iter()
            .any(|o| o.id == obs_mia_unstarred_inquiry.id)
    );

    // Switching Class clears student selection, active search, and closes class menu.
    state.daily_log_filter.toggle_student(mia.id);
    state.search.set_query("blocks");
    state.toggle_class_menu();
    assert!(state.class_menu_open);
    state.select_class(k1.id);
    assert!(!state.class_menu_open);
    assert!(state.daily_log_filter.selected_student_id.is_none());
    assert!(!state.search.is_active());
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
        assert_eq!(triage.drafts().len(), 1);

        // Configure split #1 (Mia, Milestone, Self-Help, Yesterday).
        let d0 = triage.active_draft_mut().unwrap();
        d0.raw_text = "Poured her own water without spilling.".to_owned();
        d0.toggle_student(mia.id);
        d0.toggle_tag("Self-Help");
        d0.is_milestone = true;
        d0.context_text = "Snack Table".to_owned();
        d0.date_choice = QuickCaptureDateChoice::Yesterday;

        // Add split #2 (Leo, Quote, Starred, Custom date, @mention in text).
        triage.add_split("2026-04-15");
        assert_eq!(triage.drafts().len(), 2);
        assert_eq!(triage.active_draft_index, 1);
        let d1 = triage.active_draft_mut().unwrap();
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

#[test]
fn report_studio_view_model_transitions_and_student_loader() {
    use fieldnotes_app::db_actor::load_report_studio_student;
    use fieldnotes_app::state::AutoSaveStatus;
    use fieldnotes_core::{CreateObservation, ReportStatus};

    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let lucas = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Lucas Park".to_owned(),
            short_name: "Lucas".to_owned(),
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

    let march = YearMonth::new(2026, 3).unwrap();
    let april = YearMonth::new(2026, 4).unwrap();

    let late_march_obs = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Helped set up mats for rest time.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-03-30T11:00:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();
    let april_quote = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "\"Look how tall our bridge is!\"".to_owned(),
            student_ids: vec![lucas.id, mia.id],
            is_quote: true,
            is_milestone: false,
            starred: true,
            context_text: Some("Block Corner".to_owned()),
            observed_at: Some("2026-04-08T10:00:00Z".to_owned()),
            tags: vec!["Social".to_owned()],
        })
        .unwrap();

    // March finalized report for Lucas; April Done report for Mia.
    store
        .save_teacher_report_draft(lucas.id, march, "March report for Lucas.")
        .unwrap();
    store
        .set_report_status(lucas.id, march, ReportStatus::Done)
        .unwrap();
    store
        .save_teacher_report_draft(mia.id, april, "Mia had a wonderful April.")
        .unwrap();
    store
        .set_report_status(mia.id, april, ReportStatus::Done)
        .unwrap();

    let snap = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    let mut state = AppState::new(april);
    state.apply_snapshot(snap);

    // Progress summary: 1 / 2 Done.
    assert_eq!(state.report_studio_progress(), (1, 2));
    // Auto-selects first student in roster.
    assert!(state.report_studio.selected_student_id.is_some());

    // Search filters by nickname/name case-insensitively.
    state.report_studio.set_student_search("lulu");
    let filtered = state.filtered_report_roster();
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].student.id, lucas.id);
    state.report_studio.set_student_search("");

    // Load Lucas's student data (includes late-March rollover + March previous report).
    let lucas_data = load_report_studio_student(&store, n2.id, lucas.id, april).unwrap();
    assert_eq!(lucas_data.evidence.len(), 2);
    assert_eq!(lucas_data.evidence[0].id, april_quote.id);
    assert_eq!(lucas_data.evidence[1].id, late_march_obs.id);
    assert_eq!(
        lucas_data.previous_report.as_ref().unwrap().draft_text,
        "March report for Lucas."
    );

    state.select_report_student(lucas.id);
    state.apply_report_studio_student_data(lucas_data);

    // Editing draft text updates word count and dirty/auto-save state.
    state
        .report_studio
        .on_draft_text_changed("Lucas showed steady growth this month.".to_owned());
    assert_eq!(state.report_studio.word_count(), 6);
    assert!(state.report_studio.is_dirty());
    assert_eq!(
        state.report_studio.auto_save_status,
        AutoSaveStatus::Unsaved
    );

    state.report_studio.mark_saving();
    assert_eq!(state.report_studio.auto_save_status, AutoSaveStatus::Saving);

    state
        .report_studio
        .mark_saved("Lucas showed steady growth this month.");
    assert!(!state.report_studio.is_dirty());
    assert_eq!(state.report_studio.auto_save_status, AutoSaveStatus::Saved);

    // Compare Prev Month and Copy feedback toggles.
    assert!(!state.report_studio.compare_prev_month);
    state.report_studio.toggle_compare_prev_month();
    assert!(state.report_studio.compare_prev_month);

    assert!(!state.report_studio.copied_feedback);
    state.report_studio.mark_copied();
    assert!(state.report_studio.copied_feedback);
}

#[test]
fn report_studio_collation_view_model_partitions_progressions_standalone_and_duplicate_clusters() {
    use fieldnotes_app::db_actor::load_report_studio_student;
    use fieldnotes_core::{CollationGroupType, CreateObservation, GroupObservations};

    let mut store = Store::open_in_memory().unwrap();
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
    let april = YearMonth::new(2026, 4).unwrap();

    let obs_early = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas needed help starting his coat zipper.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-02T09:00:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();
    let obs_later = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas zipped his coat all by himself.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: true,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-16T09:00:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();
    let obs_dup = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas zipped his coat independently.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-16T09:05:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();
    let obs_quote = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "\"I can do it myself now!\"".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: true,
            is_milestone: false,
            starred: true,
            context_text: Some("Cubby area".to_owned()),
            observed_at: Some("2026-04-18T10:00:00Z".to_owned()),
            tags: vec!["Language".to_owned()],
        })
        .unwrap();

    let prog = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![obs_later.id, obs_early.id],
            summary_text: Some("Built full coat-zipping independence.".to_owned()),
            force: false,
        })
        .unwrap();
    let dup = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::DuplicateCluster,
            observation_ids: vec![obs_dup.id],
            summary_text: None,
            force: false,
        })
        .unwrap();

    let snap = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    let mut state = AppState::new(april);
    state.apply_snapshot(snap);
    // Coverage Radar excludes the folded duplicate (3 non-duplicate observations).
    assert_eq!(state.coverage_radar[0].observation_count, 3);

    let student_data = load_report_studio_student(&store, n2.id, lucas.id, april).unwrap();
    state.select_report_student(lucas.id);
    state.apply_report_studio_student_data(student_data);

    let collated = state.report_studio.collated_evidence();
    assert_eq!(collated.progressions.len(), 1);
    assert_eq!(collated.progressions[0].group.id, prog.id);
    // Progression members are ordered chronologically oldest-to-newest.
    let prog_obs_ids: Vec<_> = collated.progressions[0]
        .observations
        .iter()
        .map(|o| o.id)
        .collect();
    assert_eq!(prog_obs_ids, vec![obs_early.id, obs_later.id]);

    // Standalone holds only ungrouped observations/quotes.
    assert_eq!(collated.standalone.len(), 1);
    assert_eq!(collated.standalone[0].id, obs_quote.id);

    // Duplicate clusters are collapsed by default and toggle cleanly.
    assert_eq!(collated.duplicate_clusters.len(), 1);
    assert_eq!(collated.duplicate_clusters[0].group.id, dup.id);
    assert!(!state.report_studio.is_duplicate_cluster_expanded(dup.id));
    state
        .report_studio
        .toggle_duplicate_cluster_expanded(dup.id);
    assert!(state.report_studio.is_duplicate_cluster_expanded(dup.id));

    // Inline progression summary edit state transitions.
    state
        .report_studio
        .begin_edit_progression_summary(&collated.progressions[0].group);
    assert_eq!(
        state
            .report_studio
            .editing_progression_summary
            .as_ref()
            .unwrap()
            .group_id,
        prog.id
    );
    state.report_studio.cancel_edit_progression_summary();
    assert!(state.report_studio.editing_progression_summary.is_none());

    // Un-folding the duplicate dissolves the cluster, moves obs_dup back to standalone,
    // prunes expanded_duplicate_clusters, and restores Coverage Radar count to 4.
    store
        .remove_observation_from_group(dup.id, obs_dup.id)
        .unwrap();
    let snap2 = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    let data2 = load_report_studio_student(&store, n2.id, lucas.id, april).unwrap();
    state.apply_snapshot(snap2);
    state.apply_report_studio_student_data(data2);

    assert_eq!(state.coverage_radar[0].observation_count, 4);
    assert!(!state.report_studio.is_duplicate_cluster_expanded(dup.id));
    let collated2 = state.report_studio.collated_evidence();
    assert!(collated2.duplicate_clusters.is_empty());
    assert_eq!(collated2.standalone.len(), 2);
}

#[test]
fn local_date_time_label_uses_local_calendar_date_across_utc_midnight() {
    use fieldnotes_app::state::format_local_date_time_label;

    let utc_minus_5 = time::UtcOffset::from_hms(-5, 0, 0).unwrap();
    let utc_plus_8 = time::UtcOffset::from_hms(8, 0, 0).unwrap();

    // 2026-04-16T02:30:00Z is still April 15 at 9:30 PM in UTC-5.
    assert_eq!(
        format_local_date_time_label("2026-04-16T02:30:00Z", utc_minus_5),
        "2026-04-15 · 9:30 PM"
    );
    // 2026-04-15T22:30:00Z is already April 16 at 6:30 AM in UTC+8.
    assert_eq!(
        format_local_date_time_label("2026-04-15T22:30:00Z", utc_plus_8),
        "2026-04-16 · 6:30 AM"
    );
}

#[test]
fn mark_used_while_dirty_does_not_trigger_false_conflict_and_optimistic_save_detects_external_edit()
{
    use fieldnotes_app::db_actor::{
        DraftSaveOutcome, load_report_studio_student, load_workspace_snapshot,
        save_teacher_report_draft_checked,
    };
    use fieldnotes_core::{CreateObservation, SaveReportDraft};

    let mut store = Store::open_in_memory().unwrap();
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
    let april = YearMonth::new(2026, 4).unwrap();
    let obs = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas built a tall wooden bridge.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-10T10:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();
    store
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: april,
            draft_text: "Initial draft.".to_owned(),
            used_observation_ids: vec![],
            force: false,
        })
        .unwrap();

    let mut state = AppState::new(april);
    let snap = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    state.apply_snapshot(snap);
    state.select_report_student(lucas.id);
    let data = load_report_studio_student(&store, n2.id, lucas.id, april).unwrap();
    state.apply_report_studio_student_data(data);

    // Teacher types local unsaved edits.
    state
        .report_studio
        .on_draft_text_changed("Initial draft. Plus teacher edits.".to_owned());
    assert!(state.report_studio.is_dirty());

    // Clicking Mark Used bumps reports.updated_at without changing draft_text.
    let updated_report = store
        .toggle_observation_used(lucas.id, april, obs.id, true)
        .unwrap();
    state
        .report_studio
        .acknowledge_disk_metadata(&updated_report);
    let snap_after_used = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    let data_after_used = load_report_studio_student(&store, n2.id, lucas.id, april).unwrap();
    state.apply_snapshot(snap_after_used);
    state.apply_report_studio_student_data(data_after_used);

    // Must NOT surface a false external-edit conflict banner!
    assert!(state.report_studio.external_conflict.is_none());
    assert_eq!(
        state.report_studio.draft_text,
        "Initial draft. Plus teacher edits."
    );

    // Now simulate an external MCP commit racing ahead of auto-save.
    store
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: april,
            draft_text: "External MCP draft v2.".to_owned(),
            used_observation_ids: vec![obs.id],
            force: true,
        })
        .unwrap();

    // Optimistic draft save detects the divergence and returns Conflict instead of clobbering.
    let outcome = save_teacher_report_draft_checked(
        &mut store,
        lucas.id,
        april,
        &state.report_studio.draft_text,
        &state.report_studio.last_saved_text,
    )
    .unwrap();
    match outcome {
        DraftSaveOutcome::Conflict(disk_report) => {
            assert_eq!(disk_report.draft_text, "External MCP draft v2.");
            state.report_studio.record_external_conflict(&disk_report);
        }
        DraftSaveOutcome::Saved(_) => panic!("expected Conflict, got Saved"),
    }
    assert!(state.report_studio.external_conflict.is_some());
    // Disk still holds the external MCP draft (not clobbered).
    assert_eq!(
        store
            .get_report(lucas.id, april)
            .unwrap()
            .unwrap()
            .draft_text,
        "External MCP draft v2."
    );
}

#[test]
fn stale_report_studio_student_reply_from_prior_month_is_ignored_after_month_switch() {
    use fieldnotes_app::db_actor::{load_report_studio_student, load_workspace_snapshot};
    use fieldnotes_core::CreateObservation;

    let mut store = Store::open_in_memory().unwrap();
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
    let march = YearMonth::new(2026, 3).unwrap();
    let april = YearMonth::new(2026, 4).unwrap();

    store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "March observation.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-03-10T10:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();

    let mut state = AppState::new(march);
    let march_snap = load_workspace_snapshot(&store, Some(n2.id), march).unwrap();
    state.apply_snapshot(march_snap);
    state.select_report_student(lucas.id);

    // Fetch March data while still on March, then switch to April before it arrives.
    let stale_march_data = load_report_studio_student(&store, n2.id, lucas.id, march).unwrap();
    state.next_month();
    assert_eq!(state.active_month, april);

    // Late-arriving March reply must be discarded.
    assert!(!state.apply_report_studio_student_data(stale_march_data));
    assert!(state.report_studio.student_evidence.is_empty());
}

#[test]
fn quick_capture_autocomplete_index_cycles_and_inbox_source_label_avoids_dump() {
    use fieldnotes_app::state::{QuickCaptureState, inbox_source_label};
    use fieldnotes_core::InboxItemSource;

    let mut qc = QuickCaptureState::default();
    assert_eq!(qc.autocomplete_index, 0);
    qc.move_autocomplete_next(3);
    assert_eq!(qc.autocomplete_index, 1);
    qc.move_autocomplete_next(3);
    assert_eq!(qc.autocomplete_index, 2);
    qc.move_autocomplete_next(3);
    assert_eq!(qc.autocomplete_index, 0);
    qc.move_autocomplete_prev(3);
    assert_eq!(qc.autocomplete_index, 2);
    qc.reset_autocomplete_index();
    assert_eq!(qc.autocomplete_index, 0);

    assert_eq!(
        inbox_source_label(InboxItemSource::ManualPaste),
        "Manual Paste"
    );
}

#[test]
fn confirming_delete_observation_id_lifecycle_clears_across_transitions_and_deletes() {
    use fieldnotes_app::state::DailyLogSection;
    use fieldnotes_core::CreateObservation;

    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let k1 = store
        .create_class(&CreateClass {
            name: "K1".to_owned(),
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
    let obs = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Mia painted a rainbow.".to_owned(),
            student_ids: vec![mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-12T09:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();

    let april = YearMonth::new(2026, 4).unwrap();
    let mut state = AppState::new(april);
    let snap = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    state.apply_snapshot(snap);
    assert!(state.confirming_delete_observation_id.is_none());

    // Request and cancel delete.
    state.request_delete_observation(obs.id);
    assert_eq!(state.confirming_delete_observation_id, Some(obs.id));
    state.cancel_delete_observation();
    assert!(state.confirming_delete_observation_id.is_none());

    // Cleared on begin_edit_observation.
    state.request_delete_observation(obs.id);
    state.begin_edit_observation(&obs);
    assert!(state.confirming_delete_observation_id.is_none());
    state.cancel_edit_observation();

    // Cleared on open_settings and open_quick_capture.
    state.request_delete_observation(obs.id);
    state.open_settings(SettingsTab::Classes);
    assert!(state.confirming_delete_observation_id.is_none());
    state.close_settings();

    state.request_delete_observation(obs.id);
    state.open_quick_capture();
    assert!(state.confirming_delete_observation_id.is_none());
    state.close_quick_capture();

    // Cleared on month transitions.
    state.request_delete_observation(obs.id);
    state.prev_month();
    assert!(state.confirming_delete_observation_id.is_none());

    state.request_delete_observation(obs.id);
    state.next_month();
    assert!(state.confirming_delete_observation_id.is_none());

    state.next_month();
    state.request_delete_observation(obs.id);
    state.jump_to_current_month();
    assert!(state.confirming_delete_observation_id.is_none());

    // Cleared on section/mode switches and select_class.
    state.request_delete_observation(obs.id);
    state.set_daily_log_section(DailyLogSection::Unsorted);
    assert!(state.confirming_delete_observation_id.is_none());
    state.set_daily_log_section(DailyLogSection::AllObservations);

    state.request_delete_observation(obs.id);
    state.set_mode(AppMode::ReportStudio);
    assert!(state.confirming_delete_observation_id.is_none());
    state.set_mode(AppMode::DailyLog);

    state.request_delete_observation(obs.id);
    state.select_class(k1.id);
    assert!(state.confirming_delete_observation_id.is_none());

    // Pruned by apply_snapshot once the observation is deleted.
    state.select_class(n2.id);
    let snap_before = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    state.apply_snapshot(snap_before);
    state.request_delete_observation(obs.id);
    assert_eq!(state.confirming_delete_observation_id, Some(obs.id));

    store.delete_observation(obs.id).unwrap();
    let snap_after = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    state.apply_snapshot(snap_after);
    assert!(state.confirming_delete_observation_id.is_none());
}

#[test]
fn quick_capture_error_clearing_and_domain_tag_preview_helpers() {
    use fieldnotes_app::state::QuickCaptureState;

    let store = Store::open_in_memory().unwrap();
    let existing_tags = store.list_domain_tags().unwrap();

    let mut qc = QuickCaptureState::default();
    qc.open();
    qc.set_error("Note text cannot be empty");
    assert_eq!(qc.error.as_deref(), Some("Note text cannot be empty"));
    qc.clear_error();
    assert!(qc.error.is_none());

    // Toggle Domain Tags case-insensitively and merge with inline #tags without duplicates.
    qc.toggle_tag("Social");
    assert_eq!(qc.selected_tag_names, vec!["Social"]);
    qc.toggle_tag("social");
    assert!(qc.selected_tag_names.is_empty());

    qc.toggle_tag("Social");
    let parsed_tags = vec![
        "social".to_owned(),
        "Block Play".to_owned(),
        "block play".to_owned(),
        "Inquiry".to_owned(),
        "Gardening".to_owned(),
        "  ".to_owned(),
    ];
    assert_eq!(
        qc.merged_tag_names(&parsed_tags),
        vec!["Social", "Block Play", "Inquiry", "Gardening"]
    );

    // Only inline #tags absent from existing_tags appear as auto-create preview pills.
    assert_eq!(
        QuickCaptureState::unknown_parsed_tags(&parsed_tags, &existing_tags),
        vec!["Block Play", "Gardening"]
    );
}

#[test]
fn confirming_dismiss_inbox_id_lifecycle_and_triage_readiness_helpers() {
    use fieldnotes_app::state::DailyLogSection;
    use fieldnotes_core::{CreateInboxItem, InboxItemSource};

    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let k1 = store
        .create_class(&CreateClass {
            name: "K1".to_owned(),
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
    let students = vec![mia.clone()];

    let item = store
        .create_inbox_item(&CreateInboxItem {
            class_id: n2.id,
            raw_text: "Shared blocks during free play.".to_owned(),
            source: InboxItemSource::ManualPaste,
            captured_at: Some("2026-04-15T10:00:00Z".to_owned()),
        })
        .unwrap();

    let april = YearMonth::new(2026, 4).unwrap();
    let mut state = AppState::new(april);
    let snap = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    state.apply_snapshot(snap);
    state.set_daily_log_section(DailyLogSection::Unsorted);
    assert!(state.confirming_dismiss_inbox_id.is_none());

    // Request and cancel inline dismiss confirmation.
    state.request_dismiss_inbox_item(item.id);
    assert_eq!(state.confirming_dismiss_inbox_id, Some(item.id));
    state.cancel_dismiss_inbox_item();
    assert!(state.confirming_dismiss_inbox_id.is_none());

    // Cleared on begin_triage_inbox_item.
    state.request_dismiss_inbox_item(item.id);
    state.begin_triage_inbox_item(&item, "2026-04-15");
    assert!(state.confirming_dismiss_inbox_id.is_none());

    // Triage readiness + error clearing checks.
    {
        let triage = state.triaging_inbox.as_mut().unwrap();
        // Initial text has no Student -> not ready.
        assert!(!triage.is_draft_ready(0, "Shared blocks during free play.", &students));
        // Live @mention without observation text -> still not ready.
        assert!(!triage.is_draft_ready(0, "@Mia", &students));
        // Live @mention with observation text -> ready immediately.
        assert!(triage.is_draft_ready(0, "@Mia shared blocks during free play.", &students));

        // Selecting a Student chip makes stored text ready; add a second empty split.
        triage.active_draft_mut().unwrap().toggle_student(mia.id);
        assert!(triage.is_draft_ready(0, "Shared blocks during free play.", &students));

        triage.add_split("2026-04-15");
        assert_eq!(triage.active_draft_index, 1);
        // Split 0 stays ready via stored text while active split 1 uses live text.
        assert!(triage.is_draft_ready(0, "", &students));
        assert!(!triage.is_draft_ready(1, "", &students));
        assert!(triage.is_draft_ready(1, "@Mia stacked cups.", &students));

        triage.set_error("Observation #2: attach at least one Student");
        assert!(triage.error.is_some());
        triage.select_draft(0);
        assert!(triage.error.is_none());
        triage.set_error("Temporary error");
        triage.clear_error();
        assert!(triage.error.is_none());
    }
    state.cancel_triage_inbox_item();

    // Cleared on open_settings, open_quick_capture, leaving Unsorted, set_mode, and select_class.
    state.request_dismiss_inbox_item(item.id);
    state.open_settings(SettingsTab::Classes);
    assert!(state.confirming_dismiss_inbox_id.is_none());
    state.close_settings();

    state.request_dismiss_inbox_item(item.id);
    state.open_quick_capture();
    assert!(state.confirming_dismiss_inbox_id.is_none());
    state.close_quick_capture();

    state.request_dismiss_inbox_item(item.id);
    state.set_daily_log_section(DailyLogSection::AllObservations);
    assert!(state.confirming_dismiss_inbox_id.is_none());
    state.set_daily_log_section(DailyLogSection::Unsorted);

    state.request_dismiss_inbox_item(item.id);
    state.set_mode(AppMode::ReportStudio);
    assert!(state.confirming_dismiss_inbox_id.is_none());
    state.set_mode(AppMode::DailyLog);

    state.request_dismiss_inbox_item(item.id);
    state.select_class(k1.id);
    assert!(state.confirming_dismiss_inbox_id.is_none());

    // Pruned by apply_snapshot once the Inbox Item is resolved.
    state.select_class(n2.id);
    let snap_before = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    state.apply_snapshot(snap_before);
    state.request_dismiss_inbox_item(item.id);
    assert_eq!(state.confirming_dismiss_inbox_id, Some(item.id));

    store.resolve_inbox_item(item.id).unwrap();
    let snap_after = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    state.apply_snapshot(snap_after);
    assert!(state.confirming_dismiss_inbox_id.is_none());
}

#[test]
fn confirming_delete_tag_id_lifecycle() {
    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let k1 = store
        .create_class(&CreateClass {
            name: "K1".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let tag = store.create_domain_tag("Block Play", "sage").unwrap();

    let april = YearMonth::new(2026, 4).unwrap();
    let mut state = AppState::new(april);
    let snap = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    state.apply_snapshot(snap);
    assert!(state.confirming_delete_tag_id.is_none());

    // Arm and cancel inline Domain Tag delete confirmation.
    state.open_settings(SettingsTab::DomainTags);
    state.request_delete_tag(tag.id);
    assert_eq!(state.confirming_delete_tag_id, Some(tag.id));
    state.cancel_delete_tag();
    assert!(state.confirming_delete_tag_id.is_none());

    // Cleared on set_settings_tab.
    state.request_delete_tag(tag.id);
    state.set_settings_tab(SettingsTab::Classes);
    assert!(state.confirming_delete_tag_id.is_none());

    // Cleared on close_settings.
    state.set_settings_tab(SettingsTab::DomainTags);
    state.request_delete_tag(tag.id);
    state.close_settings();
    assert!(state.confirming_delete_tag_id.is_none());

    // Cleared on open_settings, open_quick_capture, and select_class.
    state.request_delete_tag(tag.id);
    state.open_settings(SettingsTab::DomainTags);
    assert!(state.confirming_delete_tag_id.is_none());

    state.request_delete_tag(tag.id);
    state.open_quick_capture();
    assert!(state.confirming_delete_tag_id.is_none());
    state.close_quick_capture();

    state.open_settings(SettingsTab::DomainTags);
    state.request_delete_tag(tag.id);
    state.select_class(k1.id);
    assert!(state.confirming_delete_tag_id.is_none());

    // Preserved by apply_snapshot while tag still exists, then pruned once deleted.
    state.select_class(n2.id);
    state.request_delete_tag(tag.id);
    let snap_still_present = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    state.apply_snapshot(snap_still_present);
    assert_eq!(state.confirming_delete_tag_id, Some(tag.id));

    store.delete_domain_tag(tag.id).unwrap();
    let snap_after_delete = load_workspace_snapshot(&store, Some(n2.id), april).unwrap();
    state.apply_snapshot(snap_after_delete);
    assert!(state.confirming_delete_tag_id.is_none());
}
