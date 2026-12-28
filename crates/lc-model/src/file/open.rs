//! Opening a `.zhow`: parts that make no sense are left out, parts from a newer Zcenery are kept.

use crate::fixture_types;
use crate::{
    Effect, Fixture, FixtureType, FogLimit, Group, Header, MAX_FIXTURES, MAX_NOTES, MAX_UNIVERSES,
    OpenError, Palette, PartialLook, Piece, Power, Preset, Room, SavedState, Show, WalkInLights,
    clean_name,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// The top-level keys of a `.zhow` that this build reads; any other is kept in
/// [`Show::extra`]. A new field on [`Show`] must be added here too (a test checks it).
pub(crate) const KNOWN_KEYS: [&str; 20] = [
    "format",
    "version",
    "made_with",
    "name",
    "by",
    "from",
    "saved",
    "scenery",
    "types",
    "fixtures",
    "groups",
    "palettes",
    "presets",
    "playback",
    "setup",
    "festival",
    "walk",
    "room",
    "power",
    "smoke",
];

/// Whether app version `made_with` ("0.2.5") is newer than this build's.
pub(crate) fn newer_than_me(made_with: &str) -> bool {
    let parts = |version: &str| -> Vec<u32> {
        version
            .split('.')
            .map(|part| part.trim().parse().unwrap_or(0))
            .collect()
    };
    parts(made_with) > parts(crate::APP_VERSION)
}

/// Fixture numbers are JSON object keys (text); entries with a key that isn't a number are left out.
pub(crate) fn number_keys<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<u32, PartialLook>, D::Error> {
    let by_key = BTreeMap::<String, PartialLook>::deserialize(deserializer)?;
    Ok(by_key
        .into_iter()
        .filter_map(|(key, value)| Some((key.parse().ok()?, value)))
        .collect())
}

/// Every entry of a JSON list that reads as `T`; the rest is left out.
pub(super) fn each<T: serde::de::DeserializeOwned>(first: &[Value]) -> Vec<T> {
    first
        .iter()
        .filter_map(|x| serde_json::from_value(x.clone()).ok())
        .collect()
}

impl Show {
    /// Opens `.zhow` text. Like the prototype, parts that don't make sense are left out
    /// instead of refusing the whole show; a damaged or newer file is refused.
    ///
    /// # Errors
    /// Damaged text, another kind of file, a newer version, or missing main parts.
    pub fn open(text: &str) -> Result<Self, OpenError> {
        let header = Header::read(text)?;
        let json: Value = serde_json::from_str(text).map_err(|_| OpenError::NotJson)?;
        let (scenery, fixtures) = (list(&json, "scenery")?, list(&json, "fixtures")?);
        let mut show = Self {
            name: show_name(&header),
            author: author(&json),
            from: library_source(&json),
            saved: String::new(),
            scenery: sound_pieces(scenery),
            room: part::<Room>(&json, "room")
                .map(Room::fitted)
                .unwrap_or_default(),
            power: part::<Power>(&json, "power")
                .map(Power::fitted)
                .unwrap_or_default(),
            smoke: part::<FogLimit>(&json, "smoke")
                .map(FogLimit::fitted)
                .unwrap_or_default(),
            extra: unknown_parts(&json),
            newer: newer_maker(&json),
            setup: json.get("setup").filter(|x| x.is_object()).cloned(),
            ..Self::new("")
        };
        show.types.extend(library_fixture_types(&json));
        show.fixtures = sound_fixtures(fixtures, &show);
        show.read_groups_palettes_and_presets(&json);
        let ids: Vec<u32> = show.fixtures.iter().map(|fixture| fixture.id).collect();
        show.read_parts_that_name_fixtures(&json, &ids);
        Ok(show)
    }

    /// Groups, palettes and effect presets: at most 90 of each, names of at most 30 letters.
    fn read_groups_palettes_and_presets(&mut self, json: &Value) {
        if let Some(groups) = json.get("groups").and_then(Value::as_array) {
            self.groups = each(groups)
                .into_iter()
                .take(90)
                .map(|group: Group| Group {
                    name: group.name.chars().take(30).collect(),
                    ids: group.ids,
                })
                .collect();
        }
        if let Some(palettes) = json.get("palettes").and_then(Value::as_array) {
            self.palettes = each(palettes)
                .into_iter()
                .take(90)
                .map(|palette: Palette| Palette {
                    name: palette.name.chars().take(30).collect(),
                    values: palette.values,
                    aims: palette.aims.into_iter().take(512).collect(),
                })
                .filter(|palette| !palette.values.is_empty())
                .collect();
        }
        if let Some(presets) = json.get("presets").and_then(Value::as_array) {
            self.presets = each(presets)
                .into_iter()
                .take(90)
                .filter(|preset: &Preset| {
                    [preset.fx.rate, preset.fx.size, preset.fx.spread]
                        .into_iter()
                        .all(f64::is_finite)
                })
                .map(|preset| Preset {
                    name: preset.name.chars().take(30).collect(),
                    fx: Effect {
                        ids: vec![],
                        grp: String::new(),
                        ..preset.fx.cleaned()
                    },
                })
                .collect();
        }
    }

    /// The saved faders, the walk-in lights and the line-up: each keeps
    /// only fixtures that are in the show (`ids`).
    fn read_parts_that_name_fixtures(&mut self, json: &Value, ids: &[u32]) {
        self.playback = part::<SavedState>(json, "playback").map(|playback| playback.fit(ids));
        if let Some(mut walk) = part::<WalkInLights>(json, "walk") {
            walk.ids.retain(|id| ids.contains(id));
            walk.ids.dedup();
            self.walk = walk;
        }
        if let Some(lineup) = part::<crate::Lineup>(json, "festival") {
            self.lineup = lineup;
            self.lineup.clean();
            for artist in &mut self.lineup.artists {
                for own in &mut artist.fixtures {
                    own.id = own.id.filter(|id| ids.contains(id));
                    own.def = None;
                }
            }
        }
    }
}

/// A main part of the file that must be a list; without it the file is damaged.
fn list<'a>(json: &'a Value, key: &str) -> Result<&'a Vec<Value>, OpenError> {
    json.get(key)
        .and_then(Value::as_array)
        .ok_or(OpenError::Damaged)
}

/// One part of the file read as `T`, or None when it is missing or makes no sense.
fn part<T: serde::de::DeserializeOwned>(json: &Value, key: &str) -> Option<T> {
    json.get(key)
        .and_then(|value| serde_json::from_value(value.clone()).ok())
}

fn show_name(header: &Header) -> String {
    let name = clean_name(&header.name);
    if name.is_empty() {
        "Untitled".into()
    } else {
        name
    }
}

/// Who made the show: at most 40 letters, no control characters.
fn author(json: &Value) -> String {
    json.get("by")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .chars()
        .filter(|letter| !letter.is_control())
        .take(40)
        .collect()
}

/// The library entry the show came from: lower case letters, digits and dashes only.
fn library_source(json: &Value) -> String {
    json.get("from")
        .and_then(Value::as_str)
        .filter(|source| {
            source.len() <= 80
                && source
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        })
        .unwrap_or_default()
        .into()
}

/// The stage pieces whose place, size and turn are all real numbers.
fn sound_pieces(scenery: &[Value]) -> Vec<Piece> {
    each(scenery)
        .into_iter()
        .filter(|piece: &Piece| {
            [
                piece.x,
                piece.z,
                piece.width,
                piece.depth,
                piece.height,
                piece.rot,
            ]
            .into_iter()
            .all(f64::is_finite)
        })
        .collect()
}

/// Top-level parts this build doesn't know: kept for saving (see `crate::VERSION`).
fn unknown_parts(json: &Value) -> serde_json::Map<String, Value> {
    json.as_object()
        .into_iter()
        .flatten()
        .filter(|(key, _)| !KNOWN_KEYS.contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

/// The version that made the show, when it is newer than this build.
fn newer_maker(json: &Value) -> Option<String> {
    json.get("made_with")
        .and_then(Value::as_str)
        .filter(|made_with| newer_than_me(made_with))
        .map(str::to_owned)
}

/// The Open Fixture Library types saved in the show ("ofl1", "ofl2"...): each needs a
/// built-in look and its channels.
fn library_fixture_types(json: &Value) -> Vec<(String, FixtureType)> {
    let Some(types) = json.get("types").and_then(Value::as_object) else {
        return Vec::new();
    };
    types
        .iter()
        .filter_map(|(key, saved)| {
            let mut fixture_type = serde_json::from_value::<FixtureType>(saved.clone()).ok()?;
            let look_ok = fixture_type.look.as_deref().is_some_and(|look_name| {
                fixture_types::builtin()
                    .iter()
                    .any(|(builtin_key, _)| *builtin_key == look_name)
            });
            let key_ok = key.strip_prefix("ofl").is_some_and(|number| {
                !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
            });
            if !(look_ok && key_ok && fixture_type.channels.is_some()) {
                return None;
            }
            fixture_type.ofl = true;
            fixture_type.name = fixture_type.name.chars().take(30).collect();
            Some((key.clone(), fixture_type))
        })
        .collect()
}

/// The fixtures of a known type that hang on a truss of the show or stand at a real
/// place, each number once, with height, address, turn and notes kept within limits.
fn sound_fixtures(fixtures: &[Value], show: &Show) -> Vec<Fixture> {
    let mut sound: Vec<Fixture> = Vec::new();
    for fixture in each::<Fixture>(fixtures) {
        let placed = match &fixture.truss {
            Some(id) => fixture.along_truss.is_finite() && show.piece(id).is_some(),
            None => fixture.x.is_finite() && fixture.z.is_finite(),
        };
        let known_type = show.fixture_type(&fixture.kind).is_some();
        let new_number = sound.iter().all(|other| other.id != fixture.id);
        if known_type && placed && new_number {
            sound.push(within_limits(fixture));
        }
    }
    sound.truncate(MAX_FIXTURES);
    sound
}

fn within_limits(fixture: Fixture) -> Fixture {
    let or_zero = |number: f64| if number.is_finite() { number } else { 0.0 };
    Fixture {
        y: or_zero(fixture.y).clamp(0.0, 30.0),
        universe: fixture.universe.clamp(1, MAX_UNIVERSES),
        addr: fixture.addr.clamp(1, 512),
        rot: or_zero(fixture.rot).rem_euclid(360.0),
        tilt: fixture
            .tilt
            .filter(|tilt| tilt.is_finite())
            .map(|tilt| tilt.clamp(0.0, crate::MAX_TILT)),
        notes: fixture.notes.chars().take(MAX_NOTES).collect(),
        ..fixture
    }
}
