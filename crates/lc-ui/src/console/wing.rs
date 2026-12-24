//! The fader wing in Settings › Screens & wing (M9): where its modules sit, and new
//! firmware for it from the console (D193).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use eframe::egui::{RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_io::lock;
use lc_widgets::theme::{BRAND, CUE, PROG, btn, dim};
use lc_wing::update::Target;

use crate::App;

/// Where the console keeps the wing's firmware (`make wing-firmware` builds it).
fn firmware_dir() -> PathBuf {
    std::env::var_os("ZCENERY_WING_FIRMWARE")
        .map_or_else(|| PathBuf::from("/usr/share/zcenery/wing"), PathBuf::from)
}

/// A firmware update running in its own thread.
#[derive(Debug, Default)]
pub struct WingUpdate {
    /// What it does now, for the screen.
    pub step: String,
    /// 0 to 1 of the board being updated.
    pub part: f32,
    /// Finished: `Ok` or what went wrong.
    pub result: Option<Result<String, String>>,
}

const SURE: &str = "wing-update";

impl App {
    /// The Wing row's contents.
    pub(crate) fn wing_row(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let Some(link) = self.wing.clone() else {
            ui.label(dim(tr("No wing found: it is on screen 2")));
            return;
        };
        let (modules, learning, ids, fixed) = {
            let link = lock(&link);
            (
                link.modules(),
                link.learning(),
                link.module_ids(),
                link.fixed(),
            )
        };
        if let Some(update) = self.wing_update.clone() {
            self.wing_update_progress(ui, &update);
            return;
        }
        // A Behringer X-Touch instead of the wing (D238): nothing to place or update.
        if let Some(faders) = fixed {
            ui.label(trf(
                "Behringer X-Touch: {} faders and the master",
                &[&(faders - 1)],
            ));
            ui.label(dim(tr(
                "SELECT is Go, SOLO is Flash, MUTE is Back. ◀◀ ▶▶ change the song, BANK the page",
            )));
            if btn(ui, tr("Test the X-Touch"), false, BRAND)
                .on_hover_text(tr(
                    "Moves every motor, lights every key and shows each fader",
                ))
                .clicked()
            {
                lock(&link).start_test();
                self.open_dialog(crate::shell::views::Dialog::WingTest);
            }
            return;
        }
        match (modules, learning) {
            (0, _) => {
                ui.label(RichText::new(tr("—")).size(20.0));
                ui.label(dim(tr("No wing found: it is on screen 2")));
            }
            (_, Some((done, total))) => {
                ui.label(
                    RichText::new(trf(
                        "Press Go on module {} of {}, from the left",
                        &[&(done + 1), &total],
                    ))
                    .strong()
                    .color(BRAND),
                );
                ui.label(dim(tr("Any Go key on that module will do")));
            }
            (modules, None) => {
                ui.label(trf("{} fader modules, each in its place", &[&modules]));
                ui.horizontal(|ui| {
                    if btn(ui, tr("Learn the order again"), false, BRAND)
                        .on_hover_text(tr(
                            "After moving modules around: press Go on each, from the left",
                        ))
                        .clicked()
                    {
                        lock(&link).learn(engine);
                    }
                    if btn(ui, tr("Test the wing"), false, BRAND)
                        .on_hover_text(tr(
                            "Moves every motor, lights every key and shows each fader",
                        ))
                        .clicked()
                    {
                        lock(&link).start_test();
                        self.open_dialog(crate::shell::views::Dialog::WingTest);
                    }
                    self.wing_update_button(ui, ids);
                });
            }
        }
    }

    fn wing_update_button(&mut self, ui: &mut Ui, ids: Vec<u64>) {
        let dir = firmware_dir();
        let (programmer, module) = (dir.join("programmer.bin"), dir.join("fader-module.bin"));
        let (Ok(programmer), Ok(module)) = (std::fs::read(programmer), std::fs::read(module))
        else {
            return;
        };
        let Some(port) = self.wing_port.clone() else {
            return;
        };
        let sure = self.confirm.as_deref() == Some(SURE);
        let label = if sure {
            tr("Tap again: the wing stops for about a minute")
        } else {
            tr("Update wing firmware")
        };
        if !btn(ui, label, sure, if sure { PROG } else { BRAND }).clicked() {
            return;
        }
        if !sure {
            self.confirm = Some(SURE.into());
            return;
        }
        self.confirm = None;
        let update = Arc::new(Mutex::new(WingUpdate::default()));
        self.wing_update = Some(Arc::clone(&update));
        std::thread::spawn(move || {
            let boards = ids.len() + 1;
            let mut targets: Vec<(Target, &[u8])> = ids
                .iter()
                .map(|id| (Target::Module(*id), module.as_slice()))
                .collect();
            // The programmer last: it carries the others' updates.
            targets.push((Target::Programmer, programmer.as_slice()));
            for (at, (target, image)) in targets.into_iter().enumerate() {
                let name = match target {
                    Target::Programmer => tr("Programmer").to_owned(),
                    Target::Module(_) => trf("Fader module {}", &[&(at + 1)]),
                };
                lock(&update).step = trf("{} of {}: {}", &[&(at + 1), &boards, &name]);
                let result = port.update(target, image, &mut |done, total| {
                    let part = done as f32 / total.max(1) as f32;
                    lock(&update).part = part;
                });
                if let Err(err) = result {
                    lock(&update).result = Some(Err(trf(
                        "{}: {}. It keeps the firmware it had.",
                        &[&name, &tr(err.text())],
                    )));
                    return;
                }
            }
            lock(&update).result = Some(Ok(tr("Wing firmware updated").to_owned()));
        });
    }

    fn wing_update_progress(&mut self, ui: &mut Ui, update: &Arc<Mutex<WingUpdate>>) {
        let state = lock(update);
        match &state.result {
            None => {
                ui.label(
                    RichText::new(tr("Updating the wing's firmware"))
                        .strong()
                        .color(BRAND),
                );
                ui.label(format!("{}  {:.0}%", state.step, state.part * 100.0));
                ui.add(eframe::egui::ProgressBar::new(state.part).desired_width(300.0));
                ui.label(dim(tr(
                    "Keep the wing plugged in. If it stops halfway, it keeps its old firmware.",
                )));
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
            }
            Some(result) => {
                let (text, colour) = match result {
                    Ok(text) => (text.clone(), CUE),
                    Err(text) => (text.clone(), PROG),
                };
                drop(state);
                ui.label(RichText::new(text).strong().color(colour));
                if btn(ui, tr("OK"), false, BRAND).clicked() {
                    self.wing_update = None;
                }
            }
        }
    }
}
