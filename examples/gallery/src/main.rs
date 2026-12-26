//! Every control and movement of `wiz-ui` in one window.
//!
//! `gallery <page>` opens a page. `gallery --pictures <folder>` saves one
//! picture of each page and leaves. `light` and `contrast` after that choose
//! the look.

mod demo;
mod samples;
mod states;

use std::{collections::HashMap, path::PathBuf};

use eframe::egui::{self, Ui, ViewportBuilder};
use eframe::icon_data::IconDataExt as _;
use wiz_ui::{
    Button, Dialog, Header, Icon, Look, Product, Role, Row, Tile, Toast, Toasts, motion, selection,
    window,
};

const PRODUCT: Product = Product::CoreWiz;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Page {
    Basics,
    Dropdown,
    Tabs,
    Dialog,
    Toast,
    Tooltip,
    Row,
    Tile,
    Pictures,
    Progress,
    Empty,
    Icons,
    Controls,
    Motion,
    Transfer,
}

const PAGES: [(Page, &str); 15] = [
    (Page::Basics, "Basics"),
    (Page::Dropdown, "Dropdown"),
    (Page::Tabs, "Tabs"),
    (Page::Dialog, "Dialog"),
    (Page::Toast, "Toast"),
    (Page::Tooltip, "Tooltip"),
    (Page::Row, "Row"),
    (Page::Tile, "Tile"),
    (Page::Pictures, "Pictures"),
    (Page::Progress, "Progress"),
    (Page::Empty, "Empty"),
    (Page::Icons, "Icons"),
    (Page::Controls, "Controls"),
    (Page::Motion, "Motion"),
    (Page::Transfer, "Transfer"),
];

/// Saving one picture of each page.
struct Pictures {
    folder: PathBuf,
    page: usize,
    /// Frames since this page was opened.
    frames: u32,
    failed: bool,
}

struct Gallery {
    page: Page,
    palette: Product,
    look: Look,
    animations: bool,
    demo: demo::Demo,
    /// The samples of the pages that were opened, for one palette and scale.
    taken: HashMap<(Page, Product, bool, bool, u32), Vec<states::Picture>>,
    // What can be tried at the top of a page.
    fruit: u32,
    view: u8,
    asking: bool,
    toasts: Toasts<u32>,
    wifi: bool,
    pictures: Option<Pictures>,
}

impl Gallery {
    fn new(page: Page, look: Look, pictures: Option<PathBuf>) -> Self {
        Self {
            page,
            palette: PRODUCT,
            look,
            animations: pictures.is_none(),
            demo: demo::Demo::default(),
            taken: HashMap::new(),
            fruit: 1,
            view: 0,
            asking: false,
            toasts: Toasts::default(),
            wifi: true,
            pictures: pictures.map(|folder| Pictures {
                folder,
                page: 0,
                frames: 0,
                failed: false,
            }),
        }
    }

    /// One control that works, above the fixed states.
    fn try_it(&mut self, ui: &mut Ui) {
        match self.page {
            Page::Dropdown => {
                let fruit = [(0, "Apple"), (1, "Banana"), (2, "Blueberry"), (3, "Cherry")];
                ui.horizontal(|ui| {
                    wiz_ui::dropdown(ui, "Fruit", &mut self.fruit, &fruit);
                    ui.add(Button::new(Role::Secondary, None, "In line with it"));
                });
            }
            Page::Tabs => {
                let views = [
                    (0, Icon::List, "List"),
                    (1, Icon::Grid, "Grid"),
                    (2, Icon::Map, "Map"),
                ];
                wiz_ui::tabs(ui, "View", &mut self.view, &views);
            }
            Page::Dialog => {
                if ui.add(Button::new(Role::Secondary, None, "Ask")).clicked() {
                    self.asking = true;
                }
                if self.asking
                    && Dialog::new("Empty the bin?", "What is in it is lost for good.")
                        .yes("Empty")
                        .no("Keep")
                        .danger()
                        .show(ui.ctx())
                        .is_some()
                {
                    self.asking = false;
                }
            }
            Page::Toast => {
                if ui
                    .add(Button::new(Role::Secondary, None, "Show a message"))
                    .clicked()
                {
                    self.toasts
                        .push(Toast::new("Moved to the bin.").action("Undo", 1));
                }
            }
            Page::Row => {
                Row::new("Night light")
                    .line("Warmer colors after sunset")
                    .icon(Icon::Settings)
                    .clickable()
                    .show_with(ui, |ui| selection::switch(ui, &mut self.wifi, "On"));
            }
            Page::Tile => {
                let _ = Tile::new(Icon::Network, "Wi-Fi", &mut self.wifi)
                    .details("Choose a network")
                    .show(ui);
            }
            Page::Progress => {
                wiz_ui::working(ui, "Looking");
            }
            _ => return,
        }
        ui.add_space(12.0);
    }

    fn page(&mut self, ui: &mut Ui) {
        let samples = match self.page {
            Page::Basics => samples::basics,
            Page::Dropdown => samples::dropdown,
            Page::Tabs => samples::tabs,
            Page::Dialog => samples::dialog,
            Page::Toast => samples::toast,
            Page::Tooltip => samples::tooltip,
            Page::Row => samples::row,
            Page::Tile => samples::tiles,
            Page::Pictures => samples::pictures,
            Page::Progress => samples::progress,
            Page::Empty => samples::empty,
            Page::Icons => return icons(ui),
            Page::Controls => return self.demo.controls(ui),
            Page::Motion => return self.demo.motion(ui),
            Page::Transfer => return self.demo.copy.show(ui),
        };
        self.try_it(ui);
        let scale = ui.ctx().pixels_per_point();
        let (palette, look) = (self.palette, self.look);
        let key = (look.light, look.contrast);
        let taken = self
            .taken
            .entry((self.page, palette, key.0, key.1, scale.to_bits()))
            .or_insert_with(|| {
                samples()
                    .iter_mut()
                    .map(|sample| states::take(sample, PRODUCT, palette, look, scale))
                    .collect()
            });
        states::show(ui, taken);
    }

    fn take_pictures(&mut self, context: &egui::Context) {
        let Some(pictures) = &mut self.pictures else {
            return;
        };
        let image = context.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = image {
            let name = PAGES[pictures.page].1.to_lowercase();
            let path = pictures.folder.join(format!("{name}.png"));
            let icon = egui::IconData {
                rgba: image
                    .pixels
                    .iter()
                    .flat_map(|color| color.to_array())
                    .collect(),
                width: image.width() as u32,
                height: image.height() as u32,
            };
            let saved = icon
                .to_png_bytes()
                .and_then(|bytes| std::fs::write(&path, bytes).map_err(|error| error.to_string()));
            if let Err(error) = saved {
                eprintln!("The picture {} was not saved: {error}", path.display());
                pictures.failed = true;
            }
            pictures.page += 1;
            pictures.frames = 0;
        }
        let Some(&(page, _)) = PAGES.get(pictures.page) else {
            context.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        self.page = page;
        pictures.frames += 1;
        // A new page needs a moment before it is all there.
        if pictures.frames == 8 {
            context.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        context.request_repaint();
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, root: &mut Ui, _: &mut eframe::Frame) {
        self.take_pictures(&root.ctx().clone());
        let length = if self.animations { motion::LENGTH } else { 0. };
        if root.ctx().global_style().animation_time != length {
            root.ctx()
                .all_styles_mut(|style| style.animation_time = length);
        }
        Header::new(PRODUCT)
            .title("Gallery")
            .window()
            .show_inside(root, |bar| {
                bar.trailing(|ui| {
                    if ui
                        .add(Button::new(Role::Quiet, None, "Next palette"))
                        .clicked()
                    {
                        let all = Product::ALL;
                        let now = all.iter().position(|product| *product == self.palette);
                        self.palette = all[(now.unwrap_or(0) + 1) % all.len()];
                        wiz_ui::theme::apply(ui.ctx(), PRODUCT, Some(self.palette));
                    }
                    selection::switch(ui, &mut self.animations, "Animations");
                    let before = self.look;
                    selection::switch(ui, &mut self.look.contrast, "High contrast");
                    selection::switch(ui, &mut self.look.light, "Light");
                    if self.look != before {
                        wiz_ui::theme::apply_look(ui.ctx(), PRODUCT, self.look);
                    }
                });
            });
        egui::Panel::left("pages")
            .resizable(false)
            .exact_size(150.0)
            .show_inside(root, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for (page, name) in PAGES {
                        let row = Row::new(name).clickable().chosen(self.page == page);
                        if row.show(ui).clicked() {
                            self.page = page;
                        }
                    }
                });
            });
        egui::CentralPanel::default().show_inside(root, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .id_salt(PAGES.iter().position(|(page, _)| *page == self.page))
                .show(ui, |ui| self.page(ui));
        });
        if self.toasts.show(root.ctx()).is_some() {
            self.toasts.push(Toast::new("Brought back."));
        }
        window::edges(root);
    }
}

/// Every icon at the sizes of a small button, a normal one and a tile.
fn icons(ui: &mut Ui) {
    let colors = wiz_ui::theme::current(PRODUCT);
    ui.horizontal_wrapped(|ui| {
        for icon in Icon::ALL {
            let (space, _) = ui.allocate_exact_size(egui::vec2(112.0, 58.0), egui::Sense::hover());
            let mut left = space.left() + 6.0;
            for size in [16.0, 18.0, 32.0] {
                let middle = egui::pos2(left + size / 2.0, space.top() + 18.0);
                let square = egui::Rect::from_center_size(middle, egui::Vec2::splat(size));
                wiz_ui::icons::paint(ui.painter(), square, icon, colors.text, colors.accent);
                left += size + 10.0;
            }
            ui.painter().text(
                egui::pos2(space.left() + 6.0, space.bottom() - 10.0),
                egui::Align2::LEFT_CENTER,
                format!("{icon:?}"),
                egui::FontId::proportional(11.0),
                colors.muted,
            );
        }
    });
}

fn main() -> Result<(), String> {
    let mut arguments = std::env::args().skip(1);
    let first = arguments.next();
    let mut pictures = None;
    if first.as_deref() == Some("--pictures") {
        let folder = arguments.next().map(PathBuf::from);
        let ready = folder
            .as_ref()
            .is_some_and(|folder| std::fs::create_dir_all(folder).is_ok());
        if !ready {
            eprintln!("Give a folder for the pictures that can be written to.");
            std::process::exit(2);
        }
        pictures = folder;
    }
    let mut look = Look::default();
    for word in arguments {
        look.light |= word == "light";
        look.contrast |= word == "contrast";
    }
    let page = first
        .and_then(|wanted| {
            PAGES
                .iter()
                .find(|(_, name)| name.eq_ignore_ascii_case(&wanted))
                .map(|(page, _)| *page)
        })
        .unwrap_or(Page::Basics);
    let viewport = window::frameless(ViewportBuilder::default())
        .with_title("Gallery")
        .with_inner_size([1200., 1120.]);
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    wiz_ui::start::run(
        "corewiz-gallery",
        options,
        Box::new(move |creation| {
            wiz_ui::configure_product_local(&creation.egui_ctx, PRODUCT);
            wiz_ui::theme::apply_look(&creation.egui_ctx, PRODUCT, look);
            Ok(Box::new(Gallery::new(page, look, pictures)))
        }),
    )
}
