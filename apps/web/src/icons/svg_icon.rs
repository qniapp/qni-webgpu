use eframe::egui;
use std::collections::HashMap;

#[cfg(test)]
mod tests;

include!(concat!(env!("OUT_DIR"), "/gate_icon_mask.rs"));

const INF_DISTANCE: f32 = 1.0e20;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub(super) enum GateGlyph {
    H,
    X,
    Y,
    Z,
    Plus,
    SqrtX,
    SqrtXDagger,
    SqrtY,
    SqrtYDagger,
    QuarterX,
    QuarterXDagger,
    QuarterY,
    QuarterYDagger,
    S,
    SDagger,
    T,
    TDagger,
    Phase,
    Rx,
    Ry,
    Rz,
    Rxx,
    Ryy,
    Rzz,
    Qft,
    QftDagger,
    Reverse,
    PhaseGradient,
    Digit0,
    Digit1,
}

pub(crate) const DIGIT_SDF_SIZE: usize = RASTER_SIZE;
pub(crate) const DIGIT_SDF_PX_RANGE: f32 = SDF_PX_RANGE;

impl GateGlyph {
    pub(super) const ALL: [Self; 30] = [
        Self::H,
        Self::X,
        Self::Y,
        Self::Z,
        Self::Plus,
        Self::SqrtX,
        Self::SqrtXDagger,
        Self::SqrtY,
        Self::SqrtYDagger,
        Self::QuarterX,
        Self::QuarterXDagger,
        Self::QuarterY,
        Self::QuarterYDagger,
        Self::S,
        Self::SDagger,
        Self::T,
        Self::TDagger,
        Self::Phase,
        Self::Rx,
        Self::Ry,
        Self::Rz,
        Self::Rxx,
        Self::Ryy,
        Self::Rzz,
        Self::Qft,
        Self::QftDagger,
        Self::Reverse,
        Self::PhaseGradient,
        Self::Digit0,
        Self::Digit1,
    ];
}

fn mask_rle(glyph: GateGlyph) -> &'static [u16] {
    match glyph {
        GateGlyph::H => H_MASK_RLE,
        GateGlyph::X => X_MASK_RLE,
        GateGlyph::Y => Y_MASK_RLE,
        GateGlyph::Z => Z_MASK_RLE,
        GateGlyph::Plus => PLUS_MASK_RLE,
        GateGlyph::SqrtX => SQRTX_MASK_RLE,
        GateGlyph::SqrtXDagger => SQRTXDAGGER_MASK_RLE,
        GateGlyph::SqrtY => SQRTY_MASK_RLE,
        GateGlyph::SqrtYDagger => SQRTYDAGGER_MASK_RLE,
        GateGlyph::QuarterX => QUARTERX_MASK_RLE,
        GateGlyph::QuarterXDagger => QUARTERXDAGGER_MASK_RLE,
        GateGlyph::QuarterY => QUARTERY_MASK_RLE,
        GateGlyph::QuarterYDagger => QUARTERYDAGGER_MASK_RLE,
        GateGlyph::S => S_MASK_RLE,
        GateGlyph::SDagger => SDAGGER_MASK_RLE,
        GateGlyph::T => T_MASK_RLE,
        GateGlyph::TDagger => TDAGGER_MASK_RLE,
        GateGlyph::Phase => P_MASK_RLE,
        GateGlyph::Rx => RX_MASK_RLE,
        GateGlyph::Ry => RY_MASK_RLE,
        GateGlyph::Rz => RZ_MASK_RLE,
        GateGlyph::Rxx => RXX_MASK_RLE,
        GateGlyph::Ryy => RYY_MASK_RLE,
        GateGlyph::Rzz => RZZ_MASK_RLE,
        GateGlyph::Qft => QFT_MASK_RLE,
        GateGlyph::QftDagger => QFTDAGGER_MASK_RLE,
        GateGlyph::Reverse => REVERSE_MASK_RLE,
        GateGlyph::PhaseGradient => PHASEGRADIENT_MASK_RLE,
        GateGlyph::Digit0 => DIGIT0_MASK_RLE,
        GateGlyph::Digit1 => DIGIT1_MASK_RLE,
    }
}

fn decode_mask(runs: &[u16]) -> Vec<bool> {
    let mut mask = Vec::with_capacity(RASTER_SIZE * RASTER_SIZE);
    let mut value = false;
    for &run in runs {
        mask.extend(std::iter::repeat_n(value, run as usize));
        value = !value;
    }
    debug_assert_eq!(mask.len(), RASTER_SIZE * RASTER_SIZE);
    mask
}

pub(super) fn build_sdf_bytes(glyph: GateGlyph) -> Vec<u8> {
    let inside = decode_mask(mask_rle(glyph));
    build_sdf_from_mask(&inside, RASTER_SIZE, SDF_PX_RANGE)
}

pub(crate) fn digit_sdf_bytes(digit: u32) -> Vec<u8> {
    match digit {
        0 => build_sdf_bytes(GateGlyph::Digit0),
        1 => build_sdf_bytes(GateGlyph::Digit1),
        _ => panic!("digit SDF only supports 0 and 1"),
    }
}

fn build_sdf_from_mask(inside: &[bool], size: usize, px_range: f32) -> Vec<u8> {
    let inside_distance = distance_to_feature(inside, size, true);
    let outside_distance = distance_to_feature(inside, size, false);
    inside
        .iter()
        .enumerate()
        .map(|(index, is_inside)| {
            let signed = if *is_inside {
                outside_distance[index].sqrt() - 0.5
            } else {
                0.5 - inside_distance[index].sqrt()
            };
            let normalized = (0.5 + signed / px_range).clamp(0.0, 1.0);
            (normalized * 255.0).round() as u8
        })
        .collect()
}

fn distance_to_feature(mask: &[bool], size: usize, feature_value: bool) -> Vec<f32> {
    let mut grid = vec![0.0; size * size];
    for (index, value) in mask.iter().enumerate() {
        grid[index] = if *value == feature_value {
            0.0
        } else {
            INF_DISTANCE
        };
    }

    let mut column = vec![0.0; size];
    let mut distances = vec![0.0; size];
    for x in 0..size {
        for y in 0..size {
            column[y] = grid[y * size + x];
        }
        edt_1d(&column, &mut distances);
        for y in 0..size {
            grid[y * size + x] = distances[y];
        }
    }

    let mut row = vec![0.0; size];
    for y in 0..size {
        let row_start = y * size;
        row.copy_from_slice(&grid[row_start..row_start + size]);
        edt_1d(&row, &mut distances);
        grid[row_start..row_start + size].copy_from_slice(&distances);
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

fn texture_name(glyph: GateGlyph) -> &'static str {
    match glyph {
        GateGlyph::H => "gate-icon-h-png-raster",
        GateGlyph::X => "gate-icon-x-png-raster",
        GateGlyph::Y => "gate-icon-y-png-raster",
        GateGlyph::Z => "gate-icon-z-png-raster",
        GateGlyph::Plus => "gate-icon-plus-png-raster",
        GateGlyph::SqrtX => "gate-icon-sqrtx-png-raster",
        GateGlyph::SqrtXDagger => "gate-icon-sqrtxdagger-png-raster",
        GateGlyph::SqrtY => "gate-icon-sqrty-png-raster",
        GateGlyph::SqrtYDagger => "gate-icon-sqrtydagger-png-raster",
        GateGlyph::QuarterX => "gate-icon-quarterx-png-raster",
        GateGlyph::QuarterXDagger => "gate-icon-quarterxdagger-png-raster",
        GateGlyph::QuarterY => "gate-icon-quartery-png-raster",
        GateGlyph::QuarterYDagger => "gate-icon-quarterydagger-png-raster",
        GateGlyph::S => "gate-icon-s-png-raster",
        GateGlyph::SDagger => "gate-icon-sdagger-png-raster",
        GateGlyph::T => "gate-icon-t-png-raster",
        GateGlyph::TDagger => "gate-icon-tdagger-png-raster",
        GateGlyph::Phase => "gate-icon-phase-png-raster",
        GateGlyph::Rx => "gate-icon-rx-png-raster",
        GateGlyph::Ry => "gate-icon-ry-png-raster",
        GateGlyph::Rz => "gate-icon-rz-png-raster",
        GateGlyph::Rxx => "gate-icon-rxx-png-raster",
        GateGlyph::Ryy => "gate-icon-ryy-png-raster",
        GateGlyph::Rzz => "gate-icon-rzz-png-raster",
        GateGlyph::Qft => "gate-icon-qft-png-raster",
        GateGlyph::QftDagger => "gate-icon-qftdagger-png-raster",
        GateGlyph::Reverse => "gate-icon-reverse-png-raster",
        GateGlyph::PhaseGradient => "gate-icon-phasegradient-png-raster",
        GateGlyph::Digit0 => "gate-icon-digit0-png-raster",
        GateGlyph::Digit1 => "gate-icon-digit1-png-raster",
    }
}

fn texture_id(ctx: &egui::Context, glyph: GateGlyph) -> egui::TextureId {
    let cache_id = egui::Id::new("qni-glyph-textures");
    if let Some(id) = ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<HashMap<GateGlyph, egui::TextureHandle>>(cache_id)
            .get(&glyph)
            .map(egui::TextureHandle::id)
    }) {
        return id;
    }

    let texture = ctx.load_texture(
        texture_name(glyph),
        color_image_from_mask(mask_rle(glyph)),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<HashMap<GateGlyph, egui::TextureHandle>>(cache_id)
            .entry(glyph)
            .or_insert(texture)
            .id()
    })
}

fn color_image_from_mask(runs: &[u16]) -> egui::ColorImage {
    let pixels = decode_mask(runs)
        .into_iter()
        .map(|inside| egui::Color32::from_white_alpha(if inside { 255 } else { 0 }))
        .collect();
    egui::ColorImage::new([RASTER_SIZE, RASTER_SIZE], pixels)
}

pub(super) fn draw_glyph_rotated(
    painter: &egui::Painter,
    rect: egui::Rect,
    color: egui::Color32,
    glyph: GateGlyph,
    rotated_cw: bool,
) {
    if super::sdf_icon::draw_glyph_rotated(painter, rect, color, glyph, rotated_cw) {
        return;
    }

    let tex_id = texture_id(painter.ctx(), glyph);
    if !rotated_cw {
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        painter.add(egui::Shape::image(tex_id, rect, uv, color));
        return;
    }
    let mut mesh = egui::epaint::Mesh::with_texture(tex_id);
    mesh.vertices = vec![
        egui::epaint::Vertex {
            pos: rect.left_top(),
            uv: egui::pos2(0.0, 1.0),
            color,
        },
        egui::epaint::Vertex {
            pos: rect.right_top(),
            uv: egui::pos2(0.0, 0.0),
            color,
        },
        egui::epaint::Vertex {
            pos: rect.right_bottom(),
            uv: egui::pos2(1.0, 0.0),
            color,
        },
        egui::epaint::Vertex {
            pos: rect.left_bottom(),
            uv: egui::pos2(1.0, 1.0),
            color,
        },
    ];
    mesh.indices = vec![0, 1, 2, 0, 2, 3];
    painter.add(egui::Shape::mesh(mesh));
}
