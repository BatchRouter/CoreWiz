//! The one look of tooltips.

use egui::{CornerRadius, Frame, Margin, Response, RichText, Stroke, Tooltip};

use crate::control::RADIUS;

/// The widest a tooltip gets.
pub const MAX_WIDTH: f32 = 280.0;
/// How long the pointer rests before one shows, in seconds.
/// [`crate::configure_product`] sets this for every tooltip of an app.
pub const DELAY: f32 = 0.35;

/// Shows `text` while the pointer rests on `response`, also when that is off.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.label("Disk");
/// wiz_ui::tooltip(response, "The disk that holds your files");
/// # });
/// ```
pub fn tooltip(response: Response, text: &str) -> Response {
    if text.is_empty() {
        return response;
    }
    let palette = crate::palette(&response.ctx);
    let frame = Frame::new()
        .fill(palette.panel)
        .stroke(Stroke::new(1.0_f32, palette.line))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::symmetric(8, 6));
    let width = MAX_WIDTH - frame.total_margin().sum().x;
    let mut tip = if response.enabled() {
        Tooltip::for_enabled(&response)
    } else {
        Tooltip::for_disabled(&response)
    };
    tip.popup = tip.popup.frame(frame);
    tip.width(width).show(|ui| {
        ui.set_max_width(width);
        let text = RichText::new(text)
            .size(crate::metrics::CAPTION)
            .color(palette.text);
        ui.add(egui::Label::new(text).wrap());
    });
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{context, frame_at, rests};
    use egui::{Event, Order, Rect, Sense, vec2};

    fn draw(ui: &mut egui::Ui, text: &str) -> Rect {
        let (rect, response) = ui.allocate_exact_size(vec2(40.0, 32.0), Sense::hover());
        tooltip(response, text);
        rect
    }

    /// The tooltip after the pointer has rested on the widget for `rest` seconds.
    fn shown(text: &str, rest: f64) -> Option<Rect> {
        let context = context();
        let at = frame_at(&context, Some(0.0), vec![], |ui| draw(ui, text))
            .0
            .center();
        let moved = vec![Event::PointerMoved(at)];
        frame_at(&context, Some(1.0), moved, |ui| draw(ui, text));
        for step in 0..3 {
            let time = 1.0 + rest + f64::from(step) * 0.02;
            frame_at(&context, Some(time), vec![], |ui| draw(ui, text));
        }
        context.memory(|memory| {
            memory
                .layer_ids()
                .filter(|layer| layer.order == Order::Tooltip)
                .find_map(|layer| memory.area_rect(layer.id))
        })
    }

    #[test]
    fn it_shows_after_a_short_rest_and_is_not_too_wide() {
        let long = "A long explanation that has to be broken into several lines ".repeat(3);
        assert_eq!(shown(&long, 0.1), None);
        let tip = shown(&long, f64::from(DELAY) + 0.05).expect("a tooltip");
        assert!(tip.width() <= MAX_WIDTH + 0.5, "{tip:?}");
        assert!(tip.width() > 200.0 && tip.height() > 40.0, "{tip:?}");
    }

    #[test]
    fn nothing_is_asked_for_at_rest() {
        let context = context();
        assert!(rests(&context, |ui| {
            draw(ui, "Help");
        }));
    }
}
