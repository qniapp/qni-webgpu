use super::{
    CircuitEntry, CircuitId, CircuitIdError, CircuitKind, CircuitLibrary, CircuitOrigin, BELL_JSON,
    DELAYED_CHOICE_ERASER_JSON, EMPTY_CIRCUIT_JSON, GROVER_SEARCH_JSON, QFT4_DECOMPOSED_JSON,
    REVERSIBLE_ADDITION_JSON, SUPERDENSE_CODING_JSON, SYMMETRY_BREAKING_JSON, TELEPORTATION_JSON,
};

fn cid(value: &str) -> CircuitId {
    CircuitId::try_new(value).expect("test circuit id must be non-empty")
}

fn user(id: &str, name: &str, json: &str, locked: bool) -> CircuitEntry {
    CircuitEntry::user(cid(id), name.to_owned(), json.to_owned(), 0, locked)
}

#[test]
fn circuit_id_keeps_non_empty_value() {
    assert_eq!(cid("ckt_1").as_str(), "ckt_1");
}

#[test]
fn circuit_id_rejects_empty_value() {
    assert_eq!(CircuitId::try_new(""), Err(CircuitIdError::Empty));
}

#[test]
fn equal_circuit_ids_compare_by_value() {
    assert_eq!(cid("ckt_1"), cid("ckt_1"));
}

#[test]
fn different_circuit_ids_are_not_equal() {
    assert_ne!(cid("ckt_1"), cid("ckt_2"));
}

#[test]
fn circuit_id_serializes_as_plain_string() {
    assert_eq!(serde_json::to_string(&cid("bell")).unwrap(), r#""bell""#);
}

#[test]
fn circuit_id_deserializes_from_plain_string() {
    assert_eq!(
        serde_json::from_str::<CircuitId>(r#""bell""#).unwrap(),
        cid("bell")
    );
}

#[test]
fn circuit_id_deserialize_rejects_empty_string() {
    assert!(serde_json::from_str::<CircuitId>(r#""""#).is_err());
}

#[test]
fn circuit_id_round_trips_through_string() {
    let original = "ckt_42".to_owned();

    assert_eq!(
        String::from(CircuitId::try_from(original.clone()).unwrap()),
        original
    );
}

#[test]
fn circuit_entry_serializes_id_as_plain_string() {
    let entry = user("bell", "Bell", EMPTY_CIRCUIT_JSON, false);

    assert!(serde_json::to_string(&entry)
        .unwrap()
        .contains(r#""id":"bell""#));
}

#[test]
fn circuit_entry_deserialize_rejects_empty_id() {
    let json = r#"{"id":"","name":"x","circuit_json":"{\"cols\":[]}","updated_at":0,"origin":{"kind":"user","locked":false}}"#;

    assert!(serde_json::from_str::<CircuitEntry>(json).is_err());
}

#[test]
fn seed_contains_quirk_named_samples() {
    let library = CircuitLibrary::seed();

    assert_eq!(
        (
            library.entries.len(),
            library.active_id.as_str(),
            library.entries[0].name.as_str(),
            library.entries[1].name.as_str(),
            library.entries[2].name.as_str(),
            library.entries[3].name.as_str(),
            library.entries[4].name.as_str(),
            library.entries[5].name.as_str(),
            library.entries[6].name.as_str(),
            library.entries[7].name.as_str(),
            library.entries[8].name.as_str(),
            library.entries.iter().all(CircuitEntry::locked),
        ),
        (
            9,
            "bell",
            "Bell state",
            "GHZ state",
            "Quantum Teleportation",
            "Superdense Coding",
            "QFT 4-qubit",
            "Symmetry Breaking",
            "Grover Search",
            "Reversible Addition",
            "Delayed Choice Eraser",
            true,
        )
    );
}

#[test]
fn grover_seed_uses_expanded_quirk_json() {
    let library = CircuitLibrary::seed();
    let grover = library
        .entries
        .iter()
        .find(|entry| entry.id.as_str() == "grover-search");

    assert_eq!(
        grover.map(|entry| entry.circuit_json.as_str()),
        Some(GROVER_SEARCH_JSON)
    );
}

#[test]
fn qft4_seed_uses_decomposed_json() {
    let library = CircuitLibrary::seed();
    let qft4 = library
        .entries
        .iter()
        .find(|entry| entry.id.as_str() == "qft-4");

    assert_eq!(
        qft4.map(|entry| entry.circuit_json.as_str()),
        Some(QFT4_DECOMPOSED_JSON)
    );
}

#[test]
fn symmetry_breaking_seed_uses_quirk_json() {
    let library = CircuitLibrary::seed();
    let entry = library
        .entries
        .iter()
        .find(|entry| entry.id.as_str() == "symmetry-breaking");

    assert_eq!(
        entry.map(|entry| entry.circuit_json.as_str()),
        Some(SYMMETRY_BREAKING_JSON)
    );
}

#[test]
fn delayed_choice_eraser_seed_uses_quirk_json() {
    let library = CircuitLibrary::seed();
    let entry = library
        .entries
        .iter()
        .find(|entry| entry.id.as_str() == "delayed-choice-eraser");

    assert_eq!(
        entry.map(|entry| entry.circuit_json.as_str()),
        Some(DELAYED_CHOICE_ERASER_JSON)
    );
}

#[test]
fn quantum_teleportation_seed_uses_json() {
    let library = CircuitLibrary::seed();
    let entry = library
        .entries
        .iter()
        .find(|entry| entry.id.as_str() == "quantum-teleportation");

    assert_eq!(
        entry.map(|entry| entry.circuit_json.as_str()),
        Some(TELEPORTATION_JSON)
    );
}

#[test]
fn superdense_coding_seed_uses_json() {
    let library = CircuitLibrary::seed();
    let entry = library
        .entries
        .iter()
        .find(|entry| entry.id.as_str() == "superdense-coding");

    assert_eq!(
        entry.map(|entry| entry.circuit_json.as_str()),
        Some(SUPERDENSE_CODING_JSON)
    );
}

#[test]
fn reversible_addition_seed_uses_json() {
    let library = CircuitLibrary::seed();
    let entry = library
        .entries
        .iter()
        .find(|entry| entry.id.as_str() == "reversible-addition");

    assert_eq!(
        entry.map(|entry| entry.circuit_json.as_str()),
        Some(REVERSIBLE_ADDITION_JSON)
    );
}

#[test]
fn reconcile_refreshes_stale_sample_json() {
    let mut library = CircuitLibrary::seed();
    library
        .entries
        .iter_mut()
        .find(|entry| entry.id.as_str() == "qft-4")
        .expect("seed has qft-4")
        .circuit_json = r#"{"cols":[["QFT4"]]}"#.to_owned();

    library.reconcile_samples();

    assert_eq!(
        library
            .entries
            .iter()
            .find(|entry| entry.id.as_str() == "qft-4")
            .map(|entry| entry.circuit_json.as_str()),
        Some(QFT4_DECOMPOSED_JSON)
    );
}

#[test]
fn reconcile_reports_no_change_for_current_library() {
    let mut library = CircuitLibrary::seed();

    assert!(!library.reconcile_samples());
}

#[test]
fn reconcile_leaves_user_circuits_untouched() {
    let mut library = CircuitLibrary::seed();
    library
        .entries
        .push(user("mine", "Mine", r#"{"cols":[["X"]]}"#, false));
    let before = library
        .entries
        .iter()
        .find(|entry| entry.id.as_str() == "mine")
        .cloned();

    library.reconcile_samples();

    assert_eq!(
        library
            .entries
            .iter()
            .find(|entry| entry.id.as_str() == "mine"),
        before.as_ref()
    );
}

#[test]
fn reconcile_reinserts_missing_sample() {
    let mut library = CircuitLibrary::seed();
    library.entries.retain(|entry| entry.id.as_str() != "qft-4");

    library.reconcile_samples();

    assert!(library
        .entries
        .iter()
        .any(|entry| entry.id.as_str() == "qft-4" && entry.is_sample()));
}

#[test]
fn reconcile_returns_true_when_sample_is_stale() {
    let mut library = CircuitLibrary::seed();
    library
        .entries
        .iter_mut()
        .find(|entry| entry.id.as_str() == "qft-4")
        .expect("seed has qft-4")
        .circuit_json = r#"{"cols":[["QFT4"]]}"#.to_owned();

    assert!(library.reconcile_samples());
}

#[test]
fn reconcile_refreshes_stale_sample_name() {
    let mut library = CircuitLibrary::seed();
    library
        .entries
        .iter_mut()
        .find(|entry| entry.id.as_str() == "qft-4")
        .expect("seed has qft-4")
        .name = "Old QFT".to_owned();

    library.reconcile_samples();

    assert_eq!(
        library
            .entries
            .iter()
            .find(|entry| entry.id.as_str() == "qft-4")
            .map(|entry| entry.name.as_str()),
        Some("QFT 4-qubit")
    );
}

#[test]
fn current_and_new_circuits_use_incrementing_default_names() {
    let mut library = CircuitLibrary::seed();

    library.set_active_current_circuit(EMPTY_CIRCUIT_JSON.to_owned());
    let initial_name = library.active().name.clone();

    library.set_active_current_circuit(r#"{"cols":[["H"]]}"#.to_owned());
    let edited_name = library.active().name.clone();

    let first = library.create_new().clone();
    let second = library.create_new().clone();

    assert_eq!(
        (
            initial_name.as_str(),
            edited_name.as_str(),
            first.name.as_str(),
            second.name.as_str()
        ),
        ("Circuit 1", "Circuit 1", "Circuit 2", "Circuit 3")
    );
}

#[test]
fn legacy_auto_untitled_entries_migrate_to_numbered_circuits() {
    let mut library = CircuitLibrary::from_entries(
        vec![
            user("current", "Untitled", EMPTY_CIRCUIT_JSON, false),
            user("circuit-8", "Untitled", EMPTY_CIRCUIT_JSON, false),
            user("ckt_saved", "Untitled", EMPTY_CIRCUIT_JSON, false),
        ],
        cid("current"),
    );

    let migrated = library.migrate_legacy_default_names();
    assert_eq!(
        (
            migrated,
            library.entries[0].name.as_str(),
            library.entries[1].name.as_str(),
            library.entries[2].name.as_str(),
        ),
        (true, "Circuit 1", "Circuit 2", "Untitled")
    );
}

#[test]
fn update_and_set_active_keep_canonical_json_for_unlocked_user() {
    let mut library = CircuitLibrary::from_entries(
        vec![user("ghz", "GHZ state", r#"{"cols":[["X"]]}"#, false)],
        cid("ghz"),
    );

    library.set_active(cid("ghz"));
    library.update_active(EMPTY_CIRCUIT_JSON.to_owned());

    assert_eq!(
        (
            library.active().id.as_str(),
            library.active().circuit_json.as_str()
        ),
        ("ghz", EMPTY_CIRCUIT_JSON)
    );
}

#[test]
fn locked_active_update_is_ignored() {
    let mut library = CircuitLibrary::from_entries(
        vec![user("locked", "Locked", r#"{"cols":[["X"]]}"#, true)],
        cid("locked"),
    );

    library.update_active(EMPTY_CIRCUIT_JSON.to_owned());

    assert_eq!(
        library.active().circuit_json.as_str(),
        r#"{"cols":[["X"]]}"#
    );
}

#[test]
fn duplicate_sample_creates_unlocked_user() {
    let mut library = CircuitLibrary::seed();

    let id = library.duplicate_active();

    assert_eq!(
        library
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .map(CircuitEntry::locked),
        Some(false)
    );
}

#[test]
fn duplicate_locked_user_creates_unlocked_user() {
    let mut library = CircuitLibrary::from_entries(
        vec![user("locked", "Locked", EMPTY_CIRCUIT_JSON, true)],
        cid("locked"),
    );

    let id = library.duplicate_active();

    assert_eq!(
        library
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .map(CircuitEntry::locked),
        Some(false)
    );
}

#[test]
fn duplicate_unlocked_user_creates_unlocked_user() {
    let mut library = CircuitLibrary::from_entries(
        vec![user("open", "Open", EMPTY_CIRCUIT_JSON, false)],
        cid("open"),
    );

    let id = library.duplicate_active();

    assert_eq!(
        library
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .map(CircuitEntry::locked),
        Some(false)
    );
}

#[test]
fn duplicate_active_inserts_into_my_section_and_numbers_copy_names() {
    let mut library = CircuitLibrary::seed();
    library.set_active(cid("bell"));

    let first_id = library.duplicate_active();
    let second_id = library.duplicate_active();
    let third_id = library.duplicate_active();

    assert_eq!(
        (
            library.entries[9].id.as_str(),
            library.entries[9].name.as_str(),
            library.entries[10].id.as_str(),
            library.entries[10].name.as_str(),
            library.entries[11].id.as_str(),
            library.entries[11].name.as_str(),
            library.active_id.as_str(),
        ),
        (
            first_id.as_str(),
            "Bell state (copy)",
            second_id.as_str(),
            "Bell state (copy 2)",
            third_id.as_str(),
            "Bell state (copy 3)",
            third_id.as_str(),
        )
    );
}

#[test]
fn duplicate_active_skips_existing_copy_name_collisions() {
    let mut library = CircuitLibrary::from_entries(
        vec![
            user("bell", "Bell state", EMPTY_CIRCUIT_JSON, false),
            user("copy-1", "Bell state (copy)", EMPTY_CIRCUIT_JSON, false),
            user("copy-2", "Bell state (copy 2)", EMPTY_CIRCUIT_JSON, false),
        ],
        cid("bell"),
    );

    let id = library.duplicate_active();

    assert_eq!(
        (library.active_id.as_str(), library.active().name.as_str()),
        (id.as_str(), "Bell state (copy 3)")
    );
}

#[test]
fn move_to_slot_reorders_only_user_entries() {
    let mut library = CircuitLibrary::seed();
    library.create_new();
    let second_id = library.create_new().id.clone();

    library.move_to_slot(10, 9);

    assert_eq!(
        (
            library.entries[0].id.as_str(),
            library.entries[1].id.as_str(),
            library.entries[2].id.as_str(),
            library.entries[3].id.as_str(),
            library.entries[4].id.as_str(),
            library.entries[5].id.as_str(),
            library.entries[6].id.as_str(),
            library.entries[7].id.as_str(),
            library.entries[8].id.as_str(),
            library.entries[9].id.as_str(),
        ),
        (
            "bell",
            "ghz",
            "quantum-teleportation",
            "superdense-coding",
            "qft-4",
            "symmetry-breaking",
            "grover-search",
            "reversible-addition",
            "delayed-choice-eraser",
            second_id.as_str(),
        )
    );
}

#[test]
fn move_to_slot_reorders_only_sample_entries() {
    let mut library = CircuitLibrary::seed();
    library.create_new();

    library.move_to_slot(0, 2);

    assert_eq!(
        (
            library.entries[0].id.as_str(),
            library.entries[1].id.as_str(),
            library.entries[2].id.as_str(),
            library.entries[3].id.as_str(),
            library.entries[4].id.as_str(),
            library.entries[5].id.as_str(),
            library.entries[6].id.as_str(),
            library.entries[7].id.as_str(),
            library.entries[8].id.as_str(),
            library.entries[9].kind(),
        ),
        (
            "ghz",
            "quantum-teleportation",
            "bell",
            "superdense-coding",
            "qft-4",
            "symmetry-breaking",
            "grover-search",
            "reversible-addition",
            "delayed-choice-eraser",
            CircuitKind::My,
        )
    );
}

#[test]
fn delete_locked_entry_is_ignored() {
    let mut library = CircuitLibrary::from_entries(
        vec![
            user("open", "Open", EMPTY_CIRCUIT_JSON, false),
            user("locked", "Locked", EMPTY_CIRCUIT_JSON, true),
        ],
        cid("open"),
    );

    library.delete_by_id(&cid("locked"));

    assert!(library
        .entries
        .iter()
        .any(|entry| entry.id.as_str() == "locked"));
}

#[test]
fn rename_locked_entry_is_ignored() {
    let mut library = CircuitLibrary::from_entries(
        vec![user("locked", "Locked", EMPTY_CIRCUIT_JSON, true)],
        cid("locked"),
    );

    library.rename(&cid("locked"), "Renamed");

    assert_eq!(library.active().name.as_str(), "Locked");
}

#[test]
fn toggle_active_lock_flips_only_user_entries() {
    let mut library = CircuitLibrary::from_entries(
        vec![user("open", "Open", EMPTY_CIRCUIT_JSON, false)],
        cid("open"),
    );

    library.toggle_active_lock();

    assert!(library.active_locked());
}

#[test]
fn toggle_active_lock_ignores_samples() {
    let mut library = CircuitLibrary::seed();

    let changed = library.toggle_active_lock();

    assert!(!changed);
}

#[test]
fn v1_migration_keeps_untouched_seed_count() {
    let seed = CircuitLibrary::seed();

    let migrated = CircuitLibrary::migrate_v1_entries(seed.entries, Some(cid("bell")));

    assert_eq!(migrated.entries.len(), 9);
}

#[test]
fn v1_migration_escapes_edited_seed_id() {
    let edited = CircuitEntry::user(
        cid("bell"),
        "Bell state".to_owned(),
        EMPTY_CIRCUIT_JSON.to_owned(),
        0,
        false,
    );

    let migrated = CircuitLibrary::migrate_v1_entries(vec![edited], Some(cid("bell")));

    assert_eq!(migrated.active_id.as_str(), "bell-user-edit");
}

#[test]
fn v1_migration_marks_user_entry_unlocked() {
    let migrated = CircuitLibrary::migrate_v1_entries(
        vec![user("mine", "Mine", EMPTY_CIRCUIT_JSON, false)],
        Some(cid("mine")),
    );

    assert_eq!(
        migrated.active().origin,
        CircuitOrigin::User { locked: false }
    );
}

#[test]
fn startup_url_selects_canonical_sample() {
    let mut library = CircuitLibrary::seed();
    library.set_active_current_circuit(EMPTY_CIRCUIT_JSON.to_owned());

    library.resolve_startup_url_payload_with_title(BELL_JSON.to_owned(), BELL_JSON, None);

    assert_eq!(library.active_id.as_str(), "bell");
}

#[test]
fn startup_url_preserves_locked_current_by_creating_fresh_entry() {
    let mut library = CircuitLibrary::seed();
    library.set_active_current_circuit(EMPTY_CIRCUIT_JSON.to_owned());
    library.toggle_active_lock();

    let url_json = r#"{"cols":[["X"]]}"#;
    library.resolve_startup_url_payload_with_title(url_json.to_owned(), url_json, None);

    assert_eq!(library.active_id.as_str(), "current-11");
}

#[test]
fn active_kind_reports_example_for_sample() {
    let library = CircuitLibrary::seed();

    assert_eq!(library.active_kind(), CircuitKind::Example);
}

#[test]
fn sample_origin_rejects_locked_field_at_compile_time() {
    let tests = trybuild::TestCases::new();

    tests.compile_fail("tests/compile_fail/sample_origin_locked.rs");
}

#[test]
fn rename_rejects_name_string_at_compile_time() {
    let tests = trybuild::TestCases::new();

    tests.compile_fail("tests/compile_fail/rename_rejects_name_string.rs");
}

#[test]
fn default_circuit_names_are_excluded_from_url_title() {
    assert!(crate::is_default_circuit_name(""));
    assert!(crate::is_default_circuit_name("   "));
    assert!(crate::is_default_circuit_name("Untitled"));
    assert!(crate::is_default_circuit_name("Circuit 1"));
    assert!(crate::is_default_circuit_name("Circuit 42"));
    assert_eq!(crate::url_title_for_name("Circuit 1"), None);
    assert_eq!(crate::url_title_for_name("Untitled"), None);
    assert_eq!(crate::url_title_for_name("グローバー"), Some("グローバー"));
    assert_eq!(
        crate::url_title_for_name("  Bell state  "),
        Some("Bell state")
    );
}

#[test]
fn startup_url_with_title_names_new_user_entry() {
    let mut library = CircuitLibrary::seed();
    let url_json = r#"{"cols":[["H"]],"title":"グローバー"}"#.to_owned();
    let titleless = r#"{"cols":[["H"]]}"#;

    library.resolve_startup_url_payload_with_title(url_json.clone(), titleless, Some("グローバー"));

    assert_eq!(library.active().name, "グローバー");
    assert_eq!(library.active().circuit_json, url_json);
}

#[test]
fn startup_url_with_sample_title_selects_canonical_sample() {
    let mut library = CircuitLibrary::seed();
    library.set_active_current_circuit(EMPTY_CIRCUIT_JSON.to_owned());
    let url_json = format!(
        r#"{},"title":"Bell state"}}"#,
        BELL_JSON.trim_end_matches('}')
    );

    library.resolve_startup_url_payload_with_title(url_json, BELL_JSON, Some("Bell state"));

    assert_eq!(library.active_id.as_str(), "bell");
}
