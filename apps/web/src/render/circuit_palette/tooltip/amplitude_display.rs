use eframe::egui;

use crate::colors::Colors;
use crate::gates::Amp;

pub(super) const CIRCLE: f32 = crate::tailwind::SPACING_8;
pub(super) const CIRCLE_GAP: f32 = 8.0;

fn needle_tip(center: egui::Pos2, phase: f32, radius: f32) -> egui::Pos2 {
    // Match amplitude_render.wgsl / state_render.wgsl / density_render.wgsl:
    // 0° points straight up and positive phase rotates counter-clockwise (+90° left, -90° right).
    egui::pos2(
        center.x - phase.sin() * radius,
        center.y - phase.cos() * radius,
    )
}

pub(super) fn draw_tooltip_amps(
    painter: &egui::Painter,
    left_x: f32,
    top_y: f32,
    amps: &[Amp; 2],
    colors: &Colors,
) {
    for (basis, amp) in amps.iter().enumerate() {
        let center = egui::pos2(
            left_x + CIRCLE / 2.0 + basis as f32 * (CIRCLE + CIRCLE_GAP),
            top_y + CIRCLE / 2.0,
        );
        let prob = amp.probability().clamp(0.0, 1.0);
        let is_zero = prob < 1e-6;
        let outline = if is_zero {
            colors.state_outline_zero
        } else {
            colors.state_outline
        };
        painter.circle_stroke(center, CIRCLE / 2.0, egui::Stroke::new(1.5_f32, outline));
        if !is_zero {
            let inner_r = (CIRCLE / 2.0) * prob.sqrt();
            painter.circle_filled(center, inner_r, colors.state_fill);
            let tip = needle_tip(center, amp.phase(), CIRCLE / 2.0);
            painter.line_segment(
                [center, tip],
                egui::Stroke::new(2.0_f32, colors.state_needle),
            );
        }
        let label = if basis == 0 { "|0⟩" } else { "|1⟩" };
        painter.text(
            egui::pos2(center.x + CIRCLE / 2.0 - 7.0, center.y + CIRCLE / 2.0 - 6.0),
            egui::Align2::LEFT_TOP,
            label,
            egui::FontId::monospace(10.0),
            colors.text,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn needle_tip_rotates_counter_clockwise_for_positive_phase() {
        let center = egui::pos2(100.0, 100.0);
        let r = 16.0;

        let up = needle_tip(center, 0.0, r);
        assert!((up.x - 100.0).abs() < 1e-5 && (up.y - 84.0).abs() < 1e-5);

        // +90° (+i, e.g. S|1>) points left
        let left = needle_tip(center, FRAC_PI_2, r);
        assert!((left.x - 84.0).abs() < 1e-5 && (left.y - 100.0).abs() < 1e-5);

        // -90° (-i, e.g. S†|1>) points right
        let right = needle_tip(center, -FRAC_PI_2, r);
        assert!((right.x - 116.0).abs() < 1e-5 && (right.y - 100.0).abs() < 1e-5);
    }
}
