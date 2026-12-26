use eframe::egui;

use super::svg_icon::GateGlyph;

pub(super) struct GatePainter<'a> {
    painter: &'a egui::Painter,
    pivot: Option<egui::Pos2>,
}

impl<'a> GatePainter<'a> {
    pub(super) fn new(painter: &'a egui::Painter) -> Self {
        Self {
            painter,
            pivot: None,
        }
    }

    pub(super) fn rotated_cw(painter: &'a egui::Painter, pivot: egui::Pos2) -> Self {
        Self {
            painter,
            pivot: Some(pivot),
        }
    }

    pub(super) fn is_rotated_cw(&self) -> bool {
        self.pivot.is_some()
    }

    pub(super) fn raw(&self) -> &'a egui::Painter {
        self.painter
    }

    pub(super) fn point(&self, pos: egui::Pos2) -> egui::Pos2 {
        match self.pivot {
            Some(pivot) => egui::pos2(pivot.x - (pos.y - pivot.y), pivot.y + (pos.x - pivot.x)),
            None => pos,
        }
    }

    pub(super) fn rect(&self, rect: egui::Rect) -> egui::Rect {
        if self.pivot.is_some() {
            egui::Rect::from_two_pos(self.point(rect.min), self.point(rect.max))
        } else {
            rect
        }
    }

    pub(super) fn rect_filled(
        &self,
        rect: egui::Rect,
        corner_radius: impl Into<egui::CornerRadius>,
        fill_color: egui::Color32,
    ) {
        self.painter
            .rect_filled(self.rect(rect), corner_radius, fill_color);
    }

    pub(super) fn circle_filled(&self, center: egui::Pos2, radius: f32, fill_color: egui::Color32) {
        self.painter
            .circle_filled(self.point(center), radius, fill_color);
    }

    pub(super) fn circle_stroke(
        &self,
        center: egui::Pos2,
        radius: f32,
        stroke: impl Into<egui::Stroke>,
    ) {
        self.painter
            .circle_stroke(self.point(center), radius, stroke);
    }

    pub(super) fn line_segment(&self, points: [egui::Pos2; 2], stroke: impl Into<egui::Stroke>) {
        self.painter
            .line_segment([self.point(points[0]), self.point(points[1])], stroke);
    }

    pub(super) fn path_line(&self, points: Vec<egui::Pos2>, stroke: egui::Stroke) {
        let rotated = if self.pivot.is_some() {
            points.into_iter().map(|pt| self.point(pt)).collect()
        } else {
            points
        };
        self.painter
            .add(egui::Shape::Path(egui::epaint::PathShape::line(
                rotated, stroke,
            )));
    }

    pub(super) fn convex_polygon(
        &self,
        points: Vec<egui::Pos2>,
        fill: egui::Color32,
        stroke: egui::Stroke,
    ) {
        let rotated = if self.pivot.is_some() {
            points.into_iter().map(|pt| self.point(pt)).collect()
        } else {
            points
        };
        self.painter
            .add(egui::Shape::convex_polygon(rotated, fill, stroke));
    }

    pub(super) fn text(
        &self,
        pos: egui::Pos2,
        anchor: egui::Align2,
        text: impl ToString,
        font_id: egui::FontId,
        text_color: egui::Color32,
    ) {
        if self.pivot.is_none() {
            self.painter.text(pos, anchor, text, font_id, text_color);
            return;
        }
        let galley = self
            .painter
            .layout_no_wrap(text.to_string(), font_id, text_color);
        let size = galley.size();
        let align_factor = |align: egui::Align| match align {
            egui::Align::Min => 0.0,
            egui::Align::Center => 0.5,
            egui::Align::Max => 1.0,
        };
        let top_left = pos
            - egui::vec2(
                align_factor(anchor.x()) * size.x,
                align_factor(anchor.y()) * size.y,
            );
        let origin = self.point(top_left);
        self.painter.add(
            egui::epaint::TextShape::new(origin, galley, text_color)
                .with_angle(std::f32::consts::FRAC_PI_2),
        );
    }

    pub(super) fn draw_glyph(&self, rect: egui::Rect, color: egui::Color32, glyph: GateGlyph) {
        super::svg_icon::draw_glyph_rotated(
            self.painter,
            self.rect(rect),
            color,
            glyph,
            self.is_rotated_cw(),
        );
    }
}
