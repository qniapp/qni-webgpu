use eframe::egui;

use crate::app::{PlacedGate, QniApp};
use crate::gpu::{
    MAX_AMPLITUDE_SLOTS, MAX_BLOCH_SLOTS, MAX_DENSITY_SLOTS, MAX_MEASUREMENT_SLOTS,
    MAX_OPS_PER_RECOMPUTE, MAX_PROBABILITY_SLOTS, MAX_STEP_SNAPSHOT_SLOTS,
};
use crate::simulation_plan::{
    linearize_ops_with_params, validate_simulation_plan_capacity, FlagSources,
    SimulationColumnAnalysis, SimulationPlanLimits,
};

impl QniApp {
    fn step_snapshot_slot_count_for(gates: &[PlacedGate]) -> usize {
        gates
            .iter()
            .filter_map(|gate| {
                gate.column
                    .checked_add(1)
                    .map(crate::app::CircuitColumnIndex::as_usize)
            })
            .max()
            .unwrap_or(0)
    }

    /// Refresh the simulation operation list + per-gate slot lookups when
    /// something changed (qubits added, gates rearranged, etc.). Returns the
    /// recompute flag to pass into rendering; false if we punted because the GPU
    /// target wasn't ready yet.
    pub(crate) fn process_gpu_recompute(
        &mut self,
        target_format: Option<eframe::wgpu::TextureFormat>,
        recompute: bool,
        state_count: usize,
        ctx: &egui::Context,
    ) -> bool {
        let external_gpu_state_refresh = self.external_gpu.view().refresh_pending
            && self.local_exec_mode_available()
            && !self.local_state_vector_active();
        let state_vector_active = self.local_state_vector_active() || external_gpu_state_refresh;
        if !state_vector_active {
            if recompute {
                self.gpu_plan.clear_ops();
                self.publish_gpu_plan_capacity_error(None);
                self.gpu_plan.mark_clean_for(state_count);
            }
            return false;
        }
        if target_format.is_some() {
            if recompute {
                self.gpu_plan.mark_clean_for(state_count);
                let qubits = self.state_qubits();
                let mut gpu_gates = self.gpu_plan_gates();
                if let Some(drag) = self.dragging.filter(|_| self.dragging_live_snap.is_none()) {
                    gpu_gates.to_mut().retain(|gate| gate.id != drag.id);
                }
                // Cache every semantic step snapshot on the GPU, qni-style.
                // Hover / breakpoint changes later select a cached slot via
                // copy-only preview updates instead of rerunning simulation.
                let snapshot_slot_count = Self::step_snapshot_slot_count_for(gpu_gates.as_ref());
                if snapshot_slot_count > MAX_STEP_SNAPSHOT_SLOTS {
                    let message = format!(
                        "step snapshot slot count {snapshot_slot_count} exceeds MAX_STEP_SNAPSHOT_SLOTS={MAX_STEP_SNAPSHOT_SLOTS}; reduce sparse columns or grow the GPU snapshot cache"
                    );
                    self.log_gpu_plan_capacity_error(&message);
                    self.publish_gpu_plan_capacity_error(Some(&message));
                    self.gpu_plan.set_capacity_error(message);
                    return false;
                }
                let sim_ops = linearize_ops_with_params(
                    gpu_gates.as_ref(),
                    &self.circuit_params,
                    qubits,
                    snapshot_slot_count,
                );
                if let Err(error) = validate_simulation_plan_capacity(
                    &sim_ops,
                    SimulationPlanLimits {
                        max_ops_per_variant: MAX_OPS_PER_RECOMPUTE,
                        max_step_snapshot_slots: MAX_STEP_SNAPSHOT_SLOTS,
                        max_bloch_slots: MAX_BLOCH_SLOTS,
                        max_measurement_slots: MAX_MEASUREMENT_SLOTS,
                        max_postselection_slots: crate::gpu::MAX_POSTSELECTION_SLOTS,
                        max_probability_slots: MAX_PROBABILITY_SLOTS,
                        max_amplitude_slots: MAX_AMPLITUDE_SLOTS,
                        max_density_slots: MAX_DENSITY_SLOTS,
                    },
                ) {
                    let message = error.to_string();
                    self.log_gpu_plan_capacity_error(&message);
                    self.publish_gpu_plan_capacity_error(Some(&message));
                    self.gpu_plan.set_capacity_error(message);
                    return false;
                }
                let flag_sources = FlagSources::from_columns(
                    &SimulationColumnAnalysis::from_gates(gpu_gates.as_ref(), qubits),
                );
                self.gpu_plan
                    .replace_ops(sim_ops, snapshot_slot_count, flag_sources);
                self.publish_gpu_plan_capacity_error(None);
                if external_gpu_state_refresh {
                    self.external_gpu.state_refresh_planned();
                }
            }
            recompute
        } else if recompute {
            ctx.request_repaint();
            false
        } else {
            false
        }
    }

    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn test_process_gpu_recompute(
        &mut self,
        target_format: Option<eframe::wgpu::TextureFormat>,
        recompute: bool,
        state_count: usize,
        ctx: &egui::Context,
    ) -> bool {
        self.process_gpu_recompute(target_format, recompute, state_count, ctx)
    }

    fn log_gpu_plan_capacity_error(&self, message: &str) {
        #[cfg(target_arch = "wasm32")]
        {
            let message = format!("qni-webgpu recompute skipped: {message}");
            let js_message = wasm_bindgen::JsValue::from_str(&message);
            web_sys::console::error_1(&js_message);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = message;
        }
    }

    pub(crate) fn clear_gpu_plan_capacity_error(&self) {
        self.publish_gpu_plan_capacity_error(None);
    }

    fn publish_gpu_plan_capacity_error(&self, message: Option<&str>) {
        #[cfg(all(target_arch = "wasm32", debug_assertions))]
        {
            let value = message
                .map(wasm_bindgen::JsValue::from_str)
                .unwrap_or(wasm_bindgen::JsValue::NULL);
            crate::test_hooks::set_window_value(
                crate::test_hooks::QNI_GPU_PLAN_CAPACITY_ERROR,
                &value,
            );
        }
        #[cfg(any(not(target_arch = "wasm32"), not(debug_assertions)))]
        {
            let _ = message;
        }
    }
}
