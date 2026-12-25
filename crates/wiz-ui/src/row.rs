//! A row of a list.

use egui::{
    Align, Color32, InnerResponse, Layout, Rect, Response, Sense, TextureId, Ui, UiBuilder, Vec2,
    Widget, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::control::{self, RADIUS};
use crate::icons::{self, Icon};
use crate::{fonts, metrics, palette::blend};

const ONE_LINE: f32 = 40.0;
const TWO_LINES: f32 = 48.0;
const ICON: f32 = 20.0;
const PICTURE: f32 = 32.0;
const PAD: f32 = metrics::SPACE[1];
const GAP: f32 = metrics::SPACE[2];

/// An icon or a picture, a title, one quieter line and room for a control.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use wiz_ui::{Icon, Row};
/// let mut on = true;
/// Row::new("Wi-Fi")
///     .line("Connected")
///     .icon(Icon::Network)
///     .show_with(ui, |ui| wiz_ui::switch(ui, &mut on, "Wi-Fi on"));
/// if Row::new("Documents").icon(Icon::Folder).clickable().show(ui).clicked() {
///     // open it
/// }
/// # });
/// ```
#[must_use = "Show it with `show` or `ui.add`"]
pub struct Row<'a> {
    title: &'a str,
    line: Option<&'a str>,
    icon: Option<Icon>,
    picture: Option<TextureId>,
    chosen: bool,
    clickable: bool,
    error: bool,
}

impl<'a> Row<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            line: None,
            icon: None,
            picture: None,
            chosen: false,
            clickable: false,
            error: false,
        }
    }

    /// The quieter line under the title.
    pub fn line(mut self, line: &'a str) -> Self {
        self.line = Some(line);
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A square picture in place of the icon.
    pub fn picture(mut self, picture: TextureId) -> Self {
        self.picture = Some(picture);
        self
    }

    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    /// The whole row is a button.
    pub fn clickable(mut self) -> Self {
        self.clickable = true;
        self
    }

    /// Says what went wrong in the place of the quieter line.
    pub fn error(mut self, message: &'a str) -> Self {
        self.line = Some(message);
        self.error = true;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        self.show_with(ui, |_| {}).response
    }

    /// With a control on the right. Clicks on the control are not the row's.
    pub fn show_with<R>(self, ui: &mut Ui, control: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let height = if self.line.is_some() {
            TWO_LINES
        } else {
            ONE_LINE
        };
        let sense = if self.clickable {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), sense);
        let palette = crate::palette(ui.ctx());
        let enabled = response.enabled();
        let near = self.clickable && enabled && response.contains_pointer();
        let fill = if self.chosen {
            blend(palette.panel, palette.accent, 0.14)
        } else if near && response.is_pointer_button_down_on() {
            palette.active
        } else if near {
            palette.hover
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, RADIUS, fill);
        if response.has_focus() {
            control::focus_ring(ui.painter(), rect, &palette);
        }

        let inner = rect.shrink2(vec2(PAD, 0.0));
        let mut side = ui.new_child(
            UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::right_to_left(Align::Center)),
        );
        let result = control(&mut side);
        let used = side.min_rect();
        let right = if used.width() > 0.0 {
            used.left() - GAP
        } else {
            inner.right()
        };

        let mut left = inner.left();
        let color = if !enabled {
            control::faded(&palette)
        } else if self.chosen {
            palette.accent
        } else {
            palette.muted
        };
        if let Some(picture) = self.picture {
            let place = Rect::from_min_size(
                pos2(left, rect.center().y - PICTURE * 0.5),
                Vec2::splat(PICTURE),
            );
            let tint = if enabled {
                Color32::WHITE
            } else {
                Color32::WHITE.gamma_multiply(0.4)
            };
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(picture, place, whole, tint);
            left = place.right() + GAP;
        } else if let Some(icon) = self.icon {
            let place =
                Rect::from_min_size(pos2(left, rect.center().y - ICON * 0.5), Vec2::splat(ICON));
            icons::paint(ui.painter(), place, icon, color, color);
            left = place.right() + GAP;
        }

        let room = right - left;
        let title = control::line(ui, self.title, metrics::BODY, fonts::LABEL, room);
        let line = self
            .line
            .map(|line| control::line(ui, line, metrics::CAPTION, fonts::REGULAR, room));
        let elided = title.elided || line.as_ref().is_some_and(|line| line.elided);
        let text_height = title.size().y + line.as_ref().map_or(0.0, |line| line.size().y);
        let top = rect.center().y - text_height * 0.5;
        if room > 0.0 {
            let clip = Rect::from_min_max(pos2(left, rect.top()), pos2(right, rect.bottom()));
            let painter = ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()));
            let title_color = if enabled {
                palette.text
            } else {
                control::faded(&palette)
            };
            let below = top + title.size().y;
            painter.galley(pos2(left, top), title, title_color);
            if let Some(line) = line {
                let line_color = if !enabled {
                    control::faded(&palette)
                } else if self.error {
                    crate::palette::DANGER
                } else {
                    palette.muted
                };
                painter.galley(pos2(left, below), line, line_color);
            }
        }

        let full = match self.line {
            Some(line) => format!("{}\n{line}", self.title),
            None => self.title.to_owned(),
        };
        response.widget_info(|| {
            if self.clickable {
                WidgetInfo::selected(WidgetType::SelectableLabel, enabled, self.chosen, &full)
            } else {
                WidgetInfo::labeled(WidgetType::Label, enabled, &full)
            }
        });
        let response = if elided {
            crate::tooltip(response, &full)
        } else {
            response
        };
        InnerResponse::new(result, response)
    }
}

impl Widget for Row<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{click, context, frame, frame_at, key, narrow, node, rests};
    use egui::{Key, Shape};

    #[test]
    fn a_click_and_the_keys_press_the_row_but_not_through_its_control() {
        let context = context();
        let mut on = false;
        let mut row = |ui: &mut Ui| {
            Row::new("Wi-Fi")
                .line("Connected")
                .icon(Icon::Network)
                .clickable()
                .show_with(ui, |ui| crate::switch(ui, &mut on, "On"))
        };
        let first = frame(&context, vec![], &mut row);
        let (left, switch) = (first.response.rect.left_center(), first.inner.rect.center());
        let pressed = click(&context, left + vec2(60.0, 0.0), &mut row);
        assert!(pressed.response.clicked() && !pressed.inner.changed());
        let toggled = click(&context, switch, &mut row);
        assert!(toggled.inner.changed() && !toggled.response.clicked());
        first.response.request_focus();
        frame(&context, vec![], &mut row);
        assert!(
            frame(&context, key(Key::Enter), &mut row)
                .response
                .clicked()
        );
    }

    #[test]
    fn a_narrow_row_cuts_its_texts_and_says_them_in_full() {
        let context = context();
        let (response, output) = frame_at(&context, None, vec![], |ui| {
            narrow(ui, 120.0, |ui| {
                Row::new("A very long title that cannot fit")
                    .line("And a quieter line that is long as well")
                    .icon(Icon::File)
                    .show(ui)
            })
        });
        assert!(response.rect.width() <= 120.0 && response.rect.height() == TWO_LINES);
        for shape in &output.shapes {
            if let Shape::Text(text) = &shape.shape {
                assert!(text.galley.elided);
                assert!(text.visual_bounding_rect().right() <= response.rect.right() + 0.5);
            }
        }
        let full = "A very long title that cannot fit\nAnd a quieter line that is long as well";
        node(&output, full);
    }

    #[test]
    fn off_it_takes_no_click_and_at_rest_it_asks_for_nothing() {
        let context = context();
        let mut off = |ui: &mut Ui| {
            ui.add_enabled_ui(false, |ui| Row::new("Off").clickable().show(ui))
                .inner
        };
        let at = frame(&context, vec![], &mut off).rect.center();
        assert!(!click(&context, at, off).clicked());
        assert!(rests(&context, |ui| {
            Row::new("Still").chosen(true).clickable().show(ui);
        }));
    }
}
