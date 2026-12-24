//! The show: the stage, the fixtures, groups, your own colours and effects, and the line-up.

use crate::{
    Fixture, FixtureType, FogLimit, Group, Palette, Piece, Power, Preset, Room, SavedState,
    WalkInLights, clean_name,
};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Show {
    pub name: String,
    /// Who made it (D151): the library names the designer of a show it gives out.
    #[serde(rename = "by", default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    /// The website library's file it came from (D152), kept so a show built on it links back.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub from: String,
    #[serde(default)]
    pub saved: String,
    pub scenery: Vec<Piece>,
    /// Imported fixture types (keys `ofl1`, `ofl2` …); built-in types are not saved.
    #[serde(default)]
    pub types: BTreeMap<String, FixtureType>,
    pub fixtures: Vec<Fixture>,
    /// The operator's own groups (D47); the automatic ones are not saved.
    #[serde(default)]
    pub groups: Vec<Group>,
    /// The operator's own colours and positions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub palettes: Vec<Palette>,
    /// The operator's own effect presets.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presets: Vec<Preset>,
    /// How the console stood when the show was saved (D89). Filled only while saving.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playback: Option<SavedState>,
    /// The console setup saved with the show (D89): the DMX outputs. The app
    /// reads and writes it; the model keeps it as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup: Option<Value>,
    /// The line-up (D103): the artists on this stage, their songs and scenes.
    #[serde(
        rename = "festival",
        default,
        skip_serializing_if = "crate::Lineup::is_empty"
    )]
    pub lineup: crate::Lineup,
    /// Walk-in and walk-out lamps (D138): on from start-up in their own look.
    #[serde(default, skip_serializing_if = "WalkInLights::is_empty")]
    pub walk: WalkInLights,
    /// The room the stage stands in (D163), in metres.
    #[serde(default)]
    pub room: Room,
    /// Power planning (D183): the mains voltage, breakers, circuits and watts changed by hand.
    #[serde(default, skip_serializing_if = "Power::is_default")]
    pub power: Power,
    /// The fog and haze safety limit (D227).
    #[serde(default, skip_serializing_if = "FogLimit::is_default")]
    pub smoke: FogLimit,
    /// Parts a newer Zcenery wrote that this one doesn't know: kept as they are, so
    /// saving here doesn't lose them.
    #[serde(flatten)]
    pub extra: crate::Extra,
    /// Opened from a newer Zcenery (the version it was made with), so the screens can say
    /// that some parts are kept but not shown. Never saved.
    #[serde(skip)]
    pub newer: Option<String>,
}

impl Show {
    /// An empty floor (Start from scratch).
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            newer: None,
            extra: Default::default(),
            name: name.into(),
            author: String::new(),
            from: String::new(),
            saved: String::new(),
            scenery: vec![],
            types: BTreeMap::new(),
            fixtures: vec![],
            groups: vec![],
            palettes: vec![],
            presets: vec![],
            playback: None,
            setup: None,
            lineup: crate::Lineup::default(),
            walk: WalkInLights::default(),
            room: Room::default(),
            power: Power::default(),
            smoke: FogLimit::default(),
        }
    }

    /// The venue's rig as a template (D196): the room, stage, trusses, fixtures, patch,
    /// groups, palettes, presets, walk-in lamps, power and DMX outputs, without the line-up,
    /// who made it or how the console stood.
    #[must_use]
    pub fn venue_template(&self, name: &str) -> Self {
        let mut venue = self.clone();
        venue.name = clean_name(name);
        venue.author = String::new();
        venue.from = String::new();
        venue.saved = String::new();
        venue.playback = None;
        venue.lineup = crate::Lineup::default();
        venue
    }

    /// The example shows on the start screen: Koningsdag-2027, a festival main stage and three
    /// venues based on real ones, under made-up names, each with a line-up (`data/examples/`, D108,
    /// D116, D139). Read once; open one with `.clone()`.
    #[must_use]
    pub fn examples() -> &'static [Self] {
        static ALL: std::sync::LazyLock<Vec<Show>> = std::sync::LazyLock::new(|| {
            let venue = |text: &str| Show::open(text).unwrap_or_else(|_| Show::example());
            vec![
                Show::example(),
                venue(include_str!(
                    "../../../../data/examples/Polderpop-Hoofdpodium.zhow"
                )),
                venue(include_str!("../../../../data/examples/Podium-Kelder.zhow")),
                venue(include_str!("../../../../data/examples/Clubzaal-West.zhow")),
                venue(include_str!(
                    "../../../../data/examples/Schoolzaal-Oost.zhow"
                )),
            ]
        });
        &ALL
    }

    /// Koningsdag-2027: two trusses, 19 fixtures, three artists with songs of scenes and
    /// effects, and the front pars as walk-in lamps (`data/examples/`, D139).
    #[must_use]
    pub fn example() -> Self {
        Self::open(include_str!(
            "../../../../data/examples/Koningsdag-2027.zhow"
        ))
        .unwrap_or_else(|_| Self::new("Koningsdag-2027"))
    }
}
