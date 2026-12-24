//! The shared controls and movements of `wiz-ui` in one window.
use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Ui, ViewportBuilder, pos2, vec2};
use wiz_ui::{
    Button, Header, Icon, Product, Role,
    motion::{self, Speed},
    selection, window,
};

const PRODUCT: Product = Product::CoreWiz;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Controls,
    Motion,
}

struct Gallery {
    page: Page,
    palette: Product,
    animations: bool,
    text: String,
    on: bool,
    choice: usize,
    // The things that move.
    open: bool,
    panel: bool,
    place: usize,
    order: Vec<usize>,
}

impl Gallery {
    fn new(page: Page) -> Self {
        Self {
            page,
            palette: PRODUCT,
            animations: true,
            text: "Some text".into(),
            on: true,
            choice: 0,
            open: false,
            panel: true,
            place: 0,
            order: (0..5).collect(),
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
                    for (page, label) in [(Page::Controls, "Controls"), (Page::Motion, "Motion")] {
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
            });
        });
        window::edges(root);
    }
}

fn main() -> eframe::Result {
    let page = match std::env::args().nth(1).as_deref() {
        Some("motion") => Page::Motion,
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
