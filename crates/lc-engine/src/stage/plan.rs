//! The power and DMX planner (D183): what every circuit, phase and universe carries with every
//! fixture at full, and what supply the rig needs.

use lc_model::{Fixture, PieceKind, Power, Show};

use crate::{Engine, tr, trf};

/// Amps are worked out at this power factor: LED drivers and lamps draw a little more than
/// watts ÷ volts, so the plan stays on the safe side.
pub const POWER_FACTOR: f64 = 0.9;
/// A circuit or phase above this part of its breaker is too close to tripping.
pub const SAFE: f64 = 0.8;
/// One DMX line carries 32 devices; more need a splitter.
pub const DEVICES_PER_LINE: usize = 32;
/// Supplies the planner can ask for, in amps per phase.
const SINGLE: [f64; 2] = [16.0, 32.0];
const THREE: [f64; 4] = [16.0, 32.0, 63.0, 125.0];

/// One circuit with every fixture on it at full.
#[derive(Clone, Debug, PartialEq)]
pub struct CircuitLoad {
    pub name: String,
    pub fixtures: Vec<u32>,
    pub watts: f64,
    pub amps: f64,
    pub breaker: f64,
    /// The phase it goes on (0, 1 or 2) when the supply is three-phase.
    pub phase: usize,
}

impl CircuitLoad {
    /// How full the breaker is, 1 = at its limit.
    #[must_use]
    pub fn share(&self) -> f64 {
        self.amps / self.breaker.max(1.0)
    }
}

/// The supply the whole rig needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Supply {
    /// One phase of this many amps.
    Single(f64),
    /// Three phases of this many amps each (a CEE plug).
    Three(f64),
    /// More than the biggest three-phase supply: split the rig.
    TooMuch,
}

impl Supply {
    /// The supply in words.
    #[must_use]
    pub fn text(self, volts: f64) -> String {
        match self {
            Self::Single(amps) => trf("Single phase {} A, {} V", &[&amps, &volts]),
            Self::Three(amps) => trf("Three-phase {} A (CEE {} A)", &[&amps, &amps]),
            Self::TooMuch => {
                tr("More than 125 A three-phase: split the rig over more supplies").to_owned()
            }
        }
    }
}

/// The rig's power at full.
#[derive(Clone, Debug, PartialEq)]
pub struct PowerPlan {
    pub volts: f64,
    pub circuits: Vec<CircuitLoad>,
    pub watts: f64,
    pub amps: f64,
    /// Amps on each phase when the circuits are spread over three.
    pub phases: [f64; 3],
    pub supply: Supply,
    /// Fixture types whose watts are a typical figure, not the fixture's own data.
    pub estimated: Vec<String>,
}

/// One DMX universe: what is used and what is wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniverseUse {
    pub universe: u16,
    pub fixtures: usize,
    /// Channels taken, of 512.
    pub used: u32,
    /// The last address taken.
    pub highest: u16,
    /// Fixtures that share channels: (first, second).
    pub overlaps: Vec<(u32, u32)>,
    /// Fixtures that run past channel 512.
    pub beyond: Vec<u32>,
}

/// The circuit a fixture is on by default: its truss's (legs included), else the floor's.
#[must_use]
pub fn default_circuit(show: &Show, fixture: &Fixture) -> String {
    let trusses: Vec<&str> = show
        .scenery
        .iter()
        .filter(|piece| piece.kind == PieceKind::Truss)
        .map(|piece| piece.id.as_str())
        .collect();
    fixture
        .truss
        .as_deref()
        .and_then(|id| trusses.iter().position(|truss| *truss == id))
        .and_then(|index| show.truss_names().get(index).cloned())
        .unwrap_or_else(|| tr("Floor").to_owned())
}

/// A fixture type's watts at full: typed in, else from its data, else 0.
#[must_use]
pub fn type_watts(show: &Show, key: &str) -> (f64, bool) {
    if let Some(watts) = show.power.watts.get(key) {
        return (*watts, false);
    }
    let kind = show.fixture_type(key);
    let from_data = kind
        .as_ref()
        .is_some_and(|kind| kind.ofl && kind.watts.is_some());
    // Shows saved before D183 keep imported types without watts: use the
    // typical figure of the built-in type they look like.
    let watts = kind.as_ref().and_then(|kind| {
        kind.watts.or_else(|| {
            kind.look
                .as_deref()
                .and_then(|look| show.fixture_type(look))
                .and_then(|look| look.watts)
        })
    });
    (watts.unwrap_or(0.0), !from_data)
}

/// The circuit a fixture is on.
#[must_use]
pub fn circuit_of(show: &Show, fixture: &Fixture) -> String {
    show.power
        .circuits
        .get(&fixture.id)
        .cloned()
        .unwrap_or_else(|| default_circuit(show, fixture))
}

/// Every circuit with its fixtures at full, the phases and the supply (D183).
#[must_use]
pub fn power_plan(show: &Show) -> PowerPlan {
    let power = &show.power;
    let volts = power.volts.max(1.0);
    let mut circuits: Vec<CircuitLoad> = Vec::new();
    let mut estimated: Vec<String> = Vec::new();
    for fixture in &show.fixtures {
        let (watts, guess) = type_watts(show, &fixture.kind);
        if guess {
            let name = show
                .fixture_type(&fixture.kind)
                .map_or_else(|| fixture.kind.clone(), |kind| kind.name.clone());
            if !estimated.contains(&name) {
                estimated.push(name);
            }
        }
        let name = circuit_of(show, fixture);
        let index = circuits
            .iter()
            .position(|circuit| circuit.name == name)
            .unwrap_or_else(|| {
                circuits.push(CircuitLoad {
                    breaker: power.breakers.get(&name).copied().unwrap_or(Power::BREAKER),
                    name,
                    fixtures: Vec::new(),
                    watts: 0.0,
                    amps: 0.0,
                    phase: 0,
                });
                circuits.len() - 1
            });
        let circuit = &mut circuits[index];
        circuit.fixtures.push(fixture.id);
        circuit.watts += watts;
        circuit.amps = circuit.watts / volts / POWER_FACTOR;
    }
    // Spread over three phases: the biggest circuit first, each on the emptiest phase.
    let mut order: Vec<usize> = (0..circuits.len()).collect();
    order.sort_by(|one, other| circuits[*other].amps.total_cmp(&circuits[*one].amps));
    let mut phases = [0.0f64; 3];
    for index in order {
        let phase = (0..3)
            .min_by(|one, other| phases[*one].total_cmp(&phases[*other]))
            .unwrap_or(0);
        phases[phase] += circuits[index].amps;
        circuits[index].phase = phase;
    }
    let watts: f64 = circuits.iter().map(|circuit| circuit.watts).sum();
    let amps = watts / volts / POWER_FACTOR;
    let top = phases.iter().copied().fold(0.0, f64::max);
    let supply = SINGLE
        .iter()
        .find(|rating| amps <= *rating * SAFE)
        .map(|rating| Supply::Single(*rating))
        .or_else(|| {
            THREE
                .iter()
                .find(|rating| top <= *rating * SAFE)
                .map(|rating| Supply::Three(*rating))
        })
        .unwrap_or(Supply::TooMuch);
    PowerPlan {
        volts,
        circuits,
        watts,
        amps,
        phases,
        supply,
        estimated,
    }
}

impl Engine {
    /// A fixture type's watts at full: typed in, else from its data, else 0.
    #[must_use]
    pub fn type_watts(&self, key: &str) -> (f64, bool) {
        type_watts(&self.show, key)
    }

    /// The circuit a fixture is on.
    #[must_use]
    pub fn circuit_of(&self, fixture: &Fixture) -> String {
        circuit_of(&self.show, fixture)
    }

    /// Every circuit with its fixtures at full, the phases and the supply (D183).
    #[must_use]
    pub fn power_plan(&self) -> PowerPlan {
        power_plan(&self.show)
    }

    /// Every universe in use: channels, the last address, overlaps and fixtures past 512.
    #[must_use]
    pub fn dmx_plan(&self) -> Vec<UniverseUse> {
        let mut universes: Vec<u16> = self
            .show
            .fixtures
            .iter()
            .map(|fixture| fixture.universe)
            .collect();
        universes.sort_unstable();
        universes.dedup();
        universes
            .into_iter()
            .map(|universe| {
                let mut on: Vec<(&Fixture, u16)> = self
                    .show
                    .fixtures
                    .iter()
                    .filter(|fixture| fixture.universe == universe)
                    .map(|fixture| (fixture, self.show.footprint(fixture).max(1)))
                    .collect();
                on.sort_by_key(|(fixture, _)| (fixture.addr, fixture.id));
                let mut taken = [false; 512];
                let mut overlaps = Vec::new();
                let mut beyond = Vec::new();
                for (index, (fixture, size)) in on.iter().enumerate() {
                    let last = u32::from(fixture.addr) + u32::from(*size) - 1;
                    if last > 512 {
                        beyond.push(fixture.id);
                    }
                    for channel in u32::from(fixture.addr.max(1))..=last.min(512) {
                        taken[channel as usize - 1] = true;
                    }
                    for (other, other_size) in &on[index + 1..] {
                        if other.addr < fixture.addr + size
                            && fixture.addr < other.addr + other_size
                        {
                            overlaps.push((fixture.id, other.id));
                        }
                    }
                }
                let highest = on
                    .iter()
                    .map(|(fixture, size)| fixture.addr + size - 1)
                    .max()
                    .unwrap_or(0);
                UniverseUse {
                    universe,
                    fixtures: on.len(),
                    used: u32::try_from(taken.iter().filter(|channel| **channel).count())
                        .unwrap_or(0),
                    highest,
                    overlaps,
                    beyond,
                }
            })
            .collect()
    }

    /// Puts a fixture on a circuit; its default circuit takes it back.
    pub fn set_circuit(&mut self, id: u32, circuit: &str) {
        let Some(fixture) = self.show.fixture(id).cloned() else {
            return;
        };
        if circuit == default_circuit(&self.show, &fixture) {
            self.show.power.circuits.remove(&id);
        } else {
            self.show.power.circuits.insert(id, circuit.to_owned());
        }
        self.changed();
        self.say(&trf("{} is on circuit {}", &[&fixture.name, &circuit]));
    }

    /// A circuit's breaker in amps.
    pub fn set_breaker(&mut self, circuit: &str, amps: f64) {
        if (amps - Power::BREAKER).abs() < 1e-9 {
            self.show.power.breakers.remove(circuit);
        } else {
            self.show.power.breakers.insert(circuit.to_owned(), amps);
        }
        self.changed();
    }

    /// The mains voltage: 230 or 120.
    pub fn set_volts(&mut self, volts: f64) {
        self.show.power.volts = volts;
        self.changed();
    }

    /// Watts typed in for a fixture type; `None` goes back to its data.
    pub fn set_type_watts(&mut self, key: &str, watts: Option<f64>) {
        match watts {
            Some(watts) => self.show.power.watts.insert(key.to_owned(), watts.max(0.0)),
            None => self.show.power.watts.remove(key),
        };
        self.changed();
    }
}

#[cfg(test)]
#[path = "../../tests/stage/plan.rs"]
mod tests;
