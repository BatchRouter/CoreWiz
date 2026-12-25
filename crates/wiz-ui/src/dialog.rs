//! A question over the window.

use egui::{
    Align, Context, CornerRadius, EventFilter, Frame, Id, Key, Label, Layout, Margin, Modal,
    Modifiers, Response, RichText, Sense, Stroke, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::control::{self, PANEL_RADIUS, RADIUS, Touch};
use crate::{CONTROL_HEIGHT, button::Button, button::Role, fonts, metrics, palette::blend};

const WIDTH: f32 = 360.0;
const TITLE: f32 = 16.0;

/// A title, a sentence or two and two answers. The rest of the window is dimmed
/// and takes no clicks. The safe answer has the focus; Escape and a click
/// outside give it too.
///
/// ```
/// # let context = egui::Context::default();
/// # let _ = context.run_ui(Default::default(), |ui| {
/// let dialog = wiz_ui::Dialog::new("Empty the bin?", "This cannot be undone.");
/// match dialog.yes("Empty").no("Keep").danger().show(ui.ctx()) {
///     Some(true) => { /* empty it */ }
///     Some(false) => { /* stop asking */ }
///     None => {}
/// }
/// # });
/// ```
#[must_use = "Show it with `show`"]
pub struct Dialog<'a> {
    title: &'a str,
    text: &'a str,
    yes: &'a str,
    no: &'a str,
    danger: bool,
}

impl<'a> Dialog<'a> {
    pub fn new(title: &'a str, text: &'a str) -> Self {
        Self {
            title,
            text,
            yes: "OK",
            no: "Cancel",
            danger: false,
        }
    }

    /// The answer that does it.
    pub fn yes(mut self, label: &'a str) -> Self {
        self.yes = label;
        self
    }

    /// The safe answer.
    pub fn no(mut self, label: &'a str) -> Self {
        self.no = label;
        self
    }

    /// Draws the answer that does it in the danger color.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Call this in every frame while the question is open. `Some(true)` is
    /// yes, `Some(false)` is no.
    pub fn show(self, context: &Context) -> Option<bool> {
        let palette = crate::palette(context);
        let frame = Frame::new()
            .fill(palette.panel)
            .stroke(Stroke::new(1.0_f32, palette.line))
            .corner_radius(CornerRadius::same(PANEL_RADIUS))
            .inner_margin(Margin::same(metrics::CARD_PADDING as i8));
        let width = WIDTH.min(
            context.content_rect().width() - frame.total_margin().sum().x - metrics::SECTION_GAP,
        );
        let id = Id::new("wiz_dialog").with(self.title);
        let modal = Modal::new(id)
            .backdrop_color(palette.bg.gamma_multiply(0.75))
            .frame(frame)
            .show(context, |ui| {
                ui.set_width(width);
                self.contents(ui, width)
            });
        let (yes, no) = &modal.inner;
        let top = modal.is_top_modal || context.memory(|memory| memory.top_modal_layer().is_none());
        if top {
            hold_focus(context, yes, no);
        }
        if yes.clicked() {
            Some(true)
        } else if no.clicked() || modal.should_close() {
            Some(false)
        } else {
            None
        }
    }

    /// Returns the two buttons.
    fn contents(&self, ui: &mut Ui, width: f32) -> (Response, Response) {
        let palette = crate::palette(ui.ctx());
        let title = control::line(ui, self.title, TITLE, fonts::HEADING, width);
        let elided = title.elided;
        let (rect, response) = ui.allocate_exact_size(vec2(width, title.size().y), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, self.title));
        ui.painter().galley(rect.min, title, palette.text);
        if elided {
            crate::tooltip(response, self.title);
        }
        ui.add(Label::new(RichText::new(self.text).color(palette.muted)).wrap());
        ui.add_space(metrics::SPACE[2]);

        let needed: f32 = [self.yes, self.no]
            .map(|label| {
                control::line(ui, label, metrics::BODY, fonts::BRAND, f32::INFINITY)
                    .size()
                    .x
                    + 2.0 * metrics::ACTION_PADDING
            })
            .iter()
            .sum();
        let yes = |ui: &mut Ui| {
            if self.danger {
                danger_button(ui, self.yes)
            } else {
                ui.add(Button::new(Role::Primary, None, self.yes))
            }
        };
        let no = |ui: &mut Ui| ui.add(Button::new(Role::Secondary, None, self.no));
        if needed + metrics::GAP <= width {
            let size = vec2(width, CONTROL_HEIGHT);
            ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                (yes(ui), no(ui))
            })
            .inner
        } else {
            (yes(ui), no(ui))
        }
    }
}

/// Keeps the focus on the two answers, the safe one first.
fn hold_focus(context: &Context, yes: &Response, no: &Response) {
    let other = if yes.has_focus() {
        no
    } else if no.has_focus() {
        yes
    } else {
        no.request_focus();
        context.request_repaint();
        return;
    };
    let focused = if other.id == no.id { yes } else { no };
    context.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            focused.id,
            EventFilter {
                tab: true,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
            },
        );
    });
    let moved = context.input_mut(|input| {
        [
            Key::Tab,
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::ArrowUp,
            Key::ArrowDown,
        ]
        .into_iter()
        .filter(|&key| input.consume_key(Modifiers::NONE, key))
        .count()
    });
    if moved % 2 == 1 {
        other.request_focus();
        context.request_repaint();
    }
}

fn danger_button(ui: &mut Ui, label: &str) -> Response {
    let palette = crate::palette(ui.ctx());
    let room = ui.available_width() - 2.0 * metrics::ACTION_PADDING;
    let galley = control::line(ui, label, metrics::BODY, fonts::BRAND, room);
    let size = vec2(
        galley.size().x + 2.0 * metrics::ACTION_PADDING,
        CONTROL_HEIGHT,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));
    let red = crate::palette::DANGER;
    let touch = Touch::of(ui, &response, response.hovered() || response.has_focus());
    let (near, held) = (blend(red, palette.text, 0.2), blend(red, palette.ink, 0.12));
    let fill = touch.color(red, near, held);
    let painter = ui.painter();
    painter.rect_filled(rect, RADIUS, fill);
    if response.has_focus() {
        control::focus_ring(painter, rect, &palette);
    }
    let at = pos2(
        rect.left() + metrics::ACTION_PADDING,
        rect.center().y - galley.size().y * 0.5,
    );
    painter.galley(at, galley, palette.ink);
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{SCREEN, click, context, frame, frame_at, key, node, rests};
    use egui::Pos2;

    fn ask(ui: &mut Ui) -> Option<bool> {
        Dialog::new("Delete the folder?", "Everything in it is lost.")
            .yes("Delete")
            .no("Keep")
            .danger()
            .show(ui.ctx())
    }

    /// The dialog after it has settled.
    fn open(context: &Context) {
        for _ in 0..3 {
            assert_eq!(frame(context, vec![], ask), None);
        }
    }

    fn place(context: &Context, label: &str) -> Pos2 {
        let output = frame_at(context, None, vec![], ask).1;
        let bounds = node(&output, label).bounds().expect("a place");
        let scale = f64::from(context.pixels_per_point());
        pos2(
            ((bounds.x0 + bounds.x1) * 0.5 / scale) as f32,
            ((bounds.y0 + bounds.y1) * 0.5 / scale) as f32,
        )
    }

    #[test]
    fn enter_gives_the_safe_answer_and_the_focus_stays_inside() {
        let context = context();
        open(&context);
        assert_eq!(frame(&context, key(Key::Enter), ask), Some(false));

        for (presses, answer) in [(1, true), (2, false), (3, true)] {
            let context = self::context();
            open(&context);
            for _ in 0..presses {
                assert_eq!(frame(&context, key(Key::Tab), ask), None);
                frame(&context, vec![], ask);
            }
            assert_eq!(frame(&context, key(Key::Enter), ask), Some(answer));
        }
    }

    #[test]
    fn escape_and_a_click_outside_mean_no() {
        let context = context();
        open(&context);
        assert_eq!(frame(&context, key(Key::Escape), ask), Some(false));
        let context = self::context();
        open(&context);
        assert_eq!(click(&context, pos2(5.0, 5.0), ask), Some(false));
    }

    #[test]
    fn a_click_answers_in_the_same_frame_and_nothing_behind_takes_it() {
        let context = context();
        let mut behind = false;
        let mut both = |ui: &mut Ui| {
            behind |= ui.button("Behind").clicked();
            ask(ui)
        };
        for _ in 0..3 {
            frame(&context, vec![], &mut both);
        }
        assert_eq!(click(&context, pos2(20.0, 10.0), &mut both), Some(false));
        assert!(!behind);
        let context = self::context();
        open(&context);
        let at = place(&context, "Delete");
        assert_eq!(click(&context, at, ask), Some(true));
    }

    #[test]
    fn it_fits_a_narrow_window_and_rests() {
        let context = context();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(150.0, 400.0))),
            ..Default::default()
        };
        for _ in 0..3 {
            let _ = context.run_ui(input.clone(), |ui| {
                ask(ui);
            });
        }
        let area = context
            .memory(|memory| memory.area_rect(Id::new("wiz_dialog").with("Delete the folder?")))
            .expect("a dialog");
        assert!(area.width() <= SCREEN.width());
        let output = context.run_ui(input, |ui| {
            ask(ui);
        });
        for label in ["Delete", "Keep"] {
            let bounds = node(&output, label).bounds().expect("a place");
            let scale = f64::from(context.pixels_per_point());
            assert!(
                bounds.x0 / scale >= 0.0 && bounds.x1 / scale <= 150.0,
                "{label}"
            );
        }
        let context = self::context();
        assert!(rests(&context, |ui| {
            ask(ui);
        }));
    }
}
