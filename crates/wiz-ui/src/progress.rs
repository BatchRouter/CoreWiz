//! How far something is. The bar for a known part is [`crate::transfer::bar`].

use egui::{Rect, Response, Sense, Ui, WidgetInfo, WidgetType, pos2, vec2};

use crate::{control, motion, palette::blend, transfer};

/// As high as [`transfer::bar`].
const HEIGHT: f32 = 8.0;

fn part_of(part: f32) -> f32 {
    if part.is_finite() {
        part.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn describe(ui: &Ui, response: &Response, text: &str, part: Option<f32>) {
    response
        .widget_info(|| WidgetInfo::labeled(WidgetType::ProgressIndicator, ui.is_enabled(), text));
    if let Some(part) = part {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(100.0);
            node.set_numeric_value((f64::from(part) * 100.0).round());
        });
    }
}

/// A bar that is filled to `part`, from 0 to 1. `label` is what screen readers
/// call it.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// wiz_ui::progress(ui, "Copying photos", 0.4);
/// # });
/// ```
pub fn progress(ui: &mut Ui, label: &str, part: f32) -> Response {
    let part = part_of(part);
    let response = transfer::bar(ui, part, ui.is_enabled());
    describe(ui, &response, label, Some(part));
    response
}

/// A bar that stopped at `part` because something failed.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// wiz_ui::progress_failed(ui, "Copying stopped", 0.4);
/// # });
/// ```
pub fn progress_failed(ui: &mut Ui, label: &str, part: f32) -> Response {
    let part = part_of(part);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    let palette = crate::palette(ui.ctx());
    let red = crate::palette::DANGER;
    ui.painter()
        .rect_filled(rect, HEIGHT / 2.0, blend(palette.surface, red, 0.2));
    if part > 0.0 {
        let mut full = rect;
        full.set_width((rect.width() * part).max(rect.height()));
        ui.painter().rect_filled(full, HEIGHT / 2.0, red);
    }
    describe(ui, &response, label, Some(part));
    response
}

/// A bar for work whose end is not known. It stands still when animations are
/// off.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// wiz_ui::working(ui, "Looking for updates");
/// # });
/// ```
pub fn working(ui: &mut Ui, label: &str) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    describe(ui, &response, label, None);
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let palette = crate::palette(ui.ctx());
    let moving = motion::on(ui.ctx()) && ui.is_enabled();
    let place = if moving {
        let phase = ui.input(|input| input.time).rem_euclid(2.4) / 2.4;
        (1.0 - (phase * std::f64::consts::TAU).cos()) as f32 * 0.5
    } else {
        0.5
    };
    let width = rect.width() * 0.25;
    let marker = Rect::from_min_size(
        pos2(rect.left() + place * (rect.width() - width), rect.top()),
        vec2(width, HEIGHT),
    );
    let color = if ui.is_enabled() {
        palette.accent
    } else {
        palette.muted
    };
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        HEIGHT / 2.0,
        blend(palette.surface, palette.accent, 0.14),
    );
    painter.rect_filled(marker, HEIGHT / 2.0, color);
    if moving {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{context, frame_at, narrow, node, rests};
    use egui::{Color32, Context, Shape};

    /// The filled rectangles of one frame, without the background.
    fn bars(
        context: &Context,
        time: f64,
        mut draw: impl FnMut(&mut Ui) -> Response,
    ) -> (Response, Vec<(Rect, Color32)>) {
        let (response, output) = frame_at(context, Some(time), vec![], &mut draw);
        let bars = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                Shape::Rect(bar) if bar.rect.height() == HEIGHT => Some((bar.rect, bar.fill)),
                _ => None,
            })
            .collect();
        (response, bars)
    }

    #[test]
    fn it_is_filled_to_the_part_and_says_so() {
        let context = context();
        for (part, filled) in [(0.5, 0.5), (7.0, 1.0), (f32::NAN, 0.0)] {
            let (response, shapes) = bars(&context, 0.0, |ui| progress(ui, "Copying", part));
            let width = shapes.get(1).map_or(0.0, |bar| bar.0.width());
            assert!(
                (width - filled * response.rect.width()).abs() < 1.0,
                "{part}"
            );
        }
        let (_, output) = frame_at(&context, None, vec![], |ui| progress(ui, "Copying", 0.4));
        assert_eq!(node(&output, "Copying").numeric_value(), Some(40.0));
        let (_, failed) = bars(&context, 0.0, |ui| progress_failed(ui, "Stopped", 0.4));
        assert_eq!(failed[1].1, crate::palette::DANGER);
    }

    #[test]
    fn working_moves_only_with_animations_on() {
        let context = context();
        let draw = |ui: &mut Ui| working(ui, "Looking");
        assert_eq!(bars(&context, 0.0, draw).1, bars(&context, 0.7, draw).1);
        assert!(rests(&context, |ui| {
            working(ui, "Looking");
            progress(ui, "Copying", 0.3);
            progress_failed(ui, "Stopped", 0.3);
        }));
        context.all_styles_mut(|style| style.animation_time = motion::LENGTH);
        assert_ne!(bars(&context, 1.0, draw).1, bars(&context, 1.7, draw).1);
    }

    #[test]
    fn it_keeps_inside_a_narrow_place() {
        let context = context();
        for bar in [
            bars(&context, 0.0, |ui| {
                narrow(ui, 40.0, |ui| progress(ui, "a", 0.01))
            }),
            bars(&context, 0.0, |ui| narrow(ui, 40.0, |ui| working(ui, "b"))),
        ] {
            for (rect, _) in &bar.1 {
                assert!(rect.right() <= bar.0.rect.right() + 0.1);
            }
            assert!(bar.0.rect.width() <= 40.0);
        }
    }
}
