//! Product artwork from the DesignWiz SVGs, rasterized at 2x the standard header size.
//! Only the marks shown in this egui context allocate textures.

use egui::{Color32, Painter, Pos2, Rect, Response, Sense, TextureHandle, Ui, Vec2};

use crate::palette::Product;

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
    let ctx = painter.ctx();
    let id = egui::Id::new(("wiz-ui.product-mark", product));
    let cached = ctx.data(|data| data.get_temp::<TextureHandle>(id));
    let texture = cached.unwrap_or_else(|| {
        let image = egui::ColorImage::from_rgba_unmultiplied([64, 64], pixels(product));
        let handle = ctx.load_texture(product.name(), image, egui::TextureOptions::LINEAR);
        ctx.data_mut(|data| data.insert_temp(id, handle.clone()));
        handle
    });
    let side = rect.width().min(rect.height());
    painter.image(
        texture.id(),
        Rect::from_center_size(rect.center(), Vec2::splat(side)),
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
}

fn pixels(product: Product) -> &'static [u8; 64 * 64 * 4] {
    match product {
        Product::ApiWiz => include_bytes!("marks/apiwiz.rgba"),
        Product::BenchWiz => include_bytes!("marks/benchwiz.rgba"),
        Product::CopyWiz => include_bytes!("marks/copywiz.rgba"),
        Product::ShellWiz => include_bytes!("marks/shellwiz.rgba"),
        Product::CoreWiz => include_bytes!("marks/corewiz.rgba"),
        Product::DiskWiz => include_bytes!("marks/diskwiz.rgba"),
        Product::DocWiz => include_bytes!("marks/docwiz.rgba"),
        Product::GrepWiz => include_bytes!("marks/grepwiz.rgba"),
        Product::HashWiz => include_bytes!("marks/hashwiz.rgba"),
        Product::McpWiz => include_bytes!("marks/mcpwiz.rgba"),
        Product::SearchWiz => include_bytes!("marks/searchwiz.rgba"),
        Product::FileWiz => include_bytes!("marks/filewiz.rgba"),
        Product::SpaceWiz => include_bytes!("marks/spacewiz.rgba"),
        Product::KeyWiz => include_bytes!("marks/keywiz.rgba"),
        Product::StartWiz => include_bytes!("marks/startwiz.rgba"),
        Product::WatchWiz => include_bytes!("marks/watchwiz.rgba"),
        Product::ZipWiz => include_bytes!("marks/zipwiz.rgba"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_marks_are_distinct_with_transparent_corners() {
        for (index, product) in Product::ALL.into_iter().enumerate() {
            let rgba = pixels(product);
            assert_eq!(rgba[3], 0);
            assert!(rgba.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
            for other in &Product::ALL[..index] {
                assert_ne!(rgba.as_slice(), pixels(*other).as_slice());
            }
        }
    }
}
