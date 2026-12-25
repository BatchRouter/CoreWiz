//! A row of tabs with a mark that glides to the chosen one.

use egui::{
    Color32, CornerRadius, EventFilter, Key, Modifiers, Rect, Response, Sense, Ui, Vec2,
    WidgetInfo, WidgetType, pos2, vec2,
};

use crate::control::{self, ICON_PADDING, RADIUS, Touch};
use crate::icons::{self, Icon};
use crate::motion::{self, Speed};
use crate::{CONTROL_HEIGHT, fonts, metrics, palette::blend};

const BETWEEN: f32 = 4.0;

/// Choose one of `tabs`. `label` names the row for screen readers. Left, Right,
/// Home and End change it while it has the focus. Where the names do not fit,
/// only the icons stay and the names are tooltips.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use wiz_ui::Icon;
/// let mut view = 0;
/// let views = [(0, Icon::List, "List"), (1, Icon::Grid, "Grid")];
/// wiz_ui::tabs(ui, "View", &mut view, &views);
/// # });
/// ```
pub fn tabs<T: PartialEq + Clone>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    tabs: &[(T, Icon, &str)],
) -> Response {
    let names: Vec<_> = tabs
        .iter()
        .map(|(_, _, name)| control::line(ui, name, metrics::BODY, fonts::LABEL, f32::INFINITY))
        .collect();
    let count = tabs.len() as f32;
    let gaps = BETWEEN * (count - 1.0).max(0.0);
    let available = ui.available_width();
    let mut widths: Vec<f32> = names
        .iter()
        .map(|name| {
            (ICON_PADDING + icons::SIZE + metrics::GAP + name.size().x + metrics::ACTION_PADDING)
                .ceil()
        })
        .collect();
    let full = widths.iter().sum::<f32>() + gaps <= available;
    if !full {
        let width = ((available - gaps) / count).clamp(0.0, CONTROL_HEIGHT);
        widths.fill(width);
    }
    let size = vec2(widths.iter().sum::<f32>() + gaps, CONTROL_HEIGHT);
    let (row, mut response) = ui.allocate_exact_size(size, Sense::focusable_noninteractive());

    let mut left = row.left();
    let segments: Vec<(Rect, Response)> = widths
        .iter()
        .enumerate()
        .map(|(index, &width)| {
            let rect = Rect::from_min_size(pos2(left, row.top()), vec2(width, CONTROL_HEIGHT));
            left += width + BETWEEN;
            let segment = ui.interact(rect, response.id.with(index), Sense::CLICK);
            (rect, segment)
        })
        .collect();

    let before = tabs.iter().position(|(tab, ..)| tab == value);
    let mut chosen = before;
    if let Some(clicked) = segments.iter().position(|(_, segment)| segment.clicked()) {
        chosen = Some(clicked);
        response.request_focus();
    }
    if response.has_focus() && !tabs.is_empty() {
        let last = tabs.len() - 1;
        ui.input_mut(|input| {
            let mut key = |key| input.consume_key(Modifiers::NONE, key);
            if key(Key::ArrowLeft) {
                chosen = Some(chosen.unwrap_or(0).saturating_sub(1));
            }
            if key(Key::ArrowRight) {
                chosen = Some(chosen.map_or(0, |at| (at + 1).min(last)));
            }
            if key(Key::Home) {
                chosen = Some(0);
            }
            if key(Key::End) {
                chosen = Some(last);
            }
        });
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                EventFilter {
                    horizontal_arrows: true,
                    ..EventFilter::default()
                },
            );
        });
    }
    if chosen != before
        && let Some((tab, ..)) = chosen.and_then(|index| tabs.get(index))
    {
        *value = tab.clone();
        response.mark_changed();
    }

    let enabled = response.enabled();
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(WidgetType::Other, enabled, label);
        info.current_text_value = chosen
            .and_then(|index| tabs.get(index))
            .map(|(_, _, name)| (*name).to_owned());
        info
    });

    let palette = crate::palette(ui.ctx());
    let mark = chosen
        .and_then(|index| segments.get(index))
        .map(|(rect, _)| {
            // Counted from the row, so that it does not lag behind when scrolling.
            let from_row = rect.translate(-row.min.to_vec2());
            motion::rect(ui.ctx(), response.id.with("mark"), from_row, Speed::Panel)
                .translate(row.min.to_vec2())
        });
    if let Some(mark) = mark {
        let fill = blend(palette.panel, palette.accent, 0.14);
        ui.painter()
            .rect_filled(mark, CornerRadius::same(RADIUS), fill);
        if response.has_focus() {
            control::focus_ring(ui.painter(), mark, &palette);
        }
    }

    for (index, ((rect, segment), (_, icon, name))) in segments.into_iter().zip(tabs).enumerate() {
        let selected = chosen == Some(index);
        segment.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, enabled, selected, *name)
        });
        let touch = Touch::of(ui, &segment, enabled && segment.hovered());
        if !selected {
            let fill = touch.color(Color32::TRANSPARENT, palette.hover, palette.active);
            ui.painter().rect_filled(rect, RADIUS, fill);
        }
        let on = motion::shown(ui.ctx(), segment.id.with("on"), selected, Speed::Panel);
        let color = if enabled {
            let rest = blend(palette.muted, palette.text, touch.near);
            blend(rest, palette.accent, on)
        } else {
            control::faded(&palette)
        };
        let before_icon = if full {
            ICON_PADDING
        } else {
            (rect.width() - icons::SIZE).max(0.0) * 0.5
        };
        let side = icons::SIZE.min(rect.width());
        let icon_rect = Rect::from_min_size(
            pos2(rect.left() + before_icon, rect.center().y - side * 0.5),
            Vec2::splat(side),
        );
        icons::paint(ui.painter(), icon_rect, *icon, color, color);
        if full && let Some(galley) = names.get(index) {
            let at = pos2(
                icon_rect.right() + metrics::GAP,
                rect.center().y - galley.size().y * 0.5,
            );
            ui.painter().galley(at, galley.clone(), color);
        } else {
            crate::tooltip(segment, name);
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{click, context, frame, frame_at, key, narrow, node, rests};
    use egui::Context;

    const TABS: [(u8, Icon, &str); 3] = [
        (0, Icon::List, "List"),
        (1, Icon::Grid, "Grid"),
        (2, Icon::Map, "Map"),
    ];

    fn draw(ui: &mut Ui, value: &mut u8) -> Response {
        tabs(ui, "View", value, &TABS)
    }

    fn send(context: &Context, value: &mut u8, pressed: Key) -> Response {
        frame(context, key(pressed), |ui| draw(ui, value))
    }

    #[test]
    fn the_keys_change_it_while_it_has_the_focus() {
        let context = context();
        let mut value = 0;
        send(&context, &mut value, Key::ArrowRight);
        assert_eq!(value, 0, "not without the focus");
        frame(&context, vec![], |ui| draw(ui, &mut value)).request_focus();
        frame(&context, vec![], |ui| draw(ui, &mut value));
        frame(&context, vec![], |ui| draw(ui, &mut value));
        assert!(send(&context, &mut value, Key::ArrowRight).changed());
        assert_eq!(value, 1);
        send(&context, &mut value, Key::End);
        send(&context, &mut value, Key::ArrowRight);
        assert_eq!(value, 2);
        send(&context, &mut value, Key::ArrowLeft);
        assert_eq!(value, 1);
        assert!(send(&context, &mut value, Key::Home).has_focus());
        assert_eq!(value, 0);
    }

    #[test]
    fn a_click_chooses_in_the_same_frame() {
        let context = context();
        let mut value = 0;
        let row = frame(&context, vec![], |ui| draw(ui, &mut value));
        let at = row.rect.right_center() - vec2(10.0, 0.0);
        let response = click(&context, at, |ui| draw(ui, &mut value));
        assert!(response.changed());
        assert_eq!(value, 2);
        assert!(response.has_focus());
    }

    #[test]
    fn a_narrow_place_keeps_only_the_icons() {
        let context = context();
        let mut value = 1;
        let wide = frame(&context, vec![], |ui| draw(ui, &mut value));
        assert!(wide.rect.width() > 3.0 * CONTROL_HEIGHT + 2.0 * BETWEEN);
        for room in [150.0, 80.0] {
            let (response, output) = frame_at(&context, None, vec![], |ui| {
                narrow(ui, room, |ui| draw(ui, &mut value))
            });
            assert!(response.rect.width() <= room + 0.1, "{room}");
            assert_eq!(
                node(&output, "Grid").toggled(),
                Some(egui::accesskit::Toggled::True)
            );
        }
    }

    #[test]
    fn off_nothing_changes_and_at_rest_it_asks_for_nothing() {
        let context = context();
        let mut value = 0;
        let mut off = |ui: &mut Ui| ui.add_enabled_ui(false, |ui| draw(ui, &mut value)).inner;
        let row = frame(&context, vec![], &mut off);
        let at = row.rect.right_center() - vec2(10.0, 0.0);
        click(&context, at, off);
        assert_eq!(value, 0);
        assert!(rests(&context, |ui| {
            draw(ui, &mut value);
        }));
        value = 2;
        assert!(
            rests(&context, |ui| {
                draw(ui, &mut value);
            }),
            "with animations off the mark is there at once"
        );
    }
}
