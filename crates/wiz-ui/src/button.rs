//! Icon and label buttons shared by the Wiz app headers and toolbars.
//!
//! All roles share one height ([`crate::CONTROL_HEIGHT`]), corner radius,
//! icon size and spacing. Colours come from the palette set by
//! [`crate::configure_product`].

use egui::{
    Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, Widget,
    WidgetInfo, WidgetType, vec2,
};

use crate::control::{ICON_PADDING, RADIUS, Touch, focus_ring};
use crate::icons::{self, Icon};
use crate::palette::{Palette, blend};

const PADDING: f32 = crate::metrics::ACTION_PADDING;
const GAP: f32 = crate::metrics::GAP;
const CHEVRON: f32 = 14.0;

/// What the button does, which sets its emphasis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The one main action of a screen: accent fill.
    Primary,
    /// Other actions: raised fill with a border.
    Secondary,
    /// Low-emphasis actions in bars and menus: no fill until hovered.
    Quiet,
    /// A view switch in the header; `selected` marks the current view.
    Tab { selected: bool },
}

/// A button with an optional [`Icon`] and a label.
///
/// ```ignore
/// if ui.add(wiz_ui::Button::primary(Icon::Plus, "New scan")).clicked() { … }
/// ui.add_enabled(can_rebuild, wiz_ui::Button::secondary(Icon::Refresh, "Rebuild index"));
/// ```
#[must_use = "add the button with `ui.add`"]
pub struct Button<'a> {
    role: Role,
    icon: Option<Icon>,
    label: &'a str,
    show_label: bool,
    menu: bool,
}

impl<'a> Button<'a> {
    pub fn new(role: Role, icon: Option<Icon>, label: &'a str) -> Self {
        Self {
            role,
            icon,
            label,
            show_label: true,
            menu: false,
        }
    }

    pub fn primary(icon: Icon, label: &'a str) -> Self {
        Self::new(Role::Primary, Some(icon), label)
    }

    pub fn secondary(icon: Icon, label: &'a str) -> Self {
        Self::new(Role::Secondary, Some(icon), label)
    }

    pub fn quiet(icon: Icon, label: &'a str) -> Self {
        Self::new(Role::Quiet, Some(icon), label)
    }

    pub fn tab(selected: bool, icon: Icon, label: &'a str) -> Self {
        Self::new(Role::Tab { selected }, Some(icon), label)
    }

    /// A square quiet button. `label` is its tooltip and accessible name.
    pub fn icon(icon: Icon, label: &'a str) -> Self {
        Self::new(Role::Quiet, Some(icon), label).icon_only()
    }

    /// Hide the label (it stays the tooltip and accessible name).
    pub fn icon_only(mut self) -> Self {
        self.show_label = false;
        self
    }

    /// Add a trailing chevron that marks a button which opens a menu.
    pub fn menu_indicator(mut self) -> Self {
        self.menu = true;
        self
    }
}

struct Colors {
    fill: Color32,
    stroke: Stroke,
    text: Color32,
    detail: Color32,
}

fn colors(palette: &Palette, role: Role, enabled: bool, touch: Touch) -> Colors {
    let none = Stroke::NONE;
    let clear = touch.color(Color32::TRANSPARENT, palette.hover, palette.active);
    let quiet = blend(palette.muted, palette.text, touch.near);
    if !enabled {
        let text = crate::control::faded(palette);
        return Colors {
            fill: match role {
                Role::Primary => blend(palette.surface, palette.accent, 0.18),
                Role::Secondary => palette.surface,
                _ => Color32::TRANSPARENT,
            },
            stroke: if role == Role::Secondary {
                Stroke::new(1.0_f32, blend(palette.line, palette.panel, 0.4))
            } else {
                none
            },
            text,
            detail: text,
        };
    }
    match role {
        Role::Primary => Colors {
            fill: touch.color(
                palette.accent,
                blend(palette.accent, palette.strong(), 0.14),
                blend(palette.accent, palette.ink, 0.12),
            ),
            stroke: none,
            text: palette.ink,
            detail: palette.ink,
        },
        Role::Secondary => Colors {
            fill: touch.color(palette.surface, palette.hover, palette.active),
            stroke: Stroke::new(
                1.0_f32,
                blend(palette.line, palette.accent, 0.35 * touch.near),
            ),
            text: palette.text,
            detail: palette.accent,
        },
        Role::Quiet => Colors {
            fill: clear,
            stroke: none,
            text: quiet,
            detail: palette.accent,
        },
        Role::Tab { selected } => Colors {
            fill: if selected {
                blend(palette.panel, palette.accent, 0.14)
            } else {
                clear
            },
            stroke: none,
            text: if selected { palette.accent } else { quiet },
            detail: palette.accent,
        },
    }
}

impl Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let font = TextStyle::Button.resolve(ui.style());
        let weight = if self.role == Role::Primary {
            crate::fonts::BRAND
        } else {
            crate::fonts::LABEL
        };
        let font = crate::fonts::font(ui.ctx(), font.size, weight);
        let galley = self.show_label.then(|| {
            ui.painter()
                .layout_no_wrap(self.label.to_owned(), font, Color32::PLACEHOLDER)
        });
        let height = crate::CONTROL_HEIGHT;
        let width = match (&galley, self.icon) {
            (None, _) => height,
            (Some(galley), Some(_)) => ICON_PADDING + icons::SIZE + GAP + galley.size().x + PADDING,
            (Some(galley), None) => PADDING * 2.0 + galley.size().x,
        } + if self.menu { CHEVRON + 4.0 } else { 0.0 };
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let label = self.label;
        response.widget_info(|| match self.role {
            Role::Tab { selected } => WidgetInfo::selected(
                WidgetType::SelectableLabel,
                ui.is_enabled(),
                selected,
                label,
            ),
            _ => WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label),
        });
        let touch = Touch::of(ui, &response, response.hovered() || response.has_focus());
        if ui.is_rect_visible(rect) {
            let palette = crate::palette(ui.ctx());
            let colors = colors(&palette, self.role, response.enabled(), touch);
            let painter = ui.painter();
            painter.rect(
                rect,
                CornerRadius::same(RADIUS),
                colors.fill,
                colors.stroke,
                StrokeKind::Inside,
            );
            if response.has_focus() {
                focus_ring(painter, rect, &palette);
            }
            let mut x = rect.left()
                + match (&galley, self.icon) {
                    (None, _) => (height - icons::SIZE) * 0.5,
                    (Some(_), Some(_)) => ICON_PADDING,
                    (Some(_), None) => PADDING,
                };
            if let Some(icon) = self.icon {
                let icon_rect = Rect::from_min_size(
                    egui::pos2(x, rect.center().y - icons::SIZE * 0.5),
                    Vec2::splat(icons::SIZE),
                );
                icons::paint(painter, icon_rect, icon, colors.text, colors.detail);
                x += icons::SIZE + GAP;
            }
            if let Some(galley) = galley {
                let y = rect.center().y - galley.size().y * 0.5;
                x += galley.size().x;
                painter.galley(egui::pos2(x - galley.size().x, y), galley, colors.text);
            }
            if self.menu {
                let chevron = Rect::from_center_size(
                    egui::pos2(
                        rect.right() - PADDING * 0.5 - CHEVRON * 0.5,
                        rect.center().y,
                    ),
                    Vec2::splat(CHEVRON),
                );
                icons::paint(
                    painter,
                    chevron,
                    Icon::ChevronDown,
                    colors.text,
                    colors.text,
                );
            }
        }
        if self.show_label || !response.enabled() {
            response
        } else {
            crate::tooltip(response, label)
        }
    }
}

/// A button that opens a menu below it. Returns the menu's result while open.
pub fn menu<R>(
    ui: &mut Ui,
    button: Button<'_>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> (Response, Option<R>) {
    let response = ui.add(button.menu_indicator());
    let inner = egui::Popup::menu(&response)
        .show(add_contents)
        .map(|inner| inner.inner);
    (response, inner)
}
