use eframe::egui;
use std::time::Duration;

mod amplitude_display;
mod control_stage;
mod diagram;
mod layout;
mod postselect_stage;
mod text;
mod unitary_stage;
mod write_stage;

use crate::app::QniApp;
use crate::colors::Colors;
use crate::constants::{PALETTE_ROW_Y, PALETTE_SIZE};
use crate::layout::{palette_start_x, PaletteItem};

const FALLBACK_MIN_CONTENT_WIDTH: f32 = 216.0;

fn fallback_content_size(text: &text::TooltipText) -> egui::Vec2 {
    text.content_size(egui::vec2(FALLBACK_MIN_CONTENT_WIDTH, 0.0))
}

impl QniApp {
    pub(crate) fn draw_palette_tooltip(
        &self,
        painter: &egui::Painter,
        rect: egui::Rect,
        colors: &Colors,
    ) {
        if self.library.active_locked() || self.orientation.is_vertical() {
            return;
        }
        let Some(index) = self.hovered_palette_index else {
            return;
        };
        if self.dragging.is_some() {
            return;
        }
        let Some(item) = self.palette.item(index) else {
            return;
        };
        let palette_layout = self
            .palette
            .layout_with_category(rect.width(), self.palette_category);
        let Some(local) = self.palette.local_pos(index, &palette_layout) else {
            return;
        };

        let palette_start_x = palette_start_x(rect.width(), &palette_layout);
        let palette_origin = rect.min + egui::vec2(palette_start_x, PALETTE_ROW_Y);
        let gate_rect = egui::Rect::from_min_size(
            palette_origin + local.to_vec2(),
            egui::vec2(PALETTE_SIZE, PALETTE_SIZE),
        );

        let (info, gate) = match item {
            PaletteItem::Gate(entry) => (entry.kind.localized_info(self.locale), Some(entry.kind)),
            PaletteItem::CircuitBlock => (self.locale.comment_block_info(), None),
        };
        let chip_label = gate.and_then(|kind| kind.category_chip_label(self.locale));
        let unitary_spec = gate.and_then(unitary_stage::UnitaryStageSpec::for_gate);
        let write_spec = gate.and_then(write_stage::WriteStageSpec::for_gate);
        let postselect_spec = gate.and_then(postselect_stage::PostselectStageSpec::for_gate);
        let control_spec = gate.and_then(control_stage::ControlStageSpec::for_gate);
        let header_icon = unitary_spec
            .map(|spec| spec.gate)
            .or_else(|| write_spec.map(|spec| spec.gate))
            .or_else(|| postselect_spec.map(|spec| spec.gate))
            .or_else(|| control_spec.map(|spec| spec.gate));
        let text = text::layout_tooltip_text(painter, &info, header_icon, chip_label, colors);
        if let Some(spec) = unitary_spec {
            let reduced_motion = crate::app::entrance::prefers_reduced_motion();
            let elapsed = self
                .hovered_palette_started_at
                .map_or(0.0, |start| (crate::shared::now_seconds() - start).max(0.0));
            let stage_metrics = unitary_stage::UnitaryStageMetrics::new(spec.equations.len());
            let card = layout::place_tooltip_card(
                rect,
                gate_rect,
                text.content_size(stage_metrics.size()),
            );

            layout::paint_tooltip_card(painter, card, colors);
            let card_rect = card.placement.rect;
            let text_end_y = text::paint_tooltip_text(painter, card_rect, &text, colors);
            unitary_stage::paint_unitary_stage(
                painter,
                card_rect,
                text_end_y,
                &info,
                spec,
                colors,
                stage_metrics,
                elapsed,
                reduced_motion,
            );
            if !reduced_motion {
                painter
                    .ctx()
                    .request_repaint_after(Duration::from_millis(16));
            }
            return;
        }
        if let Some(spec) = write_spec {
            let reduced_motion = crate::app::entrance::prefers_reduced_motion();
            let elapsed = self
                .hovered_palette_started_at
                .map_or(0.0, |start| (crate::shared::now_seconds() - start).max(0.0));
            let stage_metrics = unitary_stage::UnitaryStageMetrics::new(spec.equations.len());
            let card = layout::place_tooltip_card(
                rect,
                gate_rect,
                text.content_size(stage_metrics.size()),
            );

            layout::paint_tooltip_card(painter, card, colors);
            let card_rect = card.placement.rect;
            let text_end_y = text::paint_tooltip_text(painter, card_rect, &text, colors);
            write_stage::paint_write_stage(
                painter,
                card_rect,
                text_end_y,
                &info,
                spec,
                colors,
                stage_metrics,
                elapsed,
                reduced_motion,
            );
            if !reduced_motion {
                painter
                    .ctx()
                    .request_repaint_after(Duration::from_millis(16));
            }
            return;
        }
        if let Some(spec) = postselect_spec {
            let reduced_motion = crate::app::entrance::prefers_reduced_motion();
            let elapsed = self
                .hovered_palette_started_at
                .map_or(0.0, |start| (crate::shared::now_seconds() - start).max(0.0));
            let stage_metrics = unitary_stage::UnitaryStageMetrics::new(spec.equations.len());
            let card = layout::place_tooltip_card(
                rect,
                gate_rect,
                text.content_size(stage_metrics.size()),
            );

            layout::paint_tooltip_card(painter, card, colors);
            let card_rect = card.placement.rect;
            let text_end_y = text::paint_tooltip_text(painter, card_rect, &text, colors);
            postselect_stage::paint_postselect_stage(
                painter,
                card_rect,
                text_end_y,
                &info,
                spec,
                colors,
                stage_metrics,
                elapsed,
                reduced_motion,
            );
            if !reduced_motion {
                painter
                    .ctx()
                    .request_repaint_after(Duration::from_millis(16));
            }
            return;
        }
        if let Some(spec) = control_spec {
            let reduced_motion = crate::app::entrance::prefers_reduced_motion();
            let elapsed = self
                .hovered_palette_started_at
                .map_or(0.0, |start| (crate::shared::now_seconds() - start).max(0.0));
            let stage_metrics = control_stage::ControlStageMetrics::new(spec.equations.len());
            let card = layout::place_tooltip_card(
                rect,
                gate_rect,
                text.content_size(stage_metrics.size()),
            );

            layout::paint_tooltip_card(painter, card, colors);
            let card_rect = card.placement.rect;
            let text_end_y = text::paint_tooltip_text(painter, card_rect, &text, colors);
            control_stage::paint_control_stage(
                painter,
                card_rect,
                text_end_y,
                &info,
                spec,
                colors,
                stage_metrics,
                elapsed,
                reduced_motion,
            );
            if !reduced_motion {
                painter
                    .ctx()
                    .request_repaint_after(Duration::from_millis(16));
            }
            return;
        }

        let card = layout::place_tooltip_card(rect, gate_rect, fallback_content_size(&text));
        layout::paint_tooltip_card(painter, card, colors);
        text::paint_tooltip_text(painter, card.placement.rect, &text, colors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gates::GateInfo;

    #[test]
    fn short_fallback_tooltip_keeps_248px_card_width() {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0));
        let gate_rect =
            egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(PALETTE_SIZE));
        let ctx = egui::Context::default();
        ctx.begin_pass(egui::RawInput::default());
        let painter = ctx.layer_painter(egui::LayerId::background());
        let info = GateInfo {
            name: "Swap",
            paragraphs: &[],
        };
        let text = text::layout_tooltip_text(&painter, &info, None, None, &Colors::new());
        let card = layout::place_tooltip_card(rect, gate_rect, fallback_content_size(&text));
        assert_eq!(card.placement.rect.width(), 248.0);
    }
}
