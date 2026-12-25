//! A page with nothing on it.

use egui::{
    Align, Layout, Response, Sense, Ui, Vec2, WidgetInfo, WidgetType,
    text::{LayoutJob, TextFormat},
    vec2,
};

use crate::button::{Button, Role};
use crate::control;
use crate::icons::{self, Icon};
use crate::{CONTROL_HEIGHT, fonts, metrics};

const ICON: f32 = 48.0;
const TITLE: f32 = 16.0;
const WIDTH: f32 = 320.0;
const GAP: f32 = metrics::SPACE[1];

/// A large quiet icon, a title, one sentence and perhaps a button, in the
/// middle of the space that is there.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use wiz_ui::{Empty, Icon};
/// let empty = Empty::new(Icon::Folder, "No files yet", "Files you add show here.");
/// if empty.button("Add files").show(ui).is_some_and(|button| button.clicked()) {
///     // add them
/// }
/// # });
/// ```
#[must_use = "Show it with `show`"]
pub struct Empty<'a> {
    icon: Icon,
    title: &'a str,
    sentence: &'a str,
    button: Option<&'a str>,
    error: bool,
}

impl<'a> Empty<'a> {
    pub fn new(icon: Icon, title: &'a str, sentence: &'a str) -> Self {
        Self {
            icon,
            title,
            sentence,
            button: None,
            error: false,
        }
    }

    pub fn button(mut self, label: &'a str) -> Self {
        self.button = Some(label);
        self
    }

    /// Draws the icon in the danger color, for a page that failed to load.
    pub fn error(mut self) -> Self {
        self.error = true;
        self
    }

    /// Returns the button's response.
    pub fn show(self, ui: &mut Ui) -> Option<Response> {
        let palette = crate::palette(ui.ctx());
        let available = ui.available_width();
        let width = WIDTH.min(available);
        let title = control::line(ui, self.title, TITLE, fonts::HEADING, available);
        let font = fonts::font(ui.ctx(), metrics::BODY, fonts::REGULAR);
        let mut job = LayoutJob::default();
        job.append(self.sentence, 0.0, TextFormat::simple(font, palette.muted));
        job.wrap.max_width = width;
        job.halign = Align::Center;
        let sentence = ui.painter().layout_job(job);

        let button = if self.button.is_some() {
            metrics::SPACE[3] + CONTROL_HEIGHT
        } else {
            0.0
        };
        let height = ICON + metrics::SPACE[2] + title.size().y + GAP + sentence.size().y + button;
        let room = ui.available_height();
        // In something that scrolls there is no middle to go to.
        let above = if room.is_finite() {
            ((room - height) * 0.5).max(0.0)
        } else {
            0.0
        };
        ui.allocate_ui_with_layout(
            vec2(available, above + height),
            Layout::top_down(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(above);
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(ICON), Sense::hover());
                let quiet = if self.error {
                    crate::palette::DANGER
                } else {
                    control::faded(&palette)
                };
                icons::paint(ui.painter(), rect, self.icon, quiet, quiet);
                ui.add_space(metrics::SPACE[2]);

                let elided = title.elided;
                let (rect, response) = ui.allocate_exact_size(title.size(), Sense::hover());
                response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, self.title));
                ui.painter().galley(rect.min, title, palette.text);
                if elided {
                    crate::tooltip(response, self.title);
                }
                ui.add_space(GAP);

                let size = vec2(width, sentence.size().y);
                let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
                response
                    .widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, self.sentence));
                // Centred lines are laid out around the anchor's x.
                ui.painter()
                    .galley(rect.center_top(), sentence, palette.muted);

                self.button.map(|label| {
                    ui.add_space(metrics::SPACE[3]);
                    ui.add(Button::new(Role::Secondary, None, label))
                })
            },
        )
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{SCREEN, click, context, frame, frame_at, key, narrow, rests};
    use egui::{Key, Shape};

    fn draw(ui: &mut Ui) -> Response {
        Empty::new(
            Icon::Folder,
            "No files yet",
            "Files that you add will show up here.",
        )
        .button("Add files")
        .show(ui)
        .expect("a button")
    }

    #[test]
    fn it_sits_in_the_middle_and_its_button_works_at_once() {
        let context = context();
        let button = frame(&context, vec![], draw);
        assert!((button.rect.center().x - SCREEN.center().x).abs() < 2.0);
        assert!(button.rect.bottom() > SCREEN.center().y);
        assert!(button.rect.bottom() < SCREEN.height() - 80.0);
        assert!(click(&context, button.rect.center(), draw).clicked());
        button.request_focus();
        frame(&context, vec![], draw);
        assert!(frame(&context, key(Key::Enter), draw).clicked());
    }

    #[test]
    fn a_narrow_place_wraps_the_sentence_and_cuts_the_title() {
        let context = context();
        let (_, output) = frame_at(&context, None, vec![], |ui| narrow(ui, 80.0, draw));
        let edge = 80.0 + 8.0 + 0.5;
        for shape in &output.shapes {
            if let Shape::Text(text) = &shape.shape
                && !text.galley.job.text.starts_with("Add")
            {
                let drawn = text.visual_bounding_rect();
                assert!(drawn.left() >= 0.0 && drawn.right() <= edge, "{drawn:?}");
            }
        }
    }

    #[test]
    fn at_rest_it_asks_for_nothing() {
        let context = context();
        assert!(rests(&context, |ui| {
            draw(ui);
        }));
    }
}
