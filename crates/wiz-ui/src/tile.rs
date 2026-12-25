//! A square button that is on or off, as in quick settings.

use egui::{
    CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, WidgetType,
    pos2, vec2,
};

use crate::control::{self, PANEL_RADIUS, RADIUS};
use crate::icons::{self, Icon};
use crate::{fonts, metrics, palette::blend};

const SIZE: f32 = 96.0;
const ICON: f32 = 24.0;
const DETAILS: f32 = 28.0;
const PAD: f32 = 6.0;

/// What happened to a [`Tile`].
pub struct TileResponse {
    /// The tile itself. `changed()` when it was switched.
    pub response: Response,
    /// The strip that opens the details, when the tile has one.
    pub details: Option<Response>,
}

/// An icon, a name and an on or off state.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use wiz_ui::{Icon, Tile};
/// let mut on = true;
/// let tile = Tile::new(Icon::Network, "Wi-Fi", &mut on).details("Choose a network");
/// if tile.show(ui).details.is_some_and(|details| details.clicked()) {
///     // open the list of networks
/// }
/// # });
/// ```
#[must_use = "Show it with `show`"]
pub struct Tile<'a> {
    icon: Icon,
    name: &'a str,
    on: &'a mut bool,
    details: Option<&'a str>,
}

impl<'a> Tile<'a> {
    pub fn new(icon: Icon, name: &'a str, on: &'a mut bool) -> Self {
        Self {
            icon,
            name,
            on,
            details: None,
        }
    }

    /// Adds a strip that opens more. `label` says what it opens.
    pub fn details(mut self, label: &'a str) -> Self {
        self.details = Some(label);
        self
    }

    pub fn show(self, ui: &mut Ui) -> TileResponse {
        let side = SIZE.min(ui.available_width());
        let (rect, mut response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
        if response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        let strip = self.details.map(|label| {
            let strip = Rect::from_min_max(pos2(rect.left(), rect.bottom() - DETAILS), rect.max);
            let id = response.id.with("details");
            (strip, ui.interact(strip, id, Sense::click()), label)
        });
        let (on, enabled) = (*self.on, response.enabled());
        response.widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, on, self.name));

        let palette = crate::palette(ui.ctx());
        let held = enabled && response.is_pointer_button_down_on();
        let near = enabled && (response.hovered() || response.has_focus());
        let rest = if on { palette.accent } else { palette.surface };
        let fill = if !enabled {
            blend(palette.surface, palette.accent, if on { 0.18 } else { 0.0 })
        } else if held {
            if on {
                blend(palette.accent, palette.ink, 0.12)
            } else {
                palette.active
            }
        } else if near {
            if on {
                blend(palette.accent, palette.text, 0.14)
            } else {
                palette.hover
            }
        } else {
            rest
        };
        let color = if !enabled {
            control::faded(&palette)
        } else if on {
            palette.ink
        } else {
            palette.text
        };
        let outline = if on && enabled { fill } else { palette.line };
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(PANEL_RADIUS),
            fill,
            Stroke::new(1.0_f32, outline),
            StrokeKind::Inside,
        );
        let main = rect.height() - if strip.is_some() { DETAILS } else { 0.0 };
        let galley = control::line(
            ui,
            self.name,
            metrics::CAPTION,
            fonts::LABEL,
            side - 2.0 * PAD,
        );
        let elided = galley.elided;
        let block = ICON + PAD + galley.size().y;
        let top = rect.top() + (main - block).max(0.0) * 0.5;
        let icon = Rect::from_min_size(pos2(rect.center().x - ICON * 0.5, top), Vec2::splat(ICON));
        let painter = painter.with_clip_rect(rect.intersect(ui.clip_rect()));
        icons::paint(&painter, icon, self.icon, color, color);
        let at = pos2(rect.center().x - galley.size().x * 0.5, top + ICON + PAD);
        painter.galley(at, galley, color);
        if response.has_focus() {
            control::focus_ring(ui.painter(), rect, &palette);
        }

        let details = strip.map(|(strip, details, label)| {
            details
                .widget_info(|| WidgetInfo::labeled(WidgetType::Button, details.enabled(), label));
            let near = enabled && (details.hovered() || details.has_focus());
            if near {
                let fill = if details.is_pointer_button_down_on() {
                    palette.active
                } else {
                    palette.hover
                };
                ui.painter().rect_filled(strip.shrink(2.0), RADIUS, fill);
            }
            ui.painter().hline(
                strip.shrink(PAD).x_range(),
                strip.top(),
                Stroke::new(1.0_f32, blend(outline, color, 0.3)),
            );
            let mark = Rect::from_center_size(strip.center(), vec2(icons::SIZE, icons::SIZE));
            let color = if near { palette.text } else { color };
            icons::paint(ui.painter(), mark, Icon::ChevronRight, color, color);
            if details.has_focus() {
                control::focus_ring(ui.painter(), strip.shrink(2.0), &palette);
            }
            crate::tooltip(details, label)
        });
        let response = if elided {
            crate::tooltip(response, self.name)
        } else {
            response
        };
        TileResponse { response, details }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{click, context, frame, frame_at, key, narrow, node, rests};
    use egui::Key;

    fn draw(ui: &mut Ui, on: &mut bool) -> TileResponse {
        Tile::new(Icon::Network, "Wi-Fi", on)
            .details("Networks")
            .show(ui)
    }

    #[test]
    fn the_tile_switches_and_the_strip_opens_details() {
        let context = context();
        let mut on = false;
        let tile = frame(&context, vec![], |ui| draw(ui, &mut on)).response;
        let top = tile.rect.center_top() + vec2(0.0, 20.0);
        let pressed = click(&context, top, |ui| draw(ui, &mut on));
        assert!(pressed.response.changed() && on);
        let bottom = tile.rect.center_bottom() - vec2(0.0, 10.0);
        let opened = click(&context, bottom, |ui| draw(ui, &mut on));
        assert!(opened.details.is_some_and(|details| details.clicked()));
        assert!(!opened.response.changed() && on);
    }

    #[test]
    fn space_switches_it_and_screen_readers_hear_the_state() {
        let context = context();
        let mut on = false;
        frame(&context, vec![], |ui| draw(ui, &mut on))
            .response
            .request_focus();
        frame(&context, vec![], |ui| draw(ui, &mut on));
        let (_, output) = frame_at(&context, None, key(Key::Space), |ui| draw(ui, &mut on));
        assert!(on);
        assert_eq!(
            node(&output, "Wi-Fi").toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        node(&output, "Networks");
    }

    #[test]
    fn it_keeps_inside_a_narrow_place_and_is_quiet_when_off_or_at_rest() {
        let context = context();
        let mut on = false;
        let tile = frame(&context, vec![], |ui| {
            narrow(ui, 50.0, |ui| draw(ui, &mut on))
        });
        assert!(tile.response.rect.width() <= 50.0);
        let mut off = |ui: &mut Ui| ui.add_enabled_ui(false, |ui| draw(ui, &mut on)).inner;
        let at = frame(&context, vec![], &mut off).response.rect.center();
        click(&context, at, off);
        assert!(!on);
        assert!(rests(&context, |ui| {
            draw(ui, &mut on);
        }));
    }
}
