//! The app header every Wiz desktop app shares.
//!
//! Left: the product mark and name, then the app's primary actions or views.
//! Right: secondary actions and menus. The bar uses the product palette's
//! `panel` fill with a `line` border below, like the websites' header.

use egui::{Align, Frame, Layout, Margin, RichText, Stroke, Ui, Vec2, vec2};

use crate::palette::Product;

/// Header height, excluding the bottom border.
pub const HEIGHT: f32 = 52.0;
/// Size of the product mark in the header.
pub const MARK_SIZE: f32 = 28.0;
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
        }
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
                    .fill(palette.panel)
                    .inner_margin(Margin::symmetric(16, 0))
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
        let compact = ui.available_width() < COMPACT_WIDTH;
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), HEIGHT),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                crate::mark::show(ui, self.product, MARK_SIZE).on_hover_text(self.product.name());
                if !compact {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(self.product.name())
                            .size(18.0)
                            .color(palette.text)
                            .strong(),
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
