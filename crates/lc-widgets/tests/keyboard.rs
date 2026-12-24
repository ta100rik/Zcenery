use super::*;
use eframe::egui::Pos2;

#[test]
fn the_keyboard_docks_and_sizes_round() {
    let mut preferences = KeyboardPreferences::default();
    assert_eq!(preferences.dock.width(1280.0), 1280.0);
    preferences.dock = preferences.dock.next();
    assert!(preferences.dock.width(1280.0) < 1280.0);
    assert_eq!(preferences.dock.next().next(), Dock::Full);
    assert_eq!(KeySize::Large.next(), KeySize::Small);
    let keyboard = OnScreenKeyboard::new(preferences);
    assert!(keyboard.height() > 4.0 * KeySize::Normal.height());
}

/// A window with one text field and the keyboard, run frame by frame.
struct Window {
    context: egui::Context,
    keyboard: OnScreenKeyboard,
    text: String,
    field: Id,
    time: f64,
}

impl Window {
    fn new() -> Self {
        Self {
            context: egui::Context::default(),
            keyboard: OnScreenKeyboard::new(KeyboardPreferences::default()),
            text: String::new(),
            field: Id::NULL,
            time: 0.0,
        }
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let (keyboard, text, field) = (&mut self.keyboard, &mut self.text, &mut self.field);
        let mut output = self.context.run_ui(input, |ui| {
            keyboard.show(ui);
            egui::CentralPanel::default().show(ui, |ui| {
                // An automatic id, like the app's fields: the keyboard must not change it.
                *field = ui.add(egui::TextEdit::singleline(text)).id;
            });
        });
        output.textures_delta.clear();
    }

    /// Where a key of the page shown stands.
    fn key(&self, action: KeyAction) -> Pos2 {
        let (_, keys) = regions(self.keyboard.area.expect("the keyboard shows"));
        let placed = self.keyboard.place_keys(keys);
        placed
            .iter()
            .find(|placed| placed.key.action == action)
            .expect("the key is on this page")
            .rect
            .center()
    }

    fn tap(&mut self, at: Pos2) {
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(at), button(true)]);
        self.frame(vec![]);
        self.frame(vec![button(false)]);
        self.frame(vec![]);
    }

    /// Holds the finger down at `at`, slides it to `to`, and lifts it.
    fn hold(&mut self, at: Pos2, to: Pos2, frames: usize) {
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(at), button(at, true)]);
        for frame in 1..=frames {
            let along = frame as f32 / frames as f32;
            self.frame(vec![Event::PointerMoved(at.lerp(to, along))]);
        }
        self.frame(vec![button(to, false)]);
        self.frame(vec![]);
    }

    fn open(&mut self) {
        self.frame(vec![]);
        let field = self.field;
        self.context
            .memory_mut(|memory| memory.request_focus(field));
        self.frame(vec![]);
        self.frame(vec![]);
    }

    /// A finger's tap: the touch screen sends a touch with the press.
    fn touch(&mut self, at: Pos2) {
        let touch = |phase| Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase,
            pos: at,
            force: None,
        };
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![
            touch(egui::TouchPhase::Start),
            Event::PointerMoved(at),
            button(true),
        ]);
        self.frame(vec![]);
        self.frame(vec![touch(egui::TouchPhase::End), button(false)]);
        self.frame(vec![]);
    }

    fn type_letters(&mut self, letters: &[&'static str]) {
        for letter in letters {
            let at = self.key(KeyAction::Character(letter));
            self.tap(at);
        }
    }
}

#[test]
fn taps_on_the_keys_type_into_the_field_that_keeps_the_focus() {
    let mut window = Window::new();
    window.frame(vec![]);
    assert!(window.keyboard.area.is_none(), "no field, no keyboard");
    let field = window.field;
    window
        .context
        .memory_mut(|memory| memory.request_focus(field));
    window.frame(vec![]);
    window.frame(vec![]);
    assert!(
        window.keyboard.area.is_some(),
        "a field with the focus opens it"
    );
    window.type_letters(&["h", "i"]);
    assert_eq!(window.text, "Hi", "a capital at the start");
    let space = window.key(KeyAction::Space);
    window.tap(space);
    window.type_letters(&["c", "h", "o", "r"]);
    let backspace = window.key(KeyAction::Backspace);
    window.tap(backspace);
    assert_eq!(window.text, "Hi cho");
    assert!(window.context.memory(|memory| memory.has_focus(field)));
    let enter = window.key(KeyAction::Enter);
    window.tap(enter);
    window.frame(vec![]);
    assert!(window.keyboard.area.is_none(), "enter ends typing");
}

#[test]
fn holding_a_key_gives_its_digit_and_the_space_bar_moves_the_cursor() {
    let mut window = Window::new();
    window.open();
    let key_e = window.key(KeyAction::Character("e"));
    window.hold(key_e, key_e, 12);
    assert_eq!(window.text, "3", "held long: the top-row digit");
    // Held, then slid one cell to the right: the first accent.
    window.hold(key_e, key_e + vec2(80.0, 0.0), 12);
    assert_eq!(window.text, "3é");
    window.type_letters(&["x"]);
    let space = window.key(KeyAction::Space);
    window.hold(
        space,
        space - vec2(SWIPE_DEAD_ZONE + SWIPE_STEP / 2.0, 0.0),
        6,
    );
    window.type_letters(&["a"]);
    assert_eq!(window.text, "3éax", "the cursor went back one letter");
}

#[test]
fn a_number_field_gets_the_number_pad_and_a_real_keyboard_hides_it() {
    let mut window = Window::new();
    window.frame(vec![]);
    let field = window.field;
    window
        .context
        .data_mut(|data| data.insert_temp(field.with(NUMBER_FIELD), true));
    window
        .context
        .memory_mut(|memory| memory.request_focus(field));
    window.frame(vec![]);
    window.frame(vec![]);
    assert_eq!(window.keyboard.page, Page::Numbers);
    window.type_letters(&["4", "2"]);
    assert_eq!(window.text, "42");
    window.frame(vec![Event::Text("7".into())]);
    window.frame(vec![]);
    assert!(
        window.keyboard.area.is_none(),
        "typing on a real keyboard hides it"
    );
    assert_eq!(window.text, "427");
}

#[test]
fn a_mouse_click_on_a_field_opens_no_keyboard_and_a_finger_does_d175() {
    let mut window = Window::new();
    window.frame(vec![]);
    let field = window
        .context
        .read_response(window.field)
        .expect("the field shows");
    let at = field.rect.center();
    window.tap(at);
    assert!(
        window
            .context
            .memory(|memory| memory.has_focus(window.field)),
        "the click gives the field the focus"
    );
    assert!(
        window.keyboard.area.is_none(),
        "Studio on a desktop: the real keyboard types"
    );
    window.frame(vec![Event::Text("ok".into())]);
    assert_eq!(window.text, "ok");
    // Somewhere else, then a finger on the field: the keyboard comes.
    window.tap(at + vec2(0.0, 300.0));
    window.frame(vec![]);
    window.touch(at);
    window.frame(vec![]);
    assert!(window.keyboard.area.is_some(), "a finger gets the keyboard");
}
