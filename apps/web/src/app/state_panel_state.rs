use eframe::egui;

use crate::constants::{
    state_circle_default_aspect_index, STATE_VIEWPORT_DEFAULT_HEIGHT, STATE_VIEWPORT_DEFAULT_WIDTH,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ResizeCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl ResizeCorner {
    pub(crate) fn is_top(self) -> bool {
        matches!(self, ResizeCorner::TopLeft | ResizeCorner::TopRight)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ResizeDrag {
    pub(crate) corner: ResizeCorner,
    pub(crate) start_pointer: egui::Pos2,
    pub(crate) start_viewport_size: egui::Vec2,
    pub(crate) start_panel_offset: egui::Vec2,
}

#[derive(Clone, Debug)]
pub(crate) struct StatePanelState {
    pub(crate) drag: Option<egui::Vec2>,
    pub(crate) offset: egui::Vec2,
    pub(crate) grid_offset: egui::Vec2,
    pub(crate) grid_zoom: f32,
    pub(crate) viewport_size: egui::Vec2,
    pub(crate) resize_drag: Option<ResizeDrag>,
    pub(crate) hovered_resize_corner: Option<ResizeCorner>,
    pub(crate) hovered_cell: Option<u32>,
    pub(crate) aspect_index: usize,
    pub(crate) aspect_customized: bool,
    pub(crate) aspect_popover_open: bool,
    pub(crate) aspect_wheel_accum: f32,
    pub(crate) vertical_viewport_height: Option<f32>,
}

impl Default for StatePanelState {
    fn default() -> Self {
        Self {
            drag: None,
            offset: egui::Vec2::ZERO,
            grid_offset: egui::Vec2::ZERO,
            grid_zoom: 1.0,
            viewport_size: egui::vec2(STATE_VIEWPORT_DEFAULT_WIDTH, STATE_VIEWPORT_DEFAULT_HEIGHT),
            resize_drag: None,
            hovered_resize_corner: None,
            hovered_cell: None,
            aspect_index: state_circle_default_aspect_index(1),
            aspect_customized: false,
            aspect_popover_open: false,
            aspect_wheel_accum: 0.0,
            vertical_viewport_height: None,
        }
    }
}
