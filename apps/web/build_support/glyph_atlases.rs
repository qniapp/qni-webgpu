//! Pre-rasterizes the small static Geist Mono glyph atlases at build time so
//! `ab_glyph` and `ttf-parser` do not need to be linked into the runtime wasm.
//!
//! The popup numeric glyph atlas is encoded as a per-cell signed distance field
//! (SDF) at 4x logical resolution so GPU-drawn values stay razor-sharp on 1x,
//! 2x Retina, and zoomed displays alike.

use std::fs;
use std::path::Path;

use ab_glyph::{Font as _, ScaleFont as _};

const POPUP_GLYPH_ATLAS_SCALE: u32 = 4;
const POPUP_GLYPH_CELL_W: u32 = 9 * POPUP_GLYPH_ATLAS_SCALE;
const POPUP_GLYPH_CELL_H: u32 = 16 * POPUP_GLYPH_ATLAS_SCALE;
const POPUP_SDF_PX_RANGE: f32 = 8.0;
const POPUP_GLYPHS: [char; 20] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '+', '−', 'i', '%', '°', 'd', 'B', '∞',
    '—',
];
const POPUP_GLYPH_PX_SCALE: f32 = 14.4 * POPUP_GLYPH_ATLAS_SCALE as f32;

const SURVIVAL_GLYPH_ATLAS_SCALE: u32 = 2;
const SURVIVAL_GLYPHS: &[u8] = b"0123456789%<>omitsgankep:";
const SURVIVAL_CELL_WIDTH: u32 = 10 * SURVIVAL_GLYPH_ATLAS_SCALE;
const SURVIVAL_ATLAS_HEIGHT: u32 = 20 * SURVIVAL_GLYPH_ATLAS_SCALE; // tailwind::LEADING_5 * scale
const SURVIVAL_PX_SCALE: f32 = 14.0 * 1.2 * SURVIVAL_GLYPH_ATLAS_SCALE as f32; // tailwind::TEXT_SM * 1.2 * scale

const INF_DISTANCE: f32 = 1.0e20;
const EDGE_ALPHA: u8 = 128;

pub fn generate(manifest_dir: &Path, out_dir: &Path) {
    let font_path = manifest_dir.join("assets/subsets/GeistMono-Regular.ttf");
    println!("cargo:rerun-if-changed={}", font_path.display());
    let font_bytes = fs::read(&font_path).unwrap_or_else(|error| {
        panic!("failed to read {}: {error}", font_path.display());
    });
    let font = ab_glyph::FontRef::try_from_slice(&font_bytes)
        .expect("Geist Mono Regular bytes should parse as a TTF");

    let popup = rasterize_popup_sdf(&font);
    fs::write(out_dir.join("popup_glyph_atlas.bin"), popup).expect("write popup glyph atlas");

    let survival = rasterize_survival(&font);
    fs::write(out_dir.join("survival_glyph_atlas.bin"), survival)
        .expect("write survival glyph atlas");
}

fn rasterize_popup_sdf(font: &ab_glyph::FontRef<'_>) -> Vec<u8> {
    let cell_w = POPUP_GLYPH_CELL_W as usize;
    let cell_h = POPUP_GLYPH_CELL_H as usize;
    let atlas_w = cell_w * POPUP_GLYPHS.len();
    let scale = ab_glyph::PxScale::from(POPUP_GLYPH_PX_SCALE);
    let scaled = font.as_scaled(scale);

    let mut atlas = vec![0u8; atlas_w * cell_h];
    for (cell_index, ch) in POPUP_GLYPHS.iter().enumerate() {
        let mut cell_alpha = vec![0u8; cell_w * cell_h];
        let glyph = font.glyph_id(*ch).with_scale_and_position(
            scale,
            ab_glyph::Point {
                x: 0.0,
                y: scaled.ascent(),
            },
        );
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            let glyph_w = bounds.width().ceil() as u32;
            let origin_x = POPUP_GLYPH_CELL_W.saturating_sub(glyph_w) / 2;
            let origin_y = bounds.min.y.max(0.0) as u32;
            outlined.draw(|gx, gy, alpha| {
                let px = (origin_x + gx) as usize;
                let py = (origin_y + gy) as usize;
                if px < cell_w && py < cell_h {
                    cell_alpha[py * cell_w + px] = (alpha.clamp(0.0, 1.0) * 255.0) as u8;
                }
            });
        }
        let sdf = build_rect_sdf(&cell_alpha, cell_w, cell_h, POPUP_SDF_PX_RANGE);
        let x0 = cell_index * cell_w;
        for y in 0..cell_h {
            atlas[y * atlas_w + x0..y * atlas_w + x0 + cell_w]
                .copy_from_slice(&sdf[y * cell_w..(y + 1) * cell_w]);
        }
    }
    atlas
}

fn build_rect_sdf(alpha: &[u8], width: usize, height: usize, px_range: f32) -> Vec<u8> {
    let inside: Vec<bool> = alpha.iter().map(|&v| v >= EDGE_ALPHA).collect();
    let inside_dist = distance_to_feature_rect(&inside, width, height, true);
    let outside_dist = distance_to_feature_rect(&inside, width, height, false);
    inside
        .iter()
        .enumerate()
        .map(|(i, &is_inside)| {
            let signed = if is_inside {
                outside_dist[i].sqrt() - 0.5
            } else {
                0.5 - inside_dist[i].sqrt()
            };
            let normalized = (0.5 + signed / px_range).clamp(0.0, 1.0);
            (normalized * 255.0).round() as u8
        })
        .collect()
}

fn distance_to_feature_rect(
    mask: &[bool],
    width: usize,
    height: usize,
    feature_value: bool,
) -> Vec<f32> {
    let mut grid = vec![0.0; width * height];
    for (i, &v) in mask.iter().enumerate() {
        grid[i] = if v == feature_value {
            0.0
        } else {
            INF_DISTANCE
        };
    }

    let mut column = vec![0.0; height];
    let mut col_out = vec![0.0; height];
    for x in 0..width {
        for y in 0..height {
            column[y] = grid[y * width + x];
        }
        edt_1d(&column, &mut col_out);
        for y in 0..height {
            grid[y * width + x] = col_out[y];
        }
    }

    let mut row = vec![0.0; width];
    let mut row_out = vec![0.0; width];
    for y in 0..height {
        let start = y * width;
        row.copy_from_slice(&grid[start..start + width]);
        edt_1d(&row, &mut row_out);
        grid[start..start + width].copy_from_slice(&row_out);
    }
    grid
}

fn edt_1d(input: &[f32], output: &mut [f32]) {
    let n = input.len();
    let mut v = vec![0usize; n];
    let mut z = vec![0.0f32; n + 1];
    let mut k = 0usize;
    v[0] = 0;
    z[0] = f32::NEG_INFINITY;
    z[1] = f32::INFINITY;

    for q in 1..n {
        let mut s = intersection(input, q, v[k]);
        while s <= z[k] {
            k -= 1;
            s = intersection(input, q, v[k]);
        }
        k += 1;
        v[k] = q;
        z[k] = s;
        z[k + 1] = f32::INFINITY;
    }

    k = 0;
    for (q, value) in output.iter_mut().enumerate() {
        while z[k + 1] < q as f32 {
            k += 1;
        }
        let dx = q as f32 - v[k] as f32;
        *value = dx * dx + input[v[k]];
    }
}

fn intersection(input: &[f32], q: usize, vk: usize) -> f32 {
    ((input[q] + (q * q) as f32) - (input[vk] + (vk * vk) as f32))
        / (2.0 * q as f32 - 2.0 * vk as f32)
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
