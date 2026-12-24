//! One fixture: where it hangs, its DMX address and its type.

use crate::is_zero;

use serde::{Deserialize, Serialize};

use crate::{MAX_UNIVERSES, Show};

/// A patched fixture: on a truss (`truss` + offset `t` along it) or standing at `x`/`z`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fixture {
    pub id: u32,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "u")]
    pub universe: u16,
    pub addr: u16,
    pub truss: Option<String>,
    #[serde(rename = "t", default)]
    pub along_truss: f64,
    /// Where on its truss: under it (the default) or on one of its legs.
    #[serde(default, skip_serializing_if = "TrussSide::is_under")]
    pub side: TrussSide,
    /// Height on the leg, in metres (fixtures on a leg only).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub y: f64,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub z: f64,
    /// Which way it is turned, in degrees around the vertical, clockwise from above; 0
    /// faces the audience. A moving head's pan counts from here, a par shines this way.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rot: f64,
    /// How far a light without motors is tilted by hand, in degrees from straight down
    /// (hanging) or straight up (standing) towards the way it is turned (Zyad, 24 Dec:
    /// aimed in Scenery, not by DMX). None: its type's usual aim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tilt: Option<f64>,
    /// Its RDM id, once a scan of the DMX line found it (D211); the health watch asks it
    /// how it is doing during the show (D226).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rdm: Option<u64>,
    /// Your own colour for it (Zyad, 21 Dec: fixture personalities), set in Studio and
    /// shown on Zcenery Live with its name.
    #[serde(rename = "colour", default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<[u8; 3]>,
    /// Your notes about it (what to watch for, who owns it), shown on Zcenery Live.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// Parts a newer Zcenery wrote that this one doesn't know: kept as they are, so
    /// saving here doesn't lose them.
    #[serde(flatten)]
    pub extra: crate::Extra,
}

/// Where a fixture sits on its truss: under it, or on the left or right leg (seen from the audience).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrussSide {
    #[default]
    Under,
    Left,
    Right,
}

impl TrussSide {
    pub const ALL: [Self; 3] = [Self::Under, Self::Left, Self::Right];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Under => "Under",
            Self::Left => "Left leg",
            Self::Right => "Right leg",
        }
    }

    #[must_use]
    pub const fn is_under(&self) -> bool {
        matches!(self, Self::Under)
    }
}

/// How far a hanging light without motors points away from straight down, when neither
/// it nor its type says.
pub const HANGING_TILT: f64 = 25.0;

/// The most a fixed light can be tilted by hand: level.
pub const MAX_TILT: f64 = 90.0;

impl Show {
    #[must_use]
    pub fn fixture(&self, id: u32) -> Option<&Fixture> {
        self.fixtures.iter().find(|fixture| fixture.id == id)
    }

    /// How far a light without motors is tilted: its own tilt, else its type's aim when it
    /// hangs, else straight down a little ([`HANGING_TILT`]) or straight up when it stands.
    #[must_use]
    pub fn fixed_tilt(&self, fixture: &Fixture) -> f64 {
        fixture.tilt.unwrap_or_else(|| {
            if fixture.truss.is_none() {
                0.0
            } else {
                self.fixture_type(&fixture.kind)
                    .and_then(|kind_type| kind_type.aim)
                    .unwrap_or(HANGING_TILT)
            }
        })
    }

    #[must_use]
    pub fn footprint(&self, fixture: &Fixture) -> u16 {
        self.fixture_type(&fixture.kind)
            .map_or(1, |kind_type| kind_type.footprint())
    }

    /// Another fixture whose channels overlap `addr .. addr+n` in universe `u`. Fixture
    /// `skip` on exactly the address of a 1-channel fixture of the same type is a multipatch (several
    /// lamps on one dimmer channel, D116), not a clash.
    #[must_use]
    pub fn clash(&self, skip: Option<u32>, universe: u16, addr: u16, n: u16) -> Option<&Fixture> {
        let me = skip.and_then(|id| self.fixture(id));
        self.fixtures.iter().find(|other| {
            Some(other.id) != skip
                && other.universe == universe
                && other.addr < addr + n
                && addr < other.addr + self.footprint(other)
                && !me.is_some_and(|fixture| {
                    fixture.kind == other.kind && other.addr == addr && n == 1
                })
        })
    }

    /// The first address in universe `u` where `n` channels fit.
    #[must_use]
    pub fn next_free(&self, skip: Option<u32>, universe: u16, n: u16) -> Option<u16> {
        (1..=512u16)
            .take_while(|address| address + n - 1 <= 512)
            .find(|&address| self.clash(skip, universe, address, n).is_none())
    }

    /// Highest used channel of a universe.
    #[must_use]
    pub fn universe_len(&self, universe: u16) -> usize {
        self.fixtures
            .iter()
            .filter(|fixture| fixture.universe == universe)
            .map(|fixture| usize::from(fixture.addr + self.footprint(fixture) - 1))
            .max()
            .unwrap_or(0)
            .min(512)
    }

    /// The universes that have fixtures, in order.
    #[must_use]
    pub fn universes(&self) -> Vec<u16> {
        let mut universe: Vec<u16> = self
            .fixtures
            .iter()
            .map(|fixture| fixture.universe)
            .collect();
        universe.sort_unstable();
        universe.dedup();
        universe
    }

    /// Makes a new fixture of a type: next number, preferred universe, next free address.
    #[must_use]
    pub fn new_fixture(
        &self,
        kind: &str,
        truss: Option<(&str, f64)>,
        floor: [f64; 2],
    ) -> Option<Fixture> {
        let kind_type = self.fixture_type(kind)?;
        let n = kind_type.footprint();
        let mut id = self
            .fixtures
            .iter()
            .filter(|fixture| fixture.kind == kind)
            .map(|fixture| fixture.id)
            .chain([kind_type.base - 1])
            .max()?
            + 1;
        // A swapped fixture keeps its number, so another type can hold this one already.
        while self.fixture(id).is_some() {
            id += 1;
        }
        let mut universe = kind_type.universe.unwrap_or(1);
        while universe < MAX_UNIVERSES && self.next_free(None, universe, n).is_none() {
            universe += 1;
        }
        let addr = self.next_free(None, universe, n)?;
        Some(Fixture {
            extra: Default::default(),
            tilt: None,
            id,
            name: format!("{} {}", kind_type.name, id - kind_type.base + 1),
            kind: kind.into(),
            universe,
            addr,
            truss: truss.map(|(piece, _)| piece.to_owned()),
            along_truss: truss.map_or(0.0, |(_, along)| along),
            side: TrussSide::Under,
            y: 0.0,
            x: floor[0],
            z: floor[1],
            rot: 0.0,
            rdm: None,
            tag: None,
            notes: String::new(),
        })
    }

    /// Where a fixture is in metres: x across, y up, z towards the audience.
    #[must_use]
    pub fn position(&self, fixture: &Fixture) -> [f64; 3] {
        match fixture.truss.as_deref().and_then(|id| self.piece(id)) {
            Some(piece) => {
                let axis = piece.axis();
                match fixture.side {
                    TrussSide::Under => [
                        piece.x + axis[0] * fixture.along_truss,
                        piece.height - 0.35,
                        piece.z + axis[1] * fixture.along_truss,
                    ],
                    // On a leg: at its end of the truss, just inside it, at its height.
                    leg => {
                        let end = (piece.width / 2.0 - 0.3)
                            * if leg == TrussSide::Left { -1.0 } else { 1.0 };
                        let y = fixture.y.clamp(0.4, (piece.height - 0.4).max(0.4));
                        [piece.x + axis[0] * end, y, piece.z + axis[1] * end]
                    }
                }
            }
            None => [
                fixture.x,
                self.ground_at(fixture.x, fixture.z) + 0.2,
                fixture.z,
            ],
        }
    }
}
