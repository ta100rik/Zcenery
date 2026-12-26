//! Settings (D50), in sections: a list on the left, one section on the right, every setting
//! on its own row with a short note under its name. The console and Studio each show only
//! the sections that mean something there: Studio has no wing, screens or power buttons
//! (its View menu sets the layout), the console has no profile (it stays offline).

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};

use crate::App;
use crate::shell::desktop::is_desktop;
use lc_widgets::theme::{self, BRAND, CUE, DIM, LINE, PROG, btn, dim, mono};

/// A section of Settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Section {
    #[default]
    General,
    Screens,
    Outputs,
    Profile,
    System,
}

impl Section {
    fn name(self) -> &'static str {
        match self {
            Self::General => tr("General"),
            Self::Screens => tr("Screens & wing"),
            Self::Outputs => tr("DMX outputs"),
            Self::Profile => tr("Zcenery profile"),
            Self::System => tr("System"),
        }
    }

    fn note(self, studio: bool) -> &'static str {
        match self {
            Self::General => tr("Language"),
            Self::Screens => tr("One or two screens, the fader wing"),
            Self::Outputs => tr("Art-Net, sACN and USB DMX"),
            Self::Profile => tr("Library and updates"),
            Self::System if studio || is_desktop() => tr("Version"),
            Self::System => tr("Version, update, restart, shut down"),
        }
    }
}

/// The sections this program shows.
fn sections(studio: bool) -> Vec<Section> {
    if studio {
        vec![
            Section::General,
            Section::Outputs,
            Section::Profile,
            Section::System,
        ]
    } else {
        vec![
            Section::General,
            Section::Screens,
            Section::Outputs,
            Section::System,
        ]
    }
}

/// Settings keeps one height, so it does not jump between sections.
const HEIGHT: f32 = 380.0;

/// Width of the name column of a row.
const NAME: f32 = 190.0;

/// One setting: its name with a short note under it on the left, the controls on the right.
pub(crate) fn row(ui: &mut Ui, name: &str, note: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(NAME);
            ui.label(RichText::new(name).strong());
            if !note.is_empty() {
                ui.label(dim(note).size(12.5));
            }
        });
        ui.vertical(add);
    });
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
}

impl App {
    pub(crate) fn settings_ui(&mut self, ui: &mut Ui, engine: &mut Engine) {
        self.head(ui, tr("Settings"));
        ui.add_space(4.0);
        let list = sections(self.studio);
        if !list.contains(&self.settings_section) {
            self.settings_section = Section::General;
        }
        let mut changed = false;
        ui.horizontal_top(|ui| {
            egui::Frame::new()
                .fill(egui::Color32::from_black_alpha(60))
                .corner_radius(10.0)
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(170.0);
                        ui.set_min_height(HEIGHT);
                        for section in list {
                            let on = self.settings_section == section;
                            let frame = egui::Frame::new()
                                .fill(if on { LINE } else { egui::Color32::TRANSPARENT })
                                .corner_radius(8.0)
                                .inner_margin(egui::Margin::symmetric(10, 7));
                            let response = frame
                                .show(ui, |ui| {
                                    ui.set_width(150.0);
                                    ui.label(RichText::new(section.name()).strong().color(if on {
                                        BRAND
                                    } else {
                                        theme::INK
                                    }));
                                    ui.label(
                                        RichText::new(section.note(self.studio))
                                            .size(12.0)
                                            .color(DIM),
                                    );
                                })
                                .response
                                .interact(egui::Sense::click());
                            if response.clicked() {
                                self.settings_section = section;
                                self.file_msg = (String::new(), false);
                                self.confirm = None;
                            }
                            response.on_hover_cursor(egui::CursorIcon::PointingHand);
                        }
                    });
                });
            ui.add_space(14.0);
            ui.vertical(|ui| {
                ui.set_min_height(HEIGHT);
                ui.heading(RichText::new(self.settings_section.name()).size(18.0));
                ui.add_space(10.0);
                changed = match self.settings_section {
                    Section::General => self.settings_general(ui),
                    Section::Screens => self.settings_screens(ui, engine),
                    Section::Outputs => self.settings_outputs(ui),
                    Section::Profile => {
                        self.profile_panel(ui);
                        false
                    }
                    Section::System => {
                        self.settings_system(ui, engine);
                        false
                    }
                };
            });
        });
        if changed {
            self.store.save_settings(&self.settings);
            lc_io::lock(&self.io).outputs = self.settings.outputs.clone();
        }
    }

    fn settings_general(&mut self, ui: &mut Ui) -> bool {
        let mut changed = false;
        row(ui, tr("Language"), tr("Every text on screen"), |ui| {
            ui.horizontal(|ui| {
                for (code, name) in lc_engine::LANGS {
                    if btn(ui, name, lc_engine::lang() == code, BRAND).clicked() {
                        lc_engine::set_lang(code);
                        self.settings.lang = code.into();
                        changed = true;
                    }
                }
            });
        });
        changed
    }

    fn settings_screens(&mut self, ui: &mut Ui, engine: &mut Engine) -> bool {
        let mut changed = false;
        row(
            ui,
            tr("Screens"),
            tr("One: a switch flips between screen 1 and 2. Applies at the next start"),
            |ui| {
                ui.horizontal(|ui| {
                    for (value, name) in [
                        (Some(1), tr("One")),
                        (Some(2), tr("Two")),
                        (None, tr("Auto")),
                    ] {
                        if btn(ui, name, self.settings.screens == value, BRAND).clicked() {
                            self.settings.screens = value;
                            changed = true;
                        }
                    }
                });
            },
        );
        row(
            ui,
            tr("Swap screen 1 and 2"),
            tr("With two screens: shows screen 1 on the other monitor"),
            |ui| {
                if btn(ui, tr("Swap screen 1 and 2"), self.settings.swap, BRAND).clicked() {
                    self.settings.swap ^= true;
                    changed = true;
                }
            },
        );
        self.screen_rows(ui);
        row(ui, tr("Wing"), tr("The fader modules"), |ui| {
            self.wing_row(ui, engine)
        });
        changed
    }

    fn settings_outputs(&mut self, ui: &mut Ui) -> bool {
        let mut changed = false;
        row(
            ui,
            tr("Network"),
            tr("Address from the network (DHCP)"),
            |ui| {
                ui.horizontal(|ui| {
                    if btn(ui, tr("Art-Net"), self.settings.outputs.artnet, BRAND).clicked() {
                        self.settings.outputs.artnet ^= true;
                        changed = true;
                    }
                    if btn(ui, tr("sACN"), self.settings.outputs.sacn, BRAND).clicked() {
                        self.settings.outputs.sacn ^= true;
                        changed = true;
                    }
                });
            },
        );
        row(
            ui,
            tr("DMX: USB interfaces"),
            tr("The console port and USB DMX interfaces in the laptop. Each sends one universe."),
            |ui| changed |= self.usb_outputs(ui),
        );
        changed
    }

    /// The USB DMX interfaces in use, and the ones found that are not.
    fn usb_outputs(&mut self, ui: &mut Ui) -> bool {
        let mut changed = false;
        if btn(ui, tr("Find USB interfaces"), false, BRAND).clicked() {
            self.ports = lc_io::find_ports();
            if self.ports.is_empty() {
                self.file_msg = (tr("No USB DMX interface found").into(), true);
            }
        }
        if self.file_msg.0 == tr("No USB DMX interface found") {
            self.say(ui);
        }
        let mut remove = None;
        let mut find = None;
        egui::Grid::new("usb").spacing([14.0, 4.0]).show(ui, |ui| {
            for (index, output) in self.settings.outputs.usb.iter_mut().enumerate() {
                ui.label(mono(&output.port, 13.0));
                // Windows can't always tell the two kinds apart: a click corrects the guess.
                if ui
                    .button(output.kind.name())
                    .on_hover_text(tr("Not this kind of interface? Click to change it"))
                    .clicked()
                {
                    output.kind = output.kind.other();
                    changed = true;
                }
                ui.horizontal(|ui| {
                    if ui.button("−").clicked() && output.universe > 1 {
                        output.universe -= 1;
                        changed = true;
                    }
                    ui.label(format!("Universe {}", output.universe));
                    if ui.button("+").clicked() && output.universe < lc_model::MAX_UNIVERSES {
                        output.universe += 1;
                        changed = true;
                    }
                });
                if ui.button(tr("Remove")).clicked() {
                    remove = Some(index);
                }
                ui.end_row();
            }
        });
        if let Some(index) = remove {
            self.settings.outputs.usb.remove(index);
            changed = true;
        }
        // RDM (D211): the fixtures on a Pro's line say who they are.
        if !self.studio {
            ui.horizontal_wrapped(|ui| {
                for output in &self.settings.outputs.usb {
                    if output.kind == lc_io::UsbKind::Pro
                        && btn(
                            ui,
                            trf("Find fixtures on universe {}", &[&output.universe]),
                            false,
                            CUE,
                        )
                        .on_hover_text(tr("Asks the fixtures on this DMX line who they are (RDM)"))
                        .clicked()
                    {
                        find = Some(output.clone());
                    }
                }
            });
        }
        if let Some(output) = find {
            self.start_rdm(output);
        }
        for port in self.ports.clone() {
            if self
                .settings
                .outputs
                .usb
                .iter()
                .any(|output| output.port == port.port)
            {
                continue;
            }
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Found {} ({}) on {}",
                    port.kind.name(),
                    port.product,
                    port.port
                ));
                if btn(ui, tr("Use it"), false, CUE).clicked() {
                    let universe = (1..=lc_model::MAX_UNIVERSES)
                        .find(|universe| {
                            !self
                                .settings
                                .outputs
                                .usb
                                .iter()
                                .any(|output| output.universe == *universe)
                        })
                        .unwrap_or(1);
                    self.settings.outputs.usb.push(lc_io::UsbOut {
                        port: port.port.clone(),
                        kind: port.kind,
                        universe,
                    });
                    changed = true;
                }
            });
        }
        changed
    }

    fn settings_system(&mut self, ui: &mut Ui, engine: &mut Engine) {
        row(ui, tr("Version"), "", |ui| {
            ui.label(mono(crate::version(), 15.0));
        });
        if self.is_desktop_live() {
            row(ui, tr("Update"), "", |ui| {
                ui.label(tr("Comes with Zcenery Studio: Help › Check for updates…"));
            });
        } else if !self.studio {
            self.settings_console_system(ui, engine);
        }
    }

    /// Only on the console's own system: updates from a stick, and the computer's power.
    fn settings_console_system(&mut self, ui: &mut Ui, engine: &mut Engine) {
        row(
            ui,
            tr("Update"),
            tr("A new app and wing firmware from a USB stick"),
            |ui| self.update_row(ui, engine),
        );
        row(ui, tr("Power"), tr("The show is saved first"), |ui| {
            ui.horizontal(|ui| {
                for (cmd, name) in [("reboot", tr("Restart")), ("poweroff", tr("Shut down"))] {
                    let key = format!("power:{cmd}");
                    let sure = self.confirm.as_deref() == Some(key.as_str());
                    if btn(
                        ui,
                        if sure { tr("Sure? Tap again") } else { name },
                        sure,
                        PROG,
                    )
                    .clicked()
                    {
                        if sure {
                            self.confirm = None;
                            self.save_now(engine);
                            self.forget_resume();
                            // -i: don't let an inhibitor lock block it. systemctl only
                            // queues the job, so waiting for it is quick and lets us
                            // show (and log) why it failed instead of doing nothing.
                            self.file_msg = match std::process::Command::new("systemctl")
                                .args(["-i", cmd])
                                .output()
                            {
                                Ok(output) if output.status.success() => {
                                    (format!("{name}…"), false)
                                }
                                Ok(output) => {
                                    let why = String::from_utf8_lossy(&output.stderr);
                                    let why = why.lines().next().unwrap_or(tr("no reason given"));
                                    (format!("{name} did not work: {why}"), true)
                                }
                                Err(err) => (format!("{name} did not work: {err}"), true),
                            };
                        } else {
                            self.confirm = Some(key);
                        }
                    }
                }
            });
            if [tr("Restart"), tr("Shut down")]
                .iter()
                .any(|name| self.file_msg.0.starts_with(name))
            {
                self.say(ui);
            }
        });
    }
}

#[cfg(test)]
#[path = "../../../tests/shared/tools/settings.rs"]
mod tests;
