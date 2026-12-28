//! The effect maker: an effect as steps on a timeline. Each step is a look (brightness,
//! colour, movement, zoom), and the effect goes from one to the next over the lights. It plays on
//! stage while it is made, and can be kept as the operator's own preset.

mod path;
mod run;
mod start;
mod steps;
mod timeline;

use eframe::egui::{RichText, Ui, Vec2};
use lc_engine::{BeatOf, Engine, Named, tr};
use lc_model::Effect;
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BRAND, CUE, DIM, FX, PROG, SEL};

use super::rhythm::{beats_stepper, follow_button, own_tap};
use crate::App;

/// The effect that is being made: its part of the programmer, and the step that is open.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Maker {
    part_index: usize,
    step: usize,
    grab: Grab,
    /// True when the next drag on the movement pad draws a path.
    is_drawing: bool,
}

/// What a finger holds while it drags.
#[derive(Clone, Debug, Default, PartialEq)]
enum Grab {
    #[default]
    Nothing,
    /// The edge after this step on the timeline.
    Edge(usize),
    /// The open step on the timeline.
    Block,
    /// The brightness on the timeline.
    Curve,
    /// The point of this step on the movement pad.
    Point(usize),
    WholePath,
    /// The path so far, in degrees of pan and tilt.
    Drawing(Vec<(f64, f64)>),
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
                grab: Grab::Nothing,
                is_drawing: false,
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
        let asked = top_row(ui, engine, part_index);
        if let Some(before) = engine.effect_of(part_index).cloned() {
            let mut effect = before.clone();
            page(ui, engine, &mut effect, &mut maker);
            if effect != before {
                engine.change_effect(part_index, effect);
            }
        }
        self.maker = Some(maker);
        if let Some(asked) = asked {
            self.do_what_is_asked(asked, part_index, engine);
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

/// The lights as they go now, the rhythm, another start, and the end buttons.
fn top_row(ui: &mut Ui, engine: &mut Engine, part_index: usize) -> Option<Asked> {
    let of = BeatOf::Effect(part_index);
    let asked = ui.horizontal_wrapped(|ui| {
        lights_now(ui, engine, part_index);
        own_tap(ui, engine, of);
        beats_stepper(ui, engine, part_index);
        if engine.beat_of(of).own {
            follow_button(ui, engine, of);
        }
        start::menu(ui, engine, part_index);
        end_buttons(ui)
    });
    ui.add_space(2.0);
    asked.inner
}

/// Keeping it, stopping it, and done.
fn end_buttons(ui: &mut Ui) -> Option<Asked> {
    let mut asked = None;
    let tip = tr("Keeps this effect in My presets, to use in every scene of this show");
    if icons::tab(ui, Icon::Store, tr("Keep"), false, BRAND)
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

fn page(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) {
    if effect.steps.is_empty() {
        ui.label(theme::dim(tr(
            "This effect makes up its own values, so it has no steps. You can still change how it runs.",
        )));
        run::over_the_lights(ui, effect);
        return;
    }
    let last = effect.steps.len() - 1;
    maker.step = maker.step.min(last);
    if matches!(maker.grab, Grab::Point(index) if index > last) {
        // Undo took the step away during a drag.
        maker.grab = Grab::Nothing;
    }
    timeline::show(ui, engine, effect, maker);
    ui.add_space(4.0);
    if ui.available_width() < SIDE_BY_SIDE {
        steps::look(ui, engine, effect, maker);
        controls(ui, engine, effect, maker);
        return;
    }
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(LOOK_WIDTH);
            steps::look(ui, engine, effect, maker);
        });
        ui.vertical(|ui| controls(ui, engine, effect, maker));
    });
}

/// The buttons for the steps, and how the effect runs over the lights.
fn controls(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) {
    steps::step_buttons(ui, engine, effect, maker);
    run::over_the_lights(ui, effect);
    steps::zoom_row(ui, effect, maker.step);
}

/// A row's name, in a fixed width so the controls line up.
fn label(ui: &mut Ui, text: &str) {
    let text = eframe::egui::Label::new(RichText::new(text).color(DIM));
    ui.add_sized([96.0, 32.0], text);
}
