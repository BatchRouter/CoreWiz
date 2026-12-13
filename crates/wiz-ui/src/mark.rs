//! Product marks: the website marks redrawn as vectors, on one shared tile.
//!
//! Every mark uses the same 64-unit tile with a 14-unit corner radius (as in
//! the site SVGs), the product palette, and its glyph in the product accent.

use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, vec2};

use crate::palette::{Product, blend};

/// Allocate a `size` square and draw `product`'s mark in it.
pub fn show(ui: &mut Ui, product: Product, size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Image, true, product.name()));
    if ui.is_rect_visible(rect) {
        paint(ui.painter(), rect, product);
    }
    response
}

/// Draw `product`'s mark centred in `rect`.
pub fn paint(painter: &Painter, rect: Rect, product: Product) {
    let size = rect.width().min(rect.height());
    let palette = product.palette();
    let tile = blend(palette.panel, palette.line, 0.3);
    let ink = Ink {
        painter,
        origin: rect.center() - Vec2::splat(size * 0.5),
        scale: size / 64.0,
    };
    painter.rect(
        Rect::from_min_max(ink.at(1.0, 1.0), ink.at(63.0, 63.0)),
        ink.radius(14.0),
        tile,
        Stroke::new(1.0_f32, blend(palette.line, palette.accent, 0.3)),
        egui::StrokeKind::Inside,
    );
    let accent = palette.accent;
    let soft = blend(accent, tile, 0.3);
    let light = blend(accent, Color32::WHITE, 0.45);
    match product {
        Product::SpaceWiz => {
            ink.fill(13.0, 13.0, 18.0, 38.0, 3.0, accent);
            ink.fill(35.0, 13.0, 16.0, 21.0, 3.0, blend(accent, tile, 0.22));
            ink.fill(35.0, 38.0, 16.0, 13.0, 3.0, blend(accent, tile, 0.45));
        }
        Product::SearchWiz => {
            for (y, length) in [(18.0, 15.0), (28.0, 10.0), (38.0, 9.0)] {
                ink.line(&[(13.0, y), (13.0 + length, y)], 4.0, soft);
            }
            let center = ink.at(37.0, 28.0);
            painter.circle(
                center,
                13.0 * ink.scale,
                blend(tile, accent, 0.2),
                Stroke::new(5.0 * ink.scale, accent),
            );
            ink.line(&[(47.0, 38.0), (54.0, 47.0)], 5.0, accent);
            ink.line(&[(32.0, 28.0), (42.0, 28.0)], 3.0, light);
        }
        Product::CopyWiz => {
            ink.framed(
                (11.0, 15.0, 22.0, 28.0),
                blend(tile, accent, 0.12),
                3.0,
                soft,
            );
            ink.framed(
                (27.0, 21.0, 22.0, 28.0),
                blend(tile, accent, 0.2),
                4.0,
                accent,
            );
            ink.line(&[(33.0, 31.0), (44.0, 31.0)], 3.0, light);
            ink.line(&[(33.0, 37.0), (40.0, 37.0)], 3.0, light);
            ink.line(&[(22.0, 13.0), (45.0, 13.0)], 3.5, accent);
            ink.line(&[(41.0, 9.0), (46.0, 13.0), (41.0, 17.0)], 3.5, accent);
        }
        Product::ZipWiz => {
            ink.fill(15.0, 20.0, 34.0, 30.0, 6.0, blend(accent, tile, 0.4));
            ink.fill(15.0, 16.0, 34.0, 30.0, 6.0, accent);
            ink.fill(15.0, 27.0, 34.0, 8.0, 0.0, blend(accent, tile, 0.55));
            for x in [19.0, 24.5, 30.0, 35.5] {
                ink.fill(x, 29.5, 3.5, 3.0, 1.0, accent);
            }
            ink.framed((40.0, 28.5, 6.5, 5.0), light, 1.6, tile);
        }
        Product::McpWiz => {
            ink.line(
                &[(25.0, 16.0), (16.0, 16.0), (16.0, 48.0), (25.0, 48.0)],
                4.5,
                accent,
            );
            ink.line(&[(16.0, 32.0), (32.0, 32.0)], 4.5, accent);
            ink.line(
                &[(38.0, 16.0), (47.0, 16.0), (47.0, 26.0), (41.0, 32.0)],
                4.5,
                accent,
            );
            ink.line(
                &[(41.0, 32.0), (47.0, 38.0), (47.0, 48.0), (38.0, 48.0)],
                4.5,
                accent,
            );
            painter.circle(
                ink.at(32.0, 32.0),
                4.5 * ink.scale,
                light,
                Stroke::new(1.5 * ink.scale, tile),
            );
        }
        Product::CoreWiz => {
            ink.line(&[(25.0, 21.0), (15.0, 32.0), (25.0, 43.0)], 4.5, accent);
            ink.line(&[(39.0, 21.0), (49.0, 32.0), (39.0, 43.0)], 4.5, accent);
            ink.line(&[(35.5, 17.0), (28.5, 47.0)], 4.5, accent);
        }
        Product::StartWiz => {
            ink.line(&[(32.0, 13.0), (32.0, 38.0)], 4.5, accent);
            ink.line(&[(22.0, 28.0), (32.0, 38.0), (42.0, 28.0)], 4.5, accent);
            ink.line(
                &[(15.0, 37.0), (15.0, 49.0), (49.0, 49.0), (49.0, 37.0)],
                4.5,
                accent,
            );
        }
    }
}

struct Ink<'a> {
    painter: &'a Painter,
    origin: Pos2,
    scale: f32,
}

impl Ink<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    fn radius(&self, units: f32) -> CornerRadius {
        CornerRadius::same((units * self.scale).round().clamp(0.0, 255.0) as u8)
    }

    fn area(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_max(self.at(x, y), self.at(x + w, y + h))
    }

    fn fill(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color32) {
        self.painter
            .rect_filled(self.area(x, y, w, h), self.radius(radius), color);
    }

    fn framed(&self, (x, y, w, h): (f32, f32, f32, f32), fill: Color32, width: f32, line: Color32) {
        self.painter.rect(
            self.area(x, y, w, h),
            self.radius(4.0),
            fill,
            Stroke::new(width * self.scale, line),
            egui::StrokeKind::Middle,
        );
    }

    /// Polyline with round ends, like the site SVGs' `stroke-linecap="round"`.
    fn line(&self, points: &[(f32, f32)], width: f32, color: Color32) {
        let stroke = Stroke::new(width * self.scale, color);
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| self.at(x, y)).collect();
        for &point in &points {
            self.painter.circle_filled(point, stroke.width * 0.5, color);
        }
        self.painter.add(egui::Shape::line(points, stroke));
    }
}
