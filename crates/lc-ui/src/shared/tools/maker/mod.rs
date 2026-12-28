//! The effect maker. Pick lights, then say step by step what they do: a position, a colour, a
//! brightness or a zoom. Between two steps stands how the lights go from one to the other.
//! A step that is open stands still on stage, so the operator sees what they make; Play lets
//! the effect run.

mod aim;
mod change;
mod options;
mod run;
mod steps;

use eframe::egui::{RichText, Ui};
use lc_engine::{BeatOf, Engine, Named, tr};
use lc_model::{Effect, Ingredient};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BRAND, CUE, DIM, FX, INK, PROG, SEL};

use super::rhythm::{beats_stepper, follow_button, own_tap};
use crate::App;

/// The effect that is being made, and what is open of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Maker {
    part_index: usize,
    open: Open,
    genre: Ingredient,
    /// The effect runs; else the open step stands still on stage.
    is_playing: bool,
}

/// What the operator changes now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Open {
    Step(usize),
    /// How the lights get to this step.
    ChangeTo(usize),
}

impl Maker {
    fn open_step(&mut self, index: usize) {
        self.open = Open::Step(index);
        self.is_playing = false;
    }

    /// A change only shows while the effect runs.
    fn open_change_to(&mut self, index: usize) {
        self.open = Open::ChangeTo(index);
        self.is_playing = true;
    }

    /// The step the open thing is about.
    const fn step(&self) -> usize {
        match self.open {
            Open::Step(index) | Open::ChangeTo(index) => index,
        }
    }

    /// Undo can take steps away: what is open stays one there is.
    fn stay_within(&mut self, count: usize) {
        if self.step() >= count {
            self.open = Open::Step(count.saturating_sub(1));
        }
    }
}

/// What the buttons of the maker ask for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asked {
    Done,
    KeepEffect,
    KeepPosition,
    Stop,
}

/// From this width how the effect runs stands beside its steps.
const SIDE_BY_SIDE: f32 = 900.0;
/// How wide the options of a step are when they stand beside how the effect runs.
const OPTIONS_WIDTH: f32 = 500.0;

impl App {
    /// "Make your own effect": starts one on the selection.
    pub(crate) fn make_effect_button(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let tip = tr("Step by step: positions, colours and brightness");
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
        let Some(part_index) = part_index else {
            return;
        };
        engine.open_effect(part_index);
        if let Some(effect) = engine.effect_of(part_index) {
            self.maker = Some(Maker {
                part_index,
                open: Open::Step(0),
                genre: first_genre(engine, effect),
                is_playing: false,
            });
        }
    }

    /// The maker, while an effect is being made. False when there is none.
    pub(crate) fn effect_maker(&mut self, ui: &mut Ui, engine: &mut Engine) -> bool {
        let Some(mut maker) = self.maker.take() else {
            return false;
        };
        let part_index = maker.part_index;
        if engine.effect_of(part_index).is_none() {
            // Stopped, undone, or another scene is open.
            return false;
        }
        let mut asked = top_row(ui, engine, &mut maker);
        if let Some(before) = engine.effect_of(part_index).cloned() {
            let mut effect = before.clone();
            asked = page(ui, engine, &mut effect, &mut maker).or(asked);
            if effect != before {
                engine.change_effect(part_index, effect);
            }
        }
        stand_still_or_play(ui, engine, maker);
        self.maker = Some(maker);
        if let Some(asked) = asked {
            self.do_what_is_asked(asked, maker, engine);
        }
        true
    }

    fn do_what_is_asked(&mut self, asked: Asked, maker: Maker, engine: &mut Engine) {
        match asked {
            Asked::Done => self.maker = None,
            Asked::KeepEffect => {
                if let Some(preset) = engine.keep_effect(maker.part_index) {
                    self.open_rename(Named::Preset(preset), engine);
                }
            }
            Asked::KeepPosition => {
                let effect = engine.effect_of(maker.part_index);
                let aims = effect.map(|effect| engine.step_aims(effect, maker.step()));
                if let Some(position) = aims.and_then(|aims| engine.keep_position(aims)) {
                    self.open_rename(Named::Palette(position), engine);
                }
            }
            Asked::Stop => {
                self.maker = None;
                engine.stop_effect(maker.part_index);
            }
        }
    }
}

/// The genre to start with: what the effect moves most, else what stands out most of what its
/// lights can do.
fn first_genre(engine: &Engine, effect: &Effect) -> Ingredient {
    const MOST_STRIKING_FIRST: [Ingredient; 3] =
        [Ingredient::Movement, Ingredient::Colour, Ingredient::Zoom];
    let can = engine.ingredients_of(&effect.ids);
    let used = MOST_STRIKING_FIRST.into_iter().find(|one| effect.has(*one));
    let possible = MOST_STRIKING_FIRST
        .into_iter()
        .find(|one| can.contains(one));
    used.or(possible).unwrap_or(Ingredient::Brightness)
}

fn stand_still_or_play(ui: &Ui, engine: &mut Engine, maker: Maker) {
    if maker.is_playing {
        engine.play_steps();
        return;
    }
    engine.hold_step(maker.part_index, maker.step());
    // A step only stands still while the screen keeps asking.
    let soon = std::time::Duration::from_millis(200);
    ui.ctx().request_repaint_after(soon);
}

/// Play, the rhythm, and the end buttons.
fn top_row(ui: &mut Ui, engine: &mut Engine, maker: &mut Maker) -> Option<Asked> {
    let part_index = maker.part_index;
    let of = BeatOf::Effect(part_index);
    let row = ui.horizontal_wrapped(|ui| {
        play_button(ui, maker);
        own_tap(ui, engine, of);
        beats_stepper(ui, engine, part_index);
        if engine.beat_of(of).own {
            follow_button(ui, engine, of);
        }
        end_buttons(ui)
    });
    row.inner
}

/// Play the effect, or let the open step stand still.
fn play_button(ui: &mut Ui, maker: &mut Maker) {
    let (icon, name, tip) = if maker.is_playing {
        (
            Icon::Stop,
            tr("Stand still"),
            tr("Shows one step on the stage"),
        )
    } else {
        (Icon::Go, tr("Play"), tr("Runs the effect on the stage"))
    };
    if icons::tab(ui, icon, name, !maker.is_playing, CUE)
        .on_hover_text(tip)
        .clicked()
    {
        maker.is_playing = !maker.is_playing;
    }
}

/// Keeping it, stopping it, and done.
fn end_buttons(ui: &mut Ui) -> Option<Asked> {
    let mut asked = None;
    let tip = tr("Keeps this effect in My presets, to use in every scene of this show");
    if icons::tab(ui, Icon::Store, tr("Keep as my preset"), false, BRAND)
        .on_hover_text(tip)
        .clicked()
    {
        asked = Some(Asked::KeepEffect);
    }
    if icons::button(ui, Icon::Delete, tr("Throw this effect away"), false, PROG).clicked() {
        asked = Some(Asked::Stop);
    }
    if icons::tab(ui, Icon::Check, tr("Done"), true, CUE).clicked() {
        asked = Some(Asked::Done);
    }
    asked
}

fn page(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) -> Option<Asked> {
    if effect.steps.is_empty() {
        maker.is_playing = true;
        ui.label(theme::dim(tr(
            "This effect makes up its own values, so it has no steps. You can still change how it runs.",
        )));
        run::over_the_lights(ui, effect);
        return None;
    }
    maker.stay_within(effect.steps.len());
    ui.add_space(2.0);
    steps::row(ui, engine, effect, maker);
    maker.stay_within(effect.steps.len());
    ui.add_space(6.0);
    if ui.available_width() < SIDE_BY_SIDE {
        let asked = open_panel(ui, engine, effect, maker);
        run::over_the_lights(ui, effect);
        return asked;
    }
    let columns = ui.horizontal_top(|ui| {
        let left = ui.vertical(|ui| {
            ui.set_width(OPTIONS_WIDTH);
            open_panel(ui, engine, effect, maker)
        });
        ui.vertical(|ui| {
            heading(ui, tr("How the lights follow each other"));
            run::over_the_lights(ui, effect);
        });
        left.inner
    });
    columns.inner
}

/// The options of the open step, or how the lights get to it.
fn open_panel(
    ui: &mut Ui,
    engine: &Engine,
    effect: &mut Effect,
    maker: &mut Maker,
) -> Option<Asked> {
    match maker.open {
        Open::Step(index) => options::show(ui, engine, effect, index, &mut maker.genre),
        Open::ChangeTo(index) => {
            change::show(ui, effect, index);
            None
        }
    }
}

fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(theme::head(16.0)).color(INK));
}

/// A row's name, in a fixed width so the controls line up.
fn label(ui: &mut Ui, text: &str) {
    let text = eframe::egui::Label::new(RichText::new(text).color(DIM));
    ui.add_sized([96.0, 32.0], text);
}

#[cfg(test)]
#[path = "../../../../tests/shared/tools/maker/mod.rs"]
mod tests;
