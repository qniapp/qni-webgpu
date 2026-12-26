use eframe::egui;

use crate::constants::{
    PALETTE_DISPLAY_COLUMNS, PALETTE_DISPLAY_ROWS, PALETTE_GAP, PALETTE_MARGIN_X,
    PALETTE_PADDING_X, PALETTE_PADDING_Y, PALETTE_ROW_GAP, PALETTE_SECTION_GAP,
    PALETTE_SEPARATOR_WIDTH, PALETTE_SIZE,
};
use crate::gates::{
    default_palette_angle, palette_gate_kind, GateKind, ParametricAngle, PALETTE_GATE_COUNT,
    PALETTE_RIGHT_GATES, PALETTE_RIGHT_INDICES,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PaletteCategory {
    #[default]
    Basic,
    Rotation,
    Measure,
    Advanced,
}

type CellSlot = (usize, usize, usize);

const FULL_LEFT_COLUMNS: usize = 19;
const FULL_ROWS: usize = 3;

const FULL_LEFT_CELLS: &[CellSlot] = &[
    (1, 0, 0),
    (0, 1, 0),
    (4, 2, 0),
    (45, 3, 0),
    (48, 4, 0),
    (49, 5, 0),
    (10, 6, 0),
    (53, 7, 0),
    (32, 8, 0),
    (55, 9, 0),
    (56, 10, 0),
    (39, 11, 0),
    (40, 12, 0),
    (34, 13, 0),
    (61, 14, 0),
    (29, 15, 0),
    (30, 16, 0),
    (36, 17, 0),
    (37, 18, 0),
    (2, 0, 1),
    (13, 1, 1),
    (46, 2, 1),
    (47, 3, 1),
    (50, 4, 1),
    (51, 5, 1),
    (11, 6, 1),
    (54, 7, 1),
    (52, 8, 1),
    (57, 9, 1),
    (58, 10, 1),
    (41, 11, 1),
    (42, 12, 1),
    (35, 13, 1),
    (62, 14, 1),
    (43, 15, 1),
    (44, 16, 1),
    (22, 17, 1),
    (23, 18, 1),
    (3, 0, 2),
    (9, 1, 2),
    (5, 2, 2),
    (6, 3, 2),
    (7, 4, 2),
    (8, 5, 2),
    (12, 6, 2),
    (38, 7, 2),
    (31, 8, 2),
    (14, 9, 2),
    (15, 10, 2),
    (17, 11, 2),
    (18, 12, 2),
    (19, 13, 2),
    (26, 14, 2),
    (27, 15, 2),
    (28, 16, 2),
    (59, 17, 2),
    (60, 18, 2),
];

const BASIC_TAB_CELLS: &[CellSlot] = &[
    (1, 0, 0),
    (0, 1, 0),
    (4, 2, 0),
    (45, 3, 0),
    (2, 0, 1),
    (13, 1, 1),
    (46, 2, 1),
    (47, 3, 1),
    (14, 4, 1),
    (15, 5, 1),
    (3, 0, 2),
    (9, 1, 2),
    (5, 2, 2),
    (6, 3, 2),
    (7, 4, 2),
    (8, 5, 2),
];

const ROTATION_TAB_CELLS: &[CellSlot] = &[
    (10, 0, 0),
    (53, 1, 0),
    (48, 2, 0),
    (49, 3, 0),
    (55, 4, 0),
    (32, 5, 0),
    (11, 0, 1),
    (54, 1, 1),
    (50, 2, 1),
    (51, 3, 1),
    (57, 4, 1),
    (52, 5, 1),
    (12, 0, 2),
    (38, 1, 2),
    (56, 2, 2),
    (58, 3, 2),
    (31, 5, 2),
];

const MEASURE_TAB_CELLS: &[CellSlot] = &[
    (39, 0, 0),
    (40, 1, 0),
    (34, 2, 0),
    (61, 3, 0),
    (29, 4, 0),
    (30, 5, 0),
    (41, 0, 1),
    (42, 1, 1),
    (35, 2, 1),
    (62, 3, 1),
    (43, 4, 1),
    (44, 5, 1),
    (17, 0, 2),
    (18, 1, 2),
    (19, 2, 2),
    (26, 3, 2),
    (27, 4, 2),
    (28, 5, 2),
];

const ADVANCED_TAB_CELLS: &[CellSlot] = &[
    (36, 0, 0),
    (37, 1, 0),
    (22, 0, 1),
    (23, 1, 1),
    (59, 0, 2),
    (60, 1, 2),
];

impl PaletteCategory {
    pub(crate) const ALL: [Self; 4] = [Self::Basic, Self::Rotation, Self::Measure, Self::Advanced];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Basic => "Gates",
            Self::Rotation => "Rotate",
            Self::Measure => "Probes",
            Self::Advanced => "Multi",
        }
    }

    pub(crate) const fn cells(self) -> &'static [CellSlot] {
        match self {
            Self::Basic => BASIC_TAB_CELLS,
            Self::Rotation => ROTATION_TAB_CELLS,
            Self::Measure => MEASURE_TAB_CELLS,
            Self::Advanced => ADVANCED_TAB_CELLS,
        }
    }

    const fn tab_width(self) -> f32 {
        match self {
            Self::Basic => 46.0,
            Self::Rotation => 50.0,
            Self::Measure => 52.0,
            Self::Advanced => 42.0,
        }
    }
}

pub(crate) const PALETTE_TAB_HEADER_HEIGHT: f32 = 22.0;
pub(crate) const PALETTE_TAB_HEADER_GAP: f32 = 6.0;
pub(crate) const PALETTE_TAB_CONTENT_Y: f32 = PALETTE_TAB_HEADER_HEIGHT + PALETTE_TAB_HEADER_GAP;
const PALETTE_TAB_GAP: f32 = 10.0;
const TABBED_LEFT_COLUMNS: usize = 6;
const TABBED_ROWS: usize = 3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct PaletteTabBar {
    pub(crate) active: PaletteCategory,
    pub(crate) tabs: [(PaletteCategory, egui::Rect); 4],
    pub(crate) display_label_rect: egui::Rect,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PaletteLayout {
    pub(crate) total_width: f32,
    pub(crate) total_height: f32,
    pub(crate) separator: Option<egui::Rect>,
    pub(crate) tab_bar: Option<PaletteTabBar>,
    grid: PaletteGrid,
}

impl PaletteLayout {
    pub(crate) fn tab_at(&self, local_pos: egui::Pos2) -> Option<PaletteCategory> {
        let tab_bar = self.tab_bar?;
        tab_bar
            .tabs
            .into_iter()
            .find_map(|(cat, rect)| rect.contains(local_pos).then_some(cat))
    }
}

#[derive(Clone, Copy, Debug)]
enum PaletteGrid {
    Rows { columns: usize },
    Full(FullPaletteGrid),
    Tabbed(TabbedPaletteGrid),
}

#[derive(Clone, Copy, Debug)]
struct TabbedPaletteGrid {
    category: PaletteCategory,
    right_columns: usize,
    right_x: f32,
}

#[derive(Clone, Copy, Debug)]
struct FullPaletteGrid {
    right_columns: usize,
    right_x: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PaletteEntry {
    pub(crate) kind: GateKind,
    pub(crate) angle: Option<ParametricAngle>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaletteItem {
    Gate(PaletteEntry),
    CircuitBlock,
}

pub(crate) const CIRCUIT_BLOCK_PALETTE_TOKEN: &str = "{}";

pub(crate) const PALETTE_CIRCUIT_BLOCK_INDEX: usize = PALETTE_GATE_COUNT;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Palette {
    #[default]
    Full,
    Restricted(Vec<PaletteItem>),
}

impl Palette {
    pub(crate) fn restricted<S: AsRef<str>>(tokens: &[S]) -> Result<Self, String> {
        tokens
            .iter()
            .map(|token| {
                let token = token.as_ref();
                if token == CIRCUIT_BLOCK_PALETTE_TOKEN {
                    return Ok(PaletteItem::CircuitBlock);
                }
                crate::url_circuit::palette_token_to_gate(token)
                    .map(|(kind, angle)| {
                        PaletteItem::Gate(PaletteEntry {
                            kind,
                            angle: angle.or_else(|| default_palette_angle(kind)),
                        })
                    })
                    .ok_or_else(|| format!("unknown palette gate: {token}"))
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Self::Restricted)
    }

    pub(crate) fn is_hidden(&self) -> bool {
        matches!(self, Self::Restricted(entries) if entries.is_empty())
    }

    pub(crate) fn item(&self, index: usize) -> Option<PaletteItem> {
        match self {
            Self::Full if index == PALETTE_CIRCUIT_BLOCK_INDEX => Some(PaletteItem::CircuitBlock),
            Self::Full => palette_gate_kind(index).map(|kind| {
                PaletteItem::Gate(PaletteEntry {
                    kind,
                    angle: default_palette_angle(kind),
                })
            }),
            Self::Restricted(entries) => entries.get(index).copied(),
        }
    }

    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Full => PALETTE_CIRCUIT_BLOCK_INDEX + 1,
            Self::Restricted(entries) => entries.len(),
        }
    }

    pub(crate) fn offers_circuit_block(&self) -> bool {
        match self {
            Self::Full => true,
            Self::Restricted(entries) => entries.contains(&PaletteItem::CircuitBlock),
        }
    }

    pub(crate) fn layout(&self, canvas_width: f32) -> PaletteLayout {
        self.layout_with_category(canvas_width, PaletteCategory::Basic)
    }

    pub(crate) fn layout_with_category(
        &self,
        canvas_width: f32,
        category: PaletteCategory,
    ) -> PaletteLayout {
        match self {
            Self::Full => full_palette_layout(canvas_width, category),
            Self::Restricted(entries) => {
                let columns = restricted_columns(entries.len(), canvas_width);
                let rows = entries.len().div_ceil(columns.max(1));
                PaletteLayout {
                    total_width: palette_row_width(columns),
                    total_height: palette_column_height(rows),
                    separator: None,
                    tab_bar: None,
                    grid: PaletteGrid::Rows { columns },
                }
            }
        }
    }

    pub(crate) fn local_pos(&self, index: usize, layout: &PaletteLayout) -> Option<egui::Pos2> {
        if index >= self.len() {
            return None;
        }
        match layout.grid {
            PaletteGrid::Rows { columns } => Some(cell_pos(index % columns, index / columns)),
            PaletteGrid::Full(grid) => grid.local_pos(index),
            PaletteGrid::Tabbed(grid) => grid.local_pos(index),
        }
    }

    pub(crate) fn hit_test(&self, local_pos: egui::Pos2, layout: &PaletteLayout) -> Option<usize> {
        (0..self.len()).find(|&index| {
            self.local_pos(index, layout).is_some_and(|min| {
                egui::Rect::from_min_size(min, egui::vec2(PALETTE_SIZE, PALETTE_SIZE))
                    .contains(local_pos)
            })
        })
    }

    pub(crate) fn panel_height(&self, canvas_width: f32) -> f32 {
        if self.is_hidden() {
            0.0
        } else {
            self.layout(canvas_width).total_height + 2.0 * PALETTE_PADDING_Y
        }
    }

    pub(crate) fn circuit_shift_y(&self, canvas_width: f32) -> f32 {
        palette_column_height(PALETTE_DISPLAY_ROWS) + 2.0 * PALETTE_PADDING_Y
            - self.panel_height(canvas_width)
    }
}

fn restricted_columns(count: usize, canvas_width: f32) -> usize {
    if count == 0 {
        return 0;
    }
    let fit = (((palette_content_width(canvas_width) + PALETTE_GAP) / (PALETTE_SIZE + PALETTE_GAP))
        .floor() as usize)
        .max(1);
    balanced_columns(count, fit)
}

fn palette_content_width(canvas_width: f32) -> f32 {
    canvas_width - 2.0 * (PALETTE_MARGIN_X + PALETTE_PADDING_X)
}

fn balanced_columns(count: usize, limit: usize) -> usize {
    count.div_ceil(count.div_ceil(limit))
}

fn cell_pos(col: usize, row: usize) -> egui::Pos2 {
    egui::pos2(
        col as f32 * (PALETTE_SIZE + PALETTE_GAP),
        row as f32 * (PALETTE_SIZE + PALETTE_ROW_GAP),
    )
}

fn palette_column_height(rows: usize) -> f32 {
    if rows == 0 {
        0.0
    } else {
        rows as f32 * PALETTE_SIZE + (rows - 1) as f32 * PALETTE_ROW_GAP
    }
}

fn palette_row_width(count: usize) -> f32 {
    if count == 0 {
        0.0
    } else {
        count as f32 * PALETTE_SIZE + (count - 1) as f32 * PALETTE_GAP
    }
}

fn full_palette_layout(canvas_width: f32, category: PaletteCategory) -> PaletteLayout {
    let available = palette_content_width(canvas_width);
    let flat = FullPaletteGrid::new().layout();
    if flat.total_width <= available {
        flat
    } else {
        TabbedPaletteGrid::new(category).layout()
    }
}

impl TabbedPaletteGrid {
    fn new(category: PaletteCategory) -> Self {
        let left_width = palette_row_width(TABBED_LEFT_COLUMNS);
        let right_x = left_width + 2.0 * PALETTE_SECTION_GAP + PALETTE_SEPARATOR_WIDTH;
        Self {
            category,
            right_columns: PALETTE_DISPLAY_COLUMNS,
            right_x,
        }
    }

    fn spacer_slot(&self) -> usize {
        let displays = PALETTE_RIGHT_GATES.len() - 1;
        if displays % self.right_columns + 2 > self.right_columns {
            displays.next_multiple_of(self.right_columns)
        } else {
            displays
        }
    }

    fn layout(self) -> PaletteLayout {
        let total_width = self.right_x + palette_row_width(self.right_columns);
        let total_height = PALETTE_TAB_CONTENT_Y + palette_column_height(TABBED_ROWS);
        let mut tab_x = 0.0;
        let tabs = PaletteCategory::ALL.map(|cat| {
            let w = cat.tab_width();
            let rect = egui::Rect::from_min_size(
                egui::pos2(tab_x, 0.0),
                egui::vec2(w, PALETTE_TAB_HEADER_HEIGHT),
            );
            tab_x += w + PALETTE_TAB_GAP;
            (cat, rect)
        });
        let display_label_rect = egui::Rect::from_min_size(
            egui::pos2(self.right_x, 0.0),
            egui::vec2(
                palette_row_width(self.right_columns),
                PALETTE_TAB_HEADER_HEIGHT,
            ),
        );
        PaletteLayout {
            total_width,
            total_height,
            separator: Some(egui::Rect::from_min_size(
                egui::pos2(
                    self.right_x - PALETTE_SECTION_GAP - PALETTE_SEPARATOR_WIDTH,
                    0.0,
                ),
                egui::vec2(PALETTE_SEPARATOR_WIDTH, total_height),
            )),
            tab_bar: Some(PaletteTabBar {
                active: self.category,
                tabs,
                display_label_rect,
            }),
            grid: PaletteGrid::Tabbed(self),
        }
    }

    fn local_pos(&self, index: usize) -> Option<egui::Pos2> {
        if let Some(&(_, col, row)) = self
            .category
            .cells()
            .iter()
            .find(|&&(candidate, _, _)| candidate == index)
        {
            return Some(cell_pos(col, row) + egui::vec2(0.0, PALETTE_TAB_CONTENT_Y));
        }
        let slot = if index == PALETTE_CIRCUIT_BLOCK_INDEX {
            self.spacer_slot() + 1
        } else if palette_gate_kind(index) == Some(GateKind::Spacer) {
            self.spacer_slot()
        } else {
            PALETTE_RIGHT_INDICES
                .iter()
                .position(|candidate| *candidate == index)?
        };
        Some(
            cell_pos(slot % self.right_columns, slot / self.right_columns)
                + egui::vec2(self.right_x, PALETTE_TAB_CONTENT_Y),
        )
    }
}

impl FullPaletteGrid {
    fn new() -> Self {
        let left_width = palette_row_width(FULL_LEFT_COLUMNS);
        let right_x = left_width + 2.0 * PALETTE_SECTION_GAP + PALETTE_SEPARATOR_WIDTH;
        Self {
            right_columns: PALETTE_DISPLAY_COLUMNS,
            right_x,
        }
    }

    fn spacer_slot(&self) -> usize {
        let displays = PALETTE_RIGHT_GATES.len() - 1;
        if displays % self.right_columns + 2 > self.right_columns {
            displays.next_multiple_of(self.right_columns)
        } else {
            displays
        }
    }

    fn layout(self) -> PaletteLayout {
        let total_height = palette_column_height(FULL_ROWS.max(PALETTE_DISPLAY_ROWS));
        PaletteLayout {
            total_width: self.right_x + palette_row_width(self.right_columns),
            total_height,
            separator: Some(egui::Rect::from_min_size(
                egui::pos2(
                    self.right_x - PALETTE_SECTION_GAP - PALETTE_SEPARATOR_WIDTH,
                    0.0,
                ),
                egui::vec2(PALETTE_SEPARATOR_WIDTH, total_height),
            )),
            tab_bar: None,
            grid: PaletteGrid::Full(self),
        }
    }

    fn local_pos(&self, index: usize) -> Option<egui::Pos2> {
        if let Some(&(_, col, row)) = FULL_LEFT_CELLS
            .iter()
            .find(|&&(candidate, _, _)| candidate == index)
        {
            return Some(cell_pos(col, row));
        }
        let slot = if index == PALETTE_CIRCUIT_BLOCK_INDEX {
            self.spacer_slot() + 1
        } else if palette_gate_kind(index) == Some(GateKind::Spacer) {
            self.spacer_slot()
        } else {
            PALETTE_RIGHT_INDICES
                .iter()
                .position(|candidate| *candidate == index)?
        };
        Some(
            cell_pos(slot % self.right_columns, slot / self.right_columns)
                + egui::vec2(self.right_x, 0.0),
        )
    }
}

pub(crate) fn palette_start_x(width: f32, layout: &PaletteLayout) -> f32 {
    (width / 2.0 - layout.total_width / 2.0).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: f32 = 1052.0;
    const NARROW: f32 = 338.0;
    const PHASE_PALETTE: [&str; 9] = [
        "H", "X", "Y", "Z", "P(π/2)", "X^½", "Rx(π/2)", "Ry(π/2)", "Rz(π/2)",
    ];

    fn kinds(palette: &Palette) -> Vec<GateKind> {
        (0..palette.len())
            .filter_map(|index| match palette.item(index) {
                Some(PaletteItem::Gate(entry)) => Some(entry.kind),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn restricted_palette_accepts_every_mini_qni_token() {
        let palette =
            Palette::restricted(&["|0>", "|1>", "H", "X", "Y", "Z", "P", "•", "Bloch"]).unwrap();

        assert_eq!(
            kinds(&palette),
            vec![
                GateKind::Write0,
                GateKind::Write1,
                GateKind::H,
                GateKind::X,
                GateKind::Y,
                GateKind::Z,
                GateKind::Phase,
                GateKind::Control,
                GateKind::BlochDisplay,
            ]
        );
    }

    #[test]
    fn restricted_bare_phase_drops_with_mini_qni_default_angle() {
        let palette = Palette::restricted(&["P"]).unwrap();

        let Some(PaletteItem::Gate(entry)) = palette.item(0) else {
            panic!("expected a phase gate");
        };
        assert_eq!(entry.angle, Some(ParametricAngle::default()));
    }

    #[test]
    fn restricted_phase_keeps_explicit_angle() {
        let palette = Palette::restricted(&["P(π/4)"]).unwrap();

        let Some(PaletteItem::Gate(entry)) = palette.item(0) else {
            panic!("expected a phase gate");
        };
        assert_eq!(entry.angle, ParametricAngle::parse_qni("π/4").ok());
    }

    #[test]
    fn restricted_palette_rejects_unknown_token() {
        assert!(Palette::restricted(&["H", "Foo"]).is_err());
    }

    #[test]
    fn restricted_palette_rejects_span_suffix() {
        assert!(Palette::restricted(&["QFT3"]).is_err());
    }

    #[test]
    fn empty_restricted_palette_is_hidden() {
        assert!(Palette::restricted::<&str>(&[]).unwrap().is_hidden());
    }

    #[test]
    fn full_palette_keeps_circuit_in_place() {
        assert_eq!(Palette::Full.circuit_shift_y(DESKTOP), 0.0);
    }

    #[test]
    fn single_row_palette_lifts_circuit_by_two_rows() {
        let palette = Palette::restricted(&["H", "X"]).unwrap();

        assert_eq!(
            palette.circuit_shift_y(WIDE),
            2.0 * (PALETTE_SIZE + PALETTE_ROW_GAP)
        );
    }

    #[test]
    fn hidden_palette_lifts_circuit_by_whole_panel() {
        let palette = Palette::restricted::<&str>(&[]).unwrap();

        assert_eq!(
            palette.circuit_shift_y(WIDE),
            Palette::Full.panel_height(DESKTOP)
        );
    }

    #[test]
    fn restricted_palette_has_no_display_separator() {
        let palette = Palette::restricted(&["H", "Bloch"]).unwrap();

        assert_eq!(palette.layout(WIDE).separator, None);
    }

    #[test]
    fn restricted_hit_test_round_trips_entries() {
        let palette = Palette::restricted(&["|0>", "H", "•"]).unwrap();
        let layout = palette.layout(WIDE);
        let hits = (0..palette.len())
            .map(|index| {
                let local = palette.local_pos(index, &layout).unwrap();
                palette.hit_test(
                    local + egui::vec2(PALETTE_SIZE / 2.0, PALETTE_SIZE / 2.0),
                    &layout,
                )
            })
            .collect::<Vec<_>>();

        assert_eq!(hits, vec![Some(0), Some(1), Some(2)]);
    }

    #[test]
    fn wide_canvas_keeps_restricted_palette_in_one_row() {
        let palette = Palette::restricted(&PHASE_PALETTE).unwrap();

        assert_eq!(palette.layout(WIDE).total_height, PALETTE_SIZE);
    }

    #[test]
    fn narrow_canvas_wraps_restricted_palette_into_balanced_rows() {
        let palette = Palette::restricted(&PHASE_PALETTE).unwrap();

        assert_eq!(palette.layout(NARROW).total_width, palette_row_width(5));
    }

    #[test]
    fn wrapped_palette_panel_fits_inside_canvas_margins() {
        let palette = Palette::restricted(&PHASE_PALETTE).unwrap();
        let layout = palette.layout(NARROW);
        let left = palette_start_x(NARROW, &layout) - PALETTE_PADDING_X;
        let right = left + layout.total_width + 2.0 * PALETTE_PADDING_X;

        assert!(left >= PALETTE_MARGIN_X && right <= NARROW - PALETTE_MARGIN_X);
    }

    #[test]
    fn wrapped_palette_starts_second_row_below_first() {
        let palette = Palette::restricted(&PHASE_PALETTE).unwrap();
        let layout = palette.layout(NARROW);

        assert_eq!(
            palette.local_pos(5, &layout),
            Some(egui::pos2(0.0, PALETTE_SIZE + PALETTE_ROW_GAP))
        );
    }

    #[test]
    fn two_row_wrapped_palette_lifts_circuit_by_one_row() {
        let palette = Palette::restricted(&PHASE_PALETTE).unwrap();

        assert_eq!(
            palette.circuit_shift_y(NARROW),
            PALETTE_SIZE + PALETTE_ROW_GAP
        );
    }

    #[test]
    fn three_row_wrapped_palette_keeps_circuit_in_place() {
        let palette = Palette::restricted(&["H"; 7]).unwrap();

        assert_eq!(palette.circuit_shift_y(200.0), 0.0);
    }

    #[test]
    fn wrapped_hit_test_round_trips_entries() {
        let palette = Palette::restricted(&PHASE_PALETTE).unwrap();
        let layout = palette.layout(NARROW);
        let round_trips = (0..palette.len()).all(|index| {
            let local = palette.local_pos(index, &layout).unwrap();
            palette.hit_test(
                local + egui::vec2(PALETTE_SIZE / 2.0, PALETTE_SIZE / 2.0),
                &layout,
            ) == Some(index)
        });

        assert!(round_trips);
    }

    #[test]
    fn wrapped_hit_test_ignores_empty_cell_after_last_entry() {
        let palette = Palette::restricted(&PHASE_PALETTE).unwrap();
        let layout = palette.layout(NARROW);
        let empty = egui::pos2(
            4.0 * (PALETTE_SIZE + PALETTE_GAP) + PALETTE_SIZE / 2.0,
            PALETTE_SIZE + PALETTE_ROW_GAP + PALETTE_SIZE / 2.0,
        );

        assert_eq!(palette.hit_test(empty, &layout), None);
    }

    #[test]
    fn restricted_hit_test_ignores_second_row() {
        let palette = Palette::restricted(&["H"]).unwrap();
        let layout = palette.layout(WIDE);

        assert_eq!(
            palette.hit_test(
                egui::pos2(20.0, PALETTE_SIZE + PALETTE_ROW_GAP + 20.0),
                &layout
            ),
            None
        );
    }

    const DESKTOP: f32 = 1264.0;
    const LAPTOP: f32 = 984.0;
    const PHONE_LANDSCAPE: f32 = 828.0;
    const SMALL: f32 = 784.0;
    const DENSITY_DISPLAY: usize = 25;

    fn sweep() -> impl Iterator<Item = f32> {
        (320..=1600).step_by(40).map(|width| width as f32)
    }

    #[test]
    fn desktop_full_palette_keeps_its_three_row_xyz_width() {
        assert_eq!(Palette::Full.layout(DESKTOP).total_width, 1058.0);
    }

    #[test]
    fn desktop_dimensions_remain_unchanged() {
        let layout = Palette::Full.layout(DESKTOP);
        assert_eq!(
            (
                layout.total_width,
                layout.total_height,
                layout.total_width + 2.0 * PALETTE_PADDING_X,
                Palette::Full.panel_height(DESKTOP)
            ),
            (1058.0, 136.0, 1090.0, 176.0)
        );
    }

    #[test]
    fn laptop_dimensions_use_the_compact_tabbed_grid() {
        let layout = Palette::Full.layout(LAPTOP);
        assert_eq!(
            (
                layout.tab_bar.is_some(),
                layout.total_width,
                layout.total_height,
                Palette::Full.panel_height(LAPTOP)
            ),
            (true, 434.0, 164.0, 204.0)
        );
    }

    #[test]
    fn spacer_is_directly_left_of_comment_in_every_right_grid() {
        let misplaced = sweep()
            .filter(|&width| {
                let layout = Palette::Full.layout(width);
                let spacer = Palette::Full.local_pos(21, &layout).unwrap();
                let comment = Palette::Full
                    .local_pos(PALETTE_CIRCUIT_BLOCK_INDEX, &layout)
                    .unwrap();
                spacer + egui::vec2(PALETTE_SIZE + PALETTE_GAP, 0.0) != comment
            })
            .collect::<Vec<_>>();
        assert_eq!(misplaced, Vec::<f32>::new());
    }

    #[test]
    fn right_grid_packs_displays_and_notes_into_three_rows() {
        let grid = FullPaletteGrid::new();
        let positions = [16, 20, 33, 24, 25, 21, PALETTE_CIRCUIT_BLOCK_INDEX]
            .map(|index| grid.local_pos(index).unwrap() - egui::vec2(grid.right_x, 0.0));
        assert_eq!(
            positions,
            [0, 1, 2, 3, 4, 6, 7].map(|slot| cell_pos(slot % 3, slot / 3))
        );
    }

    #[test]
    fn desktop_spacer_sits_on_third_row_left_of_comment() {
        let layout = Palette::Full.layout(DESKTOP);
        let spacer = Palette::Full.local_pos(21, &layout).unwrap();
        let comment = Palette::Full
            .local_pos(PALETTE_CIRCUIT_BLOCK_INDEX, &layout)
            .unwrap();

        assert_eq!(
            (spacer.y, comment),
            (
                2.0 * (PALETTE_SIZE + PALETTE_ROW_GAP),
                spacer + egui::vec2(PALETTE_SIZE + PALETTE_GAP, 0.0)
            )
        );
    }

    #[test]
    fn nine_hundred_forty_pixel_canvas_switches_to_tabbed_palette() {
        let layout = Palette::Full.layout(940.0);
        assert!(layout.tab_bar.is_some());
        let sep = layout.separator.expect("tabbed palette has separator");
        assert_eq!(sep.height(), layout.total_height);
    }

    #[test]
    fn six_hundred_twenty_four_pixel_canvas_switches_to_tabbed_palette() {
        let layout = Palette::Full.layout(624.0);
        assert!(layout.tab_bar.is_some());
        let sep = layout.separator.expect("tabbed palette has separator");
        assert_eq!(sep.height(), layout.total_height);
    }

    #[test]
    fn comment_keeps_stable_id() {
        assert_eq!(PALETTE_CIRCUIT_BLOCK_INDEX, 63);
    }

    #[test]
    fn full_grid_aligns_xyz_axes_across_three_rows() {
        let layout = Palette::Full.layout(DESKTOP);
        let rows = |indices: [usize; 3]| {
            indices.map(|idx| Palette::Full.local_pos(idx, &layout).unwrap().y)
        };
        let expected = [
            0.0,
            PALETTE_SIZE + PALETTE_ROW_GAP,
            2.0 * (PALETTE_SIZE + PALETTE_ROW_GAP),
        ];
        assert_eq!(rows([1, 2, 3]), expected);
        assert_eq!(rows([10, 11, 12]), expected);
        assert_eq!(rows([39, 41, 17]), expected);
        assert_eq!(rows([34, 35, 19]), expected);
    }

    #[test]
    fn compact_horizontal_width_uses_fixed_three_row_tabbed_palette() {
        let layout = Palette::Full.layout(PHONE_LANDSCAPE);
        let tab_bar = layout.tab_bar.expect("expected tabbed palette");
        assert_eq!(tab_bar.active, PaletteCategory::Basic);
        assert_eq!(
            layout.total_height,
            PALETTE_TAB_CONTENT_Y + palette_column_height(TABBED_ROWS)
        );
        assert_eq!(layout.separator.unwrap().height(), layout.total_height);
    }

    #[test]
    fn desktop_arithmetic_and_qft_occupy_multi_qubit_columns() {
        let layout = Palette::Full.layout(DESKTOP);
        let positions = [36, 37, 22, 23].map(|index| Palette::Full.local_pos(index, &layout));

        assert_eq!(
            positions,
            [
                Some(cell_pos(17, 0)),
                Some(cell_pos(18, 0)),
                Some(cell_pos(17, 1)),
                Some(cell_pos(18, 1)),
            ]
        );
    }

    #[test]
    fn small_window_places_rzz_in_rotation_and_arithmetic_in_advanced() {
        let rotation = Palette::Full.layout_with_category(SMALL, PaletteCategory::Rotation);
        assert_eq!(
            Palette::Full.local_pos(38, &rotation),
            Some(cell_pos(1, 2) + egui::vec2(0.0, PALETTE_TAB_CONTENT_Y))
        );
        assert_eq!(Palette::Full.local_pos(36, &rotation), None);

        let advanced = Palette::Full.layout_with_category(SMALL, PaletteCategory::Advanced);
        assert_eq!(
            [36, 37].map(|index| Palette::Full.local_pos(index, &advanced)),
            [
                Some(cell_pos(0, 0) + egui::vec2(0.0, PALETTE_TAB_CONTENT_Y)),
                Some(cell_pos(1, 0) + egui::vec2(0.0, PALETTE_TAB_CONTENT_Y)),
            ]
        );
    }

    #[test]
    fn desktop_density_display_sits_in_second_row() {
        let layout = Palette::Full.layout(DESKTOP);

        assert_eq!(
            Palette::Full.local_pos(DENSITY_DISPLAY, &layout).unwrap().y,
            PALETTE_SIZE + PALETTE_ROW_GAP
        );
    }

    #[test]
    fn laptop_keeps_display_section_in_two_rows() {
        let layout = Palette::Full.layout(LAPTOP);

        assert_eq!(
            Palette::Full.local_pos(DENSITY_DISPLAY, &layout).unwrap().y,
            PALETTE_TAB_CONTENT_Y + PALETTE_SIZE + PALETTE_ROW_GAP
        );
    }

    #[test]
    fn laptop_separator_spans_tabbed_panel_height() {
        let layout = Palette::Full.layout(LAPTOP);
        assert_eq!(layout.separator.unwrap().height(), layout.total_height);
    }

    #[test]
    fn laptop_keeps_compact_tabbed_height() {
        assert_eq!(
            Palette::Full.circuit_shift_y(LAPTOP),
            -PALETTE_TAB_CONTENT_Y
        );
    }

    #[test]
    fn phone_landscape_keeps_compact_tabbed_height() {
        assert_eq!(
            Palette::Full.circuit_shift_y(PHONE_LANDSCAPE),
            -PALETTE_TAB_CONTENT_Y
        );
    }

    #[test]
    fn phone_landscape_keeps_four_wide_right_grid_below_tab_header() {
        let layout = Palette::Full.layout(PHONE_LANDSCAPE);

        assert_eq!(
            Palette::Full.local_pos(DENSITY_DISPLAY, &layout).unwrap().y,
            PALETTE_TAB_CONTENT_Y + PALETTE_SIZE + PALETTE_ROW_GAP
        );
    }

    #[test]
    fn small_window_keeps_compact_tabbed_height() {
        assert_eq!(Palette::Full.circuit_shift_y(SMALL), -PALETTE_TAB_CONTENT_Y);
    }

    #[test]
    fn small_window_places_basic_gates_in_xyz_rows() {
        let layout = Palette::Full.layout_with_category(SMALL, PaletteCategory::Basic);

        assert_eq!(
            Palette::Full.local_pos(6, &layout),
            Some(cell_pos(3, 2) + egui::vec2(0.0, PALETTE_TAB_CONTENT_Y))
        );
        assert_eq!(
            Palette::Full.local_pos(8, &layout),
            Some(cell_pos(5, 2) + egui::vec2(0.0, PALETTE_TAB_CONTENT_Y))
        );
    }

    #[test]
    fn categories_partition_all_left_section_gates_without_duplicates() {
        let mut from_categories: Vec<usize> = PaletteCategory::ALL
            .into_iter()
            .flat_map(|cat| cat.cells().iter().map(|&(idx, _, _)| idx))
            .collect();
        let mut expected: Vec<usize> = FULL_LEFT_CELLS.iter().map(|&(idx, _, _)| idx).collect();
        from_categories.sort_unstable();
        expected.sort_unstable();
        assert_eq!(from_categories, expected);
    }

    #[test]
    fn tabbed_palette_keeps_right_section_and_separator_stationary_across_tabs() {
        let base = Palette::Full.layout_with_category(SMALL, PaletteCategory::Basic);
        let right_ids = [16, 20, 33, 24, 25, 21, PALETTE_CIRCUIT_BLOCK_INDEX];
        let base_right = right_ids.map(|id| Palette::Full.local_pos(id, &base));

        for cat in PaletteCategory::ALL {
            let layout = Palette::Full.layout_with_category(SMALL, cat);
            assert_eq!(layout.total_width, base.total_width);
            assert_eq!(layout.total_height, base.total_height);
            assert_eq!(layout.separator, base.separator);
            assert_eq!(
                right_ids.map(|id| Palette::Full.local_pos(id, &layout)),
                base_right
            );
            let tab_rect = layout
                .tab_bar
                .unwrap()
                .tabs
                .into_iter()
                .find_map(|(c, r)| (c == cat).then_some(r))
                .unwrap();
            assert_eq!(layout.tab_at(tab_rect.center()), Some(cat));
        }
    }

    #[test]
    fn full_palette_panel_stays_inside_canvas_margins() {
        let clipped = (560..=1600)
            .step_by(40)
            .map(|width| width as f32)
            .filter(|&width| {
                let layout = Palette::Full.layout(width);
                let left = palette_start_x(width, &layout) - PALETTE_PADDING_X;
                let right = left + layout.total_width + 2.0 * PALETTE_PADDING_X;
                left < PALETTE_MARGIN_X || right > width - PALETTE_MARGIN_X
            })
            .collect::<Vec<_>>();

        assert_eq!(clipped, Vec::<f32>::new());
    }

    #[test]
    fn full_palette_entries_stay_inside_panel() {
        let outside = sweep()
            .flat_map(|width| {
                PaletteCategory::ALL
                    .into_iter()
                    .map(move |cat| (width, cat))
            })
            .flat_map(|(width, cat)| (0..Palette::Full.len()).map(move |index| (width, cat, index)))
            .filter(|&(width, cat, index)| {
                let layout = Palette::Full.layout_with_category(width, cat);
                let Some(pos) = Palette::Full.local_pos(index, &layout) else {
                    return false;
                };
                let bounds = egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(layout.total_width, layout.total_height),
                );
                !bounds.contains_rect(egui::Rect::from_min_size(
                    pos,
                    egui::vec2(PALETTE_SIZE, PALETTE_SIZE),
                ))
            })
            .collect::<Vec<_>>();

        assert_eq!(outside, Vec::<(f32, PaletteCategory, usize)>::new());
    }

    #[test]
    fn full_palette_entries_clear_the_separator() {
        let overlapping = sweep()
            .flat_map(|width| {
                PaletteCategory::ALL
                    .into_iter()
                    .map(move |cat| (width, cat))
            })
            .flat_map(|(width, cat)| (0..Palette::Full.len()).map(move |index| (width, cat, index)))
            .filter(|&(width, cat, index)| {
                let layout = Palette::Full.layout_with_category(width, cat);
                let Some(pos) = Palette::Full.local_pos(index, &layout) else {
                    return false;
                };
                layout
                    .separator
                    .unwrap()
                    .intersects(egui::Rect::from_min_size(
                        pos,
                        egui::vec2(PALETTE_SIZE, PALETTE_SIZE),
                    ))
            })
            .collect::<Vec<_>>();

        assert_eq!(overlapping, Vec::<(f32, PaletteCategory, usize)>::new());
    }

    #[test]
    fn full_palette_hit_test_round_trips_every_entry() {
        let misses = sweep()
            .flat_map(|width| {
                PaletteCategory::ALL
                    .into_iter()
                    .map(move |cat| (width, cat))
            })
            .flat_map(|(width, cat)| (0..Palette::Full.len()).map(move |index| (width, cat, index)))
            .filter(|&(width, cat, index)| {
                let layout = Palette::Full.layout_with_category(width, cat);
                let Some(pos) = Palette::Full.local_pos(index, &layout) else {
                    return false;
                };
                let center = pos + egui::vec2(PALETTE_SIZE / 2.0, PALETTE_SIZE / 2.0);
                Palette::Full.hit_test(center, &layout) != Some(index)
            })
            .collect::<Vec<_>>();

        assert_eq!(misses, Vec::<(f32, PaletteCategory, usize)>::new());
    }

    #[test]
    fn full_palette_hit_test_ignores_separator() {
        let hits = [DESKTOP, LAPTOP, SMALL]
            .map(|width| {
                let layout = Palette::Full.layout(width);
                Palette::Full.hit_test(layout.separator.unwrap().center(), &layout)
            })
            .to_vec();

        assert_eq!(hits, vec![None; 3]);
    }

    #[test]
    fn full_palette_hit_test_ignores_gap_after_first_gate() {
        let layout = Palette::Full.layout(DESKTOP);

        assert_eq!(
            Palette::Full.hit_test(
                egui::pos2(PALETTE_SIZE + PALETTE_GAP / 2.0, PALETTE_SIZE / 2.0),
                &layout
            ),
            None
        );
    }
    #[test]
    fn full_palette_offers_the_circuit_block_last() {
        assert_eq!(
            Palette::Full.item(Palette::Full.len() - 1),
            Some(PaletteItem::CircuitBlock)
        );
    }

    #[test]
    fn desktop_circuit_block_sits_in_the_right_sections_bottom_row() {
        let layout = Palette::Full.layout(DESKTOP);

        assert_eq!(
            Palette::Full.local_pos(PALETTE_CIRCUIT_BLOCK_INDEX, &layout),
            Some(egui::pos2(
                layout.separator.unwrap().max.x
                    + PALETTE_SECTION_GAP
                    + (PALETTE_SIZE + PALETTE_GAP),
                2.0 * (PALETTE_SIZE + PALETTE_ROW_GAP),
            ))
        );
    }

    #[test]
    fn palette_hit_test_finds_the_circuit_block_slot() {
        let layout = Palette::Full.layout(DESKTOP);
        let local = Palette::Full
            .local_pos(PALETTE_CIRCUIT_BLOCK_INDEX, &layout)
            .unwrap()
            + egui::vec2(20.0, 20.0);

        assert_eq!(
            Palette::Full.hit_test(local, &layout),
            Some(PALETTE_CIRCUIT_BLOCK_INDEX)
        );
    }

    #[test]
    fn desktop_slot_after_the_circuit_block_is_empty() {
        let layout = Palette::Full.layout(DESKTOP);
        let local = Palette::Full
            .local_pos(PALETTE_CIRCUIT_BLOCK_INDEX, &layout)
            .unwrap()
            + egui::vec2(PALETTE_SIZE + PALETTE_GAP + 20.0, 20.0);

        assert_eq!(Palette::Full.hit_test(local, &layout), None);
    }

    #[test]
    fn full_palette_has_no_item_after_the_circuit_block() {
        let layout = Palette::Full.layout(DESKTOP);

        assert_eq!(
            Palette::Full.local_pos(PALETTE_CIRCUIT_BLOCK_INDEX + 1, &layout),
            None
        );
    }

    #[test]
    fn restricted_palette_accepts_the_circuit_block_token() {
        let palette = Palette::restricted(&["H", "{}"]).unwrap();

        assert_eq!(palette.item(1), Some(PaletteItem::CircuitBlock));
    }

    #[test]
    fn circuit_block_is_a_distinct_palette_item() {
        assert_eq!(
            Palette::Full.item(PALETTE_CIRCUIT_BLOCK_INDEX),
            Some(PaletteItem::CircuitBlock)
        );
    }

    #[test]
    fn restricted_palette_circuit_block_is_a_distinct_item() {
        assert_eq!(
            Palette::restricted(&["{}"]).unwrap().item(0),
            Some(PaletteItem::CircuitBlock)
        );
    }

    #[test]
    fn full_palette_has_no_item_after_its_last_slot() {
        assert_eq!(Palette::Full.item(Palette::Full.len()), None);
    }

    #[test]
    fn restricted_block_hit_test_round_trips_after_wrapping() {
        let palette = Palette::restricted(&["H", "X", "Y", "Z", "{}"]).unwrap();
        let layout = palette.layout(200.0);
        let local = palette.local_pos(4, &layout).unwrap();

        assert_eq!(
            palette.hit_test(
                local + egui::vec2(PALETTE_SIZE / 2.0, PALETTE_SIZE / 2.0),
                &layout
            ),
            Some(4)
        );
    }

    #[test]
    fn restricted_block_wraps_onto_another_row() {
        let palette = Palette::restricted(&["H", "X", "Y", "Z", "{}"]).unwrap();
        let layout = palette.layout(200.0);
        let local = palette.local_pos(4, &layout).unwrap();

        assert!(local.y > 0.0);
    }

    #[test]
    fn restricted_palette_rejects_an_open_block_marker() {
        assert!(Palette::restricted(&["{"]).is_err());
    }

    #[test]
    fn restricted_palette_with_the_token_offers_the_circuit_block() {
        assert!(Palette::restricted(&["H", "{}"])
            .unwrap()
            .offers_circuit_block());
    }

    #[test]
    fn restricted_palette_without_the_token_lacks_the_circuit_block() {
        assert!(!Palette::restricted(&["H"]).unwrap().offers_circuit_block());
    }

    #[test]
    fn full_palette_offers_the_circuit_block() {
        assert!(Palette::Full.offers_circuit_block());
    }
}
