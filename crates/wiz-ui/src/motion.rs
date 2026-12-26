//! Short, quiet movement.
//!
//! Every length follows [`egui::Style::animation_time`], so setting that to
//! zero stops all of it at once: everything is then in its final place in the
//! same frame. [`crate::theme::write_animations`] keeps the person's choice for
//! every Wiz app.
//!
//! A movement that gets a new goal goes on from where it is. Nothing asks for
//! another frame once it has arrived, and what is there from the start does
//! not move.

use std::hash::Hash;

use egui::{
    Color32, Context, Id, Rect, Response, Ui, UiBuilder, Vec2, ViewportId, emath::TSTransform,
    pos2, style::ScrollAnimation, vec2,
};

/// The value of [`egui::Style::animation_time`] unless the person turned
/// animations off.
pub const LENGTH: f32 = 0.09;

/// How long a movement takes. What leaves is gone in two thirds of the time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speed {
    /// At once, for what follows the pointer.
    None,
    /// Marks, switches and presses: 80 ms.
    Small,
    /// Panels, menus and rows: 120 ms.
    Panel,
    /// Whole pages, and things that cross the screen: 160 ms.
    Large,
}

impl Speed {
    fn seconds(self, context: &Context) -> f32 {
        let seconds = match self {
            Self::None => 0.0,
            Self::Small => 0.08,
            Self::Panel => 0.12,
            Self::Large => 0.16,
        };
        seconds * context.global_style().animation_time / LENGTH
    }
}

/// Whether things move at all.
pub fn on(context: &Context) -> bool {
    context.global_style().animation_time > 0.0
}

/// Lets things move or not, also when a list scrolls to something by itself.
/// Cheap enough for every frame.
pub fn set(context: &Context, on: bool) {
    let still = context.data(|data| data.get_temp(still_id()).unwrap_or(false));
    let (length, scroll) = if on && !still {
        (LENGTH, ScrollAnimation::default())
    } else {
        (0.0, ScrollAnimation::none())
    };
    let style = context.global_style();
    let blink = style.visuals.text_cursor.blink && !still;
    if style.animation_time != length
        || style.scroll_animation != scroll
        || style.visuals.text_cursor.blink != blink
    {
        context.all_styles_mut(|style| {
            style.animation_time = length;
            style.scroll_animation = scroll;
            style.visuals.text_cursor.blink = blink;
        });
    }
}

/// Keeps everything still from now on, whatever the person chose, and the text
/// cursor too. [`crate::start`] does this when the processor draws the window:
/// each new picture is slow then, and movement would take the whole processor.
pub fn keep_still(context: &Context) {
    context.data_mut(|data| data.insert_temp(still_id(), true));
    set(context, false);
}

fn still_id() -> Id {
    Id::new("wiz_ui_still")
}

#[derive(Clone, Copy)]
struct Track<const N: usize> {
    from: [f32; N],
    to: [f32; N],
    start: f64,
    length: f32,
    /// Where and when it was asked for last.
    seen: (ViewportId, u64),
}

/// Moves `N` numbers to `to` together. `length` is asked for the time when a new
/// movement starts, and gets the place it starts from.
fn track<const N: usize>(
    context: &Context,
    id: Id,
    to: [f32; N],
    length: impl FnOnce([f32; N]) -> f32,
) -> [f32; N] {
    let (now, frame) = context.input(|input| (input.time, input.predicted_dt));
    let seen = (context.viewport_id(), context.cumulative_pass_nr());
    let mut track = context
        .data(|data| data.get_temp::<Track<N>>(id))
        // What was away for a while does not go on from where it was.
        .filter(|track| track.seen.0 != seen.0 || track.seen.1 + 1 >= seen.1)
        .unwrap_or(Track {
            from: to,
            to,
            start: f64::NEG_INFINITY,
            length: 0.0,
            seen,
        });
    track.seen = seen;
    let place = |track: &Track<N>| {
        let eased = progress((now - track.start) as f32 + frame, track.length);
        let value = std::array::from_fn(|n| track.from[n] + (track.to[n] - track.from[n]) * eased);
        (value, eased < 1.0)
    };
    if track.to != to {
        // The place that was shown last, without the look ahead of this frame.
        let eased = progress((now - track.start) as f32, track.length);
        let from = std::array::from_fn(|n| track.from[n] + (track.to[n] - track.from[n]) * eased);
        track = Track {
            from,
            to,
            start: now,
            length: length(from),
            seen,
        };
    }
    let (value, moving) = place(&track);
    context.data_mut(|data| data.insert_temp(id, track));
    if moving {
        context.request_repaint();
        value
    } else {
        to
    }
}

fn id(kind: &str, id: impl Hash) -> Id {
    Id::new("wiz_motion").with(kind).with(id)
}

/// A number on its way to `to`.
pub fn number(context: &Context, key: impl Hash, to: f32, speed: Speed) -> f32 {
    track(context, id("number", key), [to], |_| speed.seconds(context))[0]
}

/// A color on its way to `to`.
pub fn color(context: &Context, key: impl Hash, to: Color32, speed: Speed) -> Color32 {
    let to = to.to_array().map(f32::from);
    let [r, g, b, a] = track(context, id("color", key), to, |_| speed.seconds(context))
        .map(|part| part.round() as u8);
    Color32::from_rgba_premultiplied(r, g, b, a)
}

/// A place and a size on their way to `to`, for things that move or are
/// reshaped. Draw at the result, and let clicks count for `to`. In something
/// that scrolls or moves itself, count from its corner, or this lags behind.
pub fn rect(context: &Context, key: impl Hash, to: Rect, speed: Speed) -> Rect {
    let to = [to.min.x, to.min.y, to.max.x, to.max.y];
    let [left, top, right, bottom] =
        track(context, id("rect", key), to, |_| speed.seconds(context));
    Rect::from_min_max(pos2(left, top), pos2(right, bottom))
}

/// How much of something shows, from 0 (gone) to 1. Keep drawing it until this
/// is 0. Turning around halfway takes only half the time.
pub fn shown(context: &Context, key: impl Hash, show: bool, speed: Speed) -> f32 {
    let to = if show { 1.0 } else { 0.0 };
    let length = |from: [f32; 1]| {
        let leaving = if show { 1.0 } else { 2.0 / 3.0 };
        speed.seconds(context) * leaving * (to - from[0]).abs()
    };
    track(context, id("shown", key), [to], length)[0]
}

/// Draws `contents` while it is open, and lets the height grow and shrink so
/// that what follows moves along. `None` when nothing is shown.
pub fn height<R>(
    ui: &mut Ui,
    key: impl Hash,
    open: bool,
    contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let id = id("height", key);
    let part = shown(ui.ctx(), id, open, Speed::Panel);
    if part <= 0.0 {
        return None;
    }
    if part >= 1.0 {
        let result = ui.scope(contents);
        ui.data_mut(|data| data.insert_temp(id, result.response.rect.height()));
        return Some(result.inner);
    }
    let full = ui.data(|data| data.get_temp::<f32>(id)).unwrap_or(0.0);
    let space = ui.available_rect_before_wrap();
    let mut child = ui.new_child(UiBuilder::new().max_rect(space));
    let mut clip = ui.clip_rect();
    clip.max.y = clip.max.y.min(space.top() + full * part);
    child.set_clip_rect(clip);
    child.multiply_opacity(part);
    let result = contents(&mut child);
    let size = child.min_rect().size();
    ui.data_mut(|data| data.insert_temp(id, size.y));
    ui.allocate_space(vec2(size.x, size.y * part));
    // The gap after it comes and goes with it, so the rest does not jump.
    ui.add_space(-ui.spacing().item_spacing.y * (1.0 - part));
    Some(result)
}

/// Draws `contents` a little smaller while `response` is held down.
pub fn press<R>(ui: &mut Ui, response: &Response, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let held = response.enabled() && response.is_pointer_button_down_on();
    let to = if held { 0.92 } else { 1.0 };
    let scale = number(ui.ctx(), response.id.with("press"), to, Speed::Small);
    if scale == 1.0 {
        return contents(ui);
    }
    let center = response.rect.center().to_vec2();
    let transform = TSTransform::new(center * (1.0 - scale), scale);
    ui.with_visual_transform(transform, contents).inner
}

/// How far something has come in, from 0 to 1. It starts over whenever `key`
/// changes. What is there from the start does not move.
pub fn enter(context: &Context, id: impl Hash, key: impl Hash) -> f32 {
    let id = self::id("enter", id);
    let key = Id::new(key);
    let (now, frame) = context.input(|input| (input.time, input.predicted_dt));
    let since = context.data_mut(|data| {
        let entry = data.get_temp_mut_or_insert_with(id, || (key, f64::NEG_INFINITY));
        if entry.0 != key {
            *entry = (key, now);
        }
        entry.1
    });
    let length = Speed::Large.seconds(context);
    let progress = progress((now - since) as f32 + frame, length);
    if progress < 1.0 {
        context.request_repaint();
    }
    progress
}

/// Fast at first, then slower, so it feels immediate.
fn progress(passed: f32, length: f32) -> f32 {
    if length <= 0.0 || passed >= length {
        return 1.0;
    }
    1.0 - (1.0 - passed / length).powi(3)
}

/// Draw `contents` fading in and moving to its place from `offset` away.
/// Clicks already count for the final place.
pub fn show<R>(ui: &mut Ui, progress: f32, offset: Vec2, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let opacity = ui.opacity();
    ui.set_opacity(opacity * progress);
    let transform = TSTransform::from_translation(offset * (1.0 - progress));
    let result = ui.with_visual_transform(transform, contents).inner;
    ui.set_opacity(opacity);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::RawInput;

    fn moving() -> Context {
        let context = Context::default();
        context.global_style_mut(|style| style.animation_time = LENGTH);
        context
    }

    fn at(context: &Context, time: f64, key: u32) -> f32 {
        let input = RawInput {
            time: Some(time),
            ..Default::default()
        };
        let mut result = 0.0;
        let _ = context.run_ui(input, |ui| result = enter(ui.ctx(), "test", key));
        result
    }

    #[test]
    fn a_change_moves_in_once_and_the_first_view_does_not_move() {
        let context = moving();
        assert_eq!(at(&context, 0.0, 1), 1.0);
        let start = at(&context, 1.0, 2);
        assert!(start < 0.6, "{start}");
        assert!(at(&context, 1.05, 2) > start);
        assert_eq!(at(&context, 2.0, 2), 1.0);
        assert!(at(&context, 3.0, 1) < 1.0);
    }

    /// Runs one frame and tells whether another one was asked for.
    fn frame<R>(context: &Context, time: f64, draw: impl FnOnce(&mut Ui) -> R) -> (R, bool) {
        let input = RawInput {
            time: Some(time),
            predicted_dt: 0.0,
            ..Default::default()
        };
        let (mut draw, mut result) = (Some(draw), None);
        let output = context.run_ui(input, |ui| {
            if let Some(draw) = draw.take() {
                result = Some(draw(ui));
            }
        });
        let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        (result.expect("one frame"), delay.is_zero())
    }

    fn part(context: &Context, time: f64, show: bool) -> (f32, bool) {
        frame(context, time, |ui| {
            shown(ui.ctx(), "part", show, Speed::Panel)
        })
    }

    #[test]
    fn it_starts_moves_and_arrives_and_then_asks_for_no_more_frames() {
        let context = moving();
        // The very first frames of a context ask for another one on their own.
        for time in [0.0, 0.1, 0.2] {
            assert_eq!(part(&context, time, false).0, 0.0);
        }
        assert_eq!(part(&context, 0.9, false), (0.0, false));
        assert_eq!(part(&context, 1.0, true), (0.0, true));
        let (middle, moving) = part(&context, 1.04, true);
        assert!(middle > 0.5 && middle < 1.0 && moving, "{middle}");
        assert!(part(&context, 1.119, true).0 > middle);
        // egui itself draws one more frame after the last one that was asked for.
        assert_eq!(part(&context, 1.13, true).0, 1.0);
        assert_eq!(part(&context, 1.14, true), (1.0, false));
        assert_eq!(part(&context, 9.0, true), (1.0, false));
        // Leaving takes 80 instead of 120 ms.
        assert_eq!(part(&context, 10.0, false).0, 1.0);
        assert!(part(&context, 10.07, false).0 > 0.0);
        assert_eq!(part(&context, 10.09, false).0, 0.0);
        assert_eq!(part(&context, 10.1, false), (0.0, false));
    }

    #[test]
    fn turning_around_goes_on_from_the_same_place_and_is_shorter() {
        let context = moving();
        part(&context, 0.0, false);
        part(&context, 1.0, true);
        let (before, _) = part(&context, 1.02, true);
        let (after, _) = part(&context, 1.02, false);
        assert!((before - after).abs() < 0.001, "{before} {after}");
        assert!(part(&context, 1.04, false).0 < after);
        assert_eq!(
            part(&context, 1.02 + 0.08 * f64::from(after) + 0.001, false).0,
            0.0
        );
    }

    #[test]
    fn places_and_colors_arrive_exactly() {
        let context = moving();
        let near = Rect::from_min_size(pos2(10.3, 20.7), vec2(100.1, 50.9));
        let far = near.translate(vec2(300.0, 0.0)).expand(7.7);
        let at = |time, to| {
            frame(&context, time, |ui| {
                rect(ui.ctx(), "place", to, Speed::Large)
            })
            .0
        };
        assert_eq!(at(0.0, near), near);
        assert_eq!(at(1.0, far), near);
        let middle = at(1.05, far);
        assert!(middle.left() > near.left() && middle.left() < far.left());
        assert_eq!(at(1.2, far), far);

        let to = |time, to| frame(&context, time, |ui| color(ui.ctx(), "c", to, Speed::Small)).0;
        assert_eq!(to(2.0, Color32::BLACK), Color32::BLACK);
        assert_eq!(to(3.0, Color32::WHITE), Color32::BLACK);
        assert_eq!(to(3.1, Color32::WHITE), Color32::WHITE);
    }

    #[test]
    fn the_height_grows_and_what_follows_moves_along() {
        let context = moving();
        let below = |time, open| {
            frame(&context, time, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                let shown = height(ui, "more", open, |ui| {
                    ui.allocate_space(vec2(50.0, 100.0));
                });
                (shown.is_some(), ui.cursor().top())
            })
            .0
        };
        let (_, closed) = below(0.0, false);
        assert_eq!(below(1.0, false), (false, closed));
        below(2.0, true);
        let (_, first) = below(2.001, true);
        assert!(first < closed + 6.0, "{first} jumps from {closed}");
        let (_, growing) = below(2.05, true);
        assert!(growing > closed + 40.0 && growing < closed + 108.0);
        assert_eq!(below(2.2, true), (true, closed + 108.0));
        below(3.0, false);
        let (there, shrinking) = below(3.02, false);
        assert!(there && shrinking < closed + 108.0);
        assert_eq!(below(3.2, false), (false, closed));
    }

    #[test]
    fn what_was_away_is_in_its_new_place_when_it_comes_back() {
        let context = moving();
        assert_eq!(part(&context, 0.0, true).0, 1.0);
        frame(&context, 1.0, |_| ());
        assert_eq!(part(&context, 2.0, false).0, 0.0);
        // A frame can come long after the last one.
        assert!(part(&context, 60.0, true).0 < 0.6);
    }

    #[test]
    fn without_animations_everything_is_there_at_once() {
        let context = Context::default();
        context.global_style_mut(|style| style.animation_time = 0.0);
        for time in [0.0, 0.1, 0.2] {
            part(&context, time, false);
        }
        assert_eq!(part(&context, 1.0, true), (1.0, false));
        assert_eq!(part(&context, 1.0, false), (0.0, false));
        let jump = |to| frame(&context, 2.0, |ui| number(ui.ctx(), "n", to, Speed::Large)).0;
        assert_eq!(jump(1.0), 1.0);
        assert_eq!(jump(500.0), 500.0);
    }

    #[test]
    fn a_window_that_has_to_stay_still_does() {
        let context = Context::default();
        keep_still(&context);
        set(&context, true);
        assert!(!on(&context));
        assert!(!context.global_style().visuals.text_cursor.blink);
    }

    #[test]
    fn nothing_moves_when_animations_are_off() {
        let context = Context::default();
        context.global_style_mut(|style| style.animation_time = 0.0);
        assert_eq!(at(&context, 0.0, 1), 1.0);
        assert_eq!(at(&context, 1.0, 2), 1.0);
    }
}
