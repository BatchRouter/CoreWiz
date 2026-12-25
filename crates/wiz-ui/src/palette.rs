//! Product colour tokens, matching the `data-wiz-product` palettes in
//! `presentation/wiz-shell.css`.

use egui::Color32;

/// A Wiz product, as named on its website and in its app header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Product {
    CoreWiz,
    ShellWiz,
    StartWiz,
    KeyWiz,
    SpaceWiz,
    FileWiz,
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
    ExeWiz,
    StoreWiz,
    TaskWiz,
    BootWiz,
    SortWiz,
    LoginWiz,
}

impl Product {
    pub const ALL: [Self; 23] = [
        Self::CoreWiz,
        Self::ShellWiz,
        Self::StartWiz,
        Self::KeyWiz,
        Self::SpaceWiz,
        Self::FileWiz,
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
        Self::ExeWiz,
        Self::StoreWiz,
        Self::TaskWiz,
        Self::BootWiz,
        Self::SortWiz,
        Self::LoginWiz,
    ];

    /// The public product name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::CoreWiz => "CoreWiz",
            Self::ShellWiz => "ShellWiz",
            Self::StartWiz => "StartWiz",
            Self::KeyWiz => "KeyWiz",
            Self::SpaceWiz => "SpaceWiz",
            Self::FileWiz => "FileWiz",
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
            Self::ExeWiz => "ExeWiz",
            Self::StoreWiz => "StoreWiz",
            Self::TaskWiz => "TaskWiz",
            Self::BootWiz => "BootWiz",
            Self::SortWiz => "SortWiz",
            Self::LoginWiz => "LoginWiz",
        }
    }

    /// The `data-wiz-product` key the websites use.
    pub const fn key(self) -> &'static str {
        match self {
            Self::CoreWiz => "corewiz",
            Self::ShellWiz => "shellwiz",
            Self::StartWiz => "startwiz",
            Self::KeyWiz => "keywiz",
            Self::SpaceWiz => "spacewiz",
            Self::FileWiz => "filewiz",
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
            Self::ExeWiz => "exewiz",
            Self::StoreWiz => "storewiz",
            Self::TaskWiz => "taskwiz",
            Self::BootWiz => "bootwiz",
            Self::SortWiz => "sortwiz",
            Self::LoginWiz => "loginwiz",
        }
    }

    pub const fn palette(self) -> Palette {
        match self {
            Self::CoreWiz => Palette::new(0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff),
            Self::ShellWiz => Palette::new(0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff),
            Self::StartWiz => Palette::new(0x171916, 0x242720, 0x494637, 0xcecbb8, 0xf7d56f),
            Self::KeyWiz => Palette::new(0x171916, 0x242720, 0x494637, 0xcecbb8, 0xf7d56f),
            Self::SpaceWiz => Palette::new(0x101818, 0x172121, 0x2a3b35, 0xa4b8af, 0x78e7bb),
            Self::FileWiz => Palette::new(0x101818, 0x172121, 0x2a3b35, 0xa4b8af, 0x78e7bb),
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
            Self::ExeWiz => Palette::new(0x0e1a20, 0x13252a, 0x2e5056, 0xb3cfd0, 0x57dcca),
            Self::StoreWiz => Palette::new(0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff),
            Self::TaskWiz => Palette::new(0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff),
            Self::BootWiz => Palette::new(0x1d1613, 0x2a211c, 0x553b2f, 0xd4bab0, 0xffa97e),
            Self::SortWiz => Palette::new(0x0e1a20, 0x13252a, 0x2e5056, 0xb3cfd0, 0x57dcca),
            Self::LoginWiz => Palette::new(0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff),
        }
    }
}

/// For what removes something and for failures. It is the same in every app, so
/// that people know it.
pub const DANGER: Color32 = Color32::from_rgb(0xf7, 0x9a, 0x9a);

/// For what needs a look and has not failed. The same in every app too.
pub const WARNING: Color32 = Color32::from_rgb(0xf2, 0xc6, 0x7c);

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
