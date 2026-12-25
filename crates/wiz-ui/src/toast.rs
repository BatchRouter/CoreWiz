//! Short messages at the bottom of the window.

use egui::{
    Align, Align2, Area, Context, CornerRadius, Frame, Id, Layout, Margin, Order, Sense, Stroke,
    Ui, WidgetInfo, WidgetType, accesskit, pos2, vec2,
};

use crate::button::{Button, Role};
use crate::control::{self, PANEL_RADIUS};
use crate::icons::{self, Icon};
use crate::motion::{self, Speed};
use crate::{CONTROL_HEIGHT, fonts, metrics};

/// How long a message stays, in seconds.
pub const STAY: f32 = 4.0;
/// More than this and the oldest one goes.
const MOST: usize = 4;
const WIDTH: f32 = 360.0;
const HEIGHT: f32 = 48.0;
const EDGE: f32 = metrics::SPACE[3];

/// One message, with a button if it has an action.
pub struct Toast<A = ()> {
    text: String,
    action: Option<(String, Option<A>)>,
    error: bool,
}

impl<A> Toast<A> {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            action: None,
            error: false,
        }
    }

    /// A button, such as "Undo". [`Toasts::show`] returns `action` once when it
    /// is clicked.
    pub fn action(mut self, label: impl Into<String>, action: A) -> Self {
        self.action = Some((label.into(), Some(action)));
        self
    }

    /// Marks it as a failure.
    pub fn error(mut self) -> Self {
        self.error = true;
        self
    }
}

struct Shown<A> {
    toast: Toast<A>,
    number: u64,
    left: f32,
    /// When it was drawn last.
    seen: Option<f64>,
    /// The pointer or the keyboard is on it, so its time stands still.
    held: bool,
}

/// The messages of a window. The app keeps it and shows it in every frame.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use wiz_ui::{Toast, Toasts};
/// let mut toasts = Toasts::default();
/// toasts.push(Toast::new("The file is in the bin.").action("Undo", 7));
/// if let Some(file) = toasts.show(ui.ctx()) {
///     // bring `file` back
/// }
/// # });
/// ```
pub struct Toasts<A = ()> {
    shown: Vec<Shown<A>>,
    count: u64,
}

impl<A> Default for Toasts<A> {
    fn default() -> Self {
        Self {
            shown: Vec::new(),
            count: 0,
        }
    }
}

impl<A> Toasts<A> {
    pub fn push(&mut self, toast: Toast<A>) {
        self.count += 1;
        self.shown.push(Shown {
            toast,
            number: self.count,
            left: STAY,
            seen: None,
            held: false,
        });
        if self.shown.len() > MOST {
            self.shown.remove(0);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }

    /// Draws them, the newest at the bottom. Returns the action whose button was
    /// clicked. Besides that it asks for one frame, when the next one leaves.
    pub fn show(&mut self, context: &Context) -> Option<A> {
        let now = context.input(|input| input.time);
        let screen = context.content_rect();
        let width = WIDTH.min(screen.width() - 2.0 * EDGE);
        let mut bottom = screen.bottom() - EDGE;
        let mut result = None;
        let mut gone = Vec::new();
        for shown in self.shown.iter_mut().rev() {
            let id = Id::new("wiz_toast").with(shown.number);
            match shown.seen {
                Some(seen) if !shown.held => shown.left -= (now - seen) as f32,
                Some(_) => {}
                None => {
                    motion::shown(context, id, false, Speed::Panel);
                }
            }
            shown.seen = Some(now);
            let staying = shown.left > 0.0;
            let part = motion::shown(context, id, staying, Speed::Panel);
            if part <= 0.0 && !staying {
                gone.push(shown.number);
                continue;
            }
            let place = motion::number(context, id.with("place"), bottom, Speed::Panel);
            let area = Area::new(id)
                .order(Order::Foreground)
                .pivot(Align2::CENTER_BOTTOM)
                .fixed_pos(pos2(screen.center().x, place + (1.0 - part) * HEIGHT * 0.5))
                .show(context, |ui| {
                    ui.set_opacity(part);
                    message(ui, &shown.toast, width)
                });
            let (clicked, focused) = area.inner;
            if clicked
                && staying
                && let Some((_, action)) = &mut shown.toast.action
            {
                result = action.take();
                shown.left = 0.0;
                context.request_repaint();
            }
            let rect = area.response.rect;
            shown.held = focused
                || context
                    .pointer_hover_pos()
                    .is_some_and(|pointer| rect.contains(pointer));
            if shown.left > 0.0 && !shown.held {
                context.request_repaint_after(std::time::Duration::from_secs_f32(shown.left));
            }
            bottom -= HEIGHT + metrics::GAP;
        }
        self.shown.retain(|shown| !gone.contains(&shown.number));
        result
    }
}

/// Returns whether the button was clicked and whether it has the focus.
fn message<A>(ui: &mut Ui, toast: &Toast<A>, width: f32) -> (bool, bool) {
    let palette = crate::palette(ui.ctx());
    let pad = metrics::SPACE[1];
    Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0_f32, palette.line))
        .corner_radius(CornerRadius::same(PANEL_RADIUS))
        .inner_margin(Margin::same(pad as i8 - 1))
        .show(ui, |ui| {
            let size = vec2(width - 2.0 * pad, HEIGHT - 2.0 * pad);
            ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                ui.set_min_size(size);
                let button = toast
                    .action
                    .as_ref()
                    .map(|(label, _)| ui.add(Button::new(Role::Secondary, None, label)));
                let room = ui.available_width();
                let (rect, response) =
                    ui.allocate_exact_size(vec2(room.max(0.0), CONTROL_HEIGHT), Sense::hover());
                response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &toast.text));
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_live(accesskit::Live::Polite);
                });
                let mut left = rect.left() + pad;
                if toast.error {
                    let red = crate::palette::DANGER;
                    let icon = Align2::LEFT_CENTER
                        .anchor_size(pos2(left, rect.center().y), egui::Vec2::splat(icons::SIZE));
                    icons::paint(ui.painter(), icon, Icon::Warning, red, red);
                    left = icon.right() + pad;
                }
                let galley = control::line(
                    ui,
                    &toast.text,
                    metrics::BODY,
                    fonts::REGULAR,
                    rect.right() - left,
                );
                let elided = galley.elided;
                let at = pos2(left, rect.center().y - galley.size().y * 0.5);
                ui.painter()
                    .with_clip_rect(rect)
                    .galley(at, galley, palette.text);
                if elided {
                    crate::tooltip(response, &toast.text);
                }
                button.map_or((false, false), |button| {
                    (button.clicked(), button.has_focus())
                })
            })
            .inner
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{button, context, frame_at, node};
    use egui::{Event, Pos2, Rect};

    fn at(context: &Context, time: f64, toasts: &mut Toasts<u8>, events: Vec<Event>) -> Option<u8> {
        frame_at(context, Some(time), events, |ui| toasts.show(ui.ctx())).0
    }

    fn one() -> Toasts<u8> {
        let mut toasts = Toasts::default();
        toasts.push(Toast::new("Moved to the bin.").action("Undo", 7));
        toasts
    }

    fn place(context: &Context, time: f64, toasts: &mut Toasts<u8>, label: &str) -> Pos2 {
        let output = frame_at(context, Some(time), vec![], |ui| toasts.show(ui.ctx())).1;
        let bounds = node(&output, label).bounds().expect("a place");
        let scale = f64::from(context.pixels_per_point());
        pos2(
            ((bounds.x0 + bounds.x1) * 0.5 / scale) as f32,
            ((bounds.y0 + bounds.y1) * 0.5 / scale) as f32,
        )
    }

    #[test]
    fn it_leaves_by_itself_after_four_seconds() {
        let context = context();
        let mut toasts = one();
        at(&context, 1.0, &mut toasts, vec![]);
        at(&context, 4.9, &mut toasts, vec![]);
        assert!(!toasts.is_empty());
        at(&context, 5.1, &mut toasts, vec![]);
        assert!(toasts.is_empty());
    }

    #[test]
    fn it_stays_while_the_pointer_is_on_it() {
        let context = context();
        let mut toasts = one();
        at(&context, 1.0, &mut toasts, vec![]);
        at(&context, 1.1, &mut toasts, vec![]);
        let on = place(&context, 2.0, &mut toasts, "Moved to the bin.");
        at(&context, 3.0, &mut toasts, vec![Event::PointerMoved(on)]);
        at(&context, 30.0, &mut toasts, vec![]);
        assert!(!toasts.is_empty());
        at(&context, 31.0, &mut toasts, vec![Event::PointerGone]);
        at(&context, 32.9, &mut toasts, vec![]);
        assert!(!toasts.is_empty(), "two seconds were left");
        at(&context, 33.1, &mut toasts, vec![]);
        assert!(toasts.is_empty());
    }

    #[test]
    fn the_button_gives_its_action_once_in_the_same_frame() {
        let context = context();
        let mut toasts = one();
        at(&context, 1.0, &mut toasts, vec![]);
        at(&context, 1.1, &mut toasts, vec![]);
        let undo = place(&context, 1.2, &mut toasts, "Undo");
        assert_eq!(at(&context, 1.3, &mut toasts, button(undo, true)), None);
        assert_eq!(at(&context, 1.4, &mut toasts, button(undo, false)), Some(7));
        assert_eq!(at(&context, 1.5, &mut toasts, button(undo, true)), None);
        assert!(toasts.is_empty());
    }

    #[test]
    fn several_stack_within_a_narrow_window_and_only_the_last_four_stay() {
        let context = context();
        let mut toasts: Toasts<u8> = Toasts::default();
        for n in 0..6 {
            toasts.push(Toast::new(format!(
                "Message number {n} with far more words than fit in here"
            )));
        }
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 400.0))),
            ..Default::default()
        };
        for _ in 0..3 {
            let _ = context.run_ui(input.clone(), |ui| {
                toasts.show(ui.ctx());
            });
        }
        let places: Vec<Rect> = (3..=6u64)
            .map(|n| {
                context
                    .memory(|memory| memory.area_rect(Id::new("wiz_toast").with(n)))
                    .expect("a toast")
            })
            .collect();
        for pair in places.windows(2) {
            assert!(pair[0].bottom() <= pair[1].top(), "{places:?}");
        }
        for place in &places {
            assert!(place.left() >= 0.0 && place.right() <= 200.0, "{place:?}");
        }
    }

    #[test]
    fn a_waiting_message_asks_for_one_late_frame_only() {
        let context = context();
        let mut toasts = one();
        for n in 0..5 {
            at(&context, 1.0 + f64::from(n) * 0.02, &mut toasts, vec![]);
        }
        let output = frame_at(&context, Some(1.2), vec![], |ui| toasts.show(ui.ctx())).1;
        let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        assert!(
            delay.as_secs_f32() > 3.0 && delay.as_secs_f32() <= STAY,
            "{delay:?}"
        );
    }
}
