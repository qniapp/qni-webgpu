//! App root — `QniApp` state, initialization, and small accessors.
//! Per-frame update order lives in `update_flow`.

mod circuit_history;
pub(crate) mod circuit_library;
mod circuit_model;
pub(crate) mod circuit_picker_state;
mod drag_controller;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod edit_toolbar_tests;
mod embed;
pub(crate) mod exec_mode;
mod external_gpu;
mod fps_hud;
mod gate_input;
mod gpu_drag_layout;
mod gpu_plan_state;
mod state_panel;
mod state_panel_state;
mod step_selection;
mod update_flow;

use crate::colors::{Colors, Theme, ThemeKind};
use crate::constants::{LINE_Y, MIN_QUBITS, STEP_OUTSET_Y, VERTICAL_WIRE0_RIGHT_INSET};
use crate::gates::{CircuitParameters, GateKind};
use crate::gpu::RunnerMeasurementSeed;
use crate::layout::{
    layout_metrics_with_gutters, CircuitGutters, CircuitOrientation, CircuitProjection,
    LayoutMetrics,
};
use crate::qubit_count::{QubitCapacity, QubitCount};
use crate::shared::now_seconds;
use circuit_history::CircuitRevision;
use circuit_library::CircuitLibrary;
use circuit_picker_state::PickerState;
use eframe::egui;
use std::collections::VecDeque;

pub(crate) use circuit_model::{
    AngleAffordance, AngleEditor, BlockEdges, CircuitBlock, CircuitBlockDrag, CircuitBlockEdge,
    CircuitBlockEditor, CircuitBlockError, CircuitBlockHover, CircuitBlockLabelSlot, CircuitBlocks,
    CircuitColumnIndex, ClickCopy, DragState, GateId, GateIdAllocator, LiveDragSnap, PlacedGate,
    SpanResizeDrag, SpanResizeEdge, SpanResizeHandle, WireIndex,
};
pub(crate) use embed::{AppMode, EmbedStartup};
pub(crate) use exec_mode::ExecMode;
pub(crate) use external_gpu::{format_gpu_duration, ExternalGpuStatus};
pub(crate) use gpu_plan_state::GpuPlanState;
pub(crate) use state_panel_state::{ResizeCorner, ResizeDrag, StatePanelState};

pub(crate) struct QniApp {
    pub(crate) mode: AppMode,
    pub(crate) on_restart: Option<Box<dyn Fn()>>,
    pub(crate) palette: crate::layout::Palette,
    theme: ThemeKind,
    circuit_revision: CircuitRevision,
    pub(crate) library: CircuitLibrary,
    pub(crate) picker: PickerState,
    picker_hover_suppressed_at: Option<egui::Pos2>,
    pub(crate) picker_drag_suppressed_until_release: bool,
    pub(crate) picker_submenu_toggle_suppressed_until_release: bool,
    pub(crate) picker_drag_animation_epoch: u64,
    pub(crate) toolbar_more: crate::render::toolbar::MoreState,
    pub(crate) toolbar_more_overlay_rect: Option<egui::Rect>,
    pub(crate) picker_overlay_rect: Option<egui::Rect>,
    gate_ids: GateIdAllocator,
    pub(crate) placed_gates: Vec<PlacedGate>,
    /// Labelled column ranges drawn around groups of gates (qni
    /// `circuit-block`). Presentation only; never part of the simulation.
    pub(crate) circuit_blocks: CircuitBlocks,
    /// Shared symbolic parameters (e.g. `γ = 3π/4`, `β = π/4`) referenced by
    /// parametric gates in this circuit. Empty when no parameters are used.
    pub(crate) circuit_params: CircuitParameters,
    /// Parameter name currently hovered in the parameter bar or on a gate label.
    pub(crate) hovered_param: Option<String>,
    /// Active parameter popover editor (slider + angle text input).
    pub(crate) param_popover: Option<crate::render::param_bar::ParamPopoverState>,
    /// In-flight horizontal scrub drag on a parameter chip.
    pub(crate) param_scrub: Option<crate::render::param_bar::ParamScrubState>,
    /// Selected denominator (`4`, `8`, or `16` for `π/4`, `π/8`, `π/16`) for
    /// parameter slider and scrub stepping.
    pub(crate) param_step_denom: u32,
    /// Gate whose flag label is currently hovered.
    pub(crate) hovered_flag_gate: Option<GateId>,
    /// Active inline flag / classical-condition editor popover.
    pub(crate) flag_editor: Option<crate::render::flag_input::FlagEditorState>,
    /// qni's optional circuit title (trimmed; empty when absent). Kept so
    /// the serialised circuit round-trips it.
    pub(crate) circuit_title: String,
    /// Scroll offset along the circuit's time axis, in egui pixels. When
    /// the circuit is longer than its area, this pushes the rendered
    /// circuit back by that many pixels (left in the horizontal layout, up
    /// in the vertical one) so the user can see the trailing gates. Always
    /// clamped to `CircuitGutters::max_scroll` post-update.
    pub(crate) circuit_scroll_time: f32,
    /// Active smooth horizontal scroll target (from clicking `‹` / `›`).
    pub(crate) circuit_scroll_time_target: Option<f32>,
    /// In-flight drag on the custom horizontal scrollbar thumb.
    pub(crate) horizontal_scrollbar_drag:
        Option<crate::render::horizontal_scroll::HorizontalScrollbarDrag>,
    /// Hit rects of currently rendered horizontal scroll controls (track + chevrons)
    /// so clicking them does not start a circuit pan or gate drag.
    pub(crate) horizontal_scroll_ui_rects: Vec<egui::Rect>,
    /// Latest rendered horizontal scroll geometry (used by layout debug export).
    pub(crate) horizontal_scroll_debug_geometry:
        Option<crate::render::horizontal_scroll::HorizontalScrollGeometry>,
    /// Last observed vertical scroll offset of the horizontal circuit
    /// `ScrollArea`, in egui pixels.
    pub(crate) circuit_scroll_y: f32,
    /// Active smooth vertical scroll jump target (from clicking a long-range
    /// off-screen partner badge).
    pub(crate) circuit_scroll_y_target: Option<f32>,
    /// Visible viewport rect of the horizontal circuit `ScrollArea`.
    pub(crate) circuit_viewport_rect: Option<egui::Rect>,
    /// Arrival pulse highlight after jumping to an off-screen gate.
    pub(crate) jump_highlight: Option<crate::render::long_range_badges::JumpHighlight>,
    /// Hit rects of currently rendered off-screen partner badges so clicking
    /// them does not start a circuit pan or gate drag.
    pub(crate) long_range_badge_rects: Vec<egui::Rect>,
    /// Screen layout of the circuit, decided once per frame from the canvas
    /// size and kept while a gesture is in progress.
    pub(crate) orientation: CircuitOrientation,
    /// Page shown by the vertical layout's palette carousel. UI-only.
    pub(crate) palette_page: usize,
    /// Active category tab in the compact horizontal tabbed palette.
    pub(crate) palette_category: crate::layout::PaletteCategory,
    /// Category tab currently hovered in the compact horizontal tabbed palette.
    pub(crate) hovered_palette_category: Option<crate::layout::PaletteCategory>,
    /// In-flight press on empty circuit space in the vertical layout.
    pub(crate) circuit_pan: Option<drag_controller::pan::CircuitPan>,
    pub(crate) dragging: Option<DragState>,
    pub(crate) dragging_live_snap: Option<LiveDragSnap>,
    pub(crate) dragging_live_display_snap: bool,
    pub(crate) dragging_live_gpu_plan_touched: bool,
    drag_state_count: Option<usize>,
    pub(crate) state_panel: StatePanelState,
    /// Resizable-span handle currently hovered (drives idle → hover color).
    /// `None` when no hand is on a resizable-span handle.
    pub(crate) hovered_span_resize_handle: Option<SpanResizeHandle>,
    /// In-flight resizable-span drag (only one at a time).
    pub(crate) span_resize_drag: Option<SpanResizeDrag>,
    /// Column index the pointer is currently hovering over for the
    /// step-preview interaction. Drives the live "state-vector at step
    /// k" preview without committing — drops back to `breakpoint_step`
    /// when the pointer leaves the slot row.
    pub(crate) hovered_step: Option<CircuitColumnIndex>,
    /// Delayed angle-label underline affordance for parametric gates. UI-only.
    pub(crate) angle_affordance: Option<AngleAffordance>,
    /// Inline angle editor for Phase / Rx / Ry / Rz gates. UI-only.
    pub(crate) angle_editor: Option<AngleEditor>,
    pub(crate) hovered_circuit_block: Option<CircuitBlockHover>,
    pub(crate) circuit_block_drag: Option<CircuitBlockDrag>,
    pub(crate) circuit_block_editor: Option<CircuitBlockEditor>,
    /// Column index the user clicked to "lock in" as the step shown.
    /// `None` means: show the final state (all columns applied). Loading a
    /// circuit selects the final committed column in standalone mode and step 0
    /// in embed modes. Empty circuits select step 0.
    pub(crate) breakpoint_step: Option<CircuitColumnIndex>,
    pub(crate) hovered_gate_id: Option<GateId>,
    /// `(gate_id, outcome)` for the Probability row under the pointer. The
    /// outcome index is geometry-only; probability values remain GPU-only.
    pub(crate) hovered_probability_outcome: Option<(GateId, u32)>,
    /// `(gate_id, outcome)` for the Amplitude cell under the pointer. The
    /// cell index is geometry-only; complex values remain GPU-only.
    pub(crate) hovered_amplitude_outcome: Option<(GateId, u32)>,
    /// `(gate_id, cell)` for the Density Matrix cell under the pointer. The
    /// cell index is row-major; density values remain GPU-only.
    pub(crate) hovered_density_cell: Option<(GateId, u32)>,
    pub(crate) hovered_palette_index: Option<usize>,
    qubit_count: usize,
    pub(crate) exec_mode: ExecMode,
    pub(crate) exec_mode_keyboard_focus: bool,
    pub(crate) external_gpu: external_gpu::ExternalGpuSession,
    pub(crate) gpu_plan: GpuPlanState,
    /// Fixed for this runner's lifetime; only GPU measurement sampling uses it.
    measurement_seed: RunnerMeasurementSeed,
    last_content_rect: Option<egui::Rect>,
    drag_cursor_pos: Option<egui::Pos2>,
    drag_repaint_deadline: Option<f64>,
    drag_repaint_pending: bool,
    startup_repaint_until: f64,
    pointer_was_down: bool,
    /// Debug HUD: backtick (`) toggles a small bottom-right overlay showing
    /// smoothed FPS + frame ms. Off by default — when on, forces continuous
    /// repaint so the reading stays responsive (which itself costs perf,
    /// hence the toggle). F12 is avoided because Chrome reserves it for
    /// DevTools.
    fps_hud_visible: bool,
    fps_hud_history: VecDeque<f32>,
    /// Per-frame CPU time spent inside `update()` (seconds). Lets the HUD
    /// split total frame ms (= stable_dt) into CPU vs GPU/sync.
    fps_hud_cpu_history: VecDeque<f32>,
    /// CPU time spent specifically inside `draw_state_vector` (seconds).
    /// Isolates the state-panel cost so the HUD can show it next to the
    /// total CPU time — useful for "is the state panel scaling badly?"
    /// diagnostics.
    fps_hud_svp_history: VecDeque<f32>,
    pub(crate) locale: crate::locale::Locale,
    japanese_font_installed: bool,
}

impl QniApp {
    pub(crate) fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::new_with_startup(cc, None)
    }

    pub(crate) fn new_with_startup(
        cc: &eframe::CreationContext<'_>,
        mut embed: Option<EmbedStartup>,
    ) -> Self {
        let mode = embed
            .as_ref()
            .map(|startup| startup.mode)
            .unwrap_or_default();
        let palette = embed
            .as_ref()
            .map(|startup| startup.palette.clone())
            .unwrap_or_default();
        let on_restart = embed.as_mut().and_then(|startup| startup.on_restart.take());
        let theme = Theme::default();
        theme.apply_to_context(&cc.egui_ctx);
        cc.egui_ctx.global_style_mut(|style| {
            style.spacing.window_margin = egui::Margin::same(0);
        });
        let locale = crate::locale::Locale::detect(!mode.uses_browser_state());
        cc.egui_ctx
            .set_fonts(crate::japanese_font::initial_fonts(locale));
        if mode.uses_browser_state() {
            Self::wire_test_hooks(&cc.egui_ctx);
        }
        cc.egui_ctx.request_repaint();
        let (library, initial_circuit, requested_exec_mode) = if let Some(startup) = embed {
            let circuit = crate::url_circuit::parse_circuit_json(&startup.circuit_json);
            let mut library = CircuitLibrary::seed();
            library.set_active_current_circuit(startup.circuit_json);
            (library, circuit, Some(ExecMode::Local))
        } else {
            // Restore a shared circuit from the URL (`#{"cols":[...]}` or
            // qni-style path) first. If no URL payload is present, use the
            // persisted active localStorage circuit; if no persisted library
            // exists, keep the seeded samples and a separate "Circuit 1" current
            // entry so examples are not overwritten by the empty editor.
            let url_circuit = crate::url_circuit::parse_circuit_from_url();
            let requested_exec_mode = crate::url_circuit::parse_exec_mode_from_url();
            let url_required_qubits =
                crate::url_circuit::qubit_count_from_gates(&url_circuit.gates);
            let url_serialized_qubits = QubitCount::try_new(url_required_qubits.max(MIN_QUBITS))
                .expect("URL serialized qubit count is at least one");
            let url_json = crate::url_circuit::circuit_to_json(
                &url_circuit.gates,
                &url_circuit.blocks,
                &url_circuit.title,
                url_serialized_qubits,
            );
            let (library, initial_json) = circuit_library::for_startup(
                url_json.clone(),
                crate::url_circuit::current_url_has_circuit_payload(),
            );
            let initial_circuit = if initial_json == url_json {
                url_circuit
            } else {
                crate::url_circuit::parse_circuit_json(&initial_json)
            };
            (library, initial_circuit, requested_exec_mode)
        };
        let crate::url_circuit::DecodedCircuit {
            gates: initial_gates,
            gate_ids,
            blocks: circuit_blocks,
            params: circuit_params,
            title: mut circuit_title,
        } = initial_circuit;
        if mode.uses_browser_state() && circuit_title.is_empty() {
            if let Some(name_title) = circuit_library::url_title_for_name(&library.active().name) {
                circuit_title = name_title.to_owned();
            }
        }
        let initial_required_qubits = crate::url_circuit::qubit_count_from_gates(&initial_gates);
        let exec_mode = ExecMode::for_circuit(
            requested_exec_mode.unwrap_or_default(),
            initial_required_qubits,
        );
        let initial_qubit_count = exec_mode
            .visible_wire_count(initial_required_qubits.max(mode.min_visible_wire_count()));
        let initial_serialized_qubits =
            QubitCount::try_new(initial_required_qubits.max(MIN_QUBITS))
                .expect("initial serialized qubit count is at least one");
        let initial_json = crate::url_circuit::circuit_to_json_with_params(
            &initial_gates,
            &circuit_blocks,
            &circuit_params,
            &circuit_title,
            initial_serialized_qubits,
        );
        if mode.uses_browser_state() {
            crate::url_circuit::write_circuit_to_url(&initial_json);
            crate::url_circuit::write_exec_mode_to_url(exec_mode);
            embed::write_document_title(&circuit_title);
        }
        let mut app = Self {
            mode,
            on_restart,
            palette,
            theme: theme.kind,
            circuit_revision: CircuitRevision::starting_at(initial_json),
            library,
            picker: PickerState::default(),
            picker_hover_suppressed_at: None,
            picker_drag_suppressed_until_release: false,
            picker_submenu_toggle_suppressed_until_release: false,
            picker_drag_animation_epoch: 0,
            toolbar_more: Default::default(),
            toolbar_more_overlay_rect: None,
            picker_overlay_rect: None,
            gate_ids,
            placed_gates: initial_gates,
            circuit_blocks,
            circuit_params,
            hovered_param: None,
            param_popover: None,
            param_scrub: None,
            param_step_denom: 8,
            hovered_flag_gate: None,
            flag_editor: None,
            circuit_title,
            circuit_scroll_time: 0.0,
            circuit_scroll_time_target: None,
            horizontal_scrollbar_drag: None,
            horizontal_scroll_ui_rects: Vec::new(),
            horizontal_scroll_debug_geometry: None,
            circuit_scroll_y: 0.0,
            circuit_scroll_y_target: None,
            circuit_viewport_rect: None,
            jump_highlight: None,
            long_range_badge_rects: Vec::new(),
            orientation: CircuitOrientation::Horizontal,
            palette_page: 0,
            palette_category: crate::layout::PaletteCategory::default(),
            hovered_palette_category: None,
            circuit_pan: None,
            dragging: None,
            dragging_live_snap: None,
            dragging_live_display_snap: false,
            dragging_live_gpu_plan_touched: false,
            drag_state_count: None,
            state_panel: StatePanelState::default(),
            hovered_span_resize_handle: None,
            span_resize_drag: None,
            hovered_step: None,
            angle_affordance: None,
            angle_editor: None,
            hovered_circuit_block: None,
            circuit_block_drag: None,
            circuit_block_editor: None,
            breakpoint_step: Some(CircuitColumnIndex::ZERO),
            hovered_gate_id: None,
            hovered_probability_outcome: None,
            hovered_amplitude_outcome: None,
            hovered_density_cell: None,
            hovered_palette_index: None,
            qubit_count: initial_qubit_count,
            exec_mode,
            exec_mode_keyboard_focus: false,
            external_gpu: external_gpu::ExternalGpuSession::default(),
            gpu_plan: GpuPlanState::default(),
            measurement_seed: {
                #[cfg(target_arch = "wasm32")]
                {
                    if matches!(mode, AppMode::Embed { .. }) {
                        RunnerMeasurementSeed::new((js_sys::Math::random() * 4294967296.0) as u32)
                    } else {
                        RunnerMeasurementSeed::new(0)
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    RunnerMeasurementSeed::new(0)
                }
            },
            last_content_rect: None,
            drag_cursor_pos: None,
            drag_repaint_deadline: None,
            drag_repaint_pending: false,
            startup_repaint_until: now_seconds() + 0.5,
            pointer_was_down: false,
            fps_hud_visible: false,
            fps_hud_history: VecDeque::with_capacity(120),
            fps_hud_cpu_history: VecDeque::with_capacity(120),
            fps_hud_svp_history: VecDeque::with_capacity(120),
            locale,
            japanese_font_installed: cfg!(not(target_arch = "wasm32")),
        };
        app.breakpoint_step = app.initial_breakpoint_step(app.step_count());
        app.maybe_load_japanese_font(&cc.egui_ctx);
        app
    }

    pub(crate) fn needs_japanese_font(&self) -> bool {
        use crate::japanese_font::text_needs_japanese_fallback;
        // Built-in Japanese/Chinese UI copy (hover popups, comment-block
        // placeholder, restart tooltip) is covered by the embedded UI subsets;
        // only arbitrary user-authored text triggers the full 3.6 MB fallback.
        self.circuit_blocks
            .iter()
            .any(|block| text_needs_japanese_fallback(block.label()))
            || self
                .placed_gates
                .iter()
                .filter_map(|gate| gate.flag.as_ref())
                .any(|flag| text_needs_japanese_fallback(&flag.label_text()))
            || self
                .circuit_block_editor
                .as_ref()
                .is_some_and(|editor| text_needs_japanese_fallback(&editor.draft))
            || self
                .library
                .entries
                .iter()
                .any(|entry| text_needs_japanese_fallback(&entry.name))
            || matches!(
                &self.picker,
                PickerState::Open {
                    renaming: Some(rename),
                    ..
                } if text_needs_japanese_fallback(&rename.draft)
            )
    }

    pub(crate) fn maybe_load_japanese_font(&mut self, ctx: &egui::Context) {
        if !self.japanese_font_installed && self.needs_japanese_font() {
            self.japanese_font_installed = crate::japanese_font::ensure_loaded(ctx, self.locale);
        }
    }

    /// Projection from circuit space to the screen for a circuit content
    /// rect. Horizontal: shifted left by the narrow-canvas gutter and the
    /// time scroll, up by the space a restricted palette saves, and down by
    /// the room circuit blocks take above the wires. Vertical: wire 0 sits
    /// one inset (plus the blocks' room) from the right edge and time
    /// scrolls upward.
    pub(crate) fn circuit_projection(
        &self,
        content_rect: egui::Rect,
        scroll_time: f32,
    ) -> CircuitProjection {
        match self.orientation {
            CircuitOrientation::Horizontal => CircuitProjection::horizontal(
                self.horizontal_circuit_origin(content_rect, scroll_time),
            ),
            CircuitOrientation::Vertical => {
                let gutters = self.circuit_gutters(content_rect);
                CircuitProjection::new(
                    CircuitOrientation::Vertical,
                    egui::pos2(
                        content_rect.max.x
                            - VERTICAL_WIRE0_RIGHT_INSET
                            - self.circuit_block_outset_y()
                            + LINE_Y,
                        content_rect.min.y - gutters.shift_x - scroll_time,
                    ),
                )
            }
        }
    }

    fn horizontal_circuit_origin(&self, content_rect: egui::Rect, scroll_time: f32) -> egui::Pos2 {
        let width = content_rect.width();
        content_rect.min
            - egui::vec2(
                crate::layout::CircuitGutters::for_canvas_width(width).shift_x + scroll_time,
                self.palette.circuit_shift_y(width)
                    - self.circuit_block_outset_y()
                    - self.param_bar_outset_y(),
            )
    }

    /// Extra vertical room reserved above the circuit (below the palette) for
    /// the shared-parameter chip bar. `0` when the circuit has no parameters.
    pub(crate) fn param_bar_outset_y(&self) -> f32 {
        if self.circuit_params.is_empty() {
            0.0
        } else {
            crate::render::param_bar::PARAM_BAR_HEIGHT
        }
    }

    /// Length of the circuit content rect along the time axis.
    pub(crate) fn circuit_time_length(&self, content_rect: egui::Rect) -> f32 {
        match self.orientation {
            CircuitOrientation::Horizontal => content_rect.width(),
            CircuitOrientation::Vertical => content_rect.height(),
        }
    }

    pub(crate) fn circuit_gutters(&self, content_rect: egui::Rect) -> CircuitGutters {
        CircuitGutters::for_orientation(self.orientation, self.circuit_time_length(content_rect))
    }

    pub(crate) fn circuit_layout_metrics(&self, content_rect: egui::Rect) -> LayoutMetrics {
        layout_metrics_with_gutters(
            self.circuit_time_length(content_rect),
            self.circuit_gutters(content_rect),
            self.layout_qubits(),
            self.min_circuit_slots(),
        )
    }

    /// Room circuit blocks take beyond the step-preview bars, above the
    /// first wire and below the last; `0` without blocks.
    pub(crate) fn circuit_block_outset_y(&self) -> f32 {
        if self.circuit_blocks.is_empty() {
            0.0
        } else {
            crate::constants::CIRCUIT_BLOCK_OUTSET_Y
        }
    }

    /// Screen y of the lowest pixel the circuit draws: the last wire's step
    /// bar, or a block's lower label when the circuit has blocks.
    pub(crate) fn circuit_bottom_y(&self, screen_rect: egui::Rect) -> f32 {
        let content_rect = self.last_content_rect.unwrap_or(screen_rect);
        self.horizontal_circuit_origin(content_rect, 0.0).y + self.circuit_bottom_local_y()
    }

    /// `circuit_bottom_y` in circuit space.
    pub(crate) fn circuit_bottom_local_y(&self) -> f32 {
        use crate::constants::LINE_GAP;
        LINE_Y
            + LINE_GAP * (self.layout_qubits() - 1) as f32
            + STEP_OUTSET_Y.max(LINE_GAP * 0.5 + self.circuit_block_outset_y())
    }

    /// Circuit blocks can be added, edited, resized, moved and removed only
    /// in an unlocked circuit whose palette offers the comment block, so
    /// tutorial embeds with a restricted palette keep their blocks read-only.
    pub(crate) fn circuit_block_editing_allowed(&self) -> bool {
        !self.library.active_locked() && self.palette.offers_circuit_block()
    }

    pub(crate) fn colors(&self) -> Colors {
        Colors::for_theme(self.theme)
    }

    fn layout_qubits(&self) -> usize {
        let mut count = self.qubit_count;
        if self.dragging.is_some() && count < self.wire_capacity().get() {
            count += 1;
        }
        count
    }

    /// Wires that drops and span resizes may occupy. An embed's
    /// `maxWireCount` stops new wires but keeps those the circuit uses.
    pub(crate) fn wire_capacity(&self) -> QubitCapacity {
        let capacity = self.exec_mode.qubit_capacity();
        match self.mode.max_wire_count() {
            Some(max) => capacity.limited_to(max.max(self.qubit_count)),
            None => capacity,
        }
    }

    pub(crate) fn local_state_vector_active(&self) -> bool {
        self.exec_mode == ExecMode::Local
            && QubitCapacity::local().contains(self.required_qubit_count())
    }

    pub(crate) fn state_panel_visible(&self) -> bool {
        self.mode.shows_state_panel() && self.local_state_vector_active()
    }

    /// The vertical layout's palette carousel is shown, like the palette
    /// panel, unless the circuit is locked or the palette is empty.
    pub(crate) fn palette_carousel_visible(&self) -> bool {
        !self.library.active_locked() && !self.palette.is_hidden()
    }

    pub(crate) fn external_gpu_display_placeholders_active(&self) -> bool {
        self.exec_mode == ExecMode::Gpu
    }

    pub(crate) fn external_gpu_display_resources_needed(&self) -> bool {
        self.exec_mode == ExecMode::Gpu
            && self.placed_gates.iter().any(|gate| {
                matches!(
                    gate.kind,
                    GateKind::AmplitudeDisplay
                        | GateKind::BlochDisplay
                        | GateKind::SampleDisplay
                        | GateKind::ProbabilityDisplay
                        | GateKind::DensityMatrixDisplay
                )
            })
    }

    pub(crate) fn local_exec_mode_available(&self) -> bool {
        QubitCapacity::local().contains(self.required_qubit_count())
    }
}
