//! What the faders and keys do as they move, and the motors following the engine.

use super::*;
use lc_engine::{Arm, Engine, tr, trf};
use lc_wing::midi::{Command, Event, PAGE_DOWN, PAGE_UP};
use lc_wing::modules::motor::NEAR;
use lc_wing::{FADERS, StripKey};

impl WingLink {
    /// Something the wing did.
    pub fn handle(&mut self, engine: &mut Engine, event: Event) {
        if self.test.is_some() && !matches!(event, Event::Modules(_) | Event::Update(_)) {
            match event {
                Event::Fader { strip, value } => {
                    self.at.insert(strip, value);
                }
                Event::Touch { strip, on } => {
                    if let Some(touched) = self.touched.get_mut(usize::from(strip)) {
                        *touched = on;
                    }
                }
                _ => {}
            }
            self.test_event(&event);
            return;
        }
        match event {
            Event::Modules(modules) => {
                self.modules = modules;
                self.motors.clear();
                self.driving.clear();
                self.pickup.clear();
                self.lights.clear();
                let unknown = self
                    .fader_modules()
                    .iter()
                    .any(|(_, id)| !self.order.contains(id));
                if unknown && self.learning.is_none() && self.test.is_none() && self.fixed.is_none()
                {
                    self.learn(engine);
                }
            }
            Event::Touch { strip, on } => {
                if let Some(touched) = self.touched.get_mut(usize::from(strip)) {
                    *touched = on;
                }
                // A hand on a fader its motor hasn't brought to the level yet: it takes over
                // at the level, not where the fader is (D204).
                if on && self.driving.remove(&strip).is_some() && !self.there(strip) {
                    let target = self.motors.get(&strip).copied().unwrap_or(0);
                    let side = self.at.get(&strip).map(|at| *at < target);
                    self.pickup.insert(strip, side);
                }
            }
            Event::Key {
                strip,
                key: StripKey::Go,
                down: true,
            } if self.learning.is_some() => {
                self.place(engine, strip);
            }
            Event::Fader { strip, value } if self.driving.contains_key(&strip) => {
                self.at.insert(strip, value);
                // The motor moving it, not a hand: it's there once it is near the target.
                if self
                    .motors
                    .get(&strip)
                    .is_some_and(|target| target.abs_diff(value) <= NEAR)
                {
                    self.driving.remove(&strip);
                }
            }
            Event::Fader { strip, value } if self.pickup.contains_key(&strip) => {
                self.at.insert(strip, value);
                let target = self.motors.get(&strip).copied().unwrap_or(value);
                let below = value < target;
                let side = self.pickup.get(&strip).copied().flatten();
                if target.abs_diff(value) <= NEAR || side.is_some_and(|was| was != below) {
                    // At the level (or past it): from here on the fader plays again.
                    self.pickup.remove(&strip);
                    self.fader(engine, strip, value);
                } else {
                    self.pickup.insert(strip, Some(below));
                }
            }
            Event::Fader { strip, value } => {
                self.at.insert(strip, value);
                self.fader(engine, strip, value);
            }
            Event::Key { strip, key, down } => self.key(engine, strip, key, down),
            // The page keys: the scene faders before or after.
            Event::Pad {
                key: PAGE_DOWN,
                down: true,
            } => engine.wing_turn(-1),
            Event::Pad {
                key: PAGE_UP,
                down: true,
            } => engine.wing_turn(1),
            // Firmware updates are answered to the updater, not here.
            Event::Pad { .. } | Event::Encoder { .. } | Event::Update(_) => {}
        }
    }

    /// Whether wing strip `strip` waits for a hand to bring it to the level (D204).
    #[must_use]
    pub fn waits(&self, strip: u8) -> bool {
        self.pickup.contains_key(&strip)
    }

    /// Whether a fader is known to be at its motor's target.
    pub(super) fn there(&self, strip: u8) -> bool {
        match (self.at.get(&strip), self.motors.get(&strip)) {
            (Some(at), Some(target)) => at.abs_diff(*target) <= NEAR,
            _ => false,
        }
    }

    pub(super) fn fader(&self, engine: &mut Engine, strip: u8, value: u16) {
        match self.strip(engine, strip) {
            Strip::Scene(index) => engine.scene_fader(index, level(value)),
            Strip::Special(index) => engine.special_fader(index, level(value)),
            Strip::Master => engine.set_grand_master(level(value)),
            Strip::Empty => {}
        }
    }

    pub(super) fn place(&mut self, engine: &mut Engine, strip: u8) {
        let slot = usize::from(strip) / FADERS;
        let Some(id) = self.modules.list.get(slot).copied().flatten().map(|m| m.id) else {
            return;
        };
        let total = self.fader_modules().len();
        let Some(done) = self.learning.as_mut() else {
            return;
        };
        if !done.contains(&id) {
            done.push(id);
        }
        if done.len() >= total {
            self.order = self.learning.take().unwrap_or_default();
            self.motors.clear();
            self.driving.clear();
            self.pickup.clear();
            self.lights.clear();
            engine.say(tr("Wing ready: every module is in its place"));
        } else {
            engine.say(&trf(
                "Wing: now press Go on module {} from the left",
                &[&(done.len() + 1)],
            ));
        }
    }

    pub(super) fn key(&mut self, engine: &mut Engine, strip: u8, key: StripKey, down: bool) {
        match (self.strip(engine, strip), key) {
            (Strip::Scene(index), StripKey::Go) if down => match engine.programmer.armed.take() {
                Some(Arm::Store) => {
                    if let Some((artist, song)) = engine.wing_song() {
                        engine.scene_update(artist, song, index);
                    }
                }
                Some(Arm::Delete) => engine.warn(tr("Delete a scene in the line-up")),
                None => engine.scene_go(index),
            },
            (Strip::Scene(index), StripKey::Flash) => engine.scene_flash(index, down),
            (Strip::Scene(index), StripKey::Back) if down => engine.scene_fader(index, 0.0),
            (Strip::Special(index), StripKey::Go) if down => engine.special_shot(index),
            (Strip::Special(index), StripKey::Flash) => engine.special_flash(index, down),
            (Strip::Special(index), StripKey::Back) if down => engine.special_fader(index, 0.0),
            (Strip::Master, StripKey::Go) if down => engine.wing_next(),
            (Strip::Master, StripKey::Back) if down => engine.wing_prev(),
            _ => {}
        }
    }

    /// Where the motors and lights should be now; only what changed since last time.
    pub fn feedback(&mut self, engine: &mut Engine) -> Vec<Command> {
        let mut out = vec![];
        if self.test.is_some() {
            return self.test_feedback();
        }
        if self.learning.is_some() {
            return out;
        }
        self.stuck(engine);
        let store = engine.programmer.armed == Some(Arm::Store);
        let playing = engine
            .playing()
            .filter(|play| Some((play.0, play.1)) == engine.wing_song())
            .map(|play| play.2);
        for strip in self.strips() {
            let (lv, go, flash) = match self.strip(engine, strip) {
                Strip::Scene(index) => (
                    engine.scene_level(index),
                    if store {
                        colour::STORE
                    } else if playing == Some(index) {
                        colour::PLAYING
                    } else {
                        colour::DIM
                    },
                    if engine.scene_flashing(index) {
                        colour::PLAYING
                    } else {
                        colour::DIM
                    },
                ),
                Strip::Special(index) => (
                    engine.special_level(index),
                    colour::SPECIAL,
                    if engine.special_flashing(index) {
                        colour::SPECIAL
                    } else {
                        colour::DIM
                    },
                ),
                Strip::Master => (engine.output.grand_master, colour::DIM, colour::OFF),
                Strip::Empty => (0.0, colour::OFF, colour::OFF),
            };
            let target = position(lv);
            let touched = self
                .touched
                .get(usize::from(strip))
                .copied()
                .unwrap_or(false);
            if !touched
                && self
                    .motors
                    .get(&strip)
                    .is_none_or(|sent| sent.abs_diff(target) > 24)
            {
                self.motors.insert(strip, target);
                if let Some(side) = self.pickup.get_mut(&strip) {
                    // Try the motor again, but keep waiting for a hand.
                    *side = self.at.get(&strip).map(|at| *at < target);
                } else if self.there(strip) {
                    // Already there: the fader won't move, so it won't report either.
                    self.driving.remove(&strip);
                } else {
                    self.driving.insert(strip, engine.now);
                }
                out.push(Command::Motor {
                    strip,
                    value: target,
                });
            }
            for (key, colour) in [
                (StripKey::Go, go),
                (StripKey::Flash, flash),
                (StripKey::Back, colour::OFF),
            ] {
                if self.lights.insert((strip, key.index()), colour) != Some(colour) {
                    out.push(Command::Light { strip, key, colour });
                }
            }
        }
        out
    }

    /// Motors that should have arrived by now: their faders wait for a hand (D204).
    pub(super) fn stuck(&mut self, engine: &mut Engine) {
        let late: Vec<u8> = self
            .driving
            .iter()
            .filter(|(_, since)| engine.now - **since > MOTOR_SECS)
            .map(|(strip, _)| *strip)
            .collect();
        let strips = self.strips();
        for strip in late {
            self.driving.remove(&strip);
            let target = self.motors.get(&strip).copied().unwrap_or(0);
            let at = self.at.get(&strip).copied();
            self.pickup.insert(strip, at.map(|at| at < target));
            // Only worth a word when the fader is known to be somewhere else; one that never
            // reported may just be there already.
            if at.is_some_and(|at| at.abs_diff(target) > NEAR) {
                let number = strips.iter().position(|s| *s == strip).unwrap_or(0) + 1;
                engine.warn(&trf(
                    "Wing fader {}: the motor didn't move. Bring the fader to the level to take over",
                    &[&number],
                ));
            }
        }
    }
}
