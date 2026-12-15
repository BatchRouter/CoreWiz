//! Shared title row for Wiz desktop windows.

use egui::{
    Align, Color32, Frame, Layout, PointerButton, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, Vec2, ViewportCommand, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::{Icon, Palette, Product, fonts, icons, mark, palette, palette::blend};

/// Height of the title row in egui points, including the bottom rule.
pub const HEIGHT: f32 = 36.0;

const MARK_SIZE: f32 = 24.0;
const BRAND_INSET: f32 = 12.0;
const CAPTION_WIDTH: f32 = 44.0;
const SETTINGS_WIDTH: f32 = 36.0;

/// Selects which window frame owns caption interaction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TitleBarMode {
    /// Keep the system's separate title bar. Show application controls only.
    #[default]
    System,
    /// Draw Windows caption controls for the native frame adapter.
    NativeWindows,
    /// Leave room at the leading edge for the native macOS traffic lights.
    NativeMac { left_inset: f32 },
    /// Use viewport commands for an undecorated window.
    ClientSide,
}

/// Windows nonclient hit regions, expressed in egui points relative to the
/// viewport's top-left corner. Multiply by the current pixels per point to
/// compare against native client coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TitleBarHitRects {
    pub drag: Option<Rect>,
    pub minimize: Option<Rect>,
    pub maximize: Option<Rect>,
    pub close: Option<Rect>,
}

/// Application action and native frame geometry for the current egui pass.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TitleBarResponse {
    pub settings_clicked: bool,
    pub hit_rects: TitleBarHitRects,
}

/// Product identity, app menus and window actions in a compact top panel.
pub struct WizTitleBar {
    product: Product,
    mode: TitleBarMode,
    settings_button: bool,
    native_minimize_hovered: bool,
    native_maximize_hovered: bool,
    native_close_hovered: bool,
}

impl WizTitleBar {
    pub fn new(product: Product, mode: TitleBarMode) -> Self {
        Self {
            product,
            mode,
            settings_button: false,
            native_minimize_hovered: false,
            native_maximize_hovered: false,
            native_close_hovered: false,
        }
    }

    /// Show a Settings action. Handle its activation in the application.
    pub fn settings_button(mut self, show: bool) -> Self {
        self.settings_button = show;
        self
    }

    /// Use a Windows frame if one was installed. If installation failed,
    /// leave the native caption intact and draw just the application menus.
    #[cfg(windows)]
    pub fn window_frame(mut self, frame: Option<&crate::WindowFrame>) -> Self {
        if let Some(frame) = frame {
            self.mode = TitleBarMode::NativeWindows;
            self.native_minimize_hovered = frame.minimize_hovered();
            self.native_maximize_hovered = frame.maximize_hovered();
            self.native_close_hovered = frame.close_hovered();
        } else {
            self.mode = TitleBarMode::System;
        }
        self
    }

    /// Show this panel before laying out the rest of the window. Place menu
    /// buttons in the supplied left-to-right UI.
    pub fn show(self, root_ui: &mut Ui, menus: impl FnOnce(&mut Ui)) -> TitleBarResponse {
        let palette = palette(root_ui.ctx());
        egui::Panel::top("wiz_title_bar")
            .exact_size(HEIGHT)
            .show_separator_line(false)
            .frame(Frame::new().fill(palette.bg))
            .show_inside(root_ui, |ui| self.contents(ui, palette, menus))
            .inner
    }

    fn contents(
        self,
        ui: &mut Ui,
        palette: Palette,
        menus: impl FnOnce(&mut Ui),
    ) -> TitleBarResponse {
        let rect = ui.max_rect();
        let maximized = ui.input(|input| input.viewport().maximized.unwrap_or(false));
        let maximize = if maximized {
            Control::Restore
        } else {
            Control::Maximize
        };
        let native_mode = self.mode == TitleBarMode::NativeWindows;
        let custom_caption = native_mode || self.mode == TitleBarMode::ClientSide;
        let controls = [
            (Control::Settings, SETTINGS_WIDTH, false),
            (
                Control::Minimize,
                CAPTION_WIDTH,
                native_mode && self.native_minimize_hovered,
            ),
            (
                maximize,
                CAPTION_WIDTH,
                native_mode && self.native_maximize_hovered,
            ),
            (
                Control::Close,
                CAPTION_WIDTH,
                native_mode && self.native_close_hovered,
            ),
        ]
        .into_iter()
        .filter(|(control, _, _)| match control {
            Control::Settings => self.settings_button,
            _ => custom_caption,
        });
        let controls_width: f32 = controls.clone().map(|(_, width, _)| width).sum();
        let control_scale = if controls_width > rect.width() {
            rect.width() / controls_width
        } else {
            1.0
        };
        let controls_left = rect.right() - controls_width * control_scale;
        let left_inset = match self.mode {
            TitleBarMode::NativeMac { left_inset } => left_inset.max(0.0),
            _ => 0.0,
        };
        let leading_left = (rect.left() + left_inset + BRAND_INSET).min(controls_left);
        let leading_rect = rect.with_min_x(leading_left).with_max_x(controls_left);
        let leading_right = self.leading(ui, leading_rect, palette, menus);

        let viewport_offset = -ui.ctx().viewport_rect().min.to_vec2();
        let native = self.mode == TitleBarMode::NativeWindows && ui.is_enabled();
        let popup_open = ui.ctx().any_popup_open();
        let mut result = TitleBarResponse::default();
        let mut x = controls_left;
        for (control, width, native_hovered) in controls {
            let right = (x + width * control_scale).min(rect.right());
            let bounds = rect.with_min_x(x).with_max_x(right);
            x = right;
            let response = control.show(ui, bounds, palette, native_hovered);
            if control == Control::Settings {
                result.settings_clicked = response.clicked();
            } else if response.clicked() {
                ui.ctx().send_viewport_cmd(control.command());
            }

            if native {
                let hit = Some(bounds.translate(viewport_offset));
                match control {
                    Control::Settings => {}
                    Control::Minimize => result.hit_rects.minimize = hit,
                    Control::Maximize | Control::Restore => result.hit_rects.maximize = hit,
                    Control::Close => result.hit_rects.close = hit,
                }
            }
        }

        let drag_left = (leading_right + 4.0).min(controls_left);
        if drag_left < controls_left && !popup_open && ui.is_enabled() {
            let drag = rect.with_min_x(drag_left).with_max_x(controls_left);
            match self.mode {
                TitleBarMode::NativeWindows => {
                    result.hit_rects.drag = Some(drag.translate(viewport_offset));
                }
                TitleBarMode::ClientSide | TitleBarMode::NativeMac { .. } => {
                    let response =
                        ui.interact(drag, ui.id().with("drag"), Sense::CLICK | Sense::DRAG);
                    if response.double_clicked_by(PointerButton::Primary) {
                        ui.ctx()
                            .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                    } else if response.drag_started_by(PointerButton::Primary) {
                        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                }
                TitleBarMode::System => {}
            }
        }

        let pixel = 1.0 / ui.ctx().pixels_per_point();
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - pixel * 0.5,
            Stroke::new(pixel, palette.line),
        );
        result
    }

    fn leading(
        &self,
        ui: &mut Ui,
        rect: Rect,
        palette: Palette,
        menus: impl FnOnce(&mut Ui),
    ) -> f32 {
        let mut leading = ui.new_child(
            UiBuilder::new()
                .id_salt("leading")
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        leading.set_clip_rect(leading.clip_rect().intersect(rect));
        leading.spacing_mut().item_spacing.x = 0.0;
        mark::show(&mut leading, self.product, MARK_SIZE);
        leading.add_space(8.0);
        leading.label(
            fonts::weight(ui.ctx(), self.product.name(), fonts::BRAND)
                .size(14.0)
                .color(palette.text),
        );
        let brand_right = leading.min_rect().right();

        leading.add_space(12.0);
        let (rule, _) = leading.allocate_exact_size(vec2(1.0, 16.0), Sense::hover());
        leading.add_space(8.0);
        leading.spacing_mut().item_spacing.x = 2.0;
        let menu_start = leading.min_rect().right();
        // Keep the title row quiet at rest, leaving filled actions to the toolbar.
        let style = leading.style_mut();
        style.spacing.button_padding = vec2(9.0, 3.0);
        style.spacing.interact_size.y = 26.0;
        style.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        menus(&mut leading);

        let menu_right = leading.min_rect().right();
        if menu_right > menu_start {
            leading.painter().rect_filled(rule, 0, palette.line);
            menu_right
        } else {
            brand_right
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Settings,
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl Control {
    fn label(self) -> &'static str {
        match self {
            Self::Settings => "Settings",
            Self::Minimize => "Minimize",
            Self::Maximize => "Maximize",
            Self::Restore => "Restore",
            Self::Close => "Close",
        }
    }

    fn command(self) -> ViewportCommand {
        match self {
            Self::Settings => unreachable!("Settings is handled by the application"),
            Self::Minimize => ViewportCommand::Minimized(true),
            Self::Maximize => ViewportCommand::Maximized(true),
            Self::Restore => ViewportCommand::Maximized(false),
            Self::Close => ViewportCommand::Close,
        }
    }

    fn show(self, ui: &Ui, rect: Rect, palette: Palette, native_hovered: bool) -> Response {
        let id_label = if self == Self::Restore {
            Self::Maximize.label()
        } else {
            self.label()
        };
        let response = ui.interact(rect, ui.id().with(id_label), Sense::click());
        response
            .widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), self.label()));
        if ui.is_rect_visible(rect) {
            let hovered = ui.is_enabled() && (native_hovered || response.hovered());
            let amount = ui
                .ctx()
                .animate_bool_responsive(response.id.with("hover"), hovered);
            let pressed = response.is_pointer_button_down_on();
            let (hover_fill, pressed_fill, hover_ink) = if self == Self::Close {
                (
                    Color32::from_rgb(196, 43, 28),
                    Color32::from_rgb(164, 38, 26),
                    Color32::WHITE,
                )
            } else {
                (palette.hover, palette.active, palette.text)
            };

            let painter = ui.painter_at(rect);
            if pressed || amount > 0.0 {
                let fill = if pressed {
                    pressed_fill
                } else {
                    blend(palette.bg, hover_fill, amount)
                };
                if self == Self::Settings {
                    painter.rect_filled(rect.shrink(3.0), 6, fill);
                } else {
                    painter.rect_filled(rect, 0, fill);
                }
            }
            if response.has_focus() {
                painter.rect_stroke(
                    rect.shrink(2.0),
                    4,
                    Stroke::new(1.0_f32, palette.accent),
                    StrokeKind::Inside,
                );
            }
            let ink = blend(palette.muted, hover_ink, amount);
            self.paint_icon(&painter, rect, ink);
        }
        response.on_hover_text(self.label())
    }

    fn paint_icon(self, painter: &egui::Painter, rect: Rect, ink: Color32) {
        if self == Self::Settings {
            let icon = Rect::from_center_size(rect.center(), Vec2::splat(16.0));
            icons::paint(painter, icon, Icon::Settings, ink, ink);
            return;
        }

        let scale = painter.ctx().pixels_per_point();
        let stroke_pixels = scale.round().max(1.0);
        let half_pixel_offset = (stroke_pixels % 2.0) * 0.5;
        let snap =
            |value: f32| ((value * scale - half_pixel_offset).round() + half_pixel_offset) / scale;
        let center = rect.center();
        let point = |x, y| pos2(snap(center.x + x), snap(center.y + y));
        let stroke = Stroke::new(stroke_pixels / scale, ink);
        let line = |x1, y1, x2, y2| {
            painter.line_segment([point(x1, y1), point(x2, y2)], stroke);
        };
        let square = |x1, y1, x2, y2| {
            painter.rect_stroke(
                Rect::from_min_max(point(x1, y1), point(x2, y2)),
                0,
                stroke,
                StrokeKind::Middle,
            );
        };

        match self {
            Self::Minimize => {
                line(-5.0, 0.0, 5.0, 0.0);
            }
            Self::Maximize => {
                square(-4.5, -4.5, 4.5, 4.5);
            }
            Self::Restore => {
                square(-5.0, -2.0, 2.0, 5.0);
                painter.line(
                    vec![
                        point(-2.0, -2.0),
                        point(-2.0, -5.0),
                        point(5.0, -5.0),
                        point(5.0, 2.0),
                        point(2.0, 2.0),
                    ],
                    stroke,
                );
            }
            Self::Close => {
                line(-4.5, -4.5, 4.5, 4.5);
                line(-4.5, 4.5, 4.5, -4.5);
            }
            Self::Settings => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, Key, Modifiers, RawInput, ViewportId};

    const WIDTH: f32 = 490.0;

    fn input(events: Vec<Event>) -> RawInput {
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(WIDTH, 600.0))),
            events,
            ..Default::default()
        }
    }

    fn key(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn click(pos: egui::Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn frame(
        ctx: &Context,
        mode: TitleBarMode,
        input: RawInput,
    ) -> (TitleBarResponse, Vec<ViewportCommand>) {
        let mut response = TitleBarResponse::default();
        let mut output = ctx.run_ui(input, |ui| {
            response = WizTitleBar::new(Product::ZipWiz, mode)
                .settings_button(true)
                .show(ui, |_| {});
        });
        (
            response,
            output
                .viewport_output
                .remove(&ViewportId::ROOT)
                .unwrap()
                .commands,
        )
    }

    #[test]
    fn native_hit_rects_reserve_settings_and_menu_space() {
        let ctx = Context::default();
        let mut response = TitleBarResponse::default();
        let mut menu_right = 0.0;
        let mut row_bottom = 0.0;
        let _ = ctx.run_ui(input(Vec::new()), |ui| {
            response = WizTitleBar::new(Product::ZipWiz, TitleBarMode::NativeWindows)
                .settings_button(true)
                .show(ui, |ui| {
                    for label in ["File", "Manage", "Recent"] {
                        menu_right = ui.button(label).rect.right();
                    }
                });
            row_bottom = ui.available_rect_before_wrap().top();
        });

        let TitleBarHitRects {
            drag,
            minimize,
            maximize,
            close,
        } = response.hit_rects;
        let drag = drag.unwrap();
        let minimize = minimize.unwrap();
        let maximize = maximize.unwrap();
        let close = close.unwrap();
        assert_eq!(row_bottom, HEIGHT);
        assert!(drag.left() > menu_right);
        assert_eq!(drag.right(), minimize.left() - SETTINGS_WIDTH);
        for button in [minimize, maximize, close] {
            assert_eq!(button.size(), vec2(CAPTION_WIDTH, HEIGHT));
        }
        assert_eq!(minimize.right(), maximize.left());
        assert_eq!(maximize.right(), close.left());
        assert_eq!(close.right(), WIDTH);
    }

    #[test]
    fn system_and_macos_reserve_native_controls() {
        for mode in [
            TitleBarMode::System,
            TitleBarMode::NativeMac { left_inset: 64.0 },
        ] {
            let ctx = Context::default();
            let mut menu_left = 0.0;
            let mut hit_rects = TitleBarHitRects::default();
            let _ = ctx.run_ui(input(Vec::new()), |ui| {
                hit_rects = WizTitleBar::new(Product::ZipWiz, mode)
                    .show(ui, |ui| {
                        menu_left = ui.button("File").rect.left();
                    })
                    .hit_rects;
            });
            assert_eq!(hit_rects, TitleBarHitRects::default());
            if let TitleBarMode::NativeMac { .. } = mode {
                assert!(menu_left > 64.0 + BRAND_INSET + MARK_SIZE);
            }
        }
    }

    #[test]
    fn tab_and_enter_activate_settings_and_caption_controls() {
        let ctx = Context::default();
        let mode = TitleBarMode::NativeWindows;
        frame(&ctx, mode, input(Vec::new()));
        frame(&ctx, mode, input(vec![key(Key::Tab)]));
        let (response, commands) = frame(&ctx, mode, input(vec![key(Key::Enter)]));
        assert!(response.settings_clicked);
        assert!(commands.is_empty());

        frame(&ctx, mode, input(Vec::new()));
        frame(&ctx, mode, input(vec![key(Key::Tab)]));
        let (_, commands) = frame(&ctx, mode, input(vec![key(Key::Enter)]));
        assert!(commands.contains(&ViewportCommand::Minimized(true)));
    }

    #[test]
    fn client_side_maximize_button_restores_a_maximized_window() {
        let ctx = Context::default();
        let mode = TitleBarMode::ClientSide;
        let pos = pos2(WIDTH - CAPTION_WIDTH * 1.5, HEIGHT * 0.5);
        let mut raw = input(vec![Event::PointerMoved(pos), click(pos, true)]);
        raw.viewports.get_mut(&ViewportId::ROOT).unwrap().maximized = Some(true);
        frame(&ctx, mode, input(Vec::new()));
        frame(&ctx, mode, raw.clone());
        raw.events = vec![click(pos, false)];
        let (_, commands) = frame(&ctx, mode, raw);
        assert!(commands.contains(&ViewportCommand::Maximized(false)));
    }

    #[test]
    fn client_side_free_space_supports_drag_and_double_click() {
        let ctx = Context::default();
        let mode = TitleBarMode::ClientSide;
        let pos = pos2(250.0, HEIGHT * 0.5);
        frame(&ctx, mode, input(Vec::new()));
        frame(
            &ctx,
            mode,
            input(vec![Event::PointerMoved(pos), click(pos, true)]),
        );
        let (_, commands) = frame(
            &ctx,
            mode,
            input(vec![Event::PointerMoved(pos + vec2(20.0, 0.0))]),
        );
        assert!(commands.contains(&ViewportCommand::StartDrag));

        let ctx = Context::default();
        frame(&ctx, mode, input(Vec::new()));
        for index in 0..2 {
            frame(
                &ctx,
                mode,
                input(vec![Event::PointerMoved(pos), click(pos, true)]),
            );
            let (_, commands) = frame(&ctx, mode, input(vec![click(pos, false)]));
            assert_eq!(
                commands.contains(&ViewportCommand::Maximized(true)),
                index == 1
            );
        }
    }
}
