use eframe::egui;

use crate::colors::{lerp_color, with_alpha, Colors};
use crate::constants::{GATE_SIZE, LINE_GAP};
use crate::gates::GateKind;
use crate::tailwind::STROKE_2;

use super::gate_glyphs::draw_gate_icon;
use super::gate_painter::GatePainter;

const PROBABILITY_PREVIEW_BAR_WIDTHS: [f32; 4] = [0.30, 0.75, 0.55, 0.20];

fn gate_painter_and_rect<'a>(
    painter: &'a egui::Painter,
    gate_rect: egui::Rect,
    rotated_cw: bool,
) -> (GatePainter<'a>, egui::Rect) {
    if rotated_cw {
        let local_rect = egui::Rect::from_center_size(
            gate_rect.center(),
            egui::vec2(gate_rect.height(), gate_rect.width()),
        );
        (
            GatePainter::rotated_cw(painter, gate_rect.center()),
            local_rect,
        )
    } else {
        (GatePainter::new(painter), gate_rect)
    }
}

pub(crate) fn draw_gate_body(
    painter: &egui::Painter,
    gate_rect: egui::Rect,
    kind: GateKind,
    colors: &Colors,
) {
    draw_gate_body_rotated(painter, gate_rect, kind, colors, false);
}

pub(crate) fn draw_gate_body_rotated(
    painter: &egui::Painter,
    gate_rect: egui::Rect,
    kind: GateKind,
    colors: &Colors,
    rotated_cw: bool,
) {
    let (gate_painter, local_rect) = gate_painter_and_rect(painter, gate_rect, rotated_cw);
    draw_gate_body_with_fill(
        &gate_painter,
        local_rect,
        kind,
        colors,
        colors.gate_fill(kind),
        false,
    );
}

pub(crate) fn draw_gate_body_filled_rotated(
    painter: &egui::Painter,
    gate_rect: egui::Rect,
    kind: GateKind,
    colors: &Colors,
    fill: egui::Color32,
    rotated_cw: bool,
) {
    let (gate_painter, local_rect) = gate_painter_and_rect(painter, gate_rect, rotated_cw);
    draw_gate_body_with_fill(&gate_painter, local_rect, kind, colors, fill, false);
}

pub(crate) fn conditional_gate_body_shape(gate_rect: egui::Rect, kind: GateKind) -> (f32, f32) {
    let half_size = gate_rect.width().min(gate_rect.height()) / 2.0;
    let corner_radius = if kind == GateKind::X {
        half_size
    } else {
        GATE_CORNER_RADIUS as f32
    };
    (half_size, corner_radius)
}

pub(crate) fn draw_gate_glyph_rotated(
    painter: &egui::Painter,
    gate_rect: egui::Rect,
    kind: GateKind,
    colors: &Colors,
    rotated_cw: bool,
) {
    let (gate_painter, local_rect) = gate_painter_and_rect(painter, gate_rect, rotated_cw);
    let fill = colors.gate_fill(kind);
    draw_gate_icon_colored(&gate_painter, local_rect, kind, colors, fill, false);
    draw_gate_corner_badge(&gate_painter, local_rect, kind, fill, colors);
}

const GATE_CORNER_RADIUS: u8 = 6;
const SAMPLE_TILE_HALO: f32 = 2.0;

pub(crate) fn draw_drag_gate_body(
    painter: &egui::Painter,
    gate_rect: egui::Rect,
    kind: GateKind,
    colors: &Colors,
) {
    draw_drag_gate_body_rotated(painter, gate_rect, kind, colors, false);
}

pub(crate) fn draw_drag_gate_body_rotated(
    painter: &egui::Painter,
    gate_rect: egui::Rect,
    kind: GateKind,
    colors: &Colors,
    rotated_cw: bool,
) {
    let (gate_painter, local_rect) = gate_painter_and_rect(painter, gate_rect, rotated_cw);
    draw_gate_body_with_fill(
        &gate_painter,
        local_rect,
        kind,
        colors,
        colors.drag_fill,
        true,
    );
}

fn draw_gate_body_with_fill(
    painter: &GatePainter<'_>,
    gate_rect: egui::Rect,
    kind: GateKind,
    colors: &Colors,
    fill: egui::Color32,
    grabbed: bool,
) {
    if grabbed && is_frameless(kind) {
        painter.rect_filled(
            gate_rect,
            egui::CornerRadius::same(GATE_CORNER_RADIUS),
            fill,
        );
    }
    if matches!(
        kind,
        GateKind::ZDetectControlReset
            | GateKind::XDetectControlReset
            | GateKind::YDetectControlReset
    ) {
        let color = if grabbed { colors.label } else { fill };
        draw_gate_icon(painter, gate_rect, kind, color, colors, grabbed);
        return;
    }
    if kind == GateKind::X {
        let radius = gate_rect.width().min(gate_rect.height()) / 2.0;
        painter.circle_filled(gate_rect.center(), radius, fill);
    } else if kind == GateKind::SampleDisplay {
        draw_sample_palette_icon(painter.raw(), painter.rect(gate_rect), colors);
        return;
    } else if kind == GateKind::ProbabilityDisplay {
        let background = if grabbed { fill } else { colors.surface };
        draw_probability_preview_body(painter.raw(), painter.rect(gate_rect), colors, background);
        return;
    } else if kind == GateKind::AmplitudeDisplay {
        let background = if grabbed { fill } else { colors.surface };
        draw_amplitude_preview_body(painter.raw(), painter.rect(gate_rect), colors, background);
        return;
    } else if kind == GateKind::DensityMatrixDisplay {
        let background = if grabbed { fill } else { colors.surface };
        draw_density_preview_body(painter.raw(), painter.rect(gate_rect), colors, background);
        return;
    } else if kind == GateKind::Phase {
        let radius = gate_rect.width().min(gate_rect.height()) / 2.0;
        painter.circle_filled(gate_rect.center(), radius, fill);
    } else if matches!(
        kind,
        GateKind::QftGate
            | GateKind::QftDaggerGate
            | GateKind::ReverseBits
            | GateKind::PhaseGradient
            | GateKind::Increment
            | GateKind::Decrement
    ) {
        painter.rect_filled(gate_rect, egui::CornerRadius::same(6), fill);
        let cx = gate_rect.center().x;
        let cy = gate_rect.center().y;
        let half = GATE_SIZE * 0.5;
        let icon_rect = egui::Rect::from_min_max(
            egui::pos2(cx - half, cy - half),
            egui::pos2(cx + half, cy + half),
        );
        draw_gate_icon(painter, icon_rect, kind, colors.label, colors, grabbed);
        draw_gate_corner_badge(painter, gate_rect, kind, fill, colors);
        return;
    } else if kind == GateKind::BlochDisplay {
        let radius = gate_rect.width().min(gate_rect.height()) * 0.5 - 1.0;
        let outline = if grabbed {
            egui::Stroke::new(STROKE_2, fill)
        } else {
            egui::Stroke::new(1.5_f32, colors.bloch_sphere_lines)
        };
        painter.circle_filled(gate_rect.center(), radius, colors.bloch_sphere_bg);
        painter.circle_stroke(gate_rect.center(), radius, outline);
    } else if !is_frameless(kind) {
        painter.rect_filled(
            gate_rect,
            egui::CornerRadius::same(GATE_CORNER_RADIUS),
            fill,
        );
    }
    draw_gate_icon_colored(painter, gate_rect, kind, colors, fill, grabbed);
    draw_gate_corner_badge(painter, gate_rect, kind, fill, colors);
}

struct CornerBadge {
    label: &'static str,
    negative: bool,
    dagger: bool,
}

fn corner_badge(kind: GateKind) -> Option<CornerBadge> {
    match kind {
        GateKind::SqrtX | GateKind::SqrtY => Some(CornerBadge {
            label: "½",
            negative: false,
            dagger: false,
        }),
        GateKind::SqrtXDagger | GateKind::SqrtYDagger => Some(CornerBadge {
            label: "½",
            negative: true,
            dagger: false,
        }),
        GateKind::QuarterX | GateKind::QuarterY => Some(CornerBadge {
            label: "¼",
            negative: false,
            dagger: false,
        }),
        GateKind::QuarterXDagger | GateKind::QuarterYDagger => Some(CornerBadge {
            label: "¼",
            negative: true,
            dagger: false,
        }),
        GateKind::SDagger | GateKind::TDagger | GateKind::QftDaggerGate => Some(CornerBadge {
            label: "†",
            negative: false,
            dagger: true,
        }),
        _ => None,
    }
}

fn draw_gate_corner_badge(
    painter: &GatePainter<'_>,
    gate_rect: egui::Rect,
    kind: GateKind,
    fill: egui::Color32,
    colors: &Colors,
) {
    let Some(badge) = corner_badge(kind) else {
        return;
    };
    let scale = gate_rect.width().min(gate_rect.height()) / GATE_SIZE;
    let overhang = 3.0 * scale;
    let height = 20.0 * scale;
    let width = if badge.negative {
        22.0 * scale
    } else {
        20.0 * scale
    };
    let chip_rect = egui::Rect::from_min_max(
        egui::pos2(
            gate_rect.max.x + overhang - width,
            gate_rect.min.y - overhang,
        ),
        egui::pos2(
            gate_rect.max.x + overhang,
            gate_rect.min.y - overhang + height,
        ),
    );
    let halo = 2.0 * scale;
    painter.rect_filled(
        chip_rect.expand(halo),
        egui::CornerRadius::same((12.0 * scale).round() as u8),
        colors.surface,
    );
    painter.rect_filled(
        chip_rect,
        egui::CornerRadius::same((10.0 * scale).round() as u8),
        fill,
    );
    let (font_size, y_nudge) = if badge.dagger {
        (18.0 * scale, -scale)
    } else {
        (16.0 * scale, -0.5 * scale)
    };
    if badge.negative {
        let minus_y = chip_rect.center().y;
        painter.line_segment(
            [
                egui::pos2(chip_rect.min.x + 2.5 * scale, minus_y),
                egui::pos2(chip_rect.min.x + 6.5 * scale, minus_y),
            ],
            egui::Stroke::new(1.6 * scale, colors.label),
        );
        painter.text(
            chip_rect.center() + egui::vec2(3.0 * scale, y_nudge),
            egui::Align2::CENTER_CENTER,
            badge.label,
            egui::FontId::new(font_size, egui::FontFamily::Name("geist-medium".into())),
            colors.label,
        );
    } else {
        painter.text(
            chip_rect.center() + egui::vec2(0.0, y_nudge),
            egui::Align2::CENTER_CENTER,
            badge.label,
            egui::FontId::new(font_size, egui::FontFamily::Name("geist-medium".into())),
            colors.label,
        );
    }
}

fn is_frameless(kind: GateKind) -> bool {
    matches!(
        kind,
        GateKind::Control
            | GateKind::AntiControl
            | GateKind::XControl
            | GateKind::XAntiControl
            | GateKind::YControl
            | GateKind::YAntiControl
            | GateKind::Swap
            | GateKind::Spacer
            | GateKind::ZDetectControlReset
            | GateKind::XDetectControlReset
            | GateKind::YDetectControlReset
    ) || kind.is_write()
        || kind.is_sampled_measurement()
        || kind.is_postselection()
}

fn draw_gate_icon_colored(
    painter: &GatePainter<'_>,
    gate_rect: egui::Rect,
    kind: GateKind,
    colors: &Colors,
    fill: egui::Color32,
    grabbed: bool,
) {
    let icon_color = if grabbed && is_frameless(kind) {
        if kind.is_write() || kind.is_sampled_measurement() || kind.is_postselection() {
            colors.drag_accent
        } else {
            colors.label
        }
    } else if matches!(
        kind,
        GateKind::Control
            | GateKind::AntiControl
            | GateKind::XControl
            | GateKind::XAntiControl
            | GateKind::YControl
            | GateKind::YAntiControl
            | GateKind::Swap
    ) {
        fill
    } else if kind == GateKind::BlochDisplay {
        colors.bloch_sphere_lines
    } else if kind.is_sampled_measurement() {
        colors.semantic_intermediate
    } else if kind == GateKind::Spacer {
        colors.spacer_dots
    } else if kind.is_write() || kind.is_postselection() {
        colors.semantic_disabled
    } else {
        colors.label
    };
    draw_gate_icon(painter, gate_rect, kind, icon_color, colors, grabbed);
}

pub(crate) fn draw_sample_drag_outline(
    painter: &egui::Painter,
    body_rect: egui::Rect,
    colors: &Colors,
) {
    painter.rect_stroke(
        body_rect,
        egui::CornerRadius::same(GATE_CORNER_RADIUS),
        egui::Stroke::new(STROKE_2, colors.drag_fill),
        egui::StrokeKind::Outside,
    );
}

pub(crate) fn draw_sample_placeholder_tiles(
    painter: &egui::Painter,
    body_rect: egui::Rect,
    colors: &Colors,
) {
    let tile = egui::vec2(body_rect.width(), body_rect.width());
    let mut center = body_rect.center_top() + egui::vec2(0.0, body_rect.width() * 0.5);
    while center.y < body_rect.bottom() {
        draw_sample_tile(
            painter,
            egui::Rect::from_center_size(center, tile),
            false,
            colors,
        );
        center.y += LINE_GAP;
    }
}

fn draw_sample_palette_icon(painter: &egui::Painter, rect: egui::Rect, colors: &Colors) {
    let size = rect.width().min(rect.height()) - 2.0 * SAMPLE_TILE_HALO;
    let tile = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(size));
    draw_sample_tile(painter, tile, true, colors);
}

fn draw_sample_tile(painter: &egui::Painter, tile: egui::Rect, lit: bool, colors: &Colors) {
    let corner =
        |inset: f32| egui::CornerRadius::same((tile.width() * 0.15 - inset).max(0.0).round() as u8);
    if !lit {
        painter.rect_filled(tile, corner(0.0), colors.sample_off_edge);
        painter.rect_filled(tile.shrink(1.0), corner(1.0), colors.sample_off_fill);
        return;
    }
    for (expand, alpha) in [(SAMPLE_TILE_HALO, 60), (1.0, 120)] {
        painter.rect_filled(
            tile.expand(expand),
            corner(-expand),
            with_alpha(colors.sample_on_glow, alpha),
        );
    }
    painter.rect_filled(tile, corner(0.0), colors.sample_on_glow);
    painter.rect_filled(tile.shrink(1.0), corner(1.0), colors.sample_on_fill);
    let core_radius = tile.width() * 0.3;
    for step in 1..=3 {
        let t = step as f32 / 3.0;
        painter.circle_filled(
            tile.center(),
            core_radius * (1.4 - 0.4 * t),
            lerp_color(colors.sample_on_fill, colors.sample_on_core, t),
        );
    }
}

fn draw_amplitude_preview_body(
    painter: &egui::Painter,
    rect: egui::Rect,
    colors: &Colors,
    background: egui::Color32,
) {
    painter.rect_filled(rect, egui::CornerRadius::ZERO, background);

    if (rect.width() - rect.height()).abs() <= 1.0
        && rect.width() <= crate::constants::CAROUSEL_GATE_SIZE + 1.0
    {
        draw_amplitude_palette_icon(painter, rect, colors);
        return;
    }

    painter.rect_stroke(
        rect,
        egui::CornerRadius::ZERO,
        egui::Stroke::new(1.0_f32, colors.line),
        egui::StrokeKind::Inside,
    );
}

fn draw_amplitude_palette_icon(painter: &egui::Painter, rect: egui::Rect, colors: &Colors) {
    let center = rect.center();
    let stroke_width = 2.0;
    let half_stroke = stroke_width * 0.5;
    let outline_clearance = 1.5;
    let outline_radius =
        (rect.width().min(rect.height()) * 0.5 - half_stroke - outline_clearance).max(0.0);
    let inner_radius = (outline_radius - half_stroke).max(0.0);
    let disk_radius = inner_radius * std::f32::consts::FRAC_1_SQRT_2;

    painter.circle_filled(center, outline_radius - half_stroke, colors.surface);
    painter.circle_stroke(
        center,
        outline_radius,
        egui::Stroke::new(stroke_width, colors.state_outline),
    );
    painter.circle_filled(center, disk_radius, colors.state_fill);
    painter.circle_stroke(
        center,
        (disk_radius - 0.5).max(0.0),
        egui::Stroke::new(1.0_f32, colors.popup_icon),
    );
    let tail = egui::vec2(inner_radius, inner_radius) * std::f32::consts::FRAC_1_SQRT_2;
    painter.line_segment(
        [center, center + tail],
        egui::Stroke::new(stroke_width, colors.state_needle),
    );
}

fn draw_density_preview_body(
    painter: &egui::Painter,
    rect: egui::Rect,
    colors: &Colors,
    background: egui::Color32,
) {
    painter.rect_filled(rect, egui::CornerRadius::ZERO, background);
    painter.rect_stroke(
        rect,
        egui::CornerRadius::ZERO,
        egui::Stroke::new(1.0_f32, colors.line),
        egui::StrokeKind::Inside,
    );
}

pub(crate) fn draw_density_palette_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    colors: &Colors,
) {
    let cell = rect.width().min(rect.height()) * 0.5;
    for row in 0..2 {
        for col in 0..2 {
            let center = egui::pos2(
                rect.left() + (col as f32 + 0.5) * cell,
                rect.top() + (row as f32 + 0.5) * cell,
            );
            let outline_stroke = 1.25;
            let outline_clearance = 1.5;
            let outline_radius = (cell * 0.5 - outline_stroke * 0.5 - outline_clearance).max(0.0);
            let disk_radius = outline_radius * 0.5;
            painter.circle_filled(center, outline_radius, colors.surface);
            painter.circle_stroke(
                center,
                outline_radius,
                egui::Stroke::new(outline_stroke, colors.state_outline),
            );
            painter.circle_filled(center, disk_radius, colors.state_fill);
            painter.circle_stroke(
                center,
                (disk_radius - 0.5).max(0.0),
                egui::Stroke::new(1.0_f32, colors.popup_icon),
            );
            if row != col {
                painter.line_segment(
                    [center, center + egui::vec2(0.0, -outline_radius)],
                    egui::Stroke::new(1.25_f32, colors.state_needle),
                );
            }
        }
    }
}

fn draw_probability_preview_body(
    painter: &egui::Painter,
    rect: egui::Rect,
    colors: &Colors,
    background: egui::Color32,
) {
    painter.rect_filled(rect, egui::CornerRadius::ZERO, background);

    let row_h = rect.height() / PROBABILITY_PREVIEW_BAR_WIDTHS.len() as f32;
    for (row, &width_ratio) in PROBABILITY_PREVIEW_BAR_WIDTHS.iter().enumerate() {
        let bar_y = rect.top() + row_h * row as f32;
        let bar_w = rect.width() * width_ratio;
        let bar =
            egui::Rect::from_min_size(egui::pos2(rect.left(), bar_y), egui::vec2(bar_w, row_h));
        painter.rect_filled(bar, egui::CornerRadius::ZERO, colors.state_fill);
        if bar_w > 0.0 {
            let edge_x = rect.left() + bar_w;
            painter.line_segment(
                [egui::pos2(edge_x, bar_y), egui::pos2(edge_x, bar_y + row_h)],
                egui::Stroke::new(1.0_f32, colors.popup_icon),
            );
        }
    }
    for row in 1..PROBABILITY_PREVIEW_BAR_WIDTHS.len() {
        let y = rect.top() + row_h * row as f32;
        let start_ratio =
            PROBABILITY_PREVIEW_BAR_WIDTHS[row - 1].max(PROBABILITY_PREVIEW_BAR_WIDTHS[row]);
        painter.line_segment(
            [
                egui::pos2(rect.left() + rect.width() * start_ratio, y),
                egui::pos2(rect.right(), y),
            ],
            egui::Stroke::new(1.0_f32, colors.line),
        );
    }
    painter.rect_stroke(
        rect,
        egui::CornerRadius::ZERO,
        egui::Stroke::new(1.0_f32, colors.line),
        egui::StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn postselection_shapes(dragging: bool) -> Vec<egui::epaint::ClippedShape> {
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |ui| {
            for (index, kind) in [
                GateKind::PostSelectOff,
                GateKind::PostSelectOn,
                GateKind::PostSelectAntiX,
                GateKind::PostSelectX,
                GateKind::PostSelectAntiY,
                GateKind::PostSelectY,
            ]
            .into_iter()
            .enumerate()
            {
                let rect = egui::Rect::from_min_size(
                    egui::pos2(16.0 + index as f32 * (GATE_SIZE + 16.0), 16.0),
                    egui::Vec2::splat(GATE_SIZE),
                );
                if dragging {
                    draw_drag_gate_body(ui.painter(), rect, kind, &Colors::new());
                } else {
                    draw_gate_body(ui.painter(), rect, kind, &Colors::new());
                }
            }
        })
        .shapes
    }

    #[test]
    fn postselection_bodies_are_frameless() {
        assert!(!postselection_shapes(false)
            .iter()
            .any(|shape| matches!(shape.shape, egui::Shape::Rect(_))));
    }

    #[test]
    fn postselection_body_snapshot() {
        insta::assert_debug_snapshot!(postselection_shapes(false));
    }

    #[test]
    fn postselection_drag_bodies_are_drag_filled_frames() {
        let fill = Colors::new().drag_fill;
        assert_eq!(
            postselection_shapes(true)
                .iter()
                .filter(
                    |shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == fill)
                )
                .count(),
            6
        );
    }

    #[test]
    fn z_detect_control_reset_body_snapshot() {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_gate_body(
                ui.painter(),
                egui::Rect::from_min_size(egui::pos2(16.0, 16.0), egui::Vec2::splat(GATE_SIZE)),
                GateKind::ZDetectControlReset,
                &Colors::new(),
            );
        });
        insta::assert_debug_snapshot!(output.shapes);
    }

    #[test]
    fn sample_palette_icon_snapshot() {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_gate_body(
                ui.painter(),
                egui::Rect::from_min_size(egui::pos2(16.0, 16.0), egui::Vec2::splat(GATE_SIZE)),
                GateKind::SampleDisplay,
                &Colors::new(),
            );
        });
        insta::assert_debug_snapshot!(output.shapes);
    }

    #[test]
    fn sample_placeholder_tiles_snapshot() {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_sample_placeholder_tiles(
                ui.painter(),
                egui::Rect::from_min_size(
                    egui::pos2(16.0, 16.0),
                    egui::vec2(GATE_SIZE, LINE_GAP + GATE_SIZE),
                ),
                &Colors::new(),
            );
        });
        insta::assert_debug_snapshot!(output.shapes);
    }

    fn arithmetic_icon_ink_center(kind: GateKind) -> egui::Pos2 {
        let ctx = egui::Context::default();
        let rect = egui::Rect::from_min_size(egui::pos2(16.0, 16.0), egui::Vec2::splat(GATE_SIZE));
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_gate_body(ui.painter(), rect, kind, &Colors::new());
        });
        output
            .shapes
            .iter()
            .skip(1)
            .map(|shape| shape.shape.visual_bounding_rect())
            .fold(egui::Rect::NOTHING, |ink, bounds| ink.union(bounds))
            .center()
    }

    #[test]
    fn arithmetic_icons_are_centred_in_the_gate() {
        let centers = [GateKind::Increment, GateKind::Decrement].map(|kind| {
            (arithmetic_icon_ink_center(kind) - egui::pos2(36.0, 36.0)).length() < 0.01
        });
        assert_eq!(centers, [true, true]);
    }

    #[test]
    fn increment_body_snapshot() {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_gate_body(
                ui.painter(),
                egui::Rect::from_min_size(
                    egui::pos2(16.0, 16.0),
                    egui::vec2(GATE_SIZE, GATE_SIZE * 3.0),
                ),
                GateKind::Increment,
                &Colors::new(),
            );
        });
        insta::assert_debug_snapshot!(output.shapes);
    }

    #[test]
    fn decrement_body_snapshot() {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_gate_body(
                ui.painter(),
                egui::Rect::from_min_size(
                    egui::pos2(16.0, 16.0),
                    egui::vec2(GATE_SIZE, GATE_SIZE * 3.0),
                ),
                GateKind::Decrement,
                &Colors::new(),
            );
        });
        insta::assert_debug_snapshot!(output.shapes);
    }
}
