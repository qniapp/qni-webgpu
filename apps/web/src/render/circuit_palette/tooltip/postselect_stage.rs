use eframe::egui;
use std::f32::consts::FRAC_1_SQRT_2;

use super::amplitude_display::{draw_tooltip_amps_with_tone, CircleTone, CIRCLE, CIRCLE_GAP};
use super::diagram::{draw_connector_and_gate, GATE_BODY, ROW_GAP, SECTION_GAP, WIRE};
use super::text::{layout_tooltip_monospace_line, DIAGRAM_GAP, PARA_GAP};
use super::unitary_stage::{
    amps_to_bloch, animation_state, bloch_project_clamped, paint_bloch_arrow,
    paint_bloch_wireframe, UnitaryStageMetrics, BLOCH_PANE_W, BLOCH_RADIUS, EQUATION_FONT_SIZE,
    EQUATION_GAP, EQUATION_LINE_H, KET0, KET1, STAGE_DIVIDER_TO_BLOCH, STAGE_LEFT_TO_DIVIDER,
    STAGE_PAD_X, STAGE_PAD_Y,
};
use super::write_stage::converged_bloch_vec;
use crate::colors::Colors;
use crate::gates::{Amp, GateInfo, GateKind};

const TILTED_THETA_DEG: f32 = 68.0;
const TILTED_PHI_DEG: f32 = 40.0;
const CROSS_FADE_START: f32 = 0.80;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PostselectAxisLabel {
    None,
    X,
    Y,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct PostselectStageSpec {
    pub(super) gate: GateKind,
    pub(super) kept_amps: [Amp; 2],
    pub(super) rejected_amps: [Amp; 2],
    pub(super) axis_label: PostselectAxisLabel,
    pub(super) equations: &'static [&'static str],
}

impl PostselectStageSpec {
    pub(super) fn for_gate(gate: GateKind) -> Option<Self> {
        match gate {
            GateKind::PostSelectOff => Some(Self {
                gate,
                kept_amps: KET0,
                rejected_amps: KET1,
                axis_label: PostselectAxisLabel::None,
                equations: &["|0⟩ → |0⟩", "|1⟩ → 0  (discarded)"],
            }),
            GateKind::PostSelectOn => Some(Self {
                gate,
                kept_amps: KET1,
                rejected_amps: KET0,
                axis_label: PostselectAxisLabel::None,
                equations: &["|1⟩ → |1⟩", "|0⟩ → 0  (discarded)"],
            }),
            GateKind::PostSelectAntiX => Some(Self {
                gate,
                kept_amps: KET_PLUS,
                rejected_amps: KET_MINUS,
                axis_label: PostselectAxisLabel::X,
                equations: &["|+⟩ → |+⟩", "|−⟩ → 0  (discarded)"],
            }),
            GateKind::PostSelectX => Some(Self {
                gate,
                kept_amps: KET_MINUS,
                rejected_amps: KET_PLUS,
                axis_label: PostselectAxisLabel::X,
                equations: &["|−⟩ → |−⟩", "|+⟩ → 0  (discarded)"],
            }),
            GateKind::PostSelectAntiY => Some(Self {
                gate,
                kept_amps: KET_I,
                rejected_amps: KET_MINUS_I,
                axis_label: PostselectAxisLabel::Y,
                equations: &["|i⟩ → |i⟩", "|−i⟩ → 0  (discarded)"],
            }),
            GateKind::PostSelectY => Some(Self {
                gate,
                kept_amps: KET_MINUS_I,
                rejected_amps: KET_I,
                axis_label: PostselectAxisLabel::Y,
                equations: &["|−i⟩ → |−i⟩", "|i⟩ → 0  (discarded)"],
            }),
            _ => None,
        }
    }

    pub(super) fn kept_bloch(self) -> [f32; 3] {
        amps_to_bloch(self.kept_amps)
    }

    pub(super) fn rejected_bloch(self) -> [f32; 3] {
        amps_to_bloch(self.rejected_amps)
    }

    pub(super) fn rejected_output_at(self, t: f32) -> [Amp; 2] {
        let scale = (1.0 - t.clamp(0.0, 1.0)).max(0.0).sqrt();
        [
            Amp {
                re: self.rejected_amps[0].re * scale,
                im: self.rejected_amps[0].im * scale,
            },
            Amp {
                re: self.rejected_amps[1].re * scale,
                im: self.rejected_amps[1].im * scale,
            },
        ]
    }
}

fn paint_cross(painter: &egui::Painter, center: egui::Pos2, half: f32, stroke: egui::Stroke) {
    painter.line_segment(
        [
            egui::pos2(center.x - half, center.y - half),
            egui::pos2(center.x + half, center.y + half),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x + half, center.y - half),
            egui::pos2(center.x - half, center.y + half),
        ],
        stroke,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_postselect_stage(
    painter: &egui::Painter,
    card_rect: egui::Rect,
    text_end_y: f32,
    info: &GateInfo,
    spec: PostselectStageSpec,
    colors: &Colors,
    metrics: UnitaryStageMetrics,
    elapsed_secs: f64,
    reduced_motion: bool,
) {
    let stage_top = text_end_y
        + if info.paragraphs.is_empty() {
            DIAGRAM_GAP
        } else {
            DIAGRAM_GAP - PARA_GAP
        };
    let stage_left = card_rect.center().x - metrics.width() * 0.5;
    let stage_rect = egui::Rect::from_min_size(
        egui::pos2(stage_left, stage_top),
        egui::vec2(metrics.width(), metrics.stage_height()),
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
    let rejected_out = spec.rejected_output_at(t);
    let cross_alpha = ((t - CROSS_FADE_START) / (1.0 - CROSS_FADE_START)).clamp(0.0, 1.0);

    let left_x = stage_rect.min.x + STAGE_PAD_X;
    let inner_h = metrics.stage_height() - STAGE_PAD_Y * 2.0;
    let rows_top = stage_rect.min.y + STAGE_PAD_Y + (inner_h - metrics.rows_height()) * 0.5;

    let rows = [
        (spec.kept_amps, spec.kept_amps, false),
        (spec.rejected_amps, rejected_out, true),
    ];
    for (row_idx, (from_amps, to_amps, is_rejected_row)) in rows.iter().enumerate() {
        let row_top = rows_top + row_idx as f32 * (metrics.row_height() + ROW_GAP);
        let row_center_y = row_top + CIRCLE * 0.5;
        draw_tooltip_amps_with_tone(
            painter,
            left_x,
            row_top,
            from_amps,
            colors,
            CircleTone::Settled,
        );
        let conn_x = left_x + metrics.amps_width() + SECTION_GAP;
        draw_connector_and_gate(painter, conn_x, row_center_y, spec.gate, colors);
        let out_x = conn_x + WIRE + GATE_BODY + WIRE + SECTION_GAP;
        let output_tone = if *is_rejected_row && in_flight {
            CircleTone::InFlight
        } else {
            CircleTone::Settled
        };
        draw_tooltip_amps_with_tone(painter, out_x, row_top, to_amps, colors, output_tone);

        if *is_rejected_row && cross_alpha > 0.01 {
            let cross_color = colors.semantic_off.linear_multiply(cross_alpha);
            let stroke = egui::Stroke::new(1.8, cross_color);
            for (basis, amp) in spec.rejected_amps.iter().enumerate() {
                if amp.probability() > 1e-6 {
                    let center = egui::pos2(
                        out_x + CIRCLE * 0.5 + basis as f32 * (CIRCLE + CIRCLE_GAP),
                        row_center_y,
                    );
                    paint_cross(painter, center, 5.5, stroke);
                }
            }
        }
    }

    let divider_x = left_x + metrics.left_width() + STAGE_LEFT_TO_DIVIDER;
    painter.line_segment(
        [
            egui::pos2(divider_x, stage_rect.min.y + STAGE_PAD_Y),
            egui::pos2(divider_x, stage_rect.max.y - STAGE_PAD_Y),
        ],
        egui::Stroke::new(1.0, colors.state_outline_zero),
    );

    let bloch_left = divider_x + 1.0 + STAGE_DIVIDER_TO_BLOCH;
    let bloch_center = egui::pos2(bloch_left + BLOCH_PANE_W * 0.5, stage_rect.center().y);
    paint_postselect_bloch_sphere(
        painter,
        bloch_center,
        BLOCH_RADIUS,
        spec,
        t,
        in_flight,
        cross_alpha,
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

#[allow(clippy::too_many_arguments)]
fn paint_postselect_bloch_sphere(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    spec: PostselectStageSpec,
    t: f32,
    in_flight: bool,
    cross_alpha: f32,
    colors: &Colors,
) {
    paint_bloch_wireframe(painter, center, radius, colors);
    let label_font = egui::FontId::monospace(10.0);
    match spec.axis_label {
        PostselectAxisLabel::None => {}
        PostselectAxisLabel::X => {
            let x_diag = radius * 0.339;
            painter.text(
                egui::pos2(center.x - x_diag - 14.0, center.y + x_diag + 2.0),
                egui::Align2::CENTER_CENTER,
                "X",
                label_font,
                colors.text,
            );
        }
        PostselectAxisLabel::Y => {
            painter.text(
                egui::pos2(center.x + radius + 12.0, center.y - 8.0),
                egui::Align2::CENTER_CENTER,
                "Y",
                label_font,
                colors.text,
            );
        }
    }

    let kept = spec.kept_bloch();
    let rejected = spec.rejected_bloch();
    let kept_tip = bloch_project_clamped(kept, center, radius);
    let rejected_tip = bloch_project_clamped(rejected, center, radius);

    let rejected_scale = (1.0 - t.clamp(0.0, 1.0)).max(0.0);
    if rejected_scale > 0.08 {
        let shrunk = [
            rejected[0] * rejected_scale,
            rejected[1] * rejected_scale,
            rejected[2] * rejected_scale,
        ];
        let shrunk_tip = bloch_project_clamped(shrunk, center, radius);
        let rejected_color = colors
            .semantic_off
            .linear_multiply(0.4 + 0.6 * rejected_scale);
        paint_bloch_arrow(painter, center, shrunk_tip, rejected_color);
    }

    if cross_alpha > 0.01 {
        let cross_color = colors.semantic_off.linear_multiply(cross_alpha);
        paint_cross(
            painter,
            rejected_tip,
            4.2,
            egui::Stroke::new(1.7, cross_color),
        );
    }

    let surviving_vec = converged_bloch_vec(kept, TILTED_THETA_DEG, TILTED_PHI_DEG, t);
    let surviving_tip = bloch_project_clamped(surviving_vec, center, radius);
    let surviving_color = if in_flight {
        colors.drag_fill
    } else {
        colors.bloch_vector_line
    };
    if t < 0.999 {
        if in_flight {
            painter.circle_filled(kept_tip, 3.0, colors.drag_fill.linear_multiply(0.75));
        } else {
            painter.circle_stroke(
                kept_tip,
                3.5,
                egui::Stroke::new(1.25, colors.bloch_vector_line.linear_multiply(0.75)),
            );
        }
    }
    paint_bloch_arrow(painter, center, surviving_tip, surviving_color);
    painter.circle_filled(center, 2.2, surviving_color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn postselect_off_keeps_ket0_and_discards_ket1() {
        let spec = PostselectStageSpec::for_gate(GateKind::PostSelectOff).expect("PostSelectOff");
        assert_eq!(spec.axis_label, PostselectAxisLabel::None);

        let kept = spec.kept_bloch();
        assert!(kept[0].abs() < 1e-5 && kept[1].abs() < 1e-5 && (kept[2] - 1.0).abs() < 1e-5);

        let rejected = spec.rejected_bloch();
        assert!(
            rejected[0].abs() < 1e-5
                && rejected[1].abs() < 1e-5
                && (rejected[2] + 1.0).abs() < 1e-5
        );

        let start = spec.rejected_output_at(0.0);
        assert!((start[0].probability()).abs() < 1e-5);
        assert!((start[1].probability() - 1.0).abs() < 1e-5);

        let mid = spec.rejected_output_at(0.5);
        assert!((mid[0].probability()).abs() < 1e-5);
        assert!((mid[1].probability() - 0.5).abs() < 1e-5);

        let end = spec.rejected_output_at(1.0);
        assert!(end[0].probability() < 1e-6 && end[1].probability() < 1e-6);
    }

    #[test]
    fn postselect_on_keeps_ket1_and_discards_ket0() {
        let spec = PostselectStageSpec::for_gate(GateKind::PostSelectOn).expect("PostSelectOn");
        assert_eq!(spec.axis_label, PostselectAxisLabel::None);

        let kept = spec.kept_bloch();
        assert!(kept[0].abs() < 1e-5 && kept[1].abs() < 1e-5 && (kept[2] + 1.0).abs() < 1e-5);

        let rejected = spec.rejected_bloch();
        assert!(
            rejected[0].abs() < 1e-5
                && rejected[1].abs() < 1e-5
                && (rejected[2] - 1.0).abs() < 1e-5
        );

        let start = spec.rejected_output_at(0.0);
        assert!((start[0].probability() - 1.0).abs() < 1e-5);
        assert!(start[1].probability() < 1e-6);

        let end = spec.rejected_output_at(1.0);
        assert!(end[0].probability() < 1e-6 && end[1].probability() < 1e-6);
    }

    #[test]
    fn postselect_anti_x_keeps_plus_and_discards_minus() {
        let spec =
            PostselectStageSpec::for_gate(GateKind::PostSelectAntiX).expect("PostSelectAntiX");
        assert_eq!(spec.axis_label, PostselectAxisLabel::X);

        let kept = spec.kept_bloch();
        assert!((kept[0] - 1.0).abs() < 1e-5 && kept[1].abs() < 1e-5 && kept[2].abs() < 1e-5);

        let rejected = spec.rejected_bloch();
        assert!(
            (rejected[0] + 1.0).abs() < 1e-5
                && rejected[1].abs() < 1e-5
                && rejected[2].abs() < 1e-5
        );

        let start = spec.rejected_output_at(0.0);
        assert!((start[0].probability() - 0.5).abs() < 1e-5);
        assert!((start[1].probability() - 0.5).abs() < 1e-5);

        let end = spec.rejected_output_at(1.0);
        assert!(end[0].probability() < 1e-6 && end[1].probability() < 1e-6);
    }

    #[test]
    fn postselect_x_keeps_minus_and_discards_plus() {
        let spec = PostselectStageSpec::for_gate(GateKind::PostSelectX).expect("PostSelectX");
        assert_eq!(spec.axis_label, PostselectAxisLabel::X);

        let kept = spec.kept_bloch();
        assert!((kept[0] + 1.0).abs() < 1e-5 && kept[1].abs() < 1e-5 && kept[2].abs() < 1e-5);

        let rejected = spec.rejected_bloch();
        assert!(
            (rejected[0] - 1.0).abs() < 1e-5
                && rejected[1].abs() < 1e-5
                && rejected[2].abs() < 1e-5
        );

        let start = spec.rejected_output_at(0.0);
        assert!((start[0].probability() - 0.5).abs() < 1e-5);
        assert!((start[1].probability() - 0.5).abs() < 1e-5);

        let end = spec.rejected_output_at(1.0);
        assert!(end[0].probability() < 1e-6 && end[1].probability() < 1e-6);
    }

    #[test]
    fn postselect_anti_y_keeps_i_and_discards_minus_i() {
        let spec =
            PostselectStageSpec::for_gate(GateKind::PostSelectAntiY).expect("PostSelectAntiY");
        assert_eq!(spec.axis_label, PostselectAxisLabel::Y);

        let kept = spec.kept_bloch();
        assert!(kept[0].abs() < 1e-5 && (kept[1] - 1.0).abs() < 1e-5 && kept[2].abs() < 1e-5);

        let rejected = spec.rejected_bloch();
        assert!(
            rejected[0].abs() < 1e-5
                && (rejected[1] + 1.0).abs() < 1e-5
                && rejected[2].abs() < 1e-5
        );

        let start = spec.rejected_output_at(0.0);
        assert!((start[0].probability() - 0.5).abs() < 1e-5);
        assert!((start[1].probability() - 0.5).abs() < 1e-5);

        let end = spec.rejected_output_at(1.0);
        assert!(end[0].probability() < 1e-6 && end[1].probability() < 1e-6);
    }

    #[test]
    fn postselect_y_keeps_minus_i_and_discards_i() {
        let spec = PostselectStageSpec::for_gate(GateKind::PostSelectY).expect("PostSelectY");
        assert_eq!(spec.axis_label, PostselectAxisLabel::Y);

        let kept = spec.kept_bloch();
        assert!(kept[0].abs() < 1e-5 && (kept[1] + 1.0).abs() < 1e-5 && kept[2].abs() < 1e-5);

        let rejected = spec.rejected_bloch();
        assert!(
            rejected[0].abs() < 1e-5
                && (rejected[1] - 1.0).abs() < 1e-5
                && rejected[2].abs() < 1e-5
        );

        let start = spec.rejected_output_at(0.0);
        assert!((start[0].probability() - 0.5).abs() < 1e-5);
        assert!((start[1].probability() - 0.5).abs() < 1e-5);

        let end = spec.rejected_output_at(1.0);
        assert!(end[0].probability() < 1e-6 && end[1].probability() < 1e-6);
    }
}
