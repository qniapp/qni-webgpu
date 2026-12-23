use std::num::NonZeroU32;

use eframe::egui;

use crate::app::{ExecMode, QniApp};
use crate::colors::{flexoki, with_alpha, Colors};
use crate::constants::{GATE_SIZE, LINE_LEFT_OFFSET, LINE_Y, TOOLBAR_HEIGHT};
use crate::gates::{AngleExpr, ParametricAngle};

/// Vertical room reserved above the circuit when at least one shared parameter
/// is active.
pub(crate) const PARAM_BAR_HEIGHT: f32 = 42.0;
const CHIP_HEIGHT: f32 = 24.0;
const CHIP_MIN_WIDTH: f32 = 96.0;
const CHIP_GAP: f32 = 8.0;
const SCRUB_DRAG_THRESHOLD: f32 = 4.0;
const SCRUB_PIXELS_PER_STEP: f32 = 14.0;
const MAX_POPOVER_DENOM: u32 = 64;

#[derive(Clone, Debug)]
pub(crate) struct ParamPopoverState {
    pub(crate) name: String,
    pub(crate) num_draft: String,
    pub(crate) den_draft: String,
    pub(crate) num: i32,
    pub(crate) denom: u32,
    pub(crate) anchor_rect: egui::Rect,
    pub(crate) just_opened: bool,
    pub(crate) slider_dragging: bool,
    pub(crate) drag_display: Option<String>,
    pub(crate) overlay_rect: Option<egui::Rect>,
}

#[derive(Clone, Debug)]
pub(crate) struct ParamScrubState {
    pub(crate) name: String,
    pub(crate) start_x: f32,
    pub(crate) start_steps_64: i32,
    pub(crate) last_applied: ParametricAngle,
    pub(crate) drag_display: Option<String>,
    pub(crate) moved: bool,
}

/// Distinct Flexoki accent colors for shared parameters (cycled by insertion
/// index so `γ` and `β` stay visually distinct).
pub(crate) fn param_accent_color(index: usize) -> egui::Color32 {
    crate::colors::param_accent_color(index)
}

fn format_unreduced_pi(steps: i32, denom: u32) -> String {
    match (steps, denom) {
        (0, _) => "0".to_owned(),
        (1, 1) => "π".to_owned(),
        (-1, 1) => "-π".to_owned(),
        (n, 1) => format!("{n}π"),
        (1, d) => format!("π/{d}"),
        (-1, d) => format!("-π/{d}"),
        (n, d) => format!("{n}π/{d}"),
    }
}

fn initial_num_den(angle: ParametricAngle, default_denom: u32) -> (i32, u32) {
    let num = angle.numerator();
    let den = angle.denominator();
    if num == 0 {
        (0, default_denom.clamp(2, MAX_POPOVER_DENOM))
    } else {
        (num, den.clamp(1, MAX_POPOVER_DENOM))
    }
}

fn parse_signed_int(s: &str) -> Option<i32> {
    let trimmed = s.trim().replace('−', "-");
    trimmed.parse::<i32>().ok()
}

fn parse_positive_u32(s: &str) -> Option<u32> {
    let v = s.trim().parse::<u32>().ok()?;
    (v >= 1).then_some(v)
}

/// Normalize `(num, new_den)` when the user commits a denominator change.
/// - Clamps `new_den` into `1..=MAX_POPOVER_DENOM`.
/// - Preserves `num` when it stays within `[0, new_den]` (or `[-new_den, new_den]`),
///   so `3π/4` → `3π/7` or `3π/8` works directly.
/// - If `num` exceeds `new_den` after shrinking the denominator (e.g. `13π/32` → den `7`,
///   or `13π/32` → den `4`), rescales `num` to the nearest angle `round(num * new_den / old_den)`
///   so the angle never jumps wildly past π or 2π.
fn normalize_on_denom_commit(num: i32, old_den: u32, raw_new_den: u32) -> (i32, u32) {
    let new_den = raw_new_den.clamp(1, MAX_POPOVER_DENOM);
    let max_period = (new_den * 2) as i32;
    let adjusted_num = if num == 0 {
        0
    } else if new_den < old_den && num.unsigned_abs() > new_den {
        let scaled =
            (f64::from(num) * f64::from(new_den) / f64::from(old_den.max(1))).round() as i32;
        if scaled == 0 {
            num.signum()
        } else {
            scaled
        }
    } else if num.unsigned_abs() > max_period as u32 {
        num.rem_euclid(max_period)
    } else {
        num
    };
    (adjusted_num, new_den)
}

/// Normalize a committed numerator into `[-2*den, 2*den]` (wrapping large values modulo `2*den`).
fn normalize_on_num_commit(raw_num: i32, denom: u32) -> i32 {
    let period = (denom.clamp(1, MAX_POPOVER_DENOM) * 2) as i32;
    if raw_num.unsigned_abs() > period as u32 {
        raw_num.rem_euclid(period)
    } else {
        raw_num
    }
}

fn draw_mini_phase_dial(
    ui: &mut egui::Ui,
    angle: ParametricAngle,
    accent: egui::Color32,
    colors: &Colors,
) {
    let size = egui::vec2(24.0, 24.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let r = 10.5_f32;
    painter.circle_filled(center, r, flexoki::BG_2);

    // Match amplitude_render.wgsl / tooltip needle orientation:
    // 0° points straight up, positive phase rotates counter-clockwise.
    let tau = std::f32::consts::TAU;
    let phase = angle.radians_f32().rem_euclid(tau);
    if phase > 1e-4 {
        let steps = ((phase / tau) * 36.0).ceil().clamp(2.0, 36.0) as usize;
        let fill = with_alpha(accent, 42);
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(center, fill);
        for i in 0..=steps {
            let a = phase * (i as f32 / steps as f32);
            let p = egui::pos2(
                center.x - a.sin() * (r - 0.5),
                center.y - a.cos() * (r - 0.5),
            );
            mesh.colored_vertex(p, fill);
            if i > 0 {
                mesh.add_triangle(0, i as u32, (i + 1) as u32);
            }
        }
        painter.add(egui::Shape::mesh(mesh));
    }

    // Subtle circle outline + 0° reference tick at top (12 o'clock)
    painter.circle_stroke(center, r, egui::Stroke::new(1.1, flexoki::UI_2));
    painter.line_segment(
        [
            egui::pos2(center.x, center.y - r),
            egui::pos2(center.x, center.y - r + 2.5),
        ],
        egui::Stroke::new(1.1, flexoki::TX_3),
    );

    let tip = egui::pos2(
        center.x - phase.sin() * (r - 1.2),
        center.y - phase.cos() * (r - 1.2),
    );
    painter.line_segment([center, tip], egui::Stroke::new(1.8, accent));
    painter.circle_filled(center, 1.6, colors.state_needle);
}

impl QniApp {
    pub(crate) fn prune_unused_circuit_params(&mut self) {
        self.circuit_params.retain_used(
            self.placed_gates
                .iter()
                .filter_map(|gate| gate.angle.as_ref().and_then(AngleExpr::param_name)),
        );
        if let Some(pop) = &self.param_popover {
            if self.circuit_params.get(&pop.name).is_none() {
                self.param_popover = None;
            }
        }
        if let Some(scrub) = &self.param_scrub {
            if self.circuit_params.get(&scrub.name).is_none() {
                self.param_scrub = None;
            }
        }
    }

    pub(crate) fn param_color(&self, name: &str) -> egui::Color32 {
        let idx = self.circuit_params.index_of(name).unwrap_or(0);
        param_accent_color(idx)
    }

    pub(crate) fn param_bar_rect(&self, content_rect: egui::Rect) -> Option<egui::Rect> {
        if self.circuit_params.is_empty() {
            return None;
        }
        let left = content_rect.min.x + LINE_LEFT_OFFSET.max(12.0);
        let right = (content_rect.max.x - 12.0).max(left + 80.0);
        let top = if self.orientation.is_vertical() {
            content_rect.min.y + 6.0
        } else {
            let origin_y = self
                .circuit_projection(content_rect, 0.0)
                .to_screen(egui::Pos2::ZERO)
                .y;
            let circuit_top =
                origin_y + LINE_Y - GATE_SIZE * 0.5 - self.circuit_block_outset_y() - 16.0;
            (circuit_top - CHIP_HEIGHT).max(content_rect.min.y + TOOLBAR_HEIGHT * 0.15 + 4.0)
        };
        Some(egui::Rect::from_min_max(
            egui::pos2(left, top),
            egui::pos2(right, top + CHIP_HEIGHT),
        ))
    }

    pub(crate) fn param_ui_contains(&self, content_rect: egui::Rect, pos: egui::Pos2) -> bool {
        if self.param_scrub.is_some() {
            return true;
        }
        if self
            .param_bar_rect(content_rect)
            .is_some_and(|r| r.expand(4.0).contains(pos))
        {
            return true;
        }
        if self
            .param_popover
            .as_ref()
            .and_then(|pop| pop.overlay_rect)
            .is_some_and(|r| r.contains(pos))
        {
            return true;
        }
        false
    }

    pub(crate) fn show_param_bar(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        content_rect: egui::Rect,
        screen_rect: egui::Rect,
        colors: &Colors,
    ) {
        let Some(bar_rect) = self.param_bar_rect(content_rect) else {
            self.hovered_param = None;
            self.param_popover = None;
            self.param_scrub = None;
            return;
        };

        let locked = self.library.active_locked();
        let params_snapshot: Vec<(String, ParametricAngle)> = self
            .circuit_params
            .iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect();

        let mut hovered_chip: Option<String> = None;
        let mut cursor_x = bar_rect.min.x;
        let font_bold = egui::FontId::proportional(12.5);
        let font_mono = egui::FontId::monospace(12.0);
        let painter = ui.painter();

        for (idx, (name, value)) in params_snapshot.iter().enumerate() {
            let accent = param_accent_color(idx);
            let drag_override = self
                .param_scrub
                .as_ref()
                .filter(|s| s.name == *name && s.moved)
                .and_then(|s| s.drag_display.as_deref())
                .or_else(|| {
                    self.param_popover
                        .as_ref()
                        .filter(|p| p.name == *name && p.slider_dragging)
                        .and_then(|p| p.drag_display.as_deref())
                });
            let value_text = drag_override
                .map(str::to_owned)
                .unwrap_or_else(|| value.label());
            let name_galley = painter.layout_no_wrap(name.clone(), font_bold.clone(), accent);
            let eq_galley = painter.layout_no_wrap(
                format!(" = {value_text}"),
                font_mono.clone(),
                colors.text_strong,
            );
            let chip_w = (10.0 + 7.0 + 6.0 + name_galley.size().x + eq_galley.size().x + 12.0)
                .max(CHIP_MIN_WIDTH);
            let chip_rect = egui::Rect::from_min_size(
                egui::pos2(cursor_x, bar_rect.min.y),
                egui::vec2(chip_w, CHIP_HEIGHT),
            );
            cursor_x += chip_w + CHIP_GAP;

            let id = ui.id().with(("param-chip", name));
            let sense = if locked {
                egui::Sense::hover()
            } else {
                egui::Sense::click_and_drag()
            };
            let response = ui.interact(chip_rect, id, sense);

            let is_open = self
                .param_popover
                .as_ref()
                .is_some_and(|pop| pop.name == *name);
            let is_scrubbing = self
                .param_scrub
                .as_ref()
                .is_some_and(|scrub| scrub.name == *name);
            let is_highlighted = response.hovered()
                || is_open
                || is_scrubbing
                || self.hovered_param.as_deref() == Some(name.as_str());

            if response.hovered() || is_scrubbing {
                hovered_chip = Some(name.clone());
                if !locked {
                    ctx.set_cursor_icon(if is_scrubbing {
                        egui::CursorIcon::ResizeHorizontal
                    } else {
                        egui::CursorIcon::PointingHand
                    });
                }
            }

            let fill = if is_open || is_scrubbing {
                with_alpha(accent, 34)
            } else if is_highlighted {
                with_alpha(accent, 22)
            } else {
                colors.surface
            };
            let stroke_color = if is_highlighted {
                accent
            } else {
                with_alpha(accent, 110)
            };
            let stroke_width = if is_open || is_scrubbing { 1.6 } else { 1.1 };

            painter.rect(
                chip_rect,
                egui::CornerRadius::same(12),
                fill,
                egui::Stroke::new(stroke_width, stroke_color),
                egui::StrokeKind::Inside,
            );

            // Colored dot
            let dot_center = egui::pos2(chip_rect.min.x + 11.0, chip_rect.center().y);
            painter.circle_filled(dot_center, 3.5, accent);

            // Name + " = value"
            let name_pos = egui::pos2(
                chip_rect.min.x + 19.0,
                chip_rect.center().y - name_galley.size().y * 0.5,
            );
            let eq_pos = egui::pos2(
                name_pos.x + name_galley.size().x,
                chip_rect.center().y - eq_galley.size().y * 0.5,
            );
            painter.galley(name_pos, name_galley, accent);
            painter.galley(eq_pos, eq_galley, colors.text_strong);

            if locked {
                continue;
            }

            // Desktop horizontal scrub vs. click-to-open popover
            if response.drag_started() {
                if let Some(pos) = response.interact_pointer_pos() {
                    self.param_scrub = Some(ParamScrubState {
                        name: name.clone(),
                        start_x: pos.x,
                        start_steps_64: value.to_pi_steps(64, false),
                        last_applied: *value,
                        drag_display: None,
                        moved: false,
                    });
                }
            }
            if response.dragged() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let mut started_move = false;
                    let mut pending_angle: Option<ParametricAngle> = None;
                    let base_denom = self.param_step_denom.clamp(2, 32);
                    if let Some(scrub) = self.param_scrub.as_mut() {
                        if scrub.name == *name {
                            let dx = pos.x - scrub.start_x;
                            if scrub.moved || dx.abs() > SCRUB_DRAG_THRESHOLD {
                                if !scrub.moved {
                                    scrub.moved = true;
                                    started_move = true;
                                }
                                let fine = ctx.input(|i| i.modifiers.shift);
                                let step_denom = if fine { 64_u32 } else { base_denom };
                                let delta_steps = (dx / SCRUB_PIXELS_PER_STEP).round() as i32;
                                let base_steps = (f64::from(scrub.start_steps_64)
                                    * f64::from(step_denom)
                                    / 64.0)
                                    .round()
                                    as i32;
                                let target_steps = base_steps + delta_steps;
                                let new_angle =
                                    ParametricAngle::from_pi_steps(target_steps, step_denom);
                                scrub.drag_display =
                                    Some(format_unreduced_pi(target_steps, step_denom));
                                if new_angle != scrub.last_applied {
                                    scrub.last_applied = new_angle;
                                    pending_angle = Some(new_angle);
                                }
                            }
                        }
                    }
                    if started_move {
                        self.param_popover = None;
                        self.begin_circuit_commit();
                    }
                    if let Some(new_angle) = pending_angle {
                        self.apply_live_param_value(name, new_angle, ctx);
                    }
                }
            }
            if response.drag_stopped() {
                if let Some(scrub) = self.param_scrub.take() {
                    if scrub.moved {
                        self.commit_current_circuit(ctx);
                    }
                }
            }
            if response.clicked() {
                let was_open = self
                    .param_popover
                    .as_ref()
                    .is_some_and(|pop| pop.name == *name);
                if was_open {
                    self.param_popover = None;
                } else {
                    self.angle_editor = None;
                    let (num, denom) = initial_num_den(*value, self.param_step_denom);
                    self.param_popover = Some(ParamPopoverState {
                        name: name.clone(),
                        num_draft: num.to_string(),
                        den_draft: denom.to_string(),
                        num,
                        denom,
                        anchor_rect: chip_rect,
                        just_opened: true,
                        slider_dragging: false,
                        drag_display: None,
                        overlay_rect: None,
                    });
                }
            }
        }

        // Update hovered_param (preserving gate-label hover if no chip is hovered)
        if hovered_chip.is_some() {
            self.hovered_param = hovered_chip;
        } else if self.angle_editor.is_none() {
            let pointer_over_param_gate = self
                .hovered_gate_id
                .and_then(|id| self.placed_gates.iter().find(|g| g.id == id))
                .and_then(|g| g.angle.as_ref())
                .and_then(AngleExpr::param_name)
                .map(str::to_owned);
            self.hovered_param = pointer_over_param_gate;
        }

        self.show_param_popover(ctx, screen_rect, colors);
    }

    fn apply_live_param_value(
        &mut self,
        name: &str,
        new_angle: ParametricAngle,
        ctx: &egui::Context,
    ) {
        self.circuit_params.set(name.to_owned(), new_angle);
        match self.exec_mode {
            ExecMode::Local => {
                self.gpu_plan.mark_live_drag_dirty();
            }
            ExecMode::Gpu => {
                self.external_gpu.invalidate();
            }
        }
        ctx.request_repaint();
    }

    fn show_param_popover(
        &mut self,
        ctx: &egui::Context,
        screen_rect: egui::Rect,
        colors: &Colors,
    ) {
        let Some(mut pop) = self.param_popover.take() else {
            return;
        };
        let Some(current_val) = self.circuit_params.get(&pop.name) else {
            return;
        };
        let accent = self.param_color(&pop.name);
        let pop_w = 244.0_f32;
        let inner_pad_x = 12.0_f32;
        let inner_w = pop_w - inner_pad_x * 2.0;
        let anchor_x = pop.anchor_rect.min.x.clamp(
            screen_rect.min.x + 8.0,
            (screen_rect.max.x - pop_w - 8.0).max(8.0),
        );
        let anchor_y = (pop.anchor_rect.max.y + 6.0).min(screen_rect.max.y - 104.0);

        let mut close_popover = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let mut commit_now = false;
        let mut live_update: Option<ParametricAngle> = None;

        let area_resp = egui::Area::new(egui::Id::new("param-editor-popover"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(anchor_x, anchor_y))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(flexoki::BG)
                    .stroke(egui::Stroke::new(1.0, flexoki::UI_2))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(inner_pad_x as i8, 10))
                    .show(ui, |ui| {
                        ui.set_width(inner_w);

                        // Row 1: name + 24px phase dial + "=" + [ num ] π / [ den ]
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            ui.visuals_mut().widgets.inactive.bg_stroke =
                                egui::Stroke::new(1.0, flexoki::UI_2);
                            ui.visuals_mut().widgets.hovered.bg_stroke =
                                egui::Stroke::new(1.0, flexoki::TX_3);
                            ui.label(
                                egui::RichText::new(&pop.name)
                                    .strong()
                                    .color(accent)
                                    .size(13.5),
                            );
                            draw_mini_phase_dial(ui, current_val, accent, colors);
                            ui.label(egui::RichText::new("=").color(flexoki::TX_2).size(12.5));

                            let num_te = ui.add(
                                egui::TextEdit::singleline(&mut pop.num_draft)
                                    .font(egui::FontId::monospace(12.5))
                                    .desired_width(44.0)
                                    .horizontal_align(egui::Align::Center),
                            );
                            if pop.just_opened {
                                num_te.request_focus();
                            }

                            ui.label(
                                egui::RichText::new("π /")
                                    .font(egui::FontId::monospace(12.5))
                                    .color(flexoki::TX_2),
                            );

                            let den_te = ui.add(
                                egui::TextEdit::singleline(&mut pop.den_draft)
                                    .font(egui::FontId::monospace(12.5))
                                    .desired_width(44.0)
                                    .horizontal_align(egui::Align::Center),
                            );

                            // Up/Down arrow stepping inside numerator or denominator box
                            let arrow_delta = if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                                1
                            } else if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                                -1
                            } else {
                                0
                            };
                            if arrow_delta != 0 && num_te.has_focus() {
                                pop.num = normalize_on_num_commit(pop.num + arrow_delta, pop.denom);
                                pop.num_draft = pop.num.to_string();
                                if let Some(d) = NonZeroU32::new(pop.denom) {
                                    live_update =
                                        Some(ParametricAngle::from_pi_fraction(pop.num, d));
                                    commit_now = true;
                                }
                            } else if arrow_delta != 0 && den_te.has_focus() {
                                let next_d = (pop.denom as i32 + arrow_delta)
                                    .clamp(1, MAX_POPOVER_DENOM as i32)
                                    as u32;
                                if next_d != pop.denom {
                                    let (adj_n, adj_d) =
                                        normalize_on_denom_commit(pop.num, pop.denom, next_d);
                                    pop.num = adj_n;
                                    pop.denom = adj_d;
                                    pop.num_draft = adj_n.to_string();
                                    pop.den_draft = adj_d.to_string();
                                    if let Some(d) = NonZeroU32::new(adj_d) {
                                        live_update =
                                            Some(ParametricAngle::from_pi_fraction(adj_n, d));
                                        commit_now = true;
                                    }
                                }
                            }

                            // Live preview while typing: avoid flashing wild angles mid-keystroke
                            // (e.g. typing "1" on the way to "16" when num = 13).
                            if num_te.changed() {
                                if let Some(n) = parse_signed_int(&pop.num_draft) {
                                    if n.unsigned_abs() <= pop.denom * 2 {
                                        pop.num = n;
                                        if let Some(d) = NonZeroU32::new(pop.denom) {
                                            live_update =
                                                Some(ParametricAngle::from_pi_fraction(n, d));
                                        }
                                    }
                                }
                            }
                            if den_te.changed() {
                                if let Some(d_raw) = parse_positive_u32(&pop.den_draft) {
                                    if d_raw <= MAX_POPOVER_DENOM && pop.num.unsigned_abs() <= d_raw
                                    {
                                        pop.denom = d_raw;
                                        if let Some(d) = NonZeroU32::new(d_raw) {
                                            live_update =
                                                Some(ParametricAngle::from_pi_fraction(pop.num, d));
                                        }
                                    }
                                }
                            }

                            // Commit & normalize on Enter or focus loss
                            if num_te.lost_focus() {
                                let committed_n = parse_signed_int(&pop.num_draft)
                                    .map(|n| normalize_on_num_commit(n, pop.denom))
                                    .unwrap_or(pop.num);
                                pop.num = committed_n;
                                pop.num_draft = committed_n.to_string();
                                if let Some(d) = NonZeroU32::new(pop.denom) {
                                    live_update =
                                        Some(ParametricAngle::from_pi_fraction(committed_n, d));
                                    commit_now = true;
                                }
                            }
                            if den_te.lost_focus() {
                                if let Some(d_raw) = parse_positive_u32(&pop.den_draft) {
                                    let (adj_n, adj_d) =
                                        normalize_on_denom_commit(pop.num, pop.denom, d_raw);
                                    pop.num = adj_n;
                                    pop.denom = adj_d;
                                    pop.num_draft = adj_n.to_string();
                                    pop.den_draft = adj_d.to_string();
                                    if let Some(d) = NonZeroU32::new(adj_d) {
                                        live_update =
                                            Some(ParametricAngle::from_pi_fraction(adj_n, d));
                                        commit_now = true;
                                    }
                                } else {
                                    // Invalid/empty denominator -> restore previous valid value
                                    pop.den_draft = pop.denom.to_string();
                                }
                            }
                        });

                        ui.add_space(8.0);

                        // Row 2: Full-width Flexoki slider (0..2π in π/denom steps)
                        let denom = pop.denom.clamp(1, MAX_POPOVER_DENOM);
                        let max_step = (denom * 2) as i32;
                        let mut step = if pop.num == max_step {
                            max_step
                        } else {
                            pop.num.rem_euclid(max_step)
                        };
                        let prev_step = step;

                        let slider_resp = ui
                            .scope(|ui| {
                                ui.spacing_mut().slider_width = inner_w;
                                let visuals = ui.visuals_mut();
                                visuals.widgets.inactive.bg_fill = flexoki::BG_2;
                                visuals.widgets.hovered.bg_fill = flexoki::UI;
                                visuals.widgets.active.bg_fill = flexoki::UI;
                                visuals.selection.bg_fill = accent;
                                visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.5, accent);
                                visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.8, accent);
                                visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0, accent);
                                visuals.widgets.inactive.weak_bg_fill = flexoki::BG;
                                visuals.widgets.hovered.weak_bg_fill = flexoki::BG;
                                visuals.widgets.active.weak_bg_fill = flexoki::BG;
                                ui.add(
                                    egui::Slider::new(&mut step, 0..=max_step)
                                        .show_value(false)
                                        .trailing_fill(true)
                                        .handle_shape(egui::style::HandleShape::Circle),
                                )
                            })
                            .inner;

                        if slider_resp.drag_started() {
                            pop.slider_dragging = true;
                            pop.drag_display = Some(format_unreduced_pi(step, denom));
                            self.begin_circuit_commit();
                        }
                        if step != prev_step {
                            pop.num = step;
                            pop.num_draft = step.to_string();
                            let new_angle = ParametricAngle::from_pi_steps(step, denom);
                            if pop.slider_dragging {
                                pop.drag_display = Some(format_unreduced_pi(step, denom));
                            }
                            live_update = Some(new_angle);
                            if !pop.slider_dragging {
                                commit_now = true;
                            }
                        }
                        if slider_resp.drag_stopped() && pop.slider_dragging {
                            pop.slider_dragging = false;
                            pop.drag_display = None;
                            commit_now = true;
                        }

                        // Custom tick strip aligned with slider travel range
                        let slider_rect = slider_resp.rect;
                        let handle_r = 7.0_f32;
                        let track_left = slider_rect.min.x + handle_r;
                        let track_right = slider_rect.max.x - handle_r;
                        let track_w = (track_right - track_left).max(1.0);

                        let (tick_rect, _) =
                            ui.allocate_exact_size(egui::vec2(inner_w, 7.0), egui::Sense::hover());
                        let painter = ui.painter();
                        // Minor ticks for every 1/denom step (when denom <= 24 so ticks stay crisp)
                        if denom <= 24 {
                            for s in 0..=max_step {
                                let t = s as f32 / max_step as f32;
                                let x = track_left + t * track_w;
                                painter.line_segment(
                                    [
                                        egui::pos2(x, tick_rect.min.y),
                                        egui::pos2(x, tick_rect.min.y + 3.0),
                                    ],
                                    egui::Stroke::new(1.0, flexoki::UI_2),
                                );
                            }
                        }
                        // Major ticks at 0, π/2, π, 3π/2, 2π
                        for q in 0..=4 {
                            let t = q as f32 * 0.25;
                            let x = track_left + t * track_w;
                            painter.line_segment(
                                [
                                    egui::pos2(x, tick_rect.min.y),
                                    egui::pos2(x, tick_rect.min.y + 6.0),
                                ],
                                egui::Stroke::new(1.0, flexoki::TX_3),
                            );
                        }

                        // Clickable major tick labels: 0, π/2, π, 3π/2, 2π
                        let (label_rect, _) =
                            ui.allocate_exact_size(egui::vec2(inner_w, 15.0), egui::Sense::hover());
                        let tick_font = egui::FontId::monospace(10.5);
                        const MAJOR_TICKS: [(&str, i32, f32); 5] = [
                            ("0", 0, 0.0),
                            ("π/2", 1, 0.25),
                            ("π", 2, 0.5),
                            ("3π/2", 3, 0.75),
                            ("2π", 4, 1.0),
                        ];
                        for (idx, &(text, quarter_turns, t)) in MAJOR_TICKS.iter().enumerate() {
                            let target_angle = ParametricAngle::from_pi_steps(quarter_turns, 2);
                            let is_active = current_val == target_angle;
                            let x = track_left + t * track_w;
                            let hit_w = 34.0_f32;
                            let hit_min_x = if idx == 0 {
                                label_rect.min.x
                            } else if idx == MAJOR_TICKS.len() - 1 {
                                label_rect.max.x - hit_w
                            } else {
                                (x - hit_w * 0.5).clamp(label_rect.min.x, label_rect.max.x - hit_w)
                            };
                            let hit_rect = egui::Rect::from_min_size(
                                egui::pos2(hit_min_x, label_rect.min.y - 2.0),
                                egui::vec2(hit_w, 17.0),
                            );
                            let resp = ui.interact(
                                hit_rect,
                                ui.id().with(("param-tick", idx)),
                                egui::Sense::click(),
                            );
                            if resp.hovered() {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            let color = if resp.hovered() || is_active {
                                accent
                            } else {
                                flexoki::TX_2
                            };
                            let align = if idx == 0 {
                                egui::Align2::LEFT_CENTER
                            } else if idx == MAJOR_TICKS.len() - 1 {
                                egui::Align2::RIGHT_CENTER
                            } else {
                                egui::Align2::CENTER_CENTER
                            };
                            let anchor = egui::pos2(
                                if idx == 0 {
                                    label_rect.min.x
                                } else if idx == MAJOR_TICKS.len() - 1 {
                                    label_rect.max.x
                                } else {
                                    x
                                },
                                label_rect.center().y,
                            );
                            ui.painter()
                                .text(anchor, align, text, tick_font.clone(), color);
                            if resp.clicked() {
                                if denom % 2 == 0 {
                                    pop.num = quarter_turns * (denom / 2) as i32;
                                } else {
                                    let (n, d) = initial_num_den(target_angle, denom);
                                    pop.num = n;
                                    pop.denom = d;
                                    pop.den_draft = d.to_string();
                                }
                                pop.num_draft = pop.num.to_string();
                                pop.drag_display = None;
                                live_update = Some(target_angle);
                                commit_now = true;
                            }
                        }
                    });
            });

        self.param_step_denom = pop.denom.clamp(2, 32);
        let pop_rect = area_resp.response.rect;
        pop.overlay_rect = Some(pop_rect);

        if let Some(new_angle) = live_update {
            self.apply_live_param_value(&pop.name, new_angle, ctx);
        }
        if commit_now {
            self.commit_current_circuit(ctx);
        }

        // Close on click outside (after the opening frame)
        if !pop.just_opened && !pop.slider_dragging {
            let clicked_outside = ctx.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !pop_rect.contains(p) && !pop.anchor_rect.contains(p))
            });
            if clicked_outside {
                let raw_n = parse_signed_int(&pop.num_draft).unwrap_or(pop.num);
                let (adj_n, adj_d) = match parse_positive_u32(&pop.den_draft) {
                    Some(d_raw) => normalize_on_denom_commit(raw_n, pop.denom, d_raw),
                    None => (normalize_on_num_commit(raw_n, pop.denom), pop.denom),
                };
                if let Some(d) = NonZeroU32::new(adj_d) {
                    let parsed = ParametricAngle::from_pi_fraction(adj_n, d);
                    if Some(parsed) != self.circuit_params.get(&pop.name) {
                        self.apply_live_param_value(&pop.name, parsed, ctx);
                        self.commit_current_circuit(ctx);
                    }
                }
                close_popover = true;
            }
        }
        pop.just_opened = false;

        if !close_popover {
            self.param_popover = Some(pop);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrinking_denom_rescales_oversized_numerator_to_nearest_angle() {
        // 13π/32 -> den 7: 13 * 7 / 32 = 2.84375 -> 3π/7
        assert_eq!(normalize_on_denom_commit(13, 32, 7), (3, 7));
        // 13π/32 -> den 4: 13 * 4 / 32 = 1.625 -> 2π/4
        assert_eq!(normalize_on_denom_commit(13, 32, 4), (2, 4));
        // 1π/32 -> den 4: stays at least 1π/4 (not collapsed to 0)
        assert_eq!(normalize_on_denom_commit(1, 32, 4), (1, 4));
    }

    #[test]
    fn denom_edit_keeps_numerator_when_in_range() {
        assert_eq!(normalize_on_denom_commit(3, 4, 7), (3, 7));
        assert_eq!(normalize_on_denom_commit(3, 4, 8), (3, 8));
        assert_eq!(normalize_on_denom_commit(0, 8, 5), (0, 5));
    }

    #[test]
    fn oversized_denom_and_num_are_clamped_cleanly() {
        assert_eq!(
            normalize_on_denom_commit(3, 8, 9999),
            (3, MAX_POPOVER_DENOM)
        );
        assert_eq!(normalize_on_num_commit(999, 4), 7); // 999 mod 8 = 7
        assert_eq!(normalize_on_num_commit(-9, 4), 7); // -9 rem_euclid 8 = 7
    }
}
