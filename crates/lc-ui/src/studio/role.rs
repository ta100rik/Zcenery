//! Who uses Studio (D185): a DJ, an event or festival maker, a venue's technician or a
//! lighting designer. Picked at first start and changed in the View menu. The role decides
//! the steps in the toolbar that lead to a finished show, where a show opens, and the
//! order of the project tree.

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, tx};
use lc_model::Show;

use super::problems::{Target, problems};
use crate::shell::store::Role;
use crate::{App, Dialog, Mode, View};
use lc_widgets::theme::{self, BRAND, CUE, DIM};

/// The roles, with what each one does, for the picker.
pub(crate) const ROLES: [(Role, &str, &str); 4] = [
    (
        Role::Dj,
        tx("DJ or artist"),
        tx("Your songs and your looks: start from a venue, then the scenes per song"),
    ),
    (
        Role::Event,
        tx("Event or festival maker"),
        tx("The night: the venue, the line-up with times, and a look per act"),
    ),
    (
        Role::Venue,
        tx("Venue technician"),
        tx("The rig: room, trusses, fixtures and the DMX patch, ready for every act"),
    ),
    (
        Role::Designer,
        tx("Lighting designer"),
        tx("Everything, from the rig to every scene"),
    ),
];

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

    /// Whether this step is done in `show`.
    pub(crate) fn done(self, show: &Show) -> bool {
        let songs = || show.lineup.artists.iter().flat_map(|artist| &artist.songs);
        match self {
            Self::Stage => !show.scenery.is_empty(),
            Self::Fixtures => !show.fixtures.is_empty(),
            Self::Patch => {
                !show.fixtures.is_empty()
                    && !problems(show).iter().any(|problem| {
                        problem.error && matches!(problem.target, Target::Fixture(_))
                    })
            }
            Self::Lineup => songs().next().is_some(),
            Self::Scenes => songs().next().is_some() && songs().all(|song| !song.scenes.is_empty()),
            Self::Check => problems(show).iter().all(|problem| !problem.error),
        }
    }
}

/// The steps of a role, in order. A DJ brings the scenes to a venue that exists; a venue's
/// technician makes the rig the acts play on.
pub(crate) fn steps(role: Role) -> &'static [Step] {
    match role {
        Role::Dj => &[Step::Stage, Step::Lineup, Step::Scenes, Step::Check],
        Role::Event => &[
            Step::Stage,
            Step::Fixtures,
            Step::Lineup,
            Step::Scenes,
            Step::Check,
        ],
        Role::Venue => &[Step::Stage, Step::Fixtures, Step::Patch, Step::Check],
        Role::Designer => &[
            Step::Stage,
            Step::Fixtures,
            Step::Patch,
            Step::Lineup,
            Step::Scenes,
            Step::Check,
        ],
    }
}

/// The first step that is not done yet: the one to do next.
pub(crate) fn next_step(role: Role, show: &Show) -> Option<Step> {
    steps(role).iter().copied().find(|step| !step.done(show))
}

/// Whether `step` is done for `role`: the check only once every step before it is.
pub(crate) fn done_for(role: Role, step: Step, show: &Show) -> bool {
    if step == Step::Check {
        next_step(role, show).is_none()
    } else {
        step.done(show)
    }
}

impl App {
    /// The role picker, at Studio's first start and from View › Role.
    pub(crate) fn role_ui(&mut self, ui: &mut Ui) {
        ui.heading(tr("Who are you?"));
        ui.label(theme::dim(tr(
            "Studio shows the steps that fit your work. You can change this in View › Role.",
        )));
        ui.add_space(8.0);
        for (role, name, about) in ROLES {
            let on = self.settings.role == Some(role);
            let button =
                egui::Button::new(RichText::new(format!("{}\n{}", tr(name), tr(about))).size(15.0))
                    .selected(on)
                    .min_size(egui::vec2(ui.available_width(), 56.0));
            if ui.add(button).clicked() {
                self.set_role(role);
            }
        }
    }

    pub(crate) fn set_role(&mut self, role: Role) {
        crate::shell::log::line(&format!("studio role {role:?}"));
        let first = self.settings.role.is_none();
        self.settings.role = Some(role);
        self.store.save_settings(&self.settings);
        // At first start the start screen comes next.
        self.dialog = first.then_some(Dialog::Welcome);
    }

    /// The steps in the toolbar: done in green, the next one lit; a click goes there.
    pub(crate) fn steps_bar(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let Some(role) = self.settings.role else {
            return;
        };
        let next = next_step(role, &engine.show);
        let mut go = None;
        for (index, step) in steps(role).iter().enumerate() {
            let done = done_for(role, *step, &engine.show);
            let text = format!(
                "{} {} {}",
                if done { "✓" } else { " " },
                index + 1,
                step.name()
            );
            let colour = if done {
                CUE
            } else if next == Some(*step) {
                BRAND
            } else {
                DIM
            };
            if theme::btn(ui, text, next == Some(*step), colour)
                .on_hover_text(tr("Go to this step"))
                .clicked()
            {
                go = Some(*step);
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

#[cfg(test)]
#[path = "../../tests/studio/role.rs"]
mod tests;
