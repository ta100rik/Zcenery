//! "Start from": every effect of the library and the operator's own, moving, to start again
//! from one that comes close.

use eframe::egui::{ScrollArea, Ui};
use lc_engine::{Engine, tr};
use lc_model::{Effect, effect_library};

use super::super::effects::effect_tile;

/// How big the menu is.
const WIDTH: f32 = 520.0;
const HEIGHT: f32 = 380.0;

/// The menu; the picked effect takes the place of the one in part `part_index`.
pub(super) fn menu(ui: &mut Ui, engine: &mut Engine, part_index: usize) {
    let menu = ui.menu_button(tr("Start from…"), |ui| {
        ui.set_width(WIDTH);
        let area = ScrollArea::vertical().max_height(HEIGHT);
        area.show(ui, |ui| tiles(ui, engine, part_index)).inner
    });
    if let Some(picked) = menu.inner.flatten() {
        engine.start_from(part_index, &picked);
    }
}

fn tiles(ui: &mut Ui, engine: &Engine, part_index: usize) -> Option<Effect> {
    let lights = &engine.effect_of(part_index)?.ids;
    let library = effect_library().into_iter();
    let library = library.map(|(name, effect)| (name.to_owned(), effect, false));
    let own = engine.show.presets.iter();
    let own = own.map(|preset| (preset.name.clone(), preset.fx.clone(), true));
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        for (name, effect, is_own) in own.chain(library) {
            let has_steps = effect.in_steps(lights.len()).is_some();
            if !has_steps || engine.effect_fits(&effect, lights) == 0 {
                continue;
            }
            if effect_tile(ui, &name, &effect, engine.now, true, is_own).clicked() {
                picked = Some(effect);
                ui.close();
            }
        }
    });
    picked
}
