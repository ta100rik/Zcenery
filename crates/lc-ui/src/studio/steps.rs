//! The steps to a finished show (D185), in Studio's toolbar as a checklist: done in green,
//! the next one lit, a click goes there. The same steps for everyone (Zyad, 24 Dec 2026:
//! the role question at first start is gone).

use eframe::egui::{Rect, Ui, Vec2};
use lc_engine::{Engine, tr};
use lc_model::Show;

use super::problems::{Target, problems};
use crate::{App, Mode, View};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{BG, BRAND, CUE, DIM};

/// A step towards a finished show, shown in the toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// The room and its trusses or scenery.
    Stage,
    Fixtures,
    /// No two fixtures on the same DMX channels.
    Patch,
    /// Artists with their songs.
    Lineup,
    /// Every song has scenes.
    Scenes,
    /// No errors in the Problems list.
    Check,
}

impl Step {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Stage => tr("Stage"),
            Self::Fixtures => tr("Fixtures"),
            Self::Patch => tr("DMX patch"),
            Self::Lineup => tr("Line-up"),
            Self::Scenes => tr("Scenes"),
            Self::Check => tr("Check"),
        }
    }

    const fn icon(self) -> Icon {
        match self {
            Self::Stage => Icon::Truss,
            Self::Fixtures => Icon::Lights,
            Self::Patch => Icon::Dmx,
            Self::Lineup => Icon::Artist,
            Self::Scenes => Icon::Scene,
            Self::Check => Icon::Eye,
        }
    }
}

/// The steps, in order: the rig first, then the line-up and its scenes, then the check.
pub(crate) const STEPS: [Step; 6] = [
    Step::Stage,
    Step::Fixtures,
    Step::Patch,
    Step::Lineup,
    Step::Scenes,
    Step::Check,
];

/// How far a show is.
pub(crate) struct Progress {
    done: [bool; STEPS.len()],
}

impl Progress {
    /// Looks the show through once, for all steps together.
    pub(crate) fn of(show: &Show) -> Self {
        let songs = || show.lineup.artists.iter().flat_map(|artist| &artist.songs);
        let errors: Vec<_> = problems(show).into_iter().filter(|it| it.error).collect();
        let has_fixture_errors = errors
            .iter()
            .any(|problem| matches!(problem.target, Target::Fixture(_)));
        let is_done = |step| match step {
            Step::Stage => !show.scenery.is_empty(),
            Step::Fixtures => !show.fixtures.is_empty(),
            Step::Patch => !show.fixtures.is_empty() && !has_fixture_errors,
            Step::Lineup => songs().next().is_some(),
            Step::Scenes => songs().next().is_some() && songs().all(|song| !song.scenes.is_empty()),
            Step::Check => errors.is_empty(),
        };
        Self {
            done: STEPS.map(is_done),
        }
    }

    /// The first step that is not done yet: the one to do next.
    pub(crate) fn next(&self) -> Option<Step> {
        let next = self.done.iter().position(|is_done| !is_done)?;
        Some(STEPS[next])
    }

    /// Whether `step` is done: the check only once every step before it is.
    pub(crate) fn is_done(&self, step: Step) -> bool {
        if step == Step::Check {
            self.next().is_none()
        } else {
            self.done[step as usize]
        }
    }
}

impl App {
    /// The steps in the toolbar: done in green, the next one lit; a click goes there.
    /// Only their icons where the names don't fit.
    pub(crate) fn steps_bar(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let progress = Progress::of(&engine.show);
        let next = progress.next();
        let has_room_for_names = names_width(ui) <= ui.available_width();
        let mut go = None;
        for step in STEPS {
            let is_done = progress.is_done(step);
            let is_next = next == Some(step);
            let colour = if is_done {
                CUE
            } else if is_next {
                BRAND
            } else {
                DIM
            };
            let button = if has_room_for_names {
                icons::tab(ui, step.icon(), step.name(), is_next, colour)
                    .on_hover_text(tr("Go to this step"))
            } else {
                icons::button(ui, step.icon(), step.name(), is_next, colour)
            };
            if is_done {
                paint_done_mark(ui, button.rect);
            }
            if button.clicked() {
                go = Some(step);
            }
        }
        if let Some(step) = go {
            self.go_step(engine, step);
        }
    }

    pub(crate) fn go_step(&mut self, engine: &mut Engine, step: Step) {
        let mode = match step {
            Step::Stage | Step::Fixtures | Step::Patch => Mode::Scenery,
            Step::Lineup | Step::Scenes | Step::Check => Mode::Build,
        };
        if self.mode != mode && step != Step::Check {
            self.set_mode(mode, engine);
        }
        match step {
            Step::Stage => {
                self.view = View::Stage;
                self.scenery_step = crate::shared::screen2::SceneryStep::Pieces;
            }
            Step::Fixtures => {
                self.view = View::Stage;
                self.scenery_step = crate::shared::screen2::SceneryStep::Fixtures;
            }
            Step::Patch => self.view = View::Fixtures,
            Step::Lineup => self.go(engine, Target::Lineup),
            Step::Scenes => {
                let empty = problems(&engine.show)
                    .into_iter()
                    .find(|problem| matches!(problem.target, Target::Song(..)));
                self.go(
                    engine,
                    empty.map_or(Target::Lineup, |problem| problem.target),
                );
            }
            Step::Check => self.show_problems(true),
        }
    }
}

/// How wide all steps are together with their names.
fn names_width(ui: &Ui) -> f32 {
    let gaps = ui.spacing().item_spacing.x * (STEPS.len() - 1) as f32;
    let names: f32 = STEPS
        .map(|step| icons::tab_width(ui, step.name()))
        .iter()
        .sum();
    names + gaps
}

/// A small green tick on the corner of a step that is done.
fn paint_done_mark(ui: &Ui, button: Rect) {
    let corner = button.right_top() + Vec2::new(-5.0, 5.0);
    ui.painter().circle_filled(corner, 7.0, CUE);
    icons::paint(ui, corner, 4.0, Icon::Check, BG);
}

#[cfg(test)]
#[path = "../../tests/studio/steps.rs"]
mod tests;
