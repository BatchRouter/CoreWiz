//! A button that shows the chosen value and opens a list.
//!
//! The keyboard stays on the button while the list is open: the arrows, Home,
//! End and first letters move through the list, Enter chooses, Escape leaves.

use egui::{
    Align2, Color32, CornerRadius, Event, EventFilter, Frame, Key, Margin, Modifiers, Popup,
    PopupCloseBehavior, Rect, RectAlign, Response, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2,
    Widget, WidgetInfo, WidgetType, pos2, style::ScrollAnimation, vec2,
};

use crate::control::{self, ICON_PADDING, PANEL_RADIUS, RADIUS, Touch};
use crate::icons::{self, Icon};
use crate::motion::{self, Speed};
use crate::{CONTROL_HEIGHT, fonts, metrics, palette::blend};

const CHEVRON: f32 = 14.0;
/// The tallest list before it scrolls.
const LIST_HEIGHT: f32 = 320.0;
const LIST_MARGIN: i8 = 4;
const GAP: f32 = 4.0;
/// Letters typed closer together than this are one search.
const TYPING: f64 = 0.8;

/// Choose one of `options`. `label` names it for screen readers.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let mut size = 2;
/// wiz_ui::dropdown(ui, "Text size", &mut size, &[(1, "Small"), (2, "Normal")]);
/// # });
/// ```
pub fn dropdown<T: PartialEq + Clone>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    options: &[(T, &str)],
) -> Response {
    ui.add(Dropdown::new(label, value, options))
}

/// [`dropdown`] with a width or an error.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let mut disk = 0;
/// let disks = [(0, "Home"), (1, "Backup")];
/// let chooser = wiz_ui::Dropdown::new("Disk", &mut disk, &disks);
/// ui.add(chooser.width(200.0).error("This disk is full."));
/// # });
/// ```
#[must_use = "Add it with `ui.add`"]
pub struct Dropdown<'a, T> {
    label: &'a str,
    value: &'a mut T,
    options: &'a [(T, &'a str)],
    width: Option<f32>,
    error: Option<&'a str>,
}

impl<'a, T: PartialEq + Clone> Dropdown<'a, T> {
    pub fn new(label: &'a str, value: &'a mut T, options: &'a [(T, &'a str)]) -> Self {
        Self {
            label,
            value,
            options,
            width: None,
            error: None,
        }
    }

    /// The width of the button. As wide as the longest entry without this.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Outlines it in the danger color and says why.
    pub fn error(mut self, message: &'a str) -> Self {
        self.error = Some(message);
        self
    }
}

#[derive(Clone, Default)]
struct State {
    /// The entry the keys or the pointer are on.
    at: usize,
    typed: String,
    typed_at: f64,
    scroll: bool,
}

/// The next entry that starts with what was typed. One letter typed again and
/// again goes through the entries that start with it.
fn find(texts: &[&str], at: usize, typed: &str) -> Option<usize> {
    let typed = typed.to_lowercase();
    let first = typed.chars().next()?;
    let repeated = typed.chars().all(|letter| letter == first);
    let search = if repeated { first.to_string() } else { typed };
    let skip = usize::from(repeated);
    (skip..texts.len() + skip)
        .map(|step| (at + step) % texts.len())
        .find(|&index| texts[index].to_lowercase().starts_with(&search))
}

struct Keys {
    /// The entry that was chosen.
    pick: Option<usize>,
    close: bool,
}

/// What the keys do while the list is open.
fn open_keys(ui: &Ui, state: &mut State, texts: &[&str], activated: bool) -> Keys {
    let last = texts.len().saturating_sub(1);
    let (now, events) = ui.input(|input| (input.time, input.events.clone()));
    if now - state.typed_at > TYPING {
        state.typed.clear();
    }
    let before = state.at;
    let mut keys = Keys {
        pick: None,
        close: false,
    };
    ui.input_mut(|input| {
        let mut key = |key| input.consume_key(Modifiers::NONE, key);
        if key(Key::ArrowDown) {
            state.at = (state.at + 1).min(last);
        }
        if key(Key::ArrowUp) {
            state.at = state.at.saturating_sub(1);
        }
        if key(Key::Home) {
            state.at = 0;
        }
        if key(Key::End) {
            state.at = last;
        }
        keys.close = key(Key::Escape);
    });
    for event in events {
        if let Event::Text(text) = event
            && !(state.typed.is_empty() && text.trim().is_empty())
        {
            state.typed.push_str(&text);
            state.typed_at = now;
            state.at = find(texts, state.at, &state.typed).unwrap_or(state.at);
        }
    }
    let (enter, space) =
        ui.input(|input| (input.key_pressed(Key::Enter), input.key_pressed(Key::Space)));
    // A space belongs to the words while some are being typed.
    if activated && (enter || (space && state.typed.is_empty())) {
        keys.pick = Some(state.at);
    }
    state.scroll |= state.at != before;
    keys
}

impl<T: PartialEq + Clone> Widget for Dropdown<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let texts: Vec<&str> = self.options.iter().map(|(_, text)| *text).collect();
        let widest = texts
            .iter()
            .map(|text| {
                control::line(ui, text, metrics::BODY, fonts::LABEL, f32::INFINITY)
                    .size()
                    .x
            })
            .fold(0.0, f32::max);
        let extra = ICON_PADDING * 2.0 + metrics::GAP + CHEVRON;
        let width = self
            .width
            .unwrap_or(widest.ceil() + extra)
            .min(ui.available_width())
            .max(CONTROL_HEIGHT);
        let (rect, mut response) =
            ui.allocate_exact_size(vec2(width, CONTROL_HEIGHT), Sense::click());

        let list = response.id.with("list");
        let memory = response.id.with("state");
        let mut state: State = ui.data(|data| data.get_temp(memory)).unwrap_or_default();
        let mut chosen = self
            .options
            .iter()
            .position(|(value, _)| value == self.value);
        let mut open = Popup::is_id_open(ui.ctx(), list);
        let mut pick = None;
        let close = |ui: &Ui| Popup::close_id(ui.ctx(), list);

        if open && (!response.enabled() || ui.input(|input| input.key_pressed(Key::Tab))) {
            close(ui);
            open = false;
        } else if open {
            let by_key = response.clicked()
                && ui.input(|input| input.key_pressed(Key::Enter) || input.key_pressed(Key::Space));
            let keys = open_keys(ui, &mut state, &texts, by_key);
            pick = keys.pick;
            if keys.close || (response.clicked() && !by_key) {
                close(ui);
                open = false;
            }
        } else if response.enabled() && !texts.is_empty() {
            let arrow = response.has_focus()
                && ui.input_mut(|input| {
                    input.consume_key(Modifiers::NONE, Key::ArrowDown)
                        || input.consume_key(Modifiers::NONE, Key::ArrowUp)
                });
            if response.clicked() || arrow {
                state = State {
                    at: chosen.unwrap_or(0),
                    scroll: true,
                    ..State::default()
                };
                Popup::open_id(ui.ctx(), list);
                response.request_focus();
                open = true;
            }
        }
        state.at = state.at.min(texts.len().saturating_sub(1));

        if open {
            let entry = show_list(ui, &response, list, &texts, chosen, &mut state, widest);
            pick = pick.or(entry);
        }
        if let Some(index) = pick
            && let Some((value, _)) = self.options.get(index)
        {
            if *self.value != *value {
                *self.value = value.clone();
                response.mark_changed();
            }
            chosen = Some(index);
            close(ui);
            open = false;
            response.request_focus();
        }
        if response.has_focus() {
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    response.id,
                    EventFilter {
                        vertical_arrows: true,
                        escape: open,
                        ..EventFilter::default()
                    },
                );
            });
        }

        let text = chosen.and_then(|index| texts.get(index)).copied();
        let text = text.unwrap_or_default();
        let room = rect.width() - extra;
        let galley = control::line(ui, text, metrics::BODY, fonts::LABEL, room);
        let elided = galley.elided;
        if ui.is_rect_visible(rect) {
            let error = self.error.is_some();
            paint_button(ui, rect, &response, galley, open, error);
        }
        let spoken = if open {
            texts.get(state.at).copied().unwrap_or_default()
        } else {
            text
        };
        response.widget_info(|| {
            let mut info =
                WidgetInfo::labeled(WidgetType::ComboBox, response.enabled(), self.label);
            info.current_text_value = Some(spoken.to_owned());
            info
        });
        if let Some(error) = self.error {
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_description(error));
        }
        ui.data_mut(|data| data.insert_temp(memory, state));
        match self.error {
            _ if open => response,
            Some(error) => crate::tooltip(response, error),
            None if elided => crate::tooltip(response, text),
            None => response,
        }
    }
}

fn paint_button(
    ui: &Ui,
    rect: Rect,
    response: &Response,
    galley: std::sync::Arc<egui::Galley>,
    open: bool,
    error: bool,
) {
    let palette = crate::palette(ui.ctx());
    let enabled = response.enabled();
    let near = open || response.hovered() || response.has_focus();
    let touch = Touch::of(ui, response, near);
    let fill = touch.color(palette.surface, palette.hover, palette.active);
    let outline = if !enabled {
        blend(palette.line, palette.panel, 0.4)
    } else if error {
        crate::palette::DANGER
    } else {
        blend(palette.line, palette.accent, 0.35 * touch.near)
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(RADIUS),
        fill,
        Stroke::new(1.0_f32, outline),
        StrokeKind::Inside,
    );
    if response.has_focus() {
        control::focus_ring(painter, rect, &palette);
    }
    let color = if enabled {
        palette.text
    } else {
        control::faded(&palette)
    };
    let y = rect.center().y - galley.size().y * 0.5;
    painter
        .with_clip_rect(rect)
        .galley(pos2(rect.left() + ICON_PADDING, y), galley, color);
    let chevron = Rect::from_center_size(
        pos2(rect.right() - ICON_PADDING - CHEVRON * 0.5, rect.center().y),
        Vec2::splat(CHEVRON),
    );
    icons::paint(painter, chevron, Icon::ChevronDown, color, color);
}

/// Returns the entry that was clicked.
fn show_list(
    ui: &Ui,
    response: &Response,
    list: egui::Id,
    texts: &[&str],
    chosen: Option<usize>,
    state: &mut State,
    widest: f32,
) -> Option<usize> {
    let palette = crate::palette(ui.ctx());
    let screen = ui.ctx().content_rect();
    let around = GAP + 2.0 * (f32::from(LIST_MARGIN) + 1.0);
    let check = icons::SIZE + metrics::GAP;
    let width = (widest.ceil() + 2.0 * ICON_PADDING + check)
        .max(response.rect.width() - around + GAP)
        .min(screen.width() - around);
    let wanted = (texts.len() as f32 * CONTROL_HEIGHT).min(LIST_HEIGHT);
    let below = screen.bottom() - response.rect.bottom() - around;
    let above = response.rect.top() - screen.top() - around;
    let up = wanted > below && above > below;
    let height = wanted
        .min(if up { above } else { below })
        .max(CONTROL_HEIGHT);
    let frame = Frame::new()
        .fill(palette.panel)
        .stroke(Stroke::new(1.0_f32, palette.line))
        .corner_radius(CornerRadius::same(PANEL_RADIUS))
        .inner_margin(Margin::same(LIST_MARGIN));
    let mut picked = None;
    Popup::from_response(response)
        .id(list)
        .open_memory(None)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .align(if up {
            RectAlign::TOP_START
        } else {
            RectAlign::BOTTOM_START
        })
        .align_alternatives(&[])
        .gap(GAP)
        .width(width)
        .frame(frame)
        .show(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            ScrollArea::vertical()
                .max_height(height)
                .min_scrolled_height(height)
                .show(ui, |ui| {
                    let moved = ui.input(|input| input.pointer.delta() != Vec2::ZERO);
                    for (index, text) in texts.iter().enumerate() {
                        let (rect, entry) =
                            ui.allocate_exact_size(vec2(width, CONTROL_HEIGHT), Sense::CLICK);
                        if entry.clicked() {
                            picked = Some(index);
                        }
                        if moved && entry.hovered() {
                            state.at = index;
                        }
                        let selected = chosen == Some(index);
                        entry.widget_info(|| {
                            WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, *text)
                        });
                        if state.scroll && state.at == index {
                            ui.scroll_to_rect_animation(rect, None, ScrollAnimation::none());
                        }
                        let on = entry.id.with("at");
                        let on = motion::shown(ui.ctx(), on, state.at == index, Speed::Small);
                        if !ui.is_rect_visible(rect) {
                            continue;
                        }
                        let painter = ui.painter();
                        painter.rect_filled(rect, RADIUS, palette.hover.gamma_multiply(on));
                        if selected {
                            let mark = Align2::LEFT_CENTER.anchor_size(
                                rect.left_center() + vec2(ICON_PADDING, 0.0),
                                Vec2::splat(icons::SIZE),
                            );
                            icons::paint(
                                painter,
                                mark,
                                Icon::Check,
                                palette.accent,
                                palette.accent,
                            );
                        }
                        let room = width - 2.0 * ICON_PADDING - check;
                        let galley = control::line(ui, text, metrics::BODY, fonts::REGULAR, room);
                        let elided = galley.elided;
                        let at = pos2(
                            rect.left() + ICON_PADDING + check,
                            rect.center().y - galley.size().y * 0.5,
                        );
                        let color: Color32 = palette.text;
                        ui.painter().galley(at, galley, color);
                        if elided {
                            crate::tooltip(entry, text);
                        }
                    }
                });
        });
    state.scroll = false;
    picked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{click, context, frame, frame_at, key, narrow, node, rests};
    use egui::{Context, Pos2};

    const OPTIONS: [(u32, &str); 4] =
        [(0, "Apple"), (1, "Banana"), (2, "Blueberry"), (3, "Cherry")];

    fn draw(ui: &mut Ui, value: &mut u32) -> Response {
        dropdown(ui, "Fruit", value, &OPTIONS)
    }

    fn is_open(context: &Context, response: &Response) -> bool {
        Popup::is_id_open(context, response.id.with("list"))
    }

    fn focused(context: &Context, value: &mut u32) -> Response {
        frame(context, vec![], |ui| draw(ui, value)).request_focus();
        frame(context, vec![], |ui| draw(ui, value));
        frame(context, vec![], |ui| draw(ui, value))
    }

    fn send(context: &Context, value: &mut u32, events: Vec<Event>) -> Response {
        let response = frame(context, events, |ui| draw(ui, value));
        frame(context, vec![], |ui| draw(ui, value));
        response
    }

    #[test]
    fn the_keys_open_move_choose_and_leave() {
        let context = context();
        let mut value = 1;
        focused(&context, &mut value);
        let response = send(&context, &mut value, key(Key::Enter));
        assert!(is_open(&context, &response));
        for (moves, expected) in [
            (vec![Key::ArrowDown], 2),
            (vec![Key::End], 3),
            (vec![Key::Home], 0),
            (vec![Key::ArrowDown, Key::ArrowDown, Key::ArrowUp], 1),
        ] {
            if !Popup::is_any_open(&context) {
                send(&context, &mut value, key(Key::Enter));
            }
            for step in moves {
                send(&context, &mut value, key(step));
            }
            let response = send(&context, &mut value, key(Key::Enter));
            assert_eq!(value, expected);
            assert!(!is_open(&context, &response));
        }
        let response = send(&context, &mut value, key(Key::ArrowDown));
        assert!(is_open(&context, &response), "an arrow opens it");
        send(&context, &mut value, key(Key::End));
        let response = send(&context, &mut value, key(Key::Escape));
        assert!(!is_open(&context, &response) && response.has_focus());
        assert_eq!(value, 1);
    }

    #[test]
    fn first_letters_find_an_entry() {
        let texts = ["Apple", "Banana", "Blueberry", "Cherry"];
        assert_eq!(find(&texts, 0, "c"), Some(3));
        assert_eq!(find(&texts, 1, "b"), Some(2));
        assert_eq!(find(&texts, 2, "bb"), Some(1));
        assert_eq!(find(&texts, 0, "blu"), Some(2));
        assert_eq!(find(&texts, 0, "x"), None);
        assert_eq!(find(&[], 0, "a"), None);

        let context = context();
        let mut value = 0;
        focused(&context, &mut value);
        send(&context, &mut value, key(Key::Enter));
        send(&context, &mut value, vec![Event::Text("c".into())]);
        send(&context, &mut value, key(Key::Enter));
        assert_eq!(value, 3);
    }

    /// Where the entry with this name is, while the list is open.
    fn entry(context: &Context, value: &mut u32, name: &str) -> Pos2 {
        let output = frame_at(context, None, vec![], |ui| draw(ui, value)).1;
        let bounds = node(&output, name).bounds().expect("a place");
        let scale = f64::from(context.pixels_per_point());
        pos2(
            ((bounds.x0 + bounds.x1) * 0.5 / scale) as f32,
            ((bounds.y0 + bounds.y1) * 0.5 / scale) as f32,
        )
    }

    #[test]
    fn a_click_chooses_in_the_same_frame() {
        let context = context();
        let mut value = 0;
        let button = frame(&context, vec![], |ui| draw(ui, &mut value));
        let response = click(&context, button.rect.center(), |ui| draw(ui, &mut value));
        assert!(is_open(&context, &response));
        frame(&context, vec![], |ui| draw(ui, &mut value));
        let at = entry(&context, &mut value, "Cherry");
        assert!(at.y > button.rect.bottom());
        let response = click(&context, at, |ui| draw(ui, &mut value));
        assert!(response.changed() && !is_open(&context, &response));
        assert_eq!(value, 3);

        click(&context, button.rect.center(), |ui| draw(ui, &mut value));
        let response = click(&context, pos2(500.0, 300.0), |ui| draw(ui, &mut value));
        assert!(!is_open(&context, &response), "a click outside closes it");
    }

    #[test]
    fn it_opens_above_when_there_is_no_room_below_and_scrolls() {
        let context = context();
        let options: Vec<(u32, &str)> = (0..40).map(|n| (n, "Entry")).collect();
        let mut value = 39;
        let mut low = |ui: &mut Ui| {
            ui.add_space(340.0);
            dropdown(ui, "Many", &mut value, &options)
        };
        let button = frame(&context, vec![], &mut low);
        click(&context, button.rect.center(), &mut low);
        frame(&context, vec![], &mut low);
        frame(&context, vec![], &mut low);
        let list = context
            .memory(|memory| memory.area_rect(button.id.with("list")))
            .expect("a list");
        assert!(list.bottom() <= button.rect.top(), "{list:?}");
        assert!(list.top() >= 0.0 && list.height() <= LIST_HEIGHT + 12.0);
    }

    #[test]
    fn it_keeps_inside_a_narrow_place_and_has_a_name() {
        let context = context();
        let mut value = 2;
        let (response, output) = frame_at(&context, None, vec![], |ui| {
            narrow(ui, 60.0, |ui| draw(ui, &mut value))
        });
        assert!(response.rect.width() <= 60.0 && response.rect.height() == CONTROL_HEIGHT);
        let node = node(&output, "Fruit");
        assert_eq!(node.role(), egui::accesskit::Role::ComboBox);
        assert_eq!(node.value(), Some("Blueberry"));
    }

    #[test]
    fn off_it_does_not_open_and_at_rest_it_asks_for_nothing() {
        let context = context();
        let mut value = 0;
        let mut off = |ui: &mut Ui| ui.add_enabled_ui(false, |ui| draw(ui, &mut value)).inner;
        let button = frame(&context, vec![], &mut off);
        let response = click(&context, button.rect.center(), off);
        assert!(!is_open(&context, &response));
        assert!(rests(&context, |ui| {
            draw(ui, &mut value);
        }));
    }
}
