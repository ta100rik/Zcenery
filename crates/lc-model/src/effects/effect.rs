//! An effect: which attribute moves, how fast and how far.

use serde::{Deserialize, Serialize};

use crate::{Attribute, Order, OwnBeat, PartialLook, SHAPES, Shape, Step};

pub(crate) fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

/// A running effect on one attribute of some fixtures.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    pub attr: Attribute,
    pub shape: Shape,
    /// Cycles per second.
    pub rate: f64,
    /// Size in the attribute's units.
    pub size: f64,
    /// Phase spread over the fixtures, in degrees.
    pub spread: f64,
    /// Values the effect sets while running (e.g. full saturation for a rainbow).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<PartialLook>,
    /// A second attribute that moves with the same wave a quarter cycle later: Pan with Tilt
    /// makes a circle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<Attribute>,
    pub ids: Vec<u32>,
    #[serde(default)]
    pub grp: String,
    /// Speed as beats per cycle, following the tempo (D224); when set it wins over `rate`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beats: Option<f64>,
    /// Its own beat; none: it follows the beat of the show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_beat: Option<OwnBeat>,
    /// The looks it goes between; with steps, the shape and the size do nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    /// How much of each step goes to getting there: 0 snaps, 1 never stands still.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub fade: f64,
    /// How it runs over its lights.
    #[serde(default, skip_serializing_if = "Order::is_plain")]
    pub order: Order,
}

/// The tempo the effect clock counts in: at it, one beat is half a second (D224).
pub const EFFECT_BPM: f64 = 120.0;

/// The kinds of effect, as the effect library groups them (by the attribute an effect moves).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    Intensity,
    Colour,
    Movement,
    Beam,
}

impl EffectKind {
    pub const ALL: [Self; 4] = [Self::Intensity, Self::Colour, Self::Movement, Self::Beam];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Intensity => "Intensity",
            Self::Colour => "Colour",
            Self::Movement => "Movement",
            Self::Beam => "Beam",
        }
    }

    /// The attribute its icon shows.
    #[must_use]
    pub const fn attr(self) -> Attribute {
        match self {
            Self::Intensity => Attribute::Dim,
            Self::Colour => Attribute::Hue,
            Self::Movement => Attribute::Pan,
            Self::Beam => Attribute::Zoom,
        }
    }
}

impl Effect {
    /// An effect shape on a group (D224): `attr` moves in `shape`, one cycle every `beats`
    /// beats, `size` in the attribute's units. A wave or chase runs across the group; a
    /// fan opens from its middle.
    #[must_use]
    pub fn shaped(attr: Attribute, shape: Shape, beats: f64, size: f64) -> Self {
        let beats = beats.clamp(0.25, 64.0);
        Self {
            attr,
            shape,
            rate: EFFECT_BPM / 60.0 / beats,
            size,
            spread: if shape == Shape::Fan { 0.0 } else { 360.0 },
            // A colour shape needs colour to show: full saturation under it.
            base: (attr == Attribute::Hue).then(|| PartialLook {
                sat: Some(100.0),
                ..PartialLook::default()
            }),
            with: None,
            ids: vec![],
            grp: String::new(),
            beats: Some(beats),
            own_beat: None,
            steps: vec![],
            fade: 0.0,
            order: Order::default(),
        }
    }

    /// Cycles per second of the effect clock (which runs at the tempo).
    #[must_use]
    pub fn cycles_per_sec(&self) -> f64 {
        self.beats
            .filter(|beats| *beats > 0.0)
            .map_or(self.rate, |beats| EFFECT_BPM / 60.0 / beats)
    }

    /// The attribute it is about, for its picture: movement stands out most, then colour.
    #[must_use]
    pub fn main_attribute(&self) -> Attribute {
        const MOST_STRIKING_FIRST: [Attribute; 6] = [
            Attribute::Pan,
            Attribute::Tilt,
            Attribute::Hue,
            Attribute::Sat,
            Attribute::Zoom,
            Attribute::Dim,
        ];
        MOST_STRIKING_FIRST
            .into_iter()
            .find(|attr| self.changes(*attr))
            .unwrap_or(self.attr)
    }

    /// Beats one cycle takes.
    #[must_use]
    pub fn beats_per_cycle(&self) -> f64 {
        EFFECT_BPM / 60.0 / self.cycles_per_sec()
    }

    /// What to call it when nobody gave it a name: "Fan · Movement".
    #[must_use]
    pub fn plain_name(&self) -> String {
        if !self.steps.is_empty() {
            return "My effect".to_owned();
        }
        let moves = match self.kind() {
            EffectKind::Intensity => "Brightness",
            kind => kind.name(),
        };
        format!("{} · {moves}", self.shape_name())
    }

    /// The name of its shape; "Effect" for one the shape editor does not offer.
    #[must_use]
    pub fn shape_name(&self) -> &'static str {
        if !self.steps.is_empty() {
            return "My effect";
        }
        SHAPES
            .iter()
            .find(|(shape, _)| *shape == self.shape)
            .map_or("Effect", |(_, name)| *name)
    }

    #[must_use]
    pub fn kind(&self) -> EffectKind {
        match self.main_attribute() {
            Attribute::Dim => EffectKind::Intensity,
            Attribute::Hue | Attribute::Sat => EffectKind::Colour,
            Attribute::Pan | Attribute::Tilt => EffectKind::Movement,
            Attribute::Zoom => EffectKind::Beam,
        }
    }
}
