//! Short, quiet movement.
//!
//! Every length follows [`egui::Style::animation_time`], so setting that to
//! zero stops all of it at once. [`crate::theme::write_animations`] keeps the
//! person's choice for every Wiz app.

use std::hash::Hash;

use egui::{Context, Id, Ui, Vec2, emath::TSTransform};

/// The length of an animation unless the person turned them off.
pub const LENGTH: f32 = 0.09;

/// How far something has come in, from 0 to 1. It starts over whenever `key`
/// changes. What is there from the start does not move.
pub fn enter(context: &Context, id: impl Hash, key: impl Hash) -> f32 {
    let id = Id::new("wiz_motion").with(id);
    let key = Id::new(key);
    let (now, frame) = context.input(|input| (input.time, input.predicted_dt));
    let since = context.data_mut(|data| {
        let entry = data.get_temp_mut_or_insert_with(id, || (key, f64::NEG_INFINITY));
        if entry.0 != key {
            *entry = (key, now);
        }
        entry.1
    });
    let length = 2.0 * context.global_style().animation_time;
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
        let context = Context::default();
        assert_eq!(at(&context, 0.0, 1), 1.0);
        let start = at(&context, 1.0, 2);
        assert!(start < 0.6, "{start}");
        assert!(at(&context, 1.05, 2) > start);
        assert_eq!(at(&context, 2.0, 2), 1.0);
        assert!(at(&context, 3.0, 1) < 1.0);
    }

    #[test]
    fn nothing_moves_when_animations_are_off() {
        let context = Context::default();
        context.global_style_mut(|style| style.animation_time = 0.0);
        assert_eq!(at(&context, 0.0, 1), 1.0);
        assert_eq!(at(&context, 1.0, 2), 1.0);
    }
}
