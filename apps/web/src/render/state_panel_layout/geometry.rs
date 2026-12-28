use eframe::egui;

use super::StatePanelLayout;
use crate::app::{AppMode, QniApp};
use crate::constants::{
    state_circle_default_aspect_index, state_circle_layout, EMBED_STATE_PANEL_CIRCUIT_GAP,
    EMBED_STATE_PANEL_TIGHT_BOTTOM_MARGIN, STATE_CIRCLE_BOTTOM_MARGIN, STATE_HANDLE_HEIGHT,
    STATE_VIEWPORT_MIN_HEIGHT, TOOLBAR_HEIGHT, VERTICAL_SCREEN_INSET,
};
use crate::shared::amplitude_qubits;

impl QniApp {
    pub(crate) fn state_panel_layout(
        &self,
        rect: egui::Rect,
        state_count: usize,
    ) -> StatePanelLayout {
        let state_count = state_count.max(1);
        let qubits = amplitude_qubits(state_count);

        let qni = state_circle_layout(qubits, self.state_panel.aspect_index);
        let columns = qni.cols;
        let rows = qni.rows;
        let embed = matches!(self.mode, AppMode::Embed { .. });
        let natural_width =
            qni.size * qni.cols as f32 + (qni.line_width + 1.0) * qni.cols.saturating_sub(1) as f32;
        let natural_height =
            qni.size * qni.rows as f32 + (qni.line_width + 1.0) * qni.rows.saturating_sub(1) as f32;
        let handle_height = STATE_HANDLE_HEIGHT;

        const STRIP_CHAR_WIDTH: f32 = 9.0;
        const STRIP_PADDING_X: f32 = crate::tailwind::SPACING_3;
        const STRIP_LABEL_GAP: f32 = crate::tailwind::SPACING_4;
        let qubits_label = if qubits == 1 { "qubit" } else { "qubits" };
        let states_label = if state_count == 1 { "state" } else { "states" };
        let qubits_chars = format!("{qubits} {qubits_label}").chars().count();
        let states_chars = format!("{columns} × {rows} = {state_count} {states_label}")
            .chars()
            .count()
            + 2;
        let strip_min_width = (qubits_chars + states_chars) as f32 * STRIP_CHAR_WIDTH
            + STRIP_PADDING_X * 2.0
            + STRIP_LABEL_GAP;

        let vertical = self.orientation.is_vertical();
        let viewport_width = if vertical {
            vertical_panel_width(rect.width())
        } else if embed {
            self.state_panel
                .viewport_size
                .x
                .min((rect.width() - 2.0 * EMBED_STATE_PANEL_TIGHT_BOTTOM_MARGIN).max(1.0))
        } else {
            self.state_panel.viewport_size.x
        };
        let panel_width = if embed || vertical {
            viewport_width
        } else {
            viewport_width.max(strip_min_width)
        };
        let show_restart_button =
            matches!(self.mode, AppMode::Standalone) || self.on_restart.is_some();
        let (panel_min_y, viewport_height) = if vertical {
            (
                TOOLBAR_HEIGHT + VERTICAL_SCREEN_INSET - rect.min.y,
                self.state_panel
                    .vertical_viewport_height
                    .unwrap_or_else(|| vertical_viewport_height(natural_height, rect.height())),
            )
        } else if embed {
            embed_panel_vertical(
                rect.height(),
                self.circuit_bottom_y(rect) - rect.min.y,
                self.state_panel.viewport_size.y,
                show_restart_button,
            )
        } else {
            let viewport_height = self.state_panel.viewport_size.y;
            (
                rect.height() - STATE_CIRCLE_BOTTOM_MARGIN - handle_height - viewport_height,
                viewport_height,
            )
        };
        const STATE_GRID_HORIZONTAL_PADDING: f32 = crate::tailwind::SPACING_2;
        let fit_width = (panel_width - 2.0 * STATE_GRID_HORIZONTAL_PADDING).max(1.0);
        let fit = if embed || vertical {
            (fit_width / natural_width)
                .min(viewport_height / natural_height)
                .min(1.0)
        } else if natural_width <= panel_width {
            (fit_width / natural_width).min(1.0)
        } else {
            1.0
        };
        let zoom = self.state_panel.grid_zoom * fit;
        let size = qni.size * zoom;
        let stroke = (qni.line_width * zoom).max(0.5);
        let gap = (qni.line_width + 1.0) * zoom;
        let total_width = size * columns as f32 + gap * columns.saturating_sub(1) as f32;
        let total_height = size * rows as f32 + gap * rows.saturating_sub(1) as f32;
        let radius = size * 0.5;
        let inner_radius = (radius - stroke * 0.5).max(0.0);
        let panel_height = viewport_height + handle_height;
        let panel_min_x = rect.width() / 2.0 - panel_width / 2.0;
        let state_rect = egui::Rect::from_min_size(
            rect.min + egui::vec2(panel_min_x, panel_min_y),
            egui::vec2(panel_width, panel_height),
        );
        let viewport_rect = egui::Rect::from_min_max(
            state_rect.min + egui::vec2(0.0, handle_height),
            state_rect.max,
        );

        StatePanelLayout {
            show_restart_button,
            restart_tab_width: crate::render::restart_button::tab_width(self.locale),
            state_count,
            qubits,
            columns,
            size,
            gap,
            radius,
            stroke,
            inner_radius,
            grid_size: egui::vec2(total_width, total_height),
            viewport_rect,
            state_rect,
            handle_height,
        }
    }

    pub(crate) fn grid_origin(
        layout: &StatePanelLayout,
        viewport_offset: egui::Vec2,
        pan: egui::Vec2,
    ) -> egui::Pos2 {
        let viewport = layout.viewport_rect.translate(viewport_offset);
        let grid = layout.grid_size;
        egui::pos2(
            grid_axis_origin(viewport.min.x, viewport.width(), grid.x, pan.x),
            grid_axis_origin(viewport.min.y, viewport.height(), grid.y, pan.y),
        )
    }

    pub(crate) fn grid_offset_for_origin(
        layout: &StatePanelLayout,
        viewport_offset: egui::Vec2,
        origin: egui::Pos2,
    ) -> egui::Vec2 {
        let viewport = layout.viewport_rect.translate(viewport_offset);
        let grid = layout.grid_size;
        egui::vec2(
            grid_axis_pan_for_origin(viewport.min.x, viewport.width(), grid.x, origin.x),
            grid_axis_pan_for_origin(viewport.min.y, viewport.height(), grid.y, origin.y),
        )
    }
}

fn vertical_panel_width(screen_width: f32) -> f32 {
    (screen_width - 2.0 * VERTICAL_SCREEN_INSET).max(1.0)
}

fn vertical_viewport_height(natural_height: f32, screen_height: f32) -> f32 {
    (natural_height + crate::tailwind::SPACING_8)
        .min(screen_height / 4.0)
        .max(STATE_VIEWPORT_MIN_HEIGHT)
}

fn natural_grid_width(qubits: usize, aspect_index: usize) -> f32 {
    let qni = state_circle_layout(qubits, aspect_index);
    qni.size * qni.cols as f32 + (qni.line_width + 1.0) * qni.cols.saturating_sub(1) as f32
}

pub(crate) fn vertical_default_aspect_index(qubits: usize, screen_width: f32) -> usize {
    let panel_width = vertical_panel_width(screen_width);
    (0..=state_circle_default_aspect_index(qubits))
        .rev()
        .find(|&aspect| natural_grid_width(qubits, aspect) <= panel_width)
        .unwrap_or(0)
}

pub(crate) fn embed_panel_vertical(
    canvas_height: f32,
    circuit_bottom: f32,
    viewport_height: f32,
    show_restart_button: bool,
) -> (f32, f32) {
    let top_limit = circuit_bottom + EMBED_STATE_PANEL_CIRCUIT_GAP;
    let anchored_min_y =
        canvas_height - STATE_CIRCLE_BOTTOM_MARGIN - STATE_HANDLE_HEIGHT - viewport_height;
    if anchored_min_y >= top_limit {
        return (anchored_min_y, viewport_height);
    }
    let tab_margin = if show_restart_button {
        crate::render::restart_button::RESTART_TAB_HEIGHT
    } else {
        0.0
    };
    let available = canvas_height
        - EMBED_STATE_PANEL_TIGHT_BOTTOM_MARGIN
        - tab_margin
        - STATE_HANDLE_HEIGHT
        - top_limit;
    (
        top_limit,
        available.clamp(
            STATE_VIEWPORT_MIN_HEIGHT,
            viewport_height.max(STATE_VIEWPORT_MIN_HEIGHT),
        ),
    )
}

fn grid_axis_origin(viewport_min: f32, viewport_size: f32, grid_size: f32, pan: f32) -> f32 {
    if grid_size <= viewport_size {
        let slack = (viewport_size - grid_size) * 0.5;
        (viewport_min + slack + pan).clamp(viewport_min, viewport_min + slack * 2.0)
    } else {
        (viewport_min + pan).clamp(viewport_min + viewport_size - grid_size, viewport_min)
    }
}

fn grid_axis_pan_for_origin(
    viewport_min: f32,
    viewport_size: f32,
    grid_size: f32,
    origin: f32,
) -> f32 {
    if grid_size <= viewport_size {
        let slack = (viewport_size - grid_size) * 0.5;
        origin - (viewport_min + slack)
    } else {
        origin - viewport_min
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::CircuitOrientation;

    const CANVAS_HEIGHT: f32 = 560.0;
    const PHONE_SCREEN: egui::Rect = egui::Rect {
        min: egui::pos2(8.0, 8.0),
        max: egui::pos2(382.0, 836.0),
    };

    fn vertical_layout(json: &str, state_count: usize) -> StatePanelLayout {
        let ctx = egui::Context::default();
        let mut app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        app.load_circuit_json_into_editor(json, &ctx);
        app.orientation = CircuitOrientation::Vertical;
        app.state_panel.aspect_index =
            vertical_default_aspect_index(amplitude_qubits(state_count), PHONE_SCREEN.width());
        app.state_panel_layout(PHONE_SCREEN, state_count)
    }

    #[test]
    fn vertical_panel_top_is_below_toolbar() {
        assert_eq!(
            vertical_layout(r#"{"cols":[["H"],["•","X"]]}"#, 4)
                .state_rect
                .top(),
            TOOLBAR_HEIGHT + VERTICAL_SCREEN_INSET
        );
    }

    #[test]
    fn vertical_panel_spans_the_screen_inside_the_inset() {
        assert_eq!(
            vertical_layout(r#"{"cols":[["H"],["•","X"]]}"#, 4)
                .state_rect
                .width(),
            PHONE_SCREEN.width() - 2.0 * VERTICAL_SCREEN_INSET
        );
    }

    #[test]
    fn vertical_two_qubit_viewport_fits_one_row_with_padding() {
        let layout = vertical_layout(r#"{"cols":[["H"],["•","X"]]}"#, 4);

        assert_eq!(
            layout.viewport_rect.height(),
            64.0 + crate::tailwind::SPACING_8
        );
    }

    #[test]
    fn vertical_viewport_height_is_at_most_quarter_screen() {
        let layout = vertical_layout(r#"{"cols":[["H","H","H","H","H","H","H","H"]]}"#, 256);

        assert!(layout.viewport_rect.height() <= PHONE_SCREEN.height() / 4.0);
    }

    #[test]
    fn vertical_default_aspect_fits_panel_width_for_3_qubits() {
        assert_eq!(vertical_default_aspect_index(3, PHONE_SCREEN.width()), 2);
    }

    #[test]
    fn vertical_default_aspect_keeps_desktop_default_when_it_fits() {
        assert_eq!(vertical_default_aspect_index(2, PHONE_SCREEN.width()), 2);
    }

    #[test]
    fn vertical_grid_fits_the_panel_width() {
        let layout = vertical_layout(r#"{"cols":[["H","H","H","H","H","H","H","H"]]}"#, 256);

        assert!(layout.grid_size.x <= layout.viewport_rect.width());
    }

    #[test]
    fn embed_panel_keeps_bottom_anchor_when_clear_of_circuit() {
        let (min_y, _) = embed_panel_vertical(CANVAS_HEIGHT, 100.0, 160.0, false);
        assert_eq!(
            min_y,
            CANVAS_HEIGHT - STATE_CIRCLE_BOTTOM_MARGIN - STATE_HANDLE_HEIGHT - 160.0
        );
    }

    #[test]
    fn embed_panel_moves_below_circuit_when_anchor_would_cover_it() {
        let (min_y, _) = embed_panel_vertical(CANVAS_HEIGHT, 348.0, 160.0, false);
        assert_eq!(min_y, 348.0 + EMBED_STATE_PANEL_CIRCUIT_GAP);
    }

    #[test]
    fn embed_panel_viewport_shrinks_to_fit_below_circuit() {
        let (_, viewport) = embed_panel_vertical(CANVAS_HEIGHT, 348.0, 160.0, false);
        assert_eq!(
            viewport,
            CANVAS_HEIGHT
                - EMBED_STATE_PANEL_TIGHT_BOTTOM_MARGIN
                - STATE_HANDLE_HEIGHT
                - (348.0 + EMBED_STATE_PANEL_CIRCUIT_GAP)
        );
    }

    #[test]
    fn embed_panel_reserves_space_for_external_restart_tab_when_tight() {
        let (_, viewport) = embed_panel_vertical(CANVAS_HEIGHT, 348.0, 160.0, true);
        assert_eq!(
            viewport,
            CANVAS_HEIGHT
                - EMBED_STATE_PANEL_TIGHT_BOTTOM_MARGIN
                - crate::render::restart_button::RESTART_TAB_HEIGHT
                - STATE_HANDLE_HEIGHT
                - (348.0 + EMBED_STATE_PANEL_CIRCUIT_GAP)
        );
    }

    #[test]
    fn embed_panel_viewport_never_shrinks_below_minimum() {
        let (_, viewport) = embed_panel_vertical(CANVAS_HEIGHT, 520.0, 160.0, false);
        assert_eq!(viewport, STATE_VIEWPORT_MIN_HEIGHT);
    }

    #[test]
    fn six_qubit_standalone_grid_keeps_horizontal_inner_padding() {
        let ctx = egui::Context::default();
        let app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx));
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let layout = app.state_panel_layout(screen, 64);
        assert!(
            layout.viewport_rect.width() - layout.grid_size.x
                >= 2.0 * crate::tailwind::SPACING_2 - 0.5
        );
    }

    fn embed_app(json: &str, palette: Option<&[&str]>) -> QniApp {
        let ctx = egui::Context::default();
        let startup = crate::app::EmbedStartup::parse(json, true, palette, None).unwrap();
        QniApp::new_with_startup(&eframe::CreationContext::_new_kittest(ctx), Some(startup))
    }

    fn small_embed_rect() -> egui::Rect {
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960.0, CANVAS_HEIGHT))
    }

    #[test]
    fn small_full_palette_embed_panel_clears_cnot_target() {
        let app = embed_app(r#"{"cols":[["|0>","|0>"],["H"],["•","X"]]}"#, None);
        let rect = small_embed_rect();
        let layout = app.state_panel_layout(rect, 4);
        assert!(layout.state_rect.min.y >= app.circuit_bottom_y(rect));
    }

    #[test]
    fn small_restricted_palette_embed_panel_clears_cnot_target() {
        let app = embed_app(
            r#"{"cols":[["|0>","|0>"],["H"],["•","X"]]}"#,
            Some(&["H", "•", "X"]),
        );
        let rect = small_embed_rect();
        let layout = app.state_panel_layout(rect, 4);
        assert!(layout.state_rect.min.y >= app.circuit_bottom_y(rect));
    }

    #[test]
    fn narrow_embed_panel_stays_inside_canvas() {
        let app = embed_app(r#"{"cols":[["|0>"]]}"#, Some(&["H", "X"]));
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(354.0, 592.0));
        let layout = app.state_panel_layout(rect, 2);
        assert!(rect.contains_rect(layout.state_rect));
    }

    #[test]
    fn initial_grid_fits_a_shrunk_explicit_height() {
        let mut app = embed_app(r#"{"cols":[["H"]]}"#, None);
        app.state_panel.aspect_index = 4;
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 400.0));
        let layout = app.state_panel_layout(rect, 256);
        assert!(
            layout.grid_size.x <= layout.viewport_rect.width() + 0.01
                && layout.grid_size.y <= layout.viewport_rect.height() + 0.01
        );
    }

    #[test]
    fn fitted_grid_can_zoom_to_full_size_cells() {
        let mut app = embed_app(r#"{"cols":[["H"]]}"#, None);
        app.state_panel.aspect_index = 8;
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 600.0));
        let layout = app.state_panel_layout(rect, 65536);
        let (_, maximum) = layout.zoom_limits(app.state_panel.grid_zoom);
        app.state_panel.grid_zoom = maximum;
        assert!((app.state_panel_layout(rect, 65536).size - 256.0).abs() < 0.01);
    }

    #[test]
    fn insufficient_explicit_height_never_moves_panel_over_wires() {
        let mut app = embed_app(r#"{"cols":[["H","H","H","H","H","H"]]}"#, None);
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 400.0));
        let layout = app.state_panel_layout(rect, 64);
        app.clamp_state_panel_offset(&layout, rect);
        assert!(
            layout.state_rect.translate(app.state_panel.offset).top()
                >= app.circuit_bottom_y(rect) + EMBED_STATE_PANEL_CIRCUIT_GAP
        );
    }

    #[test]
    fn resize_in_shrunk_embed_starts_from_visible_viewport() {
        let mut app = embed_app(r#"{"cols":[["|0>","|0>"],["H"],["•","X"]]}"#, None);
        let mut rect = small_embed_rect();
        rect.max.y += 64.0;
        let layout = app.state_panel_layout(rect, 4);
        let pointer = layout.state_rect.right_bottom();
        app.begin_resize_drag(
            crate::app::ResizeCorner::BottomRight,
            pointer,
            layout.viewport_rect.size(),
        );
        app.apply_resize_drag(pointer - egui::vec2(0.0, 10.0));
        assert_eq!(
            app.state_panel.viewport_size.y,
            layout.viewport_rect.height() - 10.0
        );
    }

    #[test]
    fn standalone_panel_keeps_bottom_anchor() {
        let ctx = egui::Context::default();
        let app = QniApp::new(&eframe::CreationContext::_new_kittest(ctx));
        let layout = app.state_panel_layout(small_embed_rect(), 4);
        assert_eq!(
            layout.state_rect.max.y,
            CANVAS_HEIGHT - STATE_CIRCLE_BOTTOM_MARGIN
        );
    }
}
