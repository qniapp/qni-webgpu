use eframe::egui;

use super::CircuitFrameState;
use crate::app::QniApp;
use crate::colors::Colors;
use crate::constants::{TOOLBAR_HEIGHT, VERTICAL_CIRCUIT_GAP};
use crate::layout::PaletteCarousel;

impl QniApp {
    pub(super) fn show_circuit_scroll_area(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        screen_rect: egui::Rect,
        target_format: Option<eframe::wgpu::TextureFormat>,
        pointer_over_state_panel: bool,
        colors: &Colors,
    ) -> CircuitFrameState {
        let mut frame_state = CircuitFrameState {
            content_rect: None,
            gpu_batch: None,
            dragging_gate_id: None,
            live_drag_gpu_overlay_ready: false,
            insert_preview_painted: false,
        };

        if self.orientation.is_vertical() {
            // The vertical layout pans its circuit along the time axis
            // itself; a page scroll would fight that pan for the drag.
            let rect = self.vertical_circuit_rect(screen_rect);
            ui.interact(
                rect,
                ui.id().with("vertical-circuit"),
                egui::Sense::click_and_drag(),
            );
            self.show_circuit_content(
                ctx,
                ui,
                rect,
                screen_rect,
                target_format,
                pointer_over_state_panel,
                colors,
                &mut frame_state,
            );
            return frame_state;
        }

        let content_height = self.circuit_content_height(self.layout_qubits(), screen_rect);
        let dt = ctx.input(|i| i.unstable_dt).clamp(0.001, 0.05);
        let manual_wheel = ctx.input(|i| i.smooth_scroll_delta.y.abs() > 0.5);
        if manual_wheel {
            self.circuit_scroll_y_target = None;
        }
        let mut override_scroll_y: Option<f32> = None;
        if self.dragging.is_some() {
            self.circuit_scroll_y_target = None;
            if let (Some(vp), Some(pos)) = (
                self.circuit_viewport_rect,
                ctx.input(|i| i.pointer.latest_pos()),
            ) {
                let max_scroll_y = (content_height - vp.height()).max(0.0);
                let active_vp = egui::Rect::from_min_max(
                    egui::pos2(vp.min.x, self.visible_circuit_top(vp)),
                    vp.max,
                );
                if let Some(next_y) = crate::render::long_range_badges::compute_drag_edge_autoscroll(
                    active_vp,
                    pos,
                    self.circuit_scroll_y,
                    max_scroll_y,
                    dt,
                ) {
                    override_scroll_y = Some(next_y);
                    self.circuit_scroll_y = next_y;
                    ctx.request_repaint();
                }
            }
        } else if let Some(target_y) = self.circuit_scroll_y_target {
            let (next_y, finished) = crate::render::long_range_badges::step_smooth_scroll(
                self.circuit_scroll_y,
                target_y,
                dt,
            );
            override_scroll_y = Some(next_y);
            self.circuit_scroll_y = next_y;
            if finished {
                self.circuit_scroll_y_target = None;
            } else {
                ctx.request_repaint();
            }
        }

        let mut scroll_area = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .scroll_source(egui::scroll_area::ScrollSource {
                drag: egui::scroll_area::DragScroll::Never,
                mouse_wheel: !pointer_over_state_panel,
                scroll_bar: true,
            });
        if let Some(y) = override_scroll_y {
            scroll_area = scroll_area.vertical_scroll_offset(y);
        }
        let output = scroll_area.show(ui, |ui| {
            let (rect, _response) = ui.allocate_exact_size(
                egui::vec2(screen_rect.width(), content_height),
                egui::Sense::click_and_drag(),
            );
            self.show_circuit_content(
                ctx,
                ui,
                rect,
                screen_rect,
                target_format,
                pointer_over_state_panel,
                colors,
                &mut frame_state,
            );
        });
        self.circuit_scroll_y = output.state.offset.y;
        self.circuit_viewport_rect = Some(output.inner_rect);

        frame_state
    }

    #[allow(clippy::too_many_arguments)]
    fn show_circuit_content(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        screen_rect: egui::Rect,
        target_format: Option<eframe::wgpu::TextureFormat>,
        pointer_over_state_panel: bool,
        colors: &Colors,
        frame_state: &mut CircuitFrameState,
    ) {
        let pointer_over_param_ui =
            ctx.input(|input| input.pointer.latest_pos())
                .is_some_and(|pos| {
                    self.param_ui_contains(rect, pos)
                        || self.flag_ui_contains(pos)
                        || self.long_range_badge_contains(pos)
                        || self.horizontal_scroll_ui_contains(pos)
                });
        self.handle_input(
            rect,
            ctx,
            screen_rect,
            pointer_over_state_panel || pointer_over_param_ui,
        );
        let state_frame = self.prepare_state_panel_frame(screen_rect);
        self.process_gpu_recompute(
            target_format,
            state_frame.recompute,
            state_frame.state_count,
            ctx,
        );
        let content_changed = self.last_content_rect != Some(rect);
        self.last_content_rect = Some(rect);
        frame_state.content_rect = Some(rect);
        if content_changed {
            ctx.request_repaint();
        }

        let metrics = self.circuit_layout_metrics(rect);
        if self.dragging.is_some() || self.horizontal_scrollbar_drag.is_some() {
            self.circuit_scroll_time_target = None;
        } else if let Some(target_x) = self.circuit_scroll_time_target {
            let max_scroll = self.max_circuit_scroll(rect, &metrics);
            let clamped_target = target_x.clamp(0.0, max_scroll);
            let dt = ctx.input(|i| i.unstable_dt).clamp(0.001, 0.05);
            let (next_x, finished) = crate::render::long_range_badges::step_smooth_scroll(
                self.circuit_scroll_time,
                clamped_target,
                dt,
            );
            self.circuit_scroll_time = next_x.clamp(0.0, max_scroll);
            if finished {
                self.circuit_scroll_time_target = None;
            } else {
                ctx.request_repaint();
            }
        }
        let painter = ui.painter_at(rect);
        let fast_drag = self.dragging.is_some();
        frame_state.dragging_gate_id = self.dragging.map(|drag| drag.id);
        frame_state.live_drag_gpu_overlay_ready = frame_state
            .dragging_gate_id
            .is_some_and(|gate_id| self.live_drag_gpu_overlay_ready(gate_id));
        let (insert_preview_painted, gpu_batch) = self.draw_circuit(
            &painter,
            rect,
            &metrics,
            colors,
            fast_drag,
            frame_state.dragging_gate_id,
            self.circuit_scroll_time,
        );
        frame_state.insert_preview_painted = insert_preview_painted;
        frame_state.gpu_batch = Some(gpu_batch);
        let pointer_pos = ctx.input(|input| input.pointer.latest_pos());
        let pointer_over_picker = self
            .picker_overlay_rect
            .or(self.toolbar_more_overlay_rect)
            .is_some_and(|picker_rect| pointer_pos.is_some_and(|pos| picker_rect.contains(pos)));
        let pointer_over_vertical_panels =
            self.orientation.is_vertical() && pointer_pos.is_some_and(|pos| !rect.contains(pos));
        let pointer_over_param_ui_after = pointer_pos
            .is_some_and(|pos| self.param_ui_contains(rect, pos) || self.flag_ui_contains(pos));
        self.show_angle_input_overlay(
            ui,
            rect,
            &metrics,
            colors,
            frame_state.dragging_gate_id,
            self.circuit_scroll_time,
            pointer_over_state_panel
                || pointer_over_picker
                || pointer_over_vertical_panels
                || pointer_over_param_ui_after,
        );
        self.show_circuit_block_editor(ui, rect, &metrics, colors, self.circuit_scroll_time);
        self.show_param_bar(ctx, ui, rect, screen_rect, colors);
        self.show_flag_input_overlay(
            ui,
            rect,
            screen_rect,
            &metrics,
            frame_state.dragging_gate_id,
            self.circuit_scroll_time,
            pointer_over_state_panel
                || pointer_over_picker
                || pointer_over_vertical_panels
                || self.angle_editor.is_some()
                || self.param_popover.is_some(),
        );
        let overlay_blocked = pointer_over_state_panel
            || pointer_over_picker
            || pointer_over_vertical_panels
            || self.angle_editor.is_some()
            || self.param_popover.is_some()
            || self.flag_editor.is_some()
            || self.dragging.is_some();
        self.show_long_range_badges(
            ctx,
            ui,
            rect,
            &metrics,
            colors,
            frame_state.dragging_gate_id,
            self.circuit_scroll_time,
            overlay_blocked || self.horizontal_scrollbar_drag.is_some(),
        );
        let state_panel_rect = self.state_panel_visible().then(|| {
            state_frame
                .layout
                .state_rect
                .translate(self.state_panel.offset)
        });
        self.show_horizontal_scroll_affordance(
            ctx,
            ui,
            rect,
            screen_rect,
            &metrics,
            state_panel_rect,
            colors,
            overlay_blocked,
        );
        self.publish_layout_json(rect, screen_rect, &metrics);
    }

    /// Circuit area of the vertical layout: between the state panel (or
    /// the toolbar) and the palette carousel.
    fn vertical_circuit_rect(&mut self, screen_rect: egui::Rect) -> egui::Rect {
        let top = if self.state_panel_visible() {
            self.prepare_state_panel_frame(screen_rect)
                .layout
                .state_rect
                .max
                .y
        } else {
            TOOLBAR_HEIGHT
        };
        let bottom = if self.palette_carousel_visible() {
            PaletteCarousel::new(screen_rect, self.palette.len())
                .rect()
                .min
                .y
        } else {
            screen_rect.max.y
        };
        egui::Rect::from_min_max(
            egui::pos2(screen_rect.min.x, top + VERTICAL_CIRCUIT_GAP),
            egui::pos2(screen_rect.max.x, bottom - VERTICAL_CIRCUIT_GAP),
        )
    }
}

impl QniApp {
    /// Publishes screen geometry of the layout for browser tests: the
    /// orientation, the circuit area, each (column, wire) cell centre, and
    /// the vertical layout's palette carousel. Geometry only; no state
    /// values.
    #[cfg(all(target_arch = "wasm32", debug_assertions))]
    fn publish_layout_json(
        &self,
        rect: egui::Rect,
        screen_rect: egui::Rect,
        metrics: &crate::layout::LayoutMetrics,
    ) {
        let point = |pos: egui::Pos2| format!("{{\"x\":{:.3},\"y\":{:.3}}}", pos.x, pos.y);
        let rect_json = |rect: egui::Rect| {
            format!(
                "{{\"left\":{:.3},\"top\":{:.3},\"right\":{:.3},\"bottom\":{:.3}}}",
                rect.left(),
                rect.top(),
                rect.right(),
                rect.bottom()
            )
        };
        let projection = self.circuit_projection(rect, self.circuit_scroll_time);
        let cells = metrics
            .slot_centers
            .iter()
            .map(|&x| {
                let wires = metrics
                    .line_ys
                    .iter()
                    .map(|&y| point(projection.to_screen(egui::pos2(x, y))))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("[{wires}]")
            })
            .collect::<Vec<_>>()
            .join(",");
        let carousel = if self.orientation.is_vertical() && self.palette_carousel_visible() {
            let carousel = PaletteCarousel::new(screen_rect, self.palette.len());
            let slots = (0..crate::constants::CAROUSEL_GATES_PER_PAGE)
                .map(|slot| rect_json(carousel.slot_rect(slot)))
                .collect::<Vec<_>>()
                .join(",");
            let dots = (0..carousel.page_count())
                .map(|page| point(carousel.dot_center(page)))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"rect\":{},\"page\":{},\"pageCount\":{},\"slots\":[{slots}],\"prev\":{},\"next\":{},\"dots\":[{dots}]}}",
                rect_json(carousel.rect()),
                carousel.clamp_page(self.palette_page),
                carousel.page_count(),
                rect_json(carousel.prev_rect()),
                rect_json(carousel.next_rect()),
            )
        } else {
            "null".to_owned()
        };
        let orientation = if self.orientation.is_vertical() {
            "vertical"
        } else {
            "horizontal"
        };
        let horizontal_scroll = if let Some(geom) = self.horizontal_scroll_debug_geometry {
            let opt_rect =
                |r: Option<egui::Rect>| r.map(rect_json).unwrap_or_else(|| "null".to_owned());
            format!(
                "{{\"scroll\":{:.3},\"maxScroll\":{:.3},\"track\":{},\"thumb\":{},\"leftButton\":{},\"rightButton\":{}}}",
                geom.scroll,
                geom.max_scroll,
                rect_json(geom.track_rect),
                rect_json(geom.thumb_rect),
                opt_rect(geom.left_button),
                opt_rect(geom.right_button),
            )
        } else {
            "null".to_owned()
        };
        let json = format!(
            "{{\"orientation\":\"{orientation}\",\"circuitRect\":{},\"cells\":[{cells}],\"carousel\":{carousel},\"horizontalScroll\":{horizontal_scroll}}}",
            rect_json(rect),
        );
        crate::test_hooks::set_window_value(
            crate::test_hooks::QNI_LAYOUT_JSON,
            &wasm_bindgen::JsValue::from_str(&json),
        );
    }

    #[cfg(any(not(target_arch = "wasm32"), not(debug_assertions)))]
    fn publish_layout_json(
        &self,
        _rect: egui::Rect,
        _screen_rect: egui::Rect,
        _metrics: &crate::layout::LayoutMetrics,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(not(target_arch = "wasm32"), not(feature = "pages")))]
    fn hover_angle_label_behind_more(blocked: bool) -> QniApp {
        let ctx = egui::Context::default();
        let mut app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        let json = r#"{"cols":[["Rx"]]}"#;
        app.load_circuit_json_into_editor(json, &ctx);
        app.library = crate::app::circuit_library::for_startup(json.to_owned(), true).0;
        app.orientation = crate::layout::CircuitOrientation::Vertical;
        app.exec_mode = crate::app::ExecMode::Gpu;
        app.toolbar_more.open = true;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(280.0, 800.0));
        let _ = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |_| {
                app.show_exec_mode_toolbar(&ctx, &app.colors());
            },
        );
        let popup = app.toolbar_more_overlay_rect.expect("More is open");
        let content = app.vertical_circuit_rect(screen);
        let metrics = app.circuit_layout_metrics(content);
        let projection = app.circuit_projection(content, 0.0);
        let pointer = (popup.top().ceil() as i32..popup.bottom().floor() as i32)
            .flat_map(|y| {
                (popup.left().ceil() as i32..popup.right().floor() as i32)
                    .map(move |x| egui::pos2(x as f32, y as f32))
            })
            .find(|&pos| {
                app.angle_label_at_local_pos(Some(projection.to_local(pos)), &metrics, None)
                    .is_some()
            })
            .expect("fixture angle label must sit behind the actual More popup");
        if !blocked {
            app.toolbar_more_overlay_rect = None;
        }
        // Isolate the raw circuit-frame input gate from egui's separate popup
        // layer hit testing. The app retains the measured More overlay rect.
        let input_ctx = egui::Context::default();
        for _ in 0..2 {
            let _ = input_ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events: vec![egui::Event::PointerMoved(pointer)],
                    ..Default::default()
                },
                |ui| {
                    app.show_circuit_scroll_area(
                        &input_ctx,
                        ui,
                        screen,
                        None,
                        false,
                        &app.colors(),
                    );
                },
            );
        }
        app
    }

    #[cfg(all(not(target_arch = "wasm32"), not(feature = "pages")))]
    #[test]
    fn more_popup_blocks_angle_label_hover_in_circuit_frame() {
        let app = hover_angle_label_behind_more(true);
        assert!(app.angle_affordance.is_none());
    }

    #[cfg(all(not(target_arch = "wasm32"), not(feature = "pages")))]
    #[test]
    fn angle_label_behind_more_is_hoverable_without_overlay_blocking() {
        let app = hover_angle_label_behind_more(false);
        assert!(app.angle_affordance.is_some());
    }

    #[test]
    fn vertical_circuit_area_stays_put_while_a_drag_grows_the_state_panel() {
        let ctx = egui::Context::default();
        let mut app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        app.load_circuit_json_into_editor(r#"{"cols":[["H"],["•","X"]]}"#, &ctx);
        app.orientation = crate::layout::CircuitOrientation::Vertical;
        let screen = egui::Rect::from_min_max(egui::pos2(8.0, 8.0), egui::pos2(382.0, 836.0));
        let before = app.vertical_circuit_rect(screen);
        app.dragging = Some(crate::app::DragState {
            id: app.placed_gates[0].id,
            preview_pos: app.placed_gates[0].committed_pos(),
            offset: egui::Vec2::ZERO,
            original_column: None,
            click_copy: None,
        });
        app.drag_state_count = Some(8);

        assert_eq!(app.vertical_circuit_rect(screen), before);
    }

    #[test]
    fn circuit_batch_uses_the_refreshed_gpu_plan_in_the_same_frame() {
        let ctx = egui::Context::default();
        let mut app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        app.load_circuit_json_into_editor(r#"{"cols":[["Measure>a"],["X<a"],["Bloch"]]}"#, &ctx);
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let colors = app.colors();
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            },
            |root_ui| {
                egui::CentralPanel::default().show(root_ui, |ui| {
                    app.show_circuit_scroll_area(
                        &ctx,
                        ui,
                        rect,
                        Some(eframe::wgpu::TextureFormat::Rgba8Unorm),
                        false,
                        &colors,
                    );
                });
            },
        );
        let callbacks = output.shapes.into_iter().filter(|clipped| {
            matches!(&clipped.shape, egui::Shape::Callback(callback) if callback.rect.width() > 1000.0)
        }).count();
        assert_eq!(callbacks, 3);
    }
}
