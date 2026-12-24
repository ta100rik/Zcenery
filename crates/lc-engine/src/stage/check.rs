//! Rig check (D94): one fixture at a time lights up, the operator says if it works.

use crate::tr;
use crate::trf;
use lc_model::FixtureLook;

use crate::Engine;

/// A rig check in progress, or its outcome.
#[derive(Clone, Debug, Default)]
pub struct Check {
    /// The fixtures to check, in order.
    pub ids: Vec<u32>,
    /// Which one is lit now; `ids.len()` when the check is done.
    pub at: usize,
    /// The fixtures the operator said don't work.
    pub bad: Vec<u32>,
    /// When the current fixture lit up, so its test runs from the start.
    since: f64,
}

impl Check {
    /// The fixture lit now, if the check is still running.
    #[must_use]
    pub fn current(&self) -> Option<u32> {
        self.ids.get(self.at).copied()
    }
}

/// What a fixture under test shows at `t` seconds after it lit: full, colours one after
/// the other (red, green, blue, white), a moving head sweeping a little.
#[must_use]
pub fn test_look(time: f64) -> FixtureLook {
    let step = (time / 1.2).floor().rem_euclid(4.0);
    let (hue, sat) = match step {
        0.0 => (0.0, 100.0),
        1.0 => (120.0, 100.0),
        2.0 => (240.0, 100.0),
        _ => (30.0, 0.0),
    };
    FixtureLook {
        dim: 100.0,
        pan: 30.0 * (time * 1.3).sin(),
        tilt: 20.0 * (time * 0.9).sin(),
        hue,
        sat,
        zoom: 20.0,
    }
}

impl Engine {
    /// Starts the rig check on the selected fixtures, or on the whole rig. Hazers and fog
    /// machines are left out: they'd fill the room (and set off the smoke alarm).
    pub fn check_start(&mut self) {
        let from = if self.programmer.selection.is_empty() {
            self.order()
        } else {
            let mut ids = self.programmer.selection.clone();
            ids.sort_unstable();
            ids
        };
        let ids: Vec<u32> = from
            .into_iter()
            .filter(|id| {
                self.show
                    .fixture(*id)
                    .and_then(|fixture| self.show.fixture_type(&fixture.kind))
                    .is_some_and(|kind| !kind.haze)
            })
            .collect();
        if ids.is_empty() {
            return self.warn(tr("No fixtures to check"));
        }
        self.check = Some(Check {
            ids,
            since: self.now,
            ..Check::default()
        });
        self.check_announce();
    }

    /// The operator's answer for the fixture that's lit; the next one lights up.
    pub fn check_answer(&mut self, works: bool) {
        let now = self.now;
        let Some(check) = self.check.as_mut() else {
            return;
        };
        let Some(id) = check.current() else { return };
        check.bad.retain(|bad| *bad != id);
        if !works {
            check.bad.push(id);
        }
        check.at += 1;
        check.since = now;
        self.check_announce();
    }

    /// One fixture back, to look at it again.
    pub fn check_back(&mut self) {
        let now = self.now;
        if let Some(check) = self.check.as_mut() {
            check.at = check.at.saturating_sub(1);
            check.since = now;
        }
        self.check_announce();
    }

    /// Ends the check; the stage goes back to what the scenes say. The list of fixtures that
    /// didn't work stays, so the fixture list can show them.
    pub fn check_stop(&mut self) {
        if let Some(check) = self.check.take() {
            self.failed_fixtures = check.bad;
        }
        self.say(&if self.failed_fixtures.is_empty() {
            "Rig check closed".to_owned()
        } else {
            format!("Rig check closed: {} not working", self.check_list())
        });
    }

    /// True when the running or last rig check said this fixture doesn't work.
    #[must_use]
    pub fn check_failed(&self, id: u32) -> bool {
        self.check
            .as_ref()
            .map_or(&self.failed_fixtures, |check| &check.bad)
            .contains(&id)
    }

    /// The fixtures that failed, as "5, 12 and 14".
    #[must_use]
    pub fn check_list(&self) -> String {
        let bad = self
            .check
            .as_ref()
            .map_or(&self.failed_fixtures, |check| &check.bad);
        let mut numbers: Vec<String> = bad.iter().map(u32::to_string).collect();
        numbers.sort_by_key(|number| number.parse::<u32>().unwrap_or(0));
        match numbers.len() {
            0 => String::new(),
            1 => numbers.remove(0),
            _ => {
                let last = numbers.pop().unwrap_or_default();
                format!("{} and {last}", numbers.join(", "))
            }
        }
    }

    fn check_announce(&mut self) {
        let Some(check) = self.check.clone() else {
            return;
        };
        let count = check.ids.len();
        if let Some(id) = check.current() {
            let name = self
                .show
                .fixture(id)
                .map_or("", |fixture| fixture.name.as_str());
            self.say(&trf(
                "Rig check {} of {}: is {} ({}) on, changing colour and moving?",
                &[&(check.at + 1), &count, &name, &id],
            ));
        } else if check.bad.is_empty() {
            self.failed_fixtures.clear();
            self.say(&trf("Rig check done: all {} fixtures work", &[&count]));
        } else {
            self.failed_fixtures.clone_from(&check.bad);
            let message = format!(
                "Rig check done: {} of {count} work. Not working: {}",
                count - check.bad.len(),
                self.check_list()
            );
            self.warn(&message);
        }
    }

    /// During a check: only the fixture under test is lit; everything else is dark.
    pub(crate) fn check_out(&self, id: u32) -> Option<FixtureLook> {
        let check = self.check.as_ref()?;
        Some(if check.current() == Some(id) {
            test_look(self.now - check.since)
        } else {
            FixtureLook::default()
        })
    }
}
