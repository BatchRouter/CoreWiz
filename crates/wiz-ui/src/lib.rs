//! Shared visual defaults and form controls for the Wiz desktop apps.

use egui::{Color32, CornerRadius, FontId, Stroke, vec2};

pub const BG: Color32 = Color32::from_rgb(17, 21, 28);
pub const PANEL: Color32 = Color32::from_rgb(23, 28, 37);
pub const SURFACE: Color32 = Color32::from_rgb(30, 36, 47);
pub const LINE: Color32 = Color32::from_rgb(45, 54, 67);
pub const TEXT: Color32 = Color32::from_rgb(235, 239, 244);
pub const MUTED: Color32 = Color32::from_rgb(142, 154, 171);
pub const ACCENT: Color32 = Color32::from_rgb(111, 226, 189);

pub const CONTROL_HEIGHT: f32 = 32.0;

/// Shared logical sizes. Use points in egui and CSS pixels on the web.
pub mod metrics {
    /// Ordered spacing scale, from icon insets through section breaks.
    pub const SPACE: [f32; 9] = [4., 8., 12., 16., 20., 24., 32., 40., 48.];
    /// Inline gap between a control and its label.
    pub const GAP: f32 = SPACE[1];
    /// Horizontal padding for a standard action.
    pub const ACTION_PADDING: f32 = SPACE[2];
    /// Standard card inset.
    pub const CARD_PADDING: f32 = SPACE[3];
    /// Space between related groups.
    pub const SECTION_GAP: f32 = SPACE[5];
    /// Body text and action labels share the same type size.
    pub const BODY: f32 = 14.;
    /// Small labels and help text.
    pub const CAPTION: f32 = 12.;
}

pub fn text_edit<'a>(ui: &egui::Ui, text: &'a mut String) -> egui::TextEdit<'a> {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let row_height = ui.fonts_mut(|fonts| fonts.row_height(&font));
    // TextEdit sizes its frame from the font and margins.
    let vertical_margin = (CONTROL_HEIGHT - row_height).round().max(0.0) as i8;
    egui::TextEdit::singleline(text)
        .font(font)
        .margin(egui::Margin {
            left: 10,
            right: 10,
            top: vertical_margin / 2,
            bottom: vertical_margin - vertical_margin / 2,
        })
        .vertical_align(egui::Align::Center)
}

/// Apply the original Wiz style: the shared defaults with the mint accent.
pub fn configure(context: &egui::Context) {
    context.set_global_style(style(&Palette::LEGACY));
    context.data_mut(|data| data.insert_temp(palette_id(), Palette::LEGACY));
}

/// Apply the shared style in `product`'s colours and the websites' Inter
/// typeface. Shared controls such as [`Header`] and [`Button`] then draw in
/// that palette.
pub fn configure_product(context: &egui::Context, product: Product) {
    fonts::install(context);
    let palette = product.palette();
    let mut style = style(&palette);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, palette.line);
    style.visuals.hyperlink_color = palette.accent;
    context.set_global_style(style);
    context.data_mut(|data| data.insert_temp(palette_id(), palette));
}

/// The palette set by [`configure_product`] or [`configure`].
pub fn palette(context: &egui::Context) -> Palette {
    context
        .data(|data| data.get_temp(palette_id()))
        .unwrap_or(Palette::LEGACY)
}

fn palette_id() -> egui::Id {
    egui::Id::new("wiz_ui_palette")
}

fn style(palette: &Palette) -> egui::Style {
    let mut style = egui::Style {
        visuals: egui::Visuals::dark(),
        ..Default::default()
    };
    style.visuals.panel_fill = palette.bg;
    style.visuals.window_fill = palette.panel;
    style.visuals.extreme_bg_color = palette.bg;
    style.visuals.faint_bg_color = palette.surface;
    style.visuals.override_text_color = Some(palette.text);
    style.visuals.selection.bg_fill = palette.accent.gamma_multiply(0.25);
    style.visuals.selection.stroke = Stroke::new(1.0_f32, palette.accent);
    for (state, fill) in [
        (&mut style.visuals.widgets.inactive, palette.surface),
        (&mut style.visuals.widgets.hovered, palette.hover),
        (&mut style.visuals.widgets.active, palette.active),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0_f32, palette.line);
        state.corner_radius = CornerRadius::same(7);
    }
    style.spacing.item_spacing = vec2(metrics::GAP, metrics::GAP);
    style.spacing.button_padding = vec2(metrics::ACTION_PADDING, 7.0);
    style.spacing.interact_size.y = CONTROL_HEIGHT;
    style
        .text_styles
        .insert(egui::TextStyle::Body, FontId::proportional(metrics::BODY));
    style
        .text_styles
        .insert(egui::TextStyle::Button, FontId::proportional(metrics::BODY));
    style.text_styles.insert(
        egui::TextStyle::Small,
        FontId::proportional(metrics::CAPTION),
    );
    style
}

/// Activity track for a filesystem walk whose final entry count is still unknown.
pub fn activity_bar(ui: &mut egui::Ui) {
    let (track, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 4.0), egui::Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::ProgressIndicator, true, "Scanning files")
    });
    if ui.is_rect_visible(track) {
        let phase = ui.input(|input| input.time).rem_euclid(2.4) / 2.4;
        let width = track.width() * 0.22;
        let offset = (1.0 - (phase * std::f64::consts::TAU).cos()) as f32 * 0.5;
        let left = track.left() + offset * (track.width() - width);
        let marker =
            egui::Rect::from_min_size(egui::pos2(left, track.top()), vec2(width, track.height()));
        let palette = palette(ui.ctx());
        ui.painter().rect_filled(track, 2, palette.line);
        ui.painter().rect_filled(marker, 2, palette.accent);
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(66));
    }
}

pub mod button;
pub mod fonts;
pub mod header;
pub mod icons;
pub mod mark;
pub mod palette;
pub mod selection;
pub mod settings;

pub use button::{Button, Role};
pub use header::{Header, HeaderBar};
pub use icons::Icon;
pub use palette::{Palette, Product};
pub use selection::{checkbox, radio_value, switch, switch_at};
