//! DesignWiz product artwork at several display densities.
//! Only the marks shown in this egui context allocate textures.

use std::io::Cursor;

use egui::{Color32, ColorImage, Painter, Pos2, Rect, Response, Sense, TextureHandle, Ui, Vec2};

use crate::palette::Product;

const RESOLUTIONS: [usize; 5] = [16, 32, 64, 128, 256];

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
    let side = rect.width().min(rect.height());
    if !side.is_finite() || side <= 0.0 {
        return;
    }

    let ctx = painter.ctx();
    let pixels = side * painter.pixels_per_point();
    let max_texture_side = ctx.input(|input| input.max_texture_side);
    let Some(resolution) = choose_resolution(pixels, max_texture_side) else {
        return;
    };
    let id = egui::Id::new(("wiz-ui.product-mark", product, resolution));
    let cached = ctx.data(|data| data.get_temp::<TextureHandle>(id));
    let Some(texture) = cached.or_else(|| {
        // Keep the correct identity with a smaller texture if decoding a tier fails.
        let image = (0..=resolution)
            .rev()
            .find_map(|index| decode(artwork(product)[index], RESOLUTIONS[index]))?;
        let texture = ctx.load_texture(product.name(), image, egui::TextureOptions::LINEAR);
        ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
        Some(texture)
    }) else {
        return;
    };
    painter.image(
        texture.id(),
        Rect::from_center_size(rect.center(), Vec2::splat(side)),
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
}

fn choose_resolution(pixels: f32, limit: usize) -> Option<usize> {
    let largest = RESOLUTIONS.iter().rposition(|&size| size <= limit)?;
    let preferred = RESOLUTIONS.partition_point(|&size| (size as f32) < pixels);
    Some(preferred.min(largest))
}

fn decode(bytes: &[u8], size: usize) -> Option<ColorImage> {
    let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().ok()?;
    let info = reader.info();
    if info.width as usize != size || info.height as usize != size {
        return None;
    }
    let mut pixels = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut pixels).ok()?;
    if frame.color_type != png::ColorType::Rgba || frame.bit_depth != png::BitDepth::Eight {
        return None;
    }
    Some(ColorImage::from_rgba_unmultiplied([size, size], &pixels))
}

fn artwork(product: Product) -> [&'static [u8]; RESOLUTIONS.len()] {
    macro_rules! assets {
        ($key:literal) => {
            [
                include_bytes!(concat!("marks/", $key, "-16.png")),
                include_bytes!(concat!("marks/", $key, "-32.png")),
                include_bytes!(concat!("marks/", $key, "-64.png")),
                include_bytes!(concat!("marks/", $key, "-128.png")),
                include_bytes!(concat!("marks/", $key, "-256.png")),
            ]
        };
    }

    match product {
        Product::ApiWiz => assets!("apiwiz"),
        Product::BenchWiz => assets!("benchwiz"),
        Product::CopyWiz => assets!("copywiz"),
        Product::ShellWiz => assets!("shellwiz"),
        Product::CoreWiz => assets!("corewiz"),
        Product::DiskWiz => assets!("diskwiz"),
        Product::DocWiz => assets!("docwiz"),
        Product::ExeWiz => assets!("exewiz"),
        Product::StoreWiz => assets!("storewiz"),
        Product::TaskWiz => assets!("taskwiz"),
        Product::BootWiz => assets!("bootwiz"),
        Product::SortWiz => assets!("sortwiz"),
        Product::LoginWiz => assets!("loginwiz"),
        Product::GrepWiz => assets!("grepwiz"),
        Product::HashWiz => assets!("hashwiz"),
        Product::McpWiz => assets!("mcpwiz"),
        Product::SearchWiz => assets!("searchwiz"),
        Product::FileWiz => assets!("filewiz"),
        Product::SpaceWiz => assets!("spacewiz"),
        Product::KeyWiz => assets!("keywiz"),
        Product::StartWiz => assets!("startwiz"),
        Product::WatchWiz => assets!("watchwiz"),
        Product::ZipWiz => assets!("zipwiz"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_marks_are_distinct_multicolor_images_at_each_resolution() {
        for (index, size) in RESOLUTIONS.into_iter().enumerate() {
            let mut seen = std::collections::HashSet::new();
            for product in Product::ALL {
                let image = decode(artwork(product)[index], size).unwrap();
                assert_eq!(image.size, [size, size]);
                let [top, bottom] = [0, (size - 1) * size];
                for corner in [top, top + size - 1, bottom, bottom + size - 1] {
                    // Lanczos downsampling can leave a few levels of ringing at 16px.
                    assert!(image.pixels[corner].a() <= 4, "{}", product.name());
                }
                let opaque_colors: std::collections::HashSet<_> = image
                    .pixels
                    .iter()
                    .filter(|pixel| pixel.a() == 255)
                    .collect();
                assert!(opaque_colors.len() > 2, "{}", product.name());
                assert!(seen.insert(image.pixels), "{}", product.name());
            }
        }
    }

    #[test]
    fn selects_smallest_sufficient_resolution_within_texture_limit() {
        let select = |pixels, limit| choose_resolution(pixels, limit).map(|i| RESOLUTIONS[i]);
        assert_eq!(select(16.0, 2048), Some(16));
        assert_eq!(select(32.0, 2048), Some(32));
        assert_eq!(select(48.0, 2048), Some(64));
        assert_eq!(select(64.0, 2048), Some(64));
        assert_eq!(select(96.0, 2048), Some(128));
        assert_eq!(select(400.0, 2048), Some(256));
        assert_eq!(select(96.0, 100), Some(64));
        assert_eq!(select(32.0, 15), None);
    }

    #[test]
    fn show_uploads_the_display_density_and_reuses_the_texture() {
        let context = egui::Context::default();
        let product = Product::CoreWiz;
        for (scale, index, expect_upload) in [(1.0, 1, true), (2.0, 2, true), (2.0, 2, false)] {
            let mut input = egui::RawInput::default();
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(scale);
            let output = context.run_ui(input, |ui| {
                assert_eq!(show(ui, product, 32.0).rect.size(), Vec2::splat(32.0));
            });
            let mark = decode(artwork(product)[index], RESOLUTIONS[index]).unwrap();
            let uploaded = output.textures_delta.set.iter().any(|(_, delta)| {
                let egui::ImageData::Color(image) = &delta.image;
                **image == mark
            });
            assert_eq!(uploaded, expect_upload, "scale {scale}");
        }
    }
}
