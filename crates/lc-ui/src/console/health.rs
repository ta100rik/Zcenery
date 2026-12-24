//! The fixture health watch on screen (D226): a small chip in the top bar when a fixture
//! needs a look, and a list of every watched fixture. It never stops or changes the show.

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_io::lock;
use lc_widgets::theme::{AMBER, CUE, DIM, PROG, btn, dim, mono};

use crate::App;
use crate::shell::views::Dialog;

/// The show's fixture with RDM id `uid`: "12 Spot 3".
fn fixture_name(engine: &Engine, uid: u64) -> String {
    engine
        .show
        .fixtures
        .iter()
        .find(|fixture| fixture.rdm == Some(uid))
        .map_or_else(
            || format!("{:04X}:{:08X}", uid >> 32, uid & 0xFFFF_FFFF),
            |fixture| format!("{} {}", fixture.id, fixture.name),
        )
}

impl App {
    /// Hands the watch the show's fixtures with an RDM id, and shows a chip when one of
    /// them needs a look.
    pub(crate) fn health_chip(&mut self, ui: &mut Ui, engine: &Engine) {
        let fixtures = engine.rdm_watch();
        let warnings = {
            let mut shared = lock(&self.io);
            if shared.watch.fixtures != fixtures {
                shared.watch.fixtures = fixtures;
            }
            shared.watch.warnings()
        };
        if warnings.is_empty() {
            return;
        }
        let text = format!("⚠ {}", trf("{} fixtures", &[&warnings.len()]));
        let hover: Vec<String> = warnings
            .iter()
            .map(|(uid, warning)| format!("{}: {warning}", fixture_name(engine, *uid)))
            .collect();
        if btn(ui, text, false, AMBER)
            .on_hover_text(hover.join("\n"))
            .clicked()
        {
            self.open_dialog(Dialog::Health);
        }
    }

    pub(crate) fn health_ui(&mut self, ui: &mut Ui, engine: &mut Engine) {
        self.head(ui, tr("Fixture health"));
        ui.label(dim(tr(
            "Asked with RDM during the show, one short question at a time. Nothing here changes the show.",
        )));
        ui.add_space(8.0);
        let (fixtures, health) = {
            let shared = lock(&self.io);
            (shared.watch.fixtures.clone(), shared.watch.health.clone())
        };
        if fixtures.is_empty() {
            ui.label(tr(
                "No fixture is watched yet: Settings › DMX outputs › Find fixtures gives the show's fixtures their RDM id.",
            ));
            return;
        }
        let mut clear = false;
        egui::Grid::new("health")
            .spacing([18.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                for head in [
                    tr("Fixture"),
                    tr("Temperature"),
                    tr("Lamp hours"),
                    tr("How it is"),
                ] {
                    ui.label(RichText::new(head).color(DIM));
                }
                ui.end_row();
                for uid in fixtures.values().flatten() {
                    let one = health.get(uid).cloned().unwrap_or_default();
                    ui.label(RichText::new(fixture_name(engine, *uid)).strong());
                    let temp = one.temp.map_or_else(
                        || "—".to_owned(),
                        |(now, max)| match max {
                            Some(max) => format!("{now:.0} °C (max {max:.0})"),
                            None => format!("{now:.0} °C"),
                        },
                    );
                    ui.label(mono(temp, 14.0).color(if one.hot() { PROG } else { DIM }));
                    ui.label(mono(
                        one.lamp_hours
                            .map_or_else(|| "—".to_owned(), |h| format!("{h} h")),
                        14.0,
                    ));
                    match one.warning() {
                        Some(warning) => {
                            let bad = one.lost() || one.hot() || one.notes.iter().any(|n| n.error);
                            ui.label(RichText::new(warning).color(if bad { PROG } else { AMBER }));
                            clear |= !one.notes.is_empty();
                        }
                        None if one.answered => {
                            ui.label(RichText::new(tr("Fine")).color(CUE));
                        }
                        None => {
                            ui.label(dim(tr("Not asked yet")));
                        }
                    }
                    ui.end_row();
                }
            });
        ui.add_space(10.0);
        if clear
            && btn(ui, tr("Clear the reported messages"), false, AMBER)
                .on_hover_text(tr("Heat and lost fixtures stay until they are fine again"))
                .clicked()
        {
            for one in lock(&self.io).watch.health.values_mut() {
                one.clear_notes();
            }
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(500));
    }
}
