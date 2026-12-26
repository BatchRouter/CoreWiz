//! Palette-aware controls for selecting and toggling values.

use std::sync::Arc;

use egui::{
    Color32, Galley, Painter, Rect, Response, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui,
    WidgetInfo, WidgetType, pos2, text::LayoutJob, vec2,
};

use crate::motion::{self, Speed};
use crate::{CONTROL_HEIGHT, control::Touch, fonts, palette::blend};

const MARK_HEIGHT: f32 = 18.0;
const SWITCH_WIDTH: f32 = 34.0;
const LABEL_GAP: f32 = crate::metrics::GAP;
const PADDING: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Check,
    Radio,
    Switch,
}

impl Mark {
    fn width(self) -> f32 {
        match self {
            Self::Check | Self::Radio => MARK_HEIGHT,
            Self::Switch => SWITCH_WIDTH,
        }
    }
}

/// Paint a checkbox and toggle `value` when its mark or label is activated.
pub fn checkbox(ui: &mut Ui, value: &mut bool, label: &str) -> Response {
    toggle(ui, value, label, Mark::Check)
}

/// Select `choice` on activation. Selecting the current option does not change it.
pub fn radio_value<T: PartialEq>(ui: &mut Ui, current: &mut T, choice: T, label: &str) -> Response {
    let (rect, mut response, galley) = allocate(ui, label, Mark::Radio);
    let selected = *current == choice;
    let changed = response.clicked() && !selected;
    if changed {
        *current = choice;
        response.mark_changed();
    }
    finish(
        ui,
        rect,
        response,
        Mark::Radio,
        selected || changed,
        label,
        galley,
    )
}

/// Paint a label and its on/off switch. The whole row activates the switch.
pub fn switch(ui: &mut Ui, value: &mut bool, label: &str) -> Response {
    toggle(ui, value, label, Mark::Switch)
}

/// Paint a trailing on/off switch in an existing row without advancing layout.
/// The caller controls the hit rectangle. A height of 32 points is recommended.
/// For repeated labels, place the rows in separate UI ID scopes.
pub fn switch_at(ui: &Ui, rect: Rect, value: &mut bool, label: &str) -> Response {
    let id = ui.make_persistent_id(("wiz-switch", label));
    let mut response = ui.interact(rect, id, Sense::click());
    toggle_on_activation(&mut response, value);
    let galley = label_layout(
        ui,
        label,
        rect.width() - SWITCH_WIDTH - LABEL_GAP - 2.0 * PADDING,
        1,
    );
    finish(ui, rect, response, Mark::Switch, *value, label, galley)
}

fn toggle(ui: &mut Ui, value: &mut bool, label: &str, mark: Mark) -> Response {
    let (rect, mut response, galley) = allocate(ui, label, mark);
    toggle_on_activation(&mut response, value);
    finish(ui, rect, response, mark, *value, label, galley)
}

fn toggle_on_activation(response: &mut Response, value: &mut bool) {
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
}

fn allocate(ui: &mut Ui, label: &str, mark: Mark) -> (Rect, Response, Option<Arc<Galley>>) {
    let mut available = ui.available_size_before_wrap().x.max(0.0);
    let base_width = mark.width() + 2.0 * PADDING;
    // At the end of a line that wraps, all of it goes to the next one. The
    // name would be squeezed or cut in what is left here.
    let layout = ui.layout();
    let whole = ui.max_rect().width();
    if layout.main_wrap() && layout.main_dir().is_horizontal() && available < whole {
        let line = label_layout(ui, label, f32::INFINITY, 1);
        let line = line.map_or(0.0, |line| LABEL_GAP + line.size().x);
        if base_width + line > available {
            available = whole;
        }
    }
    let galley = label_layout(ui, label, available - base_width - LABEL_GAP, 2);
    let (width, height) = galley
        .as_ref()
        .map_or((base_width, CONTROL_HEIGHT), |text| {
            (
                base_width + LABEL_GAP + text.size().x,
                text.size().y + 2.0 * PADDING,
            )
        });
    let size = vec2(
        width.max(CONTROL_HEIGHT).min(available),
        height.max(CONTROL_HEIGHT),
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    (rect, response, galley)
}

fn label_layout(ui: &Ui, label: &str, width: f32, max_rows: usize) -> Option<Arc<Galley>> {
    if label.is_empty() || width < LABEL_GAP {
        return None;
    }
    let size = TextStyle::Button.resolve(ui.style()).size;
    let font = fonts::font(ui.ctx(), size, fonts::LABEL);
    let mut job = LayoutJob::simple(label.to_owned(), font, Color32::PLACEHOLDER, width);
    job.wrap.max_rows = max_rows;
    job.wrap.break_anywhere = max_rows == 1;
    Some(ui.painter().layout_job(job))
}

fn finish(
    ui: &Ui,
    rect: Rect,
    response: Response,
    mark: Mark,
    selected: bool,
    label: &str,
    galley: Option<Arc<Galley>>,
) -> Response {
    let role = if mark == Mark::Radio {
        WidgetType::RadioButton
    } else {
        WidgetType::Checkbox
    };
    response.widget_info(|| WidgetInfo::selected(role, response.enabled(), selected, label));
    if mark == Mark::Switch {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(egui::accesskit::Role::Switch)
        });
    }

    let touch = Touch::of(ui, &response, response.hovered());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let colors = colors(ui, &response, touch);
    let painter = ui.painter().with_clip_rect(rect);
    if colors.row != Color32::TRANSPARENT {
        painter.rect_filled(rect, 6, colors.row);
    }
    let inner = rect.shrink2(vec2(PADDING.min(rect.width() * 0.18), 0.0));
    let mark_rect = mark_rect(inner, mark);
    let on = motion::shown(ui.ctx(), response.id.with("on"), selected, Speed::Small);
    draw_mark(&painter, mark_rect, mark, on, &colors);
    let truncated = galley.as_ref().is_none_or(|text| text.elided);
    if let Some(text) = galley {
        let label_rect = if mark == Mark::Switch {
            Rect::from_min_max(
                inner.min,
                pos2(mark_rect.left() - LABEL_GAP, inner.bottom()),
            )
        } else {
            Rect::from_min_max(pos2(mark_rect.right() + LABEL_GAP, inner.top()), inner.max)
        };
        if label_rect.width() > 0.0 {
            let origin = pos2(
                label_rect.left(),
                label_rect.center().y - text.size().y * 0.5,
            );
            painter
                .with_clip_rect(label_rect)
                .galley(origin, text, colors.text);
        }
    }
    if response.has_focus() && response.enabled() {
        painter.rect_stroke(
            rect,
            6,
            Stroke::new(1.35_f32, crate::palette(ui.ctx()).accent),
            StrokeKind::Inside,
        );
    }
    if truncated && !label.is_empty() {
        if response.enabled() {
            response.on_hover_text(label)
        } else {
            response.on_disabled_hover_text(label)
        }
    } else {
        response
    }
}

fn mark_rect(inner: Rect, mark: Mark) -> Rect {
    let scale = (inner.width() / mark.width())
        .min(inner.height() / MARK_HEIGHT)
        .clamp(0.0, 1.0);
    let size = vec2(mark.width(), MARK_HEIGHT) * scale;
    let x = if mark == Mark::Switch {
        inner.right() - size.x
    } else {
        inner.left()
    };
    Rect::from_min_size(pos2(x, inner.center().y - size.y * 0.5), size)
}

struct Colors {
    row: Color32,
    surface: Color32,
    line: Color32,
    accent: Color32,
    ink: Color32,
    thumb: Color32,
    text: Color32,
}

fn colors(ui: &Ui, response: &Response, touch: Touch) -> Colors {
    let p = crate::palette(ui.ctx());
    let idle_outline = blend(p.line, p.muted, 0.45);
    if !response.enabled() {
        return Colors {
            row: Color32::TRANSPARENT,
            surface: p.surface,
            line: idle_outline,
            accent: blend(p.surface, p.accent, 0.56),
            ink: p.ink,
            thumb: p.muted,
            text: p.muted,
        };
    }
    Colors {
        row: touch.color(
            Color32::TRANSPARENT,
            blend(p.panel, p.hover, 0.48),
            blend(p.panel, p.active, 0.68),
        ),
        surface: touch.color(p.bg, p.surface, p.active),
        line: touch.color(idle_outline, blend(p.line, p.accent, 0.54), p.accent),
        accent: touch.color(
            p.accent,
            blend(p.accent, p.strong(), 0.10),
            blend(p.accent, p.ink, 0.12),
        ),
        ink: p.ink,
        thumb: p.muted,
        text: p.text,
    }
}

/// `on` runs from 0 to 1 while the control changes.
fn draw_mark(painter: &Painter, rect: Rect, mark: Mark, on: f32, colors: &Colors) {
    let scale = rect.height() / MARK_HEIGHT;
    if scale <= 0.0 {
        return;
    }
    let center = rect.center();
    let outline = Stroke::new(1.3 * scale, blend(colors.line, colors.accent, on));
    let fill = blend(colors.surface, colors.accent, on);
    match mark {
        Mark::Check => {
            painter.rect(rect, 4.0 * scale, fill, outline, StrokeKind::Inside);
            if on > 0.0 {
                let scale = scale * on;
                let width = 1.85 * scale;
                let points = [vec2(-4.2, 0.0), vec2(-1.35, 3.0), vec2(4.5, -3.4)]
                    .map(|offset| center + offset * scale);
                painter.add(Shape::line(points.to_vec(), Stroke::new(width, colors.ink)));
                for end in [points[0], points[2]] {
                    painter.circle_filled(end, width * 0.5, colors.ink);
                }
            }
        }
        Mark::Radio => {
            painter.circle(
                center,
                rect.height() * 0.5 - outline.width * 0.5,
                colors.surface,
                outline,
            );
            if on > 0.0 {
                painter.circle_filled(center, 3.7 * scale * on, colors.accent);
            }
        }
        Mark::Switch => {
            painter.rect(rect, rect.height() * 0.5, fill, outline, StrokeKind::Inside);
            let offset = (rect.width() - rect.height()) * 0.5;
            let knob = center + vec2(offset * (2.0 * on - 1.0), 0.0);
            painter.circle_filled(knob, 5.3 * scale, blend(colors.thumb, colors.ink, on));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{
        Context, Event, FullOutput, Key, Modifiers, PointerButton, Pos2, RawInput, accesskit,
    };

    fn context() -> Context {
        let context = Context::default();
        crate::configure_product_local(&context, crate::Product::CoreWiz);
        context.enable_accesskit();
        context
    }

    fn frame(
        context: &Context,
        events: impl IntoIterator<Item = Event>,
        mut widget: impl FnMut(&mut Ui) -> Response,
    ) -> (Response, FullOutput) {
        let mut response = None;
        let output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320.0, 180.0))),
                events: events.into_iter().collect(),
                ..RawInput::default()
            },
            |ui| response = Some(widget(ui)),
        );
        (response.expect("the control rendered"), output)
    }

    fn click(
        context: &Context,
        point: Pos2,
        mut widget: impl FnMut(&mut Ui) -> Response,
    ) -> (Response, FullOutput) {
        frame(context, [Event::PointerMoved(point)], &mut widget);
        let button = |pressed| Event::PointerButton {
            pos: point,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let (press, _) = frame(context, [button(true)], &mut widget);
        assert!(!press.changed());
        frame(context, [button(false)], widget)
    }

    fn key(key: Key) -> [Event; 2] {
        [true, false].map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        })
    }

    fn node<'a>(output: &'a FullOutput, label: &str) -> &'a accesskit::Node {
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .find_map(|(_, node)| (node.label() == Some(label)).then_some(node))
            .expect("a named accessibility node")
    }

    #[test]
    fn a_choice_that_does_not_fit_goes_to_the_next_line() {
        let context = context();
        let mut places = Vec::new();
        frame(&context, [], |ui| {
            ui.horizontal_wrapped(|ui| {
                for name in ["One of the first", "The second one", "Third"] {
                    let choice = radio_value(ui, &mut 0, 1, name);
                    places.push(choice.rect);
                }
            })
            .response
        });
        assert_eq!(places.len(), 3);
        assert!(places[2].top() >= places[0].bottom(), "{places:?}");
        // Each name is on one line, so all are as high as a control.
        for place in &places {
            assert_eq!(place.height(), CONTROL_HEIGHT, "{places:?}");
        }
    }

    #[test]
    fn checkbox_click_on_label_toggles_and_reports_new_state() {
        let context = context();
        let mut value = false;
        let (idle, output) = frame(&context, [], |ui| checkbox(ui, &mut value, "Show folders"));
        assert!(idle.rect.height() >= CONTROL_HEIGHT);
        assert!(!idle.changed());
        assert_eq!(
            node(&output, "Show folders").role(),
            accesskit::Role::CheckBox
        );
        assert_eq!(
            node(&output, "Show folders").toggled(),
            Some(accesskit::Toggled::False)
        );

        let label_point = idle.rect.right_center() - vec2(8.0, 0.0);
        let (clicked, output) = click(&context, label_point, |ui| {
            checkbox(ui, &mut value, "Show folders")
        });
        assert!(clicked.clicked() && clicked.changed() && value);
        assert_eq!(
            node(&output, "Show folders").toggled(),
            Some(accesskit::Toggled::True)
        );
    }

    #[test]
    fn focused_switch_responds_to_space_and_enter() {
        let context = context();
        let mut value = false;
        let (response, output) = frame(&context, [], |ui| switch(ui, &mut value, "Watch folder"));
        assert_eq!(
            node(&output, "Watch folder").role(),
            accesskit::Role::Switch
        );
        response.request_focus();
        assert!(
            frame(&context, [], |ui| switch(ui, &mut value, "Watch folder"))
                .0
                .has_focus()
        );

        let (space, output) = frame(&context, key(Key::Space), |ui| {
            switch(ui, &mut value, "Watch folder")
        });
        assert!(space.changed() && value);
        assert_eq!(
            node(&output, "Watch folder").toggled(),
            Some(accesskit::Toggled::True)
        );
        let (enter, _) = frame(&context, key(Key::Enter), |ui| {
            switch(ui, &mut value, "Watch folder")
        });
        assert!(enter.changed() && !value);
    }

    #[test]
    fn disabled_checkbox_never_changes_and_is_exposed_as_disabled() {
        let context = context();
        let mut value = true;
        let mut disabled = |ui: &mut Ui| {
            ui.add_enabled_ui(false, |ui| checkbox(ui, &mut value, "Read-only option"))
                .inner
        };
        let (response, _) = frame(&context, [], &mut disabled);
        let (clicked, output) = click(&context, response.rect.center(), disabled);
        assert!(!clicked.enabled() && !clicked.clicked() && !clicked.changed() && value);
        let node = node(&output, "Read-only option");
        assert!(node.is_disabled());
        assert_eq!(node.toggled(), Some(accesskit::Toggled::True));
    }

    #[test]
    fn radio_changes_only_on_a_different_choice() {
        let context = context();
        let mut current = String::from("left");
        let mut group = |ui: &mut Ui| {
            radio_value(ui, &mut current, String::from("left"), "Left");
            radio_value(ui, &mut current, String::from("center"), "Center")
        };
        let (center, _) = frame(&context, [], &mut group);
        let point = center.rect.center();
        let (first, _) = click(&context, point, &mut group);
        assert!(first.changed());
        let (again, output) = click(&context, point, group);
        assert!(again.clicked() && !again.changed());
        assert_eq!(current, "center");
        assert_eq!(node(&output, "Center").role(), accesskit::Role::RadioButton);
        assert_eq!(
            node(&output, "Center").toggled(),
            Some(accesskit::Toggled::True)
        );
        assert_eq!(
            node(&output, "Left").toggled(),
            Some(accesskit::Toggled::False)
        );
    }

    #[test]
    fn positioned_switch_respects_narrow_row_and_keeps_full_accessible_label() {
        let context = context();
        let mut value = false;
        let label = "Include indexed file results in this search";
        let rect = Rect::from_min_size(pos2(20.0, 12.0), vec2(78.0, 28.0));
        let mut widget = |ui: &mut Ui| switch_at(ui, rect, &mut value, label);
        let (response, output) = frame(&context, [], &mut widget);
        assert_eq!(response.rect, rect);
        assert_eq!(node(&output, label).role(), accesskit::Role::Switch);
        let (clicked, _) = click(&context, rect.left_center() + vec2(8.0, 0.0), widget);
        assert!(clicked.changed() && value);
    }
}
