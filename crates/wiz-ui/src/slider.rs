//! A slider that shows its whole length, with the chosen part in colour.

use std::ops::RangeInclusive;

use egui::{
    Color32, CornerRadius, DragValue, Layout, Rect, Response, SliderClamping, Stroke, Ui, Widget,
    emath::{Numeric, smart_aim::best_in_range_f64},
    lerp, pos2, remap_clamp, vec2,
};

use crate::{CONTROL_HEIGHT, motion, motion::Speed, palette::blend};

const RAIL: f32 = 6.0;
const KNOB: f32 = 8.0;
const FIELD: f32 = 68.0;

/// Drag it, click on it, or use the arrow keys.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let mut volume = 40;
/// ui.add(wiz_ui::Slider::new(&mut volume, 0..=100).unit(" %"));
/// # });
/// ```
#[must_use = "Add it with `ui.add`"]
pub struct Slider<'a> {
    value: Box<dyn FnMut(Option<f64>) -> f64 + 'a>,
    range: RangeInclusive<f64>,
    step: f64,
    decimals: usize,
    origin: Option<f64>,
    width: Option<f32>,
    unit: Option<&'a str>,
}

impl<'a> Slider<'a> {
    /// A value outside the range stays as it is until it is changed.
    pub fn new<N: Numeric>(value: &'a mut N, range: RangeInclusive<N>) -> Self {
        Self {
            value: Box::new(move |new| {
                if let Some(new) = new {
                    *value = N::from_f64(new);
                }
                value.to_f64()
            }),
            range: range.start().to_f64()..=range.end().to_f64(),
            step: if N::INTEGRAL { 1.0 } else { 0.0 },
            decimals: if N::INTEGRAL { 0 } else { 2 },
            origin: None,
            width: None,
            unit: None,
        }
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self.decimals = (0..4)
            .find(|&decimals| {
                let whole = step * 10f64.powi(decimals);
                (whole - whole.round()).abs() < 1e-6
            })
            .unwrap_or(4) as usize;
        self
    }

    /// Where the coloured part begins. The start of the slider without this.
    pub fn origin(mut self, value: f64) -> Self {
        self.origin = Some(value);
        self
    }

    /// The length. The width that is there, up to 220 points, without this.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Adds a field with the value, where it can also be typed.
    pub fn unit(mut self, unit: &'a str) -> Self {
        self.unit = Some(unit);
        self
    }

    /// The slider without the field. `rect.height()` sets how far egui keeps
    /// the knob from both ends.
    fn rail(&self, ui: &mut Ui, value: &mut f64, width: f32) -> Response {
        // egui takes care of the pointer, the keys and screen readers. Its own
        // drawing has one colour for both the track and the resting knob.
        let mut response = ui
            .scope(|ui| {
                ui.spacing_mut().slider_width = width;
                let widgets = &mut ui.visuals_mut().widgets;
                for state in [
                    &mut widgets.noninteractive,
                    &mut widgets.inactive,
                    &mut widgets.hovered,
                    &mut widgets.active,
                ] {
                    state.bg_fill = Color32::TRANSPARENT;
                    state.fg_stroke = Stroke::NONE;
                }
                let slider = egui::Slider::new(value, self.range.clone())
                    .show_value(false)
                    .trailing_fill(false)
                    .handle_shape(egui::style::HandleShape::Circle)
                    .clamping(SliderClamping::Edits)
                    .smart_aim(self.step == 0.0);
                ui.add(if self.step > 0.0 {
                    slider.step_by(self.step)
                } else {
                    slider
                })
            })
            .inner;
        if let Some(new) = self.tapped(ui, &response)
            && new != *value
        {
            *value = new;
            response.mark_changed();
        }
        if ui.is_rect_visible(response.rect) {
            self.paint(ui, &response, *value);
        }
        response
    }

    /// The value under a tap that began and ended since the last frame, as on
    /// a touchpad. egui only looks where a button is still down.
    fn tapped(&self, ui: &Ui, response: &Response) -> Option<f64> {
        if !response.enabled() || !response.contains_pointer() {
            return None;
        }
        let at = ui.input(|input| {
            let pointer = &input.pointer;
            let whole = pointer.primary_pressed() && pointer.primary_released();
            (whole && !pointer.primary_down()).then(|| pointer.interact_pos())
        })??;
        let inside = response.rect.x_range().shrink(response.rect.height() / 2.5);
        let (start, end) = (*self.range.start(), *self.range.end());
        let inside = f64::from(inside.min)..=f64::from(inside.max);
        let value = |x| remap_clamp(f64::from(x), inside.clone(), start..=end);
        if self.step == 0.0 {
            let near = ui.input(|input| input.aim_radius());
            return Some(best_in_range_f64(value(at.x - near), value(at.x + near)));
        }
        let steps = ((value(at.x) - start) / self.step).round();
        Some((start + steps * self.step).clamp(start.min(end), start.max(end)))
    }

    fn paint(&self, ui: &Ui, response: &Response, value: f64) {
        let palette = crate::palette(ui.ctx());
        let rect = response.rect;
        let inside = rect.x_range().shrink(rect.height() / 2.5);
        let length = self.range.end() - self.range.start();
        let x = |value: f64| {
            let part = if length != 0.0 {
                (value - self.range.start()) / length
            } else {
                0.0
            };
            lerp(inside.min..=inside.max, part.clamp(0.0, 1.0) as f32)
        };
        // The knob follows the pointer at once and glides after a key or click.
        let speed = if response.dragged() || response.drag_stopped() {
            Speed::None
        } else {
            Speed::Small
        };
        let knob = motion::number(ui.ctx(), response.id, x(value), speed);
        let middle = rect.center().y;
        let bar = |from: f32, to: f32| {
            Rect::from_min_max(
                pos2(from, middle - RAIL / 2.0),
                pos2(to, middle + RAIL / 2.0),
            )
        };
        let round = CornerRadius::same((RAIL / 2.0) as u8);
        let painter = ui.painter();
        let (left, right) = (inside.min - KNOB, inside.max + KNOB);
        let track = blend(palette.line, palette.muted, 0.45);
        painter.rect_filled(bar(left, right), round, track);
        let enabled = response.enabled();
        let accent = if enabled {
            palette.accent
        } else {
            palette.muted
        };
        let filled = match self.origin {
            None => bar(left, knob),
            Some(origin) => {
                let origin = x(origin);
                // Shows the place to go back to.
                let mark = Rect::from_center_size(pos2(origin, middle), vec2(2.0, RAIL + 8.0));
                painter.rect_filled(mark, 1, track);
                bar(origin.min(knob), origin.max(knob))
            }
        };
        painter.rect_filled(filled, round, accent);

        let center = pos2(knob, middle);
        let held = enabled && response.is_pointer_button_down_on();
        let near = enabled && (held || response.hovered() || response.has_focus());
        let glow = motion::shown(ui.ctx(), response.id.with("glow"), near, Speed::Small);
        if glow > 0.0 {
            let strength = if held { 0.36 } else { 0.24 };
            painter.circle_filled(
                center,
                KNOB + 5.0 * glow,
                palette.accent.gamma_multiply(strength * glow),
            );
        }
        // The gap keeps the knob apart from the track.
        painter.circle_filled(center, KNOB + 1.5, palette.bg);
        painter.circle_filled(
            center,
            KNOB,
            if enabled { palette.text } else { palette.muted },
        );
        if response.has_focus() {
            painter.circle_stroke(center, KNOB + 3.0, Stroke::new(1.35_f32, palette.accent));
        }
    }
}

impl Slider<'_> {
    /// How wide the box is, so that its longest number fits in it.
    fn field(&self, ui: &Ui, unit: &str) -> f32 {
        let font = ui.style().drag_value_text_style.resolve(ui.style());
        let wide = |end: f64| {
            let decimals = self.decimals..=self.decimals;
            let text = ui.style().number_formatter.format(end, decimals);
            let text = format!("{text}{unit}");
            let line = ui
                .painter()
                .layout_no_wrap(text, font.clone(), Color32::PLACEHOLDER);
            line.size().x
        };
        let longest = wide(*self.range.start()).max(wide(*self.range.end()));
        (longest + 2.0 * ui.spacing().button_padding.x)
            .ceil()
            .max(FIELD)
    }
}

impl Widget for Slider<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let old = (self.value)(None);
        let mut value = old;
        let gap = ui.spacing().item_spacing.x;
        let number_width = self.unit.map_or(0.0, |unit| self.field(ui, unit));
        let field = if self.unit.is_some() {
            number_width + gap
        } else {
            0.0
        };
        let width = self
            .width
            .unwrap_or_else(|| (ui.available_width() - field).min(220.0))
            .max(4.0 * KNOB);
        let response = match self.unit {
            None => self.rail(ui, &mut value, width),
            // From left to right, also in a row that starts from the right.
            Some(unit) => {
                let size = vec2(width + field, CONTROL_HEIGHT);
                let layout = Layout::left_to_right(egui::Align::Center);
                ui.allocate_ui_with_layout(size, layout, |ui| {
                    let rail = self.rail(ui, &mut value, width);
                    let decimals = self.decimals..=self.decimals;
                    let shown = ui.style().number_formatter.format(value, decimals);
                    let number = DragValue::new(&mut value)
                        .range(self.range.clone())
                        .clamp_existing_to_range(false)
                        // The arrow keys move by this much.
                        .speed(if self.step > 0.0 { self.step } else { 0.01 })
                        .fixed_decimals(self.decimals)
                        .suffix(unit)
                        // A half-typed number is not a value yet, and a number
                        // that was only passed with Tab keeps its hidden digits.
                        .update_while_editing(false)
                        .custom_parser(move |text| {
                            let text = text.replace('\u{2212}', "-");
                            if text == shown.replace('\u{2212}', "-") {
                                return None;
                            }
                            text.split_whitespace().collect::<String>().parse().ok()
                        });
                    let number = ui.add_sized([number_width, CONTROL_HEIGHT], number);
                    // The one that is used decides which has the focus.
                    if number.has_focus() || number.lost_focus() {
                        number.union(rail)
                    } else {
                        rail.union(number)
                    }
                })
                .inner
            }
        };
        if value != old {
            let (start, end) = (*self.range.start(), *self.range.end());
            if self.step > 0.0 {
                value = start + ((value - start) / self.step).round() * self.step;
            }
            (self.value)(Some(value.clamp(start.min(end), start.max(end))));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Shape};

    fn context() -> Context {
        let context = Context::default();
        crate::configure_product_local(&context, crate::Product::CoreWiz);
        context.all_styles_mut(|style| style.animation_time = 0.0);
        context
    }

    fn frame(context: &Context, events: Vec<Event>, slider: Slider) -> (Response, Vec<Shape>) {
        let mut response = None;
        let mut slider = Some(slider);
        let output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 100.0))),
                events,
                ..RawInput::default()
            },
            |ui| {
                response = slider
                    .take()
                    .map(|slider| ui.add(slider))
                    .or(response.take())
            },
        );
        let shapes = output.shapes.into_iter().map(|shape| shape.shape).collect();
        (response.unwrap(), shapes)
    }

    fn press(at: Pos2, pressed: bool) -> Vec<Event> {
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

    /// The coloured rectangles that are as high as the track.
    fn bars(shapes: &[Shape]) -> Vec<(Rect, Color32)> {
        let bars = shapes.iter().filter_map(|shape| match shape {
            Shape::Rect(bar) if (bar.rect.height() - RAIL).abs() < 0.1 => {
                Some((bar.rect, bar.fill))
            }
            _ => None,
        });
        bars.collect()
    }

    fn knob(shapes: &[Shape]) -> f32 {
        let found = shapes.iter().find_map(|shape| match shape {
            Shape::Circle(circle) if circle.radius == KNOB => Some(circle.center.x),
            _ => None,
        });
        found.expect("a knob")
    }

    #[test]
    fn a_long_number_does_not_push_the_slider_out_of_its_row() {
        let context = context();
        let mut widths = Vec::new();
        for (end, now) in [(100, 100), (65536, 1024), (65536, 65536)] {
            let _ = context.run_ui(RawInput::default(), |ui| {
                let mut value = now;
                let slider = Slider::new(&mut value, 0..=end).width(144.0).unit(" MB");
                let layout = Layout::right_to_left(egui::Align::Center);
                let row = ui.allocate_ui_with_layout(vec2(400.0, 40.0), layout, |ui| {
                    ui.add(slider);
                });
                widths.push((row.response.rect.width(), row.response.rect.right()));
            });
        }
        assert_eq!(widths[0].1, widths[1].1);
        assert_eq!(widths[1], widths[2], "the same at every value");
    }

    #[test]
    fn the_whole_length_shows_at_every_value() {
        let context = context();
        let palette = crate::palette(&context);
        for value in [0, 1, 50, 100] {
            let mut value = value;
            let (response, shapes) = frame(
                &context,
                vec![],
                Slider::new(&mut value, 0..=100).width(200.0),
            );
            let [(track, color), (filled, accent)] = bars(&shapes)[..] else {
                panic!("a track and a filled part");
            };
            assert!((track.width() - response.rect.width()).abs() < 12.0);
            for behind in [palette.bg, palette.panel, palette.surface] {
                assert_ne!(color, behind);
            }
            assert_eq!(accent, palette.accent);
            assert_eq!(filled.left(), track.left());
            assert!((filled.right() - knob(&shapes)).abs() < 0.1);
            assert!(knob(&shapes) - KNOB >= track.left() - 0.1);
            assert!(knob(&shapes) + KNOB <= track.right() + 0.1);
        }
    }

    #[test]
    fn the_knob_is_where_the_pointer_is() {
        let context = context();
        let mut value = 0;
        let (response, _) = frame(&context, vec![], Slider::new(&mut value, 0..=1000));
        for part in [0.25, 0.5, 0.8] {
            let at = response.rect.lerp_inside(vec2(part, 0.5));
            let (moved, shapes) =
                frame(&context, press(at, true), Slider::new(&mut value, 0..=1000));
            assert!(moved.changed());
            assert!((knob(&shapes) - at.x).abs() < 1.0);
            frame(
                &context,
                press(at, false),
                Slider::new(&mut value, 0..=1000),
            );
        }
        // The knob stops before both ends, so this is a little more than 800.
        assert!((820..=850).contains(&value), "{value}");
    }

    #[test]
    fn a_tap_within_one_frame_moves_the_knob() {
        let context = context();
        let mut value = 0;
        let (response, _) = frame(&context, vec![], Slider::new(&mut value, 0..=1000));
        let at = response.rect.lerp_inside(vec2(0.8, 0.5));
        let tap = |at| [press(at, true), press(at, false)].concat();
        let (tapped, shapes) = frame(&context, tap(at), Slider::new(&mut value, 0..=1000));
        assert!(tapped.changed() && !tapped.dragged());
        assert!((knob(&shapes) - at.x).abs() < 1.0);
        let tapped = value;
        // A slow press at the same place is no other value.
        for pressed in [true, false] {
            frame(
                &context,
                press(at, pressed),
                Slider::new(&mut value, 0..=1000),
            );
        }
        assert_eq!(value, tapped);
        // In steps, backwards, and beside the slider.
        let mut coarse = 0.0;
        let slider = Slider::new(&mut coarse, 10.0..=0.0).step(2.5);
        frame(&context, tap(at), slider);
        assert_eq!(coarse, 2.5);
        let beside = response.rect.right_bottom() + vec2(20.0, 20.0);
        let (missed, _) = frame(&context, tap(beside), Slider::new(&mut value, 0..=1000));
        assert!(!missed.changed());
    }

    #[test]
    fn arrow_keys_move_by_one_step() {
        let context = context();
        let mut value = 20.0;
        fn make(value: &mut f64) -> Slider<'_> {
            Slider::new(value, 0.0..=100.0).step(5.0)
        }
        frame(&context, vec![], make(&mut value)).0.request_focus();
        frame(&context, vec![], make(&mut value));
        let right = Event::Key {
            key: Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        frame(&context, vec![right], make(&mut value));
        assert_eq!(value, 25.0);
    }

    fn key(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    /// A slider from 0 to 100 with a field, and every value it was given.
    fn logged(log: &Rc<RefCell<Vec<f64>>>, step: f64) -> Slider<'static> {
        let log = log.clone();
        Slider {
            value: Box::new(move |new| {
                let mut log = log.borrow_mut();
                log.extend(new);
                log[log.len() - 1]
            }),
            range: 0.0..=100.0,
            step,
            decimals: 0,
            origin: None,
            width: None,
            unit: Some(" %"),
        }
    }

    /// Clicks in the field, so that it has the focus.
    fn edit(context: &Context, log: &Rc<RefCell<Vec<f64>>>, step: f64) {
        let response = frame(context, vec![], logged(log, step)).0;
        let at = response.rect.right_center() - vec2(FIELD / 2.0, 0.0);
        frame(context, press(at, true), logged(log, step));
        frame(context, press(at, false), logged(log, step));
        let field = frame(context, vec![], logged(log, step)).0;
        assert!(field.has_focus());
    }

    #[test]
    fn the_field_takes_steps_with_the_keys_and_whole_numbers_when_typing() {
        let context = context();
        let log = Rc::new(RefCell::new(vec![40.0]));
        edit(&context, &log, 5.0);
        frame(&context, vec![key(Key::ArrowUp)], logged(&log, 5.0));
        assert_eq!(*log.borrow(), [40.0, 45.0]);
        for typed in ["1", "0", "0"] {
            frame(&context, vec![Event::Text(typed.into())], logged(&log, 5.0));
        }
        assert_eq!(log.borrow().len(), 2, "{log:?}");
        frame(&context, vec![key(Key::Enter)], logged(&log, 5.0));
        frame(&context, vec![], logged(&log, 5.0));
        assert_eq!(*log.borrow(), [40.0, 45.0, 100.0]);
    }

    #[test]
    fn passing_the_field_with_tab_changes_nothing() {
        let context = context();
        for value in [40.333, 150.0] {
            let log = Rc::new(RefCell::new(vec![value]));
            edit(&context, &log, 0.0);
            frame(&context, vec![key(Key::Tab)], logged(&log, 0.0));
            frame(&context, vec![], logged(&log, 0.0));
            assert_eq!(*log.borrow(), [value]);
            context.memory_mut(|memory| memory.stop_text_input());
        }
    }

    #[test]
    fn a_range_may_run_backwards() {
        let context = context();
        let mut value = 40;
        let (response, _) = frame(
            &context,
            vec![],
            Slider::new(&mut value, RangeInclusive::new(100, 0)),
        );
        let at = response.rect.lerp_inside(vec2(0.25, 0.5));
        let (_, shapes) = frame(
            &context,
            press(at, true),
            Slider::new(&mut value, RangeInclusive::new(100, 0)),
        );
        assert!((70..=80).contains(&value), "{value}");
        assert!((knob(&shapes) - at.x).abs() < 2.0);
    }

    #[test]
    fn a_value_outside_the_range_is_only_changed_by_the_person() {
        let context = context();
        let mut value = 150;
        let (response, _) = frame(
            &context,
            vec![],
            Slider::new(&mut value, 0..=100).unit(" %"),
        );
        assert!(!response.changed());
        assert_eq!(value, 150);
    }

    #[test]
    fn a_balance_is_filled_from_the_middle() {
        let context = context();
        let mut value = -50;
        let slider = Slider::new(&mut value, -100..=100).origin(0.0);
        let shapes = frame(&context, vec![], slider).1;
        let [(track, _), (filled, _)] = bars(&shapes)[..] else {
            panic!("a track and a filled part");
        };
        assert!((filled.right() - track.center().x).abs() < 0.1);
        assert!((filled.left() - knob(&shapes)).abs() < 0.1);
    }

    #[test]
    fn decimals_follow_the_step() {
        let mut value = 0.0;
        let decimals = |step| Slider::new(&mut value, 0.0..=1.0).step(step).decimals;
        assert_eq!([1.0, 0.5, 0.05].map(decimals), [0, 1, 2]);
    }
}
