//! Effects, all on screen 2 (the operation screen): select fixtures, pick a kind, tap a preset.
//! The new effect runs at once and opens below the presets, ready to change or keep as your own.

use eframe::egui::{self, Color32, RichText, Sense, Stroke, Ui, Vec2};
use lc_engine::tr;
use lc_engine::{Engine, Named};
use lc_model::{Attribute, Effect, EffectKind, effect_library};

use crate::{App, FxTab};
use lc_widgets::icons;
use lc_widgets::theme::{self, BRAND, DIM, FX, INK, LINE, PROG, btn, dim};

impl App {
    /// The Effects page of Build mode. Returns a preset to rename or delete (tap and hold).
    pub(crate) fn effect_blocks(
        &mut self,
        ui: &mut Ui,
        engine: &mut Engine,
        ids: &[u32],
    ) -> Option<Named> {
        // 1. The kind of effect, each with its picture; Tap (D157) sets their tempo.
        ui.horizontal_wrapped(|ui| {
            crate::shared::tools::beat::tap(ui, engine, egui::Vec2::new(120.0, 52.0));
            let mut tabs = vec![(FxTab::All, tr("All"), None)];
            tabs.extend(
                EffectKind::ALL.map(|kind| (FxTab::Kind(kind), kind.name(), Some(kind.attr()))),
            );
            tabs.push((FxTab::Mine, tr("My presets"), None));
            for (tab, n, attr) in tabs {
                if kind_chip(ui, n, attr, self.fxtab == tab).clicked() {
                    self.fxtab = tab;
                }
            }
        });
        ui.add_space(6.0);

        // 2. The presets of that kind, moving as they would on stage. Dim when the selection can't do it.
        let mut list: Vec<(Option<usize>, String, Effect)> = match self.fxtab {
            FxTab::Mine => engine
                .show
                .presets
                .iter()
                .enumerate()
                .map(|(index, preset)| (Some(index), preset.name.clone(), preset.fx.clone()))
                .collect(),
            tab => effect_library()
                .into_iter()
                .filter(|(_, effect)| tab == FxTab::All || tab == FxTab::Kind(effect.kind()))
                .map(|(n, effect)| (None, n.to_owned(), effect))
                .collect(),
        };
        if self.fxtab == FxTab::All {
            list.extend(
                engine
                    .show
                    .presets
                    .iter()
                    .enumerate()
                    .map(|(index, preset)| (Some(index), preset.name.clone(), preset.fx.clone())),
            );
        }
        let mut ren = None;
        ui.horizontal_wrapped(|ui| {
            if list.is_empty() {
                ui.label(dim(tr("No presets of your own yet.")));
            }
            for (mine, name, fx) in &list {
                let fits = ids.is_empty() || engine.effect_fits(fx, ids) > 0;
                let tile = effect_tile(ui, name, fx, engine.now, fits, mine.is_some());
                // Straight into the programmer: on stage at once, Save scene keeps it (D120).
                if tile.clicked() {
                    engine.programmer_effect(name, fx, ids);
                }
                if let Some(index) = mine
                    && (tile.secondary_clicked() || tile.long_touched())
                {
                    ren = Some(Named::Preset(*index));
                }
            }
        });

        // 3. What the programmer runs now (D99): Stop takes any of them out.
        let running = engine.effects_now();
        section(ui, tr("Running now"));
        ui.horizontal_wrapped(|ui| {
            if running.is_empty() {
                ui.label(dim(tr(
                    "Nothing runs. Select fixtures, then tap an effect above.",
                )));
            }
            for effect in &running {
                let text = format!("{} · {}", effect.name, effect.on);
                btn(ui, text, true, FX)
                    .on_hover_text(tr("In the scene being made: Store keeps it"));
                if btn(ui, tr("Stop"), false, PROG)
                    .on_hover_text(tr("Stop it"))
                    .clicked()
                {
                    engine.stop_effect(effect.part_index);
                }
                ui.add_space(8.0);
            }
            if running.len() > 1 && btn(ui, tr("All effects off"), false, PROG).clicked() {
                engine.all_effects_off();
            }
        });

        ren
    }
}

fn section(ui: &mut Ui, name: &str) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(4.0, 16.0), Sense::hover());
        ui.painter().rect_filled(rect, 2.0, FX);
        ui.label(RichText::new(name).color(DIM));
    });
}

/// A kind of effect: its picture and name, lit when chosen.
fn kind_chip(ui: &mut Ui, name: &str, attr: Option<Attribute>, on: bool) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(name.to_owned(), theme::head(14.0), INK);
    let pic = if attr.is_some() { 24.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(galley.size().x + pic + 28.0, 40.0),
        Sense::click(),
    );
    let painter = ui.painter();
    painter.rect(
        rect,
        20.0,
        if on { FX } else { theme::PANEL2 },
        Stroke::new(1.0, if on { FX } else { LINE }),
        egui::StrokeKind::Inside,
    );
    let col = if on { theme::BG } else { INK };
    if let Some(attr) = attr {
        let at = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 24.0, rect.center().y),
            Vec2::splat(18.0),
        );
        icons::draw(ui, at, icons::attr(attr), col);
    }
    ui.painter().galley(
        egui::pos2(
            rect.left() + 14.0 + pic,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        col,
    );
    resp
}

/// A preset: its kind's picture, the wave it makes on a row of lights, and its name.
fn effect_tile(
    ui: &mut Ui,
    name: &str,
    fx: &Effect,
    now: f64,
    fits: bool,
    mine: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(120.0, 84.0), Sense::click());
    let painter = ui.painter();
    let fill = if resp.hovered() && fits {
        theme::KEYHI
    } else {
        theme::PANEL2
    };
    painter.rect(
        rect,
        10.0,
        fill,
        Stroke::new(1.0, if mine { BRAND } else { LINE }),
        egui::StrokeKind::Inside,
    );
    let tint = if fits { FX } else { DIM };
    let icon = egui::Rect::from_min_size(rect.left_top() + Vec2::new(8.0, 8.0), Vec2::splat(16.0));
    icons::draw(ui, icon, icons::attr(fx.attr), tint);
    let look = Engine::effect_look(fx, now);
    let w = theme::mini_width(&look, 9.0);
    theme::mini_at(
        ui.painter(),
        egui::pos2(rect.center().x - w / 2.0, rect.top() + 32.0),
        &look,
        9.0,
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.bottom() - 10.0),
        egui::Align2::CENTER_BOTTOM,
        name,
        egui::FontId::proportional(13.0),
        if fits { INK } else { DIM },
    );
    if !fits {
        ui.painter()
            .rect_filled(rect, 10.0, Color32::from_black_alpha(90));
    }
    let tip = match (fits, mine) {
        (false, _) => format!(
            "{} effect: the selected fixtures can't do this",
            fx.kind().name()
        ),
        (true, true) => format!(
            "{} effect, your own. Tap and hold to rename or delete",
            fx.kind().name()
        ),
        (true, false) => format!("{} effect", fx.kind().name()),
    };
    resp.on_hover_text(tip)
}
