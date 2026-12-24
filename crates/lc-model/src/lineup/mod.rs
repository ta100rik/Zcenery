//! The line-up: artists, songs, scenes, interludes, specials, triggers, fog and clock times.

use serde::Deserialize;
use serde_json::Value;

pub mod artist;
pub mod clock;
pub mod fog;
pub mod interlude;
#[allow(clippy::module_inception)]
pub mod lineup;
pub mod lineup_file;
pub mod scene;
pub mod song;
pub mod special;
pub mod trigger;

pub use artist::*;
pub use clock::*;
pub use fog::*;
pub use interlude::*;
pub use lineup::*;
pub use lineup_file::*;
pub use scene::*;
pub use song::*;
pub use special::*;
pub use trigger::*;

fn num(value: f64, fallback: f64) -> f64 {
    if value.is_finite() { value } else { fallback }
}

fn short(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

/// Every entry of a list that reads well; the rest is left out (like the show's own lists).
fn some<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    let values = Option::<Vec<Value>>::deserialize(deserializer)?.unwrap_or_default();
    Ok(values
        .into_iter()
        .filter_map(|x| serde_json::from_value(x).ok())
        .collect())
}

const fn yes() -> bool {
    true
}
const fn bpm() -> f64 {
    120.0
}
const fn full() -> f64 {
    100.0
}
const fn len() -> f64 {
    180.0
}
fn is_zero(value: &f64) -> bool {
    *value == 0.0
}
