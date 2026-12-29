use eframe::egui;
use std::f32::consts::FRAC_1_SQRT_2;

use super::amplitude_display::{draw_tooltip_amps_with_tone, CircleTone, CIRCLE};
use super::diagram::{draw_connector_and_gate, GATE_BODY, ROW_GAP, SECTION_GAP, WIRE};
use super::text::{layout_tooltip_monospace_line, DIAGRAM_GAP, PARA_GAP};
use super::unitary_stage::{
    amps_to_bloch, animation_state, bloch_project_clamped, paint_bloch_arrow,
    paint_bloch_wireframe, UnitaryStageMetrics, BLOCH_PANE_W, BLOCH_RADIUS, EQUATION_FONT_SIZE,
    EQUATION_GAP, EQUATION_LINE_H, KET0, KET1, STAGE_DIVIDER_TO_BLOCH, STAGE_LEFT_TO_DIVIDER,
    STAGE_PAD_X, STAGE_PAD_Y,
};
use crate::colors::Colors;
use crate::gates::{Amp, GateInfo, GateKind};

const SCATTERED_SPHERICAL_DEG: [(f32, f32); 4] = [
    (52.0, 35.0),
    (104.0, 132.0),
    (132.0, -118.0),
    (154.0, -38.0),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WriteAxisLabel {
    None,
    X,
    Y,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct WriteStageSpec {
    pub(super) gate: GateKind,
    pub(super) target_amps: [Amp; 2],
    pub(super) axis_label: WriteAxisLabel,
    pub(super) equations: &'static [&'static str],
}

impl WriteStageSpec {
    pub(super) fn for_gate(gate: GateKind) -> Option<Self> {
        match gate {
            GateKind::Write0 => Some(Self {
                gate,
                target_amps: KET0,
                axis_label: WriteAxisLabel::None,
                equations: &["|0⟩ → |0⟩", "|1⟩ → |0⟩"],
            }),
            GateKind::Write1 => Some(Self {
                gate,
                target_amps: KET1,
                axis_label: WriteAxisLabel::None,
                equations: &["|0⟩ → |1⟩", "|1⟩ → |1⟩"],
            }),
            GateKind::WritePlus => Some(Self {
                gate,
                target_amps: [
                    Amp {
                        re: FRAC_1_SQRT_2,
                        im: 0.0,
                    },
                    Amp {
                        re: FRAC_1_SQRT_2,
                        im: 0.0,
                    },
                ],
                axis_label: WriteAxisLabel::X,
                equations: &["|0⟩ → (|0⟩ + |1⟩)/√2", "|1⟩ → (|0⟩ + |1⟩)/√2"],
            }),
            GateKind::WriteMinus => Some(Self {
                gate,
                target_amps: [
                    Amp {
                        re: FRAC_1_SQRT_2,
                        im: 0.0,
                    },
                    Amp {
                        re: -FRAC_1_SQRT_2,
                        im: 0.0,
                    },
                ],
                axis_label: WriteAxisLabel::X,
                equations: &["|0⟩ → (|0⟩ − |1⟩)/√2", "|1⟩ → (|0⟩ − |1⟩)/√2"],
            }),
            GateKind::WriteI => Some(Self {
                gate,
                target_amps: [
                    Amp {
                        re: FRAC_1_SQRT_2,
                        im: 0.0,
                    },
                    Amp {
                        re: 0.0,
                        im: FRAC_1_SQRT_2,
                    },
                ],
                axis_label: WriteAxisLabel::Y,
                equations: &["|0⟩ → (|0⟩ + i|1⟩)/√2", "|1⟩ → (|0⟩ + i|1⟩)/√2"],
            }),
            GateKind::WriteMinusI => Some(Self {
                gate,
                target_amps: [
                    Amp {
                        re: FRAC_1_SQRT_2,
                        im: 0.0,
                    },
                    Amp {
                        re: 0.0,
                        im: -FRAC_1_SQRT_2,
                    },
                ],
                axis_label: WriteAxisLabel::Y,
                equations: &["|0⟩ → (|0⟩ − i|1⟩)/√2", "|1⟩ → (|0⟩ − i|1⟩)/√2"],
            }),
            _ => None,
        }
    }

    pub(super) fn target_bloch(self) -> [f32; 3] {
        amps_to_bloch(self.target_amps)
    }

    pub(super) fn rows_at(self, t: f32) -> ([Amp; 2], [Amp; 2]) {
        (
            interpolated_reset_amps(KET0, self.target_amps, t),
            interpolated_reset_amps(KET1, self.target_amps, t),
        )
    }

    pub(super) fn row_changes(self, from: [Amp; 2]) -> bool {
        (from[0].re - self.target_amps[0].re).abs() > 1e-4
            || (from[0].im - self.target_amps[0].im).abs() > 1e-4
            || (from[1].re - self.target_amps[1].re).abs() > 1e-4
            || (from[1].im - self.target_amps[1].im).abs() > 1e-4
    }
}

fn interpolated_reset_amps(from: [Amp; 2], target: [Amp; 2], t: f32) -> [Amp; 2] {
    let t = t.clamp(0.0, 1.0);
    let mut out = [Amp { re: 0.0, im: 0.0 }; 2];
    for idx in 0..2 {
        let p_from = from[idx].probability();
        let p_target = target[idx].probability();
        let prob = (1.0 - t) * p_from + t * p_target;
        let mag = prob.max(0.0).sqrt();
        let phase = if p_target > 1e-6 {
            target[idx].phase()
        } else if p_from > 1e-6 {
            from[idx].phase()
        } else {
            0.0
        };
        out[idx] = Amp {
            re: mag * phase.cos(),
            im: mag * phase.sin(),
        };
    }
    out
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len < 1e-6 {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn target_basis(target: [f32; 3]) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let u = normalize3(target);
    let ref_axis = if u[2].abs() > 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let e1 = normalize3(cross3(u, ref_axis));
    let e2 = normalize3(cross3(u, e1));
    (e1, e2, u)
}

pub(super) fn converged_bloch_vec(
    target: [f32; 3],
    theta_deg: f32,
    phi_deg: f32,
    t: f32,
) -> [f32; 3] {
    let (e1, e2, u) = target_basis(target);
    let theta = theta_deg.to_radians() * (1.0 - t.clamp(0.0, 1.0));
    let phi = phi_deg.to_radians();
    let sin_t = theta.sin();
    let cos_t = theta.cos();
    let cos_p = phi.cos();
    let sin_p = phi.sin();
    [
        u[0] * cos_t + (e1[0] * cos_p + e2[0] * sin_p) * sin_t,
        u[1] * cos_t + (e1[1] * cos_p + e2[1] * sin_p) * sin_t,
        u[2] * cos_t + (e1[2] * cos_p + e2[2] * sin_p) * sin_t,
    ]
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_write_stage(
    painter: &egui::Painter,
    card_rect: egui::Rect,
    text_end_y: f32,
    info: &GateInfo,
    spec: WriteStageSpec,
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
    let (row0_out, row1_out) = spec.rows_at(t);

    let left_x = stage_rect.min.x + STAGE_PAD_X;
    let inner_h = metrics.stage_height() - STAGE_PAD_Y * 2.0;
    let rows_top = stage_rect.min.y + STAGE_PAD_Y + (inner_h - metrics.rows_height()) * 0.5;
    let rows = [(KET0, row0_out), (KET1, row1_out)];
    for (row_idx, (from_amps, to_amps)) in rows.iter().enumerate() {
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
        let output_tone = if in_flight && spec.row_changes(*from_amps) {
            CircleTone::InFlight
        } else {
            CircleTone::Settled
        };
        draw_tooltip_amps_with_tone(painter, out_x, row_top, to_amps, colors, output_tone);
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
    paint_reset_bloch_sphere(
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

fn paint_reset_bloch_sphere(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    spec: WriteStageSpec,
    t: f32,
    in_flight: bool,
    colors: &Colors,
) {
    paint_bloch_wireframe(painter, center, radius, colors);
    let label_font = egui::FontId::monospace(10.0);
    match spec.axis_label {
        WriteAxisLabel::None => {}
        WriteAxisLabel::X => {
            let x_diag = radius * 0.339;
            painter.text(
                egui::pos2(center.x - x_diag - 14.0, center.y + x_diag + 2.0),
                egui::Align2::CENTER_CENTER,
                "X",
                label_font,
                colors.text,
            );
        }
        WriteAxisLabel::Y => {
            painter.text(
                egui::pos2(center.x + radius + 12.0, center.y - 8.0),
                egui::Align2::CENTER_CENTER,
                "Y",
                label_font,
                colors.text,
            );
        }
    }
    let target = spec.target_bloch();
    let target_tip = bloch_project_clamped(target, center, radius);

    if t >= 0.999 {
        paint_bloch_arrow(painter, center, target_tip, colors.bloch_vector_line);
        painter.circle_filled(center, 2.2, colors.bloch_vector_line);
    } else {
        let vec_color = if in_flight {
            colors.drag_fill.linear_multiply(0.68)
        } else {
            colors.bloch_vector_line.linear_multiply(0.48)
        };
        for &(theta_deg, phi_deg) in &SCATTERED_SPHERICAL_DEG {
            let v = converged_bloch_vec(target, theta_deg, phi_deg, t);
            let tip = bloch_project_clamped(v, center, radius);
            paint_bloch_arrow(painter, center, tip, vec_color);
        }
        if in_flight {
            painter.circle_filled(target_tip, 3.2, colors.drag_fill);
        } else {
            painter.circle_stroke(
                target_tip,
                3.5,
                egui::Stroke::new(1.25, colors.bloch_vector_line.linear_multiply(0.75)),
            );
        }
        painter.circle_filled(
            center,
            2.2,
            if in_flight {
                colors.drag_fill
            } else {
                colors.bloch_vector_line
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write0_collapses_both_basis_states_to_ket0_without_phase_rotation() {
        let spec = WriteStageSpec::for_gate(GateKind::Write0).unwrap();
        let (r0_mid, r1_mid) = spec.rows_at(0.5);
        assert!((r0_mid[0].probability() - 1.0).abs() < 1e-5);
        assert!(r0_mid[1].probability() < 1e-6);
        assert!(!spec.row_changes(KET0));
        assert!(spec.row_changes(KET1));

        assert!((r1_mid[0].probability() - 0.5).abs() < 1e-5);
        assert!((r1_mid[1].probability() - 0.5).abs() < 1e-5);
        assert!(r1_mid[0].phase().abs() < 1e-5);
        assert!(r1_mid[1].phase().abs() < 1e-5);

        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - 1.0).abs() < 1e-5 && r0_end[1].probability() < 1e-6);
        assert!((r1_end[0].re - 1.0).abs() < 1e-5 && r1_end[1].probability() < 1e-6);
    }

    #[test]
    fn write0_scattered_bloch_vectors_span_both_hemispheres_and_converge_to_plus_z() {
        let target = WriteStageSpec::for_gate(GateKind::Write0)
            .unwrap()
            .target_bloch();
        assert!(target[0].abs() < 1e-5 && target[1].abs() < 1e-5 && (target[2] - 1.0).abs() < 1e-5);

        let mut has_north = false;
        let mut has_south = false;
        for &(theta_deg, phi_deg) in &SCATTERED_SPHERICAL_DEG {
            let start = converged_bloch_vec(target, theta_deg, phi_deg, 0.0);
            let norm = (start[0] * start[0] + start[1] * start[1] + start[2] * start[2]).sqrt();
            assert!((norm - 1.0).abs() < 1e-5);
            if start[2] > 0.2 {
                has_north = true;
            }
            if start[2] < -0.2 {
                has_south = true;
            }
            let end = converged_bloch_vec(target, theta_deg, phi_deg, 1.0);
            assert!(end[0].abs() < 1e-5 && end[1].abs() < 1e-5 && (end[2] - 1.0).abs() < 1e-5);
        }
        assert!(has_north && has_south);
    }

    #[test]
    fn write1_collapses_both_basis_states_to_ket1_and_converges_to_minus_z() {
        let spec = WriteStageSpec::for_gate(GateKind::Write1).unwrap();
        assert!(spec.row_changes(KET0));
        assert!(!spec.row_changes(KET1));
        let (r0_mid, r1_mid) = spec.rows_at(0.5);
        assert!((r0_mid[0].probability() - 0.5).abs() < 1e-5);
        assert!((r0_mid[1].probability() - 0.5).abs() < 1e-5);
        assert!(r1_mid[0].probability() < 1e-6 && (r1_mid[1].probability() - 1.0).abs() < 1e-5);

        let target = spec.target_bloch();
        assert!(target[0].abs() < 1e-5 && target[1].abs() < 1e-5 && (target[2] + 1.0).abs() < 1e-5);
        for &(theta_deg, phi_deg) in &SCATTERED_SPHERICAL_DEG {
            let end = converged_bloch_vec(target, theta_deg, phi_deg, 1.0);
            assert!(end[0].abs() < 1e-5 && end[1].abs() < 1e-5 && (end[2] + 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn write_plus_collapses_both_basis_states_to_ket_plus_and_converges_to_plus_x() {
        let spec = WriteStageSpec::for_gate(GateKind::WritePlus).unwrap();
        assert!(spec.row_changes(KET0));
        assert!(spec.row_changes(KET1));
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5 && r0_end[0].im.abs() < 1e-5);
        assert!((r0_end[1].re - FRAC_1_SQRT_2).abs() < 1e-5 && r0_end[1].im.abs() < 1e-5);
        assert!((r1_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5 && r1_end[0].im.abs() < 1e-5);
        assert!((r1_end[1].re - FRAC_1_SQRT_2).abs() < 1e-5 && r1_end[1].im.abs() < 1e-5);

        let target = spec.target_bloch();
        assert!((target[0] - 1.0).abs() < 1e-5 && target[1].abs() < 1e-5 && target[2].abs() < 1e-5);
        for &(theta_deg, phi_deg) in &SCATTERED_SPHERICAL_DEG {
            let end = converged_bloch_vec(target, theta_deg, phi_deg, 1.0);
            assert!((end[0] - 1.0).abs() < 1e-5 && end[1].abs() < 1e-5 && end[2].abs() < 1e-5);
        }
    }

    #[test]
    fn write_minus_collapses_both_basis_states_to_ket_minus_and_converges_to_minus_x() {
        let spec = WriteStageSpec::for_gate(GateKind::WriteMinus).unwrap();
        assert!(spec.row_changes(KET0));
        assert!(spec.row_changes(KET1));
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5 && r0_end[0].im.abs() < 1e-5);
        assert!((r0_end[1].re + FRAC_1_SQRT_2).abs() < 1e-5 && r0_end[1].im.abs() < 1e-5);
        assert!((r1_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5 && r1_end[0].im.abs() < 1e-5);
        assert!((r1_end[1].re + FRAC_1_SQRT_2).abs() < 1e-5 && r1_end[1].im.abs() < 1e-5);

        let target = spec.target_bloch();
        assert!((target[0] + 1.0).abs() < 1e-5 && target[1].abs() < 1e-5 && target[2].abs() < 1e-5);
        for &(theta_deg, phi_deg) in &SCATTERED_SPHERICAL_DEG {
            let end = converged_bloch_vec(target, theta_deg, phi_deg, 1.0);
            assert!((end[0] + 1.0).abs() < 1e-5 && end[1].abs() < 1e-5 && end[2].abs() < 1e-5);
        }
    }

    #[test]
    fn write_i_collapses_both_basis_states_to_ket_i_and_converges_to_plus_y() {
        let spec = WriteStageSpec::for_gate(GateKind::WriteI).unwrap();
        assert!(spec.row_changes(KET0));
        assert!(spec.row_changes(KET1));
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5 && r0_end[0].im.abs() < 1e-5);
        assert!(r0_end[1].re.abs() < 1e-5 && (r0_end[1].im - FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((r1_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5 && r1_end[0].im.abs() < 1e-5);
        assert!(r1_end[1].re.abs() < 1e-5 && (r1_end[1].im - FRAC_1_SQRT_2).abs() < 1e-5);

        let target = spec.target_bloch();
        assert!(target[0].abs() < 1e-5 && (target[1] - 1.0).abs() < 1e-5 && target[2].abs() < 1e-5);
        for &(theta_deg, phi_deg) in &SCATTERED_SPHERICAL_DEG {
            let end = converged_bloch_vec(target, theta_deg, phi_deg, 1.0);
            assert!(end[0].abs() < 1e-5 && (end[1] - 1.0).abs() < 1e-5 && end[2].abs() < 1e-5);
        }
    }

    #[test]
    fn write_minus_i_collapses_both_basis_states_to_ket_minus_i_and_converges_to_minus_y() {
        let spec = WriteStageSpec::for_gate(GateKind::WriteMinusI).unwrap();
        assert!(spec.row_changes(KET0));
        assert!(spec.row_changes(KET1));
        let (r0_end, r1_end) = spec.rows_at(1.0);
        assert!((r0_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5 && r0_end[0].im.abs() < 1e-5);
        assert!(r0_end[1].re.abs() < 1e-5 && (r0_end[1].im + FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((r1_end[0].re - FRAC_1_SQRT_2).abs() < 1e-5 && r1_end[0].im.abs() < 1e-5);
        assert!(r1_end[1].re.abs() < 1e-5 && (r1_end[1].im + FRAC_1_SQRT_2).abs() < 1e-5);

        let target = spec.target_bloch();
        assert!(target[0].abs() < 1e-5 && (target[1] + 1.0).abs() < 1e-5 && target[2].abs() < 1e-5);
        for &(theta_deg, phi_deg) in &SCATTERED_SPHERICAL_DEG {
            let end = converged_bloch_vec(target, theta_deg, phi_deg, 1.0);
            assert!(end[0].abs() < 1e-5 && (end[1] + 1.0).abs() < 1e-5 && end[2].abs() < 1e-5);
        }
    }
}
