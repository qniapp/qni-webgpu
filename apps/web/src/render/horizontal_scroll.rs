use eframe::egui;

use crate::app::QniApp;
use crate::colors::Colors;
use crate::constants::{GATE_SIZE, TOOLBAR_HEIGHT};
use crate::layout::LayoutMetrics;

const SCROLL_EPSILON: f32 = 0.5;
const FADE_WIDTH: f32 = 34.0;
const FADE_STEPS: usize = 8;
const CHEVRON_BUTTON_SIZE: f32 = 26.0;
const CHEVRON_INSET_X: f32 = 8.0;
const CHEVRON_SCROLL_FRACTION: f32 = 0.65;
const CHEVRON_MIN_STEP_PX: f32 = 160.0;
const SCROLLBAR_TRACK_HEIGHT_IDLE: f32 = 6.0;
const SCROLLBAR_TRACK_HEIGHT_ACTIVE: f32 = 8.0;
const SCROLLBAR_HIT_HEIGHT: f32 = 20.0;
const SCROLLBAR_INSET_X: f32 = 12.0;
const SCROLLBAR_BOTTOM_MARGIN: f32 = 6.0;
const SCROLLBAR_MIN_THUMB_WIDTH: f32 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HorizontalScrollbarDrag {
    pub(crate) grab_offset_x: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HorizontalScrollGeometry {
    pub(crate) scroll: f32,
    pub(crate) max_scroll: f32,
    pub(crate) track_rect: egui::Rect,
    pub(crate) thumb_rect: egui::Rect,
    pub(crate) left_button: Option<egui::Rect>,
    pub(crate) right_button: Option<egui::Rect>,
}

/// Pure geometry helper for the horizontal scrollbar track and thumb.
/// Returns `None` when the circuit fits horizontally (`max_scroll <= 0.5`) or
/// the viewport is too narrow to host a scrollbar.
pub(crate) fn compute_horizontal_scroll_geometry(
    viewport_rect: egui::Rect,
    band_top: f32,
    bar_bottom_edge: f32,
    scroll: f32,
    max_scroll: f32,
) -> Option<HorizontalScrollGeometry> {
    if max_scroll <= SCROLL_EPSILON {
        return None;
    }
    let track_left = viewport_rect.min.x + SCROLLBAR_INSET_X;
    let track_right = viewport_rect.max.x - SCROLLBAR_INSET_X;
    let track_width = track_right - track_left;
    if track_width < SCROLLBAR_MIN_THUMB_WIDTH + 8.0 {
        return None;
    }

    let clamped_scroll = scroll.clamp(0.0, max_scroll);
    let track_bottom = (bar_bottom_edge - SCROLLBAR_BOTTOM_MARGIN).max(band_top + 12.0);
    let track_center_y = track_bottom - SCROLLBAR_TRACK_HEIGHT_ACTIVE * 0.5;
    let track_rect = egui::Rect::from_center_size(
        egui::pos2((track_left + track_right) * 0.5, track_center_y),
        egui::vec2(track_width, SCROLLBAR_HIT_HEIGHT),
    );

    let total_width = viewport_rect.width() + max_scroll;
    let thumb_ratio = (viewport_rect.width() / total_width).clamp(0.08, 1.0);
    let thumb_width = (track_width * thumb_ratio).clamp(SCROLLBAR_MIN_THUMB_WIDTH, track_width);
    let travel = (track_width - thumb_width).max(0.0);
    let scroll_fraction = (clamped_scroll / max_scroll).clamp(0.0, 1.0);
    let thumb_left = track_left + travel * scroll_fraction;
    let thumb_rect = egui::Rect::from_min_size(
        egui::pos2(thumb_left, track_rect.min.y),
        egui::vec2(thumb_width, SCROLLBAR_HIT_HEIGHT),
    );

    let button_band_bottom = (track_rect.min.y - 4.0).max(band_top + CHEVRON_BUTTON_SIZE);
    let button_center_y = ((band_top + button_band_bottom) * 0.5).clamp(
        viewport_rect.min.y + CHEVRON_BUTTON_SIZE * 0.5 + 2.0,
        button_band_bottom,
    );
    let button_size = egui::vec2(CHEVRON_BUTTON_SIZE, CHEVRON_BUTTON_SIZE);

    let left_button = (clamped_scroll > SCROLL_EPSILON).then(|| {
        egui::Rect::from_center_size(
            egui::pos2(
                viewport_rect.min.x + CHEVRON_INSET_X + CHEVRON_BUTTON_SIZE * 0.5,
                button_center_y,
            ),
            button_size,
        )
    });
    let right_button = (clamped_scroll < max_scroll - SCROLL_EPSILON).then(|| {
        egui::Rect::from_center_size(
            egui::pos2(
                viewport_rect.max.x - CHEVRON_INSET_X - CHEVRON_BUTTON_SIZE * 0.5,
                button_center_y,
            ),
            button_size,
        )
    });

    Some(HorizontalScrollGeometry {
        scroll: clamped_scroll,
        max_scroll,
        track_rect,
        thumb_rect,
        left_button,
        right_button,
    })
}

/// Map a desired thumb left X position back to a clamped `circuit_scroll_time`.
pub(crate) fn thumb_left_to_scroll(
    thumb_left: f32,
    track_left: f32,
    track_width: f32,
    thumb_width: f32,
    max_scroll: f32,
) -> f32 {
    let travel = (track_width - thumb_width).max(0.0);
    if travel <= f32::EPSILON || max_scroll <= SCROLL_EPSILON {
        return 0.0;
    }
    let fraction = ((thumb_left - track_left) / travel).clamp(0.0, 1.0);
    fraction * max_scroll
}

/// Target scroll offset when clicking the left (`-1.0`) or right (`+1.0`)
/// chevron button.
pub(crate) fn chevron_step_target(
    base_scroll: f32,
    direction: f32,
    viewport_width: f32,
    max_scroll: f32,
) -> f32 {
    let step = (viewport_width * CHEVRON_SCROLL_FRACTION).max(CHEVRON_MIN_STEP_PX);
    (base_scroll + direction * step).clamp(0.0, max_scroll)
}

fn draw_edge_fade(
    painter: &egui::Painter,
    edge_x: f32,
    top_y: f32,
    bottom_y: f32,
    fade_rightward: bool,
    background: egui::Color32,
) {
    if bottom_y <= top_y + 1.0 {
        return;
    }
    let step_w = FADE_WIDTH / FADE_STEPS as f32;
    for i in 0..FADE_STEPS {
        let t = (i as f32 + 0.5) / FADE_STEPS as f32;
        let alpha = (1.0 - t).powi(2) * 0.90;
        let (x0, x1) = if fade_rightward {
            (edge_x + i as f32 * step_w, edge_x + (i + 1) as f32 * step_w)
        } else {
            (edge_x - (i + 1) as f32 * step_w, edge_x - i as f32 * step_w)
        };
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(x0, top_y), egui::pos2(x1, bottom_y)),
            egui::CornerRadius::ZERO,
            background.gamma_multiply(alpha),
        );
    }
}

fn draw_chevron_button(
    painter: &egui::Painter,
    rect: egui::Rect,
    points_left: bool,
    hovered: bool,
    colors: &Colors,
) {
    let radius = (rect.height() * 0.5).round() as u8;
    let fill = if hovered {
        colors.surface
    } else {
        colors.surface.gamma_multiply(0.92)
    };
    let border = if hovered {
        colors.semantic_on
    } else {
        colors.popover_outline
    };
    let icon_color = if hovered {
        colors.semantic_on
    } else {
        colors.text_strong
    };

    painter.rect_filled(
        rect.translate(egui::vec2(0.0, 1.0)),
        egui::CornerRadius::same(radius),
        colors.palette_shadow,
    );
    painter.rect(
        rect,
        egui::CornerRadius::same(radius),
        fill,
        egui::Stroke::new(if hovered { 1.4 } else { 1.0 }, border),
        egui::StrokeKind::Inside,
    );

    let c = rect.center();
    let dx = 2.6;
    let dy = 4.6;
    let (tip_x, tail_x) = if points_left {
        (c.x - dx, c.x + dx)
    } else {
        (c.x + dx, c.x - dx)
    };
    let stroke = egui::Stroke::new(1.8, icon_color);
    painter.line_segment(
        [egui::pos2(tail_x, c.y - dy), egui::pos2(tip_x, c.y)],
        stroke,
    );
    painter.line_segment(
        [egui::pos2(tip_x, c.y), egui::pos2(tail_x, c.y + dy)],
        stroke,
    );
}

impl QniApp {
    /// Whether the pointer is over an active horizontal scroll control
    /// (scrollbar track/thumb or `‹`/`›` chevron button) or currently dragging
    /// the horizontal scrollbar thumb.
    pub(crate) fn horizontal_scroll_ui_contains(&self, pos: egui::Pos2) -> bool {
        self.horizontal_scrollbar_drag.is_some()
            || self
                .horizontal_scroll_ui_rects
                .iter()
                .any(|rect| rect.contains(pos))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn show_horizontal_scroll_affordance(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        content_rect: egui::Rect,
        screen_rect: egui::Rect,
        metrics: &LayoutMetrics,
        state_panel_rect: Option<egui::Rect>,
        colors: &Colors,
        blocked: bool,
    ) {
        self.horizontal_scroll_ui_rects.clear();
        self.horizontal_scroll_debug_geometry = None;

        if self.orientation.is_vertical() {
            self.horizontal_scrollbar_drag = None;
            self.circuit_scroll_time_target = None;
            return;
        }

        let max_scroll = self.max_circuit_scroll(content_rect, metrics);
        if max_scroll <= SCROLL_EPSILON {
            self.horizontal_scrollbar_drag = None;
            self.circuit_scroll_time_target = None;
            return;
        }

        let viewport_rect = self.circuit_viewport_rect.unwrap_or(screen_rect);
        let projection = self.circuit_projection(content_rect, self.circuit_scroll_time);
        let has_overflowing_gate = self.placed_gates.iter().any(|gate| {
            let left_x = projection.to_screen(gate.committed_pos()).x;
            let right_x = left_x + crate::layout::gate_size(gate.kind, gate.span.get()).x;
            right_x > viewport_rect.max.x + 1.0 || left_x < viewport_rect.min.x - 1.0
        });
        if self.circuit_scroll_time <= SCROLL_EPSILON && !has_overflowing_gate {
            self.horizontal_scrollbar_drag = None;
            self.circuit_scroll_time_target = None;
            return;
        }
        let base_top = if self.mode.uses_browser_state() || !self.palette.is_hidden() {
            self.visible_circuit_top(viewport_rect)
        } else {
            viewport_rect.min.y
        };
        let bar_bottom_edge = state_panel_rect
            .filter(|sr| sr.min.y < viewport_rect.max.y && sr.min.y > base_top + 48.0)
            .map(|sr| sr.min.y - 2.0)
            .unwrap_or(viewport_rect.max.y);

        let wires_top = metrics
            .line_ys
            .first()
            .map(|&y| projection.to_screen(egui::pos2(0.0, y)).y - GATE_SIZE * 0.5)
            .unwrap_or(base_top);
        let wires_bottom = metrics
            .line_ys
            .last()
            .map(|&y| projection.to_screen(egui::pos2(0.0, y)).y + GATE_SIZE * 0.5)
            .unwrap_or(bar_bottom_edge);

        let band_top = wires_top.clamp(base_top, (bar_bottom_edge - 36.0).max(base_top));
        let Some(mut geom) = compute_horizontal_scroll_geometry(
            viewport_rect,
            band_top,
            bar_bottom_edge,
            self.circuit_scroll_time,
            max_scroll,
        ) else {
            self.horizontal_scrollbar_drag = None;
            return;
        };

        // Clamp chevron Y to the visible wires band when wires are shorter than
        // the full viewport height (e.g. 2-5 qubit embeds or wide desktop views).
        let scrollbar_top = geom.track_rect.min.y;
        let fade_top = wires_top.clamp(
            if self.mode.uses_browser_state() {
                viewport_rect.min.y.max(TOOLBAR_HEIGHT)
            } else {
                viewport_rect.min.y
            },
            scrollbar_top,
        );
        let fade_bottom = wires_bottom.clamp(fade_top, scrollbar_top);
        let wire_mid_y = ((fade_top + fade_bottom) * 0.5).clamp(
            viewport_rect.min.y + CHEVRON_BUTTON_SIZE * 0.5 + 2.0,
            (scrollbar_top - CHEVRON_BUTTON_SIZE * 0.5 - 2.0)
                .max(viewport_rect.min.y + CHEVRON_BUTTON_SIZE * 0.5 + 2.0),
        );
        if let Some(ref mut left) = geom.left_button {
            *left =
                egui::Rect::from_center_size(egui::pos2(left.center().x, wire_mid_y), left.size());
        }
        if let Some(ref mut right) = geom.right_button {
            *right = egui::Rect::from_center_size(
                egui::pos2(right.center().x, wire_mid_y),
                right.size(),
            );
        }

        // Handle pointer interaction for scrollbar drag, track click, and chevron clicks.
        let (pointer_pos, primary_pressed, primary_down, primary_clicked) = ctx.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.primary_clicked(),
            )
        });

        if !primary_down {
            self.horizontal_scrollbar_drag = None;
        }

        let mut scroll_changed = false;
        if !blocked {
            if let Some(drag) = self.horizontal_scrollbar_drag {
                if let Some(pos) = pointer_pos {
                    let desired_thumb_left = pos.x - drag.grab_offset_x;
                    let next_scroll = thumb_left_to_scroll(
                        desired_thumb_left,
                        geom.track_rect.min.x,
                        geom.track_rect.width(),
                        geom.thumb_rect.width(),
                        max_scroll,
                    );
                    if (next_scroll - self.circuit_scroll_time).abs() > 0.05 {
                        self.circuit_scroll_time = next_scroll;
                        scroll_changed = true;
                    }
                    self.circuit_scroll_time_target = None;
                    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                    ctx.request_repaint();
                }
            } else if primary_pressed {
                if let Some(pos) = pointer_pos {
                    if geom.thumb_rect.contains(pos) {
                        self.horizontal_scrollbar_drag = Some(HorizontalScrollbarDrag {
                            grab_offset_x: pos.x - geom.thumb_rect.min.x,
                        });
                        self.circuit_scroll_time_target = None;
                        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                        ctx.request_repaint();
                    } else if geom.track_rect.contains(pos) {
                        let grab_offset_x = geom.thumb_rect.width() * 0.5;
                        let next_scroll = thumb_left_to_scroll(
                            pos.x - grab_offset_x,
                            geom.track_rect.min.x,
                            geom.track_rect.width(),
                            geom.thumb_rect.width(),
                            max_scroll,
                        );
                        self.circuit_scroll_time = next_scroll;
                        self.circuit_scroll_time_target = None;
                        self.horizontal_scrollbar_drag =
                            Some(HorizontalScrollbarDrag { grab_offset_x });
                        scroll_changed = true;
                        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                        ctx.request_repaint();
                    }
                }
            } else if primary_clicked {
                if let Some(pos) = pointer_pos {
                    if geom.left_button.is_some_and(|r| r.contains(pos)) {
                        let base = self
                            .circuit_scroll_time_target
                            .unwrap_or(self.circuit_scroll_time);
                        self.circuit_scroll_time_target = Some(chevron_step_target(
                            base,
                            -1.0,
                            viewport_rect.width(),
                            max_scroll,
                        ));
                        ctx.request_repaint();
                    } else if geom.right_button.is_some_and(|r| r.contains(pos)) {
                        let base = self
                            .circuit_scroll_time_target
                            .unwrap_or(self.circuit_scroll_time);
                        self.circuit_scroll_time_target = Some(chevron_step_target(
                            base,
                            1.0,
                            viewport_rect.width(),
                            max_scroll,
                        ));
                        ctx.request_repaint();
                    }
                }
            }
        } else {
            self.horizontal_scrollbar_drag = None;
        }

        if scroll_changed {
            if let Some(mut updated) = compute_horizontal_scroll_geometry(
                viewport_rect,
                band_top,
                bar_bottom_edge,
                self.circuit_scroll_time,
                max_scroll,
            ) {
                if let Some(ref mut left) = updated.left_button {
                    *left = egui::Rect::from_center_size(
                        egui::pos2(left.center().x, wire_mid_y),
                        left.size(),
                    );
                }
                if let Some(ref mut right) = updated.right_button {
                    *right = egui::Rect::from_center_size(
                        egui::pos2(right.center().x, wire_mid_y),
                        right.size(),
                    );
                }
                geom = updated;
            }
        }

        // Record interactive hit rects so gate drags / circuit pan never hijack clicks.
        self.horizontal_scroll_ui_rects.push(geom.track_rect);
        if let Some(left) = geom.left_button {
            self.horizontal_scroll_ui_rects.push(left);
        }
        if let Some(right) = geom.right_button {
            self.horizontal_scroll_ui_rects.push(right);
        }
        self.horizontal_scroll_debug_geometry = Some(geom);

        // Paint edge fades, chevron buttons, and bottom scrollbar.
        let painter = ui.painter_at(viewport_rect);

        if geom.left_button.is_some() {
            draw_edge_fade(
                &painter,
                viewport_rect.min.x,
                fade_top,
                fade_bottom,
                true,
                colors.background,
            );
        }
        if geom.right_button.is_some() {
            draw_edge_fade(
                &painter,
                viewport_rect.max.x,
                fade_top,
                fade_bottom,
                false,
                colors.background,
            );
        }

        let left_hovered = !blocked
            && self.horizontal_scrollbar_drag.is_none()
            && geom
                .left_button
                .is_some_and(|r| pointer_pos.is_some_and(|p| r.contains(p)));
        let right_hovered = !blocked
            && self.horizontal_scrollbar_drag.is_none()
            && geom
                .right_button
                .is_some_and(|r| pointer_pos.is_some_and(|p| r.contains(p)));

        if let Some(left) = geom.left_button {
            if left_hovered {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            draw_chevron_button(&painter, left, true, left_hovered, colors);
        }
        if let Some(right) = geom.right_button {
            if right_hovered {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            draw_chevron_button(&painter, right, false, right_hovered, colors);
        }

        let dragging_bar = self.horizontal_scrollbar_drag.is_some();
        let track_hovered = !blocked
            && !left_hovered
            && !right_hovered
            && pointer_pos.is_some_and(|p| geom.track_rect.contains(p));
        let thumb_hovered =
            track_hovered && pointer_pos.is_some_and(|p| geom.thumb_rect.contains(p));

        if !dragging_bar {
            if thumb_hovered {
                ctx.set_cursor_icon(egui::CursorIcon::Grab);
            } else if track_hovered {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }

        let bar_height = if dragging_bar || track_hovered {
            SCROLLBAR_TRACK_HEIGHT_ACTIVE
        } else {
            SCROLLBAR_TRACK_HEIGHT_IDLE
        };
        let bar_radius = (bar_height * 0.5).round() as u8;
        let visual_track = egui::Rect::from_center_size(
            geom.track_rect.center(),
            egui::vec2(geom.track_rect.width(), bar_height),
        );
        let visual_thumb = egui::Rect::from_center_size(
            geom.thumb_rect.center(),
            egui::vec2(geom.thumb_rect.width(), bar_height),
        );
        painter.rect_filled(
            visual_track,
            egui::CornerRadius::same(bar_radius),
            colors
                .line
                .gamma_multiply(if track_hovered || dragging_bar {
                    0.45
                } else {
                    0.30
                }),
        );
        let thumb_color = if dragging_bar {
            colors.semantic_on
        } else if thumb_hovered {
            colors.label.gamma_multiply(0.90)
        } else if track_hovered {
            colors.label.gamma_multiply(0.75)
        } else {
            colors.label.gamma_multiply(0.55)
        };
        painter.rect_filled(
            visual_thumb,
            egui::CornerRadius::same(bar_radius),
            thumb_color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_geometry_when_circuit_fits_horizontally() {
        let vp = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 240.0));
        assert!(compute_horizontal_scroll_geometry(vp, 0.0, 240.0, 0.0, 0.0).is_none());
        assert!(compute_horizontal_scroll_geometry(vp, 0.0, 240.0, 0.0, 0.4).is_none());
    }

    #[test]
    fn chevrons_appear_only_when_more_content_exists_on_that_side() {
        let vp = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 240.0));
        let at_start = compute_horizontal_scroll_geometry(vp, 0.0, 240.0, 0.0, 400.0).unwrap();
        assert!(at_start.left_button.is_none());
        assert!(at_start.right_button.is_some());

        let at_middle = compute_horizontal_scroll_geometry(vp, 0.0, 240.0, 200.0, 400.0).unwrap();
        assert!(at_middle.left_button.is_some());
        assert!(at_middle.right_button.is_some());

        let at_end = compute_horizontal_scroll_geometry(vp, 0.0, 240.0, 400.0, 400.0).unwrap();
        assert!(at_end.left_button.is_some());
        assert!(at_end.right_button.is_none());
    }

    #[test]
    fn thumb_left_round_trips_scroll_offset() {
        let vp = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 240.0));
        for target in [0.0, 125.0, 400.0] {
            let geom = compute_horizontal_scroll_geometry(vp, 0.0, 240.0, target, 400.0).unwrap();
            let recovered = thumb_left_to_scroll(
                geom.thumb_rect.min.x,
                geom.track_rect.min.x,
                geom.track_rect.width(),
                geom.thumb_rect.width(),
                400.0,
            );
            assert!(
                (recovered - target).abs() < 0.01,
                "expected {target}, got {recovered}"
            );
        }
    }

    #[test]
    fn chevron_step_clamps_to_bounds() {
        assert_eq!(chevron_step_target(0.0, 1.0, 600.0, 500.0), 390.0);
        assert_eq!(chevron_step_target(390.0, 1.0, 600.0, 500.0), 500.0);
        assert_eq!(chevron_step_target(200.0, -1.0, 600.0, 500.0), 0.0);
    }
}
