use eframe::egui;
use std::sync::Arc;

use super::layout::{PAD_X, PAD_Y};
use crate::colors::Colors;
use crate::gates::{GateInfo, GateKind};
use crate::icons::draw_gate_body;

pub(super) const TITLE_GAP: f32 = crate::tailwind::SPACING_1;
pub(super) const PARA_GAP: f32 = crate::tailwind::SPACING_0_5;
pub(super) const DIAGRAM_GAP: f32 = crate::tailwind::SPACING_4;
const SUPERSCRIPT_FONT_SCALE: f32 = 0.72;

#[derive(Clone, Debug, PartialEq, Eq)]
struct TooltipRun {
    text: String,
    superscript: bool,
}

fn parse_tooltip_runs(input: &str) -> Vec<TooltipRun> {
    let mut runs = Vec::new();
    let mut normal = String::new();
    let mut chars = input.char_indices().peekable();

    while let Some((_, ch)) = chars.next() {
        if ch != '^' {
            normal.push(ch);
            continue;
        }
        let Some(&(next_idx, next_ch)) = chars.peek() else {
            normal.push(ch);
            continue;
        };
        let sup = if next_ch == '(' {
            let content_start = next_idx + next_ch.len_utf8();
            if let Some(rel_end) = input[content_start..].find(')') {
                let end_idx = content_start + rel_end;
                while let Some(&(idx, _)) = chars.peek() {
                    chars.next();
                    if idx == end_idx {
                        break;
                    }
                }
                input[content_start..end_idx].replace('-', "−")
            } else {
                normal.push(ch);
                continue;
            }
        } else {
            chars.next();
            if next_ch == '-' || next_ch == '−' {
                if let Some((_, exp_ch)) = chars.next() {
                    format!("−{exp_ch}")
                } else {
                    normal.push(ch);
                    normal.push(next_ch);
                    continue;
                }
            } else {
                next_ch.to_string()
            }
        };
        if !normal.is_empty() {
            runs.push(TooltipRun {
                text: std::mem::take(&mut normal),
                superscript: false,
            });
        }
        runs.push(TooltipRun {
            text: sup,
            superscript: true,
        });
    }

    if !normal.is_empty() {
        runs.push(TooltipRun {
            text: normal,
            superscript: false,
        });
    }
    runs
}

fn layout_tooltip_line(
    painter: &egui::Painter,
    text: &str,
    font_size: f32,
    color: egui::Color32,
) -> Arc<egui::Galley> {
    layout_tooltip_line_with_family(
        painter,
        text,
        font_size,
        egui::FontFamily::Proportional,
        color,
    )
}

pub(super) fn layout_tooltip_monospace_line(
    painter: &egui::Painter,
    text: &str,
    font_size: f32,
    color: egui::Color32,
) -> Arc<egui::Galley> {
    layout_tooltip_line_with_family(painter, text, font_size, egui::FontFamily::Monospace, color)
}

fn layout_tooltip_line_with_family(
    painter: &egui::Painter,
    text: &str,
    font_size: f32,
    family: egui::FontFamily,
    color: egui::Color32,
) -> Arc<egui::Galley> {
    if !text.contains('^') {
        return painter.layout_no_wrap(
            text.to_owned(),
            egui::FontId::new(font_size, family),
            color,
        );
    }
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    let normal_format = egui::TextFormat {
        font_id: egui::FontId::new(font_size, family.clone()),
        color,
        valign: egui::Align::Max,
        ..Default::default()
    };
    let superscript_format = egui::TextFormat {
        font_id: egui::FontId::new((font_size * SUPERSCRIPT_FONT_SCALE).round(), family),
        color,
        valign: egui::Align::Min,
        ..Default::default()
    };
    for run in parse_tooltip_runs(text) {
        let format = if run.superscript {
            superscript_format.clone()
        } else {
            normal_format.clone()
        };
        job.append(&run.text, 0.0, format);
    }
    painter.layout_job(job)
}

const HEADER_ICON_SIZE: f32 = 24.0;
const HEADER_ICON_GAP: f32 = 8.0;
const CHIP_PAD_X: f32 = 7.0;
const CHIP_PAD_Y: f32 = 2.0;
const CHIP_TITLE_GAP: f32 = 12.0;
const CHIP_FONT_SIZE: f32 = 10.5;

pub(super) struct TooltipText {
    icon: Option<GateKind>,
    title: Arc<egui::Galley>,
    chip: Option<Arc<egui::Galley>>,
    paragraphs: Vec<Arc<egui::Galley>>,
}

impl TooltipText {
    fn chip_size(&self) -> egui::Vec2 {
        self.chip.as_ref().map_or(egui::Vec2::ZERO, |g| {
            egui::vec2(g.size().x + CHIP_PAD_X * 2.0, g.size().y + CHIP_PAD_Y * 2.0)
        })
    }

    pub(super) fn content_size(&self, diagram_size: egui::Vec2) -> egui::Vec2 {
        let desc_block_h = self.description_height();
        let desc_w = self.description_width();
        let chip_size = self.chip_size();
        let icon_w = if self.icon.is_some() {
            HEADER_ICON_SIZE + HEADER_ICON_GAP
        } else {
            0.0
        };
        let icon_h = if self.icon.is_some() {
            HEADER_ICON_SIZE
        } else {
            0.0
        };
        let header_w = if self.chip.is_some() {
            icon_w + self.title.size().x + CHIP_TITLE_GAP + chip_size.x
        } else {
            icon_w + self.title.size().x
        };
        let header_h = self.title.size().y.max(chip_size.y).max(icon_h);
        let content_w = header_w.max(desc_w).max(diagram_size.x);
        let mut content_h = header_h;
        if desc_block_h > 0.0 {
            content_h += TITLE_GAP + desc_block_h;
        }
        if diagram_size.y > 0.0 {
            content_h += DIAGRAM_GAP + diagram_size.y;
        }
        egui::vec2(content_w, content_h)
    }

    fn description_height(&self) -> f32 {
        if self.paragraphs.is_empty() {
            0.0
        } else {
            self.paragraphs.iter().map(|g| g.size().y).sum::<f32>()
                + PARA_GAP * (self.paragraphs.len() as f32 - 1.0)
        }
    }

    fn description_width(&self) -> f32 {
        self.paragraphs
            .iter()
            .map(|g| g.size().x)
            .fold(0.0_f32, f32::max)
    }
}

pub(super) fn layout_tooltip_text(
    painter: &egui::Painter,
    info: &GateInfo,
    icon: Option<GateKind>,
    chip_label: Option<&str>,
    colors: &Colors,
) -> TooltipText {
    let title = layout_tooltip_line(
        painter,
        info.name,
        crate::tailwind::TEXT_LG,
        colors.text_strong,
    );
    let chip = chip_label.map(|label| {
        painter.layout_no_wrap(
            label.to_owned(),
            egui::FontId::proportional(CHIP_FONT_SIZE),
            colors.text,
        )
    });
    let paragraphs = info
        .paragraphs
        .iter()
        .map(|line| layout_tooltip_line(painter, line, crate::tailwind::TEXT_SM, colors.text))
        .collect();

    TooltipText {
        icon,
        title,
        chip,
        paragraphs,
    }
}

pub(super) fn paint_tooltip_text(
    painter: &egui::Painter,
    card_rect: egui::Rect,
    text: &TooltipText,
    colors: &Colors,
) -> f32 {
    let title_pos = card_rect.min + egui::vec2(PAD_X, PAD_Y);
    let chip_size = text.chip_size();
    let icon_h = if text.icon.is_some() {
        HEADER_ICON_SIZE
    } else {
        0.0
    };
    let header_h = text.title.size().y.max(chip_size.y).max(icon_h);
    let mut title_x = title_pos.x;
    if let Some(gate) = text.icon {
        let icon_rect = egui::Rect::from_min_size(
            egui::pos2(
                title_pos.x,
                title_pos.y + (header_h - HEADER_ICON_SIZE) * 0.5,
            ),
            egui::vec2(HEADER_ICON_SIZE, HEADER_ICON_SIZE),
        );
        draw_gate_body(painter, icon_rect, gate, colors);
        title_x += HEADER_ICON_SIZE + HEADER_ICON_GAP;
    }
    let title_y = title_pos.y + (header_h - text.title.size().y) * 0.5;
    painter.galley(
        egui::pos2(title_x, title_y),
        text.title.clone(),
        colors.text_strong,
    );

    if let Some(chip) = &text.chip {
        let chip_rect = egui::Rect::from_min_size(
            egui::pos2(
                card_rect.right() - PAD_X - chip_size.x,
                title_pos.y + (header_h - chip_size.y) * 0.5,
            ),
            chip_size,
        );
        let pill_radius = egui::CornerRadius::same((chip_size.y * 0.5).ceil() as u8);
        painter.rect_filled(chip_rect, pill_radius, colors.bloch_sphere_bg);
        painter.rect_stroke(
            chip_rect,
            pill_radius,
            egui::Stroke::new(1.0, colors.state_outline_zero),
            egui::StrokeKind::Inside,
        );
        painter.galley(
            chip_rect.min + egui::vec2(CHIP_PAD_X, CHIP_PAD_Y),
            chip.clone(),
            colors.text,
        );
    }

    let mut cursor_y = title_pos.y + header_h;
    if !text.paragraphs.is_empty() {
        cursor_y += TITLE_GAP;
    }
    for galley in &text.paragraphs {
        let h = galley.size().y;
        painter.galley(
            egui::pos2(title_pos.x, cursor_y),
            galley.clone(),
            colors.text,
        );
        cursor_y += h + PARA_GAP;
    }

    cursor_y
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str, superscript: bool) -> TooltipRun {
        TooltipRun {
            text: text.to_owned(),
            superscript,
        }
    }

    #[test]
    fn parses_positive_quarter_exponent() {
        assert_eq!(
            parse_tooltip_runs("X^¼ Gate"),
            vec![run("X", false), run("¼", true), run(" Gate", false)]
        );
    }

    #[test]
    fn parses_negative_quarter_exponent_with_minus_sign() {
        assert_eq!(
            parse_tooltip_runs("X^-¼ ゲート"),
            vec![run("X", false), run("−¼", true), run(" ゲート", false)]
        );
    }

    #[test]
    fn parses_parenthesized_phase_exponent() {
        assert_eq!(
            parse_tooltip_runs("Applies e^(-iπ/4) to |1⟩."),
            vec![
                run("Applies e", false),
                run("−iπ/4", true),
                run(" to |1⟩.", false),
            ]
        );
    }

    #[test]
    fn parses_single_letter_exponent() {
        assert_eq!(
            parse_tooltip_runs("modulo 2^n."),
            vec![run("modulo 2", false), run("n", true), run(".", false)]
        );
    }
}
