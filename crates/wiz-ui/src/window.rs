//! The window frame Wiz apps draw themselves, so it looks the same on Windows,
//! Linux and macOS and follows the Wiz theme.
//!
//! Build the window with [`frameless`] and call [`crate::Header::window`] on
//! the app's header. The header then moves the window, holds its buttons and
//! lets people resize it from every edge.

use egui::{
    Area, Color32, Context, CornerRadius, CursorIcon, Id, Order, Painter, PointerButton, Rect,
    ResizeDirection, Sense, Stroke, StrokeKind, Ui, Vec2, ViewportBuilder, ViewportCommand,
    WidgetInfo, WidgetType, pos2, vec2,
};

use crate::Palette;
use crate::motion::{self, Speed};

/// Width of the three window buttons together.
pub const CONTROLS_WIDTH: f32 = 3.0 * BUTTON.x + 2.0 * GAP;

const BUTTON: Vec2 = vec2(38.0, 32.0);
const GAP: f32 = 2.0;
/// How far from the edge a window can be resized, and from its corners.
const EDGE: f32 = 5.0;
const CORNER: f32 = 12.0;
const CLOSE: Color32 = Color32::from_rgb(200, 48, 44);
/// How strong the mark, name and buttons are while another window is in use.
pub(crate) const QUIET: f32 = 0.65;

/// Whether this is the window that gets what is typed.
pub(crate) fn in_use(ctx: &Context) -> bool {
    ctx.input(|input| input.focused)
}

/// The color of the line around a window. The one in use has a trace of the
/// accent, so that it is easy to tell from the others.
pub fn outline(palette: &Palette, in_use: bool) -> Color32 {
    if in_use {
        palette.line.lerp_to_gamma(palette.accent, 0.5)
    } else {
        palette.line
    }
}

/// Leaves the system's title bar out. The app's header takes its place.
pub fn frameless(builder: ViewportBuilder) -> ViewportBuilder {
    builder.with_decorations(false)
}

fn maximized(ui: &Ui) -> bool {
    ui.input(|input| input.viewport().maximized.unwrap_or(false))
}

/// Counts the moves and resizes handed to the system.
fn turn(ui: &Ui) -> u32 {
    ui.data(|data| data.get_temp(Id::new("wiz-window-turn")))
        .unwrap_or_default()
}

/// Lets the system move or resize the window. It keeps the mouse until the
/// button is released, and some systems never report that release to the app.
/// Without a fresh start here, the next click would be lost.
fn hand_over(ui: &Ui, command: ViewportCommand) {
    let next = turn(ui).wrapping_add(1);
    ui.data_mut(|data| data.insert_temp(Id::new("wiz-window-turn"), next));
    ui.ctx().stop_dragging();
    ui.send_viewport_cmd(command);
}

/// Moves the window by dragging `bar` and maximizes it on a double click. Call
/// this before adding the bar's widgets, so that they are on top.
pub fn drag_area(ui: &Ui, bar: Rect) {
    // A new id after every move makes egui forget the unfinished press.
    let id = ui.id().with(("wiz-window-bar", turn(ui)));
    let response = ui.interact(bar, id, Sense::CLICK | Sense::DRAG);
    if response.double_clicked() {
        ui.send_viewport_cmd(ViewportCommand::Maximized(!maximized(ui)));
    } else if response.drag_started_by(PointerButton::Primary) {
        hand_over(ui, ViewportCommand::StartDrag);
    }
}

#[derive(Clone, Copy)]
enum Control {
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// The minimize, maximize and close buttons at the right end of `bar`.
pub fn controls(ui: &Ui, bar: Rect) {
    let palette = crate::palette(ui.ctx());
    let maximized = maximized(ui);
    let middle = if maximized {
        (Control::Restore, "Restore")
    } else {
        (Control::Maximize, "Maximize")
    };
    let buttons = [
        (Control::Minimize, "Minimize"),
        middle,
        (Control::Close, "Close"),
    ];
    let left = bar.right() - CONTROLS_WIDTH;
    for (index, (control, label)) in buttons.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            pos2(
                left + index as f32 * (BUTTON.x + GAP),
                bar.center().y - BUTTON.y / 2.0,
            ),
            BUTTON,
        );
        let id = ui.id().with(("wiz-window-button", index));
        let response = ui.interact(rect, id, Sense::click());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
        let near = response.hovered() || response.has_focus();
        let near = motion::shown(ui.ctx(), id.with("near"), near, Speed::Small);
        paint(ui.painter(), response.rect, near, control, &palette);
        if response.on_hover_text(label).clicked() {
            ui.send_viewport_cmd(match control {
                Control::Minimize => ViewportCommand::Minimized(true),
                Control::Maximize => ViewportCommand::Maximized(true),
                Control::Restore => ViewportCommand::Maximized(false),
                Control::Close => ViewportCommand::Close,
            });
        }
    }
}

/// `near` runs from 0 to 1 while the pointer comes and goes.
fn paint(painter: &Painter, rect: Rect, near: f32, control: Control, palette: &Palette) {
    let mut color = palette.muted;
    if !in_use(painter.ctx()) {
        color = color.gamma_multiply(QUIET);
    }
    let (fill, mark) = if matches!(control, Control::Close) {
        (CLOSE, Color32::WHITE)
    } else {
        (palette.hover, palette.text)
    };
    painter.rect_filled(rect, 6.0, fill.gamma_multiply(near));
    let color = color.lerp_to_gamma(mark, near);
    let pen = Stroke::new(1.2_f32, color);
    let icon = Rect::from_center_size(rect.center(), Vec2::splat(10.0));
    match control {
        Control::Minimize => {
            painter.hline(icon.x_range(), icon.center().y, pen);
        }
        Control::Maximize => {
            painter.rect_stroke(icon, 1.5, pen, StrokeKind::Middle);
        }
        Control::Restore => {
            let front = Rect::from_min_max(icon.min + vec2(0.0, 2.5), icon.max - vec2(2.5, 0.0));
            painter.rect_stroke(front, 1.5, pen, StrokeKind::Middle);
            let corner = icon.right_top();
            painter.line(
                vec![
                    icon.min + vec2(2.5, 0.0),
                    corner,
                    pos2(corner.x, icon.bottom() - 2.5),
                ],
                pen,
            );
        }
        Control::Close => {
            painter.line_segment([icon.left_top(), icon.right_bottom()], pen);
            painter.line_segment([icon.right_top(), icon.left_bottom()], pen);
        }
    }
}

/// Resizes the window from its edges and corners and draws a thin outline.
pub fn edges(ui: &Ui) {
    let (window, fixed) = ui.input(|input| {
        let viewport = input.viewport();
        let filled = viewport.maximized == Some(true) || viewport.fullscreen == Some(true);
        (input.viewport_rect(), filled)
    });
    if fixed {
        return;
    }
    let palette = crate::palette(ui.ctx());
    ui.ctx()
        .layer_painter(egui::LayerId::new(
            Order::Foreground,
            Id::new("wiz-window-outline"),
        ))
        .rect_stroke(
            window,
            CornerRadius::ZERO,
            Stroke::new(1.0_f32, outline(&palette, in_use(ui.ctx()))),
            StrokeKind::Inside,
        );
    for (index, (rect, direction, cursor)) in zones(window).into_iter().enumerate() {
        Area::new(Id::new(("wiz-window-edge", index)))
            .order(Order::Foreground)
            .fixed_pos(rect.min)
            // Without this, the area is 600 by 400 points in the first frame.
            .default_size(rect.size())
            .constrain(false)
            .show(ui.ctx(), |ui| {
                // A drag-only area reports the press at once.
                // Not `Sense::drag()`, which would make it a Tab stop that
                // nobody can see.
                let (_, response) = ui.allocate_exact_size(rect.size(), Sense::DRAG);
                let response = response.on_hover_and_drag_cursor(cursor);
                if response.drag_started_by(PointerButton::Primary) {
                    hand_over(ui, ViewportCommand::BeginResize(direction));
                }
            });
    }
}

/// The areas never overlap, so it does not matter which one is on top. The top
/// corners are flat to leave room for the header's buttons.
fn zones(window: Rect) -> [(Rect, ResizeDirection, CursorIcon); 8] {
    use CursorIcon as Cursor;
    use ResizeDirection as Way;
    let (x, y) = (window.x_range(), window.y_range());
    let (left, right) = (x.min + CORNER, x.max - CORNER);
    let (top, bottom) = (y.min + EDGE, y.max - CORNER);
    let area = |x0, y0, x1, y1| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
    [
        (
            area(left, y.min, right, top),
            Way::North,
            Cursor::ResizeNorth,
        ),
        (
            area(left, y.max - EDGE, right, y.max),
            Way::South,
            Cursor::ResizeSouth,
        ),
        (
            area(x.min, top, x.min + EDGE, bottom),
            Way::West,
            Cursor::ResizeWest,
        ),
        (
            area(x.max - EDGE, top, x.max, bottom),
            Way::East,
            Cursor::ResizeEast,
        ),
        (
            area(x.min, y.min, left, top),
            Way::NorthWest,
            Cursor::ResizeNorthWest,
        ),
        (
            area(right, y.min, x.max, top),
            Way::NorthEast,
            Cursor::ResizeNorthEast,
        ),
        (
            area(x.min, bottom, left, y.max),
            Way::SouthWest,
            Cursor::ResizeSouthWest,
        ),
        (
            area(right, bottom, x.max, y.max),
            Way::SouthEast,
            Cursor::ResizeSouthEast,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Header, Product};
    use egui::{Event, Modifiers, Pos2, RawInput};

    const SIZE: Vec2 = vec2(800.0, 500.0);

    struct Window {
        context: Context,
        maximized: bool,
        time: f64,
    }

    impl Window {
        fn new() -> Self {
            let context = Context::default();
            crate::configure_product_local(&context, Product::FileWiz);
            let mut window = Self {
                context,
                maximized: false,
                time: 0.0,
            };
            // Areas need a frame before they take input.
            window.frame(vec![]);
            window
        }

        fn frame(&mut self, events: Vec<Event>) -> Vec<ViewportCommand> {
            self.time += 0.05;
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let id = input.viewport_id;
            input.viewports.entry(id).or_default().maximized = Some(self.maximized);
            let output = self.context.run_ui(input, |ui| {
                Header::new(Product::FileWiz)
                    .window()
                    .show_inside(ui, |bar| {
                        bar.leading(|ui| ui.label("Folder"));
                        bar.trailing(|ui| ui.button("Menu"));
                    });
            });
            output
                .viewport_output
                .into_values()
                .flat_map(|viewport| viewport.commands)
                .collect()
        }

        fn press(&mut self, at: Pos2, pressed: bool) -> Vec<ViewportCommand> {
            self.frame(vec![
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ])
        }

        fn click(&mut self, at: Pos2) -> Vec<ViewportCommand> {
            self.frame(vec![Event::PointerMoved(at)]);
            let mut commands = self.press(at, true);
            commands.extend(self.press(at, false));
            commands
        }
    }

    fn button(index: f32) -> Pos2 {
        let left = SIZE.x - crate::header::WINDOW_MARGIN - CONTROLS_WIDTH;
        pos2(
            left + index * (BUTTON.x + GAP) + BUTTON.x / 2.0,
            crate::header::HEIGHT / 2.0,
        )
    }

    #[test]
    fn buttons_control_the_window() {
        let mut window = Window::new();
        assert_eq!(
            window.click(button(0.0)),
            [ViewportCommand::Minimized(true)]
        );
        assert_eq!(
            window.click(button(1.0)),
            [ViewportCommand::Maximized(true)]
        );
        assert_eq!(window.click(button(2.0)), [ViewportCommand::Close]);
        window.maximized = true;
        assert_eq!(
            window.click(button(1.0)),
            [ViewportCommand::Maximized(false)]
        );
    }

    #[test]
    fn the_empty_part_of_the_header_moves_and_maximizes() {
        let mut window = Window::new();
        let empty = pos2(400.0, 26.0);
        window.press(empty, true);
        let moved = window.frame(vec![Event::PointerMoved(empty + vec2(20.0, 4.0))]);
        assert_eq!(moved, [ViewportCommand::StartDrag]);
        window.press(empty, false);

        let mut window = Window::new();
        window.click(empty);
        assert_eq!(window.click(empty), [ViewportCommand::Maximized(true)]);
    }

    #[test]
    fn dragging_the_name_moves_the_window_too() {
        let mut window = Window::new();
        let name = pos2(80.0, 26.0);
        window.press(name, true);
        let moved = window.frame(vec![Event::PointerMoved(name + vec2(20.0, 0.0))]);
        assert_eq!(moved, [ViewportCommand::StartDrag]);
    }

    #[test]
    fn the_next_click_works_when_the_system_keeps_the_release() {
        let edge = pos2(798.0, 250.0);
        let empty = pos2(400.0, 26.0);
        let mut window = Window::new();
        window.press(empty, true);
        let moved = window.frame(vec![Event::PointerMoved(empty + vec2(20.0, 4.0))]);
        assert_eq!(moved, [ViewportCommand::StartDrag]);

        window.frame(vec![Event::PointerMoved(edge)]);
        let east = ViewportCommand::BeginResize(ResizeDirection::East);
        assert_eq!(window.press(edge, true), [east]);
        assert_eq!(
            window.click(button(0.0)),
            [ViewportCommand::Minimized(true)]
        );

        window.press(empty, true);
        window.frame(vec![Event::PointerMoved(empty + vec2(20.0, 4.0))]);
        assert_eq!(window.click(button(2.0)), [ViewportCommand::Close]);
    }

    /// The colors of the name, the line around the window and the minimize button.
    fn colors(focused: bool) -> [Color32; 3] {
        let context = Context::default();
        crate::configure_product_local(&context, Product::ShellWiz);
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            focused,
            ..RawInput::default()
        };
        let output = context.run_ui(input, |ui| {
            Header::new(Product::ShellWiz)
                .window()
                .show_inside(ui, |_| {});
        });
        let shapes = output.shapes.iter().map(|clipped| &clipped.shape);
        let mut found = [Color32::PLACEHOLDER; 3];
        for shape in shapes {
            match shape {
                egui::Shape::Text(text) => found[0] = text.galley.job.sections[0].format.color,
                egui::Shape::Rect(rect) if rect.rect.size() == SIZE && !rect.stroke.is_empty() => {
                    found[1] = rect.stroke.color;
                }
                egui::Shape::LineSegment { points, stroke }
                    if points[0].x > SIZE.x - 140.0 && points[1].x < SIZE.x - 85.0 =>
                {
                    found[2] = stroke.color;
                }
                _ => {}
            }
        }
        found
    }

    #[test]
    fn the_window_in_use_stands_out() {
        let context = Context::default();
        crate::configure_product_local(&context, Product::ShellWiz);
        let palette = crate::palette(&context);
        let quiet = palette.muted.gamma_multiply(QUIET);
        assert_eq!(colors(false), [quiet, palette.line, quiet]);
        let line = outline(&palette, true);
        assert_ne!(line, palette.line);
        assert_eq!(colors(true), [palette.text, line, palette.muted]);
    }

    #[test]
    fn only_what_can_be_seen_takes_the_keyboard() {
        let mut window = Window::new();
        let mut stops = std::collections::HashSet::new();
        for _ in 0..24 {
            window.frame(vec![Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
            stops.extend(window.context.memory(|memory| memory.focused()));
        }
        // Minimize, maximize, close and the button of the app.
        assert_eq!(stops.len(), 4);
    }

    #[test]
    fn edges_resize_unless_the_window_fills_the_screen() {
        let mut window = Window::new();
        for (at, direction) in [
            (pos2(400.0, 1.0), ResizeDirection::North),
            (pos2(798.0, 250.0), ResizeDirection::East),
            (pos2(797.0, 497.0), ResizeDirection::SouthEast),
            (pos2(2.0, 2.0), ResizeDirection::NorthWest),
        ] {
            window.frame(vec![Event::PointerMoved(at)]);
            assert_eq!(
                window.press(at, true),
                [ViewportCommand::BeginResize(direction)]
            );
            window.press(at, false);
        }
        window.maximized = true;
        window.frame(vec![]);
        let corner = pos2(797.0, 497.0);
        window.frame(vec![Event::PointerMoved(corner)]);
        assert!(window.press(corner, true).is_empty());
    }
}
