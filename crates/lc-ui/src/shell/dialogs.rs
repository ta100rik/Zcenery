//! The start screen, Show files and Settings (D50).

use eframe::egui::{self, RichText, Ui};
use lc_engine::Engine;
use lc_engine::{tr, trf};
use lc_model::Show;

use crate::shell::store::Place;
use crate::{App, Dialog};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BRAND, CUE, PROG, btn, dim, mono};

impl App {
    /// The Settings button. It is on both screens, so a frozen screen can be fixed from the other.
    /// Opens a dialog with no message left over from another one.
    pub(crate) fn open_dialog(&mut self, dialog: Dialog) {
        crate::shell::log::line(&format!("dialog {dialog:?}"));
        self.file_msg = (String::new(), false);
        self.dialog = Some(dialog);
    }

    /// Opens the Rename dialog with the current name filled in.
    pub(crate) fn open_rename(&mut self, n: lc_engine::Named, engine: &Engine) {
        self.new_name = engine.name_of(n);
        self.open_dialog(Dialog::Rename(n));
    }

    fn rename_ui(&mut self, ui: &mut Ui, engine: &mut Engine, n: lc_engine::Named) {
        self.head(ui, tr("Rename"));
        let edit = ui.add(
            egui::TextEdit::singleline(&mut self.new_name)
                .char_limit(30)
                .hint_text(tr("Type a name"))
                .desired_width(360.0)
                .font(theme::head(18.0)),
        );
        if !edit.has_focus() && !edit.lost_focus() {
            edit.request_focus();
        }
        let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if btn(ui, tr("Save"), false, BRAND).clicked() || enter {
                engine.rename(n, &self.new_name);
                if !engine.message_is_error {
                    self.dialog = None;
                    // The fixture card's name field shows the new name, not what it held.
                    self.fixture_text = None;
                }
            }
            // A group: its fixtures become the selection now on the stage.
            if let lc_engine::Named::Group(index) = n
                && btn(ui, tr("Use the selection"), false, theme::SEL)
                    .on_hover_text(tr("This group gets the fixtures selected now"))
                    .clicked()
            {
                engine.refill_group(index);
            }
            if n.can_be_deleted_there()
                && lc_widgets::icons::delete_button(ui, tr("Delete"), 1).clicked()
            {
                match n {
                    lc_engine::Named::Palette(index) => engine.delete_palette(index),
                    lc_engine::Named::Preset(index) => engine.delete_preset(index),
                    lc_engine::Named::Group(index) => engine.delete_group(index),
                    _ => {}
                }
                self.dialog = None;
            }
        });
    }

    pub(crate) fn gear(&mut self, ui: &mut Ui) {
        if icons::button(ui, icons::Icon::Gear, tr("Settings"), false, theme::DIM).clicked() {
            self.open_dialog(Dialog::Settings);
        }
        if icons::button(
            ui,
            icons::Icon::Keys,
            tr("Keyboard and mouse (F1)"),
            false,
            theme::DIM,
        )
        .clicked()
        {
            self.open_dialog(Dialog::Keys);
        }
    }

    /// The open dialog. It is drawn on both screens; tapping either one works.
    pub(crate) fn dialog(&mut self, ui: &Ui, engine: &mut Engine) {
        if self.dialog != Some(Dialog::WingTest) {
            self.stop_wing_test();
        }
        let Some(dialog) = self.dialog else { return };
        // Studio shows the start screen as a page of its own.
        if self.start_page_on() {
            return;
        }
        let ctx = ui.ctx().clone();
        let response = egui::Modal::new(egui::Id::unique("dialog")).show(&ctx, |ui| {
            ui.set_width(720.0_f32.min(ctx.content_rect().width() - 40.0));
            ui.set_max_height(ctx.content_rect().height() - 60.0);
            egui::ScrollArea::vertical().show(ui, |ui| match dialog {
                Dialog::Welcome => self.welcome(ui, engine),
                Dialog::Files => self.files(ui, engine),
                Dialog::Settings => self.settings_ui(ui, engine),
                Dialog::Rename(n) => self.rename_ui(ui, engine, n),
                Dialog::Keys => self.keys_ui(ui),
                Dialog::Stick => self.stick_ui(ui, engine),
                Dialog::Venue => self.venue_ui(ui, engine),
                Dialog::History => self.history_ui(ui, engine),
                Dialog::Updates => self.updates_ui(ui),
                Dialog::Library => self.library_ui(ui, engine),
                Dialog::Online => self.online_ui(ui, engine),
                Dialog::WingTest => self.wing_test_ui(ui),
                Dialog::Rdm => self.rdm_ui(ui, engine),
                Dialog::CloseLive => self.close_live_ui(ui),
                Dialog::Health => self.health_ui(ui, engine),
            });
        });
        // The start screen only closes by choosing; the others also by tapping outside.
        // A stick being written keeps its window (D186).
        let must_choose =
            dialog == Dialog::Welcome || (dialog == Dialog::Stick && self.sui.stick_busy());
        if response.should_close() && !must_choose {
            self.dialog = None;
        }
    }

    pub(crate) fn head(&mut self, ui: &mut Ui, title: &str) {
        ui.horizontal(|ui| {
            ui.heading(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::button(ui, Icon::Close, tr("Close"), false, theme::INK).clicked() {
                    self.dialog = None;
                }
            });
        });
    }

    fn welcome(&mut self, ui: &mut Ui, engine: &mut Engine) {
        // The prototype's logo and tiles (Step 2).
        ui.add(
            egui::Image::new(icons::named("logo-word")).fit_to_exact_size(egui::vec2(220.0, 43.0)),
        );
        ui.label(
            RichText::new(tr("Build your scene."))
                .font(theme::head(17.0))
                .color(theme::DIM),
        );
        ui.add_space(8.0);
        let ex = ui.scope_id().with("examples");
        ui.horizontal(|ui| {
            if icons::tile(ui, icons::named("welcome-open"), tr("Open a show")).clicked() {
                self.open_dialog(Dialog::Files);
            }
            if icons::tile(ui, icons::named("welcome-example"), tr("Example show")).clicked() {
                ui.data_mut(|data| data.insert_temp(ex, true));
            }
            if icons::tile(ui, icons::named("welcome-scratch"), tr("Start from scratch")).clicked() {
                self.open(engine, Show::new(&self.free_name(tr("New show"))), true);
                engine.say(if self.studio {
                    tr("Empty floor: add a truss and fixtures with + on the stage, or the tools on the right")
                } else {
                    tr("Empty floor: add a truss and fixtures with + on the stage, or the blocks on screen 2")
                });
            }
        });
        // The example shows, each with a line-up (D108, D139).
        if ui.data(|data| data.get_temp::<bool>(ex).unwrap_or(false)) {
            ui.add_space(8.0);
            ui.label(dim(tr("Example shows")));
            ui.horizontal_wrapped(|ui| {
                for show in Show::examples() {
                    let name = show.name.clone();
                    if theme::chip(ui, format!("{name} · {} fixtures", show.fixtures.len()), false, theme::BRAND)
                        .clicked()
                    {
                        self.open_example(engine, show);
                        engine.say(&if self.studio {
                            format!("Example show: {name}. Step 1 Scenery shows the rig, 2 Build the scenes; the console plays them")
                        } else {
                            format!("Example show: {name}. Step 1 Scenery shows the rig, 2 Build the scenes, 3 Live plays them")
                        });
                    }
                }
            });
        }
        // Studio: one click starts a new show in a saved venue (D196).
        if self.studio {
            self.venue_chips(ui, engine);
        }
        let recent: Vec<(Place, String)> = [Place::Internal, Place::Usb]
            .into_iter()
            .flat_map(|place| self.store.shows(place).into_iter().map(move |n| (place, n)))
            .take(8)
            .collect();
        if !recent.is_empty() {
            ui.add_space(8.0);
            ui.label(dim(tr("Shows")));
            egui::Grid::new("recent")
                .striped(true)
                .spacing([20.0, 4.0])
                .show(ui, |ui| {
                    for (place, n) in recent {
                        ui.label(mono(n.clone(), 14.0));
                        ui.label(dim(self.store.place_name(place)));
                        if btn(ui, tr("Open"), false, BRAND).clicked() {
                            self.open_file(engine, place, &n);
                        }
                        ui.end_row();
                    }
                });
        }
    }

    /// The last file or power message: red when something went wrong.
    pub(crate) fn say(&self, ui: &mut Ui) {
        let (text, bad) = &self.file_msg;
        ui.label(RichText::new(text).color(if *bad { PROG } else { CUE }));
    }
}

mod files;
