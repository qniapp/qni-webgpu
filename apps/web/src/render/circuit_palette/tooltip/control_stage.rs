use eframe::egui;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

use super::amplitude_display::CircleTone;
use super::text::{layout_tooltip_monospace_line, DIAGRAM_GAP, PARA_GAP};
use super::unitary_stage::{
    animation_state, EQUATION_FONT_SIZE, EQUATION_GAP, EQUATION_LINE_H, KET0, KET1, STAGE_PAD_Y,
};
use crate::colors::Colors;
use crate::gates::{Amp, GateInfo, GateKind};
use crate::icons::draw_gate_body;

const CASE_PAD_X: f32 = 14.0;
const DIVIDER_GAP: f32 = 14.0;
const HEADER_H: f32 = 14.0;
const HEADER_GAP: f32 = 8.0;
const LABEL_W: f32 = 30.0;
const WIRE_IN: f32 = 8.0;
const MINI_GATE: f32 = 26.0;
const WIRE_OUT: f32 = 14.0;
const ARROWHEAD: f32 = 5.0;
const MINI_CIRCLE: f32 = 26.0;
const MINI_CIRCLE_GAP: f32 = 6.0;
const WIRE_ROW_GAP: f32 = 12.0;
const BOTTOM_LABEL_ROOM: f32 = 8.0;

const KET_PLUS: [Amp; 2] = [
    Amp {
        re: FRAC_1_SQRT_2,
        im: 0.0,
    },
    Amp {
        re: FRAC_1_SQRT_2,
        im: 0.0,
    },
];
const KET_MINUS: [Amp; 2] = [
    Amp {
        re: FRAC_1_SQRT_2,
        im: 0.0,
    },
    Amp {
        re: -FRAC_1_SQRT_2,
        im: 0.0,
    },
];
const KET_I: [Amp; 2] = [
    Amp {
        re: FRAC_1_SQRT_2,
        im: 0.0,
    },
    Amp {
        re: 0.0,
        im: FRAC_1_SQRT_2,
    },
];
const KET_MINUS_I: [Amp; 2] = [
    Amp {
        re: FRAC_1_SQRT_2,
        im: 0.0,
    },
    Amp {
        re: 0.0,
        im: -FRAC_1_SQRT_2,
    },
];

#[derive(Clone, Copy, Debug)]
pub(super) struct ControlStageSpec {
    pub(super) gate: GateKind,
    pub(super) active_on_left: bool,
    pub(super) off_header: &'static str,
    pub(super) on_header: &'static str,
    pub(super) off_ket: &'static str,
    pub(super) on_ket: &'static str,
    pub(super) off_amps: [Amp; 2],
    pub(super) on_amps: [Amp; 2],
    pub(super) equations: &'static [&'static str],
}

impl ControlStageSpec {
    pub(super) fn for_gate(gate: GateKind) -> Option<Self> {
        match gate {
            GateKind::Control => Some(Self {
                gate,
                active_on_left: false,
                off_header: "q0 = |0⟩  (no-op)",
                on_header: "q0 = |1⟩  (applies X)",
                off_ket: "|0⟩",
                on_ket: "|1⟩",
                off_amps: KET0,
                on_amps: KET1,
                equations: &[
                    "q0=|0⟩ :  q1  |0⟩ → |0⟩  (no-op)",
                    "q0=|1⟩ :  q1  |0⟩ → |1⟩  (applies X)",
                ],
            }),
            GateKind::AntiControl => Some(Self {
                gate,
                active_on_left: true,
                off_header: "q0 = |1⟩  (no-op)",
                on_header: "q0 = |0⟩  (applies X)",
                off_ket: "|1⟩",
                on_ket: "|0⟩",
                off_amps: KET1,
                on_amps: KET0,
                equations: &[
                    "q0=|0⟩ :  q1  |0⟩ → |1⟩  (applies X)",
                    "q0=|1⟩ :  q1  |0⟩ → |0⟩  (no-op)",
                ],
            }),
            GateKind::XControl => Some(Self {
                gate,
                active_on_left: false,
                off_header: "q0 = |+⟩  (no-op)",
                on_header: "q0 = |−⟩  (applies X)",
                off_ket: "|+⟩",
                on_ket: "|−⟩",
                off_amps: KET_PLUS,
                on_amps: KET_MINUS,
                equations: &[
                    "q0=|+⟩ :  q1  |0⟩ → |0⟩  (no-op)",
                    "q0=|−⟩ :  q1  |0⟩ → |1⟩  (applies X)",
                ],
            }),
            GateKind::XAntiControl => Some(Self {
                gate,
                active_on_left: true,
                off_header: "q0 = |−⟩  (no-op)",
                on_header: "q0 = |+⟩  (applies X)",
                off_ket: "|−⟩",
                on_ket: "|+⟩",
                off_amps: KET_MINUS,
                on_amps: KET_PLUS,
                equations: &[
                    "q0=|+⟩ :  q1  |0⟩ → |1⟩  (applies X)",
                    "q0=|−⟩ :  q1  |0⟩ → |0⟩  (no-op)",
                ],
            }),
            GateKind::YControl => Some(Self {
                gate,
                active_on_left: false,
                off_header: "q0 = |i⟩  (no-op)",
                on_header: "q0 = |−i⟩  (applies X)",
                off_ket: "|i⟩",
                on_ket: "|−i⟩",
                off_amps: KET_I,
                on_amps: KET_MINUS_I,
                equations: &[
                    "q0=|i⟩  :  q1  |0⟩ → |0⟩  (no-op)",
                    "q0=|−i⟩ :  q1  |0⟩ → |1⟩  (applies X)",
                ],
            }),
            GateKind::YAntiControl => Some(Self {
                gate,
                active_on_left: true,
                off_header: "q0 = |−i⟩  (no-op)",
                on_header: "q0 = |i⟩  (applies X)",
                off_ket: "|−i⟩",
                on_ket: "|i⟩",
                off_amps: KET_MINUS_I,
                on_amps: KET_I,
                equations: &[
                    "q0=|i⟩  :  q1  |0⟩ → |1⟩  (applies X)",
                    "q0=|−i⟩ :  q1  |0⟩ → |0⟩  (no-op)",
                ],
            }),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct ControlStageMetrics {
    case_width: f32,
    width: f32,
    stage_height: f32,
    total_height: f32,
}

impl ControlStageMetrics {
    pub(super) fn new(equation_count: usize) -> Self {
        let amps_w = MINI_CIRCLE * 2.0 + MINI_CIRCLE_GAP;
        let case_width = LABEL_W + WIRE_IN + MINI_GATE + WIRE_OUT + amps_w;
        let width =
            CASE_PAD_X + case_width + DIVIDER_GAP + 1.0 + DIVIDER_GAP + case_width + CASE_PAD_X;
        let stage_height = STAGE_PAD_Y
            + HEADER_H
            + HEADER_GAP
            + MINI_CIRCLE
            + WIRE_ROW_GAP
            + MINI_CIRCLE
            + BOTTOM_LABEL_ROOM
            + STAGE_PAD_Y;
        let eq_h = if equation_count == 0 {
            0.0
        } else {
            EQUATION_GAP + equation_count as f32 * EQUATION_LINE_H
        };
        Self {
            case_width,
            width,
            stage_height,
            total_height: stage_height + eq_h,
        }
    }

    pub(super) fn size(self) -> egui::Vec2 {
        egui::vec2(self.width, self.total_height)
    }
}

pub(super) fn target_x_output_at(t: f32) -> [Amp; 2] {
    let t = t.clamp(0.0, 1.0);
    let half = FRAC_PI_2 * t;
    let c = half.cos();
    let s = half.sin();
    let gp_re = half.cos();
    let gp_im = half.sin();
    let a0 = Amp {
        re: gp_re * c,
        im: gp_im * c,
    };
    let a1 = Amp {
        re: gp_im * s,
        im: -gp_re * s,
    };
    [a0, a1]
}

fn mini_needle_tip(center: egui::Pos2, phase: f32, radius: f32) -> egui::Pos2 {
    egui::pos2(
        center.x - phase.sin() * radius,
        center.y - phase.cos() * radius,
    )
}

fn draw_mini_amps(
    painter: &egui::Painter,
    left_x: f32,
    center_y: f32,
    amps: &[Amp; 2],
    colors: &Colors,
    tone: CircleTone,
    show_labels: bool,
) {
    let (active_outline, active_fill) = match tone {
        CircleTone::Settled => (colors.state_outline, colors.state_fill),
        CircleTone::InFlight => (colors.drag_fill, colors.drag_accent),
    };
    let r = MINI_CIRCLE * 0.5;
    for (basis, amp) in amps.iter().enumerate() {
        let center = egui::pos2(
            left_x + r + basis as f32 * (MINI_CIRCLE + MINI_CIRCLE_GAP),
            center_y,
        );
        let prob = amp.probability().clamp(0.0, 1.0);
        let is_zero = prob < 1e-6;
        let outline = if is_zero {
            colors.state_outline_zero
        } else {
            active_outline
        };
        painter.circle_stroke(center, r, egui::Stroke::new(1.4, outline));
        if !is_zero {
            painter.circle_filled(center, r * prob.sqrt(), active_fill);
            let tip = mini_needle_tip(center, amp.phase(), r);
            painter.line_segment([center, tip], egui::Stroke::new(1.8, colors.state_needle));
        }
        if show_labels {
            let label = if basis == 0 { "|0⟩" } else { "|1⟩" };
            painter.text(
                egui::pos2(center.x + r - 8.0, center.y + r - 4.0),
                egui::Align2::LEFT_TOP,
                label,
                egui::FontId::monospace(9.5),
                colors.text,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_case(
    painter: &egui::Painter,
    case_left: f32,
    case_width: f32,
    header_y: f32,
    q0_y: f32,
    q1_y: f32,
    header: &str,
    ket_label: &str,
    q0_amps: &[Amp; 2],
    q1_amps: &[Amp; 2],
    gate: GateKind,
    active: bool,
    in_flight: bool,
    t: f32,
    colors: &Colors,
) {
    let header_color = if active {
        colors.text_strong
    } else {
        colors.text
    };
    painter.text(
        egui::pos2(case_left + case_width * 0.5, header_y),
        egui::Align2::CENTER_TOP,
        header,
        egui::FontId::monospace(10.0),
        header_color,
    );

    let gate_left = case_left + LABEL_W + WIRE_IN;
    let gate_center_x = gate_left + MINI_GATE * 0.5;
    let wire_in_start = case_left + LABEL_W;
    let wire_out_start = gate_left + MINI_GATE;
    let amps_left = wire_out_start + WIRE_OUT;

    let label_color = if active {
        colors.text_strong
    } else {
        colors.text
    };
    let wire_stroke = egui::Stroke::new(1.5, colors.line);
    let arrow_color = colors.text_strong;

    for (row_y, text_str) in [(q0_y, ket_label), (q1_y, "|0⟩")] {
        painter.text(
            egui::pos2(wire_in_start - 4.0, row_y),
            egui::Align2::RIGHT_CENTER,
            text_str,
            egui::FontId::monospace(10.0),
            label_color,
        );
        let arrow_tip = egui::pos2(amps_left - 3.0, row_y);
        painter.line_segment(
            [
                egui::pos2(wire_in_start, row_y),
                egui::pos2(arrow_tip.x - ARROWHEAD + 1.0, row_y),
            ],
            wire_stroke,
        );
        painter.line_segment(
            [
                egui::pos2(wire_out_start + 2.0, row_y),
                egui::pos2(arrow_tip.x - ARROWHEAD + 1.0, row_y),
            ],
            egui::Stroke::new(1.5, arrow_color),
        );
        let base_x = arrow_tip.x - ARROWHEAD;
        painter.add(egui::Shape::convex_polygon(
            vec![
                arrow_tip,
                egui::pos2(base_x, row_y - 3.5),
                egui::pos2(base_x, row_y + 3.5),
            ],
            arrow_color,
            egui::Stroke::NONE,
        ));
    }

    let control_line_color = if !active {
        colors.box_fill.linear_multiply(0.28)
    } else if in_flight {
        colors.drag_fill
    } else if t >= 0.999 {
        colors.box_fill
    } else {
        colors.box_fill.linear_multiply(0.65)
    };
    painter.line_segment(
        [
            egui::pos2(gate_center_x, q0_y),
            egui::pos2(gate_center_x, q1_y),
        ],
        egui::Stroke::new(2.0, control_line_color),
    );

    let q0_gate_rect = egui::Rect::from_center_size(
        egui::pos2(gate_center_x, q0_y),
        egui::vec2(MINI_GATE, MINI_GATE),
    );
    if matches!(
        gate,
        GateKind::AntiControl
            | GateKind::XControl
            | GateKind::XAntiControl
            | GateKind::YControl
            | GateKind::YAntiControl
    ) {
        let backing_r = if matches!(gate, GateKind::AntiControl) {
            MINI_GATE * 0.22
        } else {
            MINI_GATE * 0.30
        };
        painter.circle_filled(
            egui::pos2(gate_center_x, q0_y),
            backing_r,
            colors.bloch_sphere_bg,
        );
    }
    draw_gate_body(painter, q0_gate_rect, gate, colors);

    let q1_gate_rect = egui::Rect::from_center_size(
        egui::pos2(gate_center_x, q1_y),
        egui::vec2(MINI_GATE, MINI_GATE),
    );
    painter.circle_filled(
        egui::pos2(gate_center_x, q1_y),
        MINI_GATE * 0.5,
        colors.bloch_sphere_bg,
    );
    draw_gate_body(painter, q1_gate_rect, GateKind::X, colors);
    if !active {
        painter.circle_filled(
            egui::pos2(gate_center_x, q1_y),
            MINI_GATE * 0.52,
            colors.bloch_sphere_bg.linear_multiply(0.62),
        );
    }

    draw_mini_amps(
        painter,
        amps_left,
        q0_y,
        q0_amps,
        colors,
        CircleTone::Settled,
        false,
    );
    let q1_tone = if active && in_flight {
        CircleTone::InFlight
    } else {
        CircleTone::Settled
    };
    draw_mini_amps(painter, amps_left, q1_y, q1_amps, colors, q1_tone, true);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_control_stage(
    painter: &egui::Painter,
    card_rect: egui::Rect,
    text_end_y: f32,
    info: &GateInfo,
    spec: ControlStageSpec,
    colors: &Colors,
    metrics: ControlStageMetrics,
    elapsed_secs: f64,
    reduced_motion: bool,
) {
    let stage_top = text_end_y
        + if info.paragraphs.is_empty() {
            DIAGRAM_GAP
        } else {
            DIAGRAM_GAP - PARA_GAP
        };
    let stage_left = card_rect.center().x - metrics.width * 0.5;
    let stage_rect = egui::Rect::from_min_size(
        egui::pos2(stage_left, stage_top),
        egui::vec2(metrics.width, metrics.stage_height),
    );

    painter.rect_filled(
        stage_rect,
        egui::CornerRadius::same(8),
        colors.bloch_sphere_bg,
    );
    painter.rect_stroke(
        stage_rect,
        egui::CornerRadius::same(8),
        egui::Stroke::new(1.0, colors.state_outline_zero),
        egui::StrokeKind::Inside,
    );

    let (t, in_flight) = animation_state(elapsed_secs, reduced_motion);
    let on_target_out = target_x_output_at(t);

    let header_y = stage_rect.min.y + STAGE_PAD_Y;
    let q0_y = header_y + HEADER_H + HEADER_GAP + MINI_CIRCLE * 0.5;
    let q1_y = q0_y + MINI_CIRCLE + WIRE_ROW_GAP;

    let left_case_x = stage_rect.min.x + CASE_PAD_X;
    let divider_x = left_case_x + metrics.case_width + DIVIDER_GAP;
    let right_case_x = divider_x + 1.0 + DIVIDER_GAP;

    let (
        left_header,
        left_ket,
        left_q0_amps,
        left_q1_amps,
        left_active,
        right_header,
        right_ket,
        right_q0_amps,
        right_q1_amps,
        right_active,
    ) = if spec.active_on_left {
        (
            spec.on_header,
            spec.on_ket,
            &spec.on_amps,
            &on_target_out,
            true,
            spec.off_header,
            spec.off_ket,
            &spec.off_amps,
            &KET0,
            false,
        )
    } else {
        (
            spec.off_header,
            spec.off_ket,
            &spec.off_amps,
            &KET0,
            false,
            spec.on_header,
            spec.on_ket,
            &spec.on_amps,
            &on_target_out,
            true,
        )
    };

    draw_case(
        painter,
        left_case_x,
        metrics.case_width,
        header_y,
        q0_y,
        q1_y,
        left_header,
        left_ket,
        left_q0_amps,
        left_q1_amps,
        spec.gate,
        left_active,
        in_flight,
        t,
        colors,
    );

    painter.line_segment(
        [
            egui::pos2(divider_x, stage_rect.min.y + STAGE_PAD_Y),
            egui::pos2(divider_x, stage_rect.max.y - STAGE_PAD_Y),
        ],
        egui::Stroke::new(1.0, colors.state_outline_zero),
    );

    draw_case(
        painter,
        right_case_x,
        metrics.case_width,
        header_y,
        q0_y,
        q1_y,
        right_header,
        right_ket,
        right_q0_amps,
        right_q1_amps,
        spec.gate,
        right_active,
        in_flight,
        t,
        colors,
    );

    if !spec.equations.is_empty() {
        let eq_top = stage_rect.max.y + EQUATION_GAP;
        for (idx, line) in spec.equations.iter().enumerate() {
            let galley =
                layout_tooltip_monospace_line(painter, line, EQUATION_FONT_SIZE, colors.text);
            painter.galley(
                egui::pos2(stage_rect.min.x, eq_top + idx as f32 * EQUATION_LINE_H),
                galley,
                colors.text,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_gate_spec_fires_on_ket1_and_noops_on_ket0() {
        let spec = ControlStageSpec::for_gate(GateKind::Control).expect("Control");
        assert!(!spec.active_on_left);
        assert!((spec.off_amps[0].probability() - 1.0).abs() < 1e-5);
        assert!(spec.off_amps[1].probability() < 1e-6);
        assert!(spec.on_amps[0].probability() < 1e-6);
        assert!((spec.on_amps[1].probability() - 1.0).abs() < 1e-5);

        let start = target_x_output_at(0.0);
        assert!((start[0].probability() - 1.0).abs() < 1e-5);
        assert!(start[1].probability() < 1e-6);

        let mid = target_x_output_at(0.5);
        assert!((mid[0].probability() - 0.5).abs() < 1e-5);
        assert!((mid[1].probability() - 0.5).abs() < 1e-5);
        let rel_phase = mid[1].phase() - mid[0].phase();
        assert!((rel_phase + FRAC_PI_2).abs() < 1e-5);

        let end = target_x_output_at(1.0);
        assert!(end[0].probability() < 1e-6);
        assert!((end[1].probability() - 1.0).abs() < 1e-5);
        assert!(end[1].phase().abs() < 1e-5);
    }

    #[test]
    fn anti_control_gate_spec_fires_on_ket0_and_noops_on_ket1() {
        let spec = ControlStageSpec::for_gate(GateKind::AntiControl).expect("AntiControl");
        assert!(spec.active_on_left);
        assert!(spec.off_amps[0].probability() < 1e-6);
        assert!((spec.off_amps[1].probability() - 1.0).abs() < 1e-5);
        assert!((spec.on_amps[0].probability() - 1.0).abs() < 1e-5);
        assert!(spec.on_amps[1].probability() < 1e-6);
    }

    #[test]
    fn x_control_gate_spec_fires_on_minus_and_noops_on_plus() {
        let spec = ControlStageSpec::for_gate(GateKind::XControl).expect("XControl");
        assert!(!spec.active_on_left);
        assert!((spec.off_amps[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.off_amps[1].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.on_amps[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.on_amps[1].re + FRAC_1_SQRT_2).abs() < 1e-5);
    }

    #[test]
    fn x_anti_control_gate_spec_fires_on_plus_and_noops_on_minus() {
        let spec = ControlStageSpec::for_gate(GateKind::XAntiControl).expect("XAntiControl");
        assert!(spec.active_on_left);
        assert!((spec.off_amps[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.off_amps[1].re + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.on_amps[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.on_amps[1].re - FRAC_1_SQRT_2).abs() < 1e-5);
    }

    #[test]
    fn y_control_gate_spec_fires_on_minus_i_and_noops_on_i() {
        let spec = ControlStageSpec::for_gate(GateKind::YControl).expect("YControl");
        assert!(!spec.active_on_left);
        assert!((spec.off_amps[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.off_amps[1].im - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.on_amps[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.on_amps[1].im + FRAC_1_SQRT_2).abs() < 1e-5);
    }

    #[test]
    fn y_anti_control_gate_spec_fires_on_i_and_noops_on_minus_i() {
        let spec = ControlStageSpec::for_gate(GateKind::YAntiControl).expect("YAntiControl");
        assert!(spec.active_on_left);
        assert!((spec.off_amps[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.off_amps[1].im + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.on_amps[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((spec.on_amps[1].im - FRAC_1_SQRT_2).abs() < 1e-5);
    }
}
