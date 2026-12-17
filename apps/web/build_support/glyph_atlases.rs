//! Pre-rasterizes the small static Geist Mono glyph atlases at build time so
//! `ab_glyph` and `ttf-parser` do not need to be linked into the runtime wasm.

use std::fs;
use std::path::Path;

use ab_glyph::{Font as _, ScaleFont as _};

const POPUP_GLYPH_CELL_W: u32 = 9;
const POPUP_GLYPH_CELL_H: u32 = 16;
const POPUP_GLYPHS: [char; 20] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '+', '−', 'i', '%', '°', 'd', 'B', '∞',
    '—',
];
const POPUP_GLYPH_PX_SCALE: f32 = 14.4;

const SURVIVAL_GLYPHS: &[u8] = b"0123456789%<>omitsgankep:";
const SURVIVAL_CELL_WIDTH: u32 = 10;
const SURVIVAL_ATLAS_HEIGHT: u32 = 20; // tailwind::LEADING_5
const SURVIVAL_PX_SCALE: f32 = 14.0 * 1.2; // tailwind::TEXT_SM * 1.2

pub fn generate(manifest_dir: &Path, out_dir: &Path) {
    let font_path = manifest_dir.join("assets/subsets/GeistMono-Regular.ttf");
    println!("cargo:rerun-if-changed={}", font_path.display());
    let font_bytes = fs::read(&font_path).unwrap_or_else(|error| {
        panic!("failed to read {}: {error}", font_path.display());
    });
    let font = ab_glyph::FontRef::try_from_slice(&font_bytes)
        .expect("Geist Mono Regular bytes should parse as a TTF");

    let popup = rasterize_popup(&font);
    fs::write(out_dir.join("popup_glyph_atlas.bin"), popup).expect("write popup glyph atlas");

    let survival = rasterize_survival(&font);
    fs::write(out_dir.join("survival_glyph_atlas.bin"), survival)
        .expect("write survival glyph atlas");
}

fn rasterize_popup(font: &ab_glyph::FontRef<'_>) -> Vec<u8> {
    let width = POPUP_GLYPH_CELL_W * POPUP_GLYPHS.len() as u32;
    let height = POPUP_GLYPH_CELL_H;
    let scale = ab_glyph::PxScale::from(POPUP_GLYPH_PX_SCALE);
    let scaled = font.as_scaled(scale);

    let mut atlas = vec![0u8; (width * height) as usize];
    for (cell_index, ch) in POPUP_GLYPHS.iter().enumerate() {
        let glyph = font.glyph_id(*ch).with_scale_and_position(
            scale,
            ab_glyph::Point {
                x: 0.0,
                y: scaled.ascent(),
            },
        );
        let Some(outlined) = font.outline_glyph(glyph) else {
            continue;
        };
        let bounds = outlined.px_bounds();
        let glyph_w = bounds.width().ceil() as u32;
        let cell_origin_x =
            cell_index as u32 * POPUP_GLYPH_CELL_W + POPUP_GLYPH_CELL_W.saturating_sub(glyph_w) / 2;
        let cell_origin_y = bounds.min.y.max(0.0) as u32;
        outlined.draw(|gx, gy, alpha| {
            let px = cell_origin_x + gx;
            let py = cell_origin_y + gy;
            if px < width && py < height {
                atlas[(py * width + px) as usize] = (alpha.clamp(0.0, 1.0) * 255.0) as u8;
            }
        });
    }
    atlas
}

fn rasterize_survival(font: &ab_glyph::FontRef<'_>) -> Vec<u8> {
    let width = SURVIVAL_CELL_WIDTH * SURVIVAL_GLYPHS.len() as u32;
    let height = SURVIVAL_ATLAS_HEIGHT;
    let scale = ab_glyph::PxScale::from(SURVIVAL_PX_SCALE);
    let scaled = font.as_scaled(scale);

    let mut atlas = vec![0u8; (width * height) as usize];
    for (i, ch) in SURVIVAL_GLYPHS.iter().enumerate() {
        let glyph = font.glyph_id(*ch as char).with_scale_and_position(
            scale,
            ab_glyph::Point {
                x: 0.0,
                y: scaled.ascent(),
            },
        );
        let Some(outlined) = font.outline_glyph(glyph) else {
            continue;
        };
        let bounds = outlined.px_bounds();
        let x = i as u32 * SURVIVAL_CELL_WIDTH
            + SURVIVAL_CELL_WIDTH.saturating_sub(bounds.width().ceil() as u32) / 2;
        let y = bounds.min.y.max(0.0) as u32;
        outlined.draw(|gx, gy, alpha| {
            let px = x + gx;
            let py = y + gy;
            if px < (i as u32 + 1) * SURVIVAL_CELL_WIDTH && py < height {
                atlas[(py * width + px) as usize] = (alpha * 255.0) as u8;
            }
        });
    }
    atlas
}
