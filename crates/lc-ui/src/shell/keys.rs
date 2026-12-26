//! Keyboard and mouse (D156): everything on the console also works with a keyboard and a mouse.
//! The programmer keys (D46), the modes and pages, playback, the encoders and faders, and F1 to
//! show all of it. Both windows call [`App::keys`], so the keys work in the window that has them.

use eframe::egui::{self, Key as K, Modifiers, Response, Ui, Vec2};
use lc_engine::{Engine, Key, tr, tx};
use lc_model::Attribute;

use crate::shared::lineup::Act;
use crate::{App, BTab, Dialog, Mode, S2Tab, View};
use lc_widgets::theme::{self, BRAND, DIM, mono};

/// The key map on F1: a group, then a key and what it does. Key names are the same in every
/// language; what they do is translated.
pub(crate) const MAP: [(&str, &[(&str, &str)]); 6] = [
    (
        tx("Show"),
        &[
            ("Ctrl 1 · 2 · 3", tx("Scenery · Build · Live")),
            ("Ctrl O", tx("Show files")),
            ("Ctrl ,", tx("Settings")),
            ("Ctrl S", tx("Save now")),
            ("Ctrl Z", tx("Undo")),
            ("Tab", tx("Screen 1 or 2, with one screen")),
            ("F11", tx("Full screen")),
            ("F1 · ?", tx("These keys")),
        ],
    ),
    (
        tx("Pages"),
        &[
            (
                "F2 – F5",
                tx("Screen 1: 3D stage, line-up, fixtures, outputs"),
            ),
            ("F7 – F10", tx("Screen 2: its pages, left to right")),
            ("Page Up · Down", tx("Fader page")),
        ],
    ),
    (
        tx("Playing"),
        &[
            ("Space", tx("Go: play the picked song")),
            ("N · Shift N", tx("Next song · song before")),
            ("B", tx("Blind")),
            ("/", tx("Tap the beat")),
        ],
    ),
    (
        tx("Programmer"),
        &[
            ("0 – 9 . @ +", tx("Numbers")),
            ("T · F · G", tx("Thru · Full · Group")),
            ("S · U · H", tx("Store · Update · Highlight")),
            ("Enter · Backspace", tx("Enter · one back")),
            ("Esc · Delete", tx("Clear · Delete")),
            ("← →", tx("Fixture before · next fixture")),
        ],
    ),
    (
        tx("Turning"),
        &[
            ("↑ ↓", tx("Dimmer of the selection (Shift: faster)")),
            ("Ctrl ← → · ↑ ↓", tx("Pan · tilt")),
            (
                tx("Wheel"),
                tx("Turns the knob or fader under the mouse; ↑ ↓ too"),
            ),
            (tx("Right-click"), tx("The same as holding")),
        ],
    ),
    (
        tx("3D stage"),
        &[
            ("Q · G", tx("Select · move")),
            ("R · X", tx("Turn · delete")),
            ("Shift A", tx("Add")),
            ("M", tx("Measure: tap two points")),
            ("← → ↑ ↓", tx("Nudge the piece 25 cm (Shift: 5 cm)")),
            (tx("Wheel · right-drag"), tx("Zoom · turn the view")),
        ],
    ),
];

/// Screen 1's tabs on F2 to F5, in the order of the tabs (Power & DMX has no key).
const VIEW_KEYS: [(K, View); 4] = [
    (K::F2, View::Stage),
    (K::F3, View::Lineup),
    (K::F4, View::Fixtures),
    (K::F5, View::Outputs),
];
const PAGE_KEYS: [K; 4] = [K::F7, K::F8, K::F9, K::F10];

/// Set while the mouse is over a knob or fader, so ↑ and ↓ turn that and not the dimmer.
fn over_id() -> egui::Id {
    egui::Id::unique("zc-turn-over")
}

/// Mouse and keyboard on a knob or fader: the wheel turns it, and so do ↑ and ↓ while the
/// mouse is over it. Gives the steps it turned, up is more.
pub(crate) fn turn(ui: &Ui, response: &Response) -> f64 {
    if !response.hovered() {
        return 0.0;
    }
    let acc_id = response.id.with("wheel");
    let (dy, keys) = ui.input_mut(|i| {
        let mut dy = 0.0;
        for ev in &i.events {
            if let egui::Event::MouseWheel { unit, delta, .. } = ev {
                dy += match unit {
                    egui::MouseWheelUnit::Point => delta.y,
                    egui::MouseWheelUnit::Line => delta.y * 40.0,
                    egui::MouseWheelUnit::Page => delta.y * 400.0,
                };
            }
        }
        // The wheel turns this; a scroll area around it stays where it is.
        i.smooth_scroll_delta = Vec2::ZERO;
        let up = i.consume_key(Modifiers::NONE, K::ArrowUp);
        let down = i.consume_key(Modifiers::NONE, K::ArrowDown);
        (dy, f64::from(i8::from(up) - i8::from(down)))
    });
    let ctx = ui.ctx();
    ctx.data_mut(|data| data.insert_temp(over_id(), true));
    // A mouse wheel gives about 40 points a notch, a touchpad a few at a time: one step a notch.
    let acc = ctx.data(|data| data.get_temp::<f32>(acc_id)).unwrap_or(0.0) + dy;
    let steps = (acc / 40.0).trunc();
    ctx.data_mut(|data| data.insert_temp(acc_id, acc - steps * 40.0));
    f64::from(steps) + keys
}

/// Ctrl and an arrow: ← → turn `x`, ↑ ↓ turn `y`.
fn turn_key(key: K, engine: &mut Engine, x: Attribute, y: Attribute, step: f64) {
    match key {
        K::ArrowLeft => engine.encoder(x, -step),
        K::ArrowRight => engine.encoder(x, step),
        K::ArrowUp => engine.encoder(y, step),
        K::ArrowDown => engine.encoder(y, -step),
        _ => {}
    }
}

impl App {
    /// The keys of one frame in the window that has them, when no text field has focus.
    pub(crate) fn keys(&mut self, ctx: &egui::Context, engine: &mut Engine) {
        // Was the mouse over a knob or fader last frame? Then ↑ and ↓ are for it.
        let over = ctx
            .data_mut(|data| data.remove_temp::<bool>(over_id()))
            .unwrap_or(false);
        if ctx.input(|i| i.key_pressed(K::F1)) {
            if self.dialog == Some(Dialog::Keys) {
                self.dialog = None;
            } else if self.dialog.is_none() {
                self.open_dialog(Dialog::Keys);
            }
            return;
        }
        if self.dialog.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            match ev {
                egui::Event::Text(text) => {
                    for letter in text.chars() {
                        self.typed(letter, engine);
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => self.pressed(key, modifiers, over, engine),
                _ => {}
            }
        }
    }

    /// A typed character: the programmer keys (D46), B for blind, ? for the key map.
    fn typed(&mut self, letter: char, engine: &mut Engine) {
        let key_now = match letter {
            '0'..='9' => Some(Key::Digit(
                u8::try_from(letter.to_digit(10).unwrap_or(0)).unwrap_or(0),
            )),
            '@' => Some(Key::At),
            '+' => Some(Key::Plus),
            '.' => Some(Key::Dot),
            't' | 'T' => Some(Key::Thru),
            'f' | 'F' => Some(Key::Full),
            's' | 'S' => Some(Key::Store),
            'u' | 'U' => Some(Key::Update),
            'h' | 'H' => Some(Key::Highlight),
            'b' | 'B' => {
                engine.set_blind(!engine.output.blind);
                None
            }
            '/' => {
                engine.tap_beat();
                None
            }
            '?' => {
                self.open_dialog(Dialog::Keys);
                None
            }
            // G is the Move tool on the stage in Scenery mode.
            'g' if self.mode != Mode::Scenery || self.view != View::Stage => Some(Key::Group),
            _ => None,
        };
        if let Some(key_now) = key_now {
            engine.key(key_now);
        }
    }

    /// A pressed key: shortcuts with Ctrl, the pages on F2 to F10, playback, and turning.
    fn pressed(&mut self, key: K, modifiers: Modifiers, over: bool, engine: &mut Engine) {
        let ctrl = modifiers.command;
        let step = if modifiers.shift { 10.0 } else { 1.0 };
        match key {
            // Ctrl+Shift+number picks a Studio layout (D181).
            K::Num1 | K::Num2 | K::Num3 if ctrl && modifiers.shift && self.studio => {}
            K::Num1 | K::Num2 | K::Num3 if ctrl => {
                let mode = match key {
                    K::Num1 => Mode::Scenery,
                    K::Num2 => Mode::Build,
                    _ => Mode::Live,
                };
                self.set_mode(mode, engine);
            }
            K::O if ctrl => self.open_dialog(Dialog::Files),
            K::Comma if ctrl => self.open_dialog(Dialog::Settings),
            // In Studio a Save is also a signed commit (D175).
            K::S if ctrl => self.save_commit(engine),
            K::Z if ctrl => engine.key(Key::Undo),
            _ if ctrl => turn_key(key, engine, Attribute::Pan, Attribute::Tilt, step),
            K::ArrowLeft | K::ArrowRight | K::ArrowUp | K::ArrowDown
                if self.mode == Mode::Scenery && self.stage.piece.is_some() =>
            {
                self.nudge_piece(key, modifiers.shift, engine);
            }
            // In Scenery the Delete and Backspace keys take away what is selected on the
            // stage; Ctrl+Z brings it back.
            K::Delete | K::Backspace
                if self.mode == Mode::Scenery && self.stage.can_delete(engine) =>
            {
                self.stage.delete_selected(engine);
            }
            K::Space => self.act(engine, Act::Go),
            K::N if modifiers.shift => engine.wing_prev(),
            K::N => self.act(engine, Act::Next),
            K::ArrowUp if !over => engine.encoder(Attribute::Dim, step),
            K::ArrowDown if !over => engine.encoder(Attribute::Dim, -step),
            K::Enter => engine.key(Key::Enter),
            K::Backspace => engine.key(Key::Backspace),
            K::Escape if self.stage.adding.is_none() && !self.stage.add_menu => {
                engine.key(Key::Clear)
            }
            K::Delete => engine.key(Key::Delete),
            K::ArrowLeft => engine.key(Key::Prev),
            K::ArrowRight => engine.key(Key::Next),
            K::PageUp => engine.key(Key::PageUp),
            K::PageDown => engine.key(Key::PageDown),
            _ => {
                if let Some(&(_, view)) = VIEW_KEYS.iter().find(|(view_key, _)| *view_key == key) {
                    if view != View::Fixtures || self.mode == Mode::Scenery {
                        self.view = view;
                    }
                } else if let Some(n) = PAGE_KEYS.iter().position(|page_key| *page_key == key) {
                    self.page(n, engine);
                }
            }
        }
    }

    /// The arrows move the tapped piece (D163): 25 cm, or 5 cm with Shift; ↑ is to the back.
    fn nudge_piece(&mut self, key: K, fine: bool, engine: &mut Engine) {
        let Some(piece) = self
            .stage
            .piece
            .clone()
            .and_then(|id| engine.show.piece(&id).cloned())
        else {
            return;
        };
        let step = if fine { 0.05 } else { 0.25 };
        let (right, back) = match key {
            K::ArrowLeft => (-step, 0.0),
            K::ArrowRight => (step, 0.0),
            K::ArrowUp => (0.0, -step),
            _ => (0.0, step),
        };
        engine.place_piece(&piece.id, piece.x + right, piece.z + back);
    }

    /// Screen 2's page `n` (F7 is the first): Build's four pages while a scene is edited,
    /// Live's three.
    fn page(&mut self, n: usize, engine: &Engine) {
        match self.mode {
            Mode::Build if engine.lineup.editing.is_some() => {
                if let Some(tab) =
                    [BTab::Groups, BTab::Colour, BTab::Position, BTab::Effects].get(n)
                {
                    self.btab = *tab;
                }
            }
            Mode::Live => {
                if let Some(tab) = [S2Tab::Exec, S2Tab::Look, S2Tab::Magic, S2Tab::Effects].get(n) {
                    self.s2tab = *tab;
                }
            }
            _ => {}
        }
    }

    /// The key map (F1): every key and what it does.
    pub(crate) fn keys_ui(&mut self, ui: &mut Ui) {
        self.head(ui, tr("Keyboard and mouse"));
        ui.columns(2, |cols| {
            for (index, (group, rows)) in MAP.iter().enumerate() {
                let ui = &mut cols[usize::from(index >= 3)];
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(tr(group))
                        .font(theme::head(15.0))
                        .color(BRAND),
                );
                for (key, what) in *rows {
                    ui.horizontal_top(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(150.0, 18.0),
                            egui::Layout::left_to_right(egui::Align::Min),
                            |ui| {
                                ui.set_width(150.0);
                                ui.label(mono(tr(key), 13.0));
                            },
                        );
                        ui.add(egui::Label::new(egui::RichText::new(tr(what)).color(DIM)).wrap());
                    });
                }
            }
        });
    }
}

#[cfg(test)]
#[path = "../../tests/shell/keys.rs"]
mod tests;
