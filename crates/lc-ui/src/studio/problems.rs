//! The Problems panel (D181): what to fix before the show goes on a USB stick, like the
//! problems list of a programming tool. Each one can be clicked to go where it is.

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_model::Show;

use crate::{App, Mode, View};
use lc_widgets::theme::{AMBER, CUE, PROG};

/// Where a problem is, to go there with a click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Scenery,
    Fixture(u32),
    Lineup,
    Artist(usize),
    Song(usize, usize),
    /// A scene of a song (Ctrl+K, D189).
    Scene(usize, usize, usize),
    /// The Power & DMX plan (D183).
    Power,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Problem {
    pub text: String,
    /// An error stops the show working on the console; the rest is a warning.
    pub error: bool,
    pub target: Target,
}

/// Everything in `show` to fix or check before the show, errors first.
pub(crate) fn problems(show: &Show) -> Vec<Problem> {
    let mut out = vec![];
    if show.fixtures.is_empty() {
        out.push(Problem {
            text: tr("No fixtures yet: hang them in Scenery").to_owned(),
            error: false,
            target: Target::Scenery,
        });
    }
    for fixture in &show.fixtures {
        let footprint = show.footprint(fixture);
        if u32::from(fixture.addr) + u32::from(footprint) - 1 > 512 {
            out.push(Problem {
                text: trf(
                    "{} runs past channel 512 of universe {}",
                    &[&fixture.name, &fixture.universe],
                ),
                error: true,
                target: Target::Fixture(fixture.id),
            });
        }
        if let Some(other) = show.clash(Some(fixture.id), fixture.universe, fixture.addr, footprint)
            && other.id > fixture.id
        {
            out.push(Problem {
                text: trf(
                    "{} and {} share DMX channels (universe {}, address {})",
                    &[&fixture.name, &other.name, &fixture.universe, &fixture.addr],
                ),
                error: true,
                target: Target::Fixture(fixture.id),
            });
        }
    }
    out.extend(power_problems(show));
    let artists = &show.lineup.artists;
    if artists.is_empty() {
        out.push(Problem {
            text: tr("The line-up has no artists yet").to_owned(),
            error: false,
            target: Target::Lineup,
        });
    }
    for (artist_index, artist) in artists.iter().enumerate() {
        if artist.songs.is_empty() {
            out.push(Problem {
                text: trf("{} has no songs yet", &[&artist.name]),
                error: false,
                target: Target::Artist(artist_index),
            });
        }
        for (song_index, song) in artist.songs.iter().enumerate() {
            if song.scenes.is_empty() {
                out.push(Problem {
                    text: trf(
                        "{}: song \"{}\" has no scenes yet",
                        &[&artist.name, &song.name],
                    ),
                    error: false,
                    target: Target::Song(artist_index, song_index),
                });
            }
        }
    }
    out.sort_by_key(|problem| !problem.error);
    out
}

/// Circuits that trip or come close at full (SCRUM-53), and a rig too big for one supply.
/// Warnings, not errors: the plan works with every fixture at full and some watts are
/// typical figures, but the operator should look before the show.
fn power_problems(show: &Show) -> Vec<Problem> {
    let plan = lc_engine::power_plan(show);
    let mut out = vec![];
    for circuit in &plan.circuits {
        let share = circuit.share();
        let amps = format!("{:.1}", circuit.amps);
        let text = if share > 1.0 {
            trf(
                "Circuit {}: {} A at full on a {} A breaker, it trips: move fixtures or use a bigger breaker",
                &[&circuit.name, &amps, &circuit.breaker],
            )
        } else if share > lc_engine::SAFE {
            trf(
                "Circuit {}: {} A at full on a {} A breaker, over 80 %: close to tripping",
                &[&circuit.name, &amps, &circuit.breaker],
            )
        } else {
            continue;
        };
        out.push(Problem {
            text,
            error: false,
            target: Target::Power,
        });
    }
    if plan.supply == lc_engine::Supply::TooMuch {
        out.push(Problem {
            text: plan.supply.text(plan.volts),
            error: false,
            target: Target::Power,
        });
    }
    out
}

impl App {
    /// The Problems panel's list; a click goes to the problem.
    pub(crate) fn problems_panel(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let list = problems(&engine.show);
        let errors = list.iter().filter(|problem| problem.error).count();
        ui.label(lc_widgets::theme::dim(trf(
            "{} errors, {} warnings",
            &[&errors, &(list.len() - errors)],
        )));
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if list.is_empty() {
                    ui.label(
                        RichText::new(tr("✓ No problems: this show is ready for a USB stick"))
                            .color(CUE),
                    );
                }
                for problem in list {
                    let (mark, colour) = if problem.error {
                        ("✖", PROG)
                    } else {
                        ("⚠", AMBER)
                    };
                    let row = ui.add(
                        egui::Label::new(
                            RichText::new(format!("{mark}  {}", problem.text)).color(colour),
                        )
                        .sense(egui::Sense::click()),
                    );
                    if row.on_hover_text(tr("Click to go there")).clicked() {
                        self.go(engine, problem.target);
                    }
                }
            });
    }

    /// Goes to a problem or a row of the project tree.
    pub(crate) fn go(&mut self, engine: &mut Engine, target: Target) {
        use crate::shared::lineup::{FSel, Lv};
        match target {
            Target::Scenery => {
                if self.mode != Mode::Scenery {
                    self.set_mode(Mode::Scenery, engine);
                }
                self.view = View::Stage;
            }
            Target::Fixture(id) => {
                self.view = View::Stage;
                engine.select(vec![id]);
            }
            Target::Lineup => {
                self.view = View::Lineup;
            }
            Target::Power => {
                self.view = View::Plan;
            }
            Target::Artist(artist) => {
                self.view = View::Lineup;
                self.lineup.sel = FSel {
                    level: Lv::Artist,
                    artist,
                    song: 0,
                    scene: 0,
                };
                self.lineup.open.insert(format!("a{artist}"));
            }
            Target::Scene(artist, song, scene) => {
                self.view = View::Lineup;
                self.lineup.sel = FSel {
                    level: Lv::Scene,
                    artist,
                    song,
                    scene,
                };
                self.lineup.open.insert(format!("a{artist}"));
                self.lineup.open.insert(format!("a{artist}s{song}"));
            }
            Target::Song(artist, song) => {
                self.view = View::Lineup;
                self.lineup.sel = FSel {
                    level: Lv::Song,
                    artist,
                    song,
                    scene: 0,
                };
                self.lineup.open.insert(format!("a{artist}"));
            }
        }
    }
}

#[cfg(test)]
#[path = "../../tests/studio/problems.rs"]
mod tests;
