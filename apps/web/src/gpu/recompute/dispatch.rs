use eframe::wgpu;

use crate::gates::GateParams;
use crate::simulation_plan::SimulationOp;

use super::super::params::{
    AmplitudeCaptureParams, BlochParams, DensityCaptureParams, EvalConditionParams,
    MeasureCollapseParams, MeasureReduceParams, ProbabilityReduceParams, MAX_AMPLITUDE_SLOTS,
    MAX_BLOCH_SLOTS, MAX_DENSITY_SLOTS, MAX_MEASUREMENT_SLOTS, MAX_PROBABILITY_SLOTS,
};
use super::super::resources::StateVectorResources;
use super::clear::encode_ground_state_init;

pub(super) struct EncodedRecompute {
    pub(super) command_buffer: wgpu::CommandBuffer,
    pub(super) active_state: usize,
    pub(super) bloch_slot_to_gate_id: Vec<u32>,
    pub(super) measurement_slot_to_gate_id: Vec<Option<u32>>,
    pub(super) postselection_slot_to_gate_id: Vec<u32>,
    pub(super) probability_slot_to_gate_id: Vec<u32>,
    pub(super) amplitude_slot_to_gate_id: Vec<u32>,
    pub(super) density_slot_to_gate_id: Vec<u32>,
}

/// Encode one batched recompute command buffer. Each per-op param update is an
/// in-encoder staging-slot copy immediately followed by the dispatch that reads
/// it. WebGPU preserves command order and inserts the needed barriers, so every
/// dispatch sees its own params while the whole recompute still uses one submit.
pub(super) fn encode_batched_recompute(
    device: &wgpu::Device,
    resources: &StateVectorResources,
    sim_ops: &[SimulationOp],
    state_count: usize,
    pair_count: u32,
    dispatch_x: u32,
) -> EncodedRecompute {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("recompute_batched_encoder"),
    });
    encode_ground_state_init(&mut encoder, resources, state_count);

    let mut state = DispatchState::new(pair_count, dispatch_x);
    for op in sim_ops {
        match op {
            SimulationOp::SnapshotState { output_slot } => state.encode_snapshot_state(
                &mut encoder,
                resources,
                state_count,
                output_slot.as_u32(),
            ),
            SimulationOp::ApplyGate(_) => state.encode_apply_gate(&mut encoder, resources),
            SimulationOp::Arithmetic(params) => {
                state.encode_arithmetic(&mut encoder, resources, params.state_count)
            }
            SimulationOp::Postselect { gate_id, .. } => {
                state.encode_postselection(&mut encoder, resources, gate_id.as_u32(), state_count)
            }
            SimulationOp::CaptureBloch { gate_id, .. } => {
                state.encode_capture_bloch(&mut encoder, resources, gate_id.as_u32());
            }
            SimulationOp::MeasureReduceSample {
                gate_id, visible, ..
            } => {
                state.encode_measure_reduce(
                    &mut encoder,
                    resources,
                    visible.then_some(gate_id.as_u32()),
                );
            }
            SimulationOp::MeasureCollapse { .. } => {
                state.encode_measure_collapse(&mut encoder, resources);
            }
            SimulationOp::EvalCondition { .. } => {
                state.encode_eval_condition(&mut encoder, resources);
            }
            SimulationOp::CaptureProbability { gate_id, span, .. } => {
                state.encode_capture_probability(&mut encoder, resources, gate_id.as_u32(), *span);
            }
            SimulationOp::CaptureAmplitude { gate_id, .. } => {
                state.encode_capture_amplitude(&mut encoder, resources, gate_id.as_u32());
            }
            SimulationOp::CaptureDensity { gate_id, span, .. } => {
                state.encode_capture_density(&mut encoder, resources, gate_id.as_u32(), *span);
            }
        }
    }

    let active_state = state.in_index;

    EncodedRecompute {
        command_buffer: encoder.finish(),
        active_state,
        bloch_slot_to_gate_id: state.bloch_slot_to_gate_id,
        measurement_slot_to_gate_id: state.measurement_slot_to_gate_id,
        postselection_slot_to_gate_id: state.postselection_slot_to_gate_id,
        probability_slot_to_gate_id: state.probability_slot_to_gate_id,
        amplitude_slot_to_gate_id: state.amplitude_slot_to_gate_id,
        density_slot_to_gate_id: state.density_slot_to_gate_id,
    }
}

struct DispatchState {
    in_index: usize,
    pair_count: u32,
    dispatch_x: u32,
    gate_slot: u64,
    arithmetic_slot: u64,
    bloch_slot: u64,
    measure_reduce_slot: u64,
    measure_collapse_slot: u64,
    eval_condition_slot: u64,
    probability_slot: u64,
    amplitude_slot: u64,
    density_slot: u64,
    bloch_slot_to_gate_id: Vec<u32>,
    measurement_slot_to_gate_id: Vec<Option<u32>>,
    postselection_slot_to_gate_id: Vec<u32>,
    probability_slot_to_gate_id: Vec<u32>,
    amplitude_slot_to_gate_id: Vec<u32>,
    density_slot_to_gate_id: Vec<u32>,
}

impl DispatchState {
    fn new(pair_count: u32, dispatch_x: u32) -> Self {
        Self {
            in_index: 0,
            pair_count,
            dispatch_x,
            gate_slot: 0,
            arithmetic_slot: 0,
            bloch_slot: 0,
            measure_reduce_slot: 0,
            measure_collapse_slot: 0,
            eval_condition_slot: 0,
            probability_slot: 0,
            amplitude_slot: 0,
            density_slot: 0,
            bloch_slot_to_gate_id: Vec::with_capacity(MAX_BLOCH_SLOTS),
            measurement_slot_to_gate_id: Vec::with_capacity(MAX_MEASUREMENT_SLOTS),
            postselection_slot_to_gate_id: Vec::new(),
            probability_slot_to_gate_id: Vec::with_capacity(MAX_PROBABILITY_SLOTS),
            amplitude_slot_to_gate_id: Vec::with_capacity(MAX_AMPLITUDE_SLOTS),
            density_slot_to_gate_id: Vec::with_capacity(MAX_DENSITY_SLOTS),
        }
    }

    fn encode_snapshot_state(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
        state_count: usize,
        output_slot: u32,
    ) {
        let byte_len = (state_count * std::mem::size_of::<[f32; 2]>()) as wgpu::BufferAddress;
        if byte_len == 0 {
            return;
        }
        let dst_offset = resources.common.snapshot_cache_offset(output_slot as usize);
        encoder.copy_buffer_to_buffer(
            &resources.common.state_buffers[self.in_index],
            0,
            &resources.common.state_snapshot_cache_buffer,
            dst_offset,
            byte_len,
        );
    }

    fn encode_postselection(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
        gate_id: u32,
        state_count: usize,
    ) {
        let size = std::mem::size_of::<super::super::params::PostselectionParams>() as u64;
        let post = &resources.postselection;
        encoder.copy_buffer_to_buffer(
            &post.params_staging_buffer,
            self.postselection_slot_to_gate_id.len() as u64 * size,
            &post.params_buffer,
            0,
            size,
        );
        for (pipeline, groups, dispatch) in [
            (&post.reduce_pipeline, &post.reduce_bind_groups, 1),
            (
                &post.normalize_pipeline,
                &post.normalize_bind_groups,
                (state_count as u32).div_ceil(64),
            ),
        ] {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("postselection"),
                timestamp_writes: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &groups[self.in_index], &[]);
            pass.dispatch_workgroups(dispatch, 1, 1);
        }
        self.in_index = 1 - self.in_index;
        self.postselection_slot_to_gate_id.push(gate_id);
    }

    fn encode_apply_gate(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
    ) {
        if self.pair_count == 0 {
            return;
        }
        let size = std::mem::size_of::<GateParams>() as wgpu::BufferAddress;
        encoder.copy_buffer_to_buffer(
            &resources.state.gate_params_staging_buffer,
            self.gate_slot * size,
            &resources.state.gate_params_buffer,
            0,
            size,
        );
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("state_vector_compute_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.state.compute_pipeline);
            pass.set_bind_group(0, &resources.state.compute_bind_groups[self.in_index], &[]);
            pass.dispatch_workgroups(self.dispatch_x, 1, 1);
        }
        self.gate_slot += 1;
        self.in_index = 1 - self.in_index;
    }

    fn encode_arithmetic(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
        state_count: u32,
    ) {
        let arithmetic = &resources.arithmetic;
        let size = std::mem::size_of::<super::super::params::ArithmeticParams>() as u64;
        encoder.copy_buffer_to_buffer(
            &arithmetic.params_staging_buffer,
            self.arithmetic_slot * size,
            &arithmetic.params_buffer,
            0,
            size,
        );
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("arithmetic"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&arithmetic.pipeline);
            pass.set_bind_group(0, &arithmetic.bind_groups[self.in_index], &[]);
            pass.dispatch_workgroups(state_count.div_ceil(64), 1, 1);
        }
        self.arithmetic_slot += 1;
        self.in_index = 1 - self.in_index;
    }

    fn encode_capture_bloch(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
        gate_id: u32,
    ) {
        let size = std::mem::size_of::<BlochParams>() as wgpu::BufferAddress;
        encoder.copy_buffer_to_buffer(
            &resources.bloch.params_staging_buffer,
            self.bloch_slot * size,
            &resources.bloch.params_buffer,
            0,
            size,
        );
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("bloch_reduce_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.bloch.reduce_pipeline);
            pass.set_bind_group(0, &resources.bloch.reduce_bind_groups[self.in_index], &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        self.bloch_slot += 1;
        self.bloch_slot_to_gate_id.push(gate_id);
    }

    fn encode_measure_reduce(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
        gate_id: Option<u32>,
    ) {
        let size = std::mem::size_of::<MeasureReduceParams>() as wgpu::BufferAddress;
        encoder.copy_buffer_to_buffer(
            &resources.measure.reduce_params_staging_buffer,
            self.measure_reduce_slot * size,
            &resources.measure.reduce_params_buffer,
            0,
            size,
        );
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("measure_reduce_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.measure.reduce_pipeline);
            pass.set_bind_group(0, &resources.measure.reduce_bind_groups[self.in_index], &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        self.measure_reduce_slot += 1;
        self.measurement_slot_to_gate_id.push(gate_id);
    }

    fn encode_measure_collapse(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
    ) {
        if self.pair_count == 0 {
            return;
        }
        let size = std::mem::size_of::<MeasureCollapseParams>() as wgpu::BufferAddress;
        encoder.copy_buffer_to_buffer(
            &resources.measure.collapse_params_staging_buffer,
            self.measure_collapse_slot * size,
            &resources.measure.collapse_params_buffer,
            0,
            size,
        );
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("measure_collapse_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.measure.collapse_pipeline);
            pass.set_bind_group(
                0,
                &resources.measure.collapse_bind_groups[self.in_index],
                &[],
            );
            pass.dispatch_workgroups(self.dispatch_x, 1, 1);
        }
        self.measure_collapse_slot += 1;
        self.in_index = 1 - self.in_index;
    }

    fn encode_eval_condition(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
    ) {
        let size = std::mem::size_of::<EvalConditionParams>() as wgpu::BufferAddress;
        encoder.copy_buffer_to_buffer(
            &resources.measure.eval_condition_params_staging_buffer,
            self.eval_condition_slot * size,
            &resources.measure.eval_condition_params_buffer,
            0,
            size,
        );
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("eval_condition_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.measure.eval_condition_pipeline);
            pass.set_bind_group(0, &resources.measure.eval_condition_bind_group, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        self.eval_condition_slot += 1;
        self.measurement_slot_to_gate_id.push(None);
    }

    fn encode_capture_probability(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
        gate_id: u32,
        span: u32,
    ) {
        let size = std::mem::size_of::<ProbabilityReduceParams>() as wgpu::BufferAddress;
        encoder.copy_buffer_to_buffer(
            &resources.probability.reduce_params_staging_buffer,
            self.probability_slot * size,
            &resources.probability.reduce_params_buffer,
            0,
            size,
        );
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("probability_reduce_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.probability.reduce_pipeline);
            pass.set_bind_group(
                0,
                &resources.probability.reduce_bind_groups[self.in_index],
                &[],
            );
            let outcomes = 1u32 << span;
            let dispatch_x = outcomes.min(256);
            let dispatch_y = outcomes.div_ceil(dispatch_x);
            pass.dispatch_workgroups(dispatch_x, dispatch_y, 1);
        }
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("probability_normalize_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.probability.normalize_pipeline);
            pass.set_bind_group(0, &resources.probability.normalize_bind_group, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        self.probability_slot += 1;
        self.probability_slot_to_gate_id.push(gate_id);
    }

    fn encode_capture_amplitude(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
        gate_id: u32,
    ) {
        let size = std::mem::size_of::<AmplitudeCaptureParams>() as wgpu::BufferAddress;
        encoder.copy_buffer_to_buffer(
            &resources.amplitude.capture_params_staging_buffer,
            self.amplitude_slot * size,
            &resources.amplitude.capture_params_buffer,
            0,
            size,
        );
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("amplitude_capture_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.amplitude.capture_pipeline);
            pass.set_bind_group(
                0,
                &resources.amplitude.capture_bind_groups[self.in_index],
                &[],
            );
            pass.dispatch_workgroups(1, 1, 1);
        }
        self.amplitude_slot += 1;
        self.amplitude_slot_to_gate_id.push(gate_id);
    }

    fn encode_capture_density(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        resources: &StateVectorResources,
        gate_id: u32,
        span: u32,
    ) {
        let size = std::mem::size_of::<DensityCaptureParams>() as wgpu::BufferAddress;
        encoder.copy_buffer_to_buffer(
            &resources.density.capture_params_staging_buffer,
            self.density_slot * size,
            &resources.density.capture_params_buffer,
            0,
            size,
        );
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("density_capture_pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&resources.density.capture_pipeline);
            pass.set_bind_group(
                0,
                &resources.density.capture_bind_groups[self.in_index],
                &[],
            );
            let cells = 1u32 << (span * 2);
            pass.dispatch_workgroups(cells.div_ceil(64), 1, 1);
        }
        self.density_slot += 1;
        self.density_slot_to_gate_id.push(gate_id);
    }
}
