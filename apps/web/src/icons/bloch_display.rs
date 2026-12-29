use eframe::egui;

use crate::colors::Colors;

use super::gate_painter::GatePainter;

fn bloch_project_clamped(b: [f32; 3], center: egui::Pos2, radius: f32) -> egui::Pos2 {
    let p = 4.0_f32;
    let px = 1.0_f32;
    let py = -1.0_f32;
    let x_3d = b[1];
    let y_3d = -b[2];
    let z_3d = b[0];
    let factor = p / (p - z_3d);
    let sx = px + factor * (x_3d - px);
    let sy = py + factor * (y_3d - py);
    let len = (sx * sx + sy * sy).sqrt();
    let scale = if len > 1.0 { 1.0 / len } else { 1.0 };
    egui::pos2(
        center.x + sx * scale * radius,
        center.y + sy * scale * radius,
    )
}

pub(super) fn draw_bloch_sphere(painter: &GatePainter<'_>, rect: egui::Rect, color: egui::Color32) {
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.5 - 1.0;
    let stroke = egui::Stroke::new(1.0_f32, color);
    painter.line_segment(
        [
            egui::pos2(center.x - radius, center.y),
            egui::pos2(center.x + radius, center.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x, center.y - radius),
            egui::pos2(center.x, center.y + radius),
        ],
        stroke,
    );
    painter.line_segment(
        [
            bloch_project_clamped([1.0, 0.0, 0.0], center, radius),
            bloch_project_clamped([-1.0, 0.0, 0.0], center, radius),
        ],
        stroke,
    );
    let projected_ring = |point_at: fn(f32) -> [f32; 3]| -> Vec<egui::Pos2> {
        (0..=64)
            .map(|i| {
                let a = i as f32 / 64.0 * std::f32::consts::TAU;
                bloch_project_clamped(point_at(a), center, radius)
            })
            .collect()
    };
    painter.path_line(projected_ring(|a| [a.cos(), 0.0, a.sin()]), stroke);
    painter.path_line(projected_ring(|a| [a.cos(), a.sin(), 0.0]), stroke);
}

pub(crate) fn draw_bloch_center_dot(painter: &egui::Painter, rect: egui::Rect, colors: &Colors) {
    let center = rect.center();
    painter.circle_filled(center, 4.0, colors.bloch_vector_zero);
    painter.circle_stroke(
        center,
        4.0,
        egui::Stroke::new(1.0_f32, colors.bloch_vector_tip_outline),
    );
}
