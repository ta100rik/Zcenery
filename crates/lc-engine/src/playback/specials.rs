//! Specials: the looks and blackouts that hit on a key, a fader or the beat, on top of
//! everything else.

use crate::{Engine, Run, tr, trf, tx};
use lc_model::{FixtureLook, PartialLook, Scene, Special, SpecialKind};
use std::collections::BTreeMap;

/// The specials (D160, D173): those played once, the faders on the wing, and those of the scene being edited.
#[derive(Default)]
pub struct Specials {
    /// Specials played once (D160): on a scene's Go, a wing Go or while editing.
    pub(crate) hits: Vec<Hit>,
    /// The faders of the playing scene's specials on the wing (D160).
    pub(crate) faders: Vec<Run>,
    /// The specials of the scene being edited, kept on save.
    pub(crate) being_edited: Vec<lc_model::Special>,
}

/// A special while it plays (D160): started at `t0`, `beats` long at `bpm`, on `ids` at
/// level `level`; a fader's runs round and round.
#[derive(Clone, Debug)]
pub(crate) struct Hit {
    kind: SpecialKind,
    beats: f64,
    bpm: f64,
    t0: f64,
    ids: Vec<u32>,
    level: f64,
    looping: bool,
    /// A look special's values per fixture (D173).
    look: BTreeMap<u32, PartialLook>,
}

impl Hit {
    /// Beats since the start, or `None` once it is over.
    fn at(&self, time: f64) -> Option<f64> {
        let beats_in = (time - self.t0) * self.bpm / 60.0;
        if self.looping {
            return (beats_in >= 0.0).then(|| beats_in.rem_euclid(self.beats));
        }
        (0.0..self.beats).contains(&beats_in).then_some(beats_in)
    }

    /// What the special does to fixture `id` at `t` (`moves`: it has pan and tilt), blended
    /// in at its level.
    pub(crate) fn on(&self, out: &mut FixtureLook, id: u32, moves: bool, time: f64) {
        let Some(index) = self.ids.iter().position(|other| *other == id) else {
            return;
        };
        let mut alone = *out;
        self.apply(&mut alone, index, self.ids.len(), moves, time);
        let level = self.level.clamp(0.0, 1.0);
        for attr in lc_model::ATTRIBUTES.iter().map(|info| info.attr) {
            let (from, to) = (out.get(attr), alone.get(attr));
            out.set(attr, (to - from).mul_add(level, from));
        }
    }

    /// What the special does to fixture `j` of `n` at `t`.
    fn apply(&self, out: &mut FixtureLook, index: usize, count: usize, moves: bool, time: f64) {
        let Some(beat) = self.at(time) else { return };
        let left = 1.0 - beat / self.beats;
        match self.kind {
            SpecialKind::Look => {
                if let Some(values) = self.ids.get(index).and_then(|id| self.look.get(id)) {
                    out.apply(values);
                }
            }
            SpecialKind::Strobe => {
                out.dim = if (beat * 4.0).fract() < 0.4 {
                    100.0
                } else {
                    0.0
                };
                out.sat = 0.0;
            }
            SpecialKind::Blinder => {
                out.dim = (100.0 - out.dim).mul_add(left, out.dim);
                out.sat *= 1.0 - left;
            }
            SpecialKind::Blackout => out.dim = 0.0,
            SpecialKind::Sweep => {
                if moves {
                    let swing = (beat * std::f64::consts::PI / 2.0).sin();
                    out.pan = (out.pan + 80.0 * swing * left).clamp(-90.0, 90.0);
                    out.dim = out.dim.max(100.0 * left);
                }
            }
            SpecialKind::Chase => {
                let step = (beat * 2.0) as usize % count.max(1);
                out.dim = if step == index { 100.0 } else { out.dim * 0.15 };
            }
            SpecialKind::Burst => {
                let mid = (count as f64 - 1.0) / 2.0;
                let far = (index as f64 - mid).abs() / mid.max(1.0);
                let since = beat - far;
                let flash = if since < 0.0 {
                    0.0
                } else {
                    (-3.0 * since).exp()
                };
                out.dim = out.dim.max(100.0 * flash);
                out.sat *= 1.0 - flash;
            }
        }
    }
}

/// A special's name on screen.
#[must_use]
pub fn special_name(kind: SpecialKind) -> &'static str {
    tr(match kind {
        SpecialKind::Strobe => tx("Strobe"),
        SpecialKind::Blinder => tx("Blinder"),
        SpecialKind::Blackout => tx("Blackout"),
        SpecialKind::Sweep => tx("Sweep"),
        SpecialKind::Chase => tx("Chase"),
        SpecialKind::Burst => tx("Burst"),
        SpecialKind::Look => tx("Special scene"),
    })
}

/// A special's name on its pad: a look special's own name, else its kind's.
#[must_use]
pub fn special_label(special: &Special) -> String {
    if special.is_look() && !special.name.is_empty() {
        special.name.clone()
    } else {
        special_name(special.kind).to_owned()
    }
}

impl Engine {
    /// The fixtures special `sp` of artist `a` plays on: its group, else its fixtures,
    /// else every lamp (hazers left out).
    pub(crate) fn special_ids(&self, special: &Special, artist: usize) -> Vec<u32> {
        let artist_ref = self.artist(artist);
        if special.is_look() {
            return special
                .look
                .keys()
                .copied()
                .filter(|id| self.show.fixture(*id).is_some())
                .collect();
        }
        if let Some(group) = &special.grp {
            return self.group_fixture_ids(group, artist_ref);
        }
        let ids: Vec<u32> = special
            .ids
            .iter()
            .copied()
            .filter(|id| self.show.fixture(*id).is_some())
            .collect();
        if !ids.is_empty() || !special.ids.is_empty() {
            return ids;
        }
        self.show
            .fixtures
            .iter()
            .filter(|fixture| !self.is_haze(fixture))
            .map(|fixture| fixture.id)
            .collect()
    }

    fn hit(
        &self,
        special: &Special,
        artist: usize,
        started_at: f64,
        level: f64,
        looping: bool,
    ) -> Hit {
        Hit {
            kind: special.kind,
            beats: f64::from(special.beats.max(1)),
            bpm: special
                .own_beat
                .map_or_else(|| self.bpm(), |beat| beat.bpm()),
            t0: started_at,
            ids: self.special_ids(special, artist),
            level,
            looping,
            look: special.look.clone(),
        }
    }

    /// Plays special `sp` of artist `a` once, now, at full.
    pub(super) fn shot(&mut self, special: &Special, artist: usize) {
        let now = self.now;
        let hit = self.hit(special, artist, now, 1.0, false);
        self.specials.hits.retain(|old| old.at(now).is_some());
        self.specials.hits.push(hit);
    }

    /// A new scene plays: its specials' faders start at 0, and those on Go play once.
    pub(crate) fn specials_go(&mut self, scene: &Scene, artist: usize) {
        self.specials.faders.clear();
        self.specials.hits.clear();
        for (index, special) in scene
            .specials
            .iter()
            .enumerate()
            .filter(|(_, special)| special.go)
        {
            if special.is_look() {
                self.special_fader(index, 1.0);
            } else {
                self.shot(special, artist);
            }
        }
    }

    /// The specials on the wing, after the scenes: those of the scene that plays (D160).
    #[must_use]
    pub fn wing_specials(&self) -> &[Special] {
        self.playing()
            .filter(|play| Some((play.0, play.1)) == self.wing_song())
            .and_then(|(artist, song, scene)| self.scene(artist, song, scene))
            .map_or(&[], |scene| scene.specials.as_slice())
    }

    /// Go on special `k` of the playing scene: once, at full, for its beats.
    pub fn special_shot(&mut self, index: usize) {
        let (Some(special), Some((artist, _, _))) =
            (self.wing_specials().get(index).cloned(), self.playing())
        else {
            return;
        };
        if special.is_look() {
            let on = self.special_level(index) <= 0.0;
            self.special_fader(index, if on { 1.0 } else { 0.0 });
            let name = special_label(&special);
            return self.say(&if on {
                trf("{} on", &[&name])
            } else {
                trf("{} off", &[&name])
            });
        }
        self.shot(&special, artist);
        self.say(special_name(special.kind));
    }

    fn special_run(&mut self, index: usize) -> &mut Run {
        if self.specials.faders.len() <= index {
            self.specials.faders.resize(index + 1, Run::default());
        }
        &mut self.specials.faders[index]
    }

    /// Special `k`'s fader moved to `v` (0..1): it runs round and round at that level.
    pub fn special_fader(&mut self, index: usize, level: f64) {
        let now = self.now;
        let fader = self.special_run(index);
        if fader.effective_level() <= 0.0 {
            fader.act = now;
        }
        fader.level = level.clamp(0.0, 1.0);
    }

    /// Special `k`'s Flash key held (`down`, then it runs at full) or let go.
    pub fn special_flash(&mut self, index: usize, down: bool) {
        let now = self.now;
        let fader = self.special_run(index);
        if down && fader.effective_level() <= 0.0 {
            fader.act = now;
        }
        fader.flash = down;
    }

    /// Level of special `k`'s fader (flash counts as full).
    #[must_use]
    pub fn special_level(&self, index: usize) -> f64 {
        self.specials
            .faders
            .get(index)
            .map_or(0.0, Run::effective_level)
    }

    /// True while special `k`'s Flash key is held.
    #[must_use]
    pub fn special_flashing(&self, index: usize) -> bool {
        self.specials
            .faders
            .get(index)
            .is_some_and(|fader| fader.flash)
    }

    /// Every special on stage now: the shots still playing and the raised faders.
    pub(crate) fn live_hits(&self) -> Vec<Hit> {
        let now = self.now;
        let mut hits: Vec<Hit> = self
            .specials
            .hits
            .iter()
            .filter(|hit| hit.at(now).is_some())
            .cloned()
            .collect();
        if let Some((artist, _, _)) = self.playing() {
            for (index, special) in self.wing_specials().iter().enumerate() {
                let level = self.special_level(index);
                if level > 0.0 {
                    hits.push(self.hit(
                        special,
                        artist,
                        self.specials.faders[index].act,
                        level,
                        true,
                    ));
                }
            }
        }
        hits
    }

    /// What plays now, for the screens and tests.
    #[must_use]
    pub fn special_now(&self) -> Vec<SpecialKind> {
        self.live_hits().iter().map(|hit| hit.kind).collect()
    }
}
