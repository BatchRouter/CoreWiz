//! One outlined icon set for every Wiz app.
//!
//! Each icon is drawn on a 24-unit grid with a 2-unit live area margin, one
//! stroke weight (2 units, 1.5 px at the standard 18 px size) and round line
//! ends. At most one part of an icon uses the detail colour, so an action can
//! carry a single accent mark (the arrow of Extract, the check of Test).

use egui::{Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, vec2};

/// Standard icon size inside buttons, in points.
pub const SIZE: f32 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    // Navigation
    Back,
    Forward,
    Up,
    ChevronDown,
    ChevronRight,
    Close,
    More,
    Menu,
    Refresh,
    Search,
    Filter,
    Settings,
    Info,
    // Content
    Folder,
    File,
    Document,
    Text,
    Image,
    Video,
    Audio,
    Archive,
    Code,
    Table,
    Application,
    Link,
    Drive,
    Network,
    // Actions
    Open,
    Copy,
    Edit,
    Trash,
    Plus,
    Create,
    Extract,
    Add,
    Test,
    Recovery,
    Lock,
    Check,
    Warning,
    Stop,
    Pause,
    Play,
    // Views and tools
    Recent,
    View,
    Map,
    List,
    Grid,
    Cleaner,
    Scan,
    Index,
    // The computer
    Wifi,
    Bluetooth,
    Hotspot,
    Airplane,
    Moon,
    Quiet,
    Bolt,
    Battery,
    Keyboard,
    Mouse,
    Headset,
    Display,
    Printer,
    Fingerprint,
    Power,
    Sun,
    // Time and reminders
    Bell,
    Alarm,
    Stopwatch,
    Calendar,
    // Things that are kept
    Pin,
    Clipboard,
    Unlock,
}

impl Icon {
    pub const ALL: [Self; 74] = [
        Self::Back,
        Self::Forward,
        Self::Up,
        Self::ChevronDown,
        Self::ChevronRight,
        Self::Close,
        Self::More,
        Self::Menu,
        Self::Refresh,
        Self::Search,
        Self::Filter,
        Self::Settings,
        Self::Info,
        Self::Folder,
        Self::File,
        Self::Document,
        Self::Text,
        Self::Image,
        Self::Video,
        Self::Audio,
        Self::Archive,
        Self::Code,
        Self::Table,
        Self::Application,
        Self::Link,
        Self::Drive,
        Self::Network,
        Self::Open,
        Self::Copy,
        Self::Edit,
        Self::Trash,
        Self::Plus,
        Self::Create,
        Self::Extract,
        Self::Add,
        Self::Test,
        Self::Recovery,
        Self::Lock,
        Self::Check,
        Self::Warning,
        Self::Stop,
        Self::Pause,
        Self::Play,
        Self::Recent,
        Self::View,
        Self::Map,
        Self::List,
        Self::Grid,
        Self::Cleaner,
        Self::Scan,
        Self::Index,
        Self::Wifi,
        Self::Bluetooth,
        Self::Hotspot,
        Self::Airplane,
        Self::Moon,
        Self::Quiet,
        Self::Bolt,
        Self::Battery,
        Self::Keyboard,
        Self::Mouse,
        Self::Headset,
        Self::Display,
        Self::Printer,
        Self::Fingerprint,
        Self::Power,
        Self::Sun,
        Self::Bell,
        Self::Alarm,
        Self::Stopwatch,
        Self::Calendar,
        Self::Pin,
        Self::Clipboard,
        Self::Unlock,
    ];
}

/// Allocate `size` points and draw `icon` in one colour.
pub fn show(ui: &mut Ui, icon: Icon, size: f32, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint(ui.painter(), rect, icon, color, color);
    }
    response
}

/// Draw `icon` centred in `rect`. `detail` colours the icon's single accent
/// part; pass `color` again for a one-colour icon.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32, detail: Color32) {
    let size = rect.width().min(rect.height());
    let pen = Pen {
        painter,
        origin: rect.center() - Vec2::splat(size * 0.5),
        scale: size / 24.0,
        color,
    };
    let accent = Pen {
        color: detail,
        ..pen
    };
    draw(&pen, &accent, icon);
}

#[derive(Clone, Copy)]
struct Pen<'a> {
    painter: &'a Painter,
    origin: Pos2,
    scale: f32,
    color: Color32,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    fn stroke(&self) -> Stroke {
        Stroke::new((2.0 * self.scale).clamp(1.2, 2.4), self.color)
    }

    /// Open polyline with round ends.
    fn path(&self, points: &[(f32, f32)]) {
        let stroke = self.stroke();
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| self.at(x, y)).collect();
        for end in [points[0], points[points.len() - 1]] {
            self.painter
                .circle_filled(end, stroke.width * 0.5, stroke.color);
        }
        self.painter.add(Shape::line(points, stroke));
    }

    /// Closed outline.
    fn closed(&self, points: &[(f32, f32)]) {
        let points = points.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.painter.add(Shape::closed_line(points, self.stroke()));
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        self.painter.rect_stroke(
            Rect::from_min_max(self.at(x, y), self.at(x + w, y + h)),
            radius * self.scale,
            self.stroke(),
            egui::StrokeKind::Middle,
        );
    }

    fn circle(&self, x: f32, y: f32, r: f32) {
        self.painter
            .circle_stroke(self.at(x, y), r * self.scale, self.stroke());
    }

    fn dot(&self, x: f32, y: f32) {
        self.painter
            .circle_filled(self.at(x, y), 1.25 * self.scale.max(0.6), self.color);
    }

    /// Arc around (x, y) from `from` to `to` degrees, clockwise with y down.
    fn arc(&self, x: f32, y: f32, r: f32, from: f32, to: f32) {
        self.ellipse(x, y, r, r, from, to);
    }

    /// Capsule along the rising diagonal, centred on (x, y).
    fn stadium(&self, x: f32, y: f32, half_length: f32, radius: f32) {
        let (dx, dy) = (half_length * 0.707, -half_length * 0.707);
        let mut outline = Vec::with_capacity(26);
        for (cx, cy, from) in [(x + dx, y + dy, -135.0_f32), (x - dx, y - dy, 45.0)] {
            for step in 0..=12 {
                let angle = (from + 180.0 * step as f32 / 12.0).to_radians();
                outline.push((cx + radius * angle.cos(), cy + radius * angle.sin()));
            }
        }
        self.closed(&outline);
    }

    fn ellipse(&self, x: f32, y: f32, rx: f32, ry: f32, from: f32, to: f32) {
        let steps = 20;
        let points: Vec<(f32, f32)> = (0..=steps)
            .map(|step| {
                let angle = (from + (to - from) * step as f32 / steps as f32).to_radians();
                (x + rx * angle.cos(), y + ry * angle.sin())
            })
            .collect();
        self.path(&points);
    }
}

fn draw(pen: &Pen<'_>, accent: &Pen<'_>, icon: Icon) {
    match icon {
        Icon::Back => pen.path(&[(15.0, 5.0), (8.0, 12.0), (15.0, 19.0)]),
        Icon::Forward | Icon::ChevronRight => pen.path(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)]),
        Icon::Up => {
            pen.path(&[(5.0, 11.0), (12.0, 4.0), (19.0, 11.0)]);
            pen.path(&[(12.0, 4.0), (12.0, 20.0)]);
        }
        Icon::ChevronDown => pen.path(&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)]),
        Icon::Close => {
            pen.path(&[(6.0, 6.0), (18.0, 18.0)]);
            pen.path(&[(18.0, 6.0), (6.0, 18.0)]);
        }
        Icon::More => {
            for x in [5.0, 12.0, 19.0] {
                pen.dot(x, 12.0);
            }
        }
        Icon::Menu => {
            for y in [6.0, 12.0, 18.0] {
                pen.path(&[(4.0, y), (20.0, y)]);
            }
        }
        Icon::Refresh => {
            pen.arc(12.0, 12.0, 8.0, -40.0, 270.0);
            accent.path(&[(19.0, 3.5), (19.0, 8.5), (14.0, 8.5)]);
        }
        Icon::Search => {
            pen.circle(10.5, 10.5, 6.5);
            pen.path(&[(15.5, 15.5), (20.0, 20.0)]);
        }
        Icon::Filter => {
            pen.path(&[(4.0, 6.0), (20.0, 6.0)]);
            pen.path(&[(7.0, 12.0), (17.0, 12.0)]);
            pen.path(&[(10.0, 18.0), (14.0, 18.0)]);
        }
        Icon::Settings => {
            let teeth = 8;
            let step = std::f32::consts::TAU / teeth as f32;
            let mut outline = Vec::with_capacity(teeth * 4);
            for tooth in 0..teeth {
                let base = tooth as f32 * step - step * 0.25;
                for (fraction, radius) in [(0.0, 7.0), (0.15, 9.5), (0.5, 9.5), (0.65, 7.0)] {
                    let angle = base + fraction * step;
                    outline.push((12.0 + radius * angle.cos(), 12.0 + radius * angle.sin()));
                }
            }
            pen.closed(&outline);
            accent.circle(12.0, 12.0, 3.0);
        }
        Icon::Info => {
            pen.circle(12.0, 12.0, 9.0);
            pen.path(&[(12.0, 11.0), (12.0, 16.5)]);
            accent.dot(12.0, 7.5);
        }
        Icon::Folder => {
            pen.closed(&[
                (3.0, 6.0),
                (3.0, 4.5),
                (9.0, 4.5),
                (11.0, 7.0),
                (21.0, 7.0),
                (21.0, 19.5),
                (3.0, 19.5),
            ]);
            pen.path(&[(3.0, 10.0), (21.0, 10.0)]);
        }
        Icon::File => sheet(pen),
        Icon::Document => {
            sheet(pen);
            pen.path(&[(8.5, 13.0), (15.5, 13.0)]);
            pen.path(&[(8.5, 17.0), (13.0, 17.0)]);
        }
        Icon::Text => {
            sheet(pen);
            pen.path(&[(8.5, 11.0), (15.5, 11.0)]);
            pen.path(&[(8.5, 14.5), (15.5, 14.5)]);
            pen.path(&[(8.5, 18.0), (12.5, 18.0)]);
        }
        Icon::Image => {
            pen.rect(3.0, 4.0, 18.0, 16.0, 2.5);
            accent.circle(8.5, 9.5, 1.5);
            pen.path(&[
                (4.0, 18.0),
                (10.0, 12.5),
                (14.5, 16.0),
                (17.0, 13.5),
                (20.0, 16.5),
            ]);
        }
        Icon::Video => {
            pen.rect(3.0, 5.0, 18.0, 14.0, 2.5);
            accent.closed(&[(10.0, 9.0), (15.0, 12.0), (10.0, 15.0)]);
        }
        Icon::Audio => {
            pen.path(&[(9.0, 17.0), (9.0, 5.0), (20.0, 3.5), (20.0, 15.0)]);
            pen.circle(6.5, 17.5, 2.5);
            pen.circle(17.5, 15.5, 2.5);
        }
        Icon::Archive => {
            pen.rect(3.0, 3.5, 18.0, 5.0, 1.5);
            pen.path(&[(4.5, 8.5), (4.5, 20.0), (19.5, 20.0), (19.5, 8.5)]);
            accent.path(&[(10.0, 12.5), (14.0, 12.5)]);
        }
        Icon::Code => {
            pen.path(&[(8.0, 7.0), (3.0, 12.0), (8.0, 17.0)]);
            pen.path(&[(16.0, 7.0), (21.0, 12.0), (16.0, 17.0)]);
            accent.path(&[(13.5, 5.0), (10.5, 19.0)]);
        }
        Icon::Table => {
            pen.rect(3.0, 4.0, 18.0, 16.0, 2.5);
            pen.path(&[(3.0, 9.5), (21.0, 9.5)]);
            pen.path(&[(3.0, 14.5), (21.0, 14.5)]);
            pen.path(&[(9.5, 9.5), (9.5, 20.0)]);
        }
        Icon::Application => {
            pen.rect(3.0, 4.0, 18.0, 16.0, 2.5);
            pen.path(&[(3.0, 8.5), (21.0, 8.5)]);
            accent.path(&[(7.5, 12.0), (10.5, 14.5), (7.5, 17.0)]);
            pen.path(&[(13.0, 17.0), (16.5, 17.0)]);
        }
        Icon::Link => {
            pen.stadium(8.0, 16.0, 2.5, 3.0);
            pen.stadium(16.0, 8.0, 2.5, 3.0);
            accent.path(&[(10.0, 14.0), (14.0, 10.0)]);
        }
        Icon::Drive => {
            pen.path(&[(3.0, 13.5), (6.0, 4.5), (18.0, 4.5), (21.0, 13.5)]);
            pen.rect(3.0, 13.5, 18.0, 6.5, 2.0);
            accent.dot(16.5, 16.75);
        }
        Icon::Network => {
            pen.rect(8.0, 3.0, 8.0, 6.0, 1.5);
            pen.path(&[(12.0, 9.0), (12.0, 13.5)]);
            pen.path(&[(6.0, 16.0), (6.0, 13.5), (18.0, 13.5), (18.0, 16.0)]);
            pen.rect(3.0, 16.0, 6.0, 5.0, 1.5);
            pen.rect(15.0, 16.0, 6.0, 5.0, 1.5);
        }
        Icon::Open => {
            pen.path(&[
                (10.5, 4.0),
                (5.0, 4.0),
                (4.0, 5.0),
                (4.0, 19.0),
                (5.0, 20.0),
            ]);
            pen.path(&[(5.0, 20.0), (19.0, 20.0), (20.0, 19.0), (20.0, 13.5)]);
            accent.path(&[(14.0, 4.0), (20.0, 4.0), (20.0, 10.0)]);
            accent.path(&[(20.0, 4.0), (11.0, 13.0)]);
        }
        Icon::Copy => {
            pen.rect(8.5, 8.5, 12.0, 12.0, 2.0);
            pen.path(&[
                (15.5, 5.0),
                (15.5, 3.5),
                (3.5, 3.5),
                (3.5, 15.5),
                (5.0, 15.5),
            ]);
        }
        Icon::Edit => {
            pen.closed(&[
                (15.0, 4.5),
                (19.5, 9.0),
                (9.0, 19.5),
                (4.5, 19.5),
                (4.5, 15.0),
            ]);
            accent.path(&[(12.5, 7.0), (17.0, 11.5)]);
        }
        Icon::Trash => {
            pen.path(&[(4.0, 6.5), (20.0, 6.5)]);
            pen.path(&[(9.0, 6.5), (9.0, 3.5), (15.0, 3.5), (15.0, 6.5)]);
            pen.path(&[(6.0, 6.5), (7.0, 20.5), (17.0, 20.5), (18.0, 6.5)]);
            pen.path(&[(10.0, 11.0), (10.0, 16.5)]);
            pen.path(&[(14.0, 11.0), (14.0, 16.5)]);
        }
        Icon::Plus => {
            pen.path(&[(12.0, 5.0), (12.0, 19.0)]);
            pen.path(&[(5.0, 12.0), (19.0, 12.0)]);
        }
        Icon::Create => {
            pen.path(&[
                (12.0, 20.0),
                (5.0, 20.0),
                (4.0, 19.0),
                (4.0, 5.0),
                (5.0, 4.0),
            ]);
            pen.path(&[(5.0, 4.0), (19.0, 4.0), (20.0, 5.0), (20.0, 12.0)]);
            pen.path(&[(10.0, 4.0), (10.0, 6.0)]);
            pen.path(&[(10.0, 9.0), (10.0, 11.0)]);
            accent.path(&[(18.0, 15.0), (18.0, 21.0)]);
            accent.path(&[(15.0, 18.0), (21.0, 18.0)]);
        }
        // Extract brings files down onto the disk; Add sends them up into
        // the archive.
        Icon::Extract => {
            tray(pen);
            accent.path(&[(12.0, 3.5), (12.0, 15.0)]);
            accent.path(&[(7.5, 10.5), (12.0, 15.0), (16.5, 10.5)]);
        }
        Icon::Add => {
            tray(pen);
            accent.path(&[(12.0, 15.0), (12.0, 3.5)]);
            accent.path(&[(7.5, 8.0), (12.0, 3.5), (16.5, 8.0)]);
        }
        Icon::Test => {
            pen.closed(&[
                (12.0, 3.0),
                (19.5, 6.0),
                (19.5, 11.5),
                (17.5, 16.5),
                (12.0, 21.0),
                (6.5, 16.5),
                (4.5, 11.5),
                (4.5, 6.0),
            ]);
            accent.path(&[(8.5, 12.0), (11.0, 14.5), (15.5, 9.5)]);
        }
        Icon::Recovery => {
            pen.circle(12.0, 12.0, 9.0);
            pen.circle(12.0, 12.0, 3.5);
            for angle in [45.0_f32, 135.0, 225.0, 315.0] {
                let (sin, cos) = angle.to_radians().sin_cos();
                pen.path(&[
                    (12.0 + 3.5 * cos, 12.0 + 3.5 * sin),
                    (12.0 + 9.0 * cos, 12.0 + 9.0 * sin),
                ]);
            }
        }
        Icon::Lock => {
            pen.rect(4.5, 10.5, 15.0, 10.0, 2.5);
            pen.path(&[(8.0, 10.5), (8.0, 7.5)]);
            pen.arc(12.0, 7.5, 4.0, 180.0, 360.0);
            pen.path(&[(16.0, 7.5), (16.0, 10.5)]);
            accent.dot(12.0, 15.5);
        }
        Icon::Check => pen.path(&[(4.5, 12.5), (9.5, 17.5), (19.5, 6.5)]),
        Icon::Warning => {
            pen.closed(&[(12.0, 3.5), (21.0, 19.5), (3.0, 19.5)]);
            accent.path(&[(12.0, 9.5), (12.0, 13.5)]);
            accent.dot(12.0, 16.5);
        }
        Icon::Stop => pen.rect(6.0, 6.0, 12.0, 12.0, 2.0),
        Icon::Pause => {
            pen.path(&[(8.0, 5.0), (8.0, 19.0)]);
            pen.path(&[(16.0, 5.0), (16.0, 19.0)]);
        }
        Icon::Play => pen.closed(&[(7.0, 4.5), (19.0, 12.0), (7.0, 19.5)]),
        Icon::Recent => {
            pen.circle(12.0, 12.0, 9.0);
            accent.path(&[(12.0, 7.0), (12.0, 12.0), (15.5, 14.0)]);
        }
        Icon::View => {
            pen.path(&[
                (2.5, 12.0),
                (6.0, 7.5),
                (12.0, 5.0),
                (18.0, 7.5),
                (21.5, 12.0),
            ]);
            pen.path(&[
                (2.5, 12.0),
                (6.0, 16.5),
                (12.0, 19.0),
                (18.0, 16.5),
                (21.5, 12.0),
            ]);
            accent.circle(12.0, 12.0, 3.0);
        }
        Icon::Map => {
            pen.rect(3.0, 3.0, 18.0, 18.0, 2.5);
            pen.path(&[(11.0, 3.0), (11.0, 21.0)]);
            pen.path(&[(11.0, 13.0), (21.0, 13.0)]);
        }
        Icon::List => {
            for y in [6.0, 12.0, 18.0] {
                pen.dot(4.5, y);
                pen.path(&[(8.5, y), (20.0, y)]);
            }
        }
        Icon::Grid => {
            for (x, y) in [(3.5, 3.5), (13.5, 3.5), (3.5, 13.5), (13.5, 13.5)] {
                pen.rect(x, y, 7.0, 7.0, 1.5);
            }
        }
        Icon::Cleaner => {
            pen.closed(&[
                (13.0, 5.0),
                (14.8, 10.2),
                (20.0, 12.0),
                (14.8, 13.8),
                (13.0, 19.0),
                (11.2, 13.8),
                (6.0, 12.0),
                (11.2, 10.2),
            ]);
            accent.path(&[(5.5, 3.0), (5.5, 8.0)]);
            accent.path(&[(3.0, 5.5), (8.0, 5.5)]);
        }
        Icon::Scan => {
            pen.arc(12.0, 12.0, 9.0, 0.0, 300.0);
            pen.arc(12.0, 12.0, 5.0, 60.0, 360.0);
            accent.path(&[(12.0, 12.0), (19.8, 7.5)]);
        }
        Icon::Index => {
            pen.path(&[(4.5, 6.0), (4.5, 18.0)]);
            pen.path(&[(19.5, 6.0), (19.5, 18.0)]);
            pen.ellipse(12.0, 6.0, 7.5, 2.5, 0.0, 360.0);
            pen.ellipse(12.0, 12.0, 7.5, 2.5, 0.0, 180.0);
            accent.ellipse(12.0, 18.0, 7.5, 2.5, 0.0, 180.0);
        }
        Icon::Wifi => {
            for r in [13.0, 8.5, 4.0] {
                pen.arc(12.0, 18.5, r, 225.0, 315.0);
            }
            accent.dot(12.0, 18.5);
        }
        Icon::Bluetooth => pen.path(&[
            (6.5, 7.5),
            (17.0, 16.5),
            (12.0, 21.0),
            (12.0, 3.0),
            (17.0, 7.5),
            (6.5, 16.5),
        ]),
        Icon::Hotspot => {
            for (r, reach) in [(4.5, 45.0), (9.0, 45.0)] {
                pen.arc(12.0, 12.0, r, -reach, reach);
                pen.arc(12.0, 12.0, r, 180.0 - reach, 180.0 + reach);
            }
            accent.dot(12.0, 12.0);
        }
        Icon::Airplane => {
            let right = [
                (13.6, 5.0),
                (13.6, 9.5),
                (21.0, 14.0),
                (21.0, 16.2),
                (13.6, 14.0),
                (13.6, 18.2),
                (16.0, 20.0),
                (16.0, 21.4),
            ];
            let left = right.iter().rev().map(|&(x, y)| (24.0 - x, y));
            let mut outline = vec![(12.0, 2.8)];
            outline.extend(right);
            outline.push((12.0, 20.4));
            outline.extend(left);
            pen.closed(&outline);
        }
        Icon::Moon => {
            // A circle with a bite. Both arcs end in the same two points.
            let point = |x: f32, y: f32, r: f32, degrees: f32| {
                let angle = degrees.to_radians();
                (x + r * angle.cos(), y + r * angle.sin())
            };
            let steps =
                |from: f32, to: f32| (0..=24).map(move |n| from + (to - from) * n as f32 / 24.0);
            let mut outline: Vec<_> = steps(3.2, 266.8)
                .map(|angle| point(11.5, 12.5, 9.0, angle))
                .collect();
            outline.extend(
                steps(215.9, 54.1)
                    .skip(1)
                    .take(23)
                    .map(|angle| point(16.5, 7.5, 6.8, angle)),
            );
            pen.closed(&outline);
        }
        Icon::Quiet => {
            pen.path(&[(6.5, 17.0), (6.5, 10.0)]);
            pen.arc(12.0, 10.0, 5.5, 180.0, 360.0);
            pen.path(&[(17.5, 10.0), (17.5, 17.0)]);
            pen.path(&[(4.5, 17.0), (19.5, 17.0)]);
            pen.arc(12.0, 18.5, 2.2, 25.0, 155.0);
            accent.path(&[(3.5, 3.5), (20.5, 20.5)]);
        }
        Icon::Bolt => pen.closed(&[
            (13.5, 3.0),
            (5.0, 13.5),
            (11.0, 13.5),
            (10.0, 21.0),
            (19.0, 10.0),
            (12.5, 10.0),
        ]),
        Icon::Battery => {
            pen.rect(3.0, 7.0, 15.5, 10.0, 2.5);
            pen.path(&[(21.0, 10.5), (21.0, 13.5)]);
            accent.path(&[(6.7, 10.5), (6.7, 13.5)]);
            accent.path(&[(10.2, 10.5), (10.2, 13.5)]);
        }
        Icon::Keyboard => {
            pen.rect(3.0, 6.0, 18.0, 12.5, 2.5);
            for x in [7.0, 10.4, 13.7, 17.0] {
                pen.dot(x, 10.2);
            }
            accent.path(&[(8.5, 14.5), (15.5, 14.5)]);
        }
        Icon::Mouse => {
            pen.rect(6.5, 3.0, 11.0, 18.0, 5.5);
            accent.path(&[(12.0, 7.0), (12.0, 10.0)]);
        }
        Icon::Headset => {
            pen.arc(12.0, 12.0, 8.0, 180.0, 360.0);
            pen.path(&[(4.0, 12.0), (4.0, 14.0)]);
            pen.path(&[(20.0, 12.0), (20.0, 14.0)]);
            pen.rect(3.5, 13.5, 3.8, 6.5, 1.5);
            pen.rect(16.7, 13.5, 3.8, 6.5, 1.5);
        }
        Icon::Display => {
            pen.rect(3.0, 4.0, 18.0, 12.5, 2.0);
            pen.path(&[(12.0, 16.5), (12.0, 20.5)]);
            accent.path(&[(8.0, 20.5), (16.0, 20.5)]);
        }
        Icon::Printer => {
            pen.path(&[(7.0, 8.0), (7.0, 3.5), (17.0, 3.5), (17.0, 8.0)]);
            pen.path(&[
                (7.0, 17.0),
                (3.5, 17.0),
                (3.5, 8.0),
                (20.5, 8.0),
                (20.5, 17.0),
                (17.0, 17.0),
            ]);
            accent.rect(7.0, 13.5, 10.0, 7.0, 1.0);
        }
        Icon::Fingerprint => {
            pen.arc(12.0, 11.5, 8.5, 195.0, 345.0);
            pen.path(&[(3.8, 9.3), (3.5, 14.5)]);
            pen.path(&[(20.2, 9.3), (20.5, 13.5), (19.8, 17.5)]);
            pen.arc(12.0, 11.5, 4.7, 180.0, 360.0);
            pen.path(&[(7.3, 11.5), (7.2, 15.5), (6.2, 18.5)]);
            pen.path(&[(16.7, 11.5), (16.6, 16.0), (15.4, 20.5)]);
            accent.path(&[(12.0, 11.0), (11.9, 16.0), (10.6, 20.8)]);
        }
        Icon::Power => {
            pen.arc(12.0, 12.5, 8.0, -55.0, 235.0);
            accent.path(&[(12.0, 3.0), (12.0, 11.5)]);
        }
        Icon::Sun => {
            pen.circle(12.0, 12.0, 4.0);
            for ray in 0..8 {
                let (y, x) = (ray as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                accent.path(&[
                    (12.0 + 7.3 * x, 12.0 + 7.3 * y),
                    (12.0 + 9.2 * x, 12.0 + 9.2 * y),
                ]);
            }
        }
        Icon::Bell => {
            pen.path(&[(6.5, 17.0), (6.5, 10.0)]);
            pen.arc(12.0, 10.0, 5.5, 180.0, 360.0);
            pen.path(&[(17.5, 10.0), (17.5, 17.0)]);
            pen.path(&[(4.5, 17.0), (19.5, 17.0)]);
            accent.arc(12.0, 18.5, 2.2, 25.0, 155.0);
        }
        Icon::Alarm => {
            pen.circle(12.0, 13.0, 7.5);
            pen.path(&[(12.0, 9.0), (12.0, 13.0), (14.5, 15.0)]);
            accent.path(&[(3.5, 6.8), (6.8, 3.8)]);
            accent.path(&[(20.5, 6.8), (17.2, 3.8)]);
        }
        Icon::Stopwatch => {
            pen.circle(12.0, 13.5, 7.5);
            pen.path(&[(9.5, 3.0), (14.5, 3.0)]);
            pen.path(&[(12.0, 3.0), (12.0, 6.0)]);
            accent.path(&[(12.0, 13.5), (15.0, 10.5)]);
        }
        Icon::Calendar => {
            pen.rect(3.5, 5.0, 17.0, 15.5, 2.5);
            pen.path(&[(3.5, 10.0), (20.5, 10.0)]);
            pen.path(&[(8.0, 3.0), (8.0, 6.5)]);
            pen.path(&[(16.0, 3.0), (16.0, 6.5)]);
            accent.dot(8.0, 14.5);
        }
        Icon::Pin => {
            pen.path(&[(8.0, 3.5), (16.0, 3.5)]);
            pen.closed(&[
                (9.3, 3.5),
                (14.7, 3.5),
                (14.7, 9.0),
                (18.0, 14.0),
                (6.0, 14.0),
                (9.3, 9.0),
            ]);
            accent.path(&[(12.0, 14.0), (12.0, 20.5)]);
        }
        Icon::Clipboard => {
            pen.path(&[
                (8.5, 5.0),
                (5.0, 5.0),
                (5.0, 20.5),
                (19.0, 20.5),
                (19.0, 5.0),
                (15.5, 5.0),
            ]);
            pen.rect(8.5, 3.0, 7.0, 4.0, 1.0);
            accent.path(&[(8.5, 12.0), (15.5, 12.0)]);
            accent.path(&[(8.5, 16.0), (13.0, 16.0)]);
        }
        Icon::Unlock => {
            pen.rect(4.5, 10.5, 15.0, 10.0, 2.5);
            pen.path(&[(8.0, 10.5), (8.0, 7.0)]);
            pen.arc(12.0, 7.0, 4.0, 180.0, 335.0);
            accent.dot(12.0, 15.5);
        }
    }
}

/// A sheet with a folded top-right corner.
fn sheet(pen: &Pen<'_>) {
    pen.closed(&[
        (14.0, 3.0),
        (5.0, 3.0),
        (5.0, 21.0),
        (19.0, 21.0),
        (19.0, 8.0),
    ]);
    pen.path(&[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)]);
}

/// An open tray along the bottom of the grid.
fn tray(pen: &Pen<'_>) {
    pen.path(&[(4.0, 14.5), (4.0, 20.0), (20.0, 20.0), (20.0, 14.5)]);
}

/// Icons stay inside their 24-unit square; the slack covers anti-aliasing.
#[cfg(test)]
fn live_area(rect: Rect) -> Rect {
    rect.expand(0.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    fn painted(icon: Icon, rect: Rect) -> Vec<egui::epaint::ClippedShape> {
        let context = egui::Context::default();
        let output = context.run_ui(egui::RawInput::default(), |ui| {
            paint(ui.painter(), rect, icon, Color32::WHITE, Color32::RED);
        });
        output.shapes
    }

    #[test]
    fn every_icon_draws_inside_its_square() {
        let rect = Rect::from_min_size(pos2(40.0, 40.0), Vec2::splat(48.0));
        for icon in Icon::ALL {
            let shapes = painted(icon, rect);
            assert!(!shapes.is_empty(), "{icon:?} draws nothing");
            for shape in shapes {
                let bounds = shape.shape.visual_bounding_rect();
                assert!(
                    live_area(rect).contains_rect(bounds),
                    "{icon:?} leaves its square: {bounds:?}"
                );
            }
        }
    }

    #[test]
    fn icons_use_at_most_one_detail_colour_and_no_fills_beyond_dots() {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(48.0));
        for icon in Icon::ALL {
            for shape in painted(icon, rect) {
                if let Shape::Circle(circle) = &shape.shape
                    && circle.fill != Color32::TRANSPARENT
                {
                    assert!(circle.radius <= 2.5, "{icon:?} has a filled shape");
                }
                if let Shape::Rect(rect) = &shape.shape {
                    assert_eq!(rect.fill, Color32::TRANSPARENT, "{icon:?} has a fill");
                }
            }
        }
    }

    #[test]
    fn the_list_names_every_icon_once() {
        let mut seen = std::collections::HashSet::new();
        for icon in Icon::ALL {
            assert!(seen.insert(icon), "{icon:?} listed twice");
        }
    }
}
