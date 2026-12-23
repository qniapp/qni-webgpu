mod buffers;
mod collapse;
mod eval_condition;
mod reduce;

use eframe::wgpu;

use super::common::Common;

pub(crate) struct MeasureResources {
    pub reduce_pipeline: wgpu::ComputePipeline,
    pub reduce_bind_groups: [wgpu::BindGroup; 2],
    pub reduce_params_buffer: wgpu::Buffer,
    pub reduce_params_staging_buffer: wgpu::Buffer,

    pub collapse_pipeline: wgpu::ComputePipeline,
    pub collapse_bind_groups: [wgpu::BindGroup; 2],
    pub collapse_params_buffer: wgpu::Buffer,
    pub collapse_params_staging_buffer: wgpu::Buffer,

    pub eval_condition_pipeline: wgpu::ComputePipeline,
    pub eval_condition_bind_group: wgpu::BindGroup,
    pub eval_condition_params_buffer: wgpu::Buffer,
    pub eval_condition_params_staging_buffer: wgpu::Buffer,

    pub aux_buffer: wgpu::Buffer,
}

impl MeasureResources {
    pub(super) fn build(device: &wgpu::Device, common: &Common) -> Self {
        let aux_buffer = buffers::create_aux_buffer(device);
        let reduce = reduce::build(device, common, &aux_buffer);
        let collapse = collapse::build(device, common, &aux_buffer);
        let eval_condition = eval_condition::build(device, &aux_buffer);

        Self {
            reduce_pipeline: reduce.pipeline,
            reduce_bind_groups: reduce.bind_groups,
            reduce_params_buffer: reduce.params_buffer,
            reduce_params_staging_buffer: reduce.params_staging_buffer,
            collapse_pipeline: collapse.pipeline,
            collapse_bind_groups: collapse.bind_groups,
            collapse_params_buffer: collapse.params_buffer,
            collapse_params_staging_buffer: collapse.params_staging_buffer,
            eval_condition_pipeline: eval_condition.pipeline,
            eval_condition_bind_group: eval_condition.bind_group,
            eval_condition_params_buffer: eval_condition.params_buffer,
            eval_condition_params_staging_buffer: eval_condition.params_staging_buffer,
            aux_buffer,
        }
    }
}
