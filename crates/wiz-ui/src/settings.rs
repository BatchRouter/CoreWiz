//! Settings layout shared by the Wiz desktop apps.
//!
//! Settings are grouped into pages. A sidebar lists the pages under a search
//! box, and the selected page fills the space beside it. Each page groups
//! related controls in cards. Apps keep their own pages, wording and logic.

use egui::{
    Align, CornerRadius, Event, Frame, Key, KeyboardShortcut, Layout, Margin, ModifierNames,
    Modifiers, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui, WidgetInfo,
    WidgetType, vec2,
};

use crate::{CONTROL_HEIGHT, control::Touch, motion::Speed};

/// Width of the page sidebar, unless the name of a page needs more.
pub const SIDEBAR_WIDTH: f32 = 196.0;
const CARD_RADIUS: u8 = 9;
/// Between the edge of the sidebar and what is in it.
const SIDEBAR_MARGIN: i8 = 8;
/// Between the name of a page and the right end of its row.
const NAME_END: f32 = 6.0;
/// The name above a group of pages.
const GROUP_HEIGHT: f32 = 20.0;
/// How far from its place a new page starts.
const FAR: f32 = 32.0;
const GROUP_TEXT: f32 = 11.5;

/// One page of settings.
#[derive(Clone, Copy, Debug)]
pub struct SettingsPage<'a> {
    /// Stable identifier, used to remember the selection.
    pub id: &'a str,
    pub title: &'a str,
    /// Other words that find this page in the sidebar search, such as the
    /// names of the settings it contains.
    pub keywords: &'a [&'a str],
}

impl SettingsPage<'_> {
    /// Whether every word of `query` appears in the title or a keyword,
    /// ignoring case.
    pub fn matches(&self, query: &str) -> bool {
        if query.trim().is_empty() {
            return true;
        }
        let query = query.to_lowercase();
        let title = self.title.to_lowercase();
        let keywords: Vec<String> = self
            .keywords
            .iter()
            .map(|word| word.to_lowercase())
            .collect();
        query.split_whitespace().all(|word| {
            title.contains(word) || keywords.iter().any(|keyword| keyword.contains(word))
        })
    }
}

/// Selection and search text of a settings view. Keep it for as long as the
/// settings stay open.
#[derive(Clone, Debug, Default)]
pub struct SettingsState {
    selected: Option<String>,
    query: String,
}

impl SettingsState {
    /// Open the settings on a given page.
    pub fn on_page(id: &str) -> Self {
        Self {
            selected: Some(id.to_owned()),
            query: String::new(),
        }
    }

    pub fn select(&mut self, id: &str) {
        self.selected = Some(id.to_owned());
    }

    /// The selected page, or the first page when none is selected yet.
    pub fn selected<'p>(&self, pages: &'p [SettingsPage<'p>]) -> Option<&'p SettingsPage<'p>> {
        self.selected
            .as_deref()
            .and_then(|id| pages.iter().find(|page| page.id == id))
            .or_else(|| pages.first())
    }

    pub fn query(&self) -> &str {
        &self.query
    }
}

/// Draw the sidebar and the selected page. `page` receives the selected
/// page's ID and draws its contents below the page title. Returns what
/// `page` returned, or `None` when no page matches the search.
pub fn settings_view<R>(
    ui: &mut Ui,
    state: &mut SettingsState,
    pages: &[SettingsPage<'_>],
    page: impl FnOnce(&mut Ui, &str) -> R,
) -> Option<R> {
    grouped_settings_view(ui, state, &[("", pages)], page)
}

/// Like [`settings_view`], with a heading above each group of pages in the
/// sidebar. A group without a title has no heading.
pub fn grouped_settings_view<R>(
    ui: &mut Ui,
    state: &mut SettingsState,
    groups: &[(&str, &[SettingsPage<'_>])],
    page: impl FnOnce(&mut Ui, &str) -> R,
) -> Option<R> {
    let pages: Vec<_> = groups
        .iter()
        .flat_map(|(_, pages)| *pages)
        .copied()
        .collect();
    let pages = pages.as_slice();
    let palette = crate::palette(ui.ctx());
    let width = sidebar_width(ui, groups);
    let height = ui.available_height();
    let mut result = None;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(vec2(width, height), Layout::top_down(Align::Min), |ui| {
            sidebar(ui, state, groups, pages)
        });
        ui.add_space(6.0);
        let rest = vec2(ui.available_width(), height);
        ui.allocate_ui_with_layout(rest, Layout::top_down(Align::Min), |ui| {
            let visible: Vec<_> = pages.iter().filter(|p| p.matches(&state.query)).collect();
            let Some(current) = state
                .selected(pages)
                .filter(|current| visible.iter().any(|page| page.id == current.id))
            else {
                ui.label(RichText::new("No settings match your search.").color(palette.muted));
                return;
            };
            let place = pages.iter().position(|page| page.id == current.id);
            let side = side(ui, place.unwrap_or_default());
            let entered = crate::motion::enter(ui.ctx(), "wiz_settings_page", current.id);
            crate::motion::show(ui, entered, vec2(side * FAR, 0.0), |ui| {
                ui.label(RichText::new(current.title).size(19.0).strong());
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .id_salt(("wiz_settings_page", current.id))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        result = Some(page(ui, current.id));
                    });
            });
        });
    });
    result
}

/// Where the page comes from: 1 is the right, for a page further down the list
/// than the one before it, and -1 is the left.
fn side(ui: &Ui, place: usize) -> f32 {
    let id = ui.id().with("wiz_settings_side");
    ui.data_mut(|data| {
        let last = data.get_temp_mut_or_insert_with(id, || (place, 0.0));
        if last.0 != place {
            *last = (place, if place > last.0 { 1.0 } else { -1.0 });
        }
        last.1
    })
}

/// Wide enough for the longest name, also with larger text, as long as the
/// page keeps two thirds.
fn sidebar_width(ui: &Ui, groups: &[(&str, &[SettingsPage<'_>])]) -> f32 {
    let room = ui.available_width();
    let usual = (room * 0.30).clamp(148.0, SIDEBAR_WIDTH);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut widest = 0.0_f32;
    for (group, pages) in groups {
        for page in *pages {
            let name = page.title.to_owned();
            let name = ui
                .painter()
                .layout_no_wrap(name, font.clone(), egui::Color32::PLACEHOLDER);
            widest = widest.max(inset(!group.is_empty()) + name.size().x);
        }
    }
    // The frame has a line of one point on both sides.
    let around = 2.0 * (f32::from(SIDEBAR_MARGIN) + 1.0) + NAME_END;
    let needed = (widest + around).ceil() + 1.0;
    needed.min((room / 3.0).floor()).max(usual)
}

/// Where the name of a page starts. Those under the name of a group are set in
/// a little.
fn inset(grouped: bool) -> f32 {
    if grouped { 18.0 } else { 12.0 }
}

fn sidebar(
    ui: &mut Ui,
    state: &mut SettingsState,
    groups: &[(&str, &[SettingsPage<'_>])],
    pages: &[SettingsPage<'_>],
) {
    let palette = crate::palette(ui.ctx());
    Frame::new()
        .fill(palette.bg)
        .stroke(Stroke::new(1.0_f32, palette.line))
        .corner_radius(CornerRadius::same(CARD_RADIUS))
        .inner_margin(Margin::same(SIDEBAR_MARGIN))
        .show(ui, |ui| {
            ui.set_min_size(vec2(ui.available_width(), ui.available_height()));
            let id = ui.make_persistent_id("wiz_settings_search");
            if ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::F)) {
                ui.memory_mut(|mem| mem.request_focus(id));
            }
            let search = crate::text_edit(ui, &mut state.query)
                .id(id)
                .hint_text("Search settings")
                .desired_width(f32::INFINITY)
                .show(ui)
                .response;
            search
                .widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, true, "Search settings"));
            if !state.query.is_empty() && ui.link("Clear search").clicked() {
                state.query.clear();
                search.request_focus();
            }
            ui.add_space(4.0);
            let visible: Vec<&SettingsPage<'_>> = pages
                .iter()
                .filter(|page| page.matches(&state.query))
                .collect();
            // A page with this name comes before pages that only mention it.
            let query = state.query.trim().to_lowercase();
            if search.changed()
                && !query.is_empty()
                && let Some(named) = visible
                    .iter()
                    .find(|page| page.title.to_lowercase().starts_with(&query))
            {
                state.select(named.id);
            }
            // While searching, follow the results so the page beside the
            // sidebar always shows a match.
            if !visible.is_empty()
                && !visible
                    .iter()
                    .any(|page| Some(page.id) == state.selected(pages).map(|p| p.id))
            {
                state.select(visible[0].id);
            }
            let position = visible
                .iter()
                .position(|page| Some(page.id) == state.selected(pages).map(|p| p.id));
            if search.has_focus() || ui.memory(|memory| memory.focused().is_none()) {
                let (up, down) = ui.input_mut(|input| {
                    (
                        input.consume_key(Modifiers::NONE, Key::ArrowUp),
                        input.consume_key(Modifiers::NONE, Key::ArrowDown),
                    )
                });
                if let Some(position) = position {
                    let next = if up {
                        position.saturating_sub(1)
                    } else if down {
                        (position + 1).min(visible.len() - 1)
                    } else {
                        position
                    };
                    state.select(visible[next].id);
                }
            }
            if visible.is_empty() {
                ui.label(
                    RichText::new("No matching pages")
                        .small()
                        .color(palette.muted),
                );
            }
            egui::ScrollArea::vertical()
                .id_salt("wiz_settings_navigation")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let corner = ui.max_rect().min.to_vec2();
                    // Its place is only known below, and it is under the names.
                    let mark = ui.painter().add(Shape::Noop);
                    let mut chosen = None;
                    // A click counts from the next frame on. Otherwise a page
                    // further up would leave this one without a mark.
                    let now = state.selected(pages).map(|page| page.id);
                    // The page that was brought into view last. Something else
                    // may have opened another one since.
                    let seen = ui.id().with("wiz_settings_seen");
                    let before = ui.data(|data| data.get_temp::<egui::Id>(seen));
                    for (title, group) in groups {
                        let mut shown = group
                            .iter()
                            .filter(|page| visible.iter().any(|other| other.id == page.id))
                            .peekable();
                        if shown.peek().is_some() && !title.is_empty() {
                            group_title(ui, title);
                        }
                        for page in shown {
                            let selected = now == Some(page.id);
                            let item = nav_item(ui, page.title, selected, !title.is_empty());
                            if selected {
                                chosen = Some(item.rect);
                                let this = egui::Id::new(page.id);
                                if before != Some(this) || search.changed() {
                                    item.scroll_to_me(None);
                                    ui.data_mut(|data| data.insert_temp(seen, this));
                                }
                            }
                            if item.gained_focus() {
                                item.scroll_to_me(None);
                            }
                            if item.clicked() {
                                state.select(page.id);
                            }
                        }
                    }
                    if let Some(place) = chosen {
                        // Counted from the corner, so that it does not lag
                        // behind when the list scrolls.
                        let place = place.translate(-corner);
                        let id = ui.id().with("wiz_settings_mark");
                        let place = crate::motion::rect(ui.ctx(), id, place, Speed::Panel);
                        ui.painter()
                            .set(mark, nav_mark(place.translate(corner), &palette));
                    }
                });
        });
}

fn nav_mark(rect: Rect, palette: &crate::Palette) -> Shape {
    let bar = Rect::from_min_size(rect.min + vec2(0.0, 7.0), vec2(3.0, rect.height() - 14.0));
    Shape::Vec(vec![
        Shape::rect_filled(rect, 7, palette.active),
        Shape::rect_filled(bar, 2, palette.accent),
    ])
}

/// The name of a group of pages. It must not look like a page: it stands
/// further out than the pages below it, is small and bold, and a line runs
/// from it to the edge.
fn group_title(ui: &mut Ui, title: &str) {
    let palette = crate::palette(ui.ctx());
    let above = if ui.cursor().top() > ui.max_rect().top() + 1.0 {
        14.0
    } else {
        4.0
    };
    ui.add_space(above);
    let size = vec2(ui.available_width(), GROUP_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, title));
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    let job = egui::text::LayoutJob {
        wrap: egui::text::TextWrapping::truncate_at_width(rect.width() - 24.0),
        ..egui::text::LayoutJob::simple_singleline(
            title.to_owned(),
            crate::fonts::font(ui.ctx(), GROUP_TEXT, crate::fonts::HEADING),
            palette.muted,
        )
    };
    let galley = painter.layout_job(job);
    let at = rect.left_center() + vec2(4.0, -galley.size().y / 2.0);
    let end = at.x + galley.size().x;
    painter.galley(at, galley, palette.muted);
    let line = Stroke::new(1.0_f32, palette.line);
    painter.hline(end + 8.0..=rect.right() - 2.0, rect.center().y, line);
}

fn nav_item(ui: &mut Ui, title: &str, selected: bool, grouped: bool) -> Response {
    let inset = inset(grouped);
    let palette = crate::palette(ui.ctx());
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), CONTROL_HEIGHT), Sense::click());
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, title));
    let touch = Touch::of(ui, &response, response.hovered());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if !selected {
            // On the chosen page it would cover the mark.
            painter.rect_filled(rect, 7, palette.surface.gamma_multiply(touch.near));
        }
        if response.has_focus() {
            painter.rect_stroke(
                rect,
                7,
                Stroke::new(1.0_f32, palette.accent),
                StrokeKind::Inside,
            );
        }
        // Pages can be chosen, so they are easier to see than the names above.
        let color = palette.text;
        let font = egui::TextStyle::Body.resolve(ui.style());
        let job = egui::text::LayoutJob {
            wrap: egui::text::TextWrapping::truncate_at_width(rect.width() - inset - NAME_END),
            ..egui::text::LayoutJob::simple_singleline(title.to_owned(), font, color)
        };
        let galley = painter.layout_job(job);
        let pos = rect.left_center() + vec2(inset, -galley.size().y / 2.0);
        painter.galley(pos, galley, color);
    }
    response.on_hover_text(title)
}

/// A bordered group of related settings with a title and an optional
/// description.
pub fn settings_card<R>(
    ui: &mut Ui,
    title: &str,
    description: Option<&str>,
    contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let palette = crate::palette(ui.ctx());
    let inner = Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0_f32, palette.line))
        .corner_radius(CornerRadius::same(CARD_RADIUS))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).strong());
            if let Some(description) = description {
                ui.label(RichText::new(description).small().color(palette.muted));
            }
            ui.add_space(4.0);
            contents(ui)
        })
        .inner;
    ui.add_space(4.0);
    inner
}

/// State of a [`shortcut_recorder`].
#[derive(Clone, Copy, Debug, Default)]
pub struct ShortcutRecorder {
    recording: bool,
}

impl ShortcutRecorder {
    pub fn is_recording(&self) -> bool {
        self.recording
    }

    /// Stop recording without a result, for example when settings close.
    pub fn cancel(&mut self) {
        self.recording = false;
    }
}

/// What happened in a [`shortcut_recorder`] this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recording {
    /// The user clicked the field and it now waits for keys.
    Started,
    /// A key was pressed together with Ctrl, Alt or Command.
    Recorded(KeyboardShortcut),
    /// Escape, a click elsewhere or [`ShortcutRecorder::cancel`].
    Cancelled,
}

/// Format a shortcut the way the recorder shows it, such as `Ctrl+Shift+K`.
pub fn format_shortcut(shortcut: &KeyboardShortcut) -> String {
    shortcut.format(&ModifierNames::NAMES, cfg!(target_os = "macos"))
}

/// A field that shows `current` and records a new key combination: click it,
/// press the keys, and it returns [`Recording::Recorded`]. Escape cancels.
/// A combination needs Ctrl, Alt or Command; the app decides which keys it
/// supports. Apps with a global shortcut should suspend it while recording,
/// or the system delivers that combination to the shortcut instead.
pub fn shortcut_recorder(
    ui: &mut Ui,
    recorder: &mut ShortcutRecorder,
    current: &str,
    enabled: bool,
) -> Option<Recording> {
    let palette = crate::palette(ui.ctx());
    let size = vec2(190.0_f32.min(ui.available_width()), CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let mut event = None;
    if enabled && response.clicked() && !recorder.recording {
        recorder.recording = true;
        response.request_focus();
        event = Some(Recording::Started);
    }
    let mut held = Modifiers::NONE;
    if recorder.recording {
        if !enabled || (response.lost_focus() && event.is_none()) {
            recorder.recording = false;
            return Some(Recording::Cancelled);
        }
        response.request_focus();
        // Take every key event so no other control reacts while recording.
        let events = ui.input_mut(|input| {
            held = input.modifiers;
            let keys: Vec<(Key, Modifiers)> = input
                .events
                .iter()
                .filter_map(|event| match event {
                    Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } => Some((*key, *modifiers)),
                    // Presses of these come as the commands they stand for.
                    Event::Copy => Some((Key::C, held)),
                    Event::Cut => Some((Key::X, held)),
                    Event::Paste(_) => Some((Key::V, held)),
                    // With nothing to paste, only the release comes.
                    Event::Key {
                        key: Key::V,
                        pressed: false,
                        modifiers,
                        ..
                    } if modifiers.command => Some((Key::V, *modifiers)),
                    _ => None,
                })
                .collect();
            input.events.retain(|event| {
                !matches!(
                    event,
                    Event::Key { .. } | Event::Text(_) | Event::Copy | Event::Cut | Event::Paste(_)
                )
            });
            keys
        });
        for (key, modifiers) in events {
            if key == Key::Escape && modifiers.is_none() {
                recorder.recording = false;
                return Some(Recording::Cancelled);
            }
            if modifiers.ctrl || modifiers.alt || modifiers.mac_cmd || modifiers.command {
                recorder.recording = false;
                response.surrender_focus();
                return Some(Recording::Recorded(KeyboardShortcut::new(modifiers, key)));
            }
        }
        ui.ctx().request_repaint();
    }
    let label = if recorder.recording {
        let names = ModifierNames::NAMES.format(&held, cfg!(target_os = "macos"));
        if names.is_empty() {
            "Press the keys…".to_owned()
        } else {
            format!("{names}+…")
        }
    } else {
        current.to_owned()
    };
    response.widget_info(|| {
        WidgetInfo::labeled(
            WidgetType::Button,
            enabled,
            if recorder.recording {
                "Recording shortcut. Press the keys, or Escape to cancel"
            } else {
                "Shortcut. Click, then press the new keys"
            },
        )
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let stroke = if recorder.recording || response.has_focus() {
            Stroke::new(1.5_f32, palette.accent)
        } else if response.hovered() && enabled {
            Stroke::new(1.0_f32, palette.muted)
        } else {
            Stroke::new(1.0_f32, palette.line)
        };
        painter.rect_filled(rect, 7, palette.bg);
        painter.rect_stroke(rect, 7, stroke, StrokeKind::Inside);
        let color = if !enabled || (recorder.recording && held.is_none()) {
            palette.muted
        } else {
            palette.text
        };
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::TextStyle::Monospace.resolve(ui.style()),
            color,
        );
    }
    if !recorder.recording && enabled {
        response.on_hover_text("Click, then press the new key combination");
    }
    event
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGES: [SettingsPage<'static>; 3] = [
        SettingsPage {
            id: "sources",
            title: "Search sources",
            keywords: &["drives", "folders"],
        },
        SettingsPage {
            id: "storage",
            title: "Index storage",
            keywords: &["move", "compact", "folder"],
        },
        SettingsPage {
            id: "launch",
            title: "Launch and startup",
            keywords: &["shortcut", "sign in"],
        },
    ];

    #[test]
    fn the_list_of_pages_follows_the_keyboard() {
        use crate::control::testing::{SCREEN, context, frame, key};

        let names: Vec<String> = (0..40).map(|number| format!("Page {number}")).collect();
        let pages: Vec<_> = names
            .iter()
            .map(|name| SettingsPage {
                id: name,
                title: name,
                keywords: &[],
            })
            .collect();
        let context = context();
        let mut state = SettingsState::default();
        let mut draw = |events| {
            frame(&context, events, |ui| {
                settings_view(ui, &mut state, &pages, |_, _| {});
            });
        };
        draw(vec![]);
        // The search field and then thirty pages, far below what fits.
        for _ in 0..31 {
            draw(key(egui::Key::Tab));
        }
        // The list glides there.
        for _ in 0..90 {
            draw(vec![]);
        }
        let focused = context.memory(|memory| memory.focused()).unwrap();
        let entry = context.read_response(focused).unwrap();
        assert!(SCREEN.contains_rect(entry.rect), "{:?}", entry.rect);
    }

    #[test]
    fn the_list_of_pages_is_as_wide_as_its_longest_name() {
        use crate::control::testing::{context, frame};

        let width = |title| {
            let page = [SettingsPage {
                id: "one",
                title,
                keywords: &[],
            }];
            let mut width = 0.0;
            frame(&context(), vec![], |ui| {
                ui.set_width(900.0);
                width = sidebar_width(ui, &[("Group", &page)]);
            });
            width
        };
        assert_eq!(width("Short"), SIDEBAR_WIDTH);
        let longer = width("A page with a rather long name");
        assert!(longer > SIDEBAR_WIDTH + 10.0 && longer < 300.0, "{longer}");
        // The page beside it keeps its room.
        assert_eq!(width(&"long ".repeat(40)), 300.0);
    }

    #[test]
    fn pages_match_titles_and_keywords_word_by_word() {
        assert!(PAGES[0].matches(""));
        assert!(PAGES[0].matches("SEARCH"));
        assert!(PAGES[0].matches("drive"));
        assert!(PAGES[1].matches("folder compact"));
        assert!(!PAGES[1].matches("folder shortcut"));
        assert!(PAGES[2].matches("short"));
    }

    #[test]
    fn selection_defaults_to_the_first_page() {
        let mut state = SettingsState::default();
        assert_eq!(state.selected(&PAGES).unwrap().id, "sources");
        state.select("launch");
        assert_eq!(state.selected(&PAGES).unwrap().id, "launch");
        state.select("removed");
        assert_eq!(state.selected(&PAGES).unwrap().id, "sources");
        assert_eq!(
            SettingsState::on_page("storage")
                .selected(&PAGES)
                .unwrap()
                .id,
            "storage"
        );
    }

    /// The top of the mark, which is the only `Shape::Vec` in this color.
    fn mark(shape: &Shape, fill: egui::Color32) -> Option<f32> {
        match shape {
            Shape::Vec(parts) => match parts.first() {
                Some(Shape::Rect(back)) if back.fill == fill => Some(back.rect.top()),
                _ => parts.iter().find_map(|part| mark(part, fill)),
            },
            _ => None,
        }
    }

    #[test]
    fn the_mark_glides_from_page_to_page_and_never_leaves() {
        use crate::control::testing::{button, context};

        let context = context();
        context.all_styles_mut(|style| style.animation_time = crate::motion::LENGTH);
        let fill = crate::palette(&context).active;
        let mut state = SettingsState::on_page("launch");
        let mut first = egui::Pos2::ZERO;
        let mut draw = |time, events| {
            let input = egui::RawInput {
                time: Some(time),
                predicted_dt: 0.0,
                events,
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700.0, 500.0))),
                ..Default::default()
            };
            let output = context.run_ui(input, |ui| {
                settings_view(ui, &mut state, &PAGES, |_, _| ());
            });
            let tops: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|clipped| mark(&clipped.shape, fill))
                .collect();
            assert_eq!(tops.len(), 1, "one mark at {time}");
            tops[0]
        };
        draw(0.0, vec![]);
        let low = draw(0.5, vec![]);
        // The first page is two rows further up.
        first.x = 60.0;
        first.y = low - 2.0 * CONTROL_HEIGHT;
        draw(1.0, vec![Event::PointerMoved(first)]);
        draw(1.1, button(first, true));
        assert_eq!(draw(1.2, button(first, false)), low);
        assert_eq!(draw(1.21, vec![]), low);
        let between = draw(1.24, vec![]);
        assert!(between < low, "{between} from {low}");
        let high = draw(2.0, vec![]);
        assert!(between > high && high < low - CONTROL_HEIGHT, "{high}");
    }

    #[test]
    fn a_page_comes_from_the_side_it_is_on_in_the_list() {
        let context = crate::control::testing::context();
        context.all_styles_mut(|style| style.animation_time = crate::motion::LENGTH);
        let mut at = 0.0;
        let mut left = |id: &str, time: f64| {
            at += time;
            let input = egui::RawInput {
                time: Some(at),
                predicted_dt: 0.0,
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700.0, 500.0))),
                ..Default::default()
            };
            let color = egui::Color32::from_rgb(1, 2, 3);
            let mut state = SettingsState::on_page(id);
            let output = context.run_ui(input, |ui| {
                settings_view(ui, &mut state, &PAGES, |ui, _| {
                    let (rect, _) = ui.allocate_exact_size(vec2(50.0, 50.0), Sense::hover());
                    ui.painter().rect_filled(rect, 0, color);
                });
            });
            let mut boxes = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    Shape::Rect(shape) if shape.fill.r() == 1 || shape.fill.a() < 255 => {
                        (shape.rect.width() == 50.0).then_some(shape.rect.left())
                    }
                    _ => None,
                });
            let found = boxes.next();
            assert!(boxes.next().is_none(), "two pages at once");
            found
        };
        left("storage", 0.0);
        let still = left("storage", 1.0).expect("the page is drawn");
        // A new page starts out see-through, so there is nothing to see yet.
        assert_eq!(left("launch", 1.0), None);
        let coming = left("launch", 0.05).expect("the page is drawn");
        assert!(still < coming && coming < still + FAR, "{coming}");
        assert_eq!(left("launch", 1.0), Some(still));
        left("sources", 1.0);
        let coming = left("sources", 0.05).expect("the page is drawn");
        assert!(still - FAR < coming && coming < still, "{coming}");
        assert_eq!(left("sources", 1.0), Some(still));
    }

    #[test]
    fn a_page_that_is_opened_from_elsewhere_comes_into_view() {
        let ids: Vec<_> = (0..40).map(|at| format!("page {at}")).collect();
        let page = |id| SettingsPage {
            id,
            title: id,
            keywords: &[],
        };
        let pages: Vec<_> = ids.iter().map(|id| page(id)).collect();
        let context = crate::control::testing::context();
        let mut at = 0.0;
        let mut top = |id: &str, frames: usize, time: f64| {
            let mut state = SettingsState::on_page(id);
            let mut found = None;
            for _ in 0..frames {
                at += time;
                let input = egui::RawInput {
                    time: Some(at),
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700.0, 500.0))),
                    ..Default::default()
                };
                let output = context.run_ui(input, |ui| {
                    settings_view(ui, &mut state, &pages, |_, _| ());
                });
                let fill = crate::palette(&context).active;
                found = output
                    .shapes
                    .iter()
                    .find_map(|clipped| mark(&clipped.shape, fill));
            }
            found.expect("the mark is drawn")
        };
        for id in ["page 39", "page 0", "page 20"] {
            let top = top(id, 40, 0.1);
            assert!((40.0..460.0).contains(&top), "{id} at {top}");
        }
        // Without animations it is there at once.
        crate::motion::set(&context, false);
        for id in ["page 39", "page 0"] {
            let top = top(id, 3, 0.01);
            assert!((40.0..460.0).contains(&top), "{id} at {top}");
        }
    }

    #[test]
    fn copy_cut_and_paste_can_be_recorded() {
        let released = Event::Key {
            key: Key::V,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        for (event, key) in [
            (Event::Copy, Key::C),
            (Event::Cut, Key::X),
            (Event::Paste("text".into()), Key::V),
            (released, Key::V),
        ] {
            let context = egui::Context::default();
            let mut recorder = ShortcutRecorder { recording: true };
            let mut frame = |events| {
                let mut result = None;
                let input = egui::RawInput {
                    modifiers: Modifiers::COMMAND,
                    events,
                    ..Default::default()
                };
                let _ = context.run_ui(input, |ui| {
                    result = result.or(shortcut_recorder(ui, &mut recorder, "", true));
                });
                result
            };
            assert_eq!(frame(vec![]), None);
            let expected = KeyboardShortcut::new(Modifiers::COMMAND, key);
            assert_eq!(frame(vec![event]), Some(Recording::Recorded(expected)));
        }
    }

    #[test]
    fn shortcuts_are_formatted_with_full_modifier_names() {
        let shortcut = KeyboardShortcut::new(Modifiers::CTRL | Modifiers::SHIFT, Key::K);
        #[cfg(not(target_os = "macos"))]
        assert_eq!(format_shortcut(&shortcut), "Ctrl+Shift+K");
        #[cfg(target_os = "macos")]
        assert!(format_shortcut(&shortcut).ends_with('K'));
    }

    #[test]
    fn a_filter_selects_a_matching_page_and_hides_unrelated_controls() {
        for product in [
            crate::Product::SearchWiz,
            crate::Product::SpaceWiz,
            crate::Product::ZipWiz,
        ] {
            let context = egui::Context::default();
            crate::configure_product_local(&context, product);
            let mut state = SettingsState::default();
            for (query, expected) in [
                ("compact FOLDER", Some("storage")),
                ("unmatched", None),
                ("", Some("storage")),
                ("shortcut", Some("launch")),
            ] {
                state.query = query.to_owned();
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(520., 320.))),
                    ..Default::default()
                };
                let _ = context.run_ui(input, |ui| {
                    let drawn = settings_view(ui, &mut state, &PAGES, |_, id| id.to_owned());
                    assert_eq!(drawn.as_deref(), expected);
                    assert!(ui.min_rect().width() <= 521.0, "{:?}", ui.min_rect());
                });
            }
        }
    }

    #[test]
    fn find_shortcut_then_arrow_keys_navigate_the_filtered_list() {
        let context = egui::Context::default();
        let mut state = SettingsState::default();
        let key = |key, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let mut frame = |events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut shown = None;
            let _ = context.run_ui(input, |ui| {
                shown = settings_view(ui, &mut state, &PAGES, |_, id| id.to_owned());
            });
            shown
        };
        frame(vec![]);
        frame(vec![key(Key::F, Modifiers::COMMAND)]);
        assert_eq!(
            frame(vec![Event::Text("folder".into())]).as_deref(),
            Some("sources")
        );
        assert_eq!(
            frame(vec![key(Key::ArrowDown, Modifiers::NONE)]).as_deref(),
            Some("storage")
        );
        assert_eq!(
            frame(vec![key(Key::ArrowUp, Modifiers::NONE)]).as_deref(),
            Some("sources")
        );
        assert_eq!(state.query(), "folder");
    }

    #[test]
    fn typing_a_page_name_selects_that_page_before_others_that_mention_it() {
        const APPS: [SettingsPage<'static>; 2] = [
            SettingsPage {
                id: "themes",
                title: "Themes",
                keywords: &["colors of apps"],
            },
            SettingsPage {
                id: "apps",
                title: "Apps",
                keywords: &["default startup"],
            },
        ];
        let context = egui::Context::default();
        let mut state = SettingsState::default();
        let mut frame = |events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut shown = None;
            let _ = context.run_ui(input, |ui| {
                shown = settings_view(ui, &mut state, &APPS, |_, id| id.to_owned());
            });
            shown
        };
        frame(vec![]);
        frame(vec![Event::Key {
            key: Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }]);
        let type_text = |text: &str| vec![Event::Text(text.to_owned())];
        assert_eq!(frame(type_text("colors")).as_deref(), Some("themes"));
        let clear = |_| Event::Key {
            key: Key::Backspace,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        frame((0..6).map(clear).collect());
        assert_eq!(frame(type_text("app")).as_deref(), Some("apps"));
    }

    #[test]
    fn a_settings_view_draws_without_a_window() {
        let context = egui::Context::default();
        let mut state = SettingsState::default();
        let mut drawn = None;
        let _ = context.run_ui(egui::RawInput::default(), |ui| {
            drawn = settings_view(ui, &mut state, &PAGES, |ui, id| {
                settings_card(ui, "Card", Some("Description"), |ui| ui.label(id));
                id.to_owned()
            });
        });
        assert_eq!(drawn.as_deref(), Some("sources"));
    }
}
