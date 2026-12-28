//! The programmer: selection, encoders, groups and the Build page blocks.

use crate::fixtures;
use crate::tr;
use crate::trf;
use crate::tx;
use crate::{Engine, Values};
use lc_model::Attribute;

/// What the operator is setting up and hasn't stored yet: the values, how they are made up, the selection and the command line.
#[derive(Default)]
pub struct Programmer {
    /// Values the operator set and hasn't stored yet (red).
    pub values: Values,
    /// How the programmer is made up (D83): which fixtures were set together, and the
    /// effect each set runs. A fixture is in one part at most. Store keeps it in the scene.
    pub parts: Vec<lc_model::ScenePart>,
    /// Selected fixtures, in the order they were selected.
    pub selection: Vec<u32>,
    /// The selection before the last single tap, so a double-press can add to it (D127).
    pub(crate) tap_before: Vec<u32>,
    /// The selection Next/Prev step through one by one (D130); empty when not stepping.
    pub stepping: Vec<u32>,
    pub command_line: String,
    pub armed: Option<crate::Arm>,
    pub highlight: bool,
    /// When an effect was last changed by hand, for one undo step per drag.
    pub(crate) effect_changed_at: f64,
    /// The step of an effect that stands still on stage while the operator makes it.
    pub(crate) held_step: Option<super::steps::HeldStep>,
}

/// Look blocks in Build mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Colour(usize),
    Position(usize),
    Intensity(usize),
    /// The operator's own colour or position (index in the show's palettes).
    Palette(usize),
}

pub const COLOURS: [(f64, f64, &str); 8] = [
    (0.0, 100.0, "Red"),
    (25.0, 100.0, "Amber"),
    (52.0, 100.0, "Yellow"),
    (125.0, 100.0, "Green"),
    (185.0, 100.0, "Cyan"),
    (225.0, 100.0, "Blue"),
    (290.0, 100.0, "Magenta"),
    (30.0, 0.0, "White"),
];

pub const POSITIONS: [&str; 6] = ["Down", "Front", "Left", "Right", "Cross", "Fan"];

/// The pan and tilt of position `index` of [`POSITIONS`] for a light that hangs `across`
/// metres from the middle.
pub(crate) fn position_aim(index: usize, across: f64) -> lc_model::Aim {
    match index {
        0 => (0.0, 0.0),
        1 => (0.0, 45.0),
        2 => (-90.0, 35.0),
        3 => (90.0, 35.0),
        4 => (90.0, if across < 0.0 { 35.0 } else { -35.0 }),
        _ => (90.0, (across / 7.0 * 45.0).round()),
    }
}

pub const INTENSITIES: [(&str, f64); 3] = [("Off", 0.0), ("Half", 50.0), ("Full", 100.0)];

/// "Spot" → "Spots", "Wash" → "Washes", "Moving head" → "Moving heads".
fn plural(count: usize, name: &str) -> String {
    if count == 1 {
        return format!("1 {name}");
    }
    let lower = name.to_lowercase();
    let ends_in_y = lower.ends_with('y') && !lower.ends_with("ay") && !lower.ends_with("ey");
    let needs_es = ["s", "sh", "ch", "x", "z"]
        .iter()
        .any(|ending| lower.ends_with(ending));
    if ends_in_y {
        format!("{count} {}ies", &name[..name.len() - 1])
    } else if needs_es {
        format!("{count} {name}es")
    } else {
        format!("{count} {name}s")
    }
}

/// Fixture numbers in short: "101–103, 205"; many scattered ones as "9 fixtures".
fn numbers(ids: &[u32]) -> String {
    let mut runs: Vec<(u32, u32)> = vec![];
    for &id in ids {
        match runs.last_mut() {
            Some((_, last)) if *last + 1 == id => *last = id,
            _ => runs.push((id, id)),
        }
    }
    if runs.is_empty() || runs.len() > 3 {
        return format!("{} fixtures", ids.len());
    }
    runs.iter()
        .map(|&(first, last)| {
            if first == last {
                first.to_string()
            } else {
                format!("{first}–{last}")
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

impl Engine {
    /// Turn encoder `a` by `d` detents for the selection.
    pub fn encoder(&mut self, attr: Attribute, turns: f64) {
        if self.programmer.selection.is_empty() {
            return self.warn(tr("Select fixtures first"));
        }
        let info = attr.info();
        self.claim(&self.programmer.selection.clone());
        for id in self.programmer.selection.clone() {
            let base = self
                .output
                .fixtures
                .get(&id)
                .map_or(0.0, |look| look.get(attr));
            let values = self.programmer.values.entry(id).or_default();
            let value = attr.clamp(turns.mul_add(info.step, values.get(attr).unwrap_or(base)));
            values.set(attr, (value * 10.0).round() / 10.0);
        }
    }

    /// Sets one attribute for the selection (screen sliders, blocks).
    pub fn set_attr(&mut self, ids: &[u32], attr: Attribute, value: f64) {
        self.claim(ids);
        for id in ids {
            self.programmer
                .values
                .entry(*id)
                .or_default()
                .set(attr, attr.clamp(value));
        }
    }

    pub fn select(&mut self, ids: Vec<u32>) {
        self.programmer.stepping.clear();
        self.programmer.selection = ids;
    }

    /// A tap on a fixture (D127): one tap picks only that fixture; a double-press adds it
    /// to the selection there was before the first tap, or takes it out of it.
    pub fn tap(&mut self, id: u32, double: bool) {
        self.programmer.stepping.clear();
        if double {
            self.programmer.selection = std::mem::take(&mut self.programmer.tap_before);
            self.toggle(id);
        } else {
            self.programmer.tap_before =
                std::mem::replace(&mut self.programmer.selection, vec![id]);
            self.say(tr("1 fixture selected · double-press to add"));
        }
    }

    pub fn toggle(&mut self, id: u32) {
        self.programmer.stepping.clear();
        if let Some(index) = self
            .programmer
            .selection
            .iter()
            .position(|other| *other == id)
        {
            self.programmer.selection.remove(index);
        } else {
            self.programmer.selection.push(id);
        }
        self.say(&trf(
            "{} fixtures selected",
            &[&self.programmer.selection.len()],
        ));
    }

    /// Selects the next (+1) or previous (-1) fixture.
    /// Next/Prev (D130): with several fixtures selected, steps through them one at a time
    /// (the selection is kept, Clear or All brings it back); else through every fixture.
    pub fn step(&mut self, direction: i64) {
        if self.programmer.stepping.is_empty() && self.programmer.selection.len() > 1 {
            self.programmer.stepping = self.programmer.selection.clone();
        }
        let set = if self.programmer.stepping.is_empty() {
            self.order()
        } else {
            self.programmer.stepping.clone()
        };
        if set.is_empty() {
            return;
        }
        let count = i64::try_from(set.len()).unwrap_or(1);
        let current = match self.programmer.selection.as_slice() {
            [one] => set.iter().position(|other| other == one),
            _ => None,
        };
        let next = match current {
            Some(index) => (i64::try_from(index).unwrap_or(0) + direction).rem_euclid(count),
            None if direction > 0 => 0,
            None => count - 1,
        };
        let id = set[usize::try_from(next).unwrap_or(0)];
        self.programmer.selection = vec![id];
        let name = self
            .show
            .fixture(id)
            .map(|fixture| fixture.name.clone())
            .unwrap_or_default();
        if self.programmer.stepping.is_empty() {
            self.say(&trf("{} selected", &[&name]));
        } else {
            self.say(&trf("{} · {}/{}", &[&name, &(next + 1), &count]));
        }
    }

    /// Ends stepping (D130): the whole selection again.
    pub fn step_all(&mut self) {
        if !self.programmer.stepping.is_empty() {
            self.programmer.selection = std::mem::take(&mut self.programmer.stepping);
            self.say(&trf(
                "{} fixtures selected",
                &[&self.programmer.selection.len()],
            ));
        }
    }

    /// Where stepping is (D130): (1-based place, how many), if stepping.
    #[must_use]
    pub fn step_at(&self) -> Option<(usize, usize)> {
        let [one] = self.programmer.selection.as_slice() else {
            return None;
        };
        let index = self
            .programmer
            .stepping
            .iter()
            .position(|other| other == one)?;
        Some((index + 1, self.programmer.stepping.len()))
    }

    /// Selects group `g` (0-based).
    pub fn group(&mut self, index: usize) {
        let all = self.show.all_groups();
        let Some((name, ids)) = all.get(index) else {
            return self.warn(&trf("Groups are numbered 1 to {}", &[&all.len()]));
        };
        let message = if name.starts_with("Group") {
            format!("{name} selected")
        } else {
            format!("Group {name} selected")
        };
        self.programmer.selection.clone_from(ids);
        self.say(&message);
    }

    /// Makes (or replaces) group `n` (1-based; 0 = the next free number) from the selection.
    pub fn store_group(&mut self, number: usize) {
        let mut ids = self.programmer.selection.clone();
        ids.sort_unstable();
        if ids.is_empty() {
            return self.warn(tr("Select fixtures first, then make the group"));
        }
        let auto = 6;
        let total = auto + self.show.groups.len();
        // Your own groups come before the truss groups (D91): a new one gets the next number.
        let slot = if number == 0 {
            total + 1
        } else {
            number.min(total + 1)
        };
        if slot <= auto {
            return self.warn(&trf(
                "Groups 1 to {} fill themselves; use {} or higher",
                &[&auto, &(auto + 1)],
            ));
        }
        let user_index = slot - auto - 1;
        let len = ids.len();
        let old = user_index < self.show.groups.len();
        if old {
            self.show.groups[user_index].ids = ids;
        } else {
            self.show.groups.push(lc_model::Group {
                name: format!("Group {slot}"),
                ids,
            });
        }
        self.changed();
        let what = if old {
            tx("Group {} updated: {}")
        } else {
            tx("Group {} made: {}")
        };
        self.say(&trf(what, &[&slot, &fixtures(len)]));
    }

    /// Clear: command line, then selection, then programmer.
    pub fn clear(&mut self) {
        if !self.programmer.command_line.is_empty() || self.programmer.armed.is_some() {
            self.programmer.command_line.clear();
            self.programmer.armed = None;
            self.say(tr("Command cleared"));
        } else if !self.programmer.stepping.is_empty() {
            self.step_all();
        } else if !self.programmer.selection.is_empty() {
            self.programmer.selection.clear();
            self.say(tr("Selection cleared"));
        } else if !self.programmer.values.is_empty() || !self.programmer.parts.is_empty() {
            self.undo_push();
            self.back_to_base();
        }
    }

    /// Clear all (D136): command line, selection, values and effects at once; Undo brings
    /// the programmer back.
    pub fn clear_all(&mut self) {
        if !self.programmer.values.is_empty() || !self.programmer.parts.is_empty() {
            self.undo_push();
        }
        self.programmer.command_line.clear();
        self.programmer.armed = None;
        self.programmer.stepping.clear();
        self.programmer.selection.clear();
        self.back_to_base();
    }

    /// Empties the programmer's values and effects (D143): the scene that plays shows again,
    /// or, while editing a scene, the scene goes back to how it is stored.
    fn back_to_base(&mut self) {
        self.programmer.values.clear();
        self.programmer.parts.clear();
        if let Some(crate::lineup::lineup::SceneEdit {
            artist: artist_index,
            song: song_index,
            scene: Some(scene),
        }) = self.lineup.editing
        {
            self.scene_put(artist_index, song_index, scene);
            return self.say(tr(
                "Back to the stored scene (Undo brings your changes back)",
            ));
        }
        self.say(tr("Programmer cleared (Undo brings it back)"));
    }

    /// A name for these fixtures: the group's name when they are exactly a group.
    #[must_use]
    pub fn fixtures_name(&self, ids: &[u32]) -> String {
        let mut want = ids.to_vec();
        want.sort_unstable();
        let same: Vec<String> = self
            .show
            .all_groups()
            .into_iter()
            .filter(|(_, group)| {
                let mut group = group.clone();
                group.sort_unstable();
                !group.is_empty() && group == want
            })
            .map(|(name, _)| name)
            .collect();
        // The operator's own name for them comes before an automatic one.
        same.iter()
            .find(|name| self.is_own_group(name, None))
            .or_else(|| same.first())
            .map_or_else(|| numbers(&want), Clone::clone)
    }

    /// Whether a group is one the operator made and named (the venue's or the artist's),
    /// not an automatic one (All, Spots, a truss).
    #[must_use]
    pub fn is_own_group(&self, name: &str, artist: Option<&lc_model::Artist>) -> bool {
        self.show.groups.iter().any(|group| group.name == name)
            || artist.is_some_and(|artist| artist.groups.iter().any(|group| group.name == name))
    }

    /// These fixtures get values together: they become one part of the scene being
    /// made, and leave any other part (D83). Returns the index of their part.
    pub(crate) fn claim(&mut self, ids: &[u32]) -> usize {
        let name = self.fixture_kinds_name(ids);
        lc_model::assign_part(&mut self.programmer.parts, ids, &name)
    }

    /// Puts an effect on these fixtures, in the programmer: it plays now and goes
    /// into the scene with Store, as part of it (D83).
    pub fn programmer_effect(&mut self, name: &str, effect: &lc_model::Effect, ids: &[u32]) {
        if ids.is_empty() {
            return self.warn(tr("Select fixtures first, then tap an effect"));
        }
        if self.effect_fits(effect, ids) == 0 {
            return self.warn(&trf(
                "None of these fixtures can do {}: it needs {}",
                &[
                    &name,
                    &crate::playback::effects::need(effect.main_attribute()),
                ],
            ));
        }
        self.undo_push();
        let part_index = self.claim(ids);
        let part = &mut self.programmer.parts[part_index];
        part.fx = Some(lc_model::Effect {
            ids: part.ids.clone(),
            grp: part.name.clone(),
            ..effect.clone()
        });
        part.effect = name.to_owned();
        if effect.steps.is_empty() && effect.attr == Attribute::Dim {
            self.make_room_for_a_wave(ids);
        }
        let part = &self.programmer.parts[part_index];
        let message = format!("{name} on {}: Store keeps it in the scene", part.name);
        self.say(&message);
    }

    /// A brightness wave only lifts a light, so on one held at full it would not show. Such
    /// a light lets go of its brightness; it is lit again when the effect stops.
    fn make_room_for_a_wave(&mut self, ids: &[u32]) {
        for id in ids {
            if let Some(values) = self.programmer.values.get_mut(id)
                && values.dim.is_some_and(|dim| dim >= 100.0)
            {
                values.dim = None;
            }
        }
    }

    /// Takes the effect off part `k` of the programmer.
    pub fn programmer_effect_off(&mut self, index: usize) {
        if let Some(part) = self.programmer.parts.get_mut(index) {
            part.fx = None;
            part.effect.clear();
        }
        // A part with nothing left in the programmer goes.
        let prog = &self.programmer.values;
        self.programmer
            .parts
            .retain(|part| part.fx.is_some() || part.ids.iter().any(|id| prog.contains_key(id)));
    }

    /// What these fixtures are, counted by type: "3 Spots", "2 Washes · 1 Par" (D83).
    #[must_use]
    pub fn fixture_kinds_name(&self, ids: &[u32]) -> String {
        let types = self.show.all_types();
        let mut counts: Vec<(String, usize)> = vec![];
        for id in ids {
            let Some(fixture) = self.show.fixture(*id) else {
                continue;
            };
            let name = types
                .iter()
                .find(|(index, _)| *index == fixture.kind)
                .map_or_else(
                    || fixture.kind.clone(),
                    |(_, kind_type)| kind_type.name.clone(),
                );
            match counts.iter_mut().find(|(n, _)| *n == name) {
                Some((_, count)) => *count += 1,
                None => counts.push((name, 1)),
            }
        }
        if counts.is_empty() {
            return numbers(ids);
        }
        counts
            .iter()
            .map(|(n, count)| plural(*count, n))
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// How far a light hangs from the middle of the stage, in metres to the right.
    pub(crate) fn across(&self, id: u32) -> f64 {
        let fixture = self.show.fixture(id);
        fixture.map_or(0.0, |fixture| self.show.position(fixture)[0])
    }

    /// Applies a colour, position or intensity block to fixtures (into the programmer).
    pub fn apply_block(&mut self, block: Block, ids: &[u32]) {
        if ids.is_empty() {
            return self.warn(tr("Select fixtures first, or drop the block on a fixture"));
        }
        self.undo_push();
        self.claim(ids);
        for (at, id) in ids.iter().enumerate() {
            let x_pos = self.across(*id);
            let values = self.programmer.values.entry(*id).or_default();
            match block {
                Block::Colour(index) => {
                    let (hue, sat, _) = COLOURS[index];
                    values.hue = Some(hue);
                    values.sat = Some(sat);
                }
                Block::Position(index) => {
                    let (pan, tilt) = position_aim(index, x_pos);
                    values.pan = Some(pan);
                    values.tilt = Some(tilt);
                }
                Block::Intensity(index) => values.dim = Some(INTENSITIES[index].1),
                Block::Palette(index) => {
                    if let Some(pal) = self.show.palettes.get(index) {
                        values.merge(&pal.values);
                        if let Some((pan, tilt)) = lc_model::aim_of(&pal.aims, at, ids.len()) {
                            values.pan = Some(pan);
                            values.tilt = Some(tilt);
                        }
                    }
                }
            }
        }
        self.programmer.selection = ids.to_vec();
        let name = match block {
            Block::Colour(index) => COLOURS[index].2,
            Block::Position(index) => POSITIONS[index],
            Block::Intensity(index) => INTENSITIES[index].0,
            Block::Palette(index) => self
                .show
                .palettes
                .get(index)
                .map_or("", |palette| palette.name.as_str()),
        };
        let name = name.to_owned();
        self.say(&trf("{} on {} fixtures (programmer)", &[&name, &ids.len()]));
    }
}

/// One part of the programmer as the screens show it (D83).
#[derive(Clone, Debug, PartialEq)]
pub struct PartView {
    pub ids: Vec<u32>,
    pub name: String,
    /// What the part does, in words: "Wave · colour · position".
    pub what: String,
    /// Index in the programmer's parts, when it is one of those.
    pub part_index: Option<usize>,
}

impl Engine {
    /// The parts of the programmer, with what each does. Values set outside a part
    /// group by value: fixtures with the same values belong together.
    #[must_use]
    pub fn part_views(&self, values: &Values, parts: &[lc_model::ScenePart]) -> Vec<PartView> {
        let mut out: Vec<PartView> = parts
            .iter()
            .enumerate()
            .map(|(index, part)| PartView {
                ids: part.ids.clone(),
                name: self.fixture_kinds_name(&part.ids),
                what: Self::what(values, &part.ids, &part.effect),
                part_index: Some(index),
            })
            .collect();
        // Fixtures with values in no part: together while their values are the same.
        let mut rest: Vec<(lc_model::PartialLook, Vec<u32>)> = vec![];
        for (id, value) in values {
            if parts.iter().any(|part| part.ids.contains(id)) {
                continue;
            }
            match rest.iter_mut().find(|(x, _)| x == value) {
                Some((_, ids)) => ids.push(*id),
                None => rest.push((*value, vec![*id])),
            }
        }
        out.extend(rest.into_iter().map(|(_, ids)| PartView {
            name: self.fixture_kinds_name(&ids),
            what: Self::what(values, &ids, ""),
            ids,
            part_index: None,
        }));
        out
    }

    /// What a stored scene does, part by part, as [`Self::part_views`].
    #[must_use]
    pub fn scene_part_views(
        &self,
        scene: &lc_model::Scene,
        artist: Option<&lc_model::Artist>,
    ) -> Vec<PartView> {
        let parts: Vec<lc_model::ScenePart> = self
            .scene_effects(scene, artist)
            .into_iter()
            .map(|effect| lc_model::ScenePart {
                name: String::new(),
                ids: effect.ids.clone(),
                effect: effect.shape_name().to_owned(),
                fx: Some(effect),
            })
            .collect();
        self.part_views(&self.scene_values(scene, artist), &parts)
    }

    fn what(values: &Values, ids: &[u32], effect: &str) -> String {
        let has = |test: fn(&lc_model::PartialLook) -> bool| {
            ids.iter().any(|id| values.get(id).is_some_and(test))
        };
        let mut words: Vec<&str> = vec![];
        if !effect.is_empty() {
            words.push(effect);
        }
        if has(|values| values.dim.is_some()) {
            words.push("brightness");
        }
        if has(|values| values.hue.is_some() || values.sat.is_some()) {
            words.push("colour");
        }
        if has(|values| values.pan.is_some() || values.tilt.is_some()) {
            words.push("position");
        }
        if has(|values| values.zoom.is_some()) {
            words.push("zoom");
        }
        words.join(" · ")
    }
}
