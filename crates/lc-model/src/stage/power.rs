//! Power: circuits, breakers and the watts on them.

use serde::Serialize;

use serde::Deserialize;
use std::collections::BTreeMap;

/// Power planning (D183). Every fixture is on its truss's circuit (or the floor's) unless
/// moved; every circuit has a 16 A breaker unless changed; a type's watts come from its
/// data unless typed in here.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Power {
    /// Mains voltage: 230 in Europe, 120 in North America.
    #[serde(rename = "v", default = "volts")]
    pub volts: f64,
    /// Breaker of a circuit, in amps, where not 16.
    #[serde(rename = "b", default, skip_serializing_if = "BTreeMap::is_empty")]
    pub breakers: BTreeMap<String, f64>,
    /// The circuit of a fixture moved off its truss's circuit.
    #[serde(
        rename = "c",
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "number_keys_of"
    )]
    pub circuits: BTreeMap<u32, String>,
    /// Watts typed in for a fixture type, by its key.
    #[serde(rename = "w", default, skip_serializing_if = "BTreeMap::is_empty")]
    pub watts: BTreeMap<String, f64>,
}

pub(super) const fn volts() -> f64 {
    230.0
}

impl Default for Power {
    fn default() -> Self {
        Self {
            volts: volts(),
            breakers: BTreeMap::new(),
            circuits: BTreeMap::new(),
            watts: BTreeMap::new(),
        }
    }
}

impl Power {
    /// The breaker every circuit has unless changed, in amps.
    pub const BREAKER: f64 = 16.0;

    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Kept sensible when read from a file: mains 100–250 V, breakers 1–125 A, a type at
    /// most 50 kW, circuit names of at most 40 letters.
    #[must_use]
    pub fn fitted(mut self) -> Self {
        self.volts = if self.volts.is_finite() {
            self.volts.clamp(100.0, 250.0)
        } else {
            volts()
        };
        let name = |text: &String| text.chars().take(40).collect::<String>();
        self.breakers = self
            .breakers
            .iter()
            .filter(|(_, amps)| amps.is_finite())
            .map(|(key, amps)| (name(key), amps.clamp(1.0, 125.0)))
            .collect();
        self.circuits = self
            .circuits
            .iter()
            .map(|(id, key)| (*id, name(key)))
            .collect();
        self.watts = self
            .watts
            .iter()
            .filter(|(_, watts)| watts.is_finite())
            .map(|(key, watts)| (key.clone(), watts.clamp(0.0, 50_000.0)))
            .collect();
        self
    }
}

/// A map with fixture numbers as keys, from JSON's text keys.
pub(super) fn number_keys_of<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<BTreeMap<u32, T>, D::Error> {
    let by_key = BTreeMap::<String, T>::deserialize(deserializer)?;
    Ok(by_key
        .into_iter()
        .filter_map(|(key, value)| Some((key.parse().ok()?, value)))
        .collect())
}
