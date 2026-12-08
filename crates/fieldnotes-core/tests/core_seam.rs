#![allow(clippy::unwrap_used, clippy::expect_used)]

use fieldnotes_core::{ClassId, CoreError, Store, StudentId, YearMonth};

#[test]
fn year_month_validates_and_navigates_months() {
    let jan = "2026-01".parse::<YearMonth>().unwrap();
    assert_eq!(jan.year(), 2026);
    assert_eq!(jan.month(), 1);
    assert_eq!(jan.to_string(), "2026-01");
    assert_eq!(jan.prev().to_string(), "2025-12");
    assert_eq!(jan.next().to_string(), "2026-02");

    let dec = YearMonth::new(2026, 12).unwrap();
    assert_eq!(dec.next().to_string(), "2027-01");

    assert!(matches!(
        "2026-13".parse::<YearMonth>(),
        Err(CoreError::InvalidYearMonth(_))
    ));
    assert!(matches!(
        "2026-00".parse::<YearMonth>(),
        Err(CoreError::InvalidYearMonth(_))
    ));
    assert!(matches!(
        "26-04".parse::<YearMonth>(),
        Err(CoreError::InvalidYearMonth(_))
    ));

    let class_id = ClassId::new(7);
    let student_id = StudentId::new(42);
    assert_eq!(class_id.get(), 7);
    assert_eq!(student_id.get(), 42);
}

#[test]
fn initial_migration_seeds_starter_domain_tags_and_default_settings() {
    let store = Store::open_in_memory().unwrap();

    let tags = store.list_domain_tags().unwrap();
    let tag_names: Vec<&str> = tags.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        tag_names,
        vec![
            "Inquiry",
            "Language",
            "Motor",
            "Numeracy",
            "Self-Help",
            "Social",
        ]
    );

    let settings = store.get_settings().unwrap();
    assert_eq!(settings.coverage_radar_target, 3);
}

use fieldnotes_core::{CreateClass, CreateStudent, UpdateClass, UpdateStudent, UpsertStudent};

#[test]
fn file_store_reopen_is_idempotent_and_detects_external_commits() {
    let dir = std::env::temp_dir().join(format!("fieldnotes-core-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let db_path = dir.join("fieldnotes.db");

    {
        let mut store1 = Store::open_path(&db_path).unwrap();
        let class = store1
            .create_class(&CreateClass {
                name: "N2".to_owned(),
                academic_year: "2026-27".to_owned(),
            })
            .unwrap();
        assert_eq!(class.name, "N2");
    }

    let store_a = Store::open_path(&db_path).unwrap();
    let v_before = store_a.data_version().unwrap();
    assert_eq!(store_a.list_classes(false).unwrap().len(), 1);
    assert_eq!(store_a.list_domain_tags().unwrap().len(), 6);

    // External commit from a second connection advances data_version on store_a.
    let mut store_b = Store::open_path(&db_path).unwrap();
    store_b.set_coverage_radar_target(5).unwrap();

    let v_after = store_a.data_version().unwrap();
    assert_ne!(v_before, v_after);
    assert_eq!(store_a.get_settings().unwrap().coverage_radar_target, 5);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn class_lifecycle_archiving_and_sole_active_resolution() {
    let mut store = Store::open_in_memory().unwrap();

    assert!(matches!(
        store.resolve_class_id(None),
        Err(CoreError::NoActiveClass)
    ));

    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    assert_eq!(store.resolve_class_id(None).unwrap(), n2.id);

    let k1 = store
        .create_class(&CreateClass {
            name: "K1".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    match store.resolve_class_id(None) {
        Err(CoreError::AmbiguousActiveClass(classes)) => {
            assert_eq!(classes.len(), 2);
        }
        other => panic!("expected AmbiguousActiveClass, got {other:?}"),
    }

    let k1_renamed = store
        .update_class(
            k1.id,
            &UpdateClass {
                name: "K1 Sunbeams".to_owned(),
                academic_year: "2026-27".to_owned(),
            },
        )
        .unwrap();
    assert_eq!(k1_renamed.name, "K1 Sunbeams");

    let k1_archived = store.set_class_archived(k1.id, true).unwrap();
    assert!(k1_archived.archived);
    assert_eq!(store.list_classes(false).unwrap().len(), 1);
    assert_eq!(store.list_classes(true).unwrap().len(), 2);
    assert_eq!(store.resolve_class_id(None).unwrap(), n2.id);
}

#[test]
fn student_short_name_is_case_insensitively_unique_per_class_and_supports_upsert() {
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
    assert!(leo.active);
    assert_eq!(leo.nickname.as_deref(), Some("Lulu"));
    assert_eq!(leo.pronouns, "he/him");

    // Same short_name (different case) in same class fails.
    let dup = store.create_student(&CreateStudent {
        class_id: n2.id,
        full_name: "Leonardo Cruz".to_owned(),
        short_name: "leo c.".to_owned(),
        nickname: None,
        pronouns: "he/him".to_owned(),
        avatar_color: "amber".to_owned(),
    });
    assert!(matches!(dup, Err(CoreError::DuplicateShortName { .. })));

    // Same short_name in a different class succeeds.
    let other_leo = store
        .create_student(&CreateStudent {
            class_id: k1.id,
            full_name: "Leo Park".to_owned(),
            short_name: "Leo C.".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "sage".to_owned(),
        })
        .unwrap();
    assert_eq!(other_leo.class_id, k1.id);

    // Update & deactivate preserve record.
    let updated = store
        .update_student(
            leo.id,
            &UpdateStudent {
                full_name: "Leo Chen".to_owned(),
                short_name: "Leo C.".to_owned(),
                nickname: None,
                pronouns: "they/them".to_owned(),
                avatar_color: "coral".to_owned(),
            },
        )
        .unwrap();
    assert_eq!(updated.pronouns, "they/them");
    assert_eq!(updated.nickname, None);

    store.set_student_active(leo.id, false).unwrap();
    assert_eq!(store.list_students(n2.id, false).unwrap().len(), 0);
    assert_eq!(store.list_students(n2.id, true).unwrap().len(), 1);

    // Bulk upsert updates existing by case-insensitive short_name and inserts new ones.
    let upserted = store
        .upsert_students(
            n2.id,
            &[
                UpsertStudent {
                    full_name: "Leo Chen".to_owned(),
                    short_name: "leo c.".to_owned(),
                    nickname: Some(Some("Leo".to_owned())),
                    pronouns: Some("he/him".to_owned()),
                    avatar_color: None,
                    active: Some(true),
                },
                UpsertStudent {
                    full_name: "Mia Lin".to_owned(),
                    short_name: "Mia".to_owned(),
                    nickname: None,
                    pronouns: Some("she/her".to_owned()),
                    avatar_color: Some("lavender".to_owned()),
                    active: None,
                },
            ],
        )
        .unwrap();
    assert_eq!(upserted.len(), 2);
    assert_eq!(upserted[0].id, leo.id);
    assert!(upserted[0].active);
    assert_eq!(upserted[0].nickname.as_deref(), Some("Leo"));
    assert_eq!(upserted[0].avatar_color, "coral"); // preserved when None
    assert_eq!(upserted[1].short_name, "Mia");
    assert_eq!(store.list_students(n2.id, false).unwrap().len(), 2);

    // Omitting nickname (None) preserves existing nickname; Some(None) clears it.
    let preserved = store
        .upsert_students(
            n2.id,
            &[UpsertStudent {
                full_name: "Leo Chen".to_owned(),
                short_name: "leo c.".to_owned(),
                nickname: None,
                pronouns: None,
                avatar_color: None,
                active: None,
            }],
        )
        .unwrap();
    assert_eq!(preserved[0].nickname.as_deref(), Some("Leo"));

    let cleared = store
        .upsert_students(
            n2.id,
            &[UpsertStudent {
                full_name: "Leo Chen".to_owned(),
                short_name: "leo c.".to_owned(),
                nickname: Some(None),
                pronouns: None,
                avatar_color: None,
                active: None,
            }],
        )
        .unwrap();
    assert_eq!(cleared[0].nickname, None);
}

#[test]
fn domain_tags_and_settings_crud() {
    let mut store = Store::open_in_memory().unwrap();

    let created = store.create_domain_tag("Music", "amber").unwrap();
    assert_eq!(created.name, "Music");

    assert!(matches!(
        store.create_domain_tag("music", "sky"),
        Err(CoreError::DuplicateDomainTag { .. })
    ));

    let renamed = store
        .update_domain_tag(created.id, "Music & Movement", "coral")
        .unwrap();
    assert_eq!(renamed.name, "Music & Movement");
    assert_eq!(renamed.color_token, "coral");

    let same = store.get_or_create_domain_tag("music & movement").unwrap();
    assert_eq!(same.id, renamed.id);

    store.delete_domain_tag(renamed.id).unwrap();
    assert!(matches!(
        store.get_domain_tag(renamed.id),
        Err(CoreError::NotFound { .. })
    ));

    let updated_settings = store.set_coverage_radar_target(4).unwrap();
    assert_eq!(updated_settings.coverage_radar_target, 4);
    assert!(matches!(
        store.set_coverage_radar_target(0),
        Err(CoreError::Validation(_))
    ));
}

#[test]
fn observations_crud_enforces_student_invariant_auto_creates_tags_and_filters() {
    use fieldnotes_core::{CreateObservation, ObservationFilter, UpdateObservation};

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
    let noah = store
        .create_student(&CreateStudent {
            class_id: k1.id,
            full_name: "Noah Wu".to_owned(),
            short_name: "Noah".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "sage".to_owned(),
        })
        .unwrap();

    // Zero-student observation must be rejected.
    let zero_students = store.create_observation(&CreateObservation {
        class_id: n2.id,
        raw_text: "Built a tall block tower".to_owned(),
        student_ids: vec![],
        is_quote: false,
        is_milestone: false,
        starred: false,
        context_text: None,
        observed_at: Some("2026-04-10T09:00:00Z".to_owned()),
        tags: vec![],
    });
    assert!(matches!(zero_students, Err(CoreError::Validation(_))));

    // Student from another class must be rejected.
    let wrong_class = store.create_observation(&CreateObservation {
        class_id: n2.id,
        raw_text: "Wrong class student".to_owned(),
        student_ids: vec![noah.id],
        is_quote: false,
        is_milestone: false,
        starred: false,
        context_text: None,
        observed_at: Some("2026-04-10T09:00:00Z".to_owned()),
        tags: vec![],
    });
    assert!(matches!(wrong_class, Err(CoreError::Validation(_))));

    // Multi-student observation with auto-created tag + existing tag (case-insensitive).
    let shared = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Built a bridge together and took turns placing arches.".to_owned(),
            student_ids: vec![leo.id, mia.id, leo.id], // duplicates deduplicated
            is_quote: false,
            is_milestone: true,
            starred: false,
            context_text: Some("Block Corner".to_owned()),
            observed_at: Some("2026-04-12T10:15:00Z".to_owned()),
            tags: vec!["social".to_owned(), "Block Play".to_owned()],
        })
        .unwrap();
    assert_eq!(shared.students.len(), 2);
    assert!(shared.is_milestone);
    assert!(!shared.starred);
    assert!(!shared.is_quote);
    assert_eq!(shared.context_text.as_deref(), Some("Block Corner"));
    let tag_names: Vec<&str> = shared.domain_tags.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(tag_names, vec!["Block Play", "Social"]);

    // Starred toggles independently of Milestone.
    let starred = store.set_observation_starred(shared.id, true).unwrap();
    assert!(starred.starred);
    assert!(starred.is_milestone);
    let unstarred = store.set_observation_starred(shared.id, false).unwrap();
    assert!(!unstarred.starred);
    assert!(unstarred.is_milestone);

    // Quote observation in March (different month) + another in April.
    let quote_obs = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "\"Look, the snail is carrying its house!\"".to_owned(),
            student_ids: vec![mia.id],
            is_quote: true,
            is_milestone: false,
            starred: true,
            context_text: Some("Garden walk".to_owned()),
            observed_at: Some("2026-03-28T08:30:00Z".to_owned()),
            tags: vec!["Inquiry".to_owned()],
        })
        .unwrap();
    assert!(quote_obs.is_quote);
    assert!(quote_obs.starred);
    assert!(!quote_obs.is_milestone);

    let april_only = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Zipped his own jacket before outdoor play.".to_owned(),
            student_ids: vec![leo.id],
            is_quote: false,
            is_milestone: true,
            starred: true,
            context_text: None,
            observed_at: Some("2026-04-15T14:00:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();

    // Filter by month (April 2026) -> newest first: april_only, shared.
    let april_list = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            month: Some(YearMonth::new(2026, 4).unwrap()),
            ..Default::default()
        })
        .unwrap();
    let april_ids: Vec<_> = april_list.iter().map(|o| o.id).collect();
    assert_eq!(april_ids, vec![april_only.id, shared.id]);

    // Filter by student_id (Mia) across all months -> shared, quote_obs.
    let mia_list = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(mia.id),
            ..Default::default()
        })
        .unwrap();
    let mia_ids: Vec<_> = mia_list.iter().map(|o| o.id).collect();
    assert_eq!(mia_ids, vec![shared.id, quote_obs.id]);

    // Filter by starred_only + since/until.
    let starred_april = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            since: Some("2026-04-01T00:00:00Z".to_owned()),
            until: Some("2026-04-30T23:59:59Z".to_owned()),
            starred_only: true,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(starred_april.len(), 1);
    assert_eq!(starred_april[0].id, april_only.id);

    // Update observation: rejects 0 students, updates fields & auto-creates tag.
    let bad_update = store.update_observation(
        shared.id,
        &UpdateObservation {
            raw_text: "Updated".to_owned(),
            student_ids: vec![],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: None,
            tags: vec![],
        },
    );
    assert!(matches!(bad_update, Err(CoreError::Validation(_))));

    let updated = store
        .update_observation(
            shared.id,
            &UpdateObservation {
                raw_text: "Built a long bridge together.".to_owned(),
                student_ids: vec![mia.id],
                is_quote: true,
                is_milestone: false,
                starred: true,
                context_text: Some("Rug area".to_owned()),
                observed_at: Some("2026-04-13T11:00:00Z".to_owned()),
                tags: vec!["Collaboration".to_owned()],
            },
        )
        .unwrap();
    assert_eq!(updated.raw_text, "Built a long bridge together.");
    assert_eq!(updated.students.len(), 1);
    assert_eq!(updated.students[0].id, mia.id);
    assert!(updated.is_quote);
    assert!(!updated.is_milestone);
    assert!(updated.starred);
    assert_eq!(updated.domain_tags.len(), 1);
    assert_eq!(updated.domain_tags[0].name, "Collaboration");

    // Delete observation.
    store.delete_observation(shared.id).unwrap();
    assert!(matches!(
        store.get_observation(shared.id),
        Err(CoreError::NotFound { .. })
    ));
    // Students and Domain Tags remain intact.
    assert_eq!(store.list_students(n2.id, false).unwrap().len(), 2);
}

#[test]
fn quick_capture_parser_resolves_mentions_tags_and_clean_prose() {
    use fieldnotes_core::{
        CaptureTrigger, active_capture_trigger, apply_student_completion, apply_tag_completion,
        parse_quick_capture,
    };

    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();
    let leo_c = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Leo Chen".to_owned(),
            short_name: "Leo C.".to_owned(),
            nickname: Some("Lulu".to_owned()),
            pronouns: "he/him".to_owned(),
            avatar_color: "sky".to_owned(),
        })
        .unwrap();
    let leo_m = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Leo Martin".to_owned(),
            short_name: "Leo M.".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "amber".to_owned(),
        })
        .unwrap();
    let mia = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Mia Lin".to_owned(),
            short_name: "Mia".to_owned(),
            nickname: Some("Mimi".to_owned()),
            pronouns: "she/her".to_owned(),
            avatar_color: "lavender".to_owned(),
        })
        .unwrap();
    let students = vec![leo_c.clone(), leo_m.clone(), mia.clone()];

    // Leading multi-student mentions with connector & punctuation + #tags stripped.
    let parsed = parse_quick_capture(
        "@Mia & @\"Leo C.\": built a bridge together #Social #\"Block Play\"",
        &students,
    );
    assert_eq!(parsed.student_ids, vec![mia.id, leo_c.id]);
    assert_eq!(parsed.tag_names, vec!["Social", "Block Play"]);
    assert_eq!(parsed.clean_text, "built a bridge together");

    // Unquoted multi-word/punctuated short_name + case-insensitive nickname mid-sentence.
    let mid = parse_quick_capture(
        "@Leo C. shared his blocks with @mimi during free play #Social #social",
        &students,
    );
    assert_eq!(mid.student_ids, vec![leo_c.id, mia.id]);
    assert_eq!(mid.tag_names, vec!["Social"]);
    assert_eq!(
        mid.clean_text,
        "shared his blocks with Mia during free play"
    );

    // Mid-sentence nickname replaced with plain short_name; email not treated as mention.
    let nick_mid = parse_quick_capture(
        "She helped @lulu zip his coat (note: mom@example.com) #Self-Help",
        &students,
    );
    assert_eq!(nick_mid.student_ids, vec![leo_c.id]);
    assert_eq!(nick_mid.tag_names, vec!["Self-Help"]);
    assert_eq!(
        nick_mid.clean_text,
        "She helped Leo C. zip his coat (note: mom@example.com)"
    );

    // Unambiguous prefix matches Mia; ambiguous prefix @Le stays literal.
    let prefix_ok = parse_quick_capture("@Mi counted to twenty #Numeracy", &students);
    assert_eq!(prefix_ok.student_ids, vec![mia.id]);
    assert_eq!(prefix_ok.clean_text, "counted to twenty");

    let prefix_ambig = parse_quick_capture("@Le painted a rainbow", &students);
    assert!(prefix_ambig.student_ids.is_empty());
    assert_eq!(prefix_ambig.clean_text, "@Le painted a rainbow");

    // Zero students with tag -> clean text preserved, empty student_ids.
    let zero = parse_quick_capture("Found a caterpillar in the garden #Inquiry", &students);
    assert!(zero.student_ids.is_empty());
    assert_eq!(zero.tag_names, vec!["Inquiry"]);
    assert_eq!(zero.clean_text, "Found a caterpillar in the garden");

    // Autocomplete trigger and completion helpers.
    assert_eq!(
        active_capture_trigger("Built with @le"),
        Some(CaptureTrigger::Student("le".to_owned()))
    );
    assert_eq!(
        active_capture_trigger("Built with #se"),
        Some(CaptureTrigger::Tag("se".to_owned()))
    );
    assert_eq!(active_capture_trigger("mom@example.com"), None);
    assert_eq!(
        apply_student_completion("Built with @le", &leo_c),
        "Built with @\"Leo C.\" "
    );
    assert_eq!(
        apply_student_completion("Built with @m", &mia),
        "Built with @Mia "
    );
    assert_eq!(
        apply_tag_completion("Built tower #bl", "Block Play"),
        "Built tower #\"Block Play\" "
    );
    assert_eq!(
        apply_tag_completion("Built tower #se", "Self-Help"),
        "Built tower #Self-Help "
    );
}

#[test]
fn coverage_radar_counts_classifies_sorts_lowest_first_and_excludes_inactive_students() {
    use fieldnotes_core::{CoverageStatus, CreateObservation};

    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026-27".to_owned(),
        })
        .unwrap();

    let zoe = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Zoe Park".to_owned(),
            short_name: "Zoe".to_owned(),
            nickname: None,
            pronouns: "she/her".to_owned(),
            avatar_color: "coral".to_owned(),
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
    let leo = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Leo Chen".to_owned(),
            short_name: "Leo".to_owned(),
            nickname: None,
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
    let departed = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Ben Tan".to_owned(),
            short_name: "Ben".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "amber".to_owned(),
        })
        .unwrap();

    // April observations:
    // - Amy: 0
    // - Zoe: 0 (ties with Amy -> Amy before Zoe alphabetically)
    // - Leo: 2 (one shared with Mia, one solo) -> Low against target 3
    // - Mia: 3 (shared with Leo + 2 solo) -> Good against target 3
    // - Ben: 1, then deactivated -> excluded from Coverage Radar
    store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Built a bridge together.".to_owned(),
            student_ids: vec![leo.id, mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-05T09:00:00Z".to_owned()),
            tags: vec!["Social".to_owned()],
        })
        .unwrap();
    store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Counted blocks to 15.".to_owned(),
            student_ids: vec![leo.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-10T09:00:00Z".to_owned()),
            tags: vec!["Numeracy".to_owned()],
        })
        .unwrap();
    for day in [11, 12] {
        store
            .create_observation(&CreateObservation {
                class_id: n2.id,
                raw_text: format!("Mia observation {day}"),
                student_ids: vec![mia.id],
                is_quote: false,
                is_milestone: false,
                starred: false,
                context_text: None,
                observed_at: Some(format!("2026-04-{day:02}T09:00:00Z")),
                tags: vec![],
            })
            .unwrap();
    }
    store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Ben packed his bag.".to_owned(),
            student_ids: vec![departed.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-02T09:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();
    store.set_student_active(departed.id, false).unwrap();

    // March observation for Amy should NOT count toward April.
    store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "March note for Amy.".to_owned(),
            student_ids: vec![amy.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-03-28T09:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();

    let april = YearMonth::new(2026, 4).unwrap();
    let radar = store.list_coverage_radar(n2.id, april).unwrap();
    let summary: Vec<(&str, u32, u32, CoverageStatus)> = radar
        .iter()
        .map(|e| {
            (
                e.student.short_name.as_str(),
                e.observation_count,
                e.target,
                e.status,
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            ("Amy", 0, 3, CoverageStatus::Zero),
            ("Zoe", 0, 3, CoverageStatus::Zero),
            ("Leo", 2, 3, CoverageStatus::Low),
            ("Mia", 3, 3, CoverageStatus::Good),
        ]
    );

    // Lowering the configurable target to 2 promotes Leo (2 notes) from Low to Good.
    store.set_coverage_radar_target(2).unwrap();
    let radar_target_2 = store.list_coverage_radar(n2.id, april).unwrap();
    let leo_entry = radar_target_2
        .iter()
        .find(|e| e.student.id == leo.id)
        .unwrap();
    assert_eq!(leo_entry.target, 2);
    assert_eq!(leo_entry.status, CoverageStatus::Good);
    assert_eq!(zoe.id, radar_target_2[1].student.id);
}

#[test]
fn combined_sidebar_tag_filters_and_full_class_cross_month_search() {
    use fieldnotes_core::{CreateObservation, ObservationFilter};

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
    let other_student = store
        .create_student(&CreateStudent {
            class_id: k1.id,
            full_name: "Noah Kim".to_owned(),
            short_name: "Noah".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "sage".to_owned(),
        })
        .unwrap();

    // Observations across Feb, Mar, Apr in N2
    let feb_obs = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Zipped her jacket 100% independently.".to_owned(),
            student_ids: vec![mia.id],
            is_quote: false,
            is_milestone: true,
            starred: true,
            context_text: Some("Cubby Hallway".to_owned()),
            observed_at: Some("2026-02-14T08:30:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();
    let mar_obs = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Built a suspension bridge with blocks.".to_owned(),
            student_ids: vec![leo.id, mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: Some("Block Corner".to_owned()),
            observed_at: Some("2026-03-20T10:00:00Z".to_owned()),
            tags: vec!["Social".to_owned(), "Inquiry".to_owned()],
        })
        .unwrap();
    let apr_obs = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "\"Look, a ladybug on the fern!\"".to_owned(),
            student_ids: vec![leo.id],
            is_quote: true,
            is_milestone: false,
            starred: true,
            context_text: Some("Garden Walk".to_owned()),
            observed_at: Some("2026-04-08T09:15:00Z".to_owned()),
            tags: vec!["Inquiry".to_owned(), "Language".to_owned()],
        })
        .unwrap();
    // Observation in another Class that shares keywords — must never appear in N2 search.
    store
        .create_observation(&CreateObservation {
            class_id: k1.id,
            raw_text: "Found a ladybug on the bridge.".to_owned(),
            student_ids: vec![other_student.id],
            is_quote: false,
            is_milestone: false,
            starred: true,
            context_text: Some("Garden Walk".to_owned()),
            observed_at: Some("2026-04-09T09:15:00Z".to_owned()),
            tags: vec!["Inquiry".to_owned()],
        })
        .unwrap();

    let tags = store.list_domain_tags().unwrap();
    let inquiry_id = tags.iter().find(|t| t.name == "Inquiry").unwrap().id;
    let language_id = tags.iter().find(|t| t.name == "Language").unwrap().id;
    let social_id = tags.iter().find(|t| t.name == "Social").unwrap().id;

    // Combined filter: Starred + Inquiry tag across N2 -> only apr_obs.
    let starred_inquiry = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            starred_only: true,
            domain_tag_ids: vec![inquiry_id],
            ..Default::default()
        })
        .unwrap();
    assert_eq!(starred_inquiry.len(), 1);
    assert_eq!(starred_inquiry[0].id, apr_obs.id);

    // Combined filter: multiple tags (Inquiry + Social) -> only mar_obs.
    let multi_tag = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            domain_tag_ids: vec![inquiry_id, social_id],
            ..Default::default()
        })
        .unwrap();
    assert_eq!(multi_tag.len(), 1);
    assert_eq!(multi_tag[0].id, mar_obs.id);

    // Combined filter: Student + Starred + Tag -> apr_obs; wrong tag -> empty.
    let leo_starred_lang = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(leo.id),
            starred_only: true,
            domain_tag_ids: vec![language_id],
            ..Default::default()
        })
        .unwrap();
    assert_eq!(leo_starred_lang.len(), 1);
    assert_eq!(leo_starred_lang[0].id, apr_obs.id);

    // Full-Class cross-month search:
    // 1. Matches raw_text across months, excludes other Class.
    let by_text = store.search_observations(n2.id, "ladybug").unwrap();
    assert_eq!(by_text.len(), 1);
    assert_eq!(by_text[0].id, apr_obs.id);

    // 2. Matches context_text.
    let by_context = store.search_observations(n2.id, "cubby").unwrap();
    assert_eq!(by_context.len(), 1);
    assert_eq!(by_context[0].id, feb_obs.id);

    // 3. Matches Student nickname across months, ordered newest first.
    let by_nickname = store.search_observations(n2.id, "lulu").unwrap();
    let nick_ids: Vec<_> = by_nickname.iter().map(|o| o.id).collect();
    assert_eq!(nick_ids, vec![apr_obs.id, mar_obs.id]);

    // 4. Matches Domain Tag (including with leading '#').
    let by_tag = store.search_observations(n2.id, "#self-help").unwrap();
    assert_eq!(by_tag.len(), 1);
    assert_eq!(by_tag[0].id, feb_obs.id);

    // 5. Multi-term query combining Student nickname + raw_text.
    let multi_term = store.search_observations(n2.id, "Lulu bridge").unwrap();
    assert_eq!(multi_term.len(), 1);
    assert_eq!(multi_term[0].id, mar_obs.id);

    // 6. LIKE wildcard characters ('%') are matched literally, not as wildcards.
    let by_percent = store.search_observations(n2.id, "100%").unwrap();
    assert_eq!(by_percent.len(), 1);
    assert_eq!(by_percent[0].id, feb_obs.id);

    let no_wildcard_leak = store.search_observations(n2.id, "%%%").unwrap();
    assert!(no_wildcard_leak.is_empty());
}

#[test]
fn inbox_item_capture_listing_resolution_and_atomic_multi_observation_triage() {
    use fieldnotes_core::{CreateInboxItem, CreateObservation, InboxItemSource, ObservationFilter};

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

    // Empty raw_text is rejected.
    assert!(matches!(
        store.create_inbox_item(&CreateInboxItem {
            class_id: n2.id,
            raw_text: "   ".to_owned(),
            source: InboxItemSource::QuickCapture,
            captured_at: None,
        }),
        Err(CoreError::Validation(_))
    ));

    let quick = store
        .create_inbox_item(&CreateInboxItem {
            class_id: n2.id,
            raw_text: "Found a caterpillar on the slide!".to_owned(),
            source: InboxItemSource::QuickCapture,
            captured_at: Some("2026-04-10T09:00:00Z".to_owned()),
        })
        .unwrap();
    assert_eq!(quick.source, InboxItemSource::QuickCapture);
    assert_eq!(quick.resolved_at, None);

    let dump = store
        .create_inbox_item(&CreateInboxItem {
            class_id: n2.id,
            raw_text: "Mia zipped her jacket alone. Leo said 'Look, the worm is dancing!'"
                .to_owned(),
            source: InboxItemSource::ManualPaste,
            captured_at: Some("2026-04-10T10:30:00Z".to_owned()),
        })
        .unwrap();
    assert_eq!(dump.source, InboxItemSource::ManualPaste);

    let mcp_item = store
        .create_inbox_item(&CreateInboxItem {
            class_id: n2.id,
            raw_text: "Voice transcript from garden walk".to_owned(),
            source: InboxItemSource::Mcp,
            captured_at: Some("2026-04-10T11:00:00Z".to_owned()),
        })
        .unwrap();
    assert_eq!(mcp_item.source, InboxItemSource::Mcp);

    // Inbox Items never pollute the Daily Log observations feed.
    let obs_before = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            ..Default::default()
        })
        .unwrap();
    assert!(obs_before.is_empty());

    // Active listing returns newest first and count matches.
    let active = store.list_inbox_items(n2.id, false).unwrap();
    assert_eq!(active.len(), 3);
    assert_eq!(active[0].id, mcp_item.id);
    assert_eq!(active[1].id, dump.id);
    assert_eq!(active[2].id, quick.id);
    assert_eq!(store.count_unresolved_inbox_items(n2.id).unwrap(), 3);

    // Dismissing/resolving quick item hides it from unresolved list but keeps it when include_resolved=true.
    let resolved_quick = store.resolve_inbox_item(quick.id).unwrap();
    assert!(resolved_quick.resolved_at.is_some());
    assert_eq!(store.count_unresolved_inbox_items(n2.id).unwrap(), 2);
    assert_eq!(store.list_inbox_items(n2.id, false).unwrap().len(), 2);
    assert_eq!(store.list_inbox_items(n2.id, true).unwrap().len(), 3);

    // Atomic rollback: if the second split observation is invalid (0 students),
    // zero observations are created and the inbox item stays unresolved.
    let bad_triage = store.triage_inbox_item(
        dump.id,
        &[
            CreateObservation {
                class_id: n2.id,
                raw_text: "Zipped her jacket alone.".to_owned(),
                student_ids: vec![mia.id],
                is_quote: false,
                is_milestone: true,
                starred: false,
                context_text: Some("Cubbies".to_owned()),
                observed_at: Some("2026-04-10T10:30:00Z".to_owned()),
                tags: vec!["Self-Help".to_owned()],
            },
            CreateObservation {
                class_id: n2.id,
                raw_text: "Missing student!".to_owned(),
                student_ids: vec![],
                is_quote: false,
                is_milestone: false,
                starred: false,
                context_text: None,
                observed_at: None,
                tags: vec![],
            },
        ],
    );
    assert!(matches!(bad_triage, Err(CoreError::Validation(_))));
    assert!(
        store
            .list_observations(&ObservationFilter {
                class_id: n2.id,
                ..Default::default()
            })
            .unwrap()
            .is_empty()
    );
    assert!(store.get_inbox_item(dump.id).unwrap().resolved_at.is_none());

    // Valid multi-observation triage creates both observations and resolves the inbox item atomically.
    let (triaged_item, created_obs) = store
        .triage_inbox_item(
            dump.id,
            &[
                CreateObservation {
                    class_id: n2.id,
                    raw_text: "Zipped her jacket alone.".to_owned(),
                    student_ids: vec![mia.id],
                    is_quote: false,
                    is_milestone: true,
                    starred: false,
                    context_text: Some("Cubbies".to_owned()),
                    observed_at: Some("2026-04-10T10:30:00Z".to_owned()),
                    tags: vec!["Self-Help".to_owned()],
                },
                CreateObservation {
                    class_id: n2.id,
                    raw_text: "\"Look, the worm is dancing!\"".to_owned(),
                    student_ids: vec![leo.id],
                    is_quote: true,
                    is_milestone: false,
                    starred: true,
                    context_text: Some("Garden".to_owned()),
                    observed_at: Some("2026-04-10T10:35:00Z".to_owned()),
                    tags: vec!["Inquiry".to_owned(), "Nature Walk".to_owned()],
                },
            ],
        )
        .unwrap();
    assert!(triaged_item.resolved_at.is_some());
    assert_eq!(created_obs.len(), 2);
    assert_eq!(created_obs[0].students[0].id, mia.id);
    assert!(created_obs[0].is_milestone);
    assert_eq!(created_obs[1].students[0].id, leo.id);
    assert!(created_obs[1].is_quote);
    assert!(created_obs[1].starred);
    assert_eq!(created_obs[1].domain_tags.len(), 2);
    assert_eq!(store.count_unresolved_inbox_items(n2.id).unwrap(), 1);

    // Triaging an already-resolved inbox item is rejected.
    assert!(matches!(
        store.triage_inbox_item(
            dump.id,
            &[CreateObservation {
                class_id: n2.id,
                raw_text: "Duplicate triage".to_owned(),
                student_ids: vec![mia.id],
                is_quote: false,
                is_milestone: false,
                starred: false,
                context_text: None,
                observed_at: None,
                tags: vec![],
            }]
        ),
        Err(CoreError::Validation(_))
    ));
}

#[test]
fn monthly_reports_isolate_used_per_student_and_enforce_overwrite_guards() {
    use fieldnotes_core::{CreateObservation, ReportStatus, SaveReportDraft};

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
            nickname: None,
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

    let shared_obs = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Built a block bridge together.".to_owned(),
            student_ids: vec![lucas.id, mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: Some("Block Corner".to_owned()),
            observed_at: Some("2026-04-12T09:00:00Z".to_owned()),
            tags: vec!["Social".to_owned()],
        })
        .unwrap();

    let march = YearMonth::new(2026, 3).unwrap();
    let april = YearMonth::new(2026, 4).unwrap();

    // No report exists initially.
    assert!(store.get_report(lucas.id, april).unwrap().is_none());
    assert!(
        store
            .get_previous_report(lucas.id, april)
            .unwrap()
            .is_none()
    );

    // MCP save_report_draft creates a draft (never Done) and marks shared_obs used for Lucas only.
    let lucas_draft = store
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: april,
            draft_text: "Lucas collaborated warmly in the block corner.".to_owned(),
            used_observation_ids: vec![shared_obs.id],
            force: false,
        })
        .unwrap();
    assert_eq!(lucas_draft.status, ReportStatus::Draft);
    assert!(!lucas_draft.teacher_edited);
    assert_eq!(lucas_draft.used_observation_ids, vec![shared_obs.id]);

    // Unedited MCP draft can be overwritten without force.
    let lucas_redraft = store
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: april,
            draft_text: "Lucas showed strong teamwork building a block bridge.".to_owned(),
            used_observation_ids: vec![shared_obs.id],
            force: false,
        })
        .unwrap();
    assert_eq!(lucas_redraft.id, lucas_draft.id);
    assert_eq!(
        lucas_redraft.draft_text,
        "Lucas showed strong teamwork building a block bridge."
    );

    // Mia's report has not used shared_obs even though Lucas did.
    let mia_report = store.get_report(mia.id, april).unwrap();
    assert!(mia_report.is_none());

    // Teacher edits Lucas's draft -> teacher_edited = true.
    let teacher_edit = store
        .save_teacher_report_draft(
            lucas.id,
            april,
            "Lucas enthusiastically collaborated with Mia on a tall block bridge.",
        )
        .unwrap();
    assert_eq!(teacher_edit.status, ReportStatus::Draft);
    assert!(teacher_edit.teacher_edited);

    // MCP save_report_draft without force is rejected on teacher_edited draft.
    let conflict = store.save_report_draft(&SaveReportDraft {
        student_id: lucas.id,
        month: april,
        draft_text: "Overwrite attempt".to_owned(),
        used_observation_ids: vec![],
        force: false,
    });
    assert!(matches!(
        conflict,
        Err(CoreError::ReportOverwriteConflict {
            status: ReportStatus::Draft,
            teacher_edited: true,
            ..
        })
    ));

    // With force: true, MCP save_report_draft succeeds and resets teacher_edited = false.
    let forced = store
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: april,
            draft_text: "Forced MCP draft.".to_owned(),
            used_observation_ids: vec![shared_obs.id],
            force: true,
        })
        .unwrap();
    assert_eq!(forced.status, ReportStatus::Draft);
    assert!(!forced.teacher_edited);
    assert_eq!(forced.draft_text, "Forced MCP draft.");

    // Only explicit teacher action marks a report Done.
    let done_report = store
        .set_report_status(lucas.id, april, ReportStatus::Done)
        .unwrap();
    assert_eq!(done_report.status, ReportStatus::Done);

    // MCP save_report_draft without force is rejected on Done report.
    let done_conflict = store.save_report_draft(&SaveReportDraft {
        student_id: lucas.id,
        month: april,
        draft_text: "Should fail on Done".to_owned(),
        used_observation_ids: vec![],
        force: false,
    });
    assert!(matches!(
        done_conflict,
        Err(CoreError::ReportOverwriteConflict {
            status: ReportStatus::Done,
            ..
        })
    ));

    // With force: true, MCP save_report_draft overwrites Done back to Draft (never sets Done).
    let forced_over_done = store
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: april,
            draft_text: "Forced over done.".to_owned(),
            used_observation_ids: vec![shared_obs.id],
            force: true,
        })
        .unwrap();
    assert_eq!(forced_over_done.status, ReportStatus::Draft);

    // Explicit teacher reopen and toggle_observation_used work per student.
    let mia_toggled = store
        .toggle_observation_used(mia.id, april, shared_obs.id, true)
        .unwrap();
    assert_eq!(mia_toggled.used_observation_ids, vec![shared_obs.id]);
    let mia_untoggled = store
        .toggle_observation_used(mia.id, april, shared_obs.id, false)
        .unwrap();
    assert!(mia_untoggled.used_observation_ids.is_empty());
    // Lucas still has shared_obs marked used!
    assert_eq!(
        store
            .get_report(lucas.id, april)
            .unwrap()
            .unwrap()
            .used_observation_ids,
        vec![shared_obs.id]
    );

    // Previous report lookup returns March when querying April.
    store
        .save_teacher_report_draft(lucas.id, march, "March summary for Lucas.")
        .unwrap();
    store
        .set_report_status(lucas.id, march, ReportStatus::Done)
        .unwrap();
    let prev = store.get_previous_report(lucas.id, april).unwrap().unwrap();
    assert_eq!(prev.month, march);
    assert_eq!(prev.status, ReportStatus::Done);
    assert_eq!(prev.draft_text, "March summary for Lucas.");
}

#[test]
fn late_month_rollover_used_filtering_annotations_and_students_with_coverage() {
    use fieldnotes_core::{
        CoverageStatus, CreateObservation, ObservationFilter, ReportStatus, SaveReportDraft,
    };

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
            nickname: None,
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

    // Early March observation (outside tail window)
    let early_march = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Early March painting.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-03-08T10:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();

    // Late March observation used in Lucas's March report, NOT used in Mia's March report
    let late_march_shared = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Shared late March garden discovery.".to_owned(),
            student_ids: vec![lucas.id, mia.id],
            is_quote: true,
            is_milestone: false,
            starred: false,
            context_text: Some("Garden".to_owned()),
            observed_at: Some("2026-03-29T10:00:00Z".to_owned()),
            tags: vec!["Inquiry".to_owned()],
        })
        .unwrap();

    // Late March observation unused by Lucas
    let late_march_unused = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Late March shoe tying breakthrough.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: true,
            starred: true,
            context_text: None,
            observed_at: Some("2026-03-30T14:00:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();

    // April shared observation
    let april_shared = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "April block tower teamwork.".to_owned(),
            student_ids: vec![lucas.id, mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-06T11:00:00Z".to_owned()),
            tags: vec!["Social".to_owned()],
        })
        .unwrap();

    // Lucas's March report used early_march and late_march_shared, then marked Done.
    store
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: march,
            draft_text: "March report.".to_owned(),
            used_observation_ids: vec![early_march.id, late_march_shared.id],
            force: false,
        })
        .unwrap();
    store
        .set_report_status(lucas.id, march, ReportStatus::Done)
        .unwrap();

    // Query April for Lucas with include_prior_unused = true:
    // Should include april_shared AND late_march_unused, but NOT early_march or late_march_shared.
    let lucas_april = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(lucas.id),
            month: Some(april),
            include_prior_unused: true,
            include_used: true,
            ..Default::default()
        })
        .unwrap();
    let lucas_ids: Vec<_> = lucas_april.iter().map(|o| o.id).collect();
    assert_eq!(lucas_ids, vec![april_shared.id, late_march_unused.id]);
    assert!(lucas_april.iter().all(|o| !o.used_in_report));

    // Query April for Mia with include_prior_unused = true:
    // late_march_shared WAS NOT used in Mia's March report, so it rolls over for Mia!
    let mia_april = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(mia.id),
            month: Some(april),
            include_prior_unused: true,
            include_used: true,
            ..Default::default()
        })
        .unwrap();
    let mia_ids: Vec<_> = mia_april.iter().map(|o| o.id).collect();
    assert_eq!(mia_ids, vec![april_shared.id, late_march_shared.id]);

    // Attach late_march_unused and april_shared to Lucas's April report.
    store
        .save_report_draft(&SaveReportDraft {
            student_id: lucas.id,
            month: april,
            draft_text: "April report with late-March rollover.".to_owned(),
            used_observation_ids: vec![april_shared.id, late_march_unused.id],
            force: false,
        })
        .unwrap();

    // Per-Student used_in_report annotation: true for Lucas, false for Mia on april_shared.
    let lucas_with_used = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(lucas.id),
            month: Some(april),
            include_prior_unused: true,
            include_used: true,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(lucas_with_used.len(), 2);
    assert!(lucas_with_used.iter().all(|o| o.used_in_report));

    let lucas_unused_only = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(lucas.id),
            month: Some(april),
            include_prior_unused: true,
            include_used: false,
            ..Default::default()
        })
        .unwrap();
    assert!(lucas_unused_only.is_empty());

    let mia_unused_only = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(mia.id),
            month: Some(april),
            include_prior_unused: true,
            include_used: false,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(mia_unused_only.len(), 2);
    assert!(mia_unused_only.iter().all(|o| !o.used_in_report));

    // list_students_with_coverage combines Coverage Radar + Report status.
    let coverage = store.list_students_with_coverage(n2.id, april).unwrap();
    assert_eq!(coverage.len(), 2);
    let lucas_cov = coverage.iter().find(|c| c.student.id == lucas.id).unwrap();
    let mia_cov = coverage.iter().find(|c| c.student.id == mia.id).unwrap();
    assert_eq!(lucas_cov.observation_count, 1);
    assert_eq!(lucas_cov.coverage_status, CoverageStatus::Low);
    assert_eq!(lucas_cov.report_status, ReportStatus::Draft);
    assert!(!lucas_cov.teacher_edited);
    assert_eq!(mia_cov.observation_count, 1);
    assert_eq!(mia_cov.coverage_status, CoverageStatus::Low);
    assert_eq!(mia_cov.report_status, ReportStatus::Todo);
    assert!(mia_cov.report_id.is_none());
}

use fieldnotes_core::{
    CollationGroupType, CoverageStatus, CreateObservation, GroupObservations, ObservationFilter,
};

#[test]
fn collation_groups_enforce_per_student_isolation_and_at_most_one_group() {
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
    let mia = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Mia Lin".to_owned(),
            short_name: "Mia".to_owned(),
            nickname: None,
            pronouns: "she/her".to_owned(),
            avatar_color: "sage".to_owned(),
        })
        .unwrap();

    let april = YearMonth::new(2026, 4).unwrap();
    let obs_shared = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas and Mia built a tall block bridge together.".to_owned(),
            student_ids: vec![lucas.id, mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: Some("Block Corner".to_owned()),
            observed_at: Some("2026-04-04T09:00:00Z".to_owned()),
            tags: vec!["Social".to_owned()],
        })
        .unwrap();
    let obs_lucas_2 = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas invited two friends to add ramps to the block bridge.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: true,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-12T10:30:00Z".to_owned()),
            tags: vec!["Social".to_owned()],
        })
        .unwrap();
    let obs_lucas_dup = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas built a block bridge with Mia.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-04T09:05:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();
    let obs_mia_only = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Mia painted a rainbow independently.".to_owned(),
            student_ids: vec![mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-08T11:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();

    // Reject empty observation_ids or observations not linked to the student.
    assert!(matches!(
        store.group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![],
            summary_text: Some("Empty".to_owned()),
            force: false,
        }),
        Err(CoreError::Validation(_))
    ));
    assert!(matches!(
        store.group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![obs_mia_only.id],
            summary_text: None,
            force: false,
        }),
        Err(CoreError::Validation(_))
    ));

    // Create a Progression for Lucas with chronological ordering (even when passed out of order).
    let prog = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![obs_lucas_2.id, obs_shared.id],
            summary_text: Some("Growing collaborative leadership in block play.".to_owned()),
            force: false,
        })
        .unwrap();
    assert_eq!(prog.student_id, lucas.id);
    assert_eq!(prog.month, april);
    assert_eq!(prog.group_type, CollationGroupType::Progression);
    assert_eq!(
        prog.summary_text.as_deref(),
        Some("Growing collaborative leadership in block play.")
    );
    assert!(!prog.teacher_edited);
    assert_eq!(prog.observation_ids, vec![obs_shared.id, obs_lucas_2.id]);

    // Create a Duplicate Cluster for Lucas.
    let dup = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::DuplicateCluster,
            observation_ids: vec![obs_lucas_dup.id],
            summary_text: None,
            force: false,
        })
        .unwrap();
    assert_eq!(dup.group_type, CollationGroupType::DuplicateCluster);
    assert_eq!(dup.observation_ids, vec![obs_lucas_dup.id]);

    // Multi-Student isolation: Mia has zero groups even though obs_shared is grouped for Lucas.
    assert!(
        store
            .list_collation_groups(mia.id, april)
            .unwrap()
            .is_empty()
    );

    // Mia can independently group obs_shared into her own Progression without affecting Lucas.
    let mia_prog = store
        .group_observations(&GroupObservations {
            student_id: mia.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![obs_shared.id, obs_mia_only.id],
            summary_text: Some("Expressive collaboration and art.".to_owned()),
            force: false,
        })
        .unwrap();
    assert_eq!(
        mia_prog.observation_ids,
        vec![obs_shared.id, obs_mia_only.id]
    );
    assert_eq!(
        store.list_collation_groups(lucas.id, april).unwrap().len(),
        2
    );

    // At-most-one-group enforcement: re-collating unlocked MCP group for Lucas cleanly replaces
    // the old group rather than creating duplicate memberships.
    let replaced = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![obs_shared.id, obs_lucas_2.id],
            summary_text: Some("Refined block-play progression summary.".to_owned()),
            force: false,
        })
        .unwrap();
    assert_ne!(replaced.id, prog.id);
    assert_eq!(
        replaced.summary_text.as_deref(),
        Some("Refined block-play progression summary.")
    );
    let lucas_groups = store.list_collation_groups(lucas.id, april).unwrap();
    assert_eq!(lucas_groups.len(), 2);
    assert!(lucas_groups.iter().all(|g| g.id != prog.id));
    assert!(lucas_groups.iter().any(|g| g.id == replaced.id));
    assert!(lucas_groups.iter().any(|g| g.id == dup.id));
}

#[test]
fn teacher_collation_overrides_survive_mcp_recollation_unless_forced() {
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

    let obs1 = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas zipped his coat with a reminder.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-02T09:00:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();
    let obs2 = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas zipped his coat independently before outdoor play.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: true,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-15T10:00:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();
    let obs3 = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas helped zip a friend's coat.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-20T10:00:00Z".to_owned()),
            tags: vec!["Self-Help".to_owned()],
        })
        .unwrap();
    let obs_dup = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas zipped coat before going outside.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-15T10:05:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();

    // 1. Teacher edits a Progression summary -> marks teacher_edited = true -> MCP re-collation blocked.
    let prog = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![obs1.id, obs2.id, obs3.id],
            summary_text: Some("AI draft summary.".to_owned()),
            force: false,
        })
        .unwrap();
    let edited = store
        .update_progression_summary(prog.id, Some("Teacher-refined self-help arc."))
        .unwrap();
    assert!(edited.teacher_edited);
    assert_eq!(
        edited.summary_text.as_deref(),
        Some("Teacher-refined self-help arc.")
    );

    let err = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![obs1.id, obs2.id],
            summary_text: Some("Clobber attempt".to_owned()),
            force: false,
        })
        .unwrap_err();
    assert!(matches!(err, CoreError::CollationConflict { .. }));

    // 2. Teacher removes obs3 from the Progression -> obs3 gets an override marker and group stays teacher_edited.
    let after_remove = store
        .remove_observation_from_group(prog.id, obs3.id)
        .unwrap()
        .expect("two observations remain");
    assert!(after_remove.teacher_edited);
    assert_eq!(after_remove.observation_ids, vec![obs1.id, obs2.id]);

    // MCP cannot re-group obs3 without force: true.
    let err_removed = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![obs3.id],
            summary_text: Some("Re-group removed obs".to_owned()),
            force: false,
        })
        .unwrap_err();
    assert!(matches!(err_removed, CoreError::CollationConflict { .. }));

    // 3. Teacher un-folds the only duplicate out of a Duplicate Cluster -> cluster dissolves,
    //    override marker remains durable across MCP re-runs.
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
    let after_unfold = store
        .remove_observation_from_group(dup.id, obs_dup.id)
        .unwrap();
    assert!(after_unfold.is_none());

    // MCP cannot re-fold obs_dup without force: true.
    let err_unfold = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::DuplicateCluster,
            observation_ids: vec![obs_dup.id],
            summary_text: None,
            force: false,
        })
        .unwrap_err();
    assert!(matches!(err_unfold, CoreError::CollationConflict { .. }));

    // 4. force: true explicitly overrides both teacher_edited groups and un-fold markers.
    let forced_dup = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::DuplicateCluster,
            observation_ids: vec![obs_dup.id],
            summary_text: None,
            force: true,
        })
        .unwrap();
    assert!(!forced_dup.teacher_edited);
    assert_eq!(forced_dup.observation_ids, vec![obs_dup.id]);

    let forced_prog = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![obs1.id, obs2.id, obs3.id],
            summary_text: Some("Forced re-collation summary.".to_owned()),
            force: true,
        })
        .unwrap();
    assert!(!forced_prog.teacher_edited);
    assert_eq!(forced_prog.observation_ids, vec![obs1.id, obs2.id, obs3.id]);
}

#[test]
fn duplicate_clusters_excluded_from_coverage_radar_and_list_observations_per_student() {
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
    let mia = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Mia Lin".to_owned(),
            short_name: "Mia".to_owned(),
            nickname: None,
            pronouns: "she/her".to_owned(),
            avatar_color: "sage".to_owned(),
        })
        .unwrap();
    let april = YearMonth::new(2026, 4).unwrap();

    let shared_obs = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas and Mia poured water together at the sensory table.".to_owned(),
            student_ids: vec![lucas.id, mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-03T09:00:00Z".to_owned()),
            tags: vec!["Inquiry".to_owned()],
        })
        .unwrap();
    let lucas_obs_2 = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas measured water with cups at the sensory table.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-06T09:00:00Z".to_owned()),
            tags: vec!["Inquiry".to_owned()],
        })
        .unwrap();
    let lucas_obs_3 = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Lucas predicted which cup held more water.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: true,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-12T09:00:00Z".to_owned()),
            tags: vec!["Inquiry".to_owned()],
        })
        .unwrap();

    // Before folding: Lucas has 3 (Good), Mia has 1 (Low).
    let before = store.list_coverage_radar(n2.id, april).unwrap();
    assert_eq!(
        before
            .iter()
            .find(|e| e.student.id == lucas.id)
            .unwrap()
            .observation_count,
        3
    );
    assert_eq!(
        before
            .iter()
            .find(|e| e.student.id == mia.id)
            .unwrap()
            .observation_count,
        1
    );

    // Put lucas_obs_2 + lucas_obs_3 in a Progression for Lucas (Progressions STILL count in Coverage Radar).
    let prog = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::Progression,
            observation_ids: vec![lucas_obs_2.id, lucas_obs_3.id],
            summary_text: Some("Water inquiry progression.".to_owned()),
            force: false,
        })
        .unwrap();

    // Fold shared_obs into a Duplicate Cluster for Lucas ONLY.
    let dup = store
        .group_observations(&GroupObservations {
            student_id: lucas.id,
            month: april,
            group_type: CollationGroupType::DuplicateCluster,
            observation_ids: vec![shared_obs.id],
            summary_text: None,
            force: false,
        })
        .unwrap();

    // Coverage Radar & list_students_with_coverage: Lucas drops to 2 (Low), Mia stays 1 (Low)!
    let radar = store.list_coverage_radar(n2.id, april).unwrap();
    let lucas_radar = radar.iter().find(|e| e.student.id == lucas.id).unwrap();
    let mia_radar = radar.iter().find(|e| e.student.id == mia.id).unwrap();
    assert_eq!(lucas_radar.observation_count, 2);
    assert_eq!(lucas_radar.status, CoverageStatus::Low);
    assert_eq!(mia_radar.observation_count, 1);

    let with_cov = store.list_students_with_coverage(n2.id, april).unwrap();
    assert_eq!(
        with_cov
            .iter()
            .find(|e| e.student.id == lucas.id)
            .unwrap()
            .observation_count,
        2
    );
    assert_eq!(
        with_cov
            .iter()
            .find(|e| e.student.id == mia.id)
            .unwrap()
            .observation_count,
        1
    );

    // list_observations(include_duplicates: false) excludes shared_obs for Lucas, keeps it for Mia.
    let lucas_no_dup = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(lucas.id),
            month: Some(april),
            include_duplicates: false,
            ..Default::default()
        })
        .unwrap();
    let lucas_no_dup_ids: Vec<_> = lucas_no_dup.iter().map(|o| o.id).collect();
    assert_eq!(lucas_no_dup_ids, vec![lucas_obs_3.id, lucas_obs_2.id]);
    for obs in &lucas_no_dup {
        let g = obs.collation_group.as_ref().expect("progression metadata");
        assert_eq!(g.group_id, prog.id);
        assert_eq!(g.group_type, CollationGroupType::Progression);
        assert_eq!(
            g.summary_text.as_deref(),
            Some("Water inquiry progression.")
        );
    }

    // list_observations(include_duplicates: true) returns shared_obs for Lucas with DuplicateCluster metadata.
    let lucas_with_dup = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(lucas.id),
            month: Some(april),
            include_duplicates: true,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(lucas_with_dup.len(), 3);
    let folded_shared = lucas_with_dup
        .iter()
        .find(|o| o.id == shared_obs.id)
        .unwrap();
    let folded_meta = folded_shared.collation_group.as_ref().unwrap();
    assert_eq!(folded_meta.group_id, dup.id);
    assert_eq!(folded_meta.group_type, CollationGroupType::DuplicateCluster);

    // For Mia, include_duplicates: false still returns shared_obs with NO collation group.
    let mia_no_dup = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(mia.id),
            month: Some(april),
            include_duplicates: false,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(mia_no_dup.len(), 1);
    assert_eq!(mia_no_dup[0].id, shared_obs.id);
    assert!(mia_no_dup[0].collation_group.is_none());
    assert!(mia_no_dup[0].collation_groups.is_empty());

    // Un-folding shared_obs for Lucas restores Lucas's Coverage Radar count back to 3 (Good).
    store
        .remove_observation_from_group(dup.id, shared_obs.id)
        .unwrap();
    let after_unfold = store.list_coverage_radar(n2.id, april).unwrap();
    let lucas_after = after_unfold
        .iter()
        .find(|e| e.student.id == lucas.id)
        .unwrap();
    assert_eq!(lucas_after.observation_count, 3);
    assert_eq!(lucas_after.status, CoverageStatus::Good);
}

#[test]
fn parser_handles_multibyte_utf8_whitespace_without_panicking() {
    let mut store = Store::open_in_memory().unwrap();
    let class = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026".to_owned(),
        })
        .unwrap();
    let lucas = store
        .create_student(&CreateStudent {
            class_id: class.id,
            full_name: "Lucas Tan".to_owned(),
            short_name: "Lucas".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "teal".to_owned(),
        })
        .unwrap();

    // NBSP (\u{00A0}, 2 bytes) and Ideographic Space (\u{3000}, 3 bytes)
    let nbsp_student = "Shared\u{00A0}@Lu";
    assert_eq!(
        fieldnotes_core::active_capture_trigger(nbsp_student),
        Some(fieldnotes_core::CaptureTrigger::Student("Lu".to_owned()))
    );
    assert_eq!(
        fieldnotes_core::apply_student_completion(nbsp_student, &lucas),
        "Shared\u{00A0}@Lucas "
    );

    let fullwidth_tag = "Shared\u{3000}#Soc";
    assert_eq!(
        fieldnotes_core::active_capture_trigger(fullwidth_tag),
        Some(fieldnotes_core::CaptureTrigger::Tag("Soc".to_owned()))
    );
    assert_eq!(
        fieldnotes_core::apply_tag_completion(fullwidth_tag, "Social"),
        "Shared\u{3000}#Social "
    );
}

#[test]
fn list_observations_include_used_false_without_student_keeps_partially_used_shared_observation() {
    let mut store = Store::open_in_memory().unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026".to_owned(),
        })
        .unwrap();
    let lucas = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Lucas Tan".to_owned(),
            short_name: "Lucas".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "teal".to_owned(),
        })
        .unwrap();
    let mia = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Mia Lim".to_owned(),
            short_name: "Mia".to_owned(),
            nickname: None,
            pronouns: "she/her".to_owned(),
            avatar_color: "coral".to_owned(),
        })
        .unwrap();
    let april = YearMonth::new(2026, 4).unwrap();

    let shared = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "Built a bridge together.".to_owned(),
            student_ids: vec![lucas.id, mia.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-04-10T10:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();

    // Mark used ONLY for Lucas.
    store
        .toggle_observation_used(lucas.id, april, shared.id, true)
        .unwrap();

    // Class-wide list with include_used = false MUST still include `shared` because Mia has not used it yet.
    let unused_class_wide = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: None,
            month: Some(april),
            include_used: false,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        unused_class_wide.iter().map(|o| o.id).collect::<Vec<_>>(),
        vec![shared.id]
    );

    // Once Mia ALSO uses it, include_used = false excludes it class-wide.
    store
        .toggle_observation_used(mia.id, april, shared.id, true)
        .unwrap();
    let after_both_used = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: None,
            month: Some(april),
            include_used: false,
            ..Default::default()
        })
        .unwrap();
    assert!(after_both_used.is_empty());
}

#[test]
fn rollover_includes_observations_captured_after_mid_month_finalized_prior_report() {
    let dir = std::env::temp_dir().join(format!("fieldnotes-rollover-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let db_path = dir.join("test.db");

    let mut store = Store::open_path(&db_path).unwrap();
    let n2 = store
        .create_class(&CreateClass {
            name: "N2".to_owned(),
            academic_year: "2026".to_owned(),
        })
        .unwrap();
    let lucas = store
        .create_student(&CreateStudent {
            class_id: n2.id,
            full_name: "Lucas Tan".to_owned(),
            short_name: "Lucas".to_owned(),
            nickname: None,
            pronouns: "he/him".to_owned(),
            avatar_color: "teal".to_owned(),
        })
        .unwrap();

    let march = YearMonth::new(2026, 3).unwrap();
    let april = YearMonth::new(2026, 4).unwrap();

    let before_done = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "March 10 observation before finalization.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-03-10T10:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();
    // March 20 is OUTSIDE the 7-day tail window (March 25..31), so it ONLY rolls over
    // via the post-finalization `r_prev.status = 'done' AND r_prev.updated_at < ?start` branch!
    let after_done = store
        .create_observation(&CreateObservation {
            class_id: n2.id,
            raw_text: "March 20 observation after March 18 finalization.".to_owned(),
            student_ids: vec![lucas.id],
            is_quote: false,
            is_milestone: false,
            starred: false,
            context_text: None,
            observed_at: Some("2026-03-20T10:00:00Z".to_owned()),
            tags: vec![],
        })
        .unwrap();

    let march_report = store
        .set_report_status(lucas.id, march, fieldnotes_core::ReportStatus::Done)
        .unwrap();

    // Backdate March report's updated_at to 2026-03-18T12:00:00Z (before April 1).
    let raw_conn = rusqlite::Connection::open(&db_path).unwrap();
    raw_conn
        .execute(
            "UPDATE reports SET updated_at = '2026-03-18T12:00:00Z' WHERE id = ?1",
            rusqlite::params![march_report.id.get()],
        )
        .unwrap();
    drop(raw_conn);

    let april_obs = store
        .list_observations(&ObservationFilter {
            class_id: n2.id,
            student_id: Some(lucas.id),
            month: Some(april),
            include_prior_unused: true,
            include_used: true,
            ..Default::default()
        })
        .unwrap();
    let ids: Vec<_> = april_obs.iter().map(|o| o.id).collect();
    assert_eq!(ids, vec![after_done.id]);
    assert!(!ids.contains(&before_done.id));

    let _ = std::fs::remove_dir_all(&dir);
}
