//! Show files: save the show under a name, the paperwork as a PDF, the shows on this
//! console and on a USB stick, and the versions saved automatically.

use std::path::Path;

use super::*;

impl App {
    pub(super) fn files(&mut self, ui: &mut Ui, engine: &mut Engine) {
        self.files_heading(ui);
        self.save_row(ui, engine);
        self.paperwork_row(ui, engine);
        // Who made it (D151): a show from the website's library names its designer.
        if !engine.show.author.is_empty() {
            ui.label(dim(format!("{} {}", tr("Made by"), engine.show.author)));
        }
        if !self.file_msg.0.is_empty() {
            self.say(ui);
        }
        for place in [Place::Internal, Place::Usb] {
            ui.add_space(6.0);
            self.shows_at(ui, engine, place);
        }
        self.versions_table(ui, engine);
    }

    fn files_heading(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.heading(tr("Show files"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::button(ui, Icon::Close, tr("Close"), false, theme::INK).clicked() {
                    self.dialog = None;
                }
                if ui.button(tr("Start screen")).clicked() {
                    self.open_dialog(Dialog::Welcome);
                }
            });
        });
    }

    /// The name to save under, and a button per place.
    fn save_row(&mut self, ui: &mut Ui, engine: &mut Engine) {
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.file_name)
                    .char_limit(40)
                    .desired_width(260.0),
            );
            for place in [Place::Internal, Place::Usb] {
                let label = if place == Place::Internal {
                    tr("Save on this console")
                } else {
                    tr("Save to USB")
                };
                if btn(ui, label, false, BRAND).clicked() {
                    self.save_show_as_typed(engine, place);
                }
            }
        });
    }

    /// Saves the show under the typed name, and says how it went.
    fn save_show_as_typed(&mut self, engine: &mut Engine, place: Place) {
        let name = lc_model::clean_name(&self.file_name);
        if name.is_empty() {
            self.file_msg = (tr("Type a name first").into(), true);
            return;
        }
        engine.show.name.clone_from(&name);
        engine.show.saved = lc_model::iso_now();
        let text = self.show_text(engine);
        self.file_msg = match self.store.save(place, &name, &text) {
            Ok(()) => {
                self.commit_save(place, &name, &text, &engine.show.saved);
                let place_name = self.store.place_name(place).to_lowercase();
                (format!("Saved {name} on {place_name}"), false)
            }
            Err(err) => (err, true),
        };
        self.remember_show(&name);
    }

    /// Paperwork (D179): patch sheet, lighting plot and running order as one PDF.
    fn paperwork_row(&mut self, ui: &mut Ui, engine: &Engine) {
        ui.horizontal(|ui| {
            ui.label(dim(tr("Paperwork (PDF): patch sheet, plot, running order")));
            for place in [Place::Internal, Place::Usb] {
                let label = if place == Place::Internal {
                    tr("PDF on this console")
                } else {
                    tr("PDF to USB")
                };
                if btn(ui, label, false, BRAND).clicked() {
                    self.save_paperwork(engine, place);
                }
            }
        });
    }

    fn save_paperwork(&mut self, engine: &Engine, place: Place) {
        let mut name = lc_model::clean_name(&engine.show.name);
        if name.is_empty() {
            name = "Zcenery".to_owned();
        }
        let saved = self.store.save_paperwork(place, &name, &engine.paperwork());
        self.file_msg = match saved {
            Ok(path) => (trf("Paperwork saved: {}", &[&path.display()]), false),
            Err(err) => (err, true),
        };
    }

    /// The shows saved in one place, each with Open and Delete.
    fn shows_at(&mut self, ui: &mut Ui, engine: &mut Engine, place: Place) {
        ui.label(dim(self.store.place_name(place)));
        if place == Place::Usb && self.store.dir(place).is_none() {
            ui.label(dim(tr("No USB stick found.")));
            return;
        }
        let shows = self.store.shows(place);
        if shows.is_empty() {
            ui.label(dim(tr("No shows saved here yet.")));
        }
        egui::Grid::new(("files", place.name()))
            .striped(true)
            .spacing([16.0, 4.0])
            .show(ui, |ui| {
                for name in shows {
                    ui.label(mono(name.clone(), 14.0));
                    if btn(ui, tr("Open"), false, BRAND).clicked() {
                        self.open_file(engine, place, &name);
                    }
                    self.delete_file_button(ui, place, &name);
                    ui.end_row();
                }
            });
    }

    /// Deletes on the second tap, so one slip of a finger loses nothing.
    fn delete_file_button(&mut self, ui: &mut Ui, place: Place, name: &str) {
        let key = format!("file:{}:{name}", place.name());
        let sure = self.confirm.as_deref() == Some(key.as_str());
        // The bin first; the second tap asks in words, because it can't be undone.
        let tapped = if sure {
            btn(ui, tr("Sure? Tap again"), true, PROG).clicked()
        } else {
            lc_widgets::icons::delete_button(ui, tr("Delete"), 1).clicked()
        };
        if !tapped {
            return;
        }
        if !sure {
            self.confirm = Some(key);
            return;
        }
        self.confirm = None;
        if let Err(err) = self.store.delete(place, name) {
            self.file_msg = (err, true);
        }
    }

    /// The versions of the open show that were saved automatically, newest first; an older
    /// one can be restored.
    fn versions_table(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let versions = self.store.versions(&engine.show.name);
        if versions.is_empty() {
            return;
        }
        ui.add_space(6.0);
        ui.label(dim(format!(
            "Versions of {} (saved automatically)",
            engine.show.name
        )));
        egui::Grid::new("versions")
            .striped(true)
            .spacing([16.0, 4.0])
            .show(ui, |ui| {
                for (index, (saved_at, path)) in versions.iter().enumerate() {
                    let is_newest = index == 0;
                    ui.label(mono(saved_at, 13.0));
                    ui.label(dim(if is_newest { "newest" } else { "" }));
                    let restore = egui::Button::new(tr("Restore"));
                    if ui.add_enabled(!is_newest, restore).clicked() {
                        self.restore_version(engine, saved_at, path);
                    }
                    ui.end_row();
                }
            });
    }

    fn restore_version(&mut self, engine: &mut Engine, saved_at: &str, path: &Path) {
        let show = std::fs::read_to_string(path)
            .map_err(|err| err.to_string())
            .and_then(|text| Show::open(&text).map_err(|err| err.to_string()));
        match show {
            Ok(show) => {
                self.open(engine, show, false);
                engine.changed();
                engine.say(&format!(
                    "Version of {saved_at} restored; it is now the newest version"
                ));
            }
            Err(err) => self.file_msg = (err, true),
        }
    }
}
