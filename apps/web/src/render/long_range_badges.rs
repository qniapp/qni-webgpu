use eframe::egui;
use std::collections::{BTreeSet, HashMap};

use crate::app::{GateId, QniApp, WireIndex};
use crate::colors::Colors;
use crate::constants::{
    GATE_SIZE, PALETTE_PADDING_X, PALETTE_PADDING_Y, PALETTE_ROW_Y, TOOLBAR_HEIGHT,
};
use crate::gates::GateKind;
use crate::layout::{palette_start_x, LayoutMetrics};
use crate::simulation_plan::{ColumnAnalysis, PhaseGroupKey, RzzGroupKey};

use super::circuit::{gate_draw_pos, gate_slot_index_for_render, gate_square_center};

const BADGE_HEIGHT: f32 = 18.0;
const BADGE_PAD_X: f32 = 5.0;
const BADGE_EDGE_INSET: f32 = 5.0;
const BADGE_FONT_SIZE: f32 = 10.5;
const JUMP_HIGHLIGHT_DURATION_SECS: f64 = 0.9;
const DRAG_AUTOSCROLL_EDGE_PX: f32 = 44.0;
const DRAG_AUTOSCROLL_MAX_SPEED_PX_PER_SEC: f32 = 540.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct JumpHighlight {
    pub(crate) slot: usize,
    pub(crate) wire: WireIndex,
    pub(crate) started_at: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BadgeDirection {
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq)]
struct LongRangeBadge {
    slot: usize,
    direction: BadgeDirection,
    label: String,
    target_wire: WireIndex,
    slot_x: f32,
    connector_min_y: f32,
    connector_max_y: f32,
}

/// Format an off-screen endpoint badge label (`↑q0`, `↓q31`, `↓q16…31`).
pub(crate) fn format_offscreen_badge_label(
    direction: BadgeDirection,
    offscreen_wires: &[WireIndex],
) -> String {
    let arrow = match direction {
        BadgeDirection::Up => "↑",
        BadgeDirection::Down => "↓",
    };
    match offscreen_wires {
        [] => String::new(),
        [single] => format!("{arrow}q{}", single.as_usize()),
        [first, .., last] => format!("{arrow}q{}…{}", first.as_usize(), last.as_usize()),
    }
}

/// Compute the next vertical scroll offset when dragging near the top or bottom
/// edge of the circuit viewport. Returns `None` when not inside an edge zone or
/// already at the scroll limit.
pub(crate) fn compute_drag_edge_autoscroll(
    viewport_rect: egui::Rect,
    pointer_pos: egui::Pos2,
    current_scroll_y: f32,
    max_scroll_y: f32,
    dt: f32,
) -> Option<f32> {
    if max_scroll_y <= 0.5 || dt <= 0.0 {
        return None;
    }
    let dt = dt.min(0.05);
    let top_zone = viewport_rect.min.y + DRAG_AUTOSCROLL_EDGE_PX;
    let bottom_zone = viewport_rect.max.y - DRAG_AUTOSCROLL_EDGE_PX;

    let delta = if pointer_pos.y < top_zone && current_scroll_y > 0.0 {
        let intensity = ((top_zone - pointer_pos.y) / DRAG_AUTOSCROLL_EDGE_PX).clamp(0.0, 1.5);
        -intensity * DRAG_AUTOSCROLL_MAX_SPEED_PX_PER_SEC * dt
    } else if pointer_pos.y > bottom_zone && current_scroll_y < max_scroll_y {
        let intensity = ((pointer_pos.y - bottom_zone) / DRAG_AUTOSCROLL_EDGE_PX).clamp(0.0, 1.5);
        intensity * DRAG_AUTOSCROLL_MAX_SPEED_PX_PER_SEC * dt
    } else {
        return None;
    };

    let next = (current_scroll_y + delta).clamp(0.0, max_scroll_y);
    ((next - current_scroll_y).abs() > 0.05).then_some(next)
}

/// Step a smooth scroll animation toward `target_scroll_y`.
/// Returns `(next_y, finished)`.
pub(crate) fn step_smooth_scroll(current_y: f32, target_y: f32, dt: f32) -> (f32, bool) {
    let diff = target_y - current_y;
    if diff.abs() <= 1.0 {
        return (target_y, true);
    }
    let dt = dt.clamp(0.001, 0.05);
    let factor = 1.0 - (-14.0 * dt).exp();
    let next = current_y + diff * factor;
    if (target_y - next).abs() <= 1.0 {
        (target_y, true)
    } else {
        (next, false)
    }
}

impl QniApp {
    /// Floating palette panel rect in horizontal layout, if visible.
    fn floating_palette_rect(&self, viewport_rect: egui::Rect) -> Option<egui::Rect> {
        if self.library.active_locked()
            || self.palette.is_hidden()
            || self.orientation.is_vertical()
        {
            return None;
        }
        let layout = self.palette.layout(viewport_rect.width());
        let start_x = palette_start_x(viewport_rect.width(), &layout);
        Some(egui::Rect::from_min_size(
            viewport_rect.min
                + egui::vec2(
                    start_x - PALETTE_PADDING_X,
                    PALETTE_ROW_Y - PALETTE_PADDING_Y,
                ),
            egui::vec2(
                layout.total_width + PALETTE_PADDING_X * 2.0,
                layout.total_height + PALETTE_PADDING_Y * 2.0,
            ),
        ))
    }

    /// Top Y coordinate of the unobstructed horizontal circuit area at a given
    /// screen X coordinate (only drops below the floating palette for columns
    /// that horizontally overlap the palette).
    pub(crate) fn visible_circuit_top_at_x(&self, viewport_rect: egui::Rect, screen_x: f32) -> f32 {
        let base_top = viewport_rect.min.y.max(TOOLBAR_HEIGHT);
        if let Some(pr) = self.floating_palette_rect(viewport_rect) {
            if screen_x >= pr.min.x - GATE_SIZE * 0.5 && screen_x <= pr.max.x + GATE_SIZE * 0.5 {
                return (pr.max.y + 4.0)
                    .max(base_top)
                    .min(viewport_rect.max.y - BADGE_HEIGHT * 2.0);
            }
        }
        base_top
    }

    /// Top Y coordinate for drag-edge auto-scroll (below the floating palette
    /// when visible, otherwise below the top toolbar).
    pub(crate) fn visible_circuit_top(&self, viewport_rect: egui::Rect) -> f32 {
        let base_top = viewport_rect.min.y.max(TOOLBAR_HEIGHT);
        self.floating_palette_rect(viewport_rect)
            .map(|pr| {
                (pr.max.y + 4.0)
                    .max(base_top)
                    .min(viewport_rect.max.y - BADGE_HEIGHT * 2.0)
            })
            .unwrap_or(base_top)
    }

    pub(crate) fn long_range_badge_contains(&self, pos: egui::Pos2) -> bool {
        self.long_range_badge_rects
            .iter()
            .any(|rect| rect.contains(pos))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn show_long_range_badges(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        content_rect: egui::Rect,
        metrics: &LayoutMetrics,
        colors: &Colors,
        dragging_gate_id: Option<GateId>,
        scroll_time: f32,
        blocked: bool,
    ) {
        self.long_range_badge_rects.clear();
        if self.orientation.is_vertical() {
            return;
        }
        let Some(viewport_rect) = self.circuit_viewport_rect else {
            return;
        };
        let projection = self.circuit_projection(content_rect, scroll_time);
        let visible_bottom = viewport_rect.max.y;
        let painter = ui.painter_at(viewport_rect);

        // 1. Draw arrival pulse highlight if active.
        if let Some(hl) = self.jump_highlight {
            let now = ctx.input(|i| i.time);
            let elapsed = now - hl.started_at;
            if elapsed >= JUMP_HIGHLIGHT_DURATION_SECS {
                self.jump_highlight = None;
            } else {
                let progress = (elapsed / JUMP_HIGHLIGHT_DURATION_SECS).clamp(0.0, 1.0) as f32;
                let alpha = (1.0 - progress) * 0.85;
                if let Some(&slot_x_local) = metrics.slot_centers.get(hl.slot) {
                    let wire_y_local = crate::constants::LINE_Y
                        + crate::constants::LINE_GAP * hl.wire.as_usize() as f32;
                    let center = projection.to_screen(egui::pos2(slot_x_local, wire_y_local));
                    let expand = 4.0 + progress * 6.0;
                    let ring_rect = egui::Rect::from_center_size(
                        center,
                        egui::vec2(GATE_SIZE + expand * 2.0, GATE_SIZE + expand * 2.0),
                    );
                    let ring_color = colors.semantic_on.gamma_multiply(alpha);
                    painter.rect_stroke(
                        ring_rect,
                        egui::CornerRadius::same(8),
                        egui::Stroke::new(2.5, ring_color),
                        egui::StrokeKind::Outside,
                    );
                }
                ctx.request_repaint();
            }
        }

        // 2. Collect off-screen vertical connector badges.
        let drag = self
            .dragging
            .filter(|drag| Some(drag.id) == dragging_gate_id);
        let analysis = ColumnAnalysis::from_gates(&self.placed_gates, |gate| {
            gate_slot_index_for_render(gate, metrics, drag)
        });

        let mut badges = Vec::new();

        for column in analysis.columns() {
            let Some(&slot_x_local) = metrics.slot_centers.get(column.slot) else {
                continue;
            };
            let slot_x = projection.to_screen(egui::pos2(slot_x_local, 0.0)).x;
            if slot_x < viewport_rect.min.x - GATE_SIZE * 0.5
                || slot_x > viewport_rect.max.x + GATE_SIZE * 0.5
            {
                continue;
            }
            let visible_top = self.visible_circuit_top_at_x(viewport_rect, slot_x);

            let mut above_wires: BTreeSet<WireIndex> = BTreeSet::new();
            let mut below_wires: BTreeSet<WireIndex> = BTreeSet::new();
            let mut has_visible_or_crossing_top = false;
            let mut has_visible_or_crossing_bottom = false;
            let mut min_y = f32::INFINITY;
            let mut max_y = f32::NEG_INFINITY;

            for group_wires in connected_wire_groups(column) {
                let mut g_above = Vec::new();
                let mut g_below = Vec::new();
                let mut g_visible = false;
                let mut g_min_y = f32::INFINITY;
                let mut g_max_y = f32::NEG_INFINITY;

                for (wire, center_y) in group_wires.into_iter().map(|gate| {
                    let center = gate_square_center(projection, gate_draw_pos(gate, self.dragging));
                    (gate.wire, center.y)
                }) {
                    g_min_y = g_min_y.min(center_y);
                    g_max_y = g_max_y.max(center_y);
                    if center_y + GATE_SIZE * 0.5 <= visible_top {
                        g_above.push(wire);
                    } else if center_y - GATE_SIZE * 0.5 >= visible_bottom {
                        g_below.push(wire);
                    } else {
                        g_visible = true;
                    }
                }

                if !g_above.is_empty() && (g_visible || !g_below.is_empty()) {
                    above_wires.extend(g_above.iter().copied());
                    has_visible_or_crossing_top = true;
                    min_y = min_y.min(g_min_y);
                    max_y = max_y.max(g_max_y);
                }
                if !g_below.is_empty() && (g_visible || !g_above.is_empty()) {
                    below_wires.extend(g_below.iter().copied());
                    has_visible_or_crossing_bottom = true;
                    min_y = min_y.min(g_min_y);
                    max_y = max_y.max(g_max_y);
                }
            }

            if has_visible_or_crossing_top && !above_wires.is_empty() {
                let wires: Vec<WireIndex> = above_wires.into_iter().collect();
                let target_wire = *wires.last().unwrap();
                badges.push(LongRangeBadge {
                    slot: column.slot,
                    direction: BadgeDirection::Up,
                    label: format_offscreen_badge_label(BadgeDirection::Up, &wires),
                    target_wire,
                    slot_x,
                    connector_min_y: min_y,
                    connector_max_y: max_y,
                });
            }
            if has_visible_or_crossing_bottom && !below_wires.is_empty() {
                let wires: Vec<WireIndex> = below_wires.into_iter().collect();
                let target_wire = *wires.first().unwrap();
                badges.push(LongRangeBadge {
                    slot: column.slot,
                    direction: BadgeDirection::Down,
                    label: format_offscreen_badge_label(BadgeDirection::Down, &wires),
                    target_wire,
                    slot_x,
                    connector_min_y: min_y,
                    connector_max_y: max_y,
                });
            }
        }

        if badges.is_empty() {
            return;
        }

        let font_id = egui::FontId::monospace(BADGE_FONT_SIZE);
        let pointer_pos = ctx.input(|i| i.pointer.latest_pos());
        let clicked = !blocked && ctx.input(|i| i.pointer.primary_clicked());

        for badge in badges {
            let visible_top = self.visible_circuit_top_at_x(viewport_rect, badge.slot_x);
            let galley =
                painter.layout_no_wrap(badge.label.clone(), font_id.clone(), colors.text_strong);
            let width = (galley.size().x + BADGE_PAD_X * 2.0).max(28.0);
            let center_y = match badge.direction {
                BadgeDirection::Up => visible_top + BADGE_EDGE_INSET + BADGE_HEIGHT * 0.5,
                BadgeDirection::Down => visible_bottom - BADGE_EDGE_INSET - BADGE_HEIGHT * 0.5,
            };
            let badge_rect = egui::Rect::from_center_size(
                egui::pos2(badge.slot_x, center_y),
                egui::vec2(width, BADGE_HEIGHT),
            );
            self.long_range_badge_rects.push(badge_rect);

            let hovered = !blocked && pointer_pos.is_some_and(|p| badge_rect.contains(p));
            if hovered {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                // Highlight the visible segment of this column's vertical connector.
                let seg_top = badge.connector_min_y.max(visible_top);
                let seg_bottom = badge.connector_max_y.min(visible_bottom);
                if seg_bottom > seg_top {
                    let line_rect = egui::Rect::from_min_max(
                        egui::pos2(badge.slot_x - 2.0, seg_top),
                        egui::pos2(badge.slot_x + 2.0, seg_bottom),
                    );
                    painter.rect_filled(line_rect, egui::CornerRadius::ZERO, colors.semantic_on);
                }
            }

            let (fill, stroke_color, text_color) = if hovered {
                (colors.semantic_on, colors.semantic_on, colors.background)
            } else {
                (colors.background, colors.box_fill, colors.text_strong)
            };

            painter.rect_filled(badge_rect, egui::CornerRadius::same(9), fill);
            painter.rect_stroke(
                badge_rect,
                egui::CornerRadius::same(9),
                egui::Stroke::new(1.2, stroke_color),
                egui::StrokeKind::Inside,
            );

            let text_galley = painter.layout_no_wrap(badge.label, font_id.clone(), text_color);
            let text_pos = egui::pos2(
                badge_rect.center().x - text_galley.size().x * 0.5,
                badge_rect.center().y - text_galley.size().y * 0.5,
            );
            painter.galley(text_pos, text_galley, text_color);

            if hovered && clicked {
                let wire_y_local = crate::constants::LINE_Y
                    + crate::constants::LINE_GAP * badge.target_wire.as_usize() as f32;
                let wire_screen_y = projection.to_screen(egui::pos2(0.0, wire_y_local)).y;
                let wire_content_y = wire_screen_y - content_rect.min.y;
                let max_scroll_y = (content_rect.height() - viewport_rect.height()).max(0.0);
                // Place target wire at the vertical midpoint of the unobstructed
                // area [visible_top, visible_bottom].
                let target_screen_center = (visible_top + visible_bottom) * 0.5;
                let desired_offset_from_vp_top = target_screen_center - viewport_rect.min.y;
                let target_scroll_y =
                    (wire_content_y - desired_offset_from_vp_top).clamp(0.0, max_scroll_y);
                self.circuit_scroll_y_target = Some(target_scroll_y);
                self.jump_highlight = Some(JumpHighlight {
                    slot: badge.slot,
                    wire: badge.target_wire,
                    started_at: ctx.input(|i| i.time),
                });
                ctx.request_repaint();
            }
        }
    }
}

fn connected_wire_groups<'a>(
    column: &crate::simulation_plan::AnalyzedColumn<'a>,
) -> Vec<Vec<&'a crate::app::PlacedGate>> {
    let mut groups = Vec::new();

    // 1. Control + target (or 2+ controls)
    let mut controls = Vec::new();
    let mut targets = Vec::new();
    for &gate in column.gates() {
        if matches!(
            gate.kind,
            GateKind::Control
                | GateKind::AntiControl
                | GateKind::ZDetectControlReset
                | GateKind::ZParityControl
                | GateKind::XParityControl
        ) {
            controls.push(gate);
        } else {
            targets.push(gate);
        }
    }
    if !controls.is_empty() && (!targets.is_empty() || controls.len() >= 2) {
        let mut group = controls;
        group.extend(targets);
        groups.push(group);
    }

    // 2. Swap pairs
    let swaps: Vec<_> = column
        .gates()
        .iter()
        .copied()
        .filter(|gate| gate.kind == GateKind::Swap)
        .collect();
    if swaps.len() >= 2 {
        groups.push(swaps);
    }

    // 3. Same-angle Phase groups
    let mut phase_groups: HashMap<PhaseGroupKey<'a>, Vec<&'a crate::app::PlacedGate>> =
        HashMap::new();
    for &gate in column.gates() {
        if let Some(key) = PhaseGroupKey::of(gate) {
            phase_groups.entry(key).or_default().push(gate);
        }
    }
    for group in phase_groups.into_values() {
        if group.len() >= 2 {
            groups.push(group);
        }
    }

    // 4. Same-angle Rzz groups
    let mut rzz_groups: HashMap<RzzGroupKey<'a>, Vec<&'a crate::app::PlacedGate>> = HashMap::new();
    for &gate in column.gates() {
        if let Some(key) = RzzGroupKey::of(gate) {
            rzz_groups.entry(key).or_default().push(gate);
        }
    }
    for group in rzz_groups.into_values() {
        if group.len() >= 2 {
            groups.push(group);
        }
    }

    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_badge_single_and_range() {
        assert_eq!(
            format_offscreen_badge_label(BadgeDirection::Down, &[WireIndex::new(31)]),
            "↓q31"
        );
        assert_eq!(
            format_offscreen_badge_label(BadgeDirection::Up, &[WireIndex::new(0)]),
            "↑q0"
        );
        assert_eq!(
            format_offscreen_badge_label(
                BadgeDirection::Down,
                &[WireIndex::new(16), WireIndex::new(24), WireIndex::new(31)]
            ),
            "↓q16…31"
        );
        assert_eq!(
            format_offscreen_badge_label(
                BadgeDirection::Up,
                &[WireIndex::new(0), WireIndex::new(4)]
            ),
            "↑q0…4"
        );
    }

    #[test]
    fn drag_edge_autoscroll_scrolls_only_in_edge_zones() {
        let vp = egui::Rect::from_min_max(egui::pos2(0.0, 100.0), egui::pos2(800.0, 600.0));
        // Middle of viewport -> no scroll
        assert_eq!(
            compute_drag_edge_autoscroll(vp, egui::pos2(200.0, 350.0), 100.0, 1000.0, 0.016),
            None
        );
        // Near bottom edge -> scrolls down
        let down = compute_drag_edge_autoscroll(vp, egui::pos2(200.0, 585.0), 100.0, 1000.0, 0.016)
            .expect("should scroll down");
        assert!(down > 100.0);
        // Near top edge -> scrolls up
        let up = compute_drag_edge_autoscroll(vp, egui::pos2(200.0, 115.0), 100.0, 1000.0, 0.016)
            .expect("should scroll up");
        assert!(up < 100.0);
        // Already at top -> no scroll
        assert_eq!(
            compute_drag_edge_autoscroll(vp, egui::pos2(200.0, 105.0), 0.0, 1000.0, 0.016),
            None
        );
    }

    #[test]
    fn smooth_scroll_converges_to_target() {
        let mut y = 0.0;
        let mut done = false;
        for _ in 0..80 {
            let (next, finished) = step_smooth_scroll(y, 1200.0, 0.016);
            y = next;
            if finished {
                done = true;
                break;
            }
        }
        assert!(done);
        assert!((y - 1200.0).abs() <= 1.0);
    }
}
