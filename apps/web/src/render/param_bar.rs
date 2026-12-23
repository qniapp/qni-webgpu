use eframe::egui;

use crate::app::{ExecMode, QniApp};
use crate::colors::{with_alpha, Colors};
use crate::constants::{GATE_SIZE, LINE_LEFT_OFFSET, LINE_Y, TOOLBAR_HEIGHT};
use crate::gates::{AngleExpr, ParametricAngle};

/// Vertical room reserved above the circuit when at least one shared parameter
/// is active.
pub(crate) const PARAM_BAR_HEIGHT: f32 = 42.0;
const CHIP_HEIGHT: f32 = 24.0;
const CHIP_GAP: f32 = 8.0;
const SCRUB_DRAG_THRESHOLD: f32 = 4.0;
const SCRUB_PIXELS_PER_STEP: f32 = 12.0;

#[derive(Clone, Debug)]
pub(crate) struct ParamPopoverState {
    pub(crate) name: String,
    pub(crate) draft: String,
    pub(crate) anchor_rect: egui::Rect,
    pub(crate) just_opened: bool,
    pub(crate) slider_dragging: bool,
    pub(crate) overlay_rect: Option<egui::Rect>,
}

#[derive(Clone, Debug)]
pub(crate) struct ParamScrubState {
    pub(crate) name: String,
    pub(crate) start_x: f32,
    pub(crate) start_steps_64: i32,
    pub(crate) last_applied: ParametricAngle,
    pub(crate) moved: bool,
}

/// Distinct Flexoki accent colors for shared parameters (cycled by insertion
/// index so `γ` and `β` stay visually distinct).
pub(crate) fn param_accent_color(index: usize) -> egui::Color32 {
    crate::colors::param_accent_color(index)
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
            let value_text = value.label();
            let name_galley = painter.layout_no_wrap(name.clone(), font_bold.clone(), accent);
            let eq_galley = painter.layout_no_wrap(
                format!(" = {value_text}"),
                font_mono.clone(),
                colors.text_strong,
            );
            let chip_w = 10.0 + 7.0 + 6.0 + name_galley.size().x + eq_galley.size().x + 12.0;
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
                        moved: false,
                    });
                }
            }
            if response.dragged() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let mut started_move = false;
                    let mut pending_angle: Option<ParametricAngle> = None;
                    if let Some(scrub) = self.param_scrub.as_mut() {
                        if scrub.name == *name {
                            let dx = pos.x - scrub.start_x;
                            if scrub.moved || dx.abs() > SCRUB_DRAG_THRESHOLD {
                                if !scrub.moved {
                                    scrub.moved = true;
                                    started_move = true;
                                }
                                let fine = ctx.input(|i| i.modifiers.shift);
                                let unit_64 = if fine { 1 } else { 4 }; // π/64 or π/16
                                let delta_steps = (dx / SCRUB_PIXELS_PER_STEP).round() as i32;
                                let target_64 = scrub.start_steps_64 + delta_steps * unit_64;
                                let new_angle = ParametricAngle::from_pi_steps(target_64, 64);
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
                    self.param_popover = Some(ParamPopoverState {
                        name: name.clone(),
                        draft: value.label(),
                        anchor_rect: chip_rect,
                        just_opened: true,
                        slider_dragging: false,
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
        let pop_w = 216.0_f32;
        let anchor_x = pop.anchor_rect.min.x.clamp(
            screen_rect.min.x + 8.0,
            (screen_rect.max.x - pop_w - 8.0).max(8.0),
        );
        let anchor_y = (pop.anchor_rect.max.y + 6.0).min(screen_rect.max.y - 110.0);

        let mut close_popover = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let mut commit_now = false;
        let mut live_update: Option<ParametricAngle> = None;

        let area_resp = egui::Area::new(egui::Id::new("param-editor-popover"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(anchor_x, anchor_y))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(colors.surface)
                    .stroke(egui::Stroke::new(1.2, with_alpha(accent, 140)))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(pop_w - 20.0);
                        // Row 1: name = [text input]
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{} =", pop.name))
                                    .strong()
                                    .color(accent)
                                    .size(13.0),
                            );
                            let te = ui.add(
                                egui::TextEdit::singleline(&mut pop.draft)
                                    .font(egui::FontId::monospace(12.5))
                                    .desired_width(110.0)
                                    .hint_text("3π/4"),
                            );
                            if pop.just_opened {
                                te.request_focus();
                            }
                            if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                if let Ok(parsed) = ParametricAngle::parse_user_input(&pop.draft) {
                                    pop.draft = parsed.label();
                                    live_update = Some(parsed);
                                    commit_now = true;
                                }
                            } else if te.changed() {
                                if let Ok(parsed) = ParametricAngle::parse_user_input(&pop.draft) {
                                    live_update = Some(parsed);
                                }
                            }
                        });

                        ui.add_space(4.0);

                        // Row 2: 0..2π slider in π/16 increments
                        let mut step_16 = current_val.to_pi_steps(16, true);
                        let prev_step = step_16;
                        let slider_resp = ui.add(
                            egui::Slider::new(&mut step_16, 0..=32)
                                .show_value(false)
                                .trailing_fill(true),
                        );
                        if slider_resp.drag_started() {
                            pop.slider_dragging = true;
                            self.begin_circuit_commit();
                        }
                        if step_16 != prev_step {
                            let new_angle = ParametricAngle::from_pi_steps(step_16, 16);
                            pop.draft = new_angle.label();
                            live_update = Some(new_angle);
                            if !pop.slider_dragging {
                                commit_now = true;
                            }
                        }
                        if slider_resp.drag_stopped() && pop.slider_dragging {
                            pop.slider_dragging = false;
                            commit_now = true;
                        }

                        ui.add_space(4.0);

                        // Row 3: Quick preset buttons
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for preset in ["0", "π/4", "π/2", "3π/4", "π"] {
                                let is_cur = current_val.label() == preset;
                                let btn = egui::Button::new(
                                    egui::RichText::new(preset).size(11.0).color(if is_cur {
                                        colors.surface
                                    } else {
                                        colors.text_strong
                                    }),
                                )
                                .fill(if is_cur {
                                    accent
                                } else {
                                    with_alpha(accent, 18)
                                })
                                .corner_radius(egui::CornerRadius::same(4));
                                if ui.add(btn).clicked() {
                                    if let Ok(parsed) = ParametricAngle::parse_qni(preset) {
                                        pop.draft = parsed.label();
                                        live_update = Some(parsed);
                                        commit_now = true;
                                    }
                                }
                            }
                        });
                    });
            });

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
                if let Ok(parsed) = ParametricAngle::parse_user_input(&pop.draft) {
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
