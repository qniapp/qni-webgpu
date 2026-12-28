mod aspect;
mod clamp;
mod geometry;
mod hit_rects;

use eframe::egui;

pub(crate) use geometry::vertical_default_aspect_index;

pub(crate) struct StatePanelLayout {
    pub(super) state_count: usize,
    pub(super) qubits: usize,
    pub(super) columns: usize,
    pub(super) size: f32,
    pub(super) gap: f32,
    pub(super) radius: f32,
    pub(super) stroke: f32,
    pub(super) inner_radius: f32,
    pub(super) grid_size: egui::Vec2,
    pub(crate) viewport_rect: egui::Rect,
    pub(crate) state_rect: egui::Rect,
    pub(crate) handle_height: f32,
    pub(crate) show_restart_button: bool,
    pub(crate) restart_tab_width: f32,
}

impl StatePanelLayout {
    pub(crate) fn restart_rect(&self, offset: egui::Vec2) -> egui::Rect {
        let viewport = self.viewport_rect.translate(offset);
        let inset_x = crate::render::restart_button::RESTART_TAB_INSET_X;
        let max_width = (viewport.width() - 2.0 * inset_x).max(48.0);
        let width = self.restart_tab_width.min(max_width);
        egui::Rect::from_min_size(
            egui::pos2(viewport.left() + inset_x, viewport.bottom()),
            egui::vec2(width, crate::render::restart_button::RESTART_TAB_HEIGHT),
        )
    }

    pub(crate) fn zoom_limits(&self, current_zoom: f32) -> (f32, f32) {
        let (min, max) = crate::constants::state_grid_zoom_limits(self.size / current_zoom);
        (min.min(1.0), max)
    }

    pub(crate) fn cell_pitch(&self) -> f32 {
        self.size + self.gap
    }

    pub(crate) fn columns(&self) -> usize {
        self.columns
    }

    pub(crate) fn rows(&self) -> usize {
        self.state_count / self.columns.max(1)
    }
}
