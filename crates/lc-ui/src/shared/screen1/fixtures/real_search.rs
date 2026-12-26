//! The real fixtures (D98): browse them A to Z by brand, as on the Open Fixture Library's
//! manufacturers page (D159), or search brand and model; tap a DMX mode to use it.

use lc_model::open_fixture_library::{self, CatalogueFixture};

use super::*;

/// A brand and how many fixtures it has.
type Brand = (&'static str, usize);

impl App {
    pub(super) fn real_search(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let brands = open_fixture_library::brands();
        self.search_field(ui, brands.len());
        self.letter_chips(ui, &brands);
        self.brand_chips(ui, &brands);
        let has_query = !self.real_q.trim().is_empty();
        let own = self.own_matches();
        let from_library = match self.real_brand {
            Some(brand) if !has_query => open_fixture_library::of_brand(brand),
            _ => open_fixture_library::search(&self.real_q, 8),
        };
        let found: Vec<&CatalogueFixture> = own.iter().chain(from_library).collect();
        if has_query && found.is_empty() {
            ui.label(dim(tr(
                "Nothing found. Try the brand alone, or fewer words",
            )));
        }
        if let Some((real, mode_index)) = found_list(ui, engine, &found) {
            self.add_type = engine.add_real(real, mode_index);
            self.real_q.clear();
        }
    }

    /// Brand or model to search for; typing leaves the brand that was picked.
    fn search_field(&mut self, ui: &mut Ui, brand_count: usize) {
        ui.horizontal(|ui| {
            ui.label(dim(tr("Real fixtures")));
            let field = egui::TextEdit::singleline(&mut self.real_q)
                .hint_text(tr("Brand or model: robe spot, mac aura, chauvet par …"))
                .desired_width(360.0);
            if ui.add(field).changed() {
                self.real_brand = None;
            }
            ui.label(dim(format!(
                "{} fixtures, {} brands: Open Fixture Library",
                open_fixture_library::catalogue().len(),
                brand_count
            )));
        });
    }

    /// A to Z: only the letters that have brands.
    fn letter_chips(&mut self, ui: &mut Ui, brands: &[Brand]) {
        ui.horizontal_wrapped(|ui| {
            for letter in "#ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars() {
                if !brands.iter().any(|brand| starts_with(brand, letter)) {
                    continue;
                }
                let is_picked = self.real_letter == Some(letter);
                if chip(ui, letter.to_string(), is_picked, BRAND).clicked() {
                    self.real_letter = (!is_picked).then_some(letter);
                    self.real_brand = None;
                    self.real_q.clear();
                }
            }
        });
    }

    /// The brands of the picked letter, each with its number of fixtures.
    fn brand_chips(&mut self, ui: &mut Ui, brands: &[Brand]) {
        let Some(letter) = self.real_letter else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            for (brand, fixture_count) in brands.iter().filter(|brand| starts_with(brand, letter)) {
                let is_picked = self.real_brand == Some(*brand);
                if chip(
                    ui,
                    format!("{brand}  {fixture_count}"),
                    is_picked,
                    theme::GRP,
                )
                .clicked()
                {
                    self.real_brand = (!is_picked).then_some(*brand);
                    self.real_q.clear();
                }
            }
        });
    }

    /// The fixtures found online earlier that match what is typed; all of them when nothing
    /// is typed.
    fn own_matches(&self) -> Vec<CatalogueFixture> {
        let query = self.real_q.to_lowercase();
        self.more_reals
            .iter()
            .filter(|real| {
                let name = format!("{} {}", real.brand, real.model).to_lowercase();
                query.split_whitespace().all(|word| name.contains(word))
            })
            .cloned()
            .collect()
    }
}

fn starts_with(brand: &Brand, letter: char) -> bool {
    open_fixture_library::letter(brand.0) == letter
}

/// The found fixtures with a chip per DMX mode. Gives back the fixture and mode tapped.
fn found_list<'a>(
    ui: &mut Ui,
    engine: &Engine,
    found: &[&'a CatalogueFixture],
) -> Option<(&'a CatalogueFixture, usize)> {
    let mut picked = None;
    egui::ScrollArea::vertical()
        .id_salt("real")
        .max_height(260.0)
        .show(ui, |ui| {
            for real in found {
                ui.horizontal_wrapped(|ui| {
                    if let Some(mode_index) = found_line(ui, engine, real) {
                        picked = Some((*real, mode_index));
                    }
                });
            }
        });
    picked
}

/// Brand and model, the kind of fixture, and its first six DMX modes to tap.
fn found_line(ui: &mut Ui, engine: &Engine, real: &CatalogueFixture) -> Option<usize> {
    let kind = engine
        .show
        .fixture_type(&real.look)
        .map_or(String::new(), |fixture_type| fixture_type.name.clone());
    ui.label(RichText::new(format!("{} {}", real.brand, real.model)).color(INK));
    ui.label(dim(kind));
    if !real.wheel.is_empty() {
        ui.label(dim(tr("colour wheel")));
    }
    let mut tapped = None;
    for (mode_index, mode) in real.modes.iter().enumerate().take(6) {
        let (name, channels) = (&mode.0, mode.1);
        // "24ch" already says it; "Standard" gets its channel count.
        let label = if name.contains(&channels.to_string()) {
            name.clone()
        } else {
            format!("{name} · {channels} ch")
        };
        if chip(ui, label, false, BRAND)
            .on_hover_text(tr("Use this DMX mode"))
            .clicked()
        {
            tapped = Some(mode_index);
        }
    }
    tapped
}
