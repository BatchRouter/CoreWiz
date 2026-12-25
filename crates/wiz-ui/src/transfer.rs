//! A running copy or download: how far it is, how fast it goes and what is left.
//!
//! The program keeps a [`Speed`], tells it the [`Amount`] that is done from
//! time to time and draws a [`Transfer`]. The names and the work are its own.

use std::borrow::Cow;

use egui::{
    Align, Align2, CornerRadius, Layout, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, Ui,
    WidgetInfo, WidgetType, epaint, pos2, vec2,
};

use crate::{Button, Icon, fonts, icons, motion, palette, palette::blend};

/// What is done and what there is in all, of files and of bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Amount {
    pub files: (u64, u64),
    pub bytes: (u64, u64),
}

impl Amount {
    /// The finished part, from 0 to 1.
    pub fn part(self) -> f32 {
        // Empty files have no bytes to count.
        let (done, all) = if self.bytes.1 > 0 {
            self.bytes
        } else {
            self.files
        };
        (done as f64 / all.max(1) as f64).min(1.0) as f32
    }

    /// Whether all of it is done. What is left then is putting things in place.
    fn complete(self) -> bool {
        self.files.1 > 0 && self.files.0 >= self.files.1 && self.bytes.0 >= self.bytes.1
    }

    /// A file costs time of its own, however small it is.
    fn work((files, bytes): (u64, u64)) -> f64 {
        files as f64 * 262_144.0 + bytes as f64
    }
}

/// Remembers how fast a transfer went.
#[derive(Clone, Debug, Default)]
pub struct Speed {
    /// Bytes done, and the bytes per second at that moment.
    points: Vec<(f64, f64)>,
    last: Option<(f64, Amount)>,
    now: f64,
    /// Work per second, over a longer time than `now`.
    pace: f64,
    peak: f64,
    moved: f64,
    seconds: f64,
    /// Seconds since the last progress.
    still: f64,
}

/// Seconds between two readings.
const READING: f64 = 0.2;
/// After this many seconds without progress the pace says nothing any more.
const STALLED: f64 = 5.0;
const POINTS: usize = 400;

impl Speed {
    /// Tells what is done at the time `now`, in seconds. Call it as often as
    /// you like. A paused transfer does not get slower.
    pub fn record(&mut self, now: f64, amount: Amount, paused: bool) {
        let Some((time, before)) = self.last.filter(|_| !paused) else {
            self.last = (!paused).then_some((now, amount));
            return;
        };
        let passed = now - time;
        if before.complete() || (passed < READING && !amount.complete()) || passed <= 0.0 {
            return;
        }
        self.last = Some((now, amount));
        // An attempt that failed takes its bytes back.
        let moved = amount.bytes.0.saturating_sub(before.bytes.0) as f64;
        let work = Amount::work((amount.files.0, amount.bytes.0))
            - Amount::work((before.files.0, before.bytes.0));
        let follow = |value: &mut f64, to: f64, seconds: f64| {
            // The first reading is all there is to go by.
            let part = if self.seconds == 0.0 {
                1.0
            } else {
                1.0 - (-passed / seconds).exp()
            };
            *value += (to - *value) * part;
        };
        follow(&mut self.now, moved / passed, 0.6);
        follow(&mut self.pace, work.max(0.0) / passed, 4.0);
        self.peak = self.peak.max(self.now);
        self.moved += moved;
        self.seconds += passed;
        self.still = if work > 0.0 { 0.0 } else { self.still + passed };
        self.points.push((amount.bytes.0 as f64, self.now));
        if self.points.len() > POINTS {
            let pairs = self.points.chunks(2);
            self.points = pairs
                .map(|pair| {
                    let sum: f64 = pair.iter().map(|point| point.1).sum();
                    (pair[pair.len() - 1].0, sum / pair.len() as f64)
                })
                .collect();
        }
    }

    /// Bytes per second just now.
    pub fn now(&self) -> f64 {
        self.now
    }

    pub fn average(&self) -> f64 {
        if self.seconds > 0.0 {
            self.moved / self.seconds
        } else {
            0.0
        }
    }

    /// The highest speed. A short burst counts less than one that lasts, but
    /// this is never below the average.
    pub fn peak(&self) -> f64 {
        self.peak.max(self.average())
    }

    /// How many seconds it has been running, without the pauses.
    pub fn seconds(&self) -> f64 {
        self.seconds
    }

    /// The seconds that are left at this pace, or `None` as long as nobody can know.
    pub fn left(&self, amount: Amount) -> Option<f64> {
        let left = Amount::work((
            amount.files.1.saturating_sub(amount.files.0),
            amount.bytes.1.saturating_sub(amount.bytes.0),
        ));
        (self.seconds >= 1.0 && self.pace > 0.0 && !self.stalled()).then_some(left / self.pace)
    }

    /// Whether nothing has moved for a while, for example while a network
    /// drive does not answer.
    pub fn stalled(&self) -> bool {
        self.still >= STALLED
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Still finding out how much there is.
    Looking,
    Running,
    Paused,
    Stopping,
    Done,
    Failed,
}

impl State {
    /// Whether there is still something to pause or stop.
    pub fn active(self) -> bool {
        !matches!(self, Self::Done | Self::Failed)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Pause,
    Resume,
    Stop,
    /// The person has seen how it ended.
    Close,
}

/// What the view shows. `title` names the work ("Copying 120 files") and
/// `places` where it goes ("From Downloads to Backup"). `current` is the file
/// at hand, or the reason when it failed.
pub struct Transfer<'a> {
    pub title: &'a str,
    pub places: &'a str,
    pub current: &'a str,
    pub amount: Amount,
    pub speed: &'a Speed,
    pub state: State,
    /// Whether the program can hold it and go on later.
    pub can_pause: bool,
}

impl Transfer<'_> {
    /// Draws all of it, as wide as there is room. `details` remembers whether
    /// the graph and the numbers are open.
    pub fn show(&self, ui: &mut Ui, details: &mut bool) -> Option<Action> {
        ui.push_id(ui.id().with("wiz_transfer"), |ui| {
            ui.set_width(ui.available_width());
            let action = self.heading(ui);
            // Without a single byte there is nothing to tell but the reason.
            let begun = self.state != State::Failed || self.amount.bytes.0 > 0;
            if begun {
                self.numbers(ui);
                self.bar(ui);
            }
            if self.state == State::Failed {
                let color = palette(ui.ctx()).muted;
                ui.horizontal_top(|ui| {
                    icons::show(ui, Icon::Warning, icons::SIZE, color);
                    ui.add(egui::Label::new(self.current).wrap());
                });
            }
            if !begun {
                return action;
            }
            motion::height(ui, ui.id().with("details"), *details, |ui| {
                self.graph(ui);
                self.table(ui);
            });
            let (icon, label) = if *details {
                (Icon::Up, "Fewer details")
            } else {
                (Icon::ChevronDown, "More details")
            };
            if ui.add(Button::quiet(icon, label)).clicked() {
                *details = !*details;
            }
            action
        })
        .inner
    }

    fn heading(&self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        let muted = palette(ui.ctx()).muted;
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            let mut button = |ui: &mut Ui, icon, label, enabled, on_click| {
                if ui.add_enabled(enabled, Button::icon(icon, label)).clicked() {
                    action = Some(on_click);
                }
            };
            if self.state.active() {
                let waiting = self.state != State::Stopping;
                button(ui, Icon::Stop, "Stop", waiting, Action::Stop);
                if self.state == State::Paused {
                    button(ui, Icon::Play, "Go on", true, Action::Resume);
                } else if self.can_pause {
                    let running = self.state == State::Running;
                    button(ui, Icon::Pause, "Pause", running, Action::Pause);
                }
            } else {
                button(ui, Icon::Close, "Close", true, Action::Close);
            }
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let title = fonts::weight(ui.ctx(), self.title, 600.0).size(15.0);
                ui.add(egui::Label::new(title).truncate());
                ui.add(egui::Label::new(RichText::new(self.places).color(muted)).truncate());
            });
        });
        action
    }

    /// The share in large type, and the speed with the time that is left.
    fn numbers(&self, ui: &mut Ui) {
        let colors = palette(ui.ctx());
        let height = 34.0;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let share = (self.amount.part() * 100.0).floor();
        ui.painter().text(
            rect.left_bottom(),
            Align2::LEFT_BOTTOM,
            format!("{share:.0}%"),
            fonts::font(ui.ctx(), 28.0, 600.0),
            colors.text,
        );
        ui.painter().text(
            rect.right_bottom() - vec2(0.0, 4.0),
            Align2::RIGHT_BOTTOM,
            self.status(),
            egui::TextStyle::Body.resolve(ui.style()),
            colors.muted,
        );
    }

    /// Such as "210 MB/s, about 40 seconds left".
    pub fn status(&self) -> Cow<'static, str> {
        match self.state {
            State::Looking => "Looking through the files".into(),
            State::Paused => "Paused".into(),
            State::Stopping => "Stopping".into(),
            State::Failed => "Not finished".into(),
            State::Done => {
                let speed = self.speed;
                format!("{} in {}", size(self.amount.bytes.0), time(speed.seconds())).into()
            }
            State::Running if self.amount.complete() => "Finishing".into(),
            State::Running if self.speed.stalled() => "Nothing is moving right now".into(),
            State::Running => match self.speed.left(self.amount) {
                None => "Working out the time".into(),
                Some(left) => format!("{}, {}", rate(self.speed.now()), time_left(left)).into(),
            },
        }
    }

    /// A bar in the width of the graph under it, so both have the same scale.
    fn bar(&self, ui: &mut Ui) -> Response {
        let part = if self.state == State::Done {
            1.0
        } else {
            self.amount.part()
        };
        let response = bar(ui, part, self.state != State::Paused);
        let text = format!("{}: {:.0}%, {}", self.title, part * 100.0, self.status());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::ProgressIndicator, true, &text));
        response
    }

    /// The speed over the finished part, on the scale of the bar above it.
    fn graph(&self, ui: &mut Ui) {
        let colors = palette(ui.ctx());
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 104.0), Sense::hover());
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.rect_filled(rect, CornerRadius::same(7), colors.surface);
        // The scale grows in clean steps and glides there, so the line does not jump.
        let top = clean_top(self.speed.peak);
        let shown = motion::number(
            ui.ctx(),
            response.id.with("scale"),
            top as f32,
            motion::Speed::Large,
        ) as f64;
        let inside = Rect::from_min_max(rect.min + vec2(0.0, 22.0), rect.max);
        let all = self.amount.bytes.1.max(1) as f64;
        let place = |(bytes, speed): (f64, f64)| {
            let (x, y) = ((bytes / all).min(1.0), (speed / shown).min(1.0));
            pos2(
                inside.left() + inside.width() * x as f32,
                inside.bottom() - inside.height() * y as f32,
            )
        };
        for part in [1.0, 0.5] {
            let y = inside.bottom() - inside.height() * (part * top / shown) as f32;
            painter.hline(rect.x_range(), y, Stroke::new(1.0_f32, colors.line));
        }
        // The line never gets up here, so the scale stays readable.
        painter.text(
            pos2(rect.left() + 8.0, inside.top() - 3.0),
            Align2::LEFT_BOTTOM,
            rate(top),
            egui::TextStyle::Small.resolve(ui.style()),
            colors.muted,
        );
        let mut line: Vec<Pos2> = self.speed.points.iter().copied().map(place).collect();
        let Some(&end) = line.last() else {
            return;
        };
        line.insert(0, pos2(inside.left(), line[0].y));
        painter.add(area(
            &line,
            inside.bottom(),
            colors.accent.gamma_multiply(0.16),
        ));
        painter.add(Shape::line(line, Stroke::new(2.0_f32, colors.accent)));
        let dot = |mut spot: Pos2| {
            spot.x = spot.x.clamp(rect.left() + 5.0, rect.right() - 5.0);
            painter.circle_filled(spot, 6.0, colors.surface);
            painter.circle_filled(spot, 4.0, colors.accent);
        };
        if self.state.active() {
            dot(end);
        }

        // Pointing at the graph tells how fast it was there.
        let Some(at) = response.hover_pos().filter(|at| at.x <= end.x) else {
            return;
        };
        let near = |point: &&(f64, f64)| (place(**point).x - at.x).abs();
        let Some(point) = (self.speed.points.iter()).min_by(|a, b| near(a).total_cmp(&near(b)))
        else {
            return;
        };
        let spot = place(*point);
        painter.vline(spot.x, inside.y_range(), Stroke::new(1.0_f32, colors.muted));
        dot(spot);
        let text = format!("{} at {:.0}%", rate(point.1), point.0 / all * 100.0);
        response.on_hover_text_at_pointer(text);
    }

    fn table(&self, ui: &mut Ui) {
        let (files, bytes) = (self.amount.files, self.amount.bytes);
        let speed = self.speed;
        let rows = [
            ("File", Cow::from(self.current)),
            (
                "Done",
                format!(
                    "{} of {}, {} of {}",
                    grouped(files.0),
                    self::files(files.1),
                    size(bytes.0),
                    size(bytes.1)
                )
                .into(),
            ),
            (
                "Left",
                format!(
                    "{}, {}",
                    self::files(files.1.saturating_sub(files.0)),
                    size(bytes.1.saturating_sub(bytes.0))
                )
                .into(),
            ),
            (
                "Speed",
                format!(
                    "{} on average, {} at most",
                    rate(speed.average()),
                    rate(speed.peak())
                )
                .into(),
            ),
            ("Time", time(speed.seconds()).into()),
        ];
        let muted = palette(ui.ctx()).muted;
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.add_space(4.0);
        for (name, value) in rows {
            let hidden = match name {
                "File" => value.is_empty() || !self.state.active(),
                "Left" => !self.state.active(),
                _ => false,
            };
            if hidden {
                continue;
            }
            ui.horizontal(|ui| {
                ui.set_height(20.0);
                let left = ui.cursor().left();
                ui.label(RichText::new(name).color(muted));
                ui.add_space(left + 64.0 - ui.cursor().left());
                ui.add(egui::Label::new(value).truncate());
            });
        }
        ui.add_space(4.0);
    }
}

/// A bar that is filled to `part`, from 0 to 1. It turns quiet when `live` is false.
pub fn bar(ui: &mut Ui, part: f32, live: bool) -> Response {
    let colors = palette(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
    let round = CornerRadius::same(4);
    let painter = ui.painter();
    painter.rect_filled(rect, round, blend(colors.surface, colors.accent, 0.14));
    let part = motion::number(
        ui.ctx(),
        response.id.with("part"),
        part.clamp(0.0, 1.0),
        motion::Speed::Large,
    );
    let color = if live { colors.accent } else { colors.muted };
    let color = motion::color(
        ui.ctx(),
        response.id.with("color"),
        color,
        motion::Speed::Small,
    );
    if part > 0.0 {
        let mut full = rect;
        full.set_width((rect.width() * part).max(rect.height()));
        painter.rect_filled(full, round, color);
    }
    response
}

/// The space between a line and the bottom. The line goes from left to right.
fn area(line: &[Pos2], bottom: f32, color: egui::Color32) -> Shape {
    let mut mesh = epaint::Mesh::default();
    for (n, point) in line.iter().enumerate() {
        mesh.colored_vertex(*point, color);
        mesh.colored_vertex(pos2(point.x, bottom), color);
        if n > 0 {
            let n = n as u32 * 2;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n, n + 1);
        }
    }
    Shape::mesh(mesh)
}

/// The next number above `speed` that starts with 1, 2 or 5.
fn clean_top(speed: f64) -> f64 {
    let speed = speed.max(1000.0);
    let unit = 10f64.powf(speed.log10().floor());
    let steps = [1.0, 2.0, 5.0, 10.0];
    let step = steps.into_iter().find(|step| speed <= step * unit);
    step.unwrap_or(10.0) * unit
}

/// Such as "3.2 GB".
pub fn size(bytes: u64) -> String {
    let (mut value, mut unit) = (bytes as f64, "B");
    for next in ["KB", "MB", "GB", "TB", "PB"] {
        // 999.6 would be written as 1000.
        if value < 999.5 {
            break;
        }
        (value, unit) = (value / 1000.0, next);
    }
    let digits = usize::from(value < 9.95 && unit != "B");
    format!("{value:.digits$} {unit}")
}

/// Such as "210 MB/s".
pub fn rate(bytes: f64) -> String {
    format!("{}/s", size(bytes.round() as u64))
}

/// Such as "1,204 files" or "1 file".
pub fn files(count: u64) -> String {
    let noun = if count == 1 { "file" } else { "files" };
    format!("{} {noun}", grouped(count))
}

fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut number = String::new();
    for (n, digit) in digits.chars().enumerate() {
        if n > 0 && (digits.len() - n).is_multiple_of(3) {
            number.push(',');
        }
        number.push(digit);
    }
    number
}

/// Such as "2 min 5 s".
pub fn time(seconds: f64) -> String {
    let seconds = seconds.max(0.0).round() as u64;
    match seconds {
        0 => "less than a second".into(),
        1..60 => format!("{seconds} s"),
        60..3600 => format!("{} min {} s", seconds / 60, seconds % 60),
        _ => format!("{} h {} min", seconds / 3600, seconds % 3600 / 60),
    }
}

/// Such as "about 40 seconds left". It counts down in steps that are as rough
/// as the guess is.
pub fn time_left(seconds: f64) -> String {
    let seconds = seconds.max(0.0).ceil() as u64;
    let (count, unit) = match seconds {
        0..5 => return "a few seconds left".into(),
        5..55 => (seconds.div_ceil(5) * 5, "second"),
        55..5400 => (seconds.div_ceil(60), "minute"),
        5400..172_800 => ((seconds + 1800) / 3600, "hour"),
        _ => (seconds.saturating_add(43_200) / 86_400, "day"),
    };
    let s = if count == 1 { "" } else { "s" };
    format!("about {count} {unit}{s} left")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amount(files: (u64, u64), bytes: (u64, u64)) -> Amount {
        Amount { files, bytes }
    }

    #[test]
    fn a_transfer_that_stands_still_has_no_known_end() {
        let mut speed = Speed::default();
        let at = |done| amount((0, 1), (done, 1_000_000_000));
        for tick in 0..=10 {
            speed.record(
                f64::from(tick),
                at(10_000_000 * u64::from(tick as u32)),
                false,
            );
        }
        assert!(speed.left(at(100_000_000)).is_some());
        for tick in 11..=200 {
            speed.record(f64::from(tick), at(100_000_000), false);
        }
        assert!(speed.stalled());
        assert_eq!(speed.left(at(100_000_000)), None);
        speed.record(201.0, at(110_000_000), false);
        assert!(!speed.stalled());
        assert!(time_left(f64::INFINITY).ends_with("days left"));
    }

    #[test]
    fn a_steady_transfer_has_a_steady_speed_and_a_known_end() {
        let mut speed = Speed::default();
        let all = 1_000_000_000;
        for tick in 0..=40 {
            let now = f64::from(tick) * 0.125;
            speed.record(now, amount((0, 1), (tick as u64 * 12_500_000, all)), false);
        }
        let near = |value: f64, to: f64| (value / to - 1.0).abs() < 0.02;
        assert!(near(speed.now(), 1e8), "{}", speed.now());
        assert!(near(speed.average(), 1e8), "{}", speed.average());
        assert!(near(speed.seconds(), 5.0), "{}", speed.seconds());
        let left = speed.left(amount((0, 1), (all / 2, all))).unwrap();
        assert!(near(left, 5.0), "{left}");
    }

    #[test]
    fn a_pause_costs_no_speed() {
        let mut speed = Speed::default();
        let now = |bytes| amount((0, 1), (bytes, 1000));
        speed.record(0.0, now(0), false);
        speed.record(1.0, now(100), false);
        speed.record(2.0, now(100), true);
        speed.record(60.0, now(100), true);
        speed.record(61.0, now(100), false);
        speed.record(62.0, now(200), false);
        assert_eq!((speed.now(), speed.seconds()), (100.0, 2.0));
        // Bytes of an attempt that failed go back without a negative speed.
        speed.record(63.0, now(0), false);
        assert!(speed.now() >= 0.0 && speed.average() > 0.0);
    }

    #[test]
    fn the_last_steps_do_not_slow_it_down() {
        let mut speed = Speed::default();
        for (now, done) in [(0.0, 0), (1.0, 100), (1.1, 110), (3.0, 110), (9.0, 110)] {
            speed.record(now, amount((done / 110, 1), (done, 110)), false);
        }
        assert_eq!((speed.now().round(), speed.seconds()), (100.0, 1.1));
    }

    #[test]
    fn the_highest_speed_is_never_below_the_average() {
        let mut speed = Speed::default();
        for (now, done) in [(0.0, 0), (0.25, 1), (0.5, 1000)] {
            speed.record(now, amount((0, 1), (done, 9000)), false);
        }
        assert!(speed.peak() >= speed.average() && speed.average() == 2000.0);
    }

    #[test]
    fn a_long_transfer_keeps_few_points_in_order() {
        let mut speed = Speed::default();
        for tick in 0..5000u64 {
            let bytes = tick * tick;
            speed.record(tick as f64, amount((0, 1), (bytes, 25_000_000)), false);
        }
        assert!((POINTS / 2..=POINTS).contains(&speed.points.len()));
        assert!(speed.points.is_sorted_by(|a, b| a.0 < b.0 && a.1 < b.1));
        assert_eq!(clean_top(speed.peak()), 10_000.0);
    }

    #[test]
    fn numbers_read_like_words() {
        assert_eq!(size(999), "999 B");
        assert_eq!(size(999_900), "1.0 MB");
        assert_eq!(size(1_500_000), "1.5 MB");
        assert_eq!(size(210_400_000), "210 MB");
        assert_eq!(size(u64::MAX), "18447 PB");
        assert_eq!(files(1), "1 file");
        assert_eq!(files(0), "0 files");
        assert_eq!(files(1_234_567), "1,234,567 files");
        assert_eq!(time(0.2), "less than a second");
        assert_eq!(time(125.0), "2 min 5 s");
        assert_eq!(time(7500.0), "2 h 5 min");
        assert_eq!(time_left(2.0), "a few seconds left");
        assert_eq!(time_left(41.0), "about 45 seconds left");
        assert_eq!(time_left(56.0), "about 1 minute left");
        assert_eq!(time_left(61.0), "about 2 minutes left");
        assert_eq!(time_left(9000.0), "about 3 hours left");
        assert_eq!(time_left(260_000.0), "about 3 days left");
    }

    #[test]
    fn it_fits_a_narrow_window_in_every_state() {
        let mut speed = Speed::default();
        for tick in 0..40 {
            let bytes = 25_000_000 * tick;
            let now = amount((tick, 1204), (bytes, 1_000_000_000));
            speed.record(tick as f64, now, false);
        }
        let context = egui::Context::default();
        for state in [
            State::Looking,
            State::Running,
            State::Paused,
            State::Stopping,
            State::Done,
            State::Failed,
        ] {
            for width in [300.0, 900.0] {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 600.0))),
                    ..Default::default()
                };
                let mut used = Rect::NOTHING;
                let _ = context.run_ui(input, |ui| {
                    ui.set_max_width(width - 40.0);
                    let transfer = Transfer {
                        title: "Copying 1204 files with a title that is much too long for this",
                        places: "From a folder with quite a long name to another one like it",
                        current: "Holiday/2026/a file with a name that does not fit either.jpeg",
                        amount: amount((39, 1204), (975_000_000, 1_000_000_000)),
                        speed: &speed,
                        state,
                        can_pause: true,
                    };
                    transfer.show(ui, &mut true);
                    used = ui.min_rect();
                });
                assert!(
                    used.width() <= width - 40.0 + 0.5,
                    "{state:?} {width} {used}"
                );
                assert!(used.height() > 200.0, "{state:?} {used}");
            }
        }
    }
}
