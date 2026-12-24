//! The author key card of the history dialog: make a key, back it up to the USB stick sealed
//! with a PIN, or bring it from there.

use std::path::PathBuf;

use super::*;

impl App {
    pub(super) fn key_card(&mut self, ui: &mut Ui) {
        ui.label(RichText::new(tr("Your author key")).strong());
        if self.sui.history.busy.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(theme::dim(tr("Working on the key…")));
            });
            return;
        }
        match self.author_key() {
            Some(key) => self.my_key(ui, key),
            None => self.no_key_yet(ui),
        }
    }

    /// Whose key it is, and its backup to the USB stick.
    fn my_key(&mut self, ui: &mut Ui, key: AuthorKey) {
        ui.label(format!("{} · {}…", key.name, &key.public()[..16]));
        ui.label(theme::dim(tr(
            "It stays on this computer. A backup on the USB stick, sealed with a PIN, brings it to the console or another computer.",
        )));
        let usb = self.store.dir(Place::Usb);
        let state = &mut self.sui.history;
        pin_twice(ui, state);
        let pin_is_good = state.pin.len() >= keys::PIN_DIGITS && state.pin == state.pin2;
        let back_up = ui.add_enabled(
            pin_is_good && usb.is_some(),
            egui::Button::new(tr("Back up the key to the USB stick")),
        );
        if back_up.clicked()
            && let Some(usb) = usb
        {
            let pin = std::mem::take(&mut state.pin);
            state.pin2.clear();
            state.busy = Some(back_up_key(key, pin, usb));
        }
    }

    /// Make a key with a name, or bring one from the stick when it has a backup.
    fn no_key_yet(&mut self, ui: &mut Ui) {
        let root = self.store.root().to_path_buf();
        let usb_with_a_backup = self
            .store
            .dir(Place::Usb)
            .filter(|usb| usb.join(keys::BACKUP).is_file());
        let state = &mut self.sui.history;
        ui.label(theme::dim(tr(
            "No key on this computer yet. Make one, or bring yours from a USB stick.",
        )));
        ui.horizontal(|ui| {
            ui.label(theme::dim(tr("Your name")));
            ui.add(egui::TextEdit::singleline(&mut state.name).desired_width(200.0));
            if btn(ui, tr("Make my key"), true, BRAND).clicked() {
                match keys::make(&root, &state.name) {
                    Ok(key) => state.done = trf("Key made for {}", &[&key.name]),
                    Err(problem) => state.error = problem,
                }
            }
        });
        let Some(usb) = usb_with_a_backup else {
            return;
        };
        pin_once(ui, state);
        let bring = ui.add_enabled(
            state.pin.len() >= keys::PIN_DIGITS,
            egui::Button::new(tr("Bring my key from the USB stick")),
        );
        if bring.clicked() {
            let pin = std::mem::take(&mut state.pin);
            state.busy = Some(bring_key(root, usb, pin));
        }
    }
}

fn pin_once(ui: &mut Ui, state: &mut HistoryUi) {
    ui.horizontal(|ui| pin_field(ui, &mut state.pin));
}

fn pin_twice(ui: &mut Ui, state: &mut HistoryUi) {
    ui.horizontal(|ui| {
        pin_field(ui, &mut state.pin);
        ui.label(theme::dim(tr("again")));
        password_field(ui, &mut state.pin2);
    });
}

fn pin_field(ui: &mut Ui, pin: &mut String) {
    ui.label(theme::dim(tr("PIN (6 digits or more)")));
    password_field(ui, pin);
}

fn password_field(ui: &mut Ui, text: &mut String) {
    ui.add(
        egui::TextEdit::singleline(text)
            .password(true)
            .desired_width(120.0),
    );
}

/// Seals the key with the PIN and writes it to the stick, off the UI thread: a PIN takes a
/// moment to stretch.
fn back_up_key(key: AuthorKey, pin: String, usb: PathBuf) -> Receiver<Result<String, String>> {
    let (send, answer) = channel();
    std::thread::spawn(move || {
        let done = key.backup(&pin).and_then(|text| {
            std::fs::write(usb.join(keys::BACKUP), text)
                .map_err(|problem| problem.to_string())
                .map(|()| tr("The key's backup is on the stick").to_owned())
        });
        let _ = send.send(done);
    });
    answer
}

/// Opens the backup on the stick with the PIN and keeps the key on this computer.
fn bring_key(root: PathBuf, usb: PathBuf, pin: String) -> Receiver<Result<String, String>> {
    let (send, answer) = channel();
    std::thread::spawn(move || {
        let done = std::fs::read_to_string(usb.join(keys::BACKUP))
            .map_err(|problem| problem.to_string())
            .and_then(|backup| keys::restore(&root, &backup, &pin))
            .map(|key| trf("Key of {} is on this computer", &[&key.name]));
        let _ = send.send(done);
    });
    answer
}
