//! Playback: the merge every tick of the line-up, the wing's scenes, the programmer and the
//! effects into one look per fixture, then into DMX.

use crate::playback::effects::apply_effect;
use crate::{Engine, Values};
use crate::{fixtures, tr, trf};
use lc_model::{Attribute, Channel, Effect, FixtureLook, rgb};
use std::collections::BTreeMap;

/// What goes to the stage: the grand master, every fixture's output, blind, haze and the walk-in lamps.
#[derive(Default)]
pub struct Output {
    /// The grand master, 0..1.
    pub grand_master: f64,
    /// The Haze button (D84): hazers and fog machines at full, whatever the scenes and the
    /// grand master say. Live only, not in the show file.
    pub haze: bool,
    /// Walk-in lamps (D138) are on: from start-up until the operator turns them off.
    pub walk: bool,
    /// What every fixture outputs, after the last tick, with the programmer: what the
    /// screens show. The stage gets [`Engine::on_stage`].
    pub fixtures: BTreeMap<u32, FixtureLook>,
    /// Blind (D126): the programmer and its effects stay off stage. Live only.
    pub blind: bool,
    /// What the stage gets while blind.
    pub(crate) blind_stage: Option<BTreeMap<u32, FixtureLook>>,
}

impl Engine {
    /// The grand master moved to `v` (0..1).
    pub fn set_grand_master(&mut self, level: f64) {
        self.output.grand_master = level.clamp(0.0, 1.0);
    }

    /// True when the show has a hazer or fog machine, so the Haze button has work to do.
    #[must_use]
    pub fn has_haze(&self) -> bool {
        self.show
            .fixtures
            .iter()
            .any(|fixture| self.is_haze(fixture))
    }

    pub(crate) fn is_haze(&self, fixture: &lc_model::Fixture) -> bool {
        self.show
            .fixture_type(&fixture.kind)
            .is_some_and(|kind| kind.haze)
    }

    /// The Haze button (D84): turns the hazers on at full, or gives them back to the scenes.
    pub fn set_haze(&mut self, on: bool) {
        self.output.haze = on;
        self.say(if on { tr("Haze on") } else { tr("Haze off") });
    }

    /// Walk-in lamps on and off (D138).
    pub fn set_walk(&mut self, on: bool) {
        self.output.walk = on && !self.show.walk.is_empty();
        self.say(if self.output.walk {
            tr("Walk-in lamps on")
        } else {
            tr("Walk-in lamps off")
        });
    }

    /// The selection becomes the walk-in lamps (D138), in the look the programmer gives the
    /// first of them (warm at 60 % when it gives none). Saved with the show.
    pub fn store_walk(&mut self) {
        if self.programmer.selection.is_empty() {
            return self.warn(tr("Select fixtures first"));
        }
        self.undo_push();
        let look = self
            .programmer
            .values
            .get(&self.programmer.selection[0])
            .copied()
            .unwrap_or(lc_model::PartialLook {
                dim: Some(60.0),
                hue: Some(30.0),
                sat: Some(35.0),
                ..Default::default()
            });
        self.show.walk = lc_model::WalkInLights {
            ids: self.programmer.selection.clone(),
            look,
        };
        self.output.walk = true;
        self.changed();
        self.say(&trf(
            "Walk-in lamps: {}",
            &[&fixtures(self.programmer.selection.len())],
        ));
    }

    /// Calculates every fixture's output at time `t` (seconds).
    pub fn tick(&mut self, time: f64) {
        let elapsed = (time - self.now).max(0.0);
        self.now = time;
        self.tempo.effects_clock += elapsed * self.effect_speed();
        self.lineup_tick(time);
        self.smoke_tick();
        // The line-up's layer (D103) plays at full, as new as its last scene.
        let mut live: Vec<(f64, f64, Values)> = vec![(
            self.wing.playing_level,
            self.lineup.layer.started_at,
            self.lineup_values(time),
        )];
        // Scenes raised or flashed on the wing (D119), on top of the line-up.
        let wing: Vec<(f64, Vec<Effect>)> = self
            .wing_live()
            .into_iter()
            .map(|(lv, act, scene)| {
                let artist = self
                    .show
                    .lineup
                    .artists
                    .get(self.wing.song.map_or(0, |song| song.0));
                live.push((lv, act, self.scene_values(&scene, artist)));
                (lv, self.scene_effects(&scene, artist))
            })
            .collect();
        // Effects: the programmer's (D83), the line-up's and the wing's scenes'.
        let standing = self.standing_effect();
        let fxs: Vec<(f64, &Effect)> = self
            .programmer
            .parts
            .iter()
            .enumerate()
            .filter_map(|(index, part)| match &standing {
                Some((held, still)) if *held == index => Some((1.0, still)),
                _ => part.fx.as_ref().map(|effect| (1.0, effect)),
            })
            .chain(self.lineup.layer.fx.iter().map(|effect| (1.0, effect)))
            .chain(
                wing.iter()
                    .flat_map(|(lv, fx)| fx.iter().map(move |effect| (*lv, effect))),
            )
            .collect();
        // Blind (D126): the stage keeps playing without the programmer, the screens show it.
        // A previewed scene is on the screens only, too.
        let preview = self.preview_layer();
        let real_stage_differs = self.output.blind || preview.is_some();
        self.output.blind_stage =
            real_stage_differs.then(|| self.mix(&live, &fxs, !self.output.blind, time));
        let mut on_screen = fxs;
        if let Some((values, effects)) = &preview {
            live.push((1.0, time, values.clone()));
            on_screen.extend(effects.iter().map(|effect| (1.0, effect)));
        }
        let out = self.mix(&live, &on_screen, true, time);
        self.output.fixtures = out;
        self.smoke_count(elapsed);
    }

    /// What the previewed scene sets, and its effects. Nothing while a scene is edited or the
    /// line-up plays: then those are what to look at.
    fn preview_layer(&self) -> Option<(Values, Vec<Effect>)> {
        if self.lineup.editing.is_some() || self.lineup.play.is_some() {
            return None;
        }
        let (artist, song, scene) = self.lineup.preview?;
        let scene = self.scene(artist, song, scene)?;
        let artist = self.show.lineup.artists.get(artist);
        Some((
            self.scene_values(scene, artist),
            self.scene_effects(scene, artist),
        ))
    }

    /// Every fixture's output from the scenes `live`, the effects `fxs` (the programmer's
    /// first, `parts` of them) and, with `prog`, the programmer and highlight on top.
    fn mix(
        &self,
        live: &[(f64, f64, Values)],
        fxs: &[(f64, &Effect)],
        prog: bool,
        time: f64,
    ) -> BTreeMap<u32, FixtureLook> {
        let grand_master = self.output.grand_master;
        let own = if prog {
            0
        } else {
            self.programmer
                .parts
                .iter()
                .filter(|part| part.fx.is_some())
                .count()
        };
        let mut out = BTreeMap::new();
        // The specials (D160) on top of the scenes and effects.
        let hits = self.live_hits();
        for fixture in &self.show.fixtures {
            let mut look = FixtureLook::default();
            // Walk-in lamps (D138) lie under the scenes: a scene's dim adds, its colour wins.
            if self.output.walk && self.show.walk.ids.contains(&fixture.id) {
                look.apply(&self.show.walk.look);
            }
            let mut act: BTreeMap<Attribute, f64> = BTreeMap::new();
            for (lv, a_t, values) in live {
                let Some(values) = values.get(&fixture.id) else {
                    continue;
                };
                for (attr, val) in values.iter() {
                    if attr == Attribute::Dim {
                        look.dim = look.dim.max(val * lv);
                    } else if *a_t >= act.get(&attr).copied().unwrap_or(f64::MIN) {
                        look.set(attr, val);
                        act.insert(attr, *a_t);
                    }
                }
            }
            let mine = self.programmer.values.get(&fixture.id).filter(|_| prog);
            // Dimmed to 0 in the programmer is a light out (D135): no effect lifts it.
            let dark = mine.and_then(|set| set.dim).is_some_and(|dim| dim <= 0.0);
            if let Some(set) = mine {
                look.apply(set);
            }
            for (level, effect) in fxs[own..].iter().filter(|_| !dark) {
                if let Some(index) = effect.ids.iter().position(|id| *id == fixture.id) {
                    apply_effect(
                        &mut look,
                        effect,
                        index,
                        effect.ids.len(),
                        self.clock_of(effect),
                        *level,
                    );
                }
            }
            if !hits.is_empty() {
                let moves = self
                    .show
                    .fixture_type(&fixture.kind)
                    .is_some_and(|kind| kind.pan_tilt);
                for hit in &hits {
                    hit.on(&mut look, fixture.id, moves, time);
                }
            }
            look.dim *= grand_master;
            // Fog and haze (D84, D227): the Haze button, the song's timer, the cut-off.
            if self.is_haze(fixture) {
                look.dim = self.smoke_out(look.dim);
            }
            if prog && self.programmer.highlight && self.programmer.selection.contains(&fixture.id)
            {
                look.dim = 100.0;
                look.sat = 0.0;
            }
            if let Some(checked) = self.check_out(fixture.id) {
                look = checked;
            }
            out.insert(fixture.id, look.clamped());
        }
        out
    }

    /// What the stage gets: without the programmer while blind (D126), else [`Self::out`].
    #[must_use]
    pub fn on_stage(&self) -> &BTreeMap<u32, FixtureLook> {
        self.output
            .blind_stage
            .as_ref()
            .unwrap_or(&self.output.fixtures)
    }

    /// Blind on or off (D126). Off: the programmer goes on stage as it is.
    pub fn set_blind(&mut self, on: bool) {
        self.output.blind = on;
        self.say(if on {
            tr("Blind: what you change stays off stage until Blind is off")
        } else {
            tr("Blind off: the programmer is on stage")
        });
    }

    /// What an effect looks like on a few fixtures, for library blocks and tiles.
    #[must_use]
    pub fn effect_look(effect: &Effect, time: f64) -> Vec<FixtureLook> {
        let count = if effect.ids.is_empty() {
            6
        } else {
            effect.ids.len().min(8)
        };
        (0..count)
            .map(|index| {
                let mut look = FixtureLook {
                    dim: 85.0,
                    sat: if effect.main_attribute() == Attribute::Hue {
                        100.0
                    } else {
                        0.0
                    },
                    ..FixtureLook::default()
                };
                if effect.main_attribute() == Attribute::Dim {
                    look.dim = 0.0;
                }
                apply_effect(&mut look, effect, index, count, time, 1.0);
                look.clamped()
            })
            .collect()
    }

    /// One universe: 512 values and a label per used channel. Lamps that share a channel
    /// (a multipatch, D116) give it the highest of their values.
    #[must_use]
    pub fn dmx(&self, universe: u16) -> ([u8; 512], Vec<&'static str>) {
        let mut values = [0u8; 512];
        let mut lab = vec![""; self.show.universe_len(universe)];
        for fixture in self
            .show
            .fixtures
            .iter()
            .filter(|fixture| fixture.universe == universe)
        {
            let before = values;
            'one: {
                let Some(kind) = self.show.fixture_type(&fixture.kind) else {
                    break 'one;
                };
                let look = self
                    .on_stage()
                    .get(&fixture.id)
                    .copied()
                    .unwrap_or_default();
                let colour = rgb(look.hue, look.sat);
                if let Some(map) = &kind.map {
                    real_dmx(
                        &mut values,
                        &mut lab,
                        usize::from(fixture.addr) - 1,
                        map,
                        kind,
                        &look,
                    );
                    break 'one;
                }
                for (offset, channel) in kind.chans().into_iter().enumerate() {
                    let slot = usize::from(fixture.addr) - 1 + offset;
                    if slot >= 512 {
                        break;
                    }
                    let value = match channel {
                        Channel::Dim => look.dim / 100.0,
                        Channel::Pan => (look.pan + 90.0) / 180.0,
                        Channel::Tilt => (look.tilt + 90.0) / 180.0,
                        Channel::Red => colour[0],
                        Channel::Green => colour[1],
                        Channel::Blue => colour[2],
                        Channel::Zoom => (look.zoom - 5.0) / 45.0,
                    };
                    values[slot] = (value.clamp(0.0, 1.0) * 255.0).round() as u8;
                    if let Some(label) = lab.get_mut(slot) {
                        *label = if channel == Channel::Dim && kind.haze {
                            "Output"
                        } else {
                            channel.label()
                        };
                    }
                }
            }
            for (value, old) in values.iter_mut().zip(before) {
                *value = (*value).max(old);
            }
        }
        (values, lab)
    }
}

/// The colour wheel's position (0 to 1) for the colour wanted (D159): open for white or
/// pale, else the nearest colour on the wheel.
pub(crate) fn wheel_at(wheel: &[[u16; 3]], look: &FixtureLook) -> f64 {
    let far = |slot: &[u16; 3]| {
        let [_, hue, sat] = slot.map(f64::from);
        if look.sat < 20.0 {
            return sat;
        }
        let hue_gap = (look.hue - hue).rem_euclid(360.0);
        hue_gap.min(360.0 - hue_gap) / 180.0 + (look.sat - sat).abs() / 100.0
    };
    wheel
        .iter()
        .min_by(|first, second| far(first).total_cmp(&far(second)))
        .map_or(0.0, |slot| f64::from(slot[0]) / 255.0)
}

/// One real fixture's channels (D98), in its own layout: 16-bit pan and tilt over its own
/// range, colour as RGB(W) or CMY, the dimmer (or, without one, the colour carries the
/// brightness), the shutter open, and every fixed value.
fn real_dmx(
    dmx: &mut [u8; 512],
    lab: &mut [&'static str],
    at: usize,
    map: &str,
    ty: &lc_model::FixtureType,
    out: &FixtureLook,
) {
    let [pr, tr] = ty.range.unwrap_or([540.0, 270.0]);
    let dim = out.dim / 100.0;
    let mut colour = rgb(out.hue, out.sat);
    let white = if map.contains('W') {
        colour.iter().copied().fold(1.0, f64::min)
    } else {
        0.0
    };
    for part in &mut colour {
        *part -= white;
    }
    let scale = if map.contains('D') { 1.0 } else { dim };
    let pan = 0.5 + out.pan / pr.max(1.0);
    let tilt = 0.5 + out.tilt / tr.max(1.0);
    // 16 bits per value: the channel gets the high byte, a fine channel after it the low one.
    let wide = |value: f64| (value.clamp(0.0, 1.0) * 65535.0).round() as u16;
    let mut prev = 0u16;
    for (offset, letter) in map.chars().enumerate() {
        let Some(slot) = at.checked_add(offset).filter(|slot| *slot < 512) else {
            break;
        };
        let value = match letter {
            'D' => dim,
            'P' => pan,
            'T' => tilt,
            'Z' => (out.zoom - 5.0) / 45.0,
            'd' | 'p' | 't' | 'z' => -1.0,
            'R' => colour[0] * scale,
            'G' => colour[1] * scale,
            'B' => colour[2] * scale,
            'W' => white * scale,
            'C' => 1.0 - (colour[0] + white),
            'M' => 1.0 - (colour[1] + white),
            'Y' => 1.0 - (colour[2] + white),
            'K' => wheel_at(&ty.wheel, out),
            _ => 0.0,
        };
        let low = prev.to_be_bytes()[1];
        dmx[slot] = if value < 0.0 {
            low
        } else {
            prev = wide(value);
            prev.to_be_bytes()[0]
        };
        if let Some(label) = lab.get_mut(slot) {
            *label = match letter {
                'D' => "Dim",
                'P' => "Pan",
                'T' => "Tilt",
                'Z' => "Zoom",
                'd' | 'p' | 't' | 'z' => "Fine",
                'R' => "Red",
                'G' => "Green",
                'B' => "Blue",
                'W' => "White",
                'C' => "Cyan",
                'M' => "Magenta",
                'Y' => "Yellow",
                'S' => "Shutter",
                'K' => "Colour wheel",
                _ => "",
            };
        }
    }
    let is_off = dim <= 0.0;
    for [j, values] in &ty.fixed {
        // A shutter is held open only while the light is on: in a blackout it closes (0),
        // so a light whose only dimmer is a dimmer/strobe channel goes dark too.
        let is_shutter = map.chars().nth(usize::from(*j)) == Some('S');
        if is_shutter && is_off {
            continue;
        }
        if let Some(slot) = at.checked_add(usize::from(*j)).filter(|slot| *slot < 512) {
            dmx[slot] = u8::try_from(*values).unwrap_or(255);
        }
    }
}
