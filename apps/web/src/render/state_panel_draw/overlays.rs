use eframe::egui;

use super::super::{state_panel_chrome, state_panel_popup};
use crate::app::{QniApp, ResizeCorner};
use crate::colors::Colors;
use crate::render::state_panel_layout::StatePanelLayout;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_state_panel_overlays(
    app: &mut QniApp,
    painter: &egui::Painter,
    colors: &Colors,
    layout: &StatePanelLayout,
    offset: egui::Vec2,
    state_rect: egui::Rect,
    viewport_rect: egui::Rect,
    grid_origin: egui::Pos2,
    screen_rect: egui::Rect,
) {
    state_panel_chrome::draw_state_minimap(painter, colors, layout, viewport_rect, grid_origin);
    if layout.show_restart_button {
        let spin = super::super::restart_button::spin_angle(
            app.restart_spin_started_at,
            crate::shared::now_seconds(),
        );
        if spin.is_some() {
            painter.ctx().request_repaint();
        } else {
            app.restart_spin_started_at = None;
        }
        super::super::restart_button::paint(
            painter,
            layout.restart_rect(offset),
            colors,
            app.locale,
            spin,
        );
    }
    paint_aspect_popover(app, painter, colors, layout, offset, state_rect);
    if !app.orientation.is_vertical() {
        paint_resize_handles(app, painter, colors, state_rect);
    }
    paint_cell_popup(app, painter, colors, layout, grid_origin, screen_rect);
}

fn paint_aspect_popover(
    app: &QniApp,
    painter: &egui::Painter,
    colors: &Colors,
    layout: &StatePanelLayout,
    offset: egui::Vec2,
    state_rect: egui::Rect,
) {
    if !app.state_panel.aspect_popover_open {
        return;
    }

    let dims_rect = QniApp::dims_hit_rect(painter.ctx(), layout, offset);
    let (pop_rect, row_rects) = QniApp::aspect_popover_layout(
        state_rect,
        dims_rect,
        layout.qubits,
        painter.ctx().content_rect(),
    );
    state_panel_popup::draw_aspect_popover(
        painter,
        colors,
        state_rect,
        dims_rect,
        pop_rect,
        &row_rects,
        layout.qubits,
        app.state_panel.aspect_index.min(layout.qubits),
    );
}

fn paint_resize_handles(
    app: &QniApp,
    painter: &egui::Painter,
    colors: &Colors,
    state_rect: egui::Rect,
) {
    for corner in [
        ResizeCorner::TopLeft,
        ResizeCorner::TopRight,
        ResizeCorner::BottomLeft,
        ResizeCorner::BottomRight,
    ] {
        let dragging = app.active_resize_corner() == Some(corner);
        let color = match (corner.is_top(), dragging) {
            (true, false) => colors.state_resize_handle_top_idle,
            (true, true) => colors.state_resize_handle_top_drag,
            (false, false) => colors.state_resize_handle_bottom_idle,
            (false, true) => colors.state_resize_handle_bottom_drag,
        };
        state_panel_chrome::draw_resize_handle_arc(painter, corner, state_rect, color);
    }
}

fn paint_cell_popup(
    app: &QniApp,
    painter: &egui::Painter,
    colors: &Colors,
    layout: &StatePanelLayout,
    grid_origin: egui::Pos2,
    screen_rect: egui::Rect,
) {
    if app.gpu_plan.capacity_error().is_some() {
        return;
    }
    if let Some(cell) = app.state_panel.hovered_cell {
        state_panel_popup::draw_state_cell_popup(
            painter,
            colors,
            layout,
            grid_origin,
            screen_rect,
            cell,
            app.locale,
        );
    }
}
