//! The effect maker: an effect as a row of steps. Each step is a look (brightness, colour,
//! movement, zoom), and the effect goes from one to the next over the lights. It plays on
//! stage while it is made, and can be kept as the operator's own preset.

mod path;
mod run;
mod steps;

use eframe::egui::{RichText, Ui, Vec2};
use lc_engine::{BeatOf, Engine, Named, tr};
use lc_model::Effect;
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BRAND, CUE, DIM, FX, INK, PROG, SEL};

use super::rhythm::{beats_stepper, follow_button, own_tap};
use crate::App;

/// The effect that is being made: its part of the programmer, and the step that is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Maker {
    part_index: usize,
    step: usize,
}

/// What the buttons of the maker ask for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asked {
    Done,
    Keep,
    Stop,
}

/// From this width the steps stand beside how the effect runs.
const SIDE_BY_SIDE: f32 = 900.0;
/// How wide the look of a step is when it stands beside how the effect runs.
const LOOK_WIDTH: f32 = 500.0;

impl App {
    /// "Make your own effect": starts one on the selection.
    pub(crate) fn make_effect_button(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let tip = tr("Build an effect from steps: colours, brightness and movement");
        let has_lights = !engine.programmer.selection.is_empty();
        ui.horizontal(|ui| {
            let button =
                |ui: &mut Ui| icons::tab(ui, Icon::Add, tr("Make your own effect"), true, FX);
            if ui.add_enabled_ui(has_lights, button).inner.clicked() {
                let part_index = engine.new_effect();
                self.change_effect(part_index, engine);
            }
            if has_lights {
                ui.label(theme::dim(tip));
            } else {
                ui.label(RichText::new(tr("Select fixtures first")).color(SEL));
            }
        });
        ui.add_space(6.0);
    }

    /// Opens the effect of this part in the maker.
    pub(crate) fn change_effect(&mut self, part_index: Option<usize>, engine: &mut Engine) {
        if let Some(part_index) = part_index {
            engine.open_effect(part_index);
            self.maker = Some(Maker {
                part_index,
                step: 0,
            });
        }
    }

    /// The maker, while an effect is being made. False when there is none.
    pub(crate) fn effect_maker(&mut self, ui: &mut Ui, engine: &mut Engine) -> bool {
        let Some(mut maker) = self.maker else {
            return false;
        };
        if engine.effect_of(maker.part_index).is_none() {
            // Stopped, undone, or another scene is open.
            self.maker = None;
            return false;
        }
        rhythm_row(ui, engine, maker.part_index);
        let mut asked = None;
        if let Some(before) = engine.effect_of(maker.part_index).cloned() {
            let mut effect = before.clone();
            asked = page(ui, engine, &mut effect, &mut maker);
            if effect != before {
                engine.change_effect(maker.part_index, effect);
            }
        }
        self.maker = Some(maker);
        if let Some(asked) = asked {
            self.do_what_is_asked(asked, maker.part_index, engine);
        }
        true
    }

    fn do_what_is_asked(&mut self, asked: Asked, part_index: usize, engine: &mut Engine) {
        match asked {
            Asked::Done => self.maker = None,
            Asked::Keep => {
                if let Some(preset) = engine.keep_effect(part_index) {
                    self.open_rename(Named::Preset(preset), engine);
                }
            }
            Asked::Stop => {
                self.maker = None;
                engine.stop_effect(part_index);
            }
        }
    }
}

/// The lights as they go now, and the rhythm.
fn rhythm_row(ui: &mut Ui, engine: &mut Engine, part_index: usize) {
    ui.horizontal_wrapped(|ui| {
        heading(ui, tr("Your own effect"));
        lights_now(ui, engine, part_index);
        own_tap(ui, engine, BeatOf::Effect(part_index));
        beats_stepper(ui, engine, part_index);
        follow_button(ui, engine, BeatOf::Effect(part_index));
    });
    ui.add_space(4.0);
}

/// Done, keeping it, and stopping it: after the steps.
fn end_buttons(ui: &mut Ui) -> Option<Asked> {
    let mut asked = None;
    let tip = tr("Keeps this effect in My presets, to use in every scene of this show");
    if icons::tab(ui, Icon::Store, tr("Keep as my preset"), false, BRAND)
        .on_hover_text(tip)
        .clicked()
    {
        asked = Some(Asked::Keep);
    }
    if icons::button(ui, Icon::Stop, tr("Stop it"), false, PROG).clicked() {
        asked = Some(Asked::Stop);
    }
    if icons::tab(ui, Icon::Check, tr("Done"), true, CUE).clicked() {
        asked = Some(Asked::Done);
    }
    asked
}

/// The effect on its first lights, moving as on stage.
fn lights_now(ui: &mut Ui, engine: &Engine, part_index: usize) {
    const LIGHT: f32 = 22.0;
    const MOST_LIGHTS: usize = 8;
    let Some(effect) = engine.effect_of(part_index) else {
        return;
    };
    let lights = effect.ids.iter().take(MOST_LIGHTS);
    let look: Vec<_> = lights
        .filter_map(|id| engine.output.fixtures.get(id).copied())
        .collect();
    let size = Vec2::new(theme::mini_width(&look, LIGHT), 44.0);
    let (rect, _) = ui.allocate_exact_size(size, eframe::egui::Sense::hover());
    theme::mini_at(ui.painter(), rect.left_center(), &look, LIGHT);
}

fn page(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) -> Option<Asked> {
    if effect.steps.is_empty() {
        ui.label(theme::dim(tr(
            "This effect makes up its own values, so it has no steps. You can still change how it runs.",
        )));
        run::over_the_lights(ui, effect);
        return ui.horizontal(end_buttons).inner;
    }
    let asked = ui
        .horizontal_wrapped(|ui| {
            steps::row(ui, engine, effect, maker);
            ui.add_space(12.0);
            end_buttons(ui)
        })
        .inner;
    ui.add_space(6.0);
    if ui.available_width() < SIDE_BY_SIDE {
        steps::look(ui, engine, effect, maker.step);
        steps::length_row(ui, effect, maker.step);
        run::over_the_lights(ui, effect);
        return asked;
    }
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(LOOK_WIDTH);
            steps::look(ui, engine, effect, maker.step);
        });
        ui.vertical(|ui| {
            steps::length_row(ui, effect, maker.step);
            run::over_the_lights(ui, effect);
        });
    });
    asked
}

fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(theme::head(16.0)).color(INK));
}

/// A row's name, in a fixed width so the controls line up.
fn label(ui: &mut Ui, text: &str) {
    let text = eframe::egui::Label::new(RichText::new(text).color(DIM));
    ui.add_sized([96.0, 32.0], text);
}
