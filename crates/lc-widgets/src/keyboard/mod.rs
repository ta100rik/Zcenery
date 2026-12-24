//! The on-screen keyboard (D164): the console is a touch screen, so a text or number field
//! that gets the focus opens a keyboard at the bottom of its screen, like Gboard on a phone.
//!
//! It types through the field's own key events, so every field works without changes. A
//! number field (marked with [`NumberField`]) gets a number pad. Above the keys: one hand,
//! key size and hide. A real keyboard hides it until the next field.

mod keys;
mod layout;
mod strip;
#[cfg(test)]
#[path = "../../tests/keyboard.rs"]
mod tests;
mod typing;

use eframe::egui::{
    self, Align2, Event, FontId, Id, Key, LayerId, Order, Rect, Response, Sense, Stroke, Ui, pos2,
    vec2,
};
use lc_engine::tr;
use serde::{Deserialize, Serialize};

use crate::icons::{self, Icon};
use crate::theme;
use keys::HeldKey;
use layout::{KeyAction, KeyCap, Page};
use typing::{Shift, Typist};

/// Where a number field leaves its mark for the keyboard (see [`NumberField`]).
const NUMBER_FIELD: &str = "number field";
/// Holding a key this long offers its extras (digits, accents, signs).
const HOLD_FOR_MORE: f64 = 0.4;
/// Holding backspace repeats it after this long, this often.
const REPEAT_AFTER: f64 = 0.45;
const REPEAT_EVERY: f64 = 0.07;
/// A swipe along the space bar moves the cursor one letter per this many points.
const SWIPE_STEP: f32 = 14.0;
/// A finger that wobbles less than this on the space bar still types a space.
const SWIPE_DEAD_ZONE: f32 = 20.0;
const GAP: f32 = 5.0;
const STRIP_HEIGHT: f32 = 40.0;

/// How the operator likes the keyboard; kept in the settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyboardPreferences {
    #[serde(default)]
    pub dock: Dock,
    #[serde(default)]
    pub size: KeySize,
}

/// The whole width, or narrower against one side for one hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dock {
    #[default]
    Full,
    Right,
    Left,
}

impl Dock {
    const fn next(self) -> Self {
        match self {
            Self::Full => Self::Right,
            Self::Right => Self::Left,
            Self::Left => Self::Full,
        }
    }

    fn width(self, screen: f32) -> f32 {
        if self == Self::Full {
            screen
        } else {
            (screen * 0.62).max(360.0).min(screen)
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeySize {
    Small,
    #[default]
    Normal,
    Large,
}

impl KeySize {
    const fn next(self) -> Self {
        match self {
            Self::Small => Self::Normal,
            Self::Normal => Self::Large,
            Self::Large => Self::Small,
        }
    }

    /// The height of one key, in points.
    const fn height(self) -> f32 {
        match self {
            Self::Small => 40.0,
            Self::Normal => 50.0,
            Self::Large => 62.0,
        }
    }
}

/// Marks a `DragValue` as a number field, so the keyboard opens with the number pad.
pub trait NumberField {
    #[must_use]
    fn number_field(self) -> Self;
}

impl NumberField for Response {
    fn number_field(self) -> Self {
        self.ctx
            .data_mut(|data| data.insert_temp(self.id.with(NUMBER_FIELD), true));
        self
    }
}

/// Keeps room at the bottom of the screen for the keyboard. Called every frame, with no
/// height when the keyboard is away: a panel that comes and goes would change the ids of
/// the widgets after it, and the field being typed in would lose the focus.
fn reserve_room(ui: &mut Ui, height: f32) {
    egui::Panel::bottom("keyboard room")
        .exact_size(height)
        .resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::NONE)
        .show(ui, |ui| ui.allocate_space(ui.available_size()));
}

/// The strip with the tools on top, the keys below it.
fn regions(rect: Rect) -> (Rect, Rect) {
    let inner = rect.shrink(GAP);
    let (strip, keys) = inner.split_top_bottom_at_y(inner.top() + STRIP_HEIGHT);
    (strip, keys.with_min_y(keys.top() + GAP))
}

/// One keyboard per window: it serves the text field that has the focus in that window.
pub struct OnScreenKeyboard {
    preferences: KeyboardPreferences,
    /// The text field it types into.
    target: Option<Id>,
    /// Put away (the hide key, or typing on a real keyboard) until the next field.
    hidden: bool,
    page: Page,
    typist: Typist,
    held: Option<HeldKey>,
    /// Where it stood last frame (taps there must not take the focus from the field).
    area: Option<Rect>,
    /// What the last press came from: on a desktop with a mouse it stays away (D175).
    pointer: Pointer,
}

/// What pressed last: a finger, or a mouse (or touchpad). Before any press it is unknown,
/// and the keyboard opens as on the console.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Pointer {
    #[default]
    Unknown,
    Finger,
    Mouse,
}

impl OnScreenKeyboard {
    #[must_use]
    pub fn new(preferences: KeyboardPreferences) -> Self {
        Self {
            preferences,
            target: None,
            hidden: false,
            page: Page::Letters,
            typist: Typist::default(),
            held: None,
            area: None,
            pointer: Pointer::Unknown,
        }
    }

    #[must_use]
    pub const fn preferences(&self) -> KeyboardPreferences {
        self.preferences
    }

    pub const fn set_preferences(&mut self, preferences: KeyboardPreferences) {
        self.preferences = preferences;
    }

    /// Shows the keyboard when a field has the focus. Call before the screens draw, so the
    /// keys type into this frame and the screens leave room for it. Returns true when the
    /// operator changed the preferences (to save them).
    pub fn show(&mut self, ui: &mut Ui) -> bool {
        let ctx = ui.ctx().clone();
        self.notice_pointer(&ctx);
        self.follow_focus(&ctx);
        self.notice_real_keyboard(&ctx);
        let Some(target) = self.target.filter(|_| !self.hidden) else {
            self.put_away(&ctx);
            reserve_room(ui, 0.0);
            return false;
        };
        let screen = ctx.content_rect();
        let height = self.height();
        let width = self.preferences.dock.width(screen.width());
        let left = match self.preferences.dock {
            Dock::Full | Dock::Left => screen.left(),
            Dock::Right => screen.right() - width,
        };
        let rect = Rect::from_min_size(pos2(left, screen.bottom() - height), vec2(width, height));
        self.area = Some(rect);
        // A tap on the keys keeps the focus in the field; a tap anywhere else ends typing.
        let on_keys = ctx
            .input(|input| input.pointer.latest_pos())
            .is_some_and(|pointer| rect.expand(GAP).contains(pointer));
        ctx.options_mut(|options| {
            options.input_options.surrender_focus_on = if on_keys {
                egui::SurrenderFocusOn::Never
            } else {
                egui::SurrenderFocusOn::Clicks
            };
        });
        reserve_room(ui, height);
        let before = self.preferences;
        let mut events = vec![];
        egui::Area::new(Id::unique("on-screen keyboard"))
            .order(Order::Tooltip)
            .fixed_pos(rect.min)
            .constrain(false)
            .show(&ctx, |ui| {
                ui.set_min_size(rect.size());
                self.draw(ui, rect, &mut events);
            });
        if !events.is_empty() {
            ctx.memory_mut(|memory| memory.request_focus(target));
            ctx.input_mut(|input| input.events.extend(events));
        }
        if self.held.is_some() {
            ctx.request_repaint();
        }
        before != self.preferences
    }

    fn put_away(&mut self, ctx: &egui::Context) {
        if self.area.take().is_some() {
            ctx.options_mut(|options| {
                options.input_options.surrender_focus_on = egui::SurrenderFocusOn::Clicks;
            });
        }
        self.held = None;
    }

    /// A new field got the focus: the keyboard is for it now.
    fn follow_focus(&mut self, ctx: &egui::Context) {
        let focused = ctx
            .memory(egui::Memory::focused)
            .filter(|id| egui::TextEdit::load_state(ctx, *id).is_some());
        if focused == self.target {
            return;
        }
        self.target = focused;
        // Zcenery Studio on a desktop (D175): a field clicked with the mouse gets no
        // keyboard on screen; the real one types.
        self.hidden = self.pointer == Pointer::Mouse;
        self.held = None;
        let Some(id) = focused else {
            return;
        };
        let number = ctx
            .data(|data| data.get_temp::<bool>(id.with(NUMBER_FIELD)))
            .is_some();
        self.page = if number { Page::Numbers } else { Page::Letters };
        let at_start = egui::TextEdit::load_state(ctx, id)
            .and_then(|state| state.cursor.char_range())
            .is_none_or(|range| range.primary.index.0 == 0 && range.secondary.index.0 == 0);
        self.typist.start(at_start && !number);
        if let Some(field) = ctx.read_response(id) {
            field.scroll_to_me(None);
        }
    }

    /// Remembers whether the last press was a finger or a mouse. A touch screen sends touch
    /// events along with its presses; a mouse or touchpad only presses.
    fn notice_pointer(&mut self, ctx: &egui::Context) {
        let (touched, pressed) = ctx.input(|input| {
            input
                .events
                .iter()
                .fold((false, false), |(touched, pressed), event| {
                    (
                        touched || matches!(event, Event::Touch { .. }),
                        pressed || matches!(event, Event::PointerButton { pressed: true, .. }),
                    )
                })
        });
        if touched {
            self.pointer = Pointer::Finger;
        } else if pressed {
            self.pointer = Pointer::Mouse;
        }
    }

    /// Typing on a real keyboard puts the on-screen one away; a tap on the field brings it
    /// back (a finger's tap: a mouse click leaves it away).
    fn notice_real_keyboard(&mut self, ctx: &egui::Context) {
        let Some(target) = self.target else {
            return;
        };
        let typed = ctx.input(|input| {
            input
                .events
                .iter()
                .any(|event| matches!(event, Event::Text(_)))
        });
        if typed {
            self.hidden = true;
        }
        let tapped = ctx.input(|input| {
            input
                .pointer
                .any_pressed()
                .then(|| input.pointer.interact_pos())
                .flatten()
        });
        if self.hidden
            && self.pointer != Pointer::Mouse
            && let Some(pointer) = tapped
            && ctx
                .read_response(target)
                .is_some_and(|field| field.rect.contains(pointer))
        {
            self.hidden = false;
        }
    }

    fn height(&self) -> f32 {
        let key = self.preferences.size.height();
        STRIP_HEIGHT + 4.0 * (key + GAP) + 2.0 * GAP
    }

    fn draw(&mut self, ui: &mut Ui, rect: Rect, events: &mut Vec<Event>) {
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, theme::BG);
        painter.line_segment(
            [rect.left_top(), rect.right_top()],
            Stroke::new(1.0, theme::LINE),
        );
        let (strip, keys) = regions(rect);
        self.tools(ui, strip);
        self.keys(ui, keys, events);
    }
}
