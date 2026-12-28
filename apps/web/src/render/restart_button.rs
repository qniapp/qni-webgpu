use crate::colors::Colors;
use crate::locale::Locale;
use eframe::egui;

pub(crate) const RESTART_SPIN_DURATION_SECS: f64 = 0.30;
pub(crate) const RESTART_TAB_HEIGHT: f32 = 24.0;
pub(crate) const RESTART_TAB_INSET_X: f32 = 22.0;
const TAB_CORNER_RADIUS: u8 = 10;
const TAB_PADDING_LEFT: f32 = 10.0;
const TAB_ICON_GAP: f32 = 5.0;
const ICON_RADIUS: f32 = 5.0;
const ICON_STROKE: f32 = 1.6;

pub(crate) fn tab_width(locale: Locale) -> f32 {
    match locale {
        Locale::En => 78.0,
        Locale::Ja => 76.0,
        Locale::Zh => 88.0,
    }
}

pub(crate) fn id() -> egui::Id {
    egui::Id::new("embed-restart")
}

pub(crate) fn spin_angle(started_at: Option<f64>, now: f64) -> Option<f32> {
    let start = started_at?;
    let elapsed = (now - start).max(0.0);
    if elapsed >= RESTART_SPIN_DURATION_SECS {
        return None;
    }
    let t = (elapsed / RESTART_SPIN_DURATION_SECS) as f32;
    let eased = 1.0 - (1.0 - t).powi(3);
    Some(eased * std::f32::consts::TAU)
}

fn button_text(locale: Locale) -> &'static str {
    match locale {
        Locale::Ja => "再実行",
        Locale::En => "Re-run",
        Locale::Zh => "重新运行",
    }
}

fn label(locale: Locale) -> &'static str {
    match locale {
        Locale::Ja => "量子回路を再実行",
        Locale::En => "Re-run quantum circuit",
        Locale::Zh => "重新运行量子电路",
    }
}

pub(crate) fn interact(ui: &mut egui::Ui, rect: egui::Rect, locale: Locale) -> bool {
    let text = label(locale);
    let response = ui.interact(rect, id(), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, text));
    response
        .on_hover_text(text)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

pub(crate) fn paint(
    painter: &egui::Painter,
    rect: egui::Rect,
    colors: &Colors,
    locale: Locale,
    spin_angle: Option<f32>,
) {
    let hovered = painter
        .ctx()
        .pointer_hover_pos()
        .is_some_and(|p| rect.contains(p));
    let focused = painter.ctx().memory(|memory| memory.has_focus(id()));
    let spinning = spin_angle.is_some();
    let active = hovered || focused || spinning;
    let rounding = egui::CornerRadius {
        nw: 0,
        ne: 0,
        sw: TAB_CORNER_RADIUS,
        se: TAB_CORNER_RADIUS,
    };
    let visual_rect = egui::Rect::from_min_max(rect.min - egui::vec2(0.0, 1.0), rect.max);
    painter.rect_filled(
        rect.translate(egui::vec2(0.0, 1.0)),
        rounding,
        colors.palette_shadow,
    );
    let fill = if active {
        colors.state_restart_tab_hover
    } else {
        colors.state_handle_bg
    };
    let border = if focused {
        egui::Stroke::new(1.5, colors.surface)
    } else {
        egui::Stroke::NONE
    };
    painter.rect(
        visual_rect,
        rounding,
        fill,
        border,
        egui::StrokeKind::Inside,
    );
    let icon_center = egui::pos2(
        rect.left() + TAB_PADDING_LEFT + ICON_RADIUS,
        rect.center().y,
    );
    paint_icon_rotated(
        painter,
        icon_center,
        colors.surface,
        spin_angle.unwrap_or(0.0),
    );
    let text_pos = egui::pos2(icon_center.x + ICON_RADIUS + TAB_ICON_GAP, rect.center().y);
    painter.text(
        text_pos,
        egui::Align2::LEFT_CENTER,
        button_text(locale),
        egui::FontId::proportional(crate::tailwind::TEXT_XS),
        colors.surface,
    );
}

#[cfg(test)]
fn paint_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    paint_icon_rotated(painter, center, color, 0.0);
}

fn rotate_offset(offset: egui::Vec2, angle: f32) -> egui::Vec2 {
    if angle == 0.0 {
        return offset;
    }
    let (sin, cos) = angle.sin_cos();
    egui::vec2(
        offset.x * cos - offset.y * sin,
        offset.x * sin + offset.y * cos,
    )
}

fn paint_icon_rotated(
    painter: &egui::Painter,
    center: egui::Pos2,
    color: egui::Color32,
    spin_angle: f32,
) {
    let points = (0..=40)
        .map(|i| {
            let angle = 0.1 + i as f32 / 40.0 * (std::f32::consts::TAU - 0.6) + spin_angle;
            center + egui::vec2(angle.cos(), angle.sin()) * ICON_RADIUS
        })
        .collect();
    let stroke = egui::Stroke::new(ICON_STROKE, color);
    painter.add(egui::Shape::line(points, stroke));
    painter.add(egui::Shape::line(
        vec![
            center + rotate_offset(egui::vec2(1.9, -4.4), spin_angle),
            center + rotate_offset(egui::vec2(4.4, -2.5), spin_angle),
            center + rotate_offset(egui::vec2(5.0, -5.6), spin_angle),
        ],
        stroke,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_icon_vector_snapshot() {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            paint_icon(ui.painter(), egui::pos2(12.0, 12.0), Colors::new().surface);
        });
        insta::assert_debug_snapshot!(output.shapes);
    }

    #[test]
    fn spin_angle_starts_at_zero() {
        assert_eq!(spin_angle(Some(0.0), 0.0), Some(0.0));
    }

    #[test]
    fn spin_angle_advances_clockwise_midway() {
        let angle = spin_angle(Some(0.0), RESTART_SPIN_DURATION_SECS * 0.5).unwrap();
        assert!(angle > std::f32::consts::PI && angle < std::f32::consts::TAU);
    }

    #[test]
    fn spin_angle_finishes_at_duration() {
        assert_eq!(spin_angle(Some(0.0), RESTART_SPIN_DURATION_SECS), None);
    }
}
