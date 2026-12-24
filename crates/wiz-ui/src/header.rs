//! The app header every Wiz desktop app shares.
//!
//! Left: the product mark and name, then the app's primary actions or views.
//! Right: secondary actions and menus. The bar uses the product palette's
//! `bg` fill with a `line` border below, like the websites' header.

use egui::{Align, Frame, Layout, Margin, Stroke, Ui, Vec2, vec2};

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
pub struct Header {
    product: Product,
    id: egui::Id,
    window: bool,
    title: Option<&'static str>,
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

impl Header {
    pub fn new(product: Product) -> Self {
        Self {
            product,
            id: egui::Id::new("wiz_ui_header"),
            window: false,
            title: None,
        }
    }

    /// Show this name beside the mark instead of the product's, for a window
    /// that belongs to the system more than to one app.
    pub fn title(mut self, title: &'static str) -> Self {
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
            crate::window::edges(ui);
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
                crate::mark::show(ui, self.product, MARK_SIZE).on_hover_text(name);
                if !compact {
                    ui.add_space(4.0);
                    ui.label(
                        crate::fonts::weight(ui.ctx(), name, crate::fonts::BRAND)
                            .size(18.0)
                            .color(palette.text),
                    );
                }
                add_contents(&mut HeaderBar { ui })
            },
        )
        .inner
    }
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
