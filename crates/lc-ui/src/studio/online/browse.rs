//! Find fixtures online by brand or by type of light (Zyad, 24 Dec: "make it more with
//! categories, brand or name or anything to find your own fixture", "just all the fixtures
//! of every brand"): every brand or type with how many fixtures it has; a click shows all of
//! its fixtures.

use eframe::egui::{self, Ui};
use lc_engine::{tr, trf};
use lc_io::online::Grouping;

use super::{Done, OnlineUi};
use crate::App;
use lc_widgets::theme::{self, CUE};

impl OnlineUi {
    /// How the fixtures are browsed: by brand until Types is picked.
    pub(super) fn grouping(&self) -> Grouping {
        self.grouping.unwrap_or(Grouping::Brand)
    }
}

impl App {
    /// Brands or Types, then the list of them A to Z, listed from the libraries the first
    /// time it is shown.
    pub(super) fn browse(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        self.grouping_switch(ui);
        let state = &self.sui.online;
        if state.groups.is_empty() {
            let grouping = state.grouping();
            if state.busy.is_none() && state.asked != Some(grouping) {
                self.sui.online.asked = Some(grouping);
                self.online_job(ctx, tr("Listing them…").into(), move |online| {
                    let (groups, errors) = online.groups(grouping);
                    Done::Groups(grouping, groups, errors)
                });
            }
            return;
        }
        if state.grouping() == Grouping::Type {
            ui.label(theme::dim(tr(
                "Types come from the Open Fixture Library and QLC+",
            )));
        }
        let mut picked = None;
        egui::ScrollArea::vertical()
            .id_salt("online-groups")
            .auto_shrink([true, false])
            .max_height(ui.available_height() - 40.0)
            .show(ui, |ui| {
                for group in &self.sui.online.groups {
                    let row = format!("{}  ·  {}", group.name, group.fixtures);
                    if ui
                        .add(egui::Button::new(row).frame(false))
                        .on_hover_text(trf("Show every fixture of {}", &[&group.name]))
                        .clicked()
                    {
                        picked = Some(group.name.clone());
                    }
                }
            });
        if let Some(name) = picked {
            self.show_group(ctx, name);
        }
    }

    /// Brands | Types: switching lists the other way.
    fn grouping_switch(&mut self, ui: &mut Ui) {
        let now = self.sui.online.grouping();
        ui.horizontal(|ui| {
            for (grouping, label) in [
                (Grouping::Brand, tr("Brands")),
                (Grouping::Type, tr("Types")),
            ] {
                if ui.selectable_label(now == grouping, label).clicked() && now != grouping {
                    self.sui.online.grouping = Some(grouping);
                    self.sui.online.groups.clear();
                    self.sui.online.asked = None;
                }
            }
        });
    }

    /// While one brand's or type's fixtures show: its name and the way back.
    pub(super) fn back_to_browsing(&mut self, ui: &mut Ui) {
        let Some(name) = self.sui.online.picked.clone() else {
            return;
        };
        let back = match self.sui.online.grouping() {
            Grouping::Brand => tr("← All brands"),
            Grouping::Type => tr("← All types"),
        };
        ui.horizontal(|ui| {
            if ui
                .add(egui::Button::new(theme::dim(back)).frame(false))
                .clicked()
            {
                let state = &mut self.sui.online;
                state.picked = None;
                state.hits.clear();
                state.total = 0;
                state.searched = false;
            }
            ui.label(egui::RichText::new(name).strong().color(CUE));
        });
    }

    /// Lists every fixture of one brand or type, away from the window.
    fn show_group(&mut self, ctx: &egui::Context, name: String) {
        let grouping = self.sui.online.grouping();
        self.sui.online.picked = Some(name.clone());
        self.online_job(ctx, tr("Searching…").into(), move |online| {
            Done::Found(online.group(grouping, &name))
        });
    }
}
