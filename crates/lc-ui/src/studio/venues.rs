//! Venue templates (D196, Studio): File › Save as venue template keeps this show's rig
//! (room, stage, trusses, fixtures, patch, groups, DMX outputs) without its line-up. The
//! start screen lists the templates, and one click starts a new show in that venue.
//!
//! Templates are `.zhow` files in the `venues` folder of Studio's own storage.

use std::path::PathBuf;

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_model::{Show, clean_name};

use crate::App;
use lc_widgets::theme::{self, AMBER, BRAND, CUE, DIM};

#[derive(Default)]
pub(crate) struct VenueUi {
    /// The name typed for the template.
    name: String,
    /// What the last save or delete said, and whether it went wrong.
    note: Option<(String, bool)>,
}

impl App {
    fn venues_dir(&self) -> PathBuf {
        self.store.root().join("venues")
    }

    /// The saved venue templates, by name.
    pub(crate) fn venues(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.venues_dir())
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "zhow"))
            .filter_map(|path| {
                path.file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
            })
            .collect();
        names.sort_by_key(|name| name.to_lowercase());
        names
    }

    fn venue(&self, name: &str) -> Result<Show, String> {
        let text = std::fs::read_to_string(self.venues_dir().join(format!("{name}.zhow")))
            .map_err(|err| err.to_string())?;
        Show::open(&text).map_err(|err| err.to_string())
    }

    /// Saves this show's rig as a template; an old template of that name is replaced.
    fn save_venue(&self, engine: &Engine, name: &str) -> Result<String, String> {
        let mut show = engine.show.venue_template(name);
        if show.name.is_empty() {
            return Err(tr("Give the venue a name").into());
        }
        show.setup = self.setup();
        let dir = self.venues_dir();
        std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
        std::fs::write(dir.join(format!("{}.zhow", show.name)), show.to_json())
            .map_err(|err| err.to_string())?;
        Ok(show.name)
    }

    /// A new show in a venue: its rig, an empty line-up, a name not used yet.
    pub(crate) fn new_show_at(&mut self, engine: &mut Engine, venue: &str) {
        match self.venue(venue) {
            Ok(mut show) => {
                show.name = self.free_name(venue);
                self.sui.venue = VenueUi::default();
                self.open(engine, show, true);
                engine.say(&trf(
                    "New show in {}: the rig is ready, add the line-up in 2 Build",
                    &[&venue],
                ));
            }
            Err(err) => engine.warn(&format!("{venue}: {err}")),
        }
    }

    /// The start screen's list: one click starts a new show in a venue.
    pub(crate) fn venue_chips(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let venues = self.venues();
        if venues.is_empty() {
            return;
        }
        ui.add_space(8.0);
        ui.label(theme::dim(tr("New show in a venue")));
        ui.horizontal_wrapped(|ui| {
            for venue in venues {
                if theme::chip(ui, venue.clone(), false, CUE).clicked() {
                    self.new_show_at(engine, &venue);
                }
            }
        });
    }

    /// File › Save as venue template.
    pub(crate) fn venue_ui(&mut self, ui: &mut Ui, engine: &mut Engine) {
        self.head(ui, tr("Venue templates"));
        ui.label(theme::dim(tr(
            "A template keeps this show's rig: the room, stage, trusses, fixtures, patch, groups and DMX outputs, without the line-up. Start a new show in the venue from the start screen.",
        )));
        ui.add_space(6.0);
        if self.sui.venue.name.is_empty() {
            self.sui.venue.name.clone_from(&engine.show.name);
        }
        let mut save = false;
        ui.horizontal(|ui| {
            ui.label(theme::dim(tr("Venue name")));
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.sui.venue.name)
                    .char_limit(40)
                    .desired_width(300.0),
            );
            save = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let name = clean_name(&self.sui.venue.name);
            let label = if self.venues().contains(&name) {
                tr("Replace the template")
            } else {
                tr("Save as template")
            };
            save |= ui
                .button(RichText::new(label).strong().color(CUE))
                .clicked();
        });
        ui.label(theme::dim(trf(
            "{} fixtures, {} stage pieces",
            &[&engine.show.fixtures.len(), &engine.show.scenery.len()],
        )));
        if save {
            let name = self.sui.venue.name.clone();
            self.sui.venue.note = Some(match self.save_venue(engine, &name) {
                Ok(name) => (trf("Saved the venue template {}", &[&name]), false),
                Err(err) => (format!("{}: {err}", tr("Could not save it")), true),
            });
        }
        if let Some((note, bad)) = &self.sui.venue.note {
            ui.label(RichText::new(note).color(if *bad { AMBER } else { BRAND }));
        }
        let venues = self.venues();
        ui.add_space(8.0);
        ui.label(theme::dim(tr("Saved venues")));
        if venues.is_empty() {
            ui.label(RichText::new(tr("No venue templates yet")).color(DIM));
            return;
        }
        egui::Grid::new("venues")
            .striped(true)
            .spacing([14.0, 4.0])
            .show(ui, |ui| {
                for venue in venues {
                    ui.label(&venue);
                    if ui.button(tr("New show here")).clicked() {
                        self.new_show_at(engine, &venue);
                    }
                    if lc_widgets::icons::delete_button(ui, tr("Delete"), 1).clicked() {
                        let path = self.venues_dir().join(format!("{venue}.zhow"));
                        self.sui.venue.note = Some(match std::fs::remove_file(path) {
                            Ok(()) => (trf("Deleted the venue template {}", &[&venue]), false),
                            Err(err) => (err.to_string(), true),
                        });
                    }
                    ui.end_row();
                }
            });
    }
}
