//! "Test the wing" in Settings: every light and motor shows, and the show does not play.

use super::*;
use lc_wing::midi::{Command, Event};
use lc_wing::{FADERS, StripKey, TOP};
use std::collections::{BTreeMap, BTreeSet};

/// The wing test in Settings (D203): what each fader and key does, raw, so a builder can
/// check the wiring. Nothing plays the show while it runs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WingTest {
    /// Where each fader is (0 to `TOP`), by wing strip.
    pub faders: BTreeMap<u8, u16>,
    /// Faders a hand is on.
    pub touched: BTreeSet<u8>,
    /// Keys held down: (wing strip, key index: Go 0, Flash 1, Back 2).
    pub down: BTreeSet<(u8, u8)>,
    /// Keys pressed at least once since the test began.
    pub pressed: BTreeSet<(u8, u8)>,
    /// Where every motor was sent (0 to `TOP`), if it was.
    pub motors: Option<u16>,
    /// The colour every key shows when not held.
    pub colour: u8,
    sent_motors: Option<u16>,
}

impl WingLink {
    /// Starts the wing test (D203): faders and keys only show on the screen.
    pub fn start_test(&mut self) {
        self.learning = None;
        self.test = Some(WingTest {
            colour: colour::DIM,
            faders: self.at.clone(),
            ..WingTest::default()
        });
    }

    /// Ends the wing test: motors and lights go back to the show.
    pub fn stop_test(&mut self) {
        self.test = None;
        self.motors.clear();
        self.driving.clear();
        self.pickup.clear();
        self.lights.clear();
    }

    /// The wing test, while it runs.
    #[must_use]
    pub fn test(&self) -> Option<&WingTest> {
        self.test.as_ref()
    }

    /// In the test: every motor to `value` (0 to `TOP`).
    pub fn test_motors(&mut self, value: u16) {
        if let Some(test) = &mut self.test {
            test.motors = Some(value.min(TOP));
        }
    }

    /// In the test: every key light to the next colour.
    pub fn test_next_colour(&mut self) {
        if let Some(test) = &mut self.test {
            test.colour = (test.colour + 1) % (colour::SPECIAL + 1);
        }
    }

    /// The fader strips from left to right for the test: placed modules first, then any
    /// not placed yet, in bus order.
    #[must_use]
    pub fn test_strips(&self) -> Vec<u8> {
        let mut out = self.strips();
        if self.fixed.is_some() {
            return out;
        }
        for (slot, _) in self.fader_modules() {
            for index in 0..FADERS {
                let strip = (slot * FADERS + index) as u8;
                if !out.contains(&strip) {
                    out.push(strip);
                }
            }
        }
        out
    }

    pub(super) fn test_event(&mut self, event: &Event) {
        let Some(test) = &mut self.test else {
            return;
        };
        match *event {
            Event::Fader { strip, value } => {
                test.faders.insert(strip, value);
            }
            Event::Touch { strip, on } => {
                if on {
                    test.touched.insert(strip);
                } else {
                    test.touched.remove(&strip);
                }
            }
            Event::Key { strip, key, down } => {
                if down {
                    test.down.insert((strip, key.index()));
                    test.pressed.insert((strip, key.index()));
                } else {
                    test.down.remove(&(strip, key.index()));
                }
            }
            _ => {}
        }
    }

    pub(super) fn test_feedback(&mut self) -> Vec<Command> {
        let strips = self.test_strips();
        let mut out = vec![];
        let Some(test) = &mut self.test else {
            return out;
        };
        if test.motors != test.sent_motors {
            test.sent_motors = test.motors;
            if let Some(value) = test.motors {
                for strip in &strips {
                    out.push(Command::Motor {
                        strip: *strip,
                        value,
                    });
                }
            }
        }
        for strip in strips {
            for key in StripKey::ALL {
                let colour = if test.down.contains(&(strip, key.index())) {
                    colour::PLAYING
                } else {
                    test.colour
                };
                if self.lights.insert((strip, key.index()), colour) != Some(colour) {
                    out.push(Command::Light { strip, key, colour });
                }
            }
        }
        out
    }
}
