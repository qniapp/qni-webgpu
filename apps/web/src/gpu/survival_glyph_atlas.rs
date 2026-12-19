const GLYPHS: &[u8] = b"0123456789%<>omitsgankep:";
const SURVIVAL_GLYPH_ATLAS_SCALE: u32 = 2;
const CELL_WIDTH: u32 = 10 * SURVIVAL_GLYPH_ATLAS_SCALE;
pub(super) const SURVIVAL_GLYPH_ATLAS_WIDTH: u32 = CELL_WIDTH * GLYPHS.len() as u32;
pub(super) const SURVIVAL_GLYPH_ATLAS_HEIGHT: u32 =
    crate::tailwind::LEADING_5 as u32 * SURVIVAL_GLYPH_ATLAS_SCALE;

const SURVIVAL_GLYPH_ATLAS_BYTES: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/survival_glyph_atlas.bin"));

const _: () = assert!(
    SURVIVAL_GLYPH_ATLAS_BYTES.len()
        == (SURVIVAL_GLYPH_ATLAS_WIDTH * SURVIVAL_GLYPH_ATLAS_HEIGHT) as usize
);

pub(super) fn rasterize_survival_glyph_atlas() -> &'static [u8] {
    SURVIVAL_GLYPH_ATLAS_BYTES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_survival_glyph_has_ink() {
        let atlas = rasterize_survival_glyph_atlas();
        assert!(
            (0..GLYPHS.len()).all(|i| (0..SURVIVAL_GLYPH_ATLAS_HEIGHT).any(|y| {
                (0..CELL_WIDTH).any(|x| {
                    atlas[(y * SURVIVAL_GLYPH_ATLAS_WIDTH + i as u32 * CELL_WIDTH + x) as usize]
                        != 0
                })
            }))
        );
    }
}
