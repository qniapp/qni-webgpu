use eframe::wgpu;

use super::super::super::params::{EvalConditionParams, MAX_MEASUREMENT_SLOTS};
use super::super::super::shaders::EVAL_CONDITION_SHADER;

pub(super) struct EvalConditionResources {
    pub(super) pipeline: wgpu::ComputePipeline,
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) params_buffer: wgpu::Buffer,
    pub(super) params_staging_buffer: wgpu::Buffer,
}

pub(super) fn build(device: &wgpu::Device, aux_buffer: &wgpu::Buffer) -> EvalConditionResources {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("eval_condition"),
        source: wgpu::ShaderSource::Wgsl(EVAL_CONDITION_SHADER.into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("eval_condition_layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("eval_condition_pipeline_layout"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("eval_condition_pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });
    let params_size = std::mem::size_of::<EvalConditionParams>() as wgpu::BufferAddress;
    let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("eval_condition_params"),
        size: params_size,
        usage: wgpu::BufferUsages::UNIFORM
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let params_staging_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("eval_condition_params_staging"),
        size: params_size * (MAX_MEASUREMENT_SLOTS as wgpu::BufferAddress),
        usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("eval_condition_bind_group"),
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: aux_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: params_buffer.as_entire_binding(),
            },
        ],
    });

    EvalConditionResources {
        pipeline,
        bind_group,
        params_buffer,
        params_staging_buffer,
    }
}
