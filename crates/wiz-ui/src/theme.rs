//! The shared, per-user ShellWiz palette and live updates for Wiz apps.

use std::{
    cell::Cell,
    env,
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use egui::{Context, Id, Plugin, Ui};

use crate::{Palette, Product, watch::Files};

const DEFAULT: &str = "default";
const MAX_BYTES: u64 = 64;

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static CURRENT: Cell<Option<Product>> = const { Cell::new(None) };
}

/// Return the user's current override. A missing file and the explicit
/// app-default preference both return `None`.
pub fn read() -> io::Result<Option<Product>> {
    preference_path().map_or(Ok(None), |path| read_path(&path))
}

/// Store the selected palette. `None` lets each app use its own colors, and
/// persists that choice across ShellWiz launches.
pub fn write(selected: Option<Product>) -> io::Result<()> {
    save(&writable_path()?, selected, false)
}

/// Give a new ShellWiz profile a shared palette. Calling this again preserves
/// the user's existing preference, including a reset to app defaults.
pub fn initialize(default: Product) -> io::Result<()> {
    save(&writable_path()?, Some(default), true)
}

/// Whether the person wants movement in Wiz apps. Performs no I/O.
pub fn animations(context: &Context) -> bool {
    context
        .data(|data| data.get_temp(animations_id()))
        .unwrap_or(true)
}

/// Store whether Wiz apps move, and use it here at once.
pub fn write_animations(context: &Context, on: bool) -> io::Result<()> {
    let marker = still_path(&writable_path()?);
    if on {
        match fs::remove_file(&marker) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    } else {
        if let Some(directory) = marker.parent() {
            fs::create_dir_all(directory)?;
        }
        File::create(&marker)?;
    }
    set_animations(context, on);
    context.request_repaint();
    Ok(())
}

/// This file exists while animations are off.
fn still_path(theme: &Path) -> PathBuf {
    theme.with_file_name("animations-off")
}

fn set_animations(context: &Context, on: bool) {
    context.data_mut(|data| data.insert_temp(animations_id(), on));
    crate::motion::set(context, on);
}

fn animations_id() -> Id {
    Id::new("wiz_ui_animations")
}

fn writable_path() -> io::Result<PathBuf> {
    preference_path().ok_or_else(|| {
        io::Error::new(
            ErrorKind::NotFound,
            "No per-user settings directory is available",
        )
    })
}

pub(crate) fn preference_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let directory = absolute_env("LOCALAPPDATA").map(|path| path.join("ShellWiz"));
    #[cfg(target_os = "macos")]
    let directory =
        absolute_env("HOME").map(|path| path.join("Library/Application Support/ShellWiz"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let directory = absolute_env("XDG_CONFIG_HOME")
        .or_else(|| absolute_env("HOME").map(|path| path.join(".config")))
        .map(|path| path.join("shellwiz"));

    directory.map(|path| path.join("theme.txt"))
}

fn absolute_env(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn read_path(path: &Path) -> io::Result<Option<Product>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut value = String::new();
    file.take(MAX_BYTES + 1).read_to_string(&mut value)?;
    if value.len() as u64 <= MAX_BYTES {
        let key = value.trim();
        if key == DEFAULT {
            return Ok(None);
        }
        if let Some(product) = Product::ALL
            .into_iter()
            .find(|product| product.key() == key)
        {
            return Ok(Some(product));
        }
    }
    Err(io::Error::new(
        ErrorKind::InvalidData,
        "Unknown ShellWiz theme",
    ))
}

fn save(path: &Path, selected: Option<Product>, initialize: bool) -> io::Result<()> {
    if initialize {
        match fs::symlink_metadata(path) {
            Ok(_) => return Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    let directory = path.parent().expect("theme path has a parent");
    fs::create_dir_all(directory)?;
    let (temporary, mut file) = loop {
        let id = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
        let temporary = directory.join(format!(".theme-{}-{id}.tmp", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => break (temporary, file),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };

    let result =
        writeln!(file, "{}", selected.map_or(DEFAULT, Product::key)).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|()| {
        if initialize {
            // Publish a complete file and let an existing preference win
            // if another process saved while we were preparing our default.
            match fs::hard_link(&temporary, path) {
                Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
                result => result,
            }
        } else {
            fs::rename(&temporary, path)
        }
    });
    let _ = fs::remove_file(temporary);
    result
}

/// The current override for this context. Reading this value performs no I/O.
pub fn selected(context: &Context) -> Option<Product> {
    context.data(|data| data.get_temp(selection_id()))
}

/// Paint using the override most recently applied on this UI thread.
/// For code with an egui context, prefer [`crate::palette`].
pub fn current(fallback: Product) -> Palette {
    CURRENT.get().unwrap_or(fallback).palette()
}

/// Apply a selection immediately without writing it to disk. When following
/// the shared preference, the next saved change replaces it.
pub fn apply(context: &Context, fallback: Product, selected: Option<Product>) {
    set_palette(context, fallback, selected);
    context.request_repaint();
}

pub(crate) fn configure(context: &Context, product: Product, source: Option<PathBuf>) {
    let files = source
        .as_deref()
        .map(|path| Files::new(context, vec![path.to_owned(), still_path(path)]));
    let selected = source
        .as_deref()
        .and_then(|path| read_path(path).ok().flatten());
    set_palette(context, product, selected);
    set_animations(
        context,
        source
            .as_deref()
            .is_none_or(|path| !still_path(path).exists()),
    );
    // The plugin may be there from an earlier call.
    let mut plugin = Some(ThemeRefresh {
        product,
        source,
        files,
    });
    context.with_plugin(|old: &mut ThemeRefresh| {
        if let Some(new) = plugin.take() {
            *old = new;
        }
    });
    if let Some(plugin) = plugin {
        context.add_plugin(plugin);
    }
}

fn selection_id() -> Id {
    Id::new("wiz_ui_theme")
}

pub(crate) fn clear(context: &Context) {
    context.with_plugin(|plugin: &mut ThemeRefresh| {
        plugin.source = None;
        plugin.files = None;
    });
    context.data_mut(|data| data.remove::<Product>(selection_id()));
    CURRENT.set(None);
}

fn set_palette(context: &Context, fallback: Product, selected: Option<Product>) {
    let palette = selected.unwrap_or(fallback).palette();
    context.global_style_mut(|style| {
        let visuals = &mut style.visuals;
        crate::set_palette_colors(visuals, &palette);
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, palette.line);
        visuals.hyperlink_color = palette.accent;
        // egui's own ones are a glaring red and orange.
        visuals.error_fg_color = crate::palette::DANGER;
        visuals.warn_fg_color = crate::palette::WARNING;
    });
    context.data_mut(|data| {
        data.insert_temp(crate::palette_id(), palette);
        if let Some(product) = selected {
            data.insert_temp(selection_id(), product);
        } else {
            data.remove::<Product>(selection_id());
        }
    });
    CURRENT.set(selected);
}

struct ThemeRefresh {
    product: Product,
    source: Option<PathBuf>,
    files: Option<Files>,
}

impl Plugin for ThemeRefresh {
    fn debug_name(&self) -> &'static str {
        "Wiz theme"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        let context = ui.ctx().clone();
        // Nothing is read here before a file has changed, and an idle window
        // is not drawn again for this.
        if let Some(source) = &self.source
            && self.files.as_ref().is_some_and(Files::changed)
        {
            if let Ok(updated) = read_path(source)
                && updated != selected(&context)
            {
                set_palette(&context, self.product, updated);
            }
            let moving = !still_path(source).exists();
            if moving != animations(&context) {
                set_animations(&context, moving);
            }
            ui.set_style(context.global_style());
            let windows: Vec<_> =
                context.input(|input| input.raw.viewports.keys().copied().collect());
            for window in windows {
                context.request_repaint_of(window);
            }
        }
        CURRENT.set(selected(&context));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            loop {
                let id = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
                let path =
                    env::temp_dir().join(format!("wiz-theme-test-{}-{id}", std::process::id()));
                match fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                    Err(error) => panic!("Could not create theme fixture: {error}"),
                }
            }
        }

        fn preference(&self) -> PathBuf {
            self.0.join("theme.txt")
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_file(self.preference());
            let _ = fs::remove_dir(&self.0);
        }
    }

    #[test]
    fn first_launch_and_explicit_reset_preserve_user_intent() {
        let fixture = Fixture::new();
        let path = fixture.preference();
        assert_eq!(read_path(&path).unwrap(), None);

        save(&path, Some(Product::CoreWiz), true).unwrap();
        assert_eq!(read_path(&path).unwrap(), Some(Product::CoreWiz));
        save(&path, Some(Product::WatchWiz), false).unwrap();
        save(&path, Some(Product::CoreWiz), true).unwrap();
        assert_eq!(read_path(&path).unwrap(), Some(Product::WatchWiz));

        save(&path, None, false).unwrap();
        save(&path, Some(Product::CoreWiz), true).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "default\n");
        assert_eq!(read_path(&path).unwrap(), None);
        assert_eq!(fs::read_dir(fixture.0.as_path()).unwrap().count(), 1);
    }

    #[test]
    fn palette_keys_round_trip_and_invalid_files_are_rejected() {
        let fixture = Fixture::new();
        let path = fixture.preference();
        for product in Product::ALL {
            save(&path, Some(product), false).unwrap();
            assert_eq!(read_path(&path).unwrap(), Some(product));
        }
        for invalid in [String::new(), "unknown".into(), " ".repeat(128)] {
            fs::write(&path, invalid).unwrap();
            assert_eq!(read_path(&path).unwrap_err().kind(), ErrorKind::InvalidData);
        }
    }

    fn check_next_frame(context: &Context, fallback: Product, override_theme: Option<Product>) {
        context.with_plugin(|plugin: &mut ThemeRefresh| {
            if let Some(files) = &plugin.files {
                files.pretend();
            }
        });
        let _ = context.run_ui(Default::default(), |ui| {
            let expected = override_theme.unwrap_or(fallback).palette();
            assert_eq!(crate::palette(context), expected);
            assert_eq!(current(fallback), expected);
            assert_eq!(ui.visuals().panel_fill, expected.bg);
            assert_eq!(selected(context), override_theme);
        });
    }

    #[test]
    fn an_idle_window_is_left_alone() {
        let fixture = Fixture::new();
        let app = Context::default();
        crate::configure_product_with_source(&app, Product::FileWiz, Some(fixture.preference()));
        let mut wait = Duration::ZERO;
        for _ in 0..5 {
            let output = app.run_ui(Default::default(), |_| {});
            wait = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        }
        assert_eq!(wait, Duration::MAX);
    }

    #[test]
    fn apps_follow_the_animation_choice() {
        let fixture = Fixture::new();
        let marker = still_path(&fixture.preference());
        let app = Context::default();
        crate::configure_product_with_source(&app, Product::FileWiz, Some(fixture.preference()));
        assert!(animations(&app));
        assert_eq!(app.global_style().animation_time, crate::motion::LENGTH);
        fs::write(&marker, "").unwrap();
        check_next_frame(&app, Product::FileWiz, None);
        assert!(!animations(&app));
        assert_eq!(app.global_style().animation_time, 0.0);
        fs::remove_file(&marker).unwrap();
        check_next_frame(&app, Product::FileWiz, None);
        assert!(animations(&app));
    }

    #[test]
    fn failures_and_warnings_can_be_read_in_every_app() {
        fn light(color: egui::Color32) -> f32 {
            let [red, green, blue, _] = egui::Rgba::from(color).to_array();
            0.2126 * red + 0.7152 * green + 0.0722 * blue
        }
        let context = Context::default();
        for product in Product::ALL {
            crate::configure_product_local(&context, product);
            let visuals = &context.global_style().visuals;
            let palette = product.palette();
            for color in [visuals.error_fg_color, visuals.warn_fg_color] {
                for ground in [palette.bg, palette.panel] {
                    let contrast = (light(color) + 0.05) / (light(ground) + 0.05);
                    assert!(contrast >= 4.5, "{} {contrast}", product.name());
                }
            }
        }
    }

    #[test]
    fn a_light_system_shows_the_same_colors() {
        let app = Context::default();
        crate::configure_product_local(&app, Product::HashWiz);
        let input = egui::RawInput {
            system_theme: Some(egui::Theme::Light),
            ..Default::default()
        };
        let mut text = None;
        let _ = app.run_ui(input, |ui| text = Some(ui.visuals().text_color()));
        assert_eq!(text, Some(Product::HashWiz.palette().text));
    }

    #[test]
    fn following_context_refreshes_and_local_preview_is_independent() {
        let fixture = Fixture::new();
        let path = fixture.preference();
        let app = Context::default();
        let preview = Context::default();
        let fallback = Product::DiskWiz;
        crate::configure_product_with_source(&app, fallback, Some(path.clone()));
        crate::configure_product_local(&preview, Product::CoreWiz);
        check_next_frame(&app, fallback, None);

        app.global_style_mut(|style| style.spacing.item_spacing.x = 23.0);
        save(&path, Some(Product::GrepWiz), false).unwrap();
        check_next_frame(&app, fallback, Some(Product::GrepWiz));
        assert_eq!(app.global_style().spacing.item_spacing.x, 23.0);
        check_next_frame(&preview, Product::CoreWiz, None);

        fs::write(&path, b"broken").unwrap();
        check_next_frame(&app, fallback, Some(Product::GrepWiz));
        save(&path, None, false).unwrap();
        check_next_frame(&app, fallback, None);

        crate::configure(&app);
        save(&path, Some(Product::WatchWiz), false).unwrap();
        let _ = app.run_ui(Default::default(), |_| {
            assert_eq!(selected(&app), None);
            assert_eq!(crate::palette(&app), Palette::LEGACY);
        });
    }

    #[test]
    fn preview_application_is_immediate_and_never_touches_storage() {
        let context = Context::default();
        crate::configure_product_local(&context, Product::CoreWiz);
        apply(&context, Product::CoreWiz, Some(Product::ZipWiz));
        check_next_frame(&context, Product::CoreWiz, Some(Product::ZipWiz));
        apply(&context, Product::CoreWiz, None);
        check_next_frame(&context, Product::CoreWiz, None);
    }
}
