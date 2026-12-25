//! The app header every Wiz desktop app shares.
//!
//! Left: the product mark and name, then the app's primary actions or views.
//! Right: secondary actions and menus. The bar uses the product palette's
//! `bg` fill with a `line` border below, like the websites' header.

use egui::{Align, Frame, Label, Layout, Margin, Stroke, TextureHandle, Ui, Vec2, vec2};

use crate::palette::Product;

/// Header height, excluding the bottom border.
pub const HEIGHT: f32 = 52.0;
/// Size of the product mark in the header.
pub const MARK_SIZE: f32 = 32.0;
/// Space between the window buttons and the window's edge.
pub const WINDOW_MARGIN: f32 = 8.0;
/// Below this width the product name is hidden and only the mark shows.
pub const COMPACT_WIDTH: f32 = 620.0;

/// ```ignore
/// wiz_ui::Header::new(Product::SpaceWiz).show_inside(root_ui, |bar| {
///     bar.leading(|ui| {
///         ui.add(Button::tab(true, Icon::Map, "Explorer"));
///     });
///     bar.trailing(|ui| {
///         ui.add(Button::primary(Icon::Scan, "New scan"));
///     });
/// });
/// ```
pub struct Header<'a> {
    product: Product,
    id: egui::Id,
    window: bool,
    title: Option<&'a str>,
    mark: Mark<'a>,
}

/// What stands at the left end.
#[derive(Clone, Copy)]
enum Mark<'a> {
    Product,
    App(Option<&'a TextureHandle>),
}

/// The two sections of a [`Header`], filled in order by one closure so both
/// can use the app's state.
pub struct HeaderBar<'u> {
    ui: &'u mut Ui,
}

impl HeaderBar<'_> {
    /// Primary actions or view tabs after the product name, left to right,
    /// set off from the name by a divider.
    pub fn leading<R>(&mut self, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
        self.ui.add_space(10.0);
        divider(self.ui);
        self.ui.add_space(10.0);
        add_contents(self.ui)
    }

    /// Secondary actions and menus from the right edge inwards: the first
    /// widget added is the rightmost. Call this after [`Self::leading`].
    pub fn trailing<R>(&mut self, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
        self.ui
            .with_layout(Layout::right_to_left(Align::Center), add_contents)
            .inner
    }
}

impl<'a> Header<'a> {
    pub fn new(product: Product) -> Self {
        Self {
            product,
            id: egui::Id::new("wiz_ui_header"),
            window: false,
            title: None,
            mark: Mark::Product,
        }
    }

    /// The header for a window of any app, drawn by the window manager.
    /// Without a picture, the first letter of the name takes its place.
    pub fn for_app(name: &'a str, picture: Option<&'a TextureHandle>) -> Self {
        Self {
            title: Some(name),
            mark: Mark::App(picture),
            ..Self::new(Product::ShellWiz)
        }
    }

    /// Show this name beside the mark instead of the product's, for a window
    /// that belongs to the system more than to one app.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// Let this header replace the system's title bar. Create the window with
    /// [`crate::window::frameless`].
    pub fn window(mut self) -> Self {
        self.window = true;
        self
    }

    /// Use a different panel id when an app shows more than one header.
    pub fn id(mut self, id: impl std::hash::Hash) -> Self {
        self.id = egui::Id::new(id);
        self
    }

    /// Show the header as a top panel of `root_ui`.
    pub fn show_inside<R>(
        self,
        root_ui: &mut Ui,
        add_contents: impl FnOnce(&mut HeaderBar<'_>) -> R,
    ) -> R {
        let palette = crate::palette(root_ui.ctx());
        egui::Panel::top(self.id)
            .exact_size(HEIGHT)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(palette.bg)
                    .inner_margin(Margin {
                        left: 16,
                        right: if self.window { WINDOW_MARGIN as i8 } else { 16 },
                        ..Margin::ZERO
                    })
                    .stroke(Stroke::NONE),
            )
            .show_inside(root_ui, |ui| {
                let border = ui.max_rect();
                ui.painter().hline(
                    border.x_range().expand(16.0),
                    border.bottom() - 0.5,
                    Stroke::new(1.0_f32, palette.line),
                );
                self.contents(ui, add_contents)
            })
            .inner
    }

    /// Lay the header out in `ui` without its own panel, for apps that
    /// place it themselves.
    pub fn contents<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut HeaderBar<'_>) -> R) -> R {
        let palette = crate::palette(ui.ctx());
        // A window that is named after what it does is lost without its name.
        let enough = self.title.map_or(COMPACT_WIDTH, |_| 320.0);
        let compact = ui.available_width() < enough;
        let mut width = ui.available_width();
        if self.window {
            let bar = egui::Rect::from_min_size(ui.max_rect().min, vec2(width, HEIGHT));
            crate::window::drag_area(ui, bar.expand2(vec2(16.0, 0.0)));
            crate::window::controls(ui, bar);
            // The window manager has the edges of the whole window in hand.
            if matches!(self.mark, Mark::Product) {
                crate::window::edges(ui);
            }
            width -= crate::window::CONTROLS_WIDTH + 10.0;
        }
        ui.allocate_ui_with_layout(
            vec2(width, HEIGHT),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                if self.window {
                    // Dragging the name moves the window.
                    ui.style_mut().interaction.selectable_labels = false;
                }
                let name = self.title.unwrap_or(self.product.name());
                let quiet = self.window && !crate::window::in_use(ui.ctx());
                let color = if quiet {
                    palette.muted.gamma_multiply(crate::window::QUIET)
                } else {
                    palette.text
                };
                ui.scope(|ui| {
                    if quiet {
                        ui.set_opacity(crate::window::QUIET);
                    }
                    match self.mark {
                        Mark::Product => {
                            crate::mark::show(ui, self.product, MARK_SIZE).on_hover_text(name);
                        }
                        Mark::App(picture) => app_mark(ui, name, picture),
                    }
                });
                if !compact && !name.trim().is_empty() {
                    ui.add_space(4.0);
                    let name = crate::fonts::weight(ui.ctx(), name, crate::fonts::BRAND)
                        .size(18.0)
                        .color(color);
                    // The name of a document can be longer than the window is wide.
                    ui.add(Label::new(name).truncate());
                }
                add_contents(&mut HeaderBar { ui })
            },
        )
        .inner
    }
}

fn app_mark(ui: &mut Ui, name: &str, picture: Option<&TextureHandle>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(MARK_SIZE), egui::Sense::hover());
    if let Some(picture) = picture {
        let whole = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        let white = egui::Color32::WHITE;
        ui.painter().image(picture.id(), rect, whole, white);
        return;
    }
    let palette = crate::palette(ui.ctx());
    ui.painter().rect_filled(rect, 8.0, palette.active);
    let letter = name.chars().find(|letter| letter.is_alphanumeric());
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        letter.unwrap_or('?').to_uppercase(),
        crate::fonts::font(ui.ctx(), 18.0, crate::fonts::BRAND),
        palette.text,
    );
}

/// A short vertical rule between header groups.
pub fn divider(ui: &mut Ui) {
    let palette = crate::palette(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, 22.0), egui::Sense::hover());
    ui.painter().vline(
        rect.center().x,
        rect.y_range(),
        Stroke::new(1.0_f32, palette.line),
    );
}

#[cfg(test)]
mod tests {
    use egui::{Context, RawInput, Rect, Shape};

    use super::*;

    /// The texts of a header in a window of this width.
    fn texts(width: f32, name: &str) -> Vec<String> {
        let context = Context::default();
        crate::configure_product_local(&context, Product::ShellWiz);
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, HEIGHT))),
            ..RawInput::default()
        };
        let output = context.run_ui(input, |ui| {
            Header::for_app(name, None).window().show_inside(ui, |_| {});
        });
        let mut found = Vec::new();
        for shape in &output.shapes {
            if let Shape::Text(text) = &shape.shape {
                let right = text.visual_bounding_rect().right();
                let end = width - crate::window::CONTROLS_WIDTH;
                assert!(
                    right < end,
                    "{:?} ends at {right}, not before {end}",
                    text.galley.text()
                );
                found.push(text.galley.text().to_owned());
            }
        }
        found
    }

    #[test]
    fn any_app_gets_a_header_with_its_name_and_letter() {
        assert_eq!(texts(700.0, "Notes"), ["N", "Notes"]);
        assert_eq!(texts(700.0, "élan"), ["É", "élan"]);
        assert_eq!(texts(700.0, "  "), ["?"]);
        assert_eq!(
            texts(250.0, "Notes"),
            ["N"],
            "a small window keeps its buttons"
        );
        // A name that is too long is cut, and never runs under the buttons.
        texts(500.0, &"A very long name of a document ".repeat(9));
    }
}
