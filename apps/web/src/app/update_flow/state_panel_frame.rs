use eframe::egui;

use super::StatePanelFrameState;
use crate::app::QniApp;
use crate::constants::{state_circle_default_aspect_index, MAX_QUBITS};
use crate::render::vertical_default_aspect_index;
use crate::shared::amplitude_qubits;

impl QniApp {
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn test_state_panel_dimensions(&mut self) -> (usize, bool) {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let frame = self.prepare_state_panel_frame(rect);
        (frame.state_count, frame.recompute)
    }

    pub(super) fn prepare_state_panel_frame(
        &mut self,
        screen_rect: egui::Rect,
    ) -> StatePanelFrameState {
        let base_state_count = self.state_count();
        let state_count = if self.dragging.is_some() {
            self.drag_state_count.unwrap_or(base_state_count)
        } else {
            base_state_count
        };
        let recompute = self.gpu_plan.needs_recompute_for(state_count);
        self.clamp_state_viewport_size();

        let aspect_qubits = amplitude_qubits(state_count).clamp(1, MAX_QUBITS);
        if !self.state_panel.aspect_customized {
            self.state_panel.aspect_index = if self.orientation.is_vertical() {
                vertical_default_aspect_index(aspect_qubits, screen_rect.width())
            } else {
                state_circle_default_aspect_index(aspect_qubits)
            };
        } else {
            self.state_panel.aspect_index = self.state_panel.aspect_index.min(aspect_qubits);
        }
        if self.dragging.is_none() {
            self.state_panel.vertical_viewport_height = None;
        }
        let layout = self.state_panel_layout(screen_rect, state_count);
        let (min_zoom, max_zoom) = layout.zoom_limits(self.state_panel.grid_zoom);
        self.state_panel.grid_zoom = self.state_panel.grid_zoom.clamp(min_zoom, max_zoom);

        let layout = self.state_panel_layout(screen_rect, state_count);
        if self.orientation.is_vertical() {
            self.state_panel.vertical_viewport_height = Some(layout.viewport_rect.height());
        }
        self.clamp_state_panel_offset(&layout, screen_rect);
        self.clamp_state_grid_offset(&layout);

        StatePanelFrameState {
            state_count,
            recompute,
            layout,
        }
    }

    pub(super) fn process_state_panel_interactions(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        screen_rect: egui::Rect,
        state_frame: &StatePanelFrameState,
    ) {
        if !self.state_panel_visible() {
            self.state_panel.drag = None;
            self.state_panel.resize_drag = None;
            self.state_panel.hovered_resize_corner = None;
            self.state_panel.hovered_cell = None;
            self.state_panel.aspect_popover_open = false;
            return;
        }
        let pointer_over_scrollbar = self.horizontal_scrollbar_drag.is_some()
            || ctx
                .input(|i| i.pointer.latest_pos())
                .is_some_and(|pos| self.horizontal_scrollbar_contains(pos));
        if pointer_over_scrollbar
            && self.state_panel.drag.is_none()
            && self.state_panel.resize_drag.is_none()
        {
            self.state_panel.hovered_resize_corner = None;
            self.state_panel.hovered_cell = None;
            return;
        }
        let state_rect = state_frame
            .layout
            .state_rect
            .translate(self.state_panel.offset);
        let handle_rect = egui::Rect::from_min_size(
            state_rect.min,
            egui::vec2(
                state_rect.width(),
                state_frame.layout.handle_height.max(6.0),
            ),
        );

        let movable = !self.orientation.is_vertical();
        if movable {
            self.process_state_panel_strip_drag(ui, &state_frame.layout, screen_rect, handle_rect);
        }
        self.process_state_panel_viewport_pan_and_zoom(
            ctx,
            ui,
            &state_frame.layout,
            screen_rect,
            state_frame.state_count,
        );
        let dims_hit = QniApp::dims_hit_rect(ctx, &state_frame.layout, self.state_panel.offset);
        let aspect_qubits = amplitude_qubits(state_frame.state_count).clamp(1, MAX_QUBITS);
        self.process_aspect_dims(ctx, ui, aspect_qubits, dims_hit);
        self.process_aspect_popover(ctx, ui, aspect_qubits, dims_hit, state_rect);
        if movable {
            self.process_resize_handles(ctx, ui, &state_frame.layout);
        } else {
            self.state_panel.resize_drag = None;
            self.state_panel.hovered_resize_corner = None;
        }
        if state_frame.layout.show_restart_button
            && crate::render::restart_button::interact(
                ui,
                state_frame.layout.restart_rect(self.state_panel.offset),
                self.locale,
            )
        {
            if !crate::app::entrance::prefers_reduced_motion() {
                self.restart_spin_started_at = Some(crate::shared::now_seconds());
            }
            if let Some(callback) = &self.on_restart {
                callback();
            } else {
                self.resample_measurements();
                self.gpu_plan.mark_dirty();
                ctx.request_repaint();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_state_panel_shows_restart_button_for_deterministic_circuit() {
        let ctx = egui::Context::default();
        let app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx));
        let screen_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        assert!(
            app.state_panel_layout(screen_rect, app.state_count())
                .show_restart_button
        );
    }

    #[test]
    fn standalone_state_panel_shows_restart_button_for_measurement_circuit() {
        let ctx = egui::Context::default();
        let mut app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        app.load_circuit_json_into_editor(r#"{"cols":[["H"],["Measure"]]}"#, &ctx);
        let screen_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        assert!(
            app.state_panel_layout(screen_rect, app.state_count())
                .show_restart_button
        );
    }

    #[test]
    fn standalone_state_panel_shows_restart_button_for_sample_display_circuit() {
        let ctx = egui::Context::default();
        let mut app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        app.load_circuit_json_into_editor(r#"{"cols":[["H"],["Sample1"]]}"#, &ctx);
        let screen_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        assert!(
            app.state_panel_layout(screen_rect, app.state_count())
                .show_restart_button
        );
    }

    #[test]
    fn clicking_standalone_restart_button_resamples_measurements_and_marks_dirty() {
        let ctx = egui::Context::default();
        let mut app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        app.load_circuit_json_into_editor(r#"{"cols":[["H"],["Measure"]]}"#, &ctx);
        let screen_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let initial_seed = app.measurement_seed();
        app.gpu_plan.mark_clean_for(app.state_count());
        let state_frame = app.prepare_state_panel_frame(screen_rect);
        let center = state_frame
            .layout
            .restart_rect(app.state_panel.offset)
            .center();
        let run = |app: &mut QniApp, events: Vec<egui::Event>| {
            let _ = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen_rect),
                    events,
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        app.process_state_panel_interactions(&ctx, ui, screen_rect, &state_frame);
                    });
                },
            );
        };
        run(&mut app, vec![]);
        run(
            &mut app,
            vec![
                egui::Event::PointerMoved(center),
                egui::Event::PointerButton {
                    pos: center,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        run(
            &mut app,
            vec![
                egui::Event::PointerMoved(center),
                egui::Event::PointerButton {
                    pos: center,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert_eq!(
            (
                app.measurement_seed() != initial_seed,
                app.gpu_plan.needs_recompute_for(app.state_count())
            ),
            (true, true)
        );
    }
}
