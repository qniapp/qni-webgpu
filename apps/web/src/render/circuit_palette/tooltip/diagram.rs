use eframe::egui;

use super::amplitude_display::CIRCLE;
use crate::colors::Colors;
use crate::gates::GateKind;
use crate::icons::draw_gate_body;

pub(super) const SECTION_GAP: f32 = crate::tailwind::SPACING_2;
pub(super) const WIRE: f32 = 12.0;
const ARROWHEAD: f32 = 6.0;
pub(super) const GATE_BODY: f32 = CIRCLE;
pub(super) const ROW_GAP: f32 = 8.0;
pub(super) const ROW_LABEL_ROOM: f32 = 4.0;

pub(super) fn draw_connector_and_gate(
    painter: &egui::Painter,
    x: f32,
    row_center_y: f32,
    gate: GateKind,
    colors: &Colors,
) {
    const WIRE_GATE_PAD: f32 = 2.0;
    let wire_color = colors.text_strong;
    painter.line_segment(
        [
            egui::pos2(x, row_center_y),
            egui::pos2(x + WIRE - WIRE_GATE_PAD, row_center_y),
        ],
        egui::Stroke::new(2.0_f32, wire_color),
    );

    let gate_x = x + WIRE;
    let gate_rect_mini = egui::Rect::from_min_size(
        egui::pos2(gate_x, row_center_y - GATE_BODY / 2.0),
        egui::vec2(GATE_BODY, GATE_BODY),
    );
    draw_tooltip_mini_gate(painter, gate_rect_mini, gate, colors);

    let wire2_x = gate_x + GATE_BODY;
    let arrow_tip = egui::pos2(wire2_x + WIRE, row_center_y);
    painter.line_segment(
        [
            egui::pos2(wire2_x + WIRE_GATE_PAD, row_center_y),
            egui::pos2(arrow_tip.x - ARROWHEAD + 1.0, row_center_y),
        ],
        egui::Stroke::new(2.0_f32, wire_color),
    );
    let arrow_base_x = arrow_tip.x - ARROWHEAD;
    painter.add(egui::Shape::convex_polygon(
        vec![
            arrow_tip,
            egui::pos2(arrow_base_x, row_center_y - 4.0),
            egui::pos2(arrow_base_x, row_center_y + 4.0),
        ],
        wire_color,
        egui::Stroke::NONE,
    ));
}

fn draw_tooltip_mini_gate(
    painter: &egui::Painter,
    gate_rect: egui::Rect,
    kind: GateKind,
    colors: &Colors,
) {
    draw_gate_body(painter, gate_rect, kind, colors);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_gate_body_matches_amplitude_circle_diameter() {
        assert_eq!(GATE_BODY, CIRCLE);
    }
}
