use eframe::egui;

use crate::colors::Colors;
use crate::gates::GateKind;
use crate::tailwind::{
    SPACING_1, SPACING_10, SPACING_2, SPACING_3, SPACING_5, SPACING_6, SPACING_9, STROKE_2,
    TEXT_BASE,
};

use super::bloch_display::draw_bloch_sphere;
use super::gate_painter::GatePainter;
use super::svg::{map_svg_point_in_rect, SvgPoint};
use super::VIEWBOX;

const CONTROL_RADIUS: f32 = 8.0;
const ANTI_CONTROL_STROKE_WIDTH: f32 = 3.0;
const ANTI_CONTROL_RADIUS: f32 = CONTROL_RADIUS - ANTI_CONTROL_STROKE_WIDTH;
const DETECTOR_CONTROL_RADIUS: f32 = 5.0;
const DETECTOR_DIGIT_SCALE: f32 = 0.7;

pub(crate) fn draw_meter_icon(painter: &GatePainter<'_>, rect: egui::Rect, color: egui::Color32) {
    let viewbox = VIEWBOX;
    let scale = rect.width() / viewbox;
    let stroke = egui::Stroke::new(2.0 * scale, color);
    let p = |x: f32, y: f32| map_svg_point_in_rect(rect, SvgPoint::new(x, y), viewbox);
    draw_meter_arc(painter, rect, SvgPoint::new(24.0, 36.0), 20.0, stroke);
    painter.line_segment([p(24.625, 33.5), p(37.75, 11.0)], stroke);
    painter.circle_filled(p(24.625, 33.5), 3.5 * scale, color);
}

fn draw_meter_arc(
    painter: &GatePainter<'_>,
    rect: egui::Rect,
    center: SvgPoint,
    radius: f32,
    stroke: egui::Stroke,
) {
    let points = (0..=24)
        .map(|i| {
            let angle = std::f32::consts::PI * (1.0 - i as f32 / 24.0);
            SvgPoint::new(
                center.x + radius * angle.cos(),
                center.y - radius * angle.sin(),
            )
        })
        .map(|point| map_svg_point_in_rect(rect, point, VIEWBOX))
        .collect();
    painter.path_line(points, stroke);
}

pub(crate) fn draw_sampled_measurement_icon_rotated(
    painter: &egui::Painter,
    rect: egui::Rect,
    kind: GateKind,
    color: egui::Color32,
    axis_color: egui::Color32,
    rotated_cw: bool,
) {
    let gate_painter = if rotated_cw {
        GatePainter::rotated_cw(painter, rect.center())
    } else {
        GatePainter::new(painter)
    };
    draw_sampled_measurement_icon_with_painter(&gate_painter, rect, kind, color, axis_color);
}

fn draw_sampled_measurement_icon_with_painter(
    painter: &GatePainter<'_>,
    rect: egui::Rect,
    kind: GateKind,
    color: egui::Color32,
    axis_color: egui::Color32,
) {
    draw_meter_icon(painter, rect, color);
    let axis = match kind {
        GateKind::XDetector => "X",
        GateKind::YDetector => "Y",
        _ => return,
    };
    let scale = rect.width() / VIEWBOX;
    let p = |x: f32, y: f32| map_svg_point_in_rect(rect, SvgPoint::new(x, y), VIEWBOX);
    painter.text(
        p(9.5, 10.0),
        egui::Align2::CENTER_CENTER,
        axis,
        egui::FontId::new(13.0 * scale, egui::FontFamily::Name("geist-medium".into())),
        axis_color,
    );
}

pub(super) fn draw_gate_icon(
    painter: &GatePainter<'_>,
    rect: egui::Rect,
    kind: GateKind,
    color: egui::Color32,
    colors: &Colors,
    grabbed: bool,
) {
    if let Some(glyph) = svg_glyph_for(kind) {
        painter.draw_glyph(rect, color, glyph);
        return;
    }

    let viewbox = VIEWBOX;
    let scale = rect.width() / viewbox;
    let stroke = egui::Stroke::new(2.0 * scale, color);
    let p = |x: f32, y: f32| map_svg_point_in_rect(rect, SvgPoint::new(x, y), viewbox);

    match kind {
        GateKind::Increment => {
            draw_increment_icon(painter, rect, color);
        }
        GateKind::Decrement => {
            draw_decrement_icon(painter, rect, color);
        }
        GateKind::PostSelectOff
        | GateKind::PostSelectOn
        | GateKind::PostSelectAntiX
        | GateKind::PostSelectX
        | GateKind::PostSelectAntiY
        | GateKind::PostSelectY => {
            let symbol_color = match kind {
                GateKind::PostSelectOff => colors.semantic_off,
                GateKind::PostSelectOn => colors.semantic_on,
                _ => colors.semantic_intermediate,
            };
            let symbol_color = if grabbed { colors.label } else { symbol_color };
            let projector_stroke = egui::Stroke::new(STROKE_2 * scale, color);
            for x in [SPACING_1, VIEWBOX - SPACING_1] {
                painter.line_segment([p(x, SPACING_2), p(x, SPACING_10)], projector_stroke);
            }
            for x in [SPACING_5, VIEWBOX - SPACING_5] {
                painter.line_segment([p(x, SPACING_2), p(SPACING_6, SPACING_6)], projector_stroke);
                painter.line_segment(
                    [p(SPACING_6, SPACING_6), p(x, SPACING_10)],
                    projector_stroke,
                );
            }
            match kind {
                GateKind::PostSelectAntiY => {
                    for x in [13.5, 37.5] {
                        painter.text(
                            p(x, SPACING_6),
                            egui::Align2::CENTER_CENTER,
                            "i",
                            egui::FontId::monospace(TEXT_BASE * scale),
                            symbol_color,
                        );
                    }
                }
                GateKind::PostSelectY => {
                    for (mx, ix) in [(8.0, 13.5), (32.0, 37.5)] {
                        painter.text(
                            p(mx, SPACING_6),
                            egui::Align2::CENTER_CENTER,
                            "−",
                            egui::FontId::monospace(10.0 * scale),
                            symbol_color,
                        );
                        painter.text(
                            p(ix, SPACING_6),
                            egui::Align2::CENTER_CENTER,
                            "i",
                            egui::FontId::monospace(TEXT_BASE * scale),
                            symbol_color,
                        );
                    }
                }
                _ => {
                    let symbol = match kind {
                        GateKind::PostSelectOff => "0",
                        GateKind::PostSelectOn => "1",
                        GateKind::PostSelectAntiX => "+",
                        _ => "−",
                    };
                    for x in [SPACING_3, SPACING_9] {
                        painter.text(
                            p(x, SPACING_6),
                            egui::Align2::CENTER_CENTER,
                            symbol,
                            egui::FontId::monospace(TEXT_BASE * scale),
                            symbol_color,
                        );
                    }
                }
            }
        }
        GateKind::BlochDisplay => {
            draw_bloch_sphere(painter, rect, color);
        }
        GateKind::ZDetectControlReset
        | GateKind::XDetectControlReset
        | GateKind::YDetectControlReset => {
            let (meter_color, ket_color, digit_color) = if grabbed {
                (colors.drag_accent, colors.drag_accent, colors.label)
            } else {
                (
                    colors.semantic_intermediate,
                    colors.semantic_disabled,
                    if kind == GateKind::ZDetectControlReset {
                        colors.semantic_off
                    } else {
                        colors.semantic_intermediate
                    },
                )
            };
            let meter_stroke = egui::Stroke::new(stroke.width, meter_color);
            let ket_stroke = egui::Stroke::new(stroke.width, ket_color);
            draw_meter_arc(painter, rect, SvgPoint::new(24.0, 24.0), 18.0, meter_stroke);
            painter.line_segment([p(24.0, 24.0), p(35.8, 3.75)], meter_stroke);
            painter.line_segment([p(24.0, 24.0), p(24.0, 45.0)], stroke);
            painter.line_segment([p(40.0, 28.0), p(43.5, 36.5)], ket_stroke);
            painter.line_segment([p(43.5, 36.5), p(40.0, 45.0)], ket_stroke);
            match kind {
                GateKind::ZDetectControlReset => {
                    let digit_rect = egui::Rect::from_center_size(
                        p(33.0, 36.5),
                        rect.size() * DETECTOR_DIGIT_SCALE,
                    );
                    painter.draw_glyph(digit_rect, digit_color, super::svg_icon::GateGlyph::Digit0);
                }
                GateKind::XDetectControlReset => {
                    painter.text(
                        p(33.0, 36.5),
                        egui::Align2::CENTER_CENTER,
                        "+",
                        egui::FontId::monospace(16.0 * scale),
                        digit_color,
                    );
                }
                _ => {
                    painter.text(
                        p(33.0, 36.5),
                        egui::Align2::CENTER_CENTER,
                        "i",
                        egui::FontId::monospace(16.0 * scale),
                        digit_color,
                    );
                }
            }
            painter.circle_filled(p(24.0, 24.0), DETECTOR_CONTROL_RADIUS * scale, color);
        }
        GateKind::Measurement | GateKind::XDetector | GateKind::YDetector => {
            let axis_color = if grabbed {
                colors.label
            } else {
                colors.semantic_intermediate
            };
            draw_sampled_measurement_icon_with_painter(painter, rect, kind, color, axis_color);
        }
        GateKind::Spacer => {
            let rect_at = |x: f32| {
                egui::Rect::from_min_max(
                    map_svg_point_in_rect(rect, SvgPoint::new(x, 21.0), viewbox),
                    map_svg_point_in_rect(rect, SvgPoint::new(x + 6.0, 27.0), viewbox),
                )
            };
            painter.rect_filled(rect_at(9.0), egui::CornerRadius::ZERO, color);
            painter.rect_filled(rect_at(21.0), egui::CornerRadius::ZERO, color);
            painter.rect_filled(rect_at(33.0), egui::CornerRadius::ZERO, color);
        }
        GateKind::Write0 | GateKind::Write1 => {
            painter.line_segment([p(6.0, 5.0), p(6.0, 43.0)], stroke);
            painter.line_segment([p(37.4516, 5.0), p(43.5, 24.0)], stroke);
            painter.line_segment([p(43.5, 24.0), p(37.4516, 43.0)], stroke);
            let (glyph, digit_color) = if kind == GateKind::Write0 {
                (super::svg_icon::GateGlyph::Digit0, colors.semantic_off)
            } else {
                (super::svg_icon::GateGlyph::Digit1, colors.semantic_on)
            };
            let digit_color = if grabbed { colors.label } else { digit_color };
            painter.draw_glyph(rect, digit_color, glyph);
        }
        GateKind::WritePlus | GateKind::WriteMinus | GateKind::WriteI | GateKind::WriteMinusI => {
            painter.line_segment([p(6.0, 5.0), p(6.0, 43.0)], stroke);
            painter.line_segment([p(37.4516, 5.0), p(43.5, 24.0)], stroke);
            painter.line_segment([p(43.5, 24.0), p(37.4516, 43.0)], stroke);
            let symbol_color = if grabbed {
                colors.label
            } else {
                colors.semantic_intermediate
            };
            match kind {
                GateKind::WritePlus => {
                    painter.text(
                        p(22.0, 24.0),
                        egui::Align2::CENTER_CENTER,
                        "+",
                        egui::FontId::monospace(24.0 * scale),
                        symbol_color,
                    );
                }
                GateKind::WriteMinus => {
                    painter.text(
                        p(22.0, 24.0),
                        egui::Align2::CENTER_CENTER,
                        "−",
                        egui::FontId::monospace(24.0 * scale),
                        symbol_color,
                    );
                }
                GateKind::WriteI => {
                    painter.text(
                        p(23.5, 24.0),
                        egui::Align2::CENTER_CENTER,
                        "i",
                        egui::FontId::monospace(24.0 * scale),
                        symbol_color,
                    );
                }
                _ => {
                    painter.text(
                        p(13.0, 24.0),
                        egui::Align2::CENTER_CENTER,
                        "−",
                        egui::FontId::monospace(15.0 * scale),
                        symbol_color,
                    );
                    painter.text(
                        p(23.5, 24.0),
                        egui::Align2::CENTER_CENTER,
                        "i",
                        egui::FontId::monospace(24.0 * scale),
                        symbol_color,
                    );
                }
            }
        }
        GateKind::ZParityControl | GateKind::XParityControl | GateKind::YParityControl => {
            let axis = match kind {
                GateKind::ZParityControl => "Z",
                GateKind::XParityControl => "X",
                _ => "Y",
            };
            let center = rect.center();
            let box_scale = rect.width() / crate::constants::GATE_SIZE;
            let font_family = egui::FontFamily::Name("geist-medium".into());
            painter.text(
                center - egui::vec2(0.0, 5.0 * box_scale),
                egui::Align2::CENTER_CENTER,
                axis,
                egui::FontId::new(17.0 * box_scale, font_family.clone()),
                colors.label,
            );
            painter.text(
                center + egui::vec2(0.0, 6.0 * box_scale),
                egui::Align2::CENTER_CENTER,
                "par",
                egui::FontId::new(12.0 * box_scale, font_family),
                colors.label,
            );
        }
        GateKind::Control | GateKind::XControl | GateKind::YControl => {
            painter.circle_filled(p(24.0, 24.0), CONTROL_RADIUS * scale, color);
            if let Some(axis) = match kind {
                GateKind::XControl => Some("X"),
                GateKind::YControl => Some("Y"),
                _ => None,
            } {
                painter.text(
                    p(36.0, 11.5),
                    egui::Align2::CENTER_CENTER,
                    axis,
                    egui::FontId::new(13.0 * scale, egui::FontFamily::Name("geist-medium".into())),
                    color,
                );
            }
        }
        GateKind::AntiControl | GateKind::XAntiControl | GateKind::YAntiControl => {
            let anti_control_stroke = egui::Stroke::new(ANTI_CONTROL_STROKE_WIDTH * scale, color);
            painter.circle_stroke(
                p(24.0, 24.0),
                ANTI_CONTROL_RADIUS * scale,
                anti_control_stroke,
            );
            if let Some(axis) = match kind {
                GateKind::XAntiControl => Some("X"),
                GateKind::YAntiControl => Some("Y"),
                _ => None,
            } {
                painter.text(
                    p(36.0, 11.5),
                    egui::Align2::CENTER_CENTER,
                    axis,
                    egui::FontId::new(13.0 * scale, egui::FontFamily::Name("geist-medium".into())),
                    color,
                );
            }
        }
        GateKind::Swap => {
            let swap_stroke = egui::Stroke::new(4.0 * scale, color);
            painter.line_segment([p(12.0, 36.0), p(36.0, 12.0)], swap_stroke);
            painter.line_segment([p(12.0, 12.0), p(36.0, 36.0)], swap_stroke);
        }
        _ => {}
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum ArithmeticSign {
    Plus,
    Minus,
}

const ARITHMETIC_GLYPH_SCALE: f32 = 0.02208;
const ARITHMETIC_CAP_HEIGHT: f32 = 710.0;
const ARITHMETIC_STROKE: f32 = 96.0;
const ARITHMETIC_SIGN_WIDTH: f32 = 520.0;
const ARITHMETIC_OPERAND_X: f32 = 576.0;
const ARITHMETIC_INK_WIDTH: f32 = 855.0;
const ARITHMETIC_ONE_OUTLINES: [&[[f32; 2]]; 3] = [
    &[
        [183.0, 0.0],
        [279.0, 0.0],
        [279.0, 710.0],
        [204.0, 710.0],
        [183.0, 631.0],
    ],
    &[[34.0, 522.0], [204.0, 522.0], [204.0, 606.0], [34.0, 606.0]],
    &[[97.0, 560.0], [204.0, 560.0], [204.0, 638.0], [97.0, 606.0]],
];

fn draw_increment_icon(painter: &GatePainter<'_>, rect: egui::Rect, color: egui::Color32) {
    draw_arithmetic_icon(painter, rect, color, ArithmeticSign::Plus);
}

fn draw_decrement_icon(painter: &GatePainter<'_>, rect: egui::Rect, color: egui::Color32) {
    draw_arithmetic_icon(painter, rect, color, ArithmeticSign::Minus);
}

fn draw_arithmetic_icon(
    painter: &GatePainter<'_>,
    rect: egui::Rect,
    color: egui::Color32,
    sign: ArithmeticSign,
) {
    let origin_x = VIEWBOX * 0.5 - ARITHMETIC_INK_WIDTH * ARITHMETIC_GLYPH_SCALE * 0.5;
    let baseline = VIEWBOX * 0.5 + ARITHMETIC_CAP_HEIGHT * ARITHMETIC_GLYPH_SCALE * 0.5;
    let p = |x: f32, y: f32| {
        map_svg_point_in_rect(
            rect,
            SvgPoint::new(
                origin_x + x * ARITHMETIC_GLYPH_SCALE,
                baseline - y * ARITHMETIC_GLYPH_SCALE,
            ),
            VIEWBOX,
        )
    };
    let bar = |center: [f32; 2], half_size: [f32; 2]| {
        painter.rect_filled(
            egui::Rect::from_two_pos(
                p(center[0] - half_size[0], center[1] - half_size[1]),
                p(center[0] + half_size[0], center[1] + half_size[1]),
            ),
            egui::CornerRadius::ZERO,
            color,
        );
    };
    let center = [ARITHMETIC_SIGN_WIDTH * 0.5, ARITHMETIC_CAP_HEIGHT * 0.5];
    bar(
        center,
        [ARITHMETIC_SIGN_WIDTH * 0.5, ARITHMETIC_STROKE * 0.5],
    );
    if sign == ArithmeticSign::Plus {
        bar(
            center,
            [ARITHMETIC_STROKE * 0.5, ARITHMETIC_SIGN_WIDTH * 0.5],
        );
    }
    for outline in ARITHMETIC_ONE_OUTLINES {
        painter.convex_polygon(
            outline
                .iter()
                .map(|&[x, y]| p(ARITHMETIC_OPERAND_X + x, y))
                .collect(),
            color,
            egui::Stroke::NONE,
        );
    }
}

fn svg_glyph_for(kind: GateKind) -> Option<super::svg_icon::GateGlyph> {
    use super::svg_icon::GateGlyph;
    Some(match kind {
        GateKind::H => GateGlyph::H,
        GateKind::Y => GateGlyph::Y,
        GateKind::Z => GateGlyph::Z,
        GateKind::SqrtX | GateKind::SqrtXDagger | GateKind::QuarterX | GateKind::QuarterXDagger => {
            GateGlyph::X
        }
        GateKind::SqrtY | GateKind::SqrtYDagger | GateKind::QuarterY | GateKind::QuarterYDagger => {
            GateGlyph::Y
        }
        GateKind::S | GateKind::SDagger => GateGlyph::S,
        GateKind::T | GateKind::TDagger => GateGlyph::T,
        GateKind::Phase => GateGlyph::Phase,
        GateKind::Rx => GateGlyph::Rx,
        GateKind::Ry => GateGlyph::Ry,
        GateKind::Rz => GateGlyph::Rz,
        GateKind::Rxx => GateGlyph::Rxx,
        GateKind::Ryy => GateGlyph::Ryy,
        GateKind::Rzz => GateGlyph::Rzz,
        GateKind::QftGate | GateKind::QftDaggerGate => GateGlyph::Qft,
        GateKind::ReverseBits => GateGlyph::Reverse,
        GateKind::PhaseGradient => GateGlyph::PhaseGradient,
        GateKind::X => GateGlyph::Plus,
        _ => return None,
    })
}
