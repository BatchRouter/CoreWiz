//! Choices that show with a small drawing what they do.

use egui::{
    CornerRadius, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
    WidgetType, pos2, vec2,
};

use crate::control::{self, PANEL_RADIUS};
use crate::icons::{self, Icon};
use crate::{fonts, metrics};

const WIDTH: f32 = 152.0;
const NARROWEST: f32 = 96.0;
const NAME: f32 = 28.0;
const BETWEEN: f32 = 12.0;
/// The space between a picture and the outline of the chosen one.
const RIM: f32 = 3.0;

/// How tall a picture is for its width, as most screens are.
const SHAPE: f32 = 0.6;

/// Choose one of `choices`, each with a picture above its name. `draw` paints
/// the picture of a choice into the rectangle it is given. `label` names the
/// question for screen readers.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let mut left = true;
/// let sides = [(true, "Left"), (false, "Right")];
/// wiz_ui::pictures(ui, "Side", &mut left, &sides, |painter, picture, left| {
///     let half = picture.width() / 2.0;
///     let side = if *left {
///         picture.with_max_x(picture.left() + half)
///     } else {
///         picture.with_min_x(picture.left() + half)
///     };
///     painter.rect_filled(side, 4.0, egui::Color32::LIGHT_BLUE);
/// });
/// # });
/// ```
pub fn pictures<T: PartialEq + Clone>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    choices: &[(T, &str)],
    mut draw: impl FnMut(&Painter, Rect, &T),
) -> Response {
    let mut chosen = None;
    let width = width(ui.available_width(), choices.len());
    let mut response = ui
        .scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(BETWEEN);
            ui.horizontal_wrapped(|ui| {
                for (choice, name) in choices {
                    let selected = choice == value;
                    let described = format!("{label}: {name}");
                    let paint = |painter: &Painter, picture| draw(painter, picture, choice);
                    if picture(ui, width, (name, &described), selected, paint).clicked()
                        && !selected
                    {
                        chosen = Some(choice.clone());
                    }
                }
            });
        })
        .response;
    if let Some(chosen) = chosen {
        *value = chosen;
        response.mark_changed();
    }
    response
}

/// As wide as it should be, or as narrow as it takes to stay in one row.
fn width(available: f32, count: usize) -> f32 {
    let count = count.max(1) as f32;
    let each = (available - BETWEEN * (count - 1.0)) / count;
    if each >= NARROWEST {
        each.min(WIDTH)
    } else {
        NARROWEST.min(available)
    }
    .floor()
}

fn picture(
    ui: &mut Ui,
    width: f32,
    (name, described): (&str, &str),
    selected: bool,
    draw: impl FnOnce(&Painter, Rect),
) -> Response {
    let height = (width * SHAPE).round();
    let (rect, response) = ui.allocate_exact_size(vec2(width, height + NAME), Sense::click());
    let enabled = response.enabled();
    response.widget_info(|| {
        WidgetInfo::selected(WidgetType::RadioButton, enabled, selected, described)
    });
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let palette = crate::palette(ui.ctx());
    let frame = Rect::from_min_size(rect.min, vec2(width, height));
    let picture = frame.shrink(RIM);
    let painter = ui
        .painter()
        .with_clip_rect(ui.clip_rect().intersect(picture));
    draw(&painter, picture);
    let near = enabled && (response.hovered() || response.has_focus());
    let (line, color) = match (selected, near) {
        (true, _) => (2.0_f32, palette.accent),
        (false, true) => (1.5, palette.muted),
        (false, false) => (1.0, palette.line),
    };
    ui.painter().rect_stroke(
        frame,
        CornerRadius::same(PANEL_RADIUS),
        Stroke::new(line, color),
        StrokeKind::Inside,
    );
    if response.has_focus() {
        control::focus_ring(ui.painter(), frame, &palette);
    }
    let color = match (enabled, selected || near) {
        (false, _) => control::faded(&palette),
        (true, true) => palette.text,
        (true, false) => palette.muted,
    };
    let mark = if selected { icons::SIZE + 4.0 } else { 0.0 };
    let weight = if selected {
        fonts::LABEL
    } else {
        fonts::REGULAR
    };
    let galley = control::line(ui, name, metrics::CAPTION, weight, width - mark);
    let elided = galley.elided;
    let middle = rect.bottom() - NAME * 0.5 + 1.0;
    let left = rect.center().x - (galley.size().x + mark) * 0.5;
    if selected {
        let size = Vec2::splat(icons::SIZE);
        let place = Rect::from_center_size(pos2(left + icons::SIZE * 0.5, middle), size);
        icons::paint(
            ui.painter(),
            place,
            Icon::Check,
            palette.accent,
            palette.accent,
        );
    }
    let at = pos2(left + mark, middle - galley.size().y * 0.5);
    ui.painter().galley(at, galley, color);
    if elided {
        crate::tooltip(response, name)
    } else {
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{click, context, frame, frame_at, key, narrow, node, rests};
    use egui::Key;

    const SIDES: [(u8, &str); 3] = [(0, "Left"), (1, "Middle"), (2, "Right")];

    fn draw(ui: &mut Ui, value: &mut u8, places: &mut Vec<Rect>) -> Response {
        places.clear();
        pictures(ui, "Side", value, &SIDES, |_, picture, _| {
            places.push(picture);
        })
    }

    #[test]
    fn a_click_on_a_picture_or_its_name_chooses_it_once() {
        let context = context();
        let (mut value, mut places) = (0, Vec::new());
        frame(&context, vec![], |ui| draw(ui, &mut value, &mut places));
        let second = places[1];
        assert!(
            click(&context, second.center(), |ui| draw(
                ui,
                &mut value,
                &mut places
            ))
            .changed()
        );
        assert_eq!(value, 1);
        assert!(
            !click(&context, second.center(), |ui| draw(
                ui,
                &mut value,
                &mut places
            ))
            .changed()
        );
        let name = places[2].center_bottom() + vec2(0.0, 15.0);
        assert!(click(&context, name, |ui| draw(ui, &mut value, &mut places)).changed());
        assert_eq!(value, 2);
    }

    #[test]
    fn the_keyboard_and_screen_readers_can_use_it() {
        let context = context();
        let (mut value, mut places) = (0, Vec::new());
        frame(&context, key(Key::Tab), |ui| {
            draw(ui, &mut value, &mut places)
        });
        frame(&context, key(Key::Tab), |ui| {
            draw(ui, &mut value, &mut places)
        });
        let (_, output) = frame_at(&context, None, key(Key::Space), |ui| {
            draw(ui, &mut value, &mut places)
        });
        let on = |label| node(&output, label).toggled() == Some(egui::accesskit::Toggled::True);
        assert_eq!(
            ["Side: Left", "Side: Middle", "Side: Right"]
                .map(on)
                .iter()
                .filter(|on| **on)
                .count(),
            1
        );
        assert_ne!(value, 0);
        assert!(rests(&context, |ui| {
            draw(ui, &mut value, &mut places);
        }));
    }

    #[test]
    fn pictures_shrink_and_then_go_into_the_next_row() {
        assert_eq!(width(900.0, 3), WIDTH);
        assert_eq!(width(400.0, 3), 125.0);
        assert_eq!(width(200.0, 3), NARROWEST);
        assert_eq!(width(50.0, 3), 50.0);
        let context = context();
        let (mut value, mut places) = (0, Vec::new());
        frame(&context, vec![], |ui| {
            narrow(ui, 220.0, |ui| draw(ui, &mut value, &mut places))
        });
        assert!(places.iter().all(|place| place.right() <= 230.0));
        assert!(places[2].top() > places[0].bottom());
    }
}
