//! What each page shows, state by state.

use eframe::egui::{self, Ui, Vec2, vec2};
use wiz_ui::{Button, Dialog, Dropdown, Empty, Icon, Role, Row, Slider, Tile, Toast, Toasts};

use crate::states::{CHANGE, Sample, State, Target};

use State::{Error, Focused, Hover, Normal, Off, Open, Pressed, Resting};

const FIVE: [State; 5] = [Normal, Hover, Pressed, Focused, Off];

fn sample(
    caption: impl Into<String>,
    size: Vec2,
    state: State,
    draw: impl FnMut(&mut Ui, State) -> Option<Target> + 'static,
) -> Sample {
    Sample {
        caption: caption.into(),
        size,
        state,
        draw: Box::new(draw),
    }
}

/// One sample for each of `states`.
fn each<F>(out: &mut Vec<Sample>, name: &str, size: Vec2, states: &[State], draw: F)
where
    F: Fn(&mut Ui, State) -> Option<Target> + Clone + 'static,
{
    for &state in states {
        let caption = format!("{name}{}", state.name());
        out.push(sample(caption, size, state, draw.clone()));
    }
}

/// The start, the middle and the end of a movement, and the same change with
/// animations off.
fn moving<F>(out: &mut Vec<Sample>, size: Vec2, draw: impl Fn() -> F)
where
    F: FnMut(&mut Ui, State) -> Option<Target> + 'static,
{
    for (caption, millis, animated) in [
        ("Moving: start", 0, true),
        ("Moving: middle", 30, true),
        ("Moving: end", 500, true),
        ("Animations off, at once", 0, false),
    ] {
        let state = State::Moving { millis, animated };
        out.push(sample(caption, size, state, draw()));
    }
}

pub fn basics() -> Vec<Sample> {
    let mut out = Vec::new();
    for (name, role) in [
        ("Main: ", Role::Primary),
        ("Second: ", Role::Secondary),
        ("Quiet: ", Role::Quiet),
    ] {
        each(&mut out, name, vec2(150.0, 52.0), &FIVE, move |ui, _| {
            Some((&ui.add(Button::new(role, Some(Icon::Plus), "New"))).into())
        });
    }
    each(&mut out, "Check: ", vec2(150.0, 52.0), &FIVE, |ui, _| {
        Some((&wiz_ui::checkbox(ui, &mut true, "Check")).into())
    });
    each(&mut out, "Radio: ", vec2(150.0, 52.0), &FIVE, |ui, _| {
        Some((&wiz_ui::radio_value(ui, &mut 1, 1, "One")).into())
    });
    each(&mut out, "Switch: ", vec2(150.0, 52.0), &FIVE, |ui, _| {
        Some((&wiz_ui::switch(ui, &mut true, "Switch")).into())
    });
    each(&mut out, "Slider: ", vec2(150.0, 52.0), &FIVE, |ui, _| {
        let response = ui.add(Slider::new(&mut 40, 0..=100).width(120.0));
        Some((&response).into())
    });
    each(&mut out, "Field: ", vec2(150.0, 52.0), &FIVE, |ui, _| {
        let mut text = "Some text".to_owned();
        let field = wiz_ui::text_edit(ui, &mut text).desired_width(110.0);
        Some((&ui.add(field)).into())
    });
    out
}

const FRUIT: [(u32, &str); 4] = [(0, "Apple"), (1, "Banana"), (2, "Blueberry"), (3, "Cherry")];

fn fruit(ui: &mut Ui, state: State) -> Option<Target> {
    let mut value = 1;
    let mut chooser = Dropdown::new("Fruit", &mut value, &FRUIT).width(150.0);
    if state == Error {
        chooser = chooser.error("This is out of stock.");
    }
    Some((&ui.add(chooser)).into())
}

pub fn dropdown() -> Vec<Sample> {
    let mut out = Vec::new();
    let states = [Normal, Hover, Pressed, Focused, Off, Error];
    each(&mut out, "", vec2(172.0, 52.0), &states, fruit);
    each(&mut out, "", vec2(230.0, 200.0), &[Open], fruit);
    out.push(sample(
        "Open near the bottom",
        vec2(230.0, 200.0),
        Open,
        |ui, state| {
            ui.add_space(148.0);
            fruit(ui, state)
        },
    ));
    out.push(sample("Cut off", vec2(100.0, 52.0), Normal, |ui, _| {
        let long = [(0, "A very long choice")];
        Some((&wiz_ui::dropdown(ui, "Long", &mut 0, &long)).into())
    }));
    out
}

const VIEWS: [(u8, Icon, &str); 3] = [
    (0, Icon::List, "List"),
    (1, Icon::Grid, "Grid"),
    (2, Icon::Map, "Map"),
];

fn views(ui: &mut Ui, state: State) -> Option<Target> {
    let response = wiz_ui::tabs(ui, "View", &mut 0, &VIEWS);
    let mut target = Target::from(&response);
    // Over the second tab, which is not the chosen one.
    if matches!(state, Hover | Pressed | Resting) {
        target.at = response.rect.center();
    }
    Some(target)
}

pub fn tabs() -> Vec<Sample> {
    let mut out = Vec::new();
    each(&mut out, "", vec2(270.0, 52.0), &FIVE, views);
    each(
        &mut out,
        "Icons only, ",
        vec2(130.0, 90.0),
        &[Normal, Resting],
        views,
    );
    moving(&mut out, vec2(270.0, 52.0), || {
        |ui: &mut Ui, _| {
            let later = ui.input(|input| input.time) >= CHANGE;
            wiz_ui::tabs(ui, "View", &mut if later { 2 } else { 0 }, &VIEWS);
            None
        }
    });
    out
}

fn question(ui: &mut Ui, state: State) -> Option<Target> {
    let mut dialog = Dialog::new("Empty the bin?", "What is in it is lost for good.")
        .yes("Empty")
        .no("Keep");
    if state != Error {
        dialog = dialog.danger();
    }
    let _ = dialog.show(ui.ctx());
    // The answer on the right, where it is in a window of this size.
    let screen = ui.ctx().content_rect();
    Some(Target {
        at: screen.center() + vec2(105.0, 30.0),
        id: egui::Id::NULL,
    })
}

pub fn dialog() -> Vec<Sample> {
    let size = vec2(360.0, 190.0);
    let mut out = Vec::new();
    each(
        &mut out,
        "Dangerous: ",
        size,
        &[Normal, Hover, Pressed, Focused],
        question,
    );
    out.push(sample("Ordinary", size, Error, question));
    out.push(sample("Narrow", vec2(200.0, 230.0), Normal, |ui, _| {
        let dialog = Dialog::new(
            "A question with a long title",
            "One sentence that has to wrap.",
        );
        let _ = dialog
            .yes("Replace everything")
            .no("Keep both")
            .show(ui.ctx());
        None
    }));
    out
}

fn message(toasts: Vec<Toast>) -> impl FnMut(&mut Ui, State) -> Option<Target> {
    let mut kept = Toasts::default();
    for toast in toasts {
        kept.push(toast);
    }
    move |ui, _| {
        kept.show(ui.ctx());
        let screen = ui.ctx().content_rect();
        Some(Target {
            at: screen.center_bottom() + vec2(130.0, -40.0),
            id: egui::Id::NULL,
        })
    }
}

fn undo() -> Toast {
    Toast::new("Moved to the bin.").action("Undo", ())
}

pub fn toast() -> Vec<Sample> {
    let size = vec2(380.0, 80.0);
    let mut out = Vec::new();
    for state in [Normal, Hover, Pressed, Focused] {
        out.push(sample(state.name(), size, state, message(vec![undo()])));
    }
    out.push(sample(
        "Error",
        size,
        Normal,
        message(vec![Toast::new("The disk is full.").error()]),
    ));
    out.push(sample(
        "Cut off",
        size,
        Normal,
        message(vec![Toast::new(
            "A message with far more words than fit into one line of it",
        )]),
    ));
    out.push(sample(
        "Several",
        vec2(380.0, 200.0),
        Normal,
        message(vec![
            Toast::new("Copied."),
            undo(),
            Toast::new("Connected to the printer."),
        ]),
    ));
    moving(&mut out, size, || {
        let mut toasts: Toasts = Toasts::default();
        let mut pushed = false;
        move |ui: &mut Ui, _| {
            if !pushed && ui.input(|input| input.time) >= CHANGE {
                toasts.push(Toast::new("Copied."));
                pushed = true;
            }
            toasts.show(ui.ctx());
            None
        }
    });
    out
}

pub fn tooltip() -> Vec<Sample> {
    let size = vec2(330.0, 130.0);
    let button = |ui: &mut Ui, _| Some((&ui.add(Button::icon(Icon::Refresh, "Look again"))).into());
    let long = |ui: &mut Ui, _| {
        let response = ui.add(Button::new(Role::Secondary, None, "Long"));
        let response = wiz_ui::tooltip(
            response,
            "A longer explanation is broken into lines, so that it never gets \
             wider than the eye can follow in one go.",
        );
        Some((&response).into())
    };
    vec![
        sample("Name of an icon button", size, Resting, button),
        sample("Long", size, Resting, long),
        sample("Before the delay", size, Hover, long),
    ]
}

fn wifi(ui: &mut Ui, state: State) -> Option<Target> {
    let mut row = Row::new("Home network")
        .line("Connected")
        .icon(Icon::Network)
        .clickable();
    if state == Error {
        row = row.error("The password was not accepted.");
    }
    Some((&row.show(ui)).into())
}

pub fn row() -> Vec<Sample> {
    let size = vec2(300.0, 68.0);
    let mut out = Vec::new();
    let states = [Normal, Hover, Pressed, Focused, Off, Error];
    each(&mut out, "", size, &states, wifi);
    out.push(sample("Chosen", size, Normal, |ui, _| {
        Row::new("Documents")
            .line("128 files")
            .icon(Icon::Folder)
            .clickable()
            .chosen(true)
            .show(ui);
        None
    }));
    out.push(sample("With a control", size, Normal, |ui, _| {
        Row::new("Night light")
            .line("Warmer colors after sunset")
            .show_with(ui, |ui| wiz_ui::switch(ui, &mut true, "On"));
        None
    }));
    out.push(sample("One line", size, Normal, |ui, _| {
        Row::new("Printer")
            .icon(Icon::Document)
            .show_with(ui, |ui| {
                ui.add(Button::new(Role::Secondary, None, "Remove"))
            });
        None
    }));
    out.push(sample("Cut off", vec2(300.0, 130.0), Resting, |ui, _| {
        ui.set_max_width(160.0);
        let row = Row::new("A file with a very long name.tar.gz")
            .line("In a folder deep down")
            .icon(Icon::Archive);
        Some((&row.show(ui)).into())
    }));
    out
}

fn tile(on: bool, details: bool) -> impl Fn(&mut Ui, State) -> Option<Target> + Clone {
    move |ui, _| {
        let mut on = on;
        let mut tile = Tile::new(Icon::Network, "Wi-Fi", &mut on);
        if details {
            tile = tile.details("Choose a network");
        }
        Some((&tile.show(ui).response).into())
    }
}

pub fn tiles() -> Vec<Sample> {
    let size = vec2(118.0, 116.0);
    let mut out = Vec::new();
    each(&mut out, "Off: ", size, &FIVE[..4], tile(false, true));
    out.push(sample("Disabled", size, Off, tile(false, true)));
    each(&mut out, "On: ", size, &FIVE[..4], tile(true, true));
    out.push(sample("Disabled, on", size, Off, tile(true, true)));
    out.push(sample("No details", size, Normal, tile(true, false)));
    out.push(sample("Over details", size, Hover, |ui, _| {
        let mut on = true;
        let shown = Tile::new(Icon::Network, "Wi-Fi", &mut on)
            .details("Choose a network")
            .show(ui);
        shown.details.map(|details| Target::from(&details))
    }));
    out.push(sample("Long name", size, Normal, |ui, _| {
        let _ = Tile::new(Icon::Lock, "Private browsing mode", &mut false).show(ui);
        None
    }));
    out
}

/// The same small screen three times, with its bar in another place.
fn side(ui: &mut Ui, _: State) -> Option<Target> {
    let sides = [(0, "Left"), (1, "Bottom"), (2, "Right")];
    let palette = wiz_ui::palette(ui.ctx());
    let shown = wiz_ui::pictures(ui, "Side", &mut 1, &sides, |painter, screen, side| {
        painter.rect_filled(screen, 6.0, palette.bg);
        let bar = match side {
            0 => screen.with_max_x(screen.left() + 12.0),
            1 => screen.with_min_y(screen.bottom() - 12.0),
            _ => screen.with_min_x(screen.right() - 12.0),
        };
        painter.rect_filled(bar, 3.0, palette.accent);
    });
    Some((&shown).into())
}

pub fn pictures() -> Vec<Sample> {
    let mut out = Vec::new();
    for state in [Normal, Off] {
        out.push(sample("Three choices", vec2(500.0, 136.0), state, side));
    }
    out.push(sample("Narrow", vec2(250.0, 210.0), Normal, side));
    out
}

pub fn progress() -> Vec<Sample> {
    let size = vec2(260.0, 32.0);
    let bar = |caption: &str, state, part: f32| {
        sample(caption, size, state, move |ui, state| {
            if state == Error {
                wiz_ui::progress_failed(ui, "Copying", part);
            } else {
                wiz_ui::progress(ui, "Copying", part);
            }
            None
        })
    };
    vec![
        bar("Nothing yet", Normal, 0.0),
        bar("Part", Normal, 0.4),
        bar("All", Normal, 1.0),
        bar("Off", Off, 0.4),
        bar("Failed", Error, 0.4),
        sample("Working, standing still", size, Normal, |ui, _| {
            wiz_ui::working(ui, "Looking");
            None
        }),
    ]
}

fn nothing(ui: &mut Ui, state: State) -> Option<Target> {
    let mut empty = if state == Error {
        Empty::new(Icon::Warning, "Not loaded", "The list could not be read.").button("Try again")
    } else {
        Empty::new(
            Icon::Folder,
            "No files yet",
            "Files that you add show here.",
        )
        .button("Add")
    };
    if state == Error {
        empty = empty.error();
    }
    empty.show(ui).map(|button| Target::from(&button))
}

pub fn empty() -> Vec<Sample> {
    let mut out = Vec::new();
    let states = [Normal, Hover, Pressed, Focused, Off, Error];
    each(&mut out, "", vec2(300.0, 220.0), &states, nothing);
    out
}
