use eframe::egui;

use crate::app::QniApp;
use crate::render::StatePanelLayout;

impl QniApp {
    pub(crate) fn process_state_panel_strip_drag(
        &mut self,
        ui: &mut egui::Ui,
        state_layout: &StatePanelLayout,
        screen_rect: egui::Rect,
        handle_rect: egui::Rect,
    ) {
        const STRIP_CORNER_EXCLUDE: f32 = 16.0;
        let strip_drag_rect = egui::Rect::from_min_max(
            handle_rect.min + egui::vec2(STRIP_CORNER_EXCLUDE, 0.0),
            handle_rect.max - egui::vec2(STRIP_CORNER_EXCLUDE + state_layout.restart_space(), 0.0),
        );
        let handle_response = ui.interact(
            strip_drag_rect,
            egui::Id::new("state_panel_handle"),
            egui::Sense::drag(),
        );
        if handle_response.drag_started() {
            if let Some(pos) = handle_response.interact_pointer_pos() {
                self.state_panel.drag = Some(pos - handle_rect.min);
            }
        }
        if handle_response.dragged() {
            if let (Some(pos), Some(offset)) = (
                handle_response.interact_pointer_pos(),
                self.state_panel.drag,
            ) {
                let desired_min = pos - offset;
                self.state_panel.offset = desired_min - state_layout.state_rect.min;
                self.clamp_state_panel_offset(state_layout, screen_rect);
            }
        }
        if handle_response.drag_stopped() {
            self.state_panel.drag = None;
        }
        if self.state_panel.drag.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if handle_response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_header_pointer(pointer_pos: egui::Pos2, pressed: bool) -> egui::CursorIcon {
        let ctx = egui::Context::default();
        let mut app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        let screen_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let layout = app.state_panel_layout(screen_rect, app.state_count());
        let handle_rect = egui::Rect::from_min_size(
            layout.state_rect.min,
            egui::vec2(layout.state_rect.width(), layout.handle_height),
        );
        let run = |app: &mut QniApp, events: Vec<egui::Event>| {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen_rect),
                    events,
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        app.process_state_panel_strip_drag(ui, &layout, screen_rect, handle_rect);
                    });
                },
            )
            .platform_output
            .cursor_icon
        };
        let _ = run(&mut app, vec![]);
        let mut events = vec![egui::Event::PointerMoved(pointer_pos)];
        if pressed {
            events.push(egui::Event::PointerButton {
                pos: pointer_pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            let _ = run(&mut app, events);
            return run(
                &mut app,
                vec![egui::Event::PointerMoved(
                    pointer_pos + egui::vec2(12.0, 0.0),
                )],
            );
        }
        run(&mut app, events)
    }

    #[test]
    fn hovering_state_panel_header_sets_grab_cursor() {
        let ctx = egui::Context::default();
        let app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx));
        let screen_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let layout = app.state_panel_layout(screen_rect, app.state_count());
        let center = egui::pos2(
            layout.state_rect.center().x,
            layout.state_rect.min.y + layout.handle_height * 0.5,
        );
        assert_eq!(run_header_pointer(center, false), egui::CursorIcon::Grab);
    }

    #[test]
    fn dragging_state_panel_header_sets_grabbing_cursor() {
        let ctx = egui::Context::default();
        let app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx));
        let screen_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let layout = app.state_panel_layout(screen_rect, app.state_count());
        let center = egui::pos2(
            layout.state_rect.center().x,
            layout.state_rect.min.y + layout.handle_height * 0.5,
        );
        assert_eq!(run_header_pointer(center, true), egui::CursorIcon::Grabbing);
    }
}
