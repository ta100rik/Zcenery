//! Fixtures found on the DMX line with RDM (D211): what each one said about itself, whether
//! the show already has it, whether its address clashes with another one on the line, and
//! patching the new ones.

use lc_model::fixture_types;

use crate::{Engine, Place, tr, trf};

/// One fixture that answered on the line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// Its RDM id: manufacturer (16 bits) and device (32 bits).
    pub uid: u64,
    pub maker: String,
    pub model: String,
    /// The name someone gave it on the fixture (may be empty).
    pub label: String,
    /// DMX channels it takes in its current mode, and its start address (1..512, 0: none).
    pub footprint: u16,
    pub address: u16,
}

impl Found {
    /// "Robe · Spot 1" style name for lists.
    #[must_use]
    pub fn name(&self) -> String {
        let model = if self.model.is_empty() {
            tr("Fixture")
        } else {
            &self.model
        };
        if self.label.is_empty() {
            model.to_owned()
        } else {
            format!("{model} · {}", self.label)
        }
    }

    /// The id as RDM tools show it: MMMM:DDDDDDDD.
    #[must_use]
    pub fn uid_text(&self) -> String {
        format!("{:04X}:{:08X}", self.uid >> 32, self.uid & 0xFFFF_FFFF)
    }

    fn overlaps(&self, other: &Self) -> bool {
        self.address > 0
            && other.address > 0
            && self.address < other.address + other.footprint.max(1)
            && other.address < self.address + self.footprint.max(1)
    }
}

/// What the console makes of a found fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The show already has a fixture at its address (that fixture's number).
    InShow(u32),
    /// New: it can be patched.
    New,
    /// Its channels overlap another fixture on the line (that one's place in the list): one
    /// of the two needs another address on the fixture itself.
    Clash(usize),
    /// Its channels overlap a fixture in the show that starts elsewhere (that one's
    /// number): it needs another address on the fixture before it can be patched.
    Taken(u32),
    /// It has no DMX address (footprint 0 or not set).
    NoAddress,
}

impl Engine {
    /// What each found fixture is for this show, on universe `universe`.
    #[must_use]
    pub fn rdm_states(&self, found: &[Found], universe: u16) -> Vec<State> {
        found
            .iter()
            .enumerate()
            .map(|(index, one)| {
                if one.address == 0 || one.footprint == 0 {
                    return State::NoAddress;
                }
                if let Some(other) = found
                    .iter()
                    .enumerate()
                    .find(|(at, other)| *at != index && one.overlaps(other))
                {
                    return State::Clash(other.0);
                }
                if let Some(fixture) = self
                    .show
                    .fixtures
                    .iter()
                    .find(|f| f.universe == universe && f.addr == one.address)
                {
                    return State::InShow(fixture.id);
                }
                match self.show.clash(None, universe, one.address, one.footprint) {
                    Some(fixture) => State::Taken(fixture.id),
                    None => State::New,
                }
            })
            .collect()
    }

    /// Remembers the RDM id of every found fixture the show already has, so the health watch
    /// can ask it how it is doing (D226). Returns how many changed.
    pub fn rdm_remember(&mut self, found: &[Found], universe: u16) -> usize {
        let states = self.rdm_states(found, universe);
        let mut changed = 0;
        for (one, state) in found.iter().zip(states) {
            if let State::InShow(id) = state
                && let Some(fixture) = self.show.fixtures.iter_mut().find(|f| f.id == id)
                && fixture.rdm != Some(one.uid)
            {
                fixture.rdm = Some(one.uid);
                changed += 1;
            }
        }
        if changed > 0 {
            self.changed();
        }
        changed
    }

    /// The fixtures the health watch asks (D226): their RDM ids per universe.
    #[must_use]
    pub fn rdm_watch(&self) -> std::collections::BTreeMap<u16, Vec<u64>> {
        let mut watch: std::collections::BTreeMap<u16, Vec<u64>> = Default::default();
        for fixture in &self.show.fixtures {
            if let Some(uid) = fixture.rdm {
                watch.entry(fixture.universe).or_default().push(uid);
            }
        }
        watch
    }

    /// Patches the new fixtures (not the clashing ones) at their own addresses: each gets a
    /// type with its real footprint that looks like the built-in type its model sounds like.
    /// Returns what to tell the operator.
    pub fn rdm_patch(&mut self, found: &[Found], universe: u16) -> String {
        let states = self.rdm_states(found, universe);
        let mut added = 0;
        for (one, state) in found.iter().zip(&states) {
            if *state != State::New {
                continue;
            }
            let look = guess_look(&format!("{} {}", one.maker, one.model));
            let Some(base) = fixture_types::builtin()
                .iter()
                .find(|(key, _)| *key == look)
                .map(|(_, kind)| kind)
            else {
                continue;
            };
            let name = if one.model.is_empty() {
                base.name.clone()
            } else {
                one.model.clone()
            };
            let key = self.show.add_type(lc_model::FixtureType {
                name,
                maker: (!one.maker.is_empty()).then(|| one.maker.clone()),
                mode: Some(format!("{} ch", one.footprint)),
                channels: Some(one.footprint),
                look: Some(look.to_owned()),
                ..base.clone()
            });
            let Some(id) = self.add_fixture(&key, Place::Auto) else {
                break;
            };
            if let Some(fixture) = self.show.fixtures.iter_mut().find(|f| f.id == id) {
                fixture.name = one.name().chars().take(40).collect();
                fixture.rdm = Some(one.uid);
            }
            if self.patch(id, universe, one.address) {
                added += 1;
            } else {
                // Can't happen for a New one; don't leave it unpatched in the show.
                self.delete_fixtures(&[id]);
            }
        }
        self.changed();
        let clashes = states
            .iter()
            .filter(|state| matches!(state, State::Clash(_) | State::Taken(_)))
            .count();
        let mut text = trf("{} fixtures patched from the DMX line", &[&added]);
        if clashes > 0 {
            text.push_str(&trf(
                " · {} share channels with another fixture: move them to a free address first",
                &[&clashes],
            ));
        }
        self.say(&text);
        text
    }
}

/// The built-in type a fixture type's name sounds like.
#[must_use]
fn guess_look(name: &str) -> &'static str {
    let s = name.to_lowercase();
    let has = |list: &[&str]| list.iter().any(|word| s.contains(word));
    if has(&["haze", "mdg", "unique"]) {
        "hazer"
    } else if has(&["fog", "smoke"]) {
        "fog"
    } else if has(&["laser"]) {
        "laser"
    } else if has(&["strob", "atomic", "jdc"]) {
        "strobe"
    } else if has(&["blind", "molefay", "mole", "dwe", "audience"]) {
        "blinder"
    } else if has(&["beam", "sharpy"]) {
        "beam"
    } else if has(&["wash", "aura", "mac 700w"]) {
        "wash"
    } else if has(&["spot", "bmfl", "mac", "robe", "viper", "moving", "head"]) {
        "spot"
    } else if has(&[
        "source 4",
        "source four",
        "ers",
        "ellips",
        "leko",
        "profile",
        "zoomspot",
    ]) {
        "profile"
    } else if has(&["fresnel", " pc", "plano"]) || s == "pc" {
        "fresnel"
    } else if has(&["bar", "batten", "strip", "cyc", "pixel", "sunstrip"]) {
        "bar"
    } else {
        "par"
    }
}

#[cfg(test)]
#[path = "../../tests/stage/rdm.rs"]
mod tests;
