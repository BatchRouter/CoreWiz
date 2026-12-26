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

/// For what removes something and for failures, on a dark background. It is the
/// same in every app, so that people know it. [`Palette::danger`] also fits the
/// light look.
pub const DANGER: Color32 = Color32::from_rgb(0xf7, 0x9a, 0x9a);

/// For what needs a look and has not failed, on a dark background. The same in
/// every app too. [`Palette::warning`] also fits the light look.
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
    /// What removes something, and failures.
    pub danger: Color32,
    /// What needs a look and has not failed.
    pub warning: Color32,
    /// Whether this is dark text on a light background.
    pub light: bool,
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
        danger: DANGER,
        warning: WARNING,
        light: false,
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
            danger: DANGER,
            warning: WARNING,
            light: false,
        }
    }

    /// The farthest from the background: white, or black in the light look.
    pub const fn strong(&self) -> Color32 {
        if self.light {
            Color32::BLACK
        } else {
            Color32::WHITE
        }
    }

    /// Dark colours around one accent.
    fn dark(accent: Color32) -> Self {
        let tint = |base: u32, t: f32| blend(hex(base), accent, t);
        let mut palette = Self::new(
            to_hex(tint(0x11151a, 0.03)),
            to_hex(tint(0x191f26, 0.05)),
            to_hex(tint(0x35404b, 0.12)),
            to_hex(tint(0xb4c0ca, 0.10)),
            to_hex(accent),
        );
        let clear = |color| readable(color, palette.active, Color32::WHITE, READABLE);
        let (muted, accent) = (clear(palette.muted), clear(accent));
        let (danger, warning) = (clear(DANGER), clear(WARNING));
        palette.muted = muted;
        palette.accent = readable(accent, palette.ink, Color32::WHITE, READABLE);
        palette.danger = danger;
        palette.warning = warning;
        palette
    }

    /// Light colours around one accent. Like in the dark look, what lies on top
    /// is lighter than what is under it.
    fn light(accent: Color32) -> Self {
        let tint = |base: u32, t: f32| blend(hex(base), accent, t);
        let surface = Color32::WHITE;
        let bg = tint(0xedf0f3, 0.05);
        let hover = blend(surface, accent, 0.16);
        let active = blend(surface, accent, 0.30);
        let ground = darker(active, bg);
        Self {
            bg,
            panel: tint(0xf7f8fa, 0.03),
            surface,
            line: tint(0xc9d1d8, 0.10),
            text: hex(0x141c24),
            muted: readable(tint(0x4d5a66, 0.10), ground, Color32::BLACK, READABLE),
            accent: deep(accent, |color| contrast(color, ground) >= READABLE),
            ink: Color32::WHITE,
            hover,
            active,
            danger: deep(DANGER, |color| contrast(color, ground) >= READABLE),
            warning: deep(WARNING, |color| contrast(color, ground) >= READABLE),
            light: true,
        }
    }

    /// Black and white with thin edges that stand out. Only the accent and the
    /// two warnings have a colour.
    fn contrast(accent: Color32, light: bool) -> Self {
        let (ground, ink) = if light {
            (Color32::WHITE, Color32::BLACK)
        } else {
            (Color32::BLACK, Color32::WHITE)
        };
        let gray = |t: f32| blend(ground, ink, t);
        let active = gray(0.24);
        // Colours stay colours on a control that is pressed.
        let good =
            |color| contrast(color, ground) >= VERY_READABLE && contrast(color, active) >= READABLE;
        let clear = |color| {
            if light {
                deep(color, good)
            } else {
                towards(color, ink, good)
            }
        };
        Self {
            bg: ground,
            panel: ground,
            surface: ground,
            line: gray(0.72),
            text: ink,
            muted: gray(0.94),
            accent: clear(accent),
            ink: ground,
            hover: gray(0.15),
            active,
            danger: clear(DANGER),
            warning: clear(WARNING),
            light,
        }
    }
}

/// How the colours of all Wiz apps are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// Dark text on a light background.
    pub light: bool,
    /// Black and white, for eyes that need it.
    pub contrast: bool,
    /// A colour of the person's own instead of the one of a product.
    pub accent: Option<Color32>,
}

impl Look {
    /// The colours of `product`, or those around the person's own accent.
    pub fn palette(self, product: Product) -> Palette {
        let accent = self.accent.unwrap_or(product.palette().accent);
        if self.contrast {
            Palette::contrast(accent, self.light)
        } else if self.light {
            Palette::light(accent)
        } else if self.accent.is_some() {
            Palette::dark(accent)
        } else {
            product.palette()
        }
    }
}

/// The smallest contrast of text on its background that most eyes can read, and
/// the one for eyes that see less, both from the Web Content Accessibility
/// Guidelines.
const READABLE: f32 = 4.5;
const VERY_READABLE: f32 = 7.0;

fn luminance(color: Color32) -> f32 {
    let part = |value: u8| {
        let value = f32::from(value) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(color.r()) + 0.7152 * part(color.g()) + 0.0722 * part(color.b())
}

/// From 1 for the same brightness to 21 for black on white.
pub fn contrast(one: Color32, other: Color32) -> f32 {
    let (one, other) = (luminance(one), luminance(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

fn darker(one: Color32, other: Color32) -> Color32 {
    if luminance(one) < luminance(other) {
        one
    } else {
        other
    }
}

/// The colour itself, or as little of the way towards `end` as it needs to be
/// read on `ground`.
fn readable(color: Color32, ground: Color32, end: Color32, least: f32) -> Color32 {
    towards(color, end, |color| contrast(color, ground) >= least)
}

fn towards(color: Color32, end: Color32, good: impl Fn(Color32) -> bool) -> Color32 {
    let mut steps = (0..=20).map(|step| blend(color, end, step as f32 / 20.0));
    steps.find(|color| good(*color)).unwrap_or(end)
}

/// A dark one of the same hue. The accents for dark backgrounds are pale, and
/// black mixed into them would only make them gray.
fn deep(color: Color32, good: impl Fn(Color32) -> bool) -> Color32 {
    let parts = [color.r(), color.g(), color.b()].map(f32::from);
    let most = parts.into_iter().fold(0.0, f32::max);
    let least = parts.into_iter().fold(255.0, f32::min);
    let richer = (most / (most - least).max(1.0)).min(1.75);
    let rich = parts.map(|part| most - (most - part) * richer);
    let mut steps = (0..=40).map(|step| {
        let [r, g, b] = rich.map(|part| (part * (1.0 - step as f32 / 40.0)).round() as u8);
        Color32::from_rgb(r, g, b)
    });
    steps.find(|color| good(*color)).unwrap_or(Color32::BLACK)
}

/// The product whose accent is closest, for apps that know only products.
pub fn nearest(accent: Color32) -> Product {
    let far = |product: &Product| {
        let other = product.palette().accent;
        let part = |a: u8, b: u8| (i32::from(a) - i32::from(b)).pow(2);
        part(accent.r(), other.r()) + part(accent.g(), other.g()) + part(accent.b(), other.b())
    };
    let products = Product::ALL.into_iter();
    products.min_by_key(far).unwrap_or(Product::CoreWiz)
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

    /// Every colour that text and signs have, on everything they are drawn on.
    fn check(palette: Palette, least: f32, what: &str) {
        let grounds = [
            palette.bg,
            palette.panel,
            palette.surface,
            palette.hover,
            palette.active,
        ];
        for ground in grounds {
            // Colours in high contrast may lose some on a pressed control.
            let pressed = ground == palette.hover || ground == palette.active;
            let colored = if pressed { READABLE } else { least };
            for (name, color, least) in [
                ("text", palette.text, least),
                ("muted", palette.muted, least),
                ("accent", palette.accent, colored),
                ("danger", palette.danger, colored),
                ("warning", palette.warning, colored),
            ] {
                let found = contrast(color, ground);
                assert!(found >= least, "{what}: {name} has {found} on {ground:?}");
            }
        }
        for fill in [palette.accent, palette.danger] {
            let found = contrast(palette.ink, fill);
            assert!(found >= least, "{what}: ink has {found} on {fill:?}");
        }
    }

    #[test]
    fn everything_can_be_read_in_every_look() {
        let mut accents: Vec<_> = Product::ALL.map(|p| p.palette().accent).into();
        // Whatever a picture may have.
        for value in [0, 90, 170, 255] {
            for other in [0, 128, 255] {
                accents.push(Color32::from_rgb(value, other, 255 - value));
                accents.push(Color32::from_rgb(other, value, value));
            }
        }
        for accent in accents {
            for light in [false, true] {
                let mut look = Look {
                    light,
                    contrast: false,
                    accent: Some(accent),
                };
                let what = format!("{accent:?}, light {light}");
                check(look.palette(Product::CoreWiz), READABLE, &what);
                look.contrast = true;
                check(look.palette(Product::CoreWiz), VERY_READABLE, &what);
            }
        }
    }

    #[test]
    fn the_first_look_is_the_one_of_the_product() {
        for product in Product::ALL {
            assert_eq!(Look::default().palette(product), product.palette());
            let light = Look {
                light: true,
                ..Look::default()
            };
            assert!(light.palette(product).light);
        }
    }

    #[test]
    fn a_dark_accent_keeps_its_hue() {
        let light = |contrast| Look {
            light: true,
            contrast,
            accent: None,
        };
        for contrast in [false, true] {
            let palette = light(contrast).palette(Product::CoreWiz);
            let [r, g, b, _] = palette.accent.to_array();
            assert!(b > 120 && b - r > 80 && g > r, "{:?}", palette.accent);
            let [r, g, b, _] = palette.danger.to_array();
            assert!(r > 110 && r - g > 60 && r - b > 60, "{:?}", palette.danger);
        }
    }

    #[test]
    fn contrast_has_the_values_of_the_guidelines() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.01);
        // The gray that is known for just passing on white.
        assert!((contrast(hex(0x767676), Color32::WHITE) - 4.54).abs() < 0.01);
    }

    #[test]
    fn an_own_accent_has_a_product_near_it() {
        assert_eq!(nearest(hex(0xffa070)), Product::GrepWiz);
        assert_eq!(nearest(hex(0x82c9ff)).palette().accent, hex(0x82c9ff));
    }
}
