use eframe::egui;
use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

use super::amplitude_display::{draw_tooltip_amps_with_tone, CircleTone, CIRCLE, CIRCLE_GAP};
use super::diagram::{
    draw_connector_and_gate, GATE_BODY, ROW_GAP, ROW_LABEL_ROOM, SECTION_GAP, WIRE,
};
use super::text::{layout_tooltip_monospace_line, DIAGRAM_GAP, PARA_GAP};
use crate::colors::Colors;
use crate::gates::{Amp, GateInfo, GateKind};

pub(super) const STAGE_PAD_X: f32 = 10.0;
pub(super) const STAGE_PAD_Y: f32 = 10.0;
pub(super) const STAGE_LEFT_TO_DIVIDER: f32 = 14.0;
pub(super) const STAGE_DIVIDER_TO_BLOCH: f32 = 10.0;
pub(super) const BLOCH_PANE_W: f32 = 114.0;
const BLOCH_PANE_H: f32 = 104.0;
pub(super) const BLOCH_RADIUS: f32 = 34.0;
pub(super) const EQUATION_GAP: f32 = 10.0;
pub(super) const EQUATION_LINE_H: f32 = 15.0;
pub(super) const EQUATION_FONT_SIZE: f32 = 11.0;

const HOLD_START_SECS: f64 = 0.35;
const FORWARD_SECS: f64 = 0.70;
const HOLD_END_SECS: f64 = 2.20;
const CYCLE_SECS: f64 = HOLD_START_SECS + FORWARD_SECS + HOLD_END_SECS;

pub(super) const KET0: [Amp; 2] = [Amp { re: 1.0, im: 0.0 }, Amp { re: 0.0, im: 0.0 }];
pub(super) const KET1: [Amp; 2] = [Amp { re: 0.0, im: 0.0 }, Amp { re: 1.0, im: 0.0 }];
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BlochAxisLabel {
    Hadamard,
    XOnly,
    YOnly,
    ZOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BlochWitness {
    DualZ,
    EquatorialPlus,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct UnitaryStageSpec {
    pub(super) gate: GateKind,
    pub(super) axis: [f32; 3],
    pub(super) angle: f32,
    pub(super) global_phase: f32,
    pub(super) axis_label: BlochAxisLabel,
    pub(super) witness: BlochWitness,
    pub(super) equations: &'static [&'static str],
}

impl UnitaryStageSpec {
    pub(super) fn for_gate(gate: GateKind) -> Option<Self> {
        match gate {
            GateKind::H => Some(Self {
                gate,
                axis: [FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2],
                angle: PI,
                global_phase: PI * 0.5,
                axis_label: BlochAxisLabel::Hadamard,
                witness: BlochWitness::DualZ,
                equations: &["|0⟩ → (|0⟩ + |1⟩)/√2", "|1⟩ → (|0⟩ − |1⟩)/√2"],
            }),
            GateKind::X => Some(Self {
                gate,
                axis: [1.0, 0.0, 0.0],
                angle: PI,
                global_phase: PI * 0.5,
                axis_label: BlochAxisLabel::XOnly,
                witness: BlochWitness::DualZ,
                equations: &["|0⟩ → |1⟩", "|1⟩ → |0⟩"],
            }),
            GateKind::Y => Some(Self {
                gate,
                axis: [0.0, 1.0, 0.0],
                angle: PI,
                global_phase: PI * 0.5,
                axis_label: BlochAxisLabel::YOnly,
                witness: BlochWitness::DualZ,
                equations: &["|0⟩ → i|1⟩", "|1⟩ → −i|0⟩"],
            }),
            GateKind::Z => Some(Self {
                gate,
                axis: [0.0, 0.0, 1.0],
                angle: PI,
                global_phase: PI * 0.5,
                axis_label: BlochAxisLabel::ZOnly,
                witness: BlochWitness::EquatorialPlus,
                equations: &["|0⟩ → |0⟩", "|1⟩ → −|1⟩"],
            }),
            GateKind::SqrtX => Some(Self {
                gate,
                axis: [1.0, 0.0, 0.0],
                angle: PI * 0.5,
                global_phase: PI * 0.25,
                axis_label: BlochAxisLabel::XOnly,
                witness: BlochWitness::DualZ,
                equations: &[
                    "|0⟩ → ((1+i)|0⟩ + (1−i)|1⟩)/2",
                    "|1⟩ → ((1−i)|0⟩ + (1+i)|1⟩)/2",
                ],
            }),
            GateKind::SqrtXDagger => Some(Self {
                gate,
                axis: [1.0, 0.0, 0.0],
                angle: -PI * 0.5,
                global_phase: -PI * 0.25,
                axis_label: BlochAxisLabel::XOnly,
                witness: BlochWitness::DualZ,
                equations: &[
                    "|0⟩ → ((1−i)|0⟩ + (1+i)|1⟩)/2",
                    "|1⟩ → ((1+i)|0⟩ + (1−i)|1⟩)/2",
                ],
            }),
            GateKind::SqrtY => Some(Self {
                gate,
                axis: [0.0, 1.0, 0.0],
                angle: PI * 0.5,
                global_phase: PI * 0.25,
                axis_label: BlochAxisLabel::YOnly,
                witness: BlochWitness::DualZ,
                equations: &["|0⟩ → (1+i)(|0⟩ + |1⟩)/2", "|1⟩ → (1+i)(−|0⟩ + |1⟩)/2"],
            }),
            GateKind::SqrtYDagger => Some(Self {
                gate,
                axis: [0.0, 1.0, 0.0],
                angle: -PI * 0.5,
                global_phase: -PI * 0.25,
                axis_label: BlochAxisLabel::YOnly,
                witness: BlochWitness::DualZ,
                equations: &["|0⟩ → (1−i)(|0⟩ − |1⟩)/2", "|1⟩ → (1−i)(|0⟩ + |1⟩)/2"],
            }),
            GateKind::QuarterX => Some(Self {
                gate,
                axis: [1.0, 0.0, 0.0],
                angle: PI * 0.25,
                global_phase: PI * 0.125,
                axis_label: BlochAxisLabel::XOnly,
                witness: BlochWitness::DualZ,
                equations: &[
                    "|0⟩ → e^(iπ/8)(cos(π/8)|0⟩ − i sin(π/8)|1⟩)",
                    "|1⟩ → e^(iπ/8)(−i sin(π/8)|0⟩ + cos(π/8)|1⟩)",
                ],
            }),
            GateKind::QuarterXDagger => Some(Self {
                gate,
                axis: [1.0, 0.0, 0.0],
                angle: -PI * 0.25,
                global_phase: -PI * 0.125,
                axis_label: BlochAxisLabel::XOnly,
                witness: BlochWitness::DualZ,
                equations: &[
                    "|0⟩ → e^(−iπ/8)(cos(π/8)|0⟩ + i sin(π/8)|1⟩)",
                    "|1⟩ → e^(−iπ/8)(i sin(π/8)|0⟩ + cos(π/8)|1⟩)",
                ],
            }),
            GateKind::QuarterY => Some(Self {
                gate,
                axis: [0.0, 1.0, 0.0],
                angle: PI * 0.25,
                global_phase: PI * 0.125,
                axis_label: BlochAxisLabel::YOnly,
                witness: BlochWitness::DualZ,
                equations: &[
                    "|0⟩ → e^(iπ/8)(cos(π/8)|0⟩ + sin(π/8)|1⟩)",
                    "|1⟩ → e^(iπ/8)(−sin(π/8)|0⟩ + cos(π/8)|1⟩)",
                ],
            }),
            GateKind::QuarterYDagger => Some(Self {
                gate,
                axis: [0.0, 1.0, 0.0],
                angle: -PI * 0.25,
                global_phase: -PI * 0.125,
                axis_label: BlochAxisLabel::YOnly,
                witness: BlochWitness::DualZ,
                equations: &[
                    "|0⟩ → e^(−iπ/8)(cos(π/8)|0⟩ − sin(π/8)|1⟩)",
                    "|1⟩ → e^(−iπ/8)(sin(π/8)|0⟩ + cos(π/8)|1⟩)",
                ],
            }),
            GateKind::S => Some(Self {
                gate,
                axis: [0.0, 0.0, 1.0],
                angle: PI * 0.5,
                global_phase: PI * 0.25,
                axis_label: BlochAxisLabel::ZOnly,
                witness: BlochWitness::EquatorialPlus,
                equations: &["|0⟩ → |0⟩", "|1⟩ → i|1⟩"],
            }),
            GateKind::SDagger => Some(Self {
                gate,
                axis: [0.0, 0.0, 1.0],
                angle: -PI * 0.5,
                global_phase: -PI * 0.25,
                axis_label: BlochAxisLabel::ZOnly,
                witness: BlochWitness::EquatorialPlus,
                equations: &["|0⟩ → |0⟩", "|1⟩ → −i|1⟩"],
            }),
            GateKind::T => Some(Self {
                gate,
                axis: [0.0, 0.0, 1.0],
                angle: PI * 0.25,
                global_phase: PI * 0.125,
                axis_label: BlochAxisLabel::ZOnly,
                witness: BlochWitness::EquatorialPlus,
                equations: &["|0⟩ → |0⟩", "|1⟩ → e^(iπ/4)|1⟩"],
            }),
            GateKind::TDagger => Some(Self {
                gate,
                axis: [0.0, 0.0, 1.0],
                angle: -PI * 0.25,
                global_phase: -PI * 0.125,
                axis_label: BlochAxisLabel::ZOnly,
                witness: BlochWitness::EquatorialPlus,
                equations: &["|0⟩ → |0⟩", "|1⟩ → e^(−iπ/4)|1⟩"],
            }),
            GateKind::Phase => Some(Self {
                gate,
                axis: [0.0, 0.0, 1.0],
                angle: PI * 0.5,
                global_phase: PI * 0.25,
                axis_label: BlochAxisLabel::ZOnly,
                witness: BlochWitness::EquatorialPlus,
                equations: &["|0⟩ → |0⟩", "|1⟩ → e^(iφ)|1⟩  (φ = π/2)"],
            }),
            GateKind::Rx => Some(Self {
                gate,
                axis: [1.0, 0.0, 0.0],
                angle: PI * 0.5,
                global_phase: 0.0,
                axis_label: BlochAxisLabel::XOnly,
                witness: BlochWitness::DualZ,
                equations: &[
                    "|0⟩ → cos(θ/2)|0⟩ − i sin(θ/2)|1⟩  (θ = π/2)",
                    "|1⟩ → −i sin(θ/2)|0⟩ + cos(θ/2)|1⟩",
                ],
            }),
            GateKind::Ry => Some(Self {
                gate,
                axis: [0.0, 1.0, 0.0],
                angle: PI * 0.5,
                global_phase: 0.0,
                axis_label: BlochAxisLabel::YOnly,
                witness: BlochWitness::DualZ,
                equations: &[
                    "|0⟩ → cos(θ/2)|0⟩ + sin(θ/2)|1⟩  (θ = π/2)",
                    "|1⟩ → −sin(θ/2)|0⟩ + cos(θ/2)|1⟩",
                ],
            }),
            GateKind::Rz => Some(Self {
                gate,
                axis: [0.0, 0.0, 1.0],
                angle: PI * 0.5,
                global_phase: 0.0,
                axis_label: BlochAxisLabel::ZOnly,
                witness: BlochWitness::EquatorialPlus,
                equations: &["|0⟩ → e^(−iθ/2)|0⟩  (θ = π/2)", "|1⟩ → e^(iθ/2)|1⟩"],
            }),
            _ => None,
        }
    }

    pub(super) fn apply_at(self, input: [Amp; 2], t: f32) -> [Amp; 2] {
        let (col0, col1) = self.rows_at(t);
        let a0 = cadd(cmul(col0[0], input[0]), cmul(col1[0], input[1]));
        let a1 = cadd(cmul(col0[1], input[0]), cmul(col1[1], input[1]));
        [a0, a1]
    }

    pub(super) fn rows_at(self, t: f32) -> ([Amp; 2], [Amp; 2]) {
        let t = t.clamp(0.0, 1.0);
        let half = self.angle * 0.5 * t;
        let c = half.cos();
        let s = half.sin();
        let g_angle = self.global_phase * t;
        let global = Amp {
            re: g_angle.cos(),
            im: g_angle.sin(),
        };
        let [nx, ny, nz] = self.axis;

        let u00 = cmul(global, Amp { re: c, im: -s * nz });
        let u01 = cmul(
            global,
            Amp {
                re: -s * ny,
                im: -s * nx,
            },
        );
        let u10 = cmul(
            global,
            Amp {
                re: s * ny,
                im: -s * nx,
            },
        );
        let u11 = cmul(global, Amp { re: c, im: s * nz });

        ([u00, u10], [u01, u11])
    }
}

#[derive(Clone, Copy)]
pub(super) struct UnitaryStageMetrics {
    amps_width: f32,
    left_width: f32,
    row_height: f32,
    rows_height: f32,
    width: f32,
    stage_height: f32,
    total_height: f32,
}

impl UnitaryStageMetrics {
    pub(super) fn new(equation_count: usize) -> Self {
        let amps_width = CIRCLE * 2.0 + CIRCLE_GAP;
        let conn_w = WIRE + GATE_BODY + WIRE;
        let left_width = amps_width + SECTION_GAP + conn_w + SECTION_GAP + amps_width;
        let row_height = CIRCLE + ROW_LABEL_ROOM;
        let rows_height = row_height * 2.0 + ROW_GAP;
        let inner_h = rows_height.max(BLOCH_PANE_H);
        let width = STAGE_PAD_X * 2.0
            + left_width
            + STAGE_LEFT_TO_DIVIDER
            + 1.0
            + STAGE_DIVIDER_TO_BLOCH
            + BLOCH_PANE_W;
        let stage_height = STAGE_PAD_Y * 2.0 + inner_h;
        let eq_height = if equation_count == 0 {
            0.0
        } else {
            EQUATION_GAP + equation_count as f32 * EQUATION_LINE_H
        };
        Self {
            amps_width,
            left_width,
            row_height,
            rows_height,
            width,
            stage_height,
            total_height: stage_height + eq_height,
        }
    }

    pub(super) fn size(self) -> egui::Vec2 {
        egui::vec2(self.width, self.total_height)
    }

    pub(super) fn width(self) -> f32 {
        self.width
    }

    pub(super) fn stage_height(self) -> f32 {
        self.stage_height
    }

    pub(super) fn rows_height(self) -> f32 {
        self.rows_height
    }

    pub(super) fn row_height(self) -> f32 {
        self.row_height
    }

    pub(super) fn amps_width(self) -> f32 {
        self.amps_width
    }

    pub(super) fn left_width(self) -> f32 {
        self.left_width
    }
}

pub(super) fn animation_state(elapsed_secs: f64, reduced_motion: bool) -> (f32, bool) {
    if reduced_motion {
        return (1.0, false);
    }
    let phase = elapsed_secs.max(0.0).rem_euclid(CYCLE_SECS);
    if phase < HOLD_START_SECS {
        (0.0, false)
    } else if phase < HOLD_START_SECS + FORWARD_SECS {
        let u = ((phase - HOLD_START_SECS) / FORWARD_SECS) as f32;
        (smoothstep(u), true)
    } else {
        (1.0, false)
    }
}

fn smoothstep(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn cadd(a: Amp, b: Amp) -> Amp {
    Amp {
        re: a.re + b.re,
        im: a.im + b.im,
    }
}

fn cmul(a: Amp, b: Amp) -> Amp {
    Amp {
        re: a.re * b.re - a.im * b.im,
        im: a.re * b.im + a.im * b.re,
    }
}

pub(super) fn amps_to_bloch(amps: [Amp; 2]) -> [f32; 3] {
    let a = amps[0];
    let b = amps[1];
    let bx = 2.0 * (a.re * b.re + a.im * b.im);
    let by = 2.0 * (a.re * b.im - a.im * b.re);
    let bz = (a.re * a.re + a.im * a.im) - (b.re * b.re + b.im * b.im);
    [bx, by, bz]
}

pub(super) fn bloch_project_clamped(b: [f32; 3], center: egui::Pos2, radius: f32) -> egui::Pos2 {
    let p = 4.0_f32;
    let px = 1.0_f32;
    let py = -1.0_f32;
    let x_3d = b[1];
    let y_3d = -b[2];
    let z_3d = b[0];
    let factor = p / (p - z_3d);
    let sx = px + factor * (x_3d - px);
    let sy = py + factor * (y_3d - py);
    let raw = egui::vec2(sx, sy) * radius;
    let len = raw.length();
    let clamped = if len > radius && radius > 0.0 {
        raw * (radius / len)
    } else {
        raw
    };
    center + clamped
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_unitary_stage(
    painter: &egui::Painter,
    card_rect: egui::Rect,
    text_end_y: f32,
    info: &GateInfo,
    spec: UnitaryStageSpec,
    colors: &Colors,
    metrics: UnitaryStageMetrics,
    elapsed_secs: f64,
    reduced_motion: bool,
) {
    let stage_top = text_end_y
        - if info.paragraphs.is_empty() {
            0.0
        } else {
            PARA_GAP
        }
        + DIAGRAM_GAP;
    let stage_left = card_rect.center().x - metrics.width * 0.5;
    let stage_rect = egui::Rect::from_min_size(
        egui::pos2(stage_left, stage_top),
        egui::vec2(metrics.width, metrics.stage_height),
    );

    let rounding = egui::CornerRadius::same(8);
    painter.rect_filled(stage_rect, rounding, colors.bloch_sphere_bg);
    painter.rect_stroke(
        stage_rect,
        rounding,
        egui::Stroke::new(1.0, colors.state_outline_zero),
        egui::StrokeKind::Inside,
    );

    let (t, in_flight) = animation_state(elapsed_secs, reduced_motion);
    let (row0_out, row1_out) = spec.rows_at(t);
    let output_tone = if in_flight {
        CircleTone::InFlight
    } else {
        CircleTone::Settled
    };

    let left_x = stage_rect.min.x + STAGE_PAD_X;
    let inner_h = metrics.stage_height - STAGE_PAD_Y * 2.0;
    let rows_top = stage_rect.min.y + STAGE_PAD_Y + (inner_h - metrics.rows_height) * 0.5;
    let rows = [(KET0, row0_out), (KET1, row1_out)];
    for (row_idx, (from_amps, to_amps)) in rows.iter().enumerate() {
        let row_top = rows_top + row_idx as f32 * (metrics.row_height + ROW_GAP);
        let row_center_y = row_top + CIRCLE * 0.5;
        draw_tooltip_amps_with_tone(
            painter,
            left_x,
            row_top,
            from_amps,
            colors,
            CircleTone::Settled,
        );
        let conn_x = left_x + metrics.amps_width + SECTION_GAP;
        draw_connector_and_gate(painter, conn_x, row_center_y, spec.gate, colors);
        let out_x = conn_x + WIRE + GATE_BODY + WIRE + SECTION_GAP;
        draw_tooltip_amps_with_tone(painter, out_x, row_top, to_amps, colors, output_tone);
    }

    let divider_x = left_x + metrics.left_width + STAGE_LEFT_TO_DIVIDER;
    painter.line_segment(
        [
            egui::pos2(divider_x, stage_rect.min.y + STAGE_PAD_Y),
            egui::pos2(divider_x, stage_rect.max.y - STAGE_PAD_Y),
        ],
        egui::Stroke::new(1.0, colors.state_outline_zero),
    );

    let bloch_left = divider_x + 1.0 + STAGE_DIVIDER_TO_BLOCH;
    let bloch_center = egui::pos2(bloch_left + BLOCH_PANE_W * 0.5, stage_rect.center().y);
    paint_dual_bloch_sphere(
        painter,
        bloch_center,
        BLOCH_RADIUS,
        spec,
        t,
        in_flight,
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

pub(super) fn paint_bloch_wireframe(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    colors: &Colors,
) {
    let line_stroke = egui::Stroke::new(1.0, colors.bloch_sphere_lines);
    painter.circle_filled(center, radius, colors.surface);
    painter.circle_stroke(center, radius, line_stroke);

    let projected_ring = |point_at: fn(f32) -> [f32; 3]| -> Vec<egui::Pos2> {
        (0..=64)
            .map(|i| {
                let a = i as f32 / 64.0 * TAU;
                bloch_project_clamped(point_at(a), center, radius)
            })
            .collect()
    };
    painter.add(egui::Shape::line(
        projected_ring(|a| [a.cos(), a.sin(), 0.0]),
        line_stroke,
    ));
    painter.add(egui::Shape::line(
        projected_ring(|a| [a.cos(), 0.0, a.sin()]),
        line_stroke,
    ));

    painter.line_segment(
        [
            egui::pos2(center.x, center.y - radius),
            egui::pos2(center.x, center.y + radius),
        ],
        line_stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x - radius, center.y),
            egui::pos2(center.x + radius, center.y),
        ],
        line_stroke,
    );
    let x_pos = bloch_project_clamped([1.0, 0.0, 0.0], center, radius);
    let x_neg = bloch_project_clamped([-1.0, 0.0, 0.0], center, radius);
    painter.line_segment([x_pos, x_neg], line_stroke);

    let label_font = egui::FontId::monospace(10.0);
    painter.text(
        egui::pos2(center.x, center.y - radius - 9.0),
        egui::Align2::CENTER_CENTER,
        "|0⟩",
        label_font.clone(),
        colors.text,
    );
    painter.text(
        egui::pos2(center.x, center.y + radius + 9.0),
        egui::Align2::CENTER_CENTER,
        "|1⟩",
        label_font,
        colors.text,
    );
}

fn paint_dual_bloch_sphere(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    spec: UnitaryStageSpec,
    t: f32,
    in_flight: bool,
    colors: &Colors,
) {
    paint_bloch_wireframe(painter, center, radius, colors);
    let x_diag = radius * 0.339;

    let axis_pos = bloch_project_clamped(spec.axis, center, radius);
    let axis_dir = (axis_pos - center).normalized();
    let axis_half_len = if spec.axis_label == BlochAxisLabel::ZOnly {
        radius * 1.08
    } else {
        radius * 1.24
    };
    paint_dashed_line(
        painter,
        center - axis_dir * axis_half_len,
        center + axis_dir * axis_half_len,
        4.0,
        3.0,
        egui::Stroke::new(1.25, colors.span_resize_handle_bg_hover),
    );

    let label_font = egui::FontId::monospace(10.0);
    match spec.axis_label {
        BlochAxisLabel::Hadamard => {
            painter.text(
                egui::pos2(center.x - x_diag - 9.0, center.y + x_diag + 7.0),
                egui::Align2::CENTER_CENTER,
                "X",
                label_font,
                colors.text,
            );
        }
        BlochAxisLabel::XOnly => {
            painter.text(
                egui::pos2(center.x - x_diag - 14.0, center.y + x_diag + 2.0),
                egui::Align2::CENTER_CENTER,
                "X",
                label_font,
                colors.span_resize_handle_bg_hover,
            );
        }
        BlochAxisLabel::YOnly => {
            painter.text(
                egui::pos2(center.x + radius + 12.0, center.y - 8.0),
                egui::Align2::CENTER_CENTER,
                "Y",
                label_font,
                colors.span_resize_handle_bg_hover,
            );
        }
        BlochAxisLabel::ZOnly => {
            painter.text(
                egui::pos2(center.x + 15.0, center.y - radius - 8.0),
                egui::Align2::CENTER_CENTER,
                "Z",
                label_font,
                colors.span_resize_handle_bg_hover,
            );
        }
    }

    if t > 0.01 {
        let steps = ((t * 36.0).ceil() as usize).clamp(4, 36);
        let alpha_a = if in_flight { 0.85 } else { 0.45 };
        let alpha_b = if in_flight { 0.45 } else { 0.25 };
        match spec.witness {
            BlochWitness::DualZ => {
                let mut trail_a = Vec::with_capacity(steps + 1);
                let mut trail_b = Vec::with_capacity(steps + 1);
                for i in 0..=steps {
                    let u = t * (i as f32 / steps as f32);
                    let (r0, r1) = spec.rows_at(u);
                    trail_a.push(bloch_project_clamped(amps_to_bloch(r0), center, radius));
                    trail_b.push(bloch_project_clamped(amps_to_bloch(r1), center, radius));
                }
                painter.add(egui::Shape::line(
                    trail_b,
                    egui::Stroke::new(1.5, colors.drag_fill.linear_multiply(alpha_b)),
                ));
                painter.add(egui::Shape::line(
                    trail_a,
                    egui::Stroke::new(1.75, colors.drag_fill.linear_multiply(alpha_a)),
                ));
            }
            BlochWitness::EquatorialPlus => {
                let mut trail = Vec::with_capacity(steps + 1);
                for i in 0..=steps {
                    let u = t * (i as f32 / steps as f32);
                    let state = spec.apply_at(KET_PLUS, u);
                    trail.push(bloch_project_clamped(amps_to_bloch(state), center, radius));
                }
                painter.add(egui::Shape::line(
                    trail,
                    egui::Stroke::new(1.75, colors.drag_fill.linear_multiply(alpha_a)),
                ));
            }
        }
    }

    let base_vec_color = if in_flight {
        colors.drag_fill
    } else {
        colors.bloch_vector_line
    };
    match spec.witness {
        BlochWitness::DualZ => {
            let (row0, row1) = spec.rows_at(t);
            let tip_a = bloch_project_clamped(amps_to_bloch(row0), center, radius);
            let tip_b = bloch_project_clamped(amps_to_bloch(row1), center, radius);
            paint_bloch_arrow(painter, center, tip_b, base_vec_color.linear_multiply(0.55));
            paint_bloch_arrow(painter, center, tip_a, base_vec_color);
        }
        BlochWitness::EquatorialPlus => {
            let state = spec.apply_at(KET_PLUS, t);
            let tip = bloch_project_clamped(amps_to_bloch(state), center, radius);
            paint_bloch_arrow(painter, center, tip, base_vec_color);
        }
    }
    painter.circle_filled(center, 2.2, base_vec_color);
}

pub(super) fn paint_bloch_arrow(
    painter: &egui::Painter,
    origin: egui::Pos2,
    tip: egui::Pos2,
    color: egui::Color32,
) {
    let delta = tip - origin;
    let len = delta.length();
    if len < 1.0 {
        return;
    }
    let dir = delta / len;
    let perp = egui::vec2(-dir.y, dir.x);
    let head_len = 6.5_f32.min(len * 0.45);
    let head_half_w = 3.2;
    let shaft_end = tip - dir * (head_len * 0.7);
    painter.line_segment([origin, shaft_end], egui::Stroke::new(1.75, color));
    let base = tip - dir * head_len;
    painter.add(egui::Shape::convex_polygon(
        vec![tip, base + perp * head_half_w, base - perp * head_half_w],
        color,
        egui::Stroke::NONE,
    ));
}

fn paint_dashed_line(
    painter: &egui::Painter,
    from: egui::Pos2,
    to: egui::Pos2,
    dash_len: f32,
    gap_len: f32,
    stroke: egui::Stroke,
) {
    let delta = to - from;
    let total = delta.length();
    if total < 1e-3 {
        return;
    }
    let dir = delta / total;
    let mut dist = 0.0;
    while dist < total {
        let seg_end = (dist + dash_len).min(total);
        painter.line_segment([from + dir * dist, from + dir * seg_end], stroke);
        dist += dash_len + gap_len;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_4;

    #[test]
    fn hadamard_power_boundaries_match_identity_and_hadamard() {
        let spec = UnitaryStageSpec::for_gate(GateKind::H).unwrap();
        let (r0_start, r1_start) = spec.rows_at(0.0);
        assert!((r0_start[0].re - 1.0).abs() < 1e-5 && r0_start[1].probability() < 1e-6);
        assert!(r1_start[0].probability() < 1e-6 && (r1_start[1].re - 1.0).abs() < 1e-5);

        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((r0_end[1].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((r1_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((r1_end[1].re + FRAC_1_SQRT_2).abs() < 1e-5);
    }

    #[test]
    fn hadamard_midpoint_row1_ket1_phase_is_positive_counter_clockwise() {
        let spec = UnitaryStageSpec::for_gate(GateKind::H).unwrap();
        let (_r0, r1) = spec.rows_at(0.5);
        let phase = r1[1].phase();
        assert!(
            phase > 1.3 && phase < 1.5,
            "unexpected midpoint phase: {phase}"
        );
        assert!((r1[1].probability() - 0.75).abs() < 1e-5);
    }

    #[test]
    fn hadamard_midpoint_bloch_vectors_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::H).unwrap();
        let (r0, r1) = spec.rows_at(0.5);
        let b0 = amps_to_bloch(r0);
        let b1 = amps_to_bloch(r1);
        assert!((b0[0] - 0.5).abs() < 1e-5);
        assert!((b0[1] + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b0[2] - 0.5).abs() < 1e-5);
        assert!((b1[0] + 0.5).abs() < 1e-5);
        assert!((b1[1] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b1[2] + 0.5).abs() < 1e-5);
    }

    #[test]
    fn pauli_x_power_boundaries_and_midpoint_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::X).unwrap();
        let (r0_start, r1_start) = spec.rows_at(0.0);
        assert!((r0_start[0].re - 1.0).abs() < 1e-5 && r0_start[1].probability() < 1e-6);
        assert!(r1_start[0].probability() < 1e-6 && (r1_start[1].re - 1.0).abs() < 1e-5);

        let (r0_mid, r1_mid) = spec.rows_at(0.5);
        assert!((r0_mid[0].probability() - 0.5).abs() < 1e-5);
        assert!((r0_mid[1].probability() - 0.5).abs() < 1e-5);
        assert!((r0_mid[0].phase() - FRAC_PI_4).abs() < 1e-5);
        assert!((r0_mid[1].phase() + FRAC_PI_4).abs() < 1e-5);
        assert!((r1_mid[0].phase() + FRAC_PI_4).abs() < 1e-5);
        assert!((r1_mid[1].phase() - FRAC_PI_4).abs() < 1e-5);

        let b0 = amps_to_bloch(r0_mid);
        let b1 = amps_to_bloch(r1_mid);
        assert!(b0[0].abs() < 1e-5 && (b0[1] + 1.0).abs() < 1e-5 && b0[2].abs() < 1e-5);
        assert!(b1[0].abs() < 1e-5 && (b1[1] - 1.0).abs() < 1e-5 && b1[2].abs() < 1e-5);

        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!(r0_end[0].probability() < 1e-6 && (r0_end[1].re - 1.0).abs() < 1e-5);
        assert!((r1_end[0].re - 1.0).abs() < 1e-5 && r1_end[1].probability() < 1e-6);
    }

    #[test]
    fn pauli_y_power_boundaries_and_midpoint_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::Y).unwrap();
        let (r0_mid, r1_mid) = spec.rows_at(0.5);
        let b0 = amps_to_bloch(r0_mid);
        let b1 = amps_to_bloch(r1_mid);
        assert!((b0[0] - 1.0).abs() < 1e-5 && b0[1].abs() < 1e-5 && b0[2].abs() < 1e-5);
        assert!((b1[0] + 1.0).abs() < 1e-5 && b1[1].abs() < 1e-5 && b1[2].abs() < 1e-5);

        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!(r0_end[0].probability() < 1e-6 && (r0_end[1].im - 1.0).abs() < 1e-5);
        assert!((r1_end[0].im + 1.0).abs() < 1e-5 && r1_end[1].probability() < 1e-6);
    }

    #[test]
    fn pauli_z_power_boundaries_and_equatorial_witness_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::Z).unwrap();
        let (r0_mid, r1_mid) = spec.rows_at(0.5);
        assert!((r0_mid[0].re - 1.0).abs() < 1e-5);
        assert!((r1_mid[1].im - 1.0).abs() < 1e-5);

        let b_mid = amps_to_bloch(spec.apply_at(KET_PLUS, 0.5));
        assert!(b_mid[0].abs() < 1e-5 && (b_mid[1] - 1.0).abs() < 1e-5 && b_mid[2].abs() < 1e-5);

        let b_end = amps_to_bloch(spec.apply_at(KET_PLUS, 1.0));
        assert!((b_end[0] + 1.0).abs() < 1e-5 && b_end[1].abs() < 1e-5 && b_end[2].abs() < 1e-5);
    }

    #[test]
    fn sqrt_x_power_boundaries_and_midpoint_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::SqrtX).unwrap();
        let (r0_mid, r1_mid) = spec.rows_at(0.5);
        let b0_mid = amps_to_bloch(r0_mid);
        let b1_mid = amps_to_bloch(r1_mid);
        assert!(b0_mid[0].abs() < 1e-5);
        assert!((b0_mid[1] + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b0_mid[2] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!(b1_mid[0].abs() < 1e-5);
        assert!((b1_mid[1] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b1_mid[2] + FRAC_1_SQRT_2).abs() < 1e-5);

        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - 0.5).abs() < 1e-5 && (r0_end[0].im - 0.5).abs() < 1e-5);
        assert!((r0_end[1].re - 0.5).abs() < 1e-5 && (r0_end[1].im + 0.5).abs() < 1e-5);
        assert!((r1_end[0].re - 0.5).abs() < 1e-5 && (r1_end[0].im + 0.5).abs() < 1e-5);
        assert!((r1_end[1].re - 0.5).abs() < 1e-5 && (r1_end[1].im - 0.5).abs() < 1e-5);

        let b0_end = amps_to_bloch(r0_end);
        let b1_end = amps_to_bloch(r1_end);
        assert!(b0_end[0].abs() < 1e-5 && (b0_end[1] + 1.0).abs() < 1e-5 && b0_end[2].abs() < 1e-5);
        assert!(b1_end[0].abs() < 1e-5 && (b1_end[1] - 1.0).abs() < 1e-5 && b1_end[2].abs() < 1e-5);
    }

    #[test]
    fn sqrt_x_dagger_power_boundaries_and_midpoint_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::SqrtXDagger).unwrap();
        let (r0_mid, r1_mid) = spec.rows_at(0.5);
        let b0_mid = amps_to_bloch(r0_mid);
        let b1_mid = amps_to_bloch(r1_mid);
        assert!(b0_mid[0].abs() < 1e-5);
        assert!((b0_mid[1] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b0_mid[2] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!(b1_mid[0].abs() < 1e-5);
        assert!((b1_mid[1] + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b1_mid[2] + FRAC_1_SQRT_2).abs() < 1e-5);

        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - 0.5).abs() < 1e-5 && (r0_end[0].im + 0.5).abs() < 1e-5);
        assert!((r0_end[1].re - 0.5).abs() < 1e-5 && (r0_end[1].im - 0.5).abs() < 1e-5);
        assert!((r1_end[0].re - 0.5).abs() < 1e-5 && (r1_end[0].im - 0.5).abs() < 1e-5);
        assert!((r1_end[1].re - 0.5).abs() < 1e-5 && (r1_end[1].im + 0.5).abs() < 1e-5);

        let b0_end = amps_to_bloch(r0_end);
        let b1_end = amps_to_bloch(r1_end);
        assert!(b0_end[0].abs() < 1e-5 && (b0_end[1] - 1.0).abs() < 1e-5 && b0_end[2].abs() < 1e-5);
        assert!(b1_end[0].abs() < 1e-5 && (b1_end[1] + 1.0).abs() < 1e-5 && b1_end[2].abs() < 1e-5);
    }

    #[test]
    fn sqrt_y_power_boundaries_and_midpoint_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::SqrtY).unwrap();
        let (r0_mid, r1_mid) = spec.rows_at(0.5);
        let b0_mid = amps_to_bloch(r0_mid);
        let b1_mid = amps_to_bloch(r1_mid);
        assert!((b0_mid[0] - FRAC_1_SQRT_2).abs() < 1e-5 && b0_mid[1].abs() < 1e-5);
        assert!((b0_mid[2] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b1_mid[0] + FRAC_1_SQRT_2).abs() < 1e-5 && b1_mid[1].abs() < 1e-5);
        assert!((b1_mid[2] + FRAC_1_SQRT_2).abs() < 1e-5);

        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - 0.5).abs() < 1e-5 && (r0_end[0].im - 0.5).abs() < 1e-5);
        assert!((r0_end[1].re - 0.5).abs() < 1e-5 && (r0_end[1].im - 0.5).abs() < 1e-5);
        assert!((r1_end[0].re + 0.5).abs() < 1e-5 && (r1_end[0].im + 0.5).abs() < 1e-5);
        assert!((r1_end[1].re - 0.5).abs() < 1e-5 && (r1_end[1].im - 0.5).abs() < 1e-5);

        let b0_end = amps_to_bloch(r0_end);
        let b1_end = amps_to_bloch(r1_end);
        assert!((b0_end[0] - 1.0).abs() < 1e-5 && b0_end[1].abs() < 1e-5 && b0_end[2].abs() < 1e-5);
        assert!((b1_end[0] + 1.0).abs() < 1e-5 && b1_end[1].abs() < 1e-5 && b1_end[2].abs() < 1e-5);
    }

    #[test]
    fn sqrt_y_dagger_power_boundaries_and_midpoint_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::SqrtYDagger).unwrap();
        let (r0_mid, r1_mid) = spec.rows_at(0.5);
        let b0_mid = amps_to_bloch(r0_mid);
        let b1_mid = amps_to_bloch(r1_mid);
        assert!((b0_mid[0] + FRAC_1_SQRT_2).abs() < 1e-5 && b0_mid[1].abs() < 1e-5);
        assert!((b0_mid[2] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b1_mid[0] - FRAC_1_SQRT_2).abs() < 1e-5 && b1_mid[1].abs() < 1e-5);
        assert!((b1_mid[2] + FRAC_1_SQRT_2).abs() < 1e-5);

        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - 0.5).abs() < 1e-5 && (r0_end[0].im + 0.5).abs() < 1e-5);
        assert!((r0_end[1].re + 0.5).abs() < 1e-5 && (r0_end[1].im - 0.5).abs() < 1e-5);
        assert!((r1_end[0].re - 0.5).abs() < 1e-5 && (r1_end[0].im + 0.5).abs() < 1e-5);
        assert!((r1_end[1].re - 0.5).abs() < 1e-5 && (r1_end[1].im + 0.5).abs() < 1e-5);

        let b0_end = amps_to_bloch(r0_end);
        let b1_end = amps_to_bloch(r1_end);
        assert!((b0_end[0] + 1.0).abs() < 1e-5 && b0_end[1].abs() < 1e-5 && b0_end[2].abs() < 1e-5);
        assert!((b1_end[0] - 1.0).abs() < 1e-5 && b1_end[1].abs() < 1e-5 && b1_end[2].abs() < 1e-5);
    }

    #[test]
    fn quarter_turn_stage_endpoints_match_gate_matrices() {
        use crate::gates::gate_params;
        use crate::qubit_bit::QubitBit;

        let mismatches: Vec<_> = [
            GateKind::QuarterX,
            GateKind::QuarterXDagger,
            GateKind::QuarterY,
            GateKind::QuarterYDagger,
        ]
        .into_iter()
        .filter(|&gate| {
            let (ket0, ket1) = UnitaryStageSpec::for_gate(gate).unwrap().rows_at(1.0);
            let [m00, m01, m10, m11] = gate_params(gate, QubitBit::new(0), 2).matrix();
            [ket0[0], ket0[1], ket1[0], ket1[1]]
                .into_iter()
                .zip([m00, m10, m01, m11])
                .any(|(amp, [re, im])| !((amp.re - re).abs() < 1e-6 && (amp.im - im).abs() < 1e-6))
        })
        .collect();
        assert_eq!(mismatches, []);
    }

    #[test]
    fn quarter_x_power_matches_params_matrix_and_right_hand_bloch_rotation() {
        let spec = UnitaryStageSpec::for_gate(GateKind::QuarterX).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        let c = 0.5 + 0.5 * FRAC_1_SQRT_2;
        let d = 0.5 - 0.5 * FRAC_1_SQRT_2;
        let s = 0.5 * FRAC_1_SQRT_2;
        assert!((r0_end[0].re - c).abs() < 1e-5 && (r0_end[0].im - s).abs() < 1e-5);
        assert!((r0_end[1].re - d).abs() < 1e-5 && (r0_end[1].im + s).abs() < 1e-5);
        assert!((r1_end[0].re - d).abs() < 1e-5 && (r1_end[0].im + s).abs() < 1e-5);
        assert!((r1_end[1].re - c).abs() < 1e-5 && (r1_end[1].im - s).abs() < 1e-5);

        let b0_end = amps_to_bloch(r0_end);
        let b1_end = amps_to_bloch(r1_end);
        assert!(b0_end[0].abs() < 1e-5);
        assert!((b0_end[1] + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b0_end[2] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!(b1_end[0].abs() < 1e-5);
        assert!((b1_end[1] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b1_end[2] + FRAC_1_SQRT_2).abs() < 1e-5);
    }

    #[test]
    fn quarter_x_dagger_power_matches_params_matrix_and_right_hand_bloch_rotation() {
        let spec = UnitaryStageSpec::for_gate(GateKind::QuarterXDagger).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        let c = 0.5 + 0.5 * FRAC_1_SQRT_2;
        let d = 0.5 - 0.5 * FRAC_1_SQRT_2;
        let s = 0.5 * FRAC_1_SQRT_2;
        assert!((r0_end[0].re - c).abs() < 1e-5 && (r0_end[0].im + s).abs() < 1e-5);
        assert!((r0_end[1].re - d).abs() < 1e-5 && (r0_end[1].im - s).abs() < 1e-5);
        assert!((r1_end[0].re - d).abs() < 1e-5 && (r1_end[0].im - s).abs() < 1e-5);
        assert!((r1_end[1].re - c).abs() < 1e-5 && (r1_end[1].im + s).abs() < 1e-5);

        let b0_end = amps_to_bloch(r0_end);
        let b1_end = amps_to_bloch(r1_end);
        assert!(b0_end[0].abs() < 1e-5);
        assert!((b0_end[1] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b0_end[2] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!(b1_end[0].abs() < 1e-5);
        assert!((b1_end[1] + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b1_end[2] + FRAC_1_SQRT_2).abs() < 1e-5);
    }

    #[test]
    fn quarter_y_power_matches_params_matrix_and_right_hand_bloch_rotation() {
        let spec = UnitaryStageSpec::for_gate(GateKind::QuarterY).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        let c = 0.5 + 0.5 * FRAC_1_SQRT_2;
        let d = 0.5 - 0.5 * FRAC_1_SQRT_2;
        let s = 0.5 * FRAC_1_SQRT_2;
        assert!((r0_end[0].re - c).abs() < 1e-5 && (r0_end[0].im - s).abs() < 1e-5);
        assert!((r0_end[1].re - s).abs() < 1e-5 && (r0_end[1].im - d).abs() < 1e-5);
        assert!((r1_end[0].re + s).abs() < 1e-5 && (r1_end[0].im + d).abs() < 1e-5);
        assert!((r1_end[1].re - c).abs() < 1e-5 && (r1_end[1].im - s).abs() < 1e-5);

        let b0_end = amps_to_bloch(r0_end);
        let b1_end = amps_to_bloch(r1_end);
        assert!((b0_end[0] - FRAC_1_SQRT_2).abs() < 1e-5 && b0_end[1].abs() < 1e-5);
        assert!((b0_end[2] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b1_end[0] + FRAC_1_SQRT_2).abs() < 1e-5 && b1_end[1].abs() < 1e-5);
        assert!((b1_end[2] + FRAC_1_SQRT_2).abs() < 1e-5);
    }

    #[test]
    fn quarter_y_dagger_power_matches_params_matrix_and_right_hand_bloch_rotation() {
        let spec = UnitaryStageSpec::for_gate(GateKind::QuarterYDagger).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        let c = 0.5 + 0.5 * FRAC_1_SQRT_2;
        let d = 0.5 - 0.5 * FRAC_1_SQRT_2;
        let s = 0.5 * FRAC_1_SQRT_2;
        assert!((r0_end[0].re - c).abs() < 1e-5 && (r0_end[0].im + s).abs() < 1e-5);
        assert!((r0_end[1].re + s).abs() < 1e-5 && (r0_end[1].im - d).abs() < 1e-5);
        assert!((r1_end[0].re - s).abs() < 1e-5 && (r1_end[0].im + d).abs() < 1e-5);
        assert!((r1_end[1].re - c).abs() < 1e-5 && (r1_end[1].im + s).abs() < 1e-5);

        let b0_end = amps_to_bloch(r0_end);
        let b1_end = amps_to_bloch(r1_end);
        assert!((b0_end[0] + FRAC_1_SQRT_2).abs() < 1e-5 && b0_end[1].abs() < 1e-5);
        assert!((b0_end[2] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b1_end[0] - FRAC_1_SQRT_2).abs() < 1e-5 && b1_end[1].abs() < 1e-5);
        assert!((b1_end[2] + FRAC_1_SQRT_2).abs() < 1e-5);
    }

    #[test]
    fn s_gate_power_and_equatorial_witness_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::S).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - 1.0).abs() < 1e-5 && r0_end[1].probability() < 1e-6);
        assert!(r1_end[0].probability() < 1e-6 && (r1_end[1].im - 1.0).abs() < 1e-5);

        let b_mid = amps_to_bloch(spec.apply_at(KET_PLUS, 0.5));
        assert!((b_mid[0] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b_mid[1] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!(b_mid[2].abs() < 1e-5);

        let b_end = amps_to_bloch(spec.apply_at(KET_PLUS, 1.0));
        assert!(b_end[0].abs() < 1e-5 && (b_end[1] - 1.0).abs() < 1e-5 && b_end[2].abs() < 1e-5);
    }

    #[test]
    fn s_dagger_gate_power_and_equatorial_witness_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::SDagger).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - 1.0).abs() < 1e-5 && r0_end[1].probability() < 1e-6);
        assert!(r1_end[0].probability() < 1e-6 && (r1_end[1].im + 1.0).abs() < 1e-5);

        let b_mid = amps_to_bloch(spec.apply_at(KET_PLUS, 0.5));
        assert!((b_mid[0] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b_mid[1] + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!(b_mid[2].abs() < 1e-5);

        let b_end = amps_to_bloch(spec.apply_at(KET_PLUS, 1.0));
        assert!(b_end[0].abs() < 1e-5 && (b_end[1] + 1.0).abs() < 1e-5 && b_end[2].abs() < 1e-5);
    }

    #[test]
    fn t_gate_power_and_equatorial_witness_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::T).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - 1.0).abs() < 1e-5 && r0_end[1].probability() < 1e-6);
        assert!(r1_end[0].probability() < 1e-6);
        assert!((r1_end[1].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((r1_end[1].im - FRAC_1_SQRT_2).abs() < 1e-5);

        let b_end = amps_to_bloch(spec.apply_at(KET_PLUS, 1.0));
        assert!((b_end[0] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b_end[1] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!(b_end[2].abs() < 1e-5);
    }

    #[test]
    fn t_dagger_gate_power_and_equatorial_witness_follow_right_hand_rule() {
        let spec = UnitaryStageSpec::for_gate(GateKind::TDagger).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - 1.0).abs() < 1e-5 && r0_end[1].probability() < 1e-6);
        assert!(r1_end[0].probability() < 1e-6);
        assert!((r1_end[1].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((r1_end[1].im + FRAC_1_SQRT_2).abs() < 1e-5);

        let b_end = amps_to_bloch(spec.apply_at(KET_PLUS, 1.0));
        assert!((b_end[0] - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((b_end[1] + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!(b_end[2].abs() < 1e-5);
    }

    #[test]
    fn phase_gate_default_angle_matches_params_and_equatorial_witness() {
        let spec = UnitaryStageSpec::for_gate(GateKind::Phase).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - 1.0).abs() < 1e-5 && r0_end[1].probability() < 1e-6);
        assert!(r1_end[0].probability() < 1e-6 && (r1_end[1].im - 1.0).abs() < 1e-5);

        let b_end = amps_to_bloch(spec.apply_at(KET_PLUS, 1.0));
        assert!(b_end[0].abs() < 1e-5 && (b_end[1] - 1.0).abs() < 1e-5 && b_end[2].abs() < 1e-5);
    }

    #[test]
    fn rx_gate_default_angle_matches_su2_matrix_and_right_hand_bloch_rotation() {
        let spec = UnitaryStageSpec::for_gate(GateKind::Rx).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5 && r0_end[0].im.abs() < 1e-5);
        assert!(r0_end[1].re.abs() < 1e-5 && (r0_end[1].im + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!(r1_end[0].re.abs() < 1e-5 && (r1_end[0].im + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((r1_end[1].re - FRAC_1_SQRT_2).abs() < 1e-5 && r1_end[1].im.abs() < 1e-5);

        let b0_end = amps_to_bloch(r0_end);
        let b1_end = amps_to_bloch(r1_end);
        assert!(b0_end[0].abs() < 1e-5 && (b0_end[1] + 1.0).abs() < 1e-5 && b0_end[2].abs() < 1e-5);
        assert!(b1_end[0].abs() < 1e-5 && (b1_end[1] - 1.0).abs() < 1e-5 && b1_end[2].abs() < 1e-5);
    }

    #[test]
    fn ry_gate_default_angle_matches_su2_matrix_and_right_hand_bloch_rotation() {
        let spec = UnitaryStageSpec::for_gate(GateKind::Ry).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5 && r0_end[0].im.abs() < 1e-5);
        assert!((r0_end[1].re - FRAC_1_SQRT_2).abs() < 1e-5 && r0_end[1].im.abs() < 1e-5);
        assert!((r1_end[0].re + FRAC_1_SQRT_2).abs() < 1e-5 && r1_end[0].im.abs() < 1e-5);
        assert!((r1_end[1].re - FRAC_1_SQRT_2).abs() < 1e-5 && r1_end[1].im.abs() < 1e-5);

        let b0_end = amps_to_bloch(r0_end);
        let b1_end = amps_to_bloch(r1_end);
        assert!((b0_end[0] - 1.0).abs() < 1e-5 && b0_end[1].abs() < 1e-5 && b0_end[2].abs() < 1e-5);
        assert!((b1_end[0] + 1.0).abs() < 1e-5 && b1_end[1].abs() < 1e-5 && b1_end[2].abs() < 1e-5);
    }

    #[test]
    fn rz_gate_default_angle_matches_su2_matrix_and_equatorial_witness() {
        let spec = UnitaryStageSpec::for_gate(GateKind::Rz).unwrap();
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((r0_end[0].im + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!(r0_end[1].probability() < 1e-6);
        assert!(r1_end[0].probability() < 1e-6);
        assert!((r1_end[1].re - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((r1_end[1].im - FRAC_1_SQRT_2).abs() < 1e-5);

        let b_end = amps_to_bloch(spec.apply_at(KET_PLUS, 1.0));
        assert!(b_end[0].abs() < 1e-5 && (b_end[1] - 1.0).abs() < 1e-5 && b_end[2].abs() < 1e-5);
    }

    #[test]
    fn bloch_project_clamps_to_radius() {
        let center = egui::pos2(100.0, 100.0);
        let radius = 34.0;
        let tip = bloch_project_clamped([0.5, -FRAC_1_SQRT_2, 0.5], center, radius);
        assert!((tip - center).length() <= radius + 1e-4);
    }

    #[test]
    fn reduced_motion_returns_settled_end_state() {
        assert_eq!(animation_state(0.0, true), (1.0, false));
        assert_eq!(animation_state(0.6, true), (1.0, false));
    }

    #[test]
    fn animation_state_holds_end_then_snaps_to_start_without_rewinding() {
        let mut prev_t = 0.0_f32;
        for step in 0..325 {
            let elapsed = step as f64 * 0.01;
            let (t, _) = animation_state(elapsed, false);
            assert!(
                t + 1e-6 >= prev_t,
                "expected monotonic non-decreasing progress within a cycle at {elapsed:.2}s"
            );
            prev_t = t;
        }
        assert_eq!(animation_state(CYCLE_SECS - 0.01, false), (1.0, false));
        assert_eq!(animation_state(CYCLE_SECS, false), (0.0, false));
        assert_eq!(animation_state(CYCLE_SECS + 0.1, false), (0.0, false));
    }
}
