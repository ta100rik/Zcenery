//! The undo history (D194): the panel under the stage lists the last steps, newest first,
//! with what each changed and how long ago; a click goes back to before that step.

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};

use crate::App;
use crate::shell::store::{Layout, StudioLayout};
use lc_widgets::theme::{self, BRAND, btn};

/// Which page the panel under the stage shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Bottom {
    #[default]
    Problems,
    Undo,
}

/// "12 s ago", "3 min ago", "1 h ago".
fn ago(seconds: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a time on screen"
    )]
    let seconds = seconds.max(0.0) as u64;
    if seconds < 60 {
        trf("{} s ago", &[&seconds])
    } else if seconds < 3600 {
        trf("{} min ago", &[&(seconds / 60)])
    } else {
        trf("{} h ago", &[&(seconds / 3600)])
    }
}

impl App {
    /// Edit › Undo history: the panel under the stage, on its undo page.
    pub(crate) fn show_undo_history(&mut self) {
        self.sui.bottom = Bottom::Undo;
        if self.calm_on() {
            self.sui.bottom_open = true;
            return;
        }
        let now = self.settings.studio;
        if now.layout != crate::shell::store::Layout::Workspace || !now.problems {
            self.set_layout(crate::shell::store::StudioLayout {
                layout: crate::shell::store::Layout::Workspace,
                problems: true,
                ..now
            });
        }
    }

    /// The status bar's problems badge: opens the list, or closes it when it shows.
    pub(crate) fn toggle_problems(&mut self) {
        let studio = self.settings.studio;
        let is_open = if self.calm_on() {
            self.sui.bottom_open
        } else {
            studio.problems && studio.layout == Layout::Workspace
        };
        self.show_problems(!(is_open && self.sui.bottom == Bottom::Problems));
    }

    /// Opens the list of problems, or closes the panel it is in.
    pub(crate) fn show_problems(&mut self, is_open: bool) {
        self.sui.bottom = Bottom::Problems;
        if self.calm_on() {
            self.sui.bottom_open = is_open;
            return;
        }
        self.set_layout(StudioLayout {
            layout: Layout::Workspace,
            problems: is_open,
            ..self.settings.studio
        });
    }

    /// The panel under the stage: Problems or the undo history, with a tab for each.
    pub(crate) fn bottom_panel(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let steps = engine.undo_steps();
        ui.horizontal(|ui| {
            for (tab, name) in [
                (Bottom::Problems, tr("Problems").to_owned()),
                (Bottom::Undo, trf("Undo history ({})", &[&steps.len()])),
            ] {
                if btn(ui, name, self.sui.bottom == tab, BRAND).clicked() {
                    self.sui.bottom = tab;
                }
            }
            if self.calm_on() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if btn(ui, tr("Close"), false, BRAND).clicked() {
                        self.sui.bottom_open = false;
                    }
                });
            }
        });
        match self.sui.bottom {
            Bottom::Problems => self.problems_panel(ui, engine),
            Bottom::Undo => {
                ui.separator();
                let mut back = None;
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if steps.is_empty() {
                            ui.label(theme::dim(tr(
                                "Nothing to undo yet: your changes show up here, newest first.",
                            )));
                        }
                        for (n, step) in steps.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(theme::dim(ago(engine.now - step.at)));
                                let row = ui.add(
                                    egui::Label::new(RichText::new(&step.what))
                                        .sense(egui::Sense::click()),
                                );
                                if row
                                    .on_hover_text(tr("Click to go back to before this step"))
                                    .clicked()
                                {
                                    back = Some(n);
                                }
                            });
                        }
                    });
                if let Some(n) = back {
                    engine.undo_to(n);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "../../tests/studio/undo.rs"]
mod tests;
