use eframe::egui;

use crate::app::{GateId, QniApp};
use crate::colors::{flexoki, with_alpha};
use crate::constants::GATE_SIZE;
use crate::gates::{FlagCondition, FlagName, GateFlag, GateKind};
use crate::layout::LayoutMetrics;
use crate::simulation_plan::ColumnAnalysis;

use super::circuit::{gate_draw_pos, gate_slot_index_for_render, gate_square_center};
use super::circuit_connectors::phase::{flag_label_hit_rect, flag_label_info};

#[derive(Clone, Debug)]
pub(crate) struct FlagEditorState {
    pub(crate) gate_id: GateId,
    pub(crate) draft: String,
    pub(crate) anchor_rect: egui::Rect,
    pub(crate) just_opened: bool,
    pub(crate) overlay_rect: Option<egui::Rect>,
}

impl QniApp {
    pub(crate) fn flag_ui_contains(&self, pos: egui::Pos2) -> bool {
        self.flag_editor
            .as_ref()
            .and_then(|ed| ed.overlay_rect)
            .is_some_and(|r| r.contains(pos))
    }

    pub(crate) fn is_flag_gate_highlighted(&self, gate_id: GateId) -> bool {
        let active = self
            .flag_editor
            .as_ref()
            .map(|ed| ed.gate_id)
            .or(self.hovered_flag_gate)
            .or(self.hovered_gate_id);
        let Some(active_id) = active else {
            return false;
        };
        if active_id == gate_id {
            return self
                .placed_gates
                .iter()
                .any(|g| g.id == gate_id && g.flag.is_some());
        }
        // Highlight source measurements when hovering a conditional gate
        if self
            .gpu_plan
            .flag_sources()
            .referenced_measurements(active_id)
            .contains(&gate_id)
        {
            return true;
        }
        // Highlight downstream conditional gates when hovering a Measure>flag gate
        self.gpu_plan
            .flag_sources()
            .referenced_measurements(gate_id)
            .contains(&active_id)
    }

    pub(crate) fn show_flag_input_overlay(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        screen_rect: egui::Rect,
        metrics: &LayoutMetrics,
        dragging_gate_id: Option<GateId>,
        scroll_time: f32,
        blocked: bool,
    ) {
        let ctx = ui.ctx().clone();
        if self.library.active_locked()
            || self.dragging.is_some()
            || self.span_resize_drag.is_some()
        {
            self.hovered_flag_gate = None;
            if self.library.active_locked() {
                self.flag_editor = None;
            }
            return;
        }

        let projection = self.circuit_projection(rect, scroll_time);
        let render_columns = ColumnAnalysis::from_gates(&self.placed_gates, |gate| {
            gate_slot_index_for_render(gate, metrics, None)
        });

        let mut hovered_flag_gate = None;
        let mut open_request: Option<(GateId, egui::Rect)> = None;

        if !blocked && self.flag_editor.is_none() {
            for gate in &self.placed_gates {
                if dragging_gate_id == Some(gate.id) {
                    continue;
                }
                let supports_flag = gate.kind == GateKind::Measurement || gate.kind.is_ifable();
                if !supports_flag {
                    continue;
                }

                // 1) Click existing flag label to edit immediately
                if let Some(info) =
                    flag_label_info(gate, &render_columns, metrics, projection, None)
                {
                    let label_rect = flag_label_hit_rect(&info);
                    let resp = ui.interact(
                        label_rect,
                        ui.id().with(("flag-label", gate.id)),
                        egui::Sense::click(),
                    );
                    if resp.hovered() {
                        hovered_flag_gate = Some(gate.id);
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        open_request = Some((gate.id, label_rect));
                    }
                }

                // 2) Double-click or right-click gate body to add/edit flag on any Measure / is_ifable gate
                let center = gate_square_center(projection, gate_draw_pos(gate, None));
                let body_rect =
                    egui::Rect::from_center_size(center, egui::vec2(GATE_SIZE, GATE_SIZE));
                let body_resp = ui.interact(
                    body_rect,
                    ui.id().with(("flag-body-trigger", gate.id)),
                    egui::Sense::click(),
                );
                if body_resp.double_clicked() || body_resp.secondary_clicked() {
                    open_request = Some((gate.id, body_rect));
                }
            }
        }

        self.hovered_flag_gate = hovered_flag_gate;

        if let Some((gate_id, anchor_rect)) = open_request {
            if let Some(gate) = self.placed_gates.iter().find(|g| g.id == gate_id) {
                self.angle_editor = None;
                self.param_popover = None;
                self.flag_editor = Some(FlagEditorState {
                    gate_id,
                    draft: gate
                        .flag
                        .as_ref()
                        .map(GateFlag::label_text)
                        .unwrap_or_default(),
                    anchor_rect,
                    just_opened: true,
                    overlay_rect: None,
                });
            }
        }

        self.show_flag_editor_popover(&ctx, screen_rect);
    }

    fn available_flag_names_before(&self, target_gate_id: GateId) -> Vec<FlagName> {
        let Some(target_col) = self
            .placed_gates
            .iter()
            .find(|g| g.id == target_gate_id)
            .map(|g| g.column)
        else {
            return Vec::new();
        };
        let mut meas: Vec<(usize, usize, FlagName)> = self
            .placed_gates
            .iter()
            .filter(|g| g.column < target_col)
            .filter_map(|g| match &g.flag {
                Some(GateFlag::Set(name)) => {
                    Some((g.column.as_usize(), g.wire.as_usize(), name.clone()))
                }
                _ => None,
            })
            .collect();
        meas.sort_by_key(|(c, w, _)| (*c, *w));
        let mut names: Vec<FlagName> = Vec::new();
        for (_, _, name) in meas {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }

    fn show_flag_editor_popover(&mut self, ctx: &egui::Context, screen_rect: egui::Rect) {
        let Some(mut ed) = self.flag_editor.take() else {
            return;
        };
        let Some(gate_kind) = self
            .placed_gates
            .iter()
            .find(|g| g.id == ed.gate_id)
            .map(|g| g.kind)
        else {
            return;
        };
        let is_measure = gate_kind == GateKind::Measurement;
        let available_flags = if is_measure {
            Vec::new()
        } else {
            self.available_flag_names_before(ed.gate_id)
        };

        let pop_w = 228.0_f32;
        let inner_pad_x = 10.0_f32;
        let inner_w = pop_w - inner_pad_x * 2.0;
        let anchor_x = ed.anchor_rect.min.x.clamp(
            screen_rect.min.x + 8.0,
            (screen_rect.max.x - pop_w - 8.0).max(8.0),
        );
        let anchor_y = (ed.anchor_rect.max.y + 6.0).min(screen_rect.max.y - 110.0);

        let mut close_popover = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let mut apply_flag: Option<Option<GateFlag>> = None;

        let area_resp = egui::Area::new(egui::Id::new("flag-editor-popover"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(anchor_x, anchor_y))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(flexoki::BG)
                    .stroke(egui::Stroke::new(1.0, flexoki::UI_2))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(inner_pad_x as i8, 8))
                    .show(ui, |ui| {
                        ui.set_width(inner_w);

                        // Row 1: prefix + monospace input + clear button
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            ui.visuals_mut().widgets.inactive.bg_stroke =
                                egui::Stroke::new(1.0, flexoki::UI_2);
                            let prefix = if is_measure { ">" } else { "if" };
                            ui.label(
                                egui::RichText::new(prefix)
                                    .font(egui::FontId::monospace(12.5))
                                    .strong()
                                    .color(flexoki::BLUE_600),
                            );
                            let clear_w = 22.0;
                            let input_w = (ui.available_width() - clear_w - 5.0).max(90.0);
                            let te = ui.add(
                                egui::TextEdit::singleline(&mut ed.draft)
                                    .font(egui::FontId::monospace(12.5))
                                    .desired_width(input_w)
                                    .hint_text(if is_measure { "s0" } else { "s0&!s1" }),
                            );
                            if ed.just_opened {
                                te.request_focus();
                            }
                            if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                if let Some(parsed) = parse_editor_flag(is_measure, &ed.draft) {
                                    apply_flag = Some(parsed);
                                    close_popover = true;
                                }
                            }
                            let clear_btn = egui::Button::new(
                                egui::RichText::new("×").size(12.0).color(flexoki::TX_2),
                            )
                            .fill(flexoki::BG_2)
                            .corner_radius(egui::CornerRadius::same(4))
                            .min_size(egui::vec2(clear_w, 20.0));
                            if ui.add(clear_btn).clicked() {
                                ed.draft.clear();
                                apply_flag = Some(None);
                                close_popover = true;
                            }
                        });

                        // Row 2: 1-click 3-state toggle chips for earlier measured flags
                        if !is_measure && !available_flags.is_empty() {
                            ui.add_space(6.0);
                            let parsed_cond = FlagCondition::parse(&ed.draft);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(5.0, 4.0);
                                for flag_name in &available_flags {
                                    let state = parsed_cond.as_ref().and_then(|c| {
                                        c.literals()
                                            .iter()
                                            .find(|lit| lit.name == *flag_name)
                                            .map(|lit| lit.negated)
                                    });
                                    let (label, fill, stroke_col, text_col) = match state {
                                        None => (
                                            flag_name.as_str().to_owned(),
                                            flexoki::BG_2,
                                            flexoki::UI_2,
                                            flexoki::TX_2,
                                        ),
                                        Some(false) => (
                                            flag_name.as_str().to_owned(),
                                            with_alpha(flexoki::BLUE_600, 28),
                                            flexoki::BLUE_600,
                                            flexoki::BLUE_600,
                                        ),
                                        Some(true) => (
                                            format!("!{}", flag_name.as_str()),
                                            with_alpha(flexoki::ORANGE_600, 28),
                                            flexoki::ORANGE_600,
                                            flexoki::ORANGE_600,
                                        ),
                                    };
                                    let chip = egui::Button::new(
                                        egui::RichText::new(label)
                                            .font(egui::FontId::monospace(11.0))
                                            .color(text_col),
                                    )
                                    .fill(fill)
                                    .stroke(egui::Stroke::new(1.0, stroke_col))
                                    .corner_radius(egui::CornerRadius::same(10));
                                    if ui.add(chip).clicked() {
                                        let next = FlagCondition::toggle_flag(
                                            parsed_cond.as_ref(),
                                            flag_name,
                                        );
                                        ed.draft = next
                                            .as_ref()
                                            .map(FlagCondition::display_text)
                                            .unwrap_or_default();
                                        apply_flag = Some(next.map(GateFlag::If));
                                    }
                                }
                            });
                        }
                    });
            });

        let pop_rect = area_resp.response.rect;
        ed.overlay_rect = Some(pop_rect);

        if !ed.just_opened && !close_popover {
            let clicked_outside = ctx.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !pop_rect.contains(p) && !ed.anchor_rect.contains(p))
            });
            if clicked_outside {
                if let Some(parsed) = parse_editor_flag(is_measure, &ed.draft) {
                    apply_flag = Some(parsed);
                }
                close_popover = true;
            }
        }
        ed.just_opened = false;

        if let Some(next_flag) = apply_flag {
            self.apply_gate_flag(ed.gate_id, next_flag, ctx);
        }

        if !close_popover {
            self.flag_editor = Some(ed);
        }
    }

    fn apply_gate_flag(
        &mut self,
        gate_id: GateId,
        next_flag: Option<GateFlag>,
        ctx: &egui::Context,
    ) {
        let Some(index) = self.placed_gates.iter().position(|g| g.id == gate_id) else {
            return;
        };
        if self.placed_gates[index].flag == next_flag {
            return;
        }
        if let Some(flag) = &next_flag {
            if !flag.fits(self.placed_gates[index].kind) {
                return;
            }
        }
        self.begin_circuit_commit();
        self.placed_gates[index].flag = next_flag;
        self.commit_current_circuit(ctx);
    }
}

fn parse_editor_flag(is_measure: bool, draft: &str) -> Option<Option<GateFlag>> {
    if draft.trim().is_empty() {
        return Some(None);
    }
    if is_measure {
        FlagName::parse(draft).map(|name| Some(GateFlag::Set(name)))
    } else {
        FlagCondition::parse(draft).map(|cond| Some(GateFlag::If(cond)))
    }
}
