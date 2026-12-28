use crate::colors::Colors;
use crate::locale::Locale;
use eframe::egui;

pub(crate) const RESTART_SPIN_DURATION_SECS: f64 = 0.30;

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

fn label(locale: Locale) -> &'static str {
    match locale {
        Locale::Ja => "量子回路を実行",
        Locale::En => "Run quantum circuit",
        Locale::Zh => "执行量子电路",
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
    spin_angle: Option<f32>,
) {
    let hovered = painter
        .ctx()
        .pointer_hover_pos()
        .is_some_and(|p| rect.contains(p));
    let focused = painter.ctx().memory(|memory| memory.has_focus(id()));
    let spinning = spin_angle.is_some();
    let active = hovered || focused || spinning;
    let rounding = egui::CornerRadius::same((rect.width() * 0.5).round() as u8);
    painter.rect_filled(
        rect.translate(egui::vec2(0.0, 1.0)),
        rounding,
        colors.palette_shadow,
    );
    let fill = if active {
        colors.surface
    } else {
        colors.surface.gamma_multiply(0.92)
    };
    let border = if active {
        egui::Stroke::new(1.4, colors.semantic_on)
    } else {
        egui::Stroke::new(1.0, colors.line)
    };
    painter.rect(rect, rounding, fill, border, egui::StrokeKind::Inside);
    let icon_color = if active {
        colors.semantic_on
    } else {
        colors.text
    };
    paint_icon_rotated(
        painter,
        rect.center(),
        icon_color,
        spin_angle.unwrap_or(0.0),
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
    const ICON_RADIUS: f32 = 6.5;
    const ICON_STROKE: f32 = 1.8;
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
            center + rotate_offset(egui::vec2(2.5, -5.7), spin_angle),
            center + rotate_offset(egui::vec2(5.7, -3.2), spin_angle),
            center + rotate_offset(egui::vec2(6.5, -7.3), spin_angle),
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
