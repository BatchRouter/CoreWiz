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
    let (tile, border) = tile(product);
    let ink = Ink {
        painter,
        origin: rect.center() - Vec2::splat(size * 0.5),
        scale: size / 64.0,
    };
    let outline = border.map_or(Stroke::NONE, |color| {
        Stroke::new((ink.scale).max(1.0), color)
    });
    painter.rect(
        Rect::from_min_max(ink.at(1.0, 1.0), ink.at(63.0, 63.0)),
        ink.radius(14.0),
        tile,
        outline,
        egui::StrokeKind::Inside,
    );
    if product == Product::ZipWiz {
        // The ZipWiz mark's inner ring.
        painter.rect_stroke(
            Rect::from_min_max(ink.at(6.5, 6.5), ink.at(57.5, 57.5)),
            ink.radius(10.0),
            Stroke::new((0.35 * ink.scale).max(0.6), hex(0x264c4a)),
            egui::StrokeKind::Middle,
        );
    }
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
        Product::DiskWiz => {
            ink.framed((12.0, 16.0, 40.0, 32.0), tile, 4.0, accent);
            ink.line(&[(12.0, 36.0), (52.0, 36.0)], 4.0, accent);
            ink.line(&[(19.0, 42.0), (25.0, 42.0)], 3.0, accent);
            painter.circle_filled(ink.at(44.0, 42.0), 2.4 * ink.scale, accent);
        }
        Product::ApiWiz => {
            ink.line(&[(15.0, 23.0), (48.0, 23.0)], 4.5, accent);
            ink.line(&[(41.0, 16.0), (48.0, 23.0), (41.0, 30.0)], 4.5, accent);
            ink.line(&[(49.0, 41.0), (16.0, 41.0)], 4.5, accent);
            ink.line(&[(23.0, 34.0), (16.0, 41.0), (23.0, 48.0)], 4.5, accent);
        }
        Product::GrepWiz => {
            ink.line(
                &[(18.0, 17.0), (12.0, 17.0), (12.0, 47.0), (18.0, 47.0)],
                4.0,
                accent,
            );
            ink.line(
                &[(46.0, 17.0), (52.0, 17.0), (52.0, 47.0), (46.0, 47.0)],
                4.0,
                accent,
            );
            ink.line(&[(22.0, 25.0), (42.0, 25.0)], 3.5, accent);
            ink.line(&[(22.0, 33.0), (35.0, 33.0)], 3.5, accent);
            ink.line(&[(22.0, 41.0), (39.0, 41.0)], 3.5, accent);
        }
        Product::HashWiz => {
            ink.line(&[(28.0, 15.0), (21.0, 49.0)], 4.0, accent);
            ink.line(&[(43.0, 15.0), (36.0, 49.0)], 4.0, accent);
            ink.line(&[(16.0, 26.0), (50.0, 26.0)], 4.0, accent);
            ink.line(&[(14.0, 38.0), (48.0, 38.0)], 4.0, accent);
        }
        Product::WatchWiz => {
            ink.line(
                &[
                    (10.0, 32.0),
                    (21.0, 32.0),
                    (27.0, 19.0),
                    (35.0, 46.0),
                    (42.0, 31.0),
                    (54.0, 31.0),
                ],
                4.0,
                accent,
            );
        }
        Product::BenchWiz => {
            ink.line(&[(13.0, 16.0), (13.0, 49.0), (53.0, 49.0)], 3.5, accent);
            ink.fill(20.0, 34.0, 7.0, 10.0, 2.0, accent);
            ink.fill(31.0, 26.0, 7.0, 18.0, 2.0, accent);
            ink.fill(42.0, 17.0, 7.0, 27.0, 2.0, accent);
        }
        Product::DocWiz => {
            ink.line(
                &[
                    (32.0, 21.0),
                    (23.0, 16.0),
                    (12.0, 16.0),
                    (12.0, 45.0),
                    (23.0, 45.0),
                    (32.0, 50.0),
                ],
                4.0,
                accent,
            );
            ink.line(
                &[
                    (32.0, 21.0),
                    (41.0, 16.0),
                    (52.0, 16.0),
                    (52.0, 45.0),
                    (41.0, 45.0),
                    (32.0, 50.0),
                    (32.0, 21.0),
                ],
                4.0,
                accent,
            );
            ink.line(&[(19.0, 28.0), (24.0, 28.0)], 3.0, accent);
            ink.line(&[(40.0, 28.0), (45.0, 28.0)], 3.0, accent);
        }
    }
}

/// Tile fill and border of each site mark, measured from its SVG or PNG.
const fn tile(product: Product) -> (Color32, Option<Color32>) {
    match product {
        Product::SpaceWiz => (hex(0x141b22), None),
        Product::SearchWiz => (hex(0x1e242f), None),
        Product::CopyWiz => (hex(0x1d1710), None),
        Product::ZipWiz => (hex(0x0e1a20), Some(hex(0x376a62))),
        Product::McpWiz => (hex(0x111c2c), Some(hex(0x39557f))),
        Product::CoreWiz => (hex(0x202d43), Some(hex(0x82c9ff))),
        Product::StartWiz => (hex(0x3c3724), Some(hex(0xf7d56f))),
        Product::DiskWiz
        | Product::ApiWiz
        | Product::GrepWiz
        | Product::HashWiz
        | Product::WatchWiz
        | Product::BenchWiz
        | Product::DocWiz => {
            let palette = product.palette();
            (palette.panel, Some(palette.line))
        }
    }
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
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
