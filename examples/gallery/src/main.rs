//! The shared controls and movements of `wiz-ui` in one window.
use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Ui, ViewportBuilder, pos2, vec2};
use wiz_ui::{
    Button, Header, Icon, Product, Role, Slider,
    motion::{self, Speed},
    selection,
    transfer::{self, Action, Amount, State, Transfer},
    window,
};

const PRODUCT: Product = Product::CoreWiz;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Controls,
    Motion,
    Transfer,
}

struct Gallery {
    page: Page,
    palette: Product,
    animations: bool,
    text: String,
    on: bool,
    level: u32,
    balance: i32,
    choice: usize,
    // The things that move.
    open: bool,
    panel: bool,
    place: usize,
    order: Vec<usize>,
    copy: Copy,
}

/// A copy that only exists in the gallery.
struct Copy {
    bytes: f64,
    speed: transfer::Speed,
    state: State,
    details: bool,
}

const COPY_FILES: u64 = 1204;
const COPY_BYTES: u64 = 9_400_000_000;

impl Copy {
    fn new() -> Self {
        Self {
            bytes: 0.,
            speed: transfer::Speed::default(),
            state: State::Running,
            details: true,
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        let (now, passed) = ui.input(|input| (input.time, f64::from(input.stable_dt.min(0.1))));
        if self.state == State::Running {
            // Large files are fast, small ones slow it down.
            let speed = 3.2e8 + 1.4e8 * (now * 0.7).sin() + 0.6e8 * (now * 3.1).sin();
            self.bytes = (self.bytes + speed * passed).min(COPY_BYTES as f64);
            if self.bytes >= COPY_BYTES as f64 {
                self.state = State::Done;
            }
            ui.request_repaint_after(std::time::Duration::from_millis(50));
        }
        let part = self.bytes / COPY_BYTES as f64;
        let files = (part * COPY_FILES as f64) as u64;
        let amount = Amount {
            files: (files, COPY_FILES),
            bytes: (self.bytes as u64, COPY_BYTES),
        };
        self.speed.record(now, amount, self.state != State::Running);
        ui.set_max_width(560.);
        let current = format!("Photos/Summer/IMG_{:04}.jpeg", 2000 + files);
        let failed = self.state == State::Failed;
        let transfer = Transfer {
            title: if self.state == State::Done {
                "Copied 1,204 files"
            } else {
                "Copying 1,204 files"
            },
            places: "From Pictures to Backup",
            current: if failed { "You stopped it." } else { &current },
            amount,
            speed: &self.speed,
            state: self.state,
            can_pause: true,
        };
        match transfer.show(ui, &mut self.details) {
            Some(Action::Pause) => self.state = State::Paused,
            Some(Action::Resume) => self.state = State::Running,
            Some(Action::Stop) => self.state = State::Failed,
            Some(Action::Close) => *self = Self::new(),
            None => {}
        }
    }
}

impl Gallery {
    fn new(page: Page) -> Self {
        Self {
            page,
            palette: PRODUCT,
            animations: true,
            text: "Some text".into(),
            on: true,
            level: 30,
            balance: 40,
            choice: 0,
            open: false,
            panel: true,
            place: 0,
            order: (0..5).collect(),
            copy: Copy::new(),
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        ui.heading("Buttons");
        for enabled in [true, false] {
            ui.horizontal(|ui| {
                for (role, label) in [
                    (Role::Primary, "Main"),
                    (Role::Secondary, "Second"),
                    (Role::Quiet, "Quiet"),
                    (Role::Tab { selected: true }, "Chosen tab"),
                    (Role::Tab { selected: false }, "Tab"),
                ] {
                    ui.add_enabled(enabled, Button::new(role, Some(Icon::Plus), label));
                }
                ui.add_enabled(enabled, Button::icon(Icon::Refresh, "Only an icon"));
            });
        }
        ui.add_space(16.);
        ui.heading("Choices");
        for enabled in [true, false] {
            ui.add_enabled_ui(enabled, |ui| {
                ui.horizontal(|ui| {
                    selection::checkbox(ui, &mut self.on, "Check");
                    selection::radio_value(ui, &mut self.choice, 0, "One");
                    selection::radio_value(ui, &mut self.choice, 1, "Two");
                    selection::switch(ui, &mut self.on, "Switch");
                });
            });
        }
        ui.add_space(16.);
        ui.heading("Sliders");
        for enabled in [true, false] {
            ui.add_enabled_ui(enabled, |ui| {
                ui.horizontal(|ui| {
                    ui.add(Slider::new(&mut self.level, 0..=100).unit(" %"));
                    ui.add_space(24.);
                    ui.add(Slider::new(&mut self.balance, -100..=100).origin(0.));
                });
            });
        }
        ui.add_space(16.);
        ui.heading("Text and progress");
        let field = wiz_ui::text_edit(ui, &mut self.text).desired_width(280.);
        ui.add(field);
        ui.add_space(8.);
        wiz_ui::activity_bar(ui);
    }

    fn motion(&mut self, ui: &mut Ui) {
        let colors = wiz_ui::palette(ui.ctx());
        ui.heading("Come and go");
        if ui
            .add(Button::new(Role::Secondary, None, "Show or hide"))
            .clicked()
        {
            self.panel = !self.panel;
        }
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 70.), Sense::hover());
        let shown = motion::shown(ui.ctx(), "panel", self.panel, Speed::Panel);
        motion::show(ui, shown, vec2(0., 14.), |ui| {
            let card = Rect::from_min_size(area.min, vec2(260., 60.));
            ui.painter().rect_filled(card, 10, colors.surface);
            ui.painter().text(
                card.center(),
                Align2::CENTER_CENTER,
                "A panel",
                FontId::proportional(14.),
                colors.text,
            );
        });

        ui.heading("Open by height");
        if ui
            .add(Button::new(Role::Secondary, None, "More options"))
            .clicked()
        {
            self.open = !self.open;
        }
        motion::height(ui, "more", self.open, |ui| {
            for line in ["First option", "Second option", "Third option"] {
                ui.label(line);
            }
        });
        ui.add_space(12.);

        ui.heading("Move and reshape (click the bar)");
        let (area, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 80.), Sense::click());
        ui.painter().rect_filled(area, 10, colors.panel);
        if response.clicked() {
            self.place = (self.place + 1) % 3;
        }
        let (left, width) = [
            (10., 80.),
            (area.width() - 210., 200.),
            (area.width() / 2., 60.),
        ][self.place];
        let goal = Rect::from_min_size(pos2(left, 10.), vec2(width, 60.));
        let place =
            motion::rect(ui.ctx(), "place", goal, Speed::Large).translate(area.min.to_vec2());
        let accent = [
            colors.accent,
            Color32::from_rgb(230, 160, 90),
            colors.active,
        ][self.place];
        let fill = motion::color(ui.ctx(), "fill", accent, Speed::Large);
        ui.painter().rect_filled(place, 8, fill);
        ui.add_space(12.);

        ui.heading("Change places, and press");
        let (area, _) = ui.allocate_exact_size(vec2(5. * 54., 48.), Sense::hover());
        let mut first = None;
        for (spot, name) in self.order.iter().enumerate() {
            let left = motion::number(ui.ctx(), ("tile", name), spot as f32 * 54., Speed::Panel);
            let tile = Rect::from_min_size(pos2(area.left() + left, area.top()), vec2(48., 48.));
            let response = ui.interact(tile, ui.id().with(("tile", name)), Sense::click());
            motion::press(ui, &response, |ui| {
                ui.painter().rect_filled(tile, 10, colors.surface);
                ui.painter().text(
                    tile.center(),
                    Align2::CENTER_CENTER,
                    name + 1,
                    FontId::proportional(18.),
                    colors.accent,
                );
            });
            if response.clicked() {
                first = Some(spot);
            }
        }
        if let Some(spot) = first {
            let name = self.order.remove(spot);
            self.order.insert(0, name);
        }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, root: &mut Ui, _: &mut eframe::Frame) {
        let length = if self.animations { motion::LENGTH } else { 0. };
        if root.ctx().global_style().animation_time != length {
            root.ctx()
                .all_styles_mut(|style| style.animation_time = length);
        }
        Header::new(PRODUCT)
            .title("Gallery")
            .window()
            .show_inside(root, |bar| {
                bar.leading(|ui| {
                    for (page, label) in [
                        (Page::Controls, "Controls"),
                        (Page::Motion, "Motion"),
                        (Page::Transfer, "Transfer"),
                    ] {
                        let role = Role::Tab {
                            selected: self.page == page,
                        };
                        if ui.add(Button::new(role, None, label)).clicked() {
                            self.page = page;
                        }
                    }
                });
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
                });
            });
        egui::CentralPanel::default().show_inside(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| match self.page {
                Page::Controls => self.controls(ui),
                Page::Motion => self.motion(ui),
                Page::Transfer => self.copy.show(ui),
            });
        });
        window::edges(root);
    }
}

fn main() -> eframe::Result {
    let page = match std::env::args().nth(1).as_deref() {
        Some("motion") => Page::Motion,
        Some("transfer") => Page::Transfer,
        _ => Page::Controls,
    };
    let viewport = window::frameless(ViewportBuilder::default())
        .with_title("Gallery")
        .with_inner_size([820., 620.]);
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "corewiz-gallery",
        options,
        Box::new(move |creation| {
            wiz_ui::configure_product_local(&creation.egui_ctx, PRODUCT);
            Ok(Box::new(Gallery::new(page)))
        }),
    )
}
