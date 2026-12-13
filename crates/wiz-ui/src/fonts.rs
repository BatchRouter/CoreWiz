//! The websites' typeface for the apps.
//!
//! The sites set text in Inter ("Wiz Inter" in `wiz-shell.css`). This embeds
//! a 75 KB Latin subset of the same variable font (weights 400–750, see
//! `fonts/SOURCE.md`) and makes it the proportional font, with egui's
//! bundled fonts behind it for other scripts and symbols.

use std::borrow::Cow;
use std::sync::Arc;

use egui::epaint::text::{FontTweak, VariationCoords};
use egui::{FontData, FontDefinitions, FontFamily, FontId, RichText};

/// Inter 4.1, Latin subset, weight axis 400–750.
pub static INTER: &[u8] = include_bytes!("../fonts/wiz-inter.ttf");

/// Body text weight (`font-weight: 400` on the sites).
pub const REGULAR: f32 = 400.0;
/// Button and navigation labels (the sites' nav links use 640).
pub const LABEL: f32 = 600.0;
/// Headings (the sites' headings use 680).
pub const HEADING: f32 = 680.0;
/// The product name next to the mark and primary actions (`.wiz-brand`, 740).
pub const BRAND: f32 = 740.0;

/// The weights installed as font families. egui caches glyphs per font, not
/// per variation, so each weight is its own family over the same bytes.
/// epaint 0.34 spaces every weight like the regular one (advances come from
/// the default instance), which reads slightly tighter than the sites.
const WEIGHTS: [(f32, &str); 4] = [
    (REGULAR, "Wiz Inter"),
    (LABEL, "Wiz Inter Label"),
    (HEADING, "Wiz Inter Heading"),
    (BRAND, "Wiz Inter Brand"),
];

/// Make Wiz Inter the proportional font of `context` and add its weights.
/// egui's bundled fonts stay behind it for other scripts and symbols. Call
/// this before adding app-specific fonts: it replaces the font definitions.
pub fn install(context: &egui::Context) {
    let mut definitions = FontDefinitions::default();
    let fallback = definitions
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for (weight, name) in WEIGHTS {
        definitions.font_data.insert(
            name.to_owned(),
            Arc::new(FontData {
                font: Cow::Borrowed(INTER),
                index: 0,
                tweak: FontTweak {
                    coords: VariationCoords::new([(b"wght", weight)]),
                    ..Default::default()
                },
            }),
        );
        let family = nearest(weight);
        let fonts = std::iter::once(name.to_owned())
            .chain(fallback.iter().cloned())
            .collect();
        definitions.families.insert(family, fonts);
    }
    context.set_fonts(definitions);
}

/// The family for the installed weight closest to `weight`. Falls back to
/// the proportional family when Wiz Inter is not installed in `context`, for
/// example in tests or apps that use [`crate::configure`].
pub fn family(context: &egui::Context, weight: f32) -> FontFamily {
    let family = nearest(weight);
    if family == FontFamily::Proportional
        || context.fonts(|fonts| fonts.definitions().families.contains_key(&family))
    {
        family
    } else {
        FontFamily::Proportional
    }
}

fn nearest(weight: f32) -> FontFamily {
    let (_, name) = WEIGHTS
        .into_iter()
        .min_by(|a, b| (a.0 - weight).abs().total_cmp(&(b.0 - weight).abs()))
        .unwrap_or(WEIGHTS[0]);
    if name == WEIGHTS[0].1 {
        FontFamily::Proportional
    } else {
        FontFamily::Name(name.into())
    }
}

/// A font of `size` points in the installed weight closest to `weight`.
pub fn font(context: &egui::Context, size: f32, weight: f32) -> FontId {
    FontId::new(size, family(context, weight))
}

/// `text` in the installed weight closest to `weight`.
pub fn weight(context: &egui::Context, text: impl Into<RichText>, weight: f32) -> RichText {
    text.into().family(family(context, weight))
}

/// A heading in the sites' heading weight.
pub fn heading(context: &egui::Context, text: impl Into<RichText>) -> RichText {
    weight(context, text, HEADING)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn width(context: &egui::Context, text: RichText) -> f32 {
        let mut width = 0.0;
        let _ = context.run_ui(egui::RawInput::default(), |ui| {
            width = egui::WidgetText::from(text.clone())
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    egui::TextStyle::Body,
                )
                .size()
                .x;
        });
        width
    }

    #[test]
    fn weights_map_to_the_nearest_installed_family() {
        assert_eq!(nearest(REGULAR), FontFamily::Proportional);
        assert_eq!(nearest(430.0), FontFamily::Proportional);
        assert_eq!(nearest(640.0), FontFamily::Name("Wiz Inter Label".into()));
        assert_eq!(nearest(700.0), FontFamily::Name("Wiz Inter Heading".into()));
        assert_eq!(nearest(900.0), FontFamily::Name("Wiz Inter Brand".into()));
    }

    #[test]
    fn weights_fall_back_when_wiz_inter_is_not_installed() {
        let plain = egui::Context::default();
        let _ = plain.run_ui(egui::RawInput::default(), |_| {});
        assert_eq!(family(&plain, BRAND), FontFamily::Proportional);
        // Laying the fallback out must not panic. (This crate builds egui
        // without its bundled fonts, so a plain context has no glyphs.)
        let _ = width(&plain, heading(&plain, "Settings"));
    }

    #[test]
    fn installing_replaces_the_default_proportional_font() {
        let plain = egui::Context::default();
        let wiz = egui::Context::default();
        install(&wiz);
        // New fonts load at the start of the next pass.
        let _ = wiz.run_ui(egui::RawInput::default(), |_| {});
        let text = "Choose where to search";
        let default_width = width(&plain, RichText::new(text));
        let inter_width = width(&wiz, RichText::new(text));
        assert!(inter_width > 0.0);
        // epaint 0.34 takes advances from the default instance, so every
        // weight lays out like the regular one; only the outlines differ.
        assert_eq!(width(&wiz, weight(&wiz, text, BRAND)), inter_width);
        assert_eq!(
            family(&wiz, BRAND),
            FontFamily::Name("Wiz Inter Brand".into())
        );
        assert!(
            (inter_width - default_width).abs() > 1.0,
            "Inter should lay out differently: {inter_width} vs {default_width}"
        );
    }
}
