//! Find fixtures online by brand (Zyad, 24 Dec: "make it more with categories, brand or name
//! or anything to find your own fixture"): every maker in the libraries with how many
//! fixtures it has; a click shows all of that maker's fixtures.

use eframe::egui::{self, Ui};
use lc_engine::{tr, trf};

use super::Done;
use crate::App;
use lc_widgets::theme::{self, CUE};

impl App {
    /// The brands A to Z, listed from the libraries the first time they are shown.
    pub(super) fn brand_list(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let state = &self.sui.online;
        if state.brands.is_empty() {
            if state.busy.is_none() {
                self.online_job(ctx, tr("Listing the brands…").into(), |online| {
                    let (brands, errors) = online.brands();
                    Done::Brands(brands, errors)
                });
            }
            return;
        }
        let mut picked = None;
        egui::ScrollArea::vertical()
            .id_salt("online-brands")
            .auto_shrink([true, false])
            .max_height(ui.available_height() - 40.0)
            .show(ui, |ui| {
                for brand in &self.sui.online.brands {
                    let row = format!("{}  ·  {}", brand.name, brand.fixtures);
                    if ui
                        .add(egui::Button::new(row).frame(false))
                        .on_hover_text(trf("Show every fixture of {}", &[&brand.name]))
                        .clicked()
                    {
                        picked = Some(brand.name.clone());
                    }
                }
            });
        if let Some(name) = picked {
            self.show_brand(ctx, name);
        }
    }

    /// While a brand's fixtures show: its name and the way back to all brands.
    pub(super) fn back_to_brands(&mut self, ui: &mut Ui) {
        let Some(brand) = self.sui.online.brand.clone() else {
            return;
        };
        ui.horizontal(|ui| {
            if ui
                .add(egui::Button::new(theme::dim(tr("← All brands"))).frame(false))
                .clicked()
            {
                self.sui.online.brand = None;
                self.sui.online.hits.clear();
                self.sui.online.total = 0;
                self.sui.online.searched = false;
            }
            ui.label(egui::RichText::new(brand).strong().color(CUE));
        });
    }

    /// Lists every fixture of one maker, away from the window.
    fn show_brand(&mut self, ctx: &egui::Context, name: String) {
        self.sui.online.brand = Some(name.clone());
        self.online_job(ctx, tr("Searching…").into(), move |online| {
            Done::Found(online.brand(&name))
        });
    }
}
