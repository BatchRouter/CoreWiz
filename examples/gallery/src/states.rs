//! A control held in one state, so that all states can be seen side by side.
//!
//! Only one thing can be under the pointer of a window. So every sample has a
//! small `egui::Context` of its own with made-up input, and what that one drew
//! is painted into the page.

use eframe::egui::{
    self, Context, Event, Id, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Response, Shape,
    Ui, Vec2, epaint::ClippedShape, pos2, vec2,
};
use wiz_ui::{Look, Product, motion};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Normal,
    Hover,
    Pressed,
    Focused,
    Off,
    Error,
    /// Clicked once, so that what it opens shows.
    Open,
    /// The pointer has rested on it, so that the tooltip shows.
    Resting,
    /// So many milliseconds after something changed.
    Moving {
        millis: u16,
        animated: bool,
    },
}

/// From this time on, a moving sample draws what it changes to.
pub const CHANGE: f64 = 1.0;

impl State {
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Hover => "Pointer",
            Self::Pressed => "Pressed",
            Self::Focused => "Focused",
            Self::Off => "Off",
            Self::Error => "Error",
            Self::Open => "Open",
            Self::Resting => "Resting pointer",
            Self::Moving { .. } => "Moving",
        }
    }
}

/// The control a state is about.
#[derive(Clone, Copy)]
pub struct Target {
    pub at: Pos2,
    pub id: Id,
}

impl From<&Response> for Target {
    fn from(response: &Response) -> Self {
        Self {
            at: response.rect.center(),
            id: response.id,
        }
    }
}

type Draw = Box<dyn FnMut(&mut Ui, State) -> Option<Target>>;

pub struct Sample {
    pub caption: String,
    pub size: Vec2,
    pub state: State,
    pub draw: Draw,
}

/// A sample that was drawn.
pub struct Picture {
    caption: String,
    size: Vec2,
    shapes: Vec<ClippedShape>,
}

const PAD: f32 = 10.0;

pub fn take(
    sample: &mut Sample,
    product: Product,
    palette: Product,
    look: Look,
    scale: f32,
) -> Picture {
    let context = Context::default();
    wiz_ui::configure_product_local(&context, product);
    wiz_ui::theme::apply(&context, product, Some(palette));
    wiz_ui::theme::apply_look(&context, product, look);
    let state = sample.state;
    let animated = matches!(state, State::Moving { animated: true, .. });
    let length = if animated { motion::LENGTH } else { 0.0 };
    context.all_styles_mut(|style| style.animation_time = length);
    let screen = Rect::from_min_size(Pos2::ZERO, sample.size);
    let mut target = None;
    let mut shapes = Vec::new();
    for step in 0..8 {
        let mut events = Vec::new();
        if let Some(Target { at, .. }) = target {
            let button = |pressed| Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            match (state, step) {
                (State::Hover | State::Resting, 3) => events.push(Event::PointerMoved(at)),
                (State::Pressed | State::Open, 3) => {
                    events.extend([Event::PointerMoved(at), button(true)]);
                }
                (State::Open, 4) => events.push(button(false)),
                _ => {}
            }
        }
        // Without its own id there is nothing to ask the focus for.
        if state == State::Focused && step == 3 && target.is_some_and(|it| it.id == Id::NULL) {
            events.push(Event::Key {
                key: Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
        }
        let early = f64::from(step) * 0.02;
        let time = match state {
            // A resting pointer gets the time a tooltip waits for.
            State::Resting if step > 4 => early + 1.0,
            State::Moving { millis, .. } if step == 7 => CHANGE + f64::from(millis) / 1000.0,
            State::Moving { .. } if step == 6 => CHANGE,
            _ => early,
        };
        let mut input = RawInput {
            screen_rect: Some(screen),
            time: Some(time),
            predicted_dt: 0.0,
            events,
            ..RawInput::default()
        };
        input
            .viewports
            .entry(input.viewport_id)
            .or_default()
            .native_pixels_per_point = Some(scale);
        let output = context.run_ui(input, |ui| {
            let inner = screen.shrink(PAD);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
            if state == State::Off {
                child.disable();
            }
            let found = (sample.draw)(&mut child, state);
            target = found.or(target);
            if state == State::Focused
                && step == 1
                && let Some(target) = target
                && target.id != Id::NULL
            {
                ui.memory_mut(|memory| memory.request_focus(target.id));
            }
        });
        shapes = output.shapes;
    }
    Picture {
        caption: sample.caption.clone(),
        size: sample.size,
        shapes,
    }
}

/// Text is laid out again, because every context has its own glyphs.
fn moved(ui: &Ui, shape: &Shape, by: Vec2) -> Shape {
    let mut shape = match shape {
        Shape::Vec(shapes) => {
            return Shape::Vec(shapes.iter().map(|shape| moved(ui, shape, by)).collect());
        }
        Shape::Text(text) => {
            let mut text = text.clone();
            text.galley = ui.painter().layout_job((*text.galley.job).clone());
            Shape::Text(text)
        }
        other => other.clone(),
    };
    shape.translate(by);
    shape
}

pub fn show(ui: &mut Ui, pictures: &[Picture]) {
    let palette = wiz_ui::palette(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        for picture in pictures {
            let size = picture.size + vec2(0.0, 18.0);
            let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            ui.painter().text(
                area.left_top() + vec2(2.0, 0.0),
                egui::Align2::LEFT_TOP,
                &picture.caption,
                egui::FontId::proportional(12.0),
                palette.muted,
            );
            let cell = Rect::from_min_size(pos2(area.left(), area.top() + 18.0), picture.size);
            ui.painter().rect_stroke(
                cell,
                6,
                egui::Stroke::new(1.0_f32, palette.line),
                egui::StrokeKind::Inside,
            );
            for clipped in &picture.shapes {
                let by = cell.min.to_vec2();
                let clip = clipped.clip_rect.translate(by).intersect(cell);
                let shape = moved(ui, &clipped.shape, by);
                ui.painter().with_clip_rect(clip).add(shape);
            }
        }
    });
}
