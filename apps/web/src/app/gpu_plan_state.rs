//! GPU plan state owned by `QniApp`.
//!
//! This keeps the dirty flag, latest linearised op stream, and per-gate GPU
//! output slots together. The actual simulation still runs only in WebGPU;
//! this state only tracks what the next recompute should dispatch.

use std::collections::HashMap;

use crate::app::GateId;
use crate::gpu::{Amplitude, Bloch, Density, Measurement, Probability, SlotIndex};
use crate::simulation_plan::{FlagSource, FlagSources, SimulationOp};

#[derive(Debug)]
pub(crate) struct GpuPlanState {
    needs_recompute: bool,
    last_state_count: usize,
    sim_ops: std::sync::Arc<Vec<SimulationOp>>,
    revision: u64,
    snapshot_slot_count: usize,
    bloch_slots: HashMap<GateId, SlotIndex<Bloch>>,
    /// Same idea for measurement gates → `measurement_aux_buffer` slot.
    measurement_slots: HashMap<GateId, SlotIndex<Measurement>>,
    /// Multi-variable / negated conditional gates → evaluated aux slot.
    condition_slots: HashMap<GateId, SlotIndex<Measurement>>,
    postselection_slots: HashMap<GateId, SlotIndex<crate::gpu::Postselection>>,
    /// Probability displays → `probability_output` slot.
    probability_slots: HashMap<GateId, SlotIndex<Probability>>,
    /// Amplitude displays → `amplitude_output` slot.
    amplitude_slots: HashMap<GateId, SlotIndex<Amplitude>>,
    /// Density Matrix displays → `density_output` slot.
    density_slots: HashMap<GateId, SlotIndex<Density>>,
    /// Conditional gate → measurement it reads, for the latest `sim_ops`.
    /// Lets the circuit paint a skipped conditional gate in qni's disabled
    /// colour; the outcome itself is read on the GPU.
    flag_sources: FlagSources,
    capacity_error: Option<String>,
}

impl Default for GpuPlanState {
    fn default() -> Self {
        Self {
            needs_recompute: true,
            last_state_count: 2,
            sim_ops: std::sync::Arc::default(),
            revision: 0,
            snapshot_slot_count: 0,
            bloch_slots: HashMap::new(),
            measurement_slots: HashMap::new(),
            condition_slots: HashMap::new(),
            postselection_slots: HashMap::new(),
            probability_slots: HashMap::new(),
            amplitude_slots: HashMap::new(),
            density_slots: HashMap::new(),
            flag_sources: FlagSources::default(),
            capacity_error: None,
        }
    }
}

impl GpuPlanState {
    pub(crate) fn mark_dirty(&mut self) {
        self.needs_recompute = true;
        self.bloch_slots.clear();
        self.measurement_slots.clear();
        self.condition_slots.clear();
        self.postselection_slots.clear();
        self.probability_slots.clear();
        self.amplitude_slots.clear();
        self.density_slots.clear();
        self.flag_sources = FlagSources::default();
        self.capacity_error = None;
    }

    pub(crate) fn mark_live_drag_dirty(&mut self) {
        // A snapped drag needs a fresh GPU plan, but the circuit is drawn once
        // before the recompute callback replaces slot maps. Keep the previous
        // display slots so Probability / Amplitude / Density / Bloch blocks
        // keep showing the last GPU result instead of flashing to their static
        // fallback icon for that frame.
        self.needs_recompute = true;
        self.capacity_error = None;
    }

    pub(crate) fn needs_recompute_for(&self, state_count: usize) -> bool {
        self.needs_recompute || state_count != self.last_state_count
    }

    pub(crate) fn mark_clean_for(&mut self, state_count: usize) {
        self.needs_recompute = false;
        self.last_state_count = state_count;
    }

    pub(crate) fn clear_ops(&mut self) {
        self.sim_ops = std::sync::Arc::default();
        self.revision += 1;
        self.snapshot_slot_count = 0;
        self.bloch_slots.clear();
        self.measurement_slots.clear();
        self.condition_slots.clear();
        self.postselection_slots.clear();
        self.probability_slots.clear();
        self.amplitude_slots.clear();
        self.density_slots.clear();
        self.flag_sources = FlagSources::default();
        self.capacity_error = None;
    }

    pub(crate) fn set_capacity_error(&mut self, message: String) {
        self.sim_ops = std::sync::Arc::default();
        self.revision += 1;
        self.snapshot_slot_count = 0;
        self.bloch_slots.clear();
        self.measurement_slots.clear();
        self.condition_slots.clear();
        self.postselection_slots.clear();
        self.probability_slots.clear();
        self.amplitude_slots.clear();
        self.density_slots.clear();
        self.flag_sources = FlagSources::default();
        self.capacity_error = Some(message);
    }

    pub(crate) fn capacity_error(&self) -> Option<&str> {
        self.capacity_error.as_deref()
    }

    pub(crate) fn replace_ops(
        &mut self,
        sim_ops: Vec<SimulationOp>,
        snapshot_slot_count: usize,
        flag_sources: FlagSources,
    ) {
        self.capacity_error = None;
        self.sim_ops = std::sync::Arc::new(sim_ops);
        self.revision += 1;
        self.snapshot_slot_count = snapshot_slot_count;
        self.rebuild_slot_maps();
        self.flag_sources = flag_sources;
    }

    pub(crate) fn replace_external_display_slots(
        &mut self,
        amplitude_slot_to_gate_id: &[u32],
        bloch_slot_to_gate_id: &[u32],
        probability_slot_to_gate_id: &[u32],
        density_slot_to_gate_id: &[u32],
        state_count: usize,
    ) {
        self.needs_recompute = false;
        self.last_state_count = state_count;
        self.sim_ops = std::sync::Arc::default();
        self.revision += 1;
        self.snapshot_slot_count = 0;
        self.bloch_slots.clear();
        self.measurement_slots.clear();
        self.condition_slots.clear();
        self.postselection_slots.clear();
        self.probability_slots.clear();
        self.amplitude_slots.clear();
        self.density_slots.clear();
        self.flag_sources = FlagSources::default();
        self.capacity_error = None;
        for (slot, gate_id) in amplitude_slot_to_gate_id.iter().enumerate() {
            self.amplitude_slots
                .insert(GateId::from_u32(*gate_id), SlotIndex::new(slot as u32));
        }
        for (slot, gate_id) in bloch_slot_to_gate_id.iter().enumerate() {
            self.bloch_slots
                .insert(GateId::from_u32(*gate_id), SlotIndex::new(slot as u32));
        }
        for (slot, gate_id) in probability_slot_to_gate_id.iter().enumerate() {
            self.probability_slots
                .insert(GateId::from_u32(*gate_id), SlotIndex::new(slot as u32));
        }
        for (slot, gate_id) in density_slot_to_gate_id.iter().enumerate() {
            self.density_slots
                .insert(GateId::from_u32(*gate_id), SlotIndex::new(slot as u32));
        }
    }

    pub(crate) fn snapshot_slot_count(&self) -> usize {
        self.snapshot_slot_count
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn sim_ops_for_callback(&self) -> std::sync::Arc<Vec<SimulationOp>> {
        self.sim_ops.clone()
    }

    pub(crate) fn postselection_slot(
        &self,
        gate_id: GateId,
    ) -> Option<SlotIndex<crate::gpu::Postselection>> {
        self.postselection_slots.get(&gate_id).copied()
    }

    pub(crate) fn has_measurement_slot(&self, gate_id: GateId) -> bool {
        self.measurement_slots.contains_key(&gate_id)
    }

    pub(crate) fn bloch_slot(&self, gate_id: GateId) -> Option<SlotIndex<Bloch>> {
        self.bloch_slots.get(&gate_id).copied()
    }

    pub(crate) fn measurement_slot(&self, gate_id: GateId) -> Option<SlotIndex<Measurement>> {
        self.measurement_slots.get(&gate_id).copied()
    }

    /// What conditional gate `gate_id` reads in the latest plan; `None` before
    /// the gate has been planned.
    pub(crate) fn flag_source(&self, gate_id: GateId) -> Option<&FlagSource> {
        self.flag_sources.source(gate_id)
    }

    pub(crate) fn condition_slot(&self, gate_id: GateId) -> Option<SlotIndex<Measurement>> {
        match self.flag_sources.source(gate_id)? {
            FlagSource::Measurement(measurement) => self.measurement_slot(*measurement),
            FlagSource::Condition(_) => self.condition_slots.get(&gate_id).copied(),
            FlagSource::NeverSet => None,
        }
    }

    pub(crate) fn flag_sources(&self) -> &FlagSources {
        &self.flag_sources
    }

    pub(crate) fn probability_slot(&self, gate_id: GateId) -> Option<SlotIndex<Probability>> {
        self.probability_slots.get(&gate_id).copied()
    }

    pub(crate) fn amplitude_slot(&self, gate_id: GateId) -> Option<SlotIndex<Amplitude>> {
        self.amplitude_slots.get(&gate_id).copied()
    }

    pub(crate) fn density_slot(&self, gate_id: GateId) -> Option<SlotIndex<Density>> {
        self.density_slots.get(&gate_id).copied()
    }

    fn rebuild_slot_maps(&mut self) {
        self.bloch_slots.clear();
        self.measurement_slots.clear();
        self.condition_slots.clear();
        self.postselection_slots.clear();
        self.probability_slots.clear();
        self.amplitude_slots.clear();
        self.density_slots.clear();
        self.flag_sources = FlagSources::default();
        for op in self.sim_ops.iter() {
            match op {
                SimulationOp::Postselect {
                    gate_id,
                    output_slot,
                } => {
                    self.postselection_slots.insert(*gate_id, *output_slot);
                }
                SimulationOp::SnapshotState { .. } => {}
                SimulationOp::CaptureBloch {
                    gate_id,
                    output_slot,
                    ..
                } => {
                    self.bloch_slots.insert(*gate_id, *output_slot);
                }
                SimulationOp::MeasureReduceSample {
                    visible: true,
                    gate_id,
                    output_slot,
                    ..
                } => {
                    self.measurement_slots.insert(*gate_id, *output_slot);
                }
                SimulationOp::EvalCondition {
                    gate_id: Some(gate_id),
                    output_slot,
                    ..
                } => {
                    self.condition_slots.insert(*gate_id, *output_slot);
                }
                SimulationOp::CaptureProbability {
                    gate_id,
                    output_slot,
                    ..
                } => {
                    self.probability_slots.insert(*gate_id, *output_slot);
                }
                SimulationOp::CaptureAmplitude {
                    gate_id,
                    output_slot,
                    ..
                } => {
                    self.amplitude_slots.insert(*gate_id, *output_slot);
                }
                SimulationOp::CaptureDensity {
                    gate_id,
                    output_slot,
                    ..
                } => {
                    self.density_slots.insert(*gate_id, *output_slot);
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FlagSources, GateId, GpuPlanState, SlotIndex};
    use crate::gates::ColumnControls;
    use crate::qubit_bit::QubitBit;
    use crate::simulation_plan::SimulationOp;

    #[test]
    fn internal_reset_does_not_overwrite_original_detector_outcome() {
        let gates =
            crate::url_circuit::parse_circuit_json(r#"{"cols":[["ZDetectControlReset"]]}"#).gates;
        let ops = crate::simulation_plan::linearize_ops(
            &gates,
            crate::qubit_count::QubitCount::try_new(1).unwrap(),
            0,
        );
        let mut state = GpuPlanState::default();
        state.replace_ops(ops, 1, FlagSources::default());
        assert_eq!(state.measurement_slot(gates[0].id), Some(SlotIndex::new(0)));
    }

    #[test]
    fn callback_retains_plan_after_cpu_marks_it_clean() {
        let mut state = GpuPlanState::default();
        state.replace_ops(
            vec![SimulationOp::SnapshotState {
                output_slot: SlotIndex::new(0),
            }],
            1,
            FlagSources::default(),
        );
        let plan = state.sim_ops_for_callback();
        state.mark_clean_for(4);
        assert!(std::sync::Arc::ptr_eq(&plan, &state.sim_ops_for_callback()));
    }

    #[test]
    fn bloch_slot_returns_slot_for_matching_gate_id() {
        let mut state = GpuPlanState::default();
        state.replace_ops(
            vec![SimulationOp::CaptureBloch {
                gate_id: GateId::from_u32(7),
                qubit_bit: QubitBit::new(0),
                output_slot: SlotIndex::new(3),
                controls: ColumnControls::NONE,
            }],
            1,
            FlagSources::default(),
        );

        assert_eq!(
            state.bloch_slot(GateId::from_u32(7)),
            Some(SlotIndex::new(3))
        );
    }

    #[test]
    fn bloch_slot_returns_none_for_unknown_gate_id() {
        let mut state = GpuPlanState::default();
        state.replace_ops(
            vec![SimulationOp::CaptureBloch {
                gate_id: GateId::from_u32(7),
                qubit_bit: QubitBit::new(0),
                output_slot: SlotIndex::new(3),
                controls: ColumnControls::NONE,
            }],
            1,
            FlagSources::default(),
        );

        assert_eq!(state.bloch_slot(GateId::from_u32(8)), None);
    }
    fn postselection_plan() -> GpuPlanState {
        let mut state = GpuPlanState::default();
        state.replace_ops(
            vec![SimulationOp::Postselect {
                gate_id: GateId::from_u32(7),
                output_slot: SlotIndex::new(3),
            }],
            1,
            FlagSources::default(),
        );
        state
    }

    #[test]
    fn postselection_slot_preserves_gate_identity() {
        assert_eq!(
            postselection_plan().postselection_slot(GateId::from_u32(7)),
            Some(SlotIndex::new(3))
        );
    }

    #[test]
    fn replacing_plan_removes_old_postselection_slots() {
        let mut state = postselection_plan();
        state.replace_ops(Vec::new(), 0, FlagSources::default());
        assert_eq!(state.postselection_slot(GateId::from_u32(7)), None);
    }

    #[test]
    fn live_drag_preserves_postselection_slots_until_recompute() {
        let mut state = postselection_plan();
        state.mark_live_drag_dirty();
        assert_eq!(
            state.postselection_slot(GateId::from_u32(7)),
            Some(SlotIndex::new(3))
        );
    }
}
