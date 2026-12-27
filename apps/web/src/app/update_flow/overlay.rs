use eframe::egui;

use super::{CircuitFrameState, StatePanelFrameState};
use crate::app::entrance::{panel_slide_offsets, user_input_skips_entrance, ENTRANCE_EDGE_PAD};
use crate::app::QniApp;
use crate::colors::Colors;
use crate::shared::now_seconds;

impl QniApp {
    pub(super) fn draw_frame_overlay(
        &mut self,
        ctx: &egui::Context,
        frame: &mut eframe::Frame,
        screen_rect: egui::Rect,
        colors: &Colors,
        circuit_frame: &CircuitFrameState,
        state_frame: &StatePanelFrameState,
    ) {
        let overlay_painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("overlay"),
        ));
        let target_format = frame.wgpu_render_state().map(|state| state.target_format);
        self.process_gpu_recompute(
            target_format,
            state_frame.recompute,
            state_frame.state_count,
            ctx,
        );

        if let Some(content_rect) = circuit_frame.content_rect {
            let projection = self.circuit_projection(content_rect, self.circuit_scroll_time);
            self.draw_survival_labels(
                &overlay_painter,
                screen_rect,
                projection,
                colors,
                self.state_panel_visible().then(|| {
                    state_frame
                        .layout
                        .state_rect
                        .translate(self.state_panel.offset)
                }),
            );
        }
        let entrance_progress = self
            .entrance
            .advance(now_seconds(), user_input_skips_entrance(ctx));
        let entrance_active = !self.entrance.is_finished();
        if entrance_active {
            ctx.request_repaint();
        }
        let vertical = self.orientation.is_vertical();
        let toolbar_bottom = screen_rect.min.y + crate::constants::TOOLBAR_HEIGHT;
        let palette_travel = if vertical {
            crate::constants::CAROUSEL_PADDING_TOP
                + crate::constants::CAROUSEL_GATE_SIZE
                + crate::constants::CAROUSEL_DOT_TOP_GAP
                + crate::constants::CAROUSEL_DOT_SIZE
                + crate::constants::CAROUSEL_PADDING_BOTTOM
                + crate::tailwind::SPACING_6
                + ENTRANCE_EDGE_PAD
        } else {
            crate::constants::PALETTE_ROW_Y
                + self.palette.panel_height(screen_rect.width())
                + ENTRANCE_EDGE_PAD
        };
        let state_travel = if vertical {
            (state_frame.layout.state_rect.max.y - toolbar_bottom).max(0.0) + ENTRANCE_EDGE_PAD
        } else {
            (screen_rect.max.y - state_frame.layout.state_rect.min.y).max(0.0) + ENTRANCE_EDGE_PAD
        };
        let (palette_slide_y, state_slide_y) =
            panel_slide_offsets(entrance_progress, vertical, palette_travel, state_travel);
        let below_toolbar_clip = egui::Rect::from_min_max(
            egui::pos2(screen_rect.min.x, toolbar_bottom),
            screen_rect.max,
        );
        let palette_painter = if entrance_active && !vertical {
            overlay_painter.with_clip_rect(below_toolbar_clip)
        } else {
            overlay_painter.clone()
        };
        let palette_screen_rect = screen_rect.translate(egui::vec2(0.0, palette_slide_y));
        self.draw_palette(&palette_painter, palette_screen_rect, colors);
        if self.state_panel_visible() {
            let svp_t0 = now_seconds();
            let state_painter = if entrance_active && vertical {
                overlay_painter.with_clip_rect(below_toolbar_clip)
            } else {
                overlay_painter.clone()
            };
            self.draw_state_vector(
                &state_painter,
                colors,
                &state_frame.layout,
                self.state_panel.offset + egui::vec2(0.0, state_slide_y),
                state_frame.layout.handle_height,
                screen_rect,
                target_format,
            );
            if self.fps_hud_visible {
                let svp_secs = (now_seconds() - svp_t0).max(0.0) as f32;
                self.fps_hud_svp_history.push_back(svp_secs);
                while self.fps_hud_svp_history.len() > 120 {
                    self.fps_hud_svp_history.pop_front();
                }
            }
        }
        self.draw_horizontal_scrollbar_overlay(ctx, &overlay_painter, colors);
        if !self.state_panel_visible() && self.local_state_vector_active() {
            if let Some(target_format) = target_format {
                let callback = crate::gpu::StateVectorComputeCallback {
                    update: self.state_vector_update(),
                    target_format,
                };
                overlay_painter.add(egui::Shape::Callback(
                    eframe::egui_wgpu::Callback::new_paint_callback(screen_rect, callback),
                ));
            }
        }
        if let (Some(content_rect), Some(dragging_gate_id)) =
            (circuit_frame.content_rect, circuit_frame.dragging_gate_id)
        {
            let projection = self.circuit_projection(content_rect, self.circuit_scroll_time);
            if let Some(batch) = circuit_frame
                .gpu_batch
                .as_ref()
                .filter(|_| circuit_frame.insert_preview_painted)
            {
                self.draw_insert_preview_overlay(
                    &overlay_painter,
                    batch,
                    projection,
                    colors,
                    dragging_gate_id,
                );
            } else {
                self.draw_drag_preview(
                    &overlay_painter,
                    projection,
                    colors,
                    dragging_gate_id,
                    circuit_frame.live_drag_gpu_overlay_ready,
                );
            }
        }
        if let Some(content_rect) = circuit_frame.content_rect {
            let projection = self.circuit_projection(content_rect, self.circuit_scroll_time);
            self.draw_circuit_block_drag_overlay(&overlay_painter, projection, colors);
            self.draw_bloch_hover_popup(
                &overlay_painter,
                screen_rect,
                projection,
                circuit_frame.dragging_gate_id,
                colors,
            );
            self.draw_probability_hover_popup(
                &overlay_painter,
                screen_rect,
                projection,
                circuit_frame.dragging_gate_id,
                colors,
            );
            self.draw_amplitude_hover_popup(
                &overlay_painter,
                screen_rect,
                projection,
                circuit_frame.dragging_gate_id,
                colors,
            );
        }

        self.draw_palette_tooltip(&overlay_painter, screen_rect, colors);
    }
}
