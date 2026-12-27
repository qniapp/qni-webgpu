use crate::colors::Colors;
use crate::locale::Locale;
use eframe::egui;

pub(crate) fn id() -> egui::Id {
    egui::Id::new("embed-restart")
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

pub(crate) fn paint(painter: &egui::Painter, rect: egui::Rect, colors: &Colors) {
    let hovered = painter
        .ctx()
        .pointer_hover_pos()
        .is_some_and(|p| rect.contains(p));
    let focused = painter.ctx().memory(|memory| memory.has_focus(id()));
    let active = hovered || focused;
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
    paint_icon(painter, rect.center(), icon_color);
}

fn paint_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    const ICON_RADIUS: f32 = 6.5;
    const ICON_STROKE: f32 = 1.8;
    let points = (0..=40)
        .map(|i| {
            let angle = 0.1 + i as f32 / 40.0 * (std::f32::consts::TAU - 0.6);
            center + egui::vec2(angle.cos(), angle.sin()) * ICON_RADIUS
        })
        .collect();
    let stroke = egui::Stroke::new(ICON_STROKE, color);
    painter.add(egui::Shape::line(points, stroke));
    painter.add(egui::Shape::line(
        vec![
            center + egui::vec2(2.5, -5.7),
            center + egui::vec2(5.7, -3.2),
            center + egui::vec2(6.5, -7.3),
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
}
