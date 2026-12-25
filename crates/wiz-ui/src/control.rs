//! Sizes and drawing that several controls share.

use std::sync::Arc;

use egui::{
    Color32, CornerRadius, Galley, Painter, Rect, Stroke, StrokeKind, Ui,
    text::{LayoutJob, TextWrapping},
};

use crate::palette::{Palette, blend};

/// Corner radius of a control.
pub(crate) const RADIUS: u8 = 7;
/// Corner radius of what holds controls, as `settings_card` has it.
pub(crate) const PANEL_RADIUS: u8 = 9;
/// Space before an icon in a control.
pub(crate) const ICON_PADDING: f32 = 10.0;

/// The outline around the control that has the keyboard.
pub(crate) fn focus_ring(painter: &Painter, rect: Rect, palette: &Palette) {
    painter.rect_stroke(
        rect.expand(1.0),
        CornerRadius::same(RADIUS + 1),
        Stroke::new(1.5_f32, palette.accent),
        StrokeKind::Outside,
    );
}

/// Text and icons of a control that is off.
pub(crate) fn faded(palette: &Palette) -> Color32 {
    blend(palette.muted, palette.panel, 0.45)
}

/// One line that ends in an ellipsis when `width` is too short for it. It is
/// painted in the color given to the painter.
pub(crate) fn line(ui: &Ui, text: &str, size: f32, weight: f32, width: f32) -> Arc<Galley> {
    let font = crate::fonts::font(ui.ctx(), size, weight);
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, Color32::PLACEHOLDER);
    job.wrap = TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

#[cfg(test)]
pub(crate) mod testing {
    use egui::{
        Context, Event, FullOutput, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Ui,
        accesskit, pos2, vec2,
    };

    pub const SCREEN: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(600.0, 400.0));

    /// A context as an app has it, with animations off.
    pub fn context() -> Context {
        let context = Context::default();
        crate::configure_product_local(&context, crate::Product::CoreWiz);
        context.all_styles_mut(|style| style.animation_time = 0.0);
        context.enable_accesskit();
        context
    }

    pub fn frame_at<R>(
        context: &Context,
        time: Option<f64>,
        events: Vec<Event>,
        mut draw: impl FnMut(&mut Ui) -> R,
    ) -> (R, FullOutput) {
        let mut result = None;
        let input = RawInput {
            screen_rect: Some(SCREEN),
            time,
            events,
            ..RawInput::default()
        };
        let output = context.run_ui(input, |ui| result = Some(draw(ui)));
        (result.expect("one frame"), output)
    }

    pub fn frame<R>(context: &Context, events: Vec<Event>, draw: impl FnMut(&mut Ui) -> R) -> R {
        frame_at(context, None, events, draw).0
    }

    /// Whether a few quiet frames end without another one being asked for.
    pub fn rests(context: &Context, mut draw: impl FnMut(&mut Ui)) -> bool {
        for _ in 0..4 {
            frame(context, vec![], &mut draw);
        }
        let output = frame_at(context, None, vec![], draw).1;
        !output.viewport_output[&egui::ViewportId::ROOT]
            .repaint_delay
            .is_zero()
    }

    pub fn button(at: Pos2, pressed: bool) -> Vec<Event> {
        vec![
            Event::PointerMoved(at),
            Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]
    }

    /// Press in one frame, release in the next. Returns what the second drew.
    pub fn click<R>(context: &Context, at: Pos2, mut draw: impl FnMut(&mut Ui) -> R) -> R {
        frame(context, vec![egui::Event::PointerMoved(at)], &mut draw);
        frame(context, button(at, true), &mut draw);
        frame(context, button(at, false), draw)
    }

    pub fn key(key: Key) -> Vec<Event> {
        [true, false]
            .map(|pressed| Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            })
            .to_vec()
    }

    /// A narrow strip, to see that a control keeps inside it.
    pub fn narrow<R>(ui: &mut Ui, width: f32, draw: impl FnOnce(&mut Ui) -> R) -> R {
        ui.allocate_ui(vec2(width, ui.available_height()), |ui| {
            ui.set_max_width(width);
            draw(ui)
        })
        .inner
    }

    pub fn node(output: &FullOutput, label: &str) -> accesskit::Node {
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .expect("accessibility is on")
            .nodes
            .iter()
            .find_map(|(_, node)| {
                (node.label() == Some(label) || node.value() == Some(label)).then(|| node.clone())
            })
            .unwrap_or_else(|| panic!("no node called {label}"))
    }
}
