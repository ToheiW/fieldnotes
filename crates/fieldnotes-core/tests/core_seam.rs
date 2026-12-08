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
                    nickname: Some("Leo".to_owned()),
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
    assert_eq!(upserted[0].avatar_color, "coral"); // preserved when None
    assert_eq!(upserted[1].short_name, "Mia");
    assert_eq!(store.list_students(n2.id, false).unwrap().len(), 2);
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
