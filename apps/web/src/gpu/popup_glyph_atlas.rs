/// Logical CSS cell dimensions used by WGSL layout math.
pub(crate) const POPUP_GLYPH_CELL_W: u32 = 9;
pub(crate) const POPUP_GLYPH_CELL_H: u32 = 16;
/// Rasterization supersampling factor for the per-cell SDF atlas so GPU-drawn
/// numeric values stay razor-sharp on 1x, 2x Retina, and zoomed displays.
const POPUP_GLYPH_ATLAS_SCALE: u32 = 4;
pub(super) const POPUP_GLYPH_COUNT: u32 = 20;
pub(super) const POPUP_GLYPH_ATLAS_WIDTH: u32 =
    POPUP_GLYPH_CELL_W * POPUP_GLYPH_ATLAS_SCALE * POPUP_GLYPH_COUNT;
pub(super) const POPUP_GLYPH_ATLAS_HEIGHT: u32 = POPUP_GLYPH_CELL_H * POPUP_GLYPH_ATLAS_SCALE;

#[cfg(test)]
pub(super) const POPUP_GLYPHS: [char; 20] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '+', '−', 'i', '%', '°', 'd', 'B', '∞',
    '—',
];

const POPUP_GLYPH_ATLAS_BYTES: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/popup_glyph_atlas.bin"));

const _: () = assert!(
    POPUP_GLYPH_ATLAS_BYTES.len() == (POPUP_GLYPH_ATLAS_WIDTH * POPUP_GLYPH_ATLAS_HEIGHT) as usize
);

pub(super) fn rasterize_popup_glyph_atlas() -> &'static [u8] {
    POPUP_GLYPH_ATLAS_BYTES
}

#[cfg(test)]
mod tests {
    use super::*;

    const ATLAS_CELL_W: u32 = POPUP_GLYPH_CELL_W * POPUP_GLYPH_ATLAS_SCALE;

    #[test]
    fn shader_glyph_counts_match_atlas() {
        let declaration = format!("const GLYPH_COUNT: u32 = {POPUP_GLYPH_COUNT}u;");
        let shaders = [
            include_str!("shaders/popup_value.wgsl"),
            include_str!("shaders/bloch_popup_value.wgsl"),
            include_str!("shaders/amplitude_popup_value.wgsl"),
            include_str!("shaders/probability_popup_value.wgsl"),
            include_str!("shaders/probability_render.wgsl"),
        ];
        assert!(shaders.iter().all(|shader| shader.contains(&declaration)));
    }

    #[test]
    fn amplitude_shader_cell_dimensions_match_atlas() {
        let shader = include_str!("shaders/amplitude_popup_value.wgsl");
        let w_decl = format!("const GLYPH_CELL_W: u32 = {ATLAS_CELL_W}u;");
        let h_decl = format!("const GLYPH_CELL_H: u32 = {POPUP_GLYPH_ATLAS_HEIGHT}u;");
        assert!(shader.contains(&w_decl) && shader.contains(&h_decl));
    }

    #[test]
    fn sampler_shaders_sdf_cell_dimensions_match_atlas() {
        let expected = format!("vec2<f32>({ATLAS_CELL_W}.0, {POPUP_GLYPH_ATLAS_HEIGHT}.0)");
        let shaders = [
            include_str!("shaders/popup_value.wgsl"),
            include_str!("shaders/bloch_popup_value.wgsl"),
            include_str!("shaders/probability_popup_value.wgsl"),
            include_str!("shaders/probability_render.wgsl"),
        ];
        assert!(shaders.iter().all(|shader| shader.contains(&expected)));
    }

    #[test]
    fn atlas_contains_smooth_sdf_gradient_values() {
        let atlas = rasterize_popup_glyph_atlas();
        assert!(atlas.iter().any(|&v| (1..=254).contains(&v)));
    }

    #[test]
    fn atlas_buffer_length_matches_dimensions() {
        let atlas = rasterize_popup_glyph_atlas();
        assert_eq!(
            atlas.len() as u32,
            POPUP_GLYPH_ATLAS_WIDTH * POPUP_GLYPH_ATLAS_HEIGHT
        );
    }

    #[test]
    fn every_glyph_cell_has_ink() {
        let atlas = rasterize_popup_glyph_atlas();
        let cell_w = POPUP_GLYPH_CELL_W * POPUP_GLYPH_ATLAS_SCALE;
        for (i, ch) in POPUP_GLYPHS.iter().enumerate() {
            let cell_x0 = i as u32 * cell_w;
            let mut nonzero_pixels = 0u32;
            for y in 0..POPUP_GLYPH_ATLAS_HEIGHT {
                for x in cell_x0..(cell_x0 + cell_w) {
                    if atlas[(y * POPUP_GLYPH_ATLAS_WIDTH + x) as usize] >= 128 {
                        nonzero_pixels += 1;
                    }
                }
            }
            assert!(
                nonzero_pixels > 0,
                "glyph #{i} ('{ch}') rasterised to all zeroes — \
                 font may be missing the codepoint or PxScale is wrong"
            );
        }
    }

    #[test]
    fn cells_do_not_overlap_horizontally() {
        let atlas = rasterize_popup_glyph_atlas();
        let cell_w = POPUP_GLYPH_CELL_W * POPUP_GLYPH_ATLAS_SCALE;
        for boundary in 1..POPUP_GLYPH_COUNT {
            let last_col_of_prev = boundary * cell_w - 1;
            let first_col_of_next = boundary * cell_w;
            for y in 0..POPUP_GLYPH_ATLAS_HEIGHT {
                let prev_px = atlas[(y * POPUP_GLYPH_ATLAS_WIDTH + last_col_of_prev) as usize];
                let next_px = atlas[(y * POPUP_GLYPH_ATLAS_WIDTH + first_col_of_next) as usize];
                assert!(
                    prev_px < 128 && next_px < 128,
                    "glyph cell {} bleeds into cell {} at y={y}: \
                     prev_px={prev_px}, next_px={next_px}",
                    boundary - 1,
                    boundary,
                );
            }
        }
    }
}
