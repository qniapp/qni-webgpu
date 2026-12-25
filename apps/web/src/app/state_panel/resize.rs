use eframe::egui;

use crate::app::{QniApp, ResizeCorner, ResizeDrag};
use crate::constants::{
    STATE_VIEWPORT_MAX_HEIGHT, STATE_VIEWPORT_MAX_WIDTH, STATE_VIEWPORT_MIN_HEIGHT,
    STATE_VIEWPORT_MIN_WIDTH,
};
use crate::render::StatePanelLayout;

impl QniApp {
    pub(crate) fn apply_resize_drag(&mut self, pointer: egui::Pos2) {
        let Some(drag) = self.state_panel.resize_drag else {
            return;
        };
        let delta = pointer - drag.start_pointer;
        let dw = if matches!(
            drag.corner,
            ResizeCorner::TopLeft | ResizeCorner::BottomLeft
        ) {
            -delta.x
        } else {
            delta.x
        };
        let dh = if drag.corner.is_top() {
            -delta.y
        } else {
            delta.y
        };
        let new_w = (drag.start_viewport_size.x + dw)
            .clamp(STATE_VIEWPORT_MIN_WIDTH, STATE_VIEWPORT_MAX_WIDTH);
        let new_h = (drag.start_viewport_size.y + dh)
            .clamp(STATE_VIEWPORT_MIN_HEIGHT, STATE_VIEWPORT_MAX_HEIGHT);
        let eff_dw = new_w - drag.start_viewport_size.x;
        let eff_dh = new_h - drag.start_viewport_size.y;
        let eff_dx = if matches!(
            drag.corner,
            ResizeCorner::TopLeft | ResizeCorner::BottomLeft
        ) {
            -eff_dw
        } else {
            eff_dw
        };
        let eff_dy = if drag.corner.is_top() {
            -eff_dh
        } else {
            eff_dh
        };
        self.state_panel.viewport_size = egui::vec2(new_w, new_h);
        self.state_panel.offset.x = drag.start_panel_offset.x + eff_dx / 2.0;
        self.state_panel.offset.y = if drag.corner.is_top() {
            drag.start_panel_offset.y
        } else {
            drag.start_panel_offset.y + eff_dy
        };
    }

    pub(crate) fn begin_resize_drag(
        &mut self,
        corner: ResizeCorner,
        pointer: egui::Pos2,
        visible_viewport: egui::Vec2,
    ) {
        self.state_panel.viewport_size = visible_viewport.clamp(
            egui::vec2(STATE_VIEWPORT_MIN_WIDTH, STATE_VIEWPORT_MIN_HEIGHT),
            egui::vec2(STATE_VIEWPORT_MAX_WIDTH, STATE_VIEWPORT_MAX_HEIGHT),
        );
        self.state_panel.resize_drag = Some(ResizeDrag {
            corner,
            start_pointer: pointer,
            start_viewport_size: self.state_panel.viewport_size,
            start_panel_offset: self.state_panel.offset,
        });
    }

    pub(crate) fn end_resize_drag(&mut self) {
        self.state_panel.resize_drag = None;
    }

    pub(crate) fn active_resize_corner(&self) -> Option<ResizeCorner> {
        self.state_panel.resize_drag.map(|d| d.corner)
    }

    pub(crate) fn process_resize_handles(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        state_layout: &StatePanelLayout,
    ) {
        self.state_panel.hovered_resize_corner = None;
        for corner in [
            ResizeCorner::TopLeft,
            ResizeCorner::TopRight,
            ResizeCorner::BottomLeft,
            ResizeCorner::BottomRight,
        ] {
            let hit = QniApp::resize_handle_hit_rect(state_layout, self.state_panel.offset, corner);
            let id_label = match corner {
                ResizeCorner::TopLeft => "state_resize_tl",
                ResizeCorner::TopRight => "state_resize_tr",
                ResizeCorner::BottomLeft => "state_resize_bl",
                ResizeCorner::BottomRight => "state_resize_br",
            };
            let resp = ui.interact(hit, egui::Id::new(id_label), egui::Sense::drag());
            if resp.hovered() {
                self.state_panel.hovered_resize_corner = Some(corner);
            }
            if resp.drag_started() {
                if let Some(p) = resp.interact_pointer_pos() {
                    self.begin_resize_drag(corner, p, state_layout.viewport_rect.size());
                }
            }
            if resp.dragged() && self.active_resize_corner() == Some(corner) {
                if let Some(p) = resp.interact_pointer_pos() {
                    self.apply_resize_drag(p);
                }
            }
            if resp.drag_stopped() && self.active_resize_corner() == Some(corner) {
                self.end_resize_drag();
            }
            if resp.hovered() || self.active_resize_corner() == Some(corner) {
                let cursor = match corner {
                    ResizeCorner::TopLeft | ResizeCorner::BottomRight => {
                        egui::CursorIcon::ResizeNwSe
                    }
                    ResizeCorner::TopRight | ResizeCorner::BottomLeft => {
                        egui::CursorIcon::ResizeNeSw
                    }
                };
                ctx.set_cursor_icon(cursor);
            }
        }
    }
}
