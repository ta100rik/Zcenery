//! The real fader wing on the engine (M9, D119): what its faders and keys do, and where its
//! motors and lights go. The same rules as the on-screen wing: every fader is a scene of the
//! current song (then the playing scene's specials, D160), on the page the engine is on; the
//! last fader is the master.
//!
//! Under a scene fader: Go plays the scene (after Store, it stores the programmer in it),
//! Flash holds it at full, Back takes its fader down to 0. Under the master: Go is the next
//! song, Back the song before.
//!
//! Where each module sits: the wing reports modules by bus order; the first time (and when
//! a new module turns up) the console asks for Go on each module from left to right, as the
//! owner chose, and keeps that order by the modules' ids.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lc_engine::{Engine, STRIPS, tr};
use lc_wing::midi::{Kind, Modules};
use lc_wing::{FADERS, TOP};

use crate::ports::WingPort;

/// What a physical fader is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strip {
    Scene(usize),
    Special(usize),
    Master,
    /// Past the last scene and special: nothing.
    Empty,
}

/// Key light colours, as the firmware's palette numbers.
pub use lc_wing::colour;

/// The wing as the console sees it.
#[derive(Debug, Default)]
pub struct WingLink {
    /// Fader modules from left to right, by id.
    order: Vec<u64>,
    /// Learning the order: the modules pressed so far.
    learning: Option<Vec<u64>>,
    modules: Modules,
    /// Faders a hand is on.
    touched: [bool; 32],
    /// Last motor target and key light sent, per wing strip and key.
    motors: BTreeMap<u8, u16>,
    /// Strips whose motor is on its way, and since when (engine time): what those faders
    /// report is the motor, not a hand.
    driving: BTreeMap<u8, f64>,
    /// Where each fader last said it was.
    at: BTreeMap<u8, u16>,
    /// Faders whose motor didn't get there (stuck or off, D204): they take over only once a
    /// hand brings them to the level, so the lights never jump. The value is the side the
    /// fader started on (below the level: true), if known.
    pickup: BTreeMap<u8, Option<bool>>,
    lights: BTreeMap<(u8, u8), u8>,
    /// Testing the wing (D203): faders and keys don't play the show.
    test: Option<WingTest>,
    /// A controller with a fixed row of faders instead of the wing (X-Touch, D238): how
    /// many, the master last. See [`WingPort::faders`].
    fixed: Option<u8>,
}

/// How long a motor may take before the console counts it as stuck (a full travel takes
/// about half a second).
pub const MOTOR_SECS: f64 = 1.5;

fn level(value: u16) -> f64 {
    f64::from(value.min(TOP)) / f64::from(TOP)
}

fn position(level: f64) -> u16 {
    (level.clamp(0.0, 1.0) * f64::from(TOP)).round() as u16
}

impl WingLink {
    /// A wing whose modules were placed before (`order`: ids from left to right).
    #[must_use]
    pub fn new(order: Vec<u64>) -> Self {
        Self {
            order,
            ..Self::default()
        }
    }

    /// The order to keep for next time.
    #[must_use]
    pub fn order(&self) -> &[u64] {
        &self.order
    }

    /// While learning: how many modules are placed and how many there are.
    #[must_use]
    pub fn learning(&self) -> Option<(usize, usize)> {
        self.learning
            .as_ref()
            .map(|done| (done.len(), self.fader_modules().len()))
    }

    /// Says which controller is plugged in (from [`WingPort::faders`]): when it changes,
    /// every motor and light is sent again and any placing of modules stops.
    pub fn set_fixed(&mut self, faders: Option<u8>) {
        if self.fixed != faders {
            self.fixed = faders;
            self.learning = None;
            self.motors.clear();
            self.driving.clear();
            self.pickup.clear();
            self.lights.clear();
        }
    }

    /// The faders of a controller with a fixed row (X-Touch, D238), if that is what is
    /// plugged in.
    #[must_use]
    pub fn fixed(&self) -> Option<u8> {
        self.fixed
    }

    /// Fader modules on the wing now (0: no wing).
    #[must_use]
    pub fn modules(&self) -> usize {
        self.fader_modules().len()
    }

    /// The fader modules' ids, in bus order (for a firmware update, D193).
    #[must_use]
    pub fn module_ids(&self) -> Vec<u64> {
        self.fader_modules().into_iter().map(|(_, id)| id).collect()
    }

    /// Starts placing the modules again (Settings › Wing, or a new module).
    pub fn learn(&mut self, engine: &mut Engine) {
        self.learning = Some(Vec::new());
        engine.say(tr("Wing: press Go on the leftmost fader module"));
    }

    /// Fader modules on the bus: (bus slot, id).
    fn fader_modules(&self) -> Vec<(usize, u64)> {
        self.modules
            .list
            .iter()
            .enumerate()
            .filter_map(|(slot, module)| {
                module
                    .filter(|m| m.kind == Kind::Faders)
                    .map(|m| (slot, m.id))
            })
            .collect()
    }

    /// Physical faders from left to right, as wing strip numbers.
    fn strips(&self) -> Vec<u8> {
        // An X-Touch: its faders as they are, left to right.
        if let Some(faders) = self.fixed {
            return (0..faders).collect();
        }
        let present = self.fader_modules();
        let mut out = vec![];
        for id in &self.order {
            if let Some((slot, _)) = present.iter().find(|(_, present)| present == id) {
                for index in 0..FADERS {
                    out.push((slot * FADERS + index) as u8);
                }
            }
        }
        out
    }

    /// What wing strip `strip` is now.
    #[must_use]
    pub fn strip(&self, engine: &Engine, strip: u8) -> Strip {
        let strips = self.strips();
        let Some(left) = strips.iter().position(|s| *s == strip) else {
            return Strip::Empty;
        };
        if left + 1 == strips.len() {
            return Strip::Master;
        }
        if left >= STRIPS {
            return Strip::Empty;
        }
        let index = engine.wing.page * STRIPS + left;
        let scenes = engine.wing_scenes().len();
        if index < scenes {
            Strip::Scene(index)
        } else if index - scenes < engine.wing_specials().len() {
            Strip::Special(index - scenes)
        } else {
            Strip::Empty
        }
    }
}

/// Runs the wing in its own thread, 200 times a second: what it did goes to the engine, and
/// the motors and lights follow. Locks the engine first, then the link, as the screens do.
pub fn spawn_wing(engine: crate::Shared, link: Arc<Mutex<WingLink>>, mut wing: impl WingPort) {
    std::thread::Builder::new()
        .name("wing".into())
        .spawn(move || {
            loop {
                let events = wing.events();
                let commands = {
                    let mut engine = crate::lock(&engine);
                    let mut link = crate::lock(&link);
                    link.set_fixed(wing.faders());
                    for event in events {
                        link.handle(&mut engine, event);
                    }
                    link.feedback(&mut engine)
                };
                if !commands.is_empty() {
                    wing.send(&commands);
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        })
        .ok();
}

mod faders;
mod test_mode;
#[cfg(test)]
#[path = "../../tests/wing.rs"]
mod tests;

pub use test_mode::WingTest;
