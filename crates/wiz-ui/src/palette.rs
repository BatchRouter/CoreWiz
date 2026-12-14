//! Product colour tokens, matching the `data-wiz-product` palettes in
//! `presentation/wiz-shell.css`.

use egui::Color32;

/// A Wiz product, as named on its website and in its app header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Product {
    CoreWiz,
    StartWiz,
    SpaceWiz,
    SearchWiz,
    CopyWiz,
    ZipWiz,
    McpWiz,
    DiskWiz,
    ApiWiz,
    GrepWiz,
    HashWiz,
    WatchWiz,
    BenchWiz,
    DocWiz,
}

impl Product {
    pub const ALL: [Self; 14] = [
        Self::CoreWiz,
        Self::StartWiz,
        Self::SpaceWiz,
        Self::SearchWiz,
        Self::CopyWiz,
        Self::ZipWiz,
        Self::McpWiz,
        Self::DiskWiz,
        Self::ApiWiz,
        Self::GrepWiz,
        Self::HashWiz,
        Self::WatchWiz,
        Self::BenchWiz,
        Self::DocWiz,
    ];

    /// The public product name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::CoreWiz => "CoreWiz",
            Self::StartWiz => "StartWiz",
            Self::SpaceWiz => "SpaceWiz",
            Self::SearchWiz => "SearchWiz",
            Self::CopyWiz => "CopyWiz",
            Self::ZipWiz => "ZipWiz",
            Self::McpWiz => "McpWiz",
            Self::DiskWiz => "DiskWiz",
            Self::ApiWiz => "ApiWiz",
            Self::GrepWiz => "GrepWiz",
            Self::HashWiz => "HashWiz",
            Self::WatchWiz => "WatchWiz",
            Self::BenchWiz => "BenchWiz",
            Self::DocWiz => "DocWiz",
        }
    }

    /// The `data-wiz-product` key the websites use.
    pub const fn key(self) -> &'static str {
        match self {
            Self::CoreWiz => "corewiz",
            Self::StartWiz => "startwiz",
            Self::SpaceWiz => "spacewiz",
            Self::SearchWiz => "searchwiz",
            Self::CopyWiz => "copywiz",
            Self::ZipWiz => "zipwiz",
            Self::McpWiz => "mcpwiz",
            Self::DiskWiz => "diskwiz",
            Self::ApiWiz => "apiwiz",
            Self::GrepWiz => "grepwiz",
            Self::HashWiz => "hashwiz",
            Self::WatchWiz => "watchwiz",
            Self::BenchWiz => "benchwiz",
            Self::DocWiz => "docwiz",
        }
    }

    pub const fn palette(self) -> Palette {
        match self {
            Self::CoreWiz => Palette::new(0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff),
            Self::StartWiz => Palette::new(0x171916, 0x242720, 0x494637, 0xcecbb8, 0xf7d56f),
            Self::SpaceWiz => Palette::new(0x101818, 0x172121, 0x2a3b35, 0xa4b8af, 0x78e7bb),
            Self::SearchWiz => Palette::new(0x11151c, 0x171c25, 0x2d3643, 0xacbbca, 0x6fe2bd),
            Self::CopyWiz => Palette::new(0x17130e, 0x201a12, 0x3d3224, 0xd2c3ad, 0xffc46b),
            Self::ZipWiz => Palette::new(0x0e1a20, 0x13252a, 0x2e5056, 0xb3cfd0, 0x57dcca),
            Self::McpWiz => Palette::new(0x0c1421, 0x111c2c, 0x334968, 0xadbed7, 0x8ab8ff),
            Self::DiskWiz => Palette::new(0x101b23, 0x182833, 0x315062, 0xb0cad4, 0x6ed3f0),
            Self::ApiWiz => Palette::new(0x101c20, 0x17292c, 0x335256, 0xb2cbcb, 0x73e3ec),
            Self::GrepWiz => Palette::new(0x1d1613, 0x2a211c, 0x553b2f, 0xd4bab0, 0xffa97e),
            Self::HashWiz => Palette::new(0x1d1a11, 0x2a2517, 0x544730, 0xd4c9a9, 0xf7d56f),
            Self::WatchWiz => Palette::new(0x1e1518, 0x2b1d23, 0x52363d, 0xd4b9bd, 0xf79a9a),
            Self::BenchWiz => Palette::new(0x131b14, 0x1e2a20, 0x39543d, 0xb9cbb4, 0x9bdc91),
            Self::DocWiz => Palette::new(0x101820, 0x192630, 0x30404e, 0xafc2cf, 0x82c9ff),
        }
    }
}

/// The colours one app draws with. `bg`, `panel`, `line`, `muted` and `accent`
/// come from the product's website palette; the rest are derived from them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Window background (`--wiz-chrome-bg`).
    pub bg: Color32,
    /// Header, side bars and dialogs (`--wiz-chrome-raised`).
    pub panel: Color32,
    /// Controls and cards, between `panel` and `line`.
    pub surface: Color32,
    /// Borders and dividers (`--wiz-chrome-line`).
    pub line: Color32,
    /// Body text (`--wiz-chrome-text`).
    pub text: Color32,
    /// Secondary text and idle icons (`--wiz-chrome-muted`).
    pub muted: Color32,
    /// Product accent: primary actions, selection and focus (`--wiz-chrome-accent`).
    pub accent: Color32,
    /// Text and icons on an accent fill (`--wiz-chrome-ink`).
    pub ink: Color32,
    /// Hovered control fill.
    pub hover: Color32,
    /// Pressed or selected control fill.
    pub active: Color32,
}

const TEXT: u32 = 0xf1f5f7;
const INK: u32 = 0x101818;

impl Palette {
    /// The palette the original `wiz_ui` constants describe, kept so
    /// [`crate::configure`] looks exactly as before.
    pub const LEGACY: Self = Self {
        bg: crate::BG,
        panel: crate::PANEL,
        surface: crate::SURFACE,
        line: crate::LINE,
        text: crate::TEXT,
        muted: crate::MUTED,
        accent: crate::ACCENT,
        ink: hex(INK),
        hover: Color32::from_rgb(43, 55, 66),
        active: Color32::from_rgb(49, 72, 72),
    };

    const fn new(bg: u32, panel: u32, line: u32, muted: u32, accent: u32) -> Self {
        let surface = mix(panel, line, 35);
        Self {
            bg: hex(bg),
            panel: hex(panel),
            surface,
            line: hex(line),
            text: hex(TEXT),
            muted: hex(muted),
            accent: hex(accent),
            ink: hex(INK),
            hover: mix(to_hex(surface), accent, 12),
            active: mix(to_hex(surface), accent, 22),
        }
    }
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

const fn to_hex(color: Color32) -> u32 {
    ((color.r() as u32) << 16) | ((color.g() as u32) << 8) | color.b() as u32
}

/// Opaque blend: `percent` of the way from `from` to `to`, per channel.
const fn mix(from: u32, to: u32, percent: u32) -> Color32 {
    const fn channel(from: u32, to: u32, shift: u32, percent: u32) -> u8 {
        let a = (from >> shift) & 0xff;
        let b = (to >> shift) & 0xff;
        ((a * (100 - percent) + b * percent + 50) / 100) as u8
    }
    Color32::from_rgb(
        channel(from, to, 16, percent),
        channel(from, to, 8, percent),
        channel(from, to, 0, percent),
    )
}

/// Opaque blend between two colours, `t` in `0.0..=1.0`.
pub fn blend(from: Color32, to: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color32::from_rgb(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The websites are the source of truth: every product block in the
    /// shared stylesheet must match the app tokens.
    #[test]
    fn palettes_match_the_website_stylesheet() {
        let css = include_str!("../../../presentation/wiz-shell.css");
        for product in Product::ALL {
            let selector = format!(".wiz-chrome[data-wiz-product=\"{}\"] {{", product.key());
            let start = css
                .find(&selector)
                .unwrap_or_else(|| panic!("{} missing from wiz-shell.css", product.key()));
            let block = &css[start..start + css[start..].find('}').unwrap()];
            let token = |name: &str| {
                let key = format!("--wiz-chrome-{name}: #");
                let at = block.find(&key).unwrap() + key.len();
                let value = u32::from_str_radix(&block[at..at + 6], 16).unwrap();
                hex(value)
            };
            let palette = product.palette();
            assert_eq!(palette.bg, token("bg"), "{product:?} bg");
            assert_eq!(palette.panel, token("raised"), "{product:?} raised");
            assert_eq!(palette.line, token("line"), "{product:?} line");
            assert_eq!(palette.muted, token("muted"), "{product:?} muted");
            assert_eq!(palette.accent, token("accent"), "{product:?} accent");
        }
        assert!(css.contains(&format!("--wiz-chrome-text: #{TEXT:06x};")));
        assert!(css.contains(&format!("--wiz-chrome-ink: #{INK:06x};")));
    }

    #[test]
    fn derived_fills_sit_between_panel_and_accent() {
        for product in Product::ALL {
            let palette = product.palette();
            let luma = |c: Color32| c.r() as u32 + c.g() as u32 + c.b() as u32;
            assert!(luma(palette.panel) < luma(palette.surface), "{product:?}");
            assert!(luma(palette.surface) <= luma(palette.line), "{product:?}");
            assert!(luma(palette.surface) < luma(palette.hover), "{product:?}");
            assert!(luma(palette.hover) < luma(palette.active), "{product:?}");
        }
    }
}
