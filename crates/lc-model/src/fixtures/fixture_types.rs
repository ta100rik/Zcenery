//! Fixture types: the built-in library and types imported from the Open Fixture Library (D8, D51).

use std::sync::LazyLock;

use crate::{Attribute, Channel, Show};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a kind of fixture can do. Field names match the show file (`n`, `c`, `pt`, …).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FixtureType {
    #[serde(rename = "n")]
    pub name: String,
    /// Library category: Moving heads, Static, Effects, Atmosphere.
    #[serde(rename = "c", default)]
    pub category: String,
    /// Pan and tilt.
    #[serde(rename = "pt", default, with = "flag")]
    pub pan_tilt: bool,
    /// Colour mixing.
    #[serde(default, with = "flag")]
    pub col: bool,
    #[serde(default, with = "flag")]
    pub zoom: bool,
    /// Zoom range factor (beam size multiplier) for zooming types.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ang: Option<f64>,
    /// Fixed beam angle in degrees for types without zoom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deg: Option<f64>,
    /// Fixed tilt for types without pan/tilt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aim: Option<f64>,
    /// Fixed colour (hue, saturation) for types without colour mixing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub white: Option<[f64; 2]>,
    #[serde(default, with = "flag")]
    pub flash: bool,
    /// Stands on the floor, never on a truss.
    #[serde(default, with = "flag")]
    pub floor: bool,
    /// Makes haze or fog instead of a beam.
    #[serde(default, with = "flag")]
    pub haze: bool,
    /// Preferred universe for new fixtures.
    #[serde(rename = "u", default, skip_serializing_if = "Option::is_none")]
    pub universe: Option<u16>,
    /// First fixture number of this type (101, 201 …).
    pub base: u32,
    /// Power at full, in watts (D183): from the fixture's data, else a typical figure.
    #[serde(rename = "w", default, skip_serializing_if = "Option::is_none")]
    pub watts: Option<f64>,
    /// DMX footprint of an imported type (its first mode).
    #[serde(rename = "ch", default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<u16>,
    /// Built-in type an imported type looks like in 3D.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// Imported from the Open Fixture Library; saved inside the show.
    #[serde(default, with = "flag")]
    pub ofl: bool,
    /// Brand of a real fixture (D98).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maker: Option<String>,
    /// The DMX mode of a real fixture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Every DMX mode the real fixture has, so another can be picked later (Zyad, 24 Dec:
    /// "some fixtures have different modes, this should also be adjustable"). Empty for
    /// built-in types and for types saved before modes could be changed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<crate::open_fixture_library::FixtureMode>,
    /// The real channel layout, one letter per channel (see `ofl::FixtureMode`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
    /// Channels that hold a fixed value: (channel from 0, value).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fixed: Vec<[u16; 2]>,
    /// How far pan and tilt go, in degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<[f64; 2]>,
    /// A real fixture's colour wheel (D159): DMX value, hue, saturation per colour.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wheel: Vec<[u16; 3]>,
}

impl FixtureType {
    /// This real fixture in another of its DMX modes: the same light with that mode's
    /// channels. None when it has no mode of that name.
    #[must_use]
    pub fn in_mode(&self, name: &str) -> Option<Self> {
        let mode = self.modes.iter().find(|mode| mode.0 == name)?;
        Some(Self {
            mode: Some(mode.0.clone()),
            channels: Some(mode.1),
            map: Some(mode.2.clone()).filter(|text| !text.is_empty()),
            fixed: mode.3.clone(),
            ..self.clone()
        })
    }

    /// The channels, in order from the fixture's address.
    #[must_use]
    pub fn chans(&self) -> Vec<Channel> {
        let mut channels = vec![Channel::Dim];
        if self.pan_tilt {
            channels.extend([Channel::Pan, Channel::Tilt]);
        }
        if self.col {
            channels.extend([Channel::Red, Channel::Green, Channel::Blue]);
        }
        if self.zoom {
            channels.push(Channel::Zoom);
        }
        channels
    }

    /// Number of DMX channels the fixture takes.
    #[must_use]
    pub fn footprint(&self) -> u16 {
        self.channels
            .unwrap_or_else(|| u16::try_from(self.chans().len()).unwrap_or(1))
    }

    /// Whether the fixture has this attribute.
    #[must_use]
    pub const fn has(&self, attr: Attribute) -> bool {
        match attr {
            Attribute::Dim => true,
            Attribute::Pan | Attribute::Tilt => self.pan_tilt,
            Attribute::Hue | Attribute::Sat => self.col,
            Attribute::Zoom => self.zoom,
        }
    }

    /// The name with its brand and DMX mode, for lists: "Robe Robin 600E Spot · 25ch".
    #[must_use]
    pub fn label(&self) -> String {
        let mut text = self
            .maker
            .as_ref()
            .map_or_else(String::new, |mode| format!("{mode} "));
        text.push_str(&self.name);
        if let Some(mode) = &self.mode {
            text.push_str(&format!(" · {mode}"));
        }
        text
    }

    /// The built-in type this one is drawn as.
    #[must_use]
    pub fn look_key<'a>(&'a self, key: &'a str) -> &'a str {
        self.look.as_deref().unwrap_or(key)
    }
}

const fn entry(
    name: &'static str,
    cat: &'static str,
    base: u32,
) -> (&'static str, &'static str, u32) {
    (name, cat, base)
}

/// The built-in fixture library, in library order. Watts are typical for each kind at full
/// (D183): LED for the moving heads and pars, tungsten for profile, fresnel and blinder.
#[must_use]
pub fn builtin() -> &'static [(&'static str, FixtureType)] {
    static BUILTIN: LazyLock<Vec<(&'static str, FixtureType)>> = LazyLock::new(make_builtin);
    &BUILTIN
}

fn make_builtin() -> Vec<(&'static str, FixtureType)> {
    let mk = |(n, category, base): (&str, &str, u32)| FixtureType {
        name: n.into(),
        category: category.into(),
        base,
        ..FixtureType::default()
    };
    let mut types = vec![
        (
            "spot",
            FixtureType {
                pan_tilt: true,
                col: true,
                zoom: true,
                ang: Some(1.0),
                universe: Some(1),
                watts: Some(400.0),
                ..mk(entry("Spot", "Moving heads", 101))
            },
        ),
        (
            "wash",
            FixtureType {
                pan_tilt: true,
                col: true,
                zoom: true,
                ang: Some(1.5),
                universe: Some(2),
                watts: Some(350.0),
                ..mk(entry("Wash", "Moving heads", 201))
            },
        ),
        (
            "beam",
            FixtureType {
                pan_tilt: true,
                col: true,
                deg: Some(3.0),
                watts: Some(300.0),
                ..mk(entry("Beam", "Moving heads", 301))
            },
        ),
        (
            "par",
            FixtureType {
                col: true,
                deg: Some(25.0),
                aim: Some(30.0),
                watts: Some(150.0),
                ..mk(entry("LED par", "Static", 401))
            },
        ),
        (
            "bar",
            FixtureType {
                col: true,
                deg: Some(40.0),
                aim: Some(30.0),
                watts: Some(120.0),
                ..mk(entry("LED bar", "Static", 501))
            },
        ),
        (
            "profile",
            FixtureType {
                zoom: true,
                ang: Some(0.7),
                aim: Some(35.0),
                white: Some([32.0, 40.0]),
                watts: Some(750.0),
                ..mk(entry("Profile", "Static", 601))
            },
        ),
        (
            "fresnel",
            FixtureType {
                deg: Some(45.0),
                aim: Some(30.0),
                white: Some([32.0, 45.0]),
                watts: Some(1000.0),
                ..mk(entry("Fresnel", "Static", 701))
            },
        ),
        (
            "strobe",
            FixtureType {
                deg: Some(90.0),
                aim: Some(20.0),
                white: Some([210.0, 8.0]),
                flash: true,
                watts: Some(1000.0),
                ..mk(entry("Strobe", "Effects", 801))
            },
        ),
        (
            "blinder",
            FixtureType {
                deg: Some(60.0),
                aim: Some(75.0),
                white: Some([28.0, 70.0]),
                watts: Some(1300.0),
                ..mk(entry("Blinder", "Effects", 901))
            },
        ),
        (
            "laser",
            FixtureType {
                pan_tilt: true,
                col: true,
                deg: Some(0.8),
                watts: Some(60.0),
                ..mk(entry("Laser", "Effects", 1001))
            },
        ),
        (
            "hazer",
            FixtureType {
                floor: true,
                haze: true,
                watts: Some(1100.0),
                ..mk(entry("Hazer", "Atmosphere", 1101))
            },
        ),
        (
            "fog",
            FixtureType {
                floor: true,
                haze: true,
                watts: Some(1500.0),
                ..mk(entry("Fog machine", "Atmosphere", 1201))
            },
        ),
    ];
    types.shrink_to_fit();
    types
}

/// Turns an Open Fixture Library fixture file into a type (D51, D98): it looks like the
/// nearest built-in type and sends DMX in the fixture's real channel layout (its first mode).
#[must_use]
pub fn from_ofl(j: &serde_json::Value) -> Option<FixtureType> {
    let maker = j
        .pointer("/manufacturer/name")
        .or_else(|| j.get("manufacturerKey"))
        .and_then(|value| value.as_str())
        .unwrap_or("");
    let kind_type = crate::open_fixture_library::read_fixture(j, maker, "")?.to_type(0);
    Some(kind_type)
}

/// The show file writes flags as 1 / 0 like the prototype; it reads true/false or numbers.
pub(crate) mod flag {
    use super::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &bool, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(u8::from(*value))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
        Ok(match serde_json::Value::deserialize(deserializer)? {
            serde_json::Value::Bool(flag) => flag,
            serde_json::Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
            _ => false,
        })
    }
}

impl Show {
    /// A built-in or imported fixture type by key.
    #[must_use]
    pub fn fixture_type(&self, key: &str) -> Option<&FixtureType> {
        self.types.get(key).or_else(|| {
            builtin()
                .iter()
                .find(|(entry_key, _)| *entry_key == key)
                .map(|(_, kind_type)| kind_type)
        })
    }

    /// Every fixture type, built-in first, as (key, type).
    #[must_use]
    pub fn all_types(&self) -> Vec<(String, FixtureType)> {
        let mut types: Vec<(String, FixtureType)> = builtin()
            .iter()
            .map(|(key, kind_type)| ((*key).to_owned(), kind_type.clone()))
            .collect();
        types.extend(
            self.types
                .iter()
                .map(|(key, kind_type)| (key.clone(), kind_type.clone())),
        );
        types
    }

    /// Adds an imported type, or returns the key of the one with the same brand, name and mode.
    pub fn add_type(&mut self, kind_type: FixtureType) -> String {
        if let Some((key, _)) = self.types.iter().find(|(_, x)| {
            x.name == kind_type.name && x.maker == kind_type.maker && x.mode == kind_type.mode
        }) {
            return key.clone();
        }
        // The first free number: a type taken out of My fixtures leaves a gap.
        let n = (1..)
            .find(|n| !self.types.contains_key(&format!("ofl{n}")))
            .unwrap_or(1);
        let key = format!("ofl{n}");
        let base = u32::try_from(1301 + 100 * (n - 1)).unwrap_or(u32::MAX);
        self.types
            .insert(key.clone(), FixtureType { base, ..kind_type });
        key
    }
}

#[cfg(test)]
#[path = "../../tests/fixtures/fixture_types.rs"]
mod tests;
