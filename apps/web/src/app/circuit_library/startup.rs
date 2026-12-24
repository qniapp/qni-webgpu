//! Startup reconciliation between URL payloads and persisted library state.

use super::storage::{load_persisted_library_state, persist_library, PersistedLibraryState};
use super::CircuitLibrary;
use crate::qubit_count::QubitCount;

pub(crate) fn for_startup(url_json: String, url_has_payload: bool) -> (CircuitLibrary, String) {
    let load_state = load_persisted_library_state();
    let loaded = matches!(&load_state, PersistedLibraryState::Loaded(_));
    let can_persist = !matches!(&load_state, PersistedLibraryState::Invalid);
    let mut changed = false;
    let mut library = match load_state {
        PersistedLibraryState::Loaded(library) => library,
        PersistedLibraryState::Missing | PersistedLibraryState::Invalid => CircuitLibrary::seed(),
    };
    if library.migrate_legacy_default_names() {
        changed = true;
    }
    if library.reconcile_samples() {
        changed = true;
    }
    let active_json = if url_has_payload {
        let parsed = crate::url_circuit::parse_circuit_json(&url_json);
        let url_title = parsed.title.trim();
        let titleless = if url_title.is_empty() {
            url_json.clone()
        } else {
            let qubits = QubitCount::try_new(
                crate::url_circuit::qubit_count_from_gates(&parsed.gates).max(1),
            )
            .expect("qubit count is at least one");
            crate::url_circuit::circuit_to_json_with_params(
                &parsed.gates,
                &parsed.blocks,
                &parsed.params,
                "",
                qubits,
            )
        };
        if library.resolve_startup_url_payload_with_title(
            url_json.clone(),
            &titleless,
            (!url_title.is_empty()).then_some(url_title),
        ) {
            changed = true;
        }
        library.active().circuit_json.clone()
    } else if loaded {
        library.active().circuit_json.clone()
    } else {
        library.set_active_current_circuit(url_json.clone());
        changed = true;
        library.active().circuit_json.clone()
    };
    if can_persist && changed {
        persist_library(&library);
    }
    (library, active_json)
}
