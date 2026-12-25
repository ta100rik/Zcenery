//! One scene of a song.

use super::{is_zero, some};
use crate::{Effect, PartialLook, Special, Trigger};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// An effect in a scene: on a group (by name) or on single fixtures.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneEffect {
    #[serde(default)]
    pub grp: Option<String>,
    #[serde(default)]
    pub ids: Vec<u32>,
    #[serde(
        serialize_with = "write_effect_without_fixtures",
        deserialize_with = "effect_without_fixtures"
    )]
    pub fx: Effect,
}

/// Writes a scene's effect without its fixtures (`ids`) and group (`grp`): the scene
/// effect around it holds those, so the file says them once.
fn write_effect_without_fixtures<S: serde::Serializer>(
    effect: &Effect,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut json = serde_json::to_value(effect).map_err(serde::ser::Error::custom)?;
    if let Some(object) = json.as_object_mut() {
        object.remove("ids");
        object.remove("grp");
    }
    json.serialize(serializer)
}

/// A scene's effect is stored without its fixtures; they come from the group.
fn effect_without_fixtures<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Effect, D::Error> {
    let mut json = Value::deserialize(deserializer)?;
    if let Some(object) = json.as_object_mut() {
        object.entry("ids").or_insert_with(|| Value::Array(vec![]));
    }
    serde_json::from_value(json).map_err(serde::de::Error::custom)
}

/// One scene (`.zcene`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub name: String,
    #[serde(default)]
    pub trig: Trigger,
    /// Seconds (Time) or the bar (Bar).
    #[serde(default)]
    pub at: f64,
    #[serde(default)]
    pub fade: f64,
    /// In a mini .zong: how long it stays before the next scene.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub hold: f64,
    /// Values per group name: the venue's group plus what is merged into it.
    #[serde(rename = "g", default)]
    pub group_values: BTreeMap<String, PartialLook>,
    /// Values per fixture, where no whole group had the same.
    #[serde(rename = "f", default, deserialize_with = "crate::number_keys")]
    pub fixture_values: BTreeMap<u32, PartialLook>,
    #[serde(default, deserialize_with = "some")]
    pub fx: Vec<SceneEffect>,
    /// Something extra on top (D160): each on its own fixtures, on the wing's faders after
    /// the scenes, and some also the moment the scene starts. An old file's single
    /// `special` (D158) comes in as one on every lamp that plays on Go.
    #[serde(
        default,
        alias = "special",
        deserialize_with = "specials_any",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub specials: Vec<Special>,
    /// Parts a newer Zcenery wrote that this one doesn't know: kept as they are, so
    /// saving here doesn't lose them.
    #[serde(flatten)]
    pub extra: crate::Extra,
}

/// A list of specials, or the one special of D158 (then it plays on Go).
fn specials_any<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<Special>, D::Error> {
    let json = Value::deserialize(deserializer)?;
    match json {
        Value::Null => Ok(vec![]),
        Value::Object(_) => serde_json::from_value(json)
            .map(|special: Special| {
                vec![Special {
                    go: true,
                    ..special
                }]
            })
            .map_err(serde::de::Error::custom),
        _ => serde_json::from_value(json).map_err(serde::de::Error::custom),
    }
}
