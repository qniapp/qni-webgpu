//! Gate icon drawing facade.
//!
//! The implementation is split by responsibility so visual changes stay
//! small: Bloch rendering, gate body fills, SVG glyphs, resizable-span
//! affordances, and shared viewBox helpers.

mod bloch_display;
mod circuit_block;
mod gate_body;
mod gate_glyphs;
mod sdf_icon;
mod span_resize;
mod svg;
mod svg_icon;

const VIEWBOX: f32 = 48.0;

pub(crate) use bloch_display::draw_bloch_center_dot;
pub(crate) use circuit_block::draw_circuit_block_palette_icon;
pub(crate) use gate_body::{
    conditional_gate_body_shape, draw_density_palette_icon, draw_drag_gate_body, draw_gate_body,
    draw_gate_body_filled, draw_gate_glyph, draw_sample_drag_outline,
    draw_sample_placeholder_tiles,
};
pub(crate) use gate_glyphs::draw_sampled_measurement_icon;
pub(crate) use sdf_icon::set_target_format as set_sdf_target_format;
pub(crate) use span_resize::draw_span_resize_handle;
pub(crate) use svg_icon::{digit_sdf_bytes, DIGIT_SDF_PX_RANGE, DIGIT_SDF_SIZE};
