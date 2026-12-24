//! Real fixtures from the Open Fixture Library (D51, D98): brand, model, modes, and per mode
//! the real channel layout, so the console sends pan, colour and dimmer where the fixture
//! expects them.
//!
//! The catalogue (`apps/web/site/assets/ofl.json`, the one copy for the console, the
//! website and its server) is made from an OFL checkout with
//! `cargo run -p lc-model --example ofl_index -- <checkout> <out.json>`.

use crate::{FixtureType, builtin};

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

mod import;
pub(crate) use import::look_of;
pub use import::read_fixture;

/// One mode: its name, how many channels, the layout (one letter per channel) and the
/// channels that must hold a fixed value (shutter open, a default).
///
/// Layout letters: `D` dimmer, `P`/`T` pan/tilt, `R` `G` `B` `W` colour, `C` `M` `Y` colour
/// mixing, `K` colour wheel (D159), `Z` zoom, `S` shutter; lower case is the fine channel of
/// the one before; `-` is anything else (it gets its fixed value, else 0).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FixtureMode(
    pub String,
    pub u16,
    #[serde(default)] pub String,
    #[serde(default)] pub Vec<[u16; 2]>,
);

/// One real fixture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CatalogueFixture {
    /// Brand.
    #[serde(rename = "m")]
    pub brand: String,
    /// Model.
    #[serde(rename = "n")]
    pub model: String,
    /// `maker/model` in the Open Fixture Library.
    pub key: String,
    /// The built-in type it looks like in 3D.
    pub look: String,
    #[serde(rename = "pt", default, skip_serializing_if = "is_zero")]
    pub pan_tilt: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub col: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub zoom: u8,
    /// Beam angle, smallest and largest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deg: Option<[f64; 2]>,
    /// How far pan and tilt go, in degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<[f64; 2]>,
    pub modes: Vec<FixtureMode>,
    /// The colour wheel's colours (D159): DMX value, hue, saturation; open white has
    /// saturation 0.
    #[serde(rename = "wh", default, skip_serializing_if = "Vec::is_empty")]
    pub wheel: Vec<[u16; 3]>,
    /// Power at full in watts, where the fixture's data says (D183).
    #[serde(rename = "w", default, skip_serializing_if = "Option::is_none")]
    pub watts: Option<f64>,
}

const fn is_zero(value: &u8) -> bool {
    *value == 0
}

#[derive(Deserialize)]
struct Catalogue {
    fixtures: Vec<CatalogueFixture>,
}

/// Fixtures the Open Fixture Library doesn't have, written from the makers' manuals in its
/// format (data/fixtures; Zyad's home rig, 21 Dec 2026). The unbranded mini heads are a best
/// guess at the common layout until checked on the real ones.
const OWN: [(&str, &str, &str); 4] = [
    (
        "BeamZ",
        "zcenery/beamz-lcb144",
        include_str!("../../../../data/fixtures/beamz-lcb144.json"),
    ),
    (
        "UKing",
        "zcenery/uking-zq02622-laser",
        include_str!("../../../../data/fixtures/uking-zq02622-laser.json"),
    ),
    (
        "Generic",
        "zcenery/mini-ledspot",
        include_str!("../../../../data/fixtures/mini-ledspot.json"),
    ),
    (
        "Generic",
        "zcenery/mini-led-wash",
        include_str!("../../../../data/fixtures/mini-led-wash.json"),
    ),
];

/// The catalogue that comes with the console: the Open Fixture Library, and our own.
#[must_use]
pub fn catalogue() -> &'static [CatalogueFixture] {
    static CATALOGUE: OnceLock<Vec<CatalogueFixture>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        // Our own first, so a search finds them before the many look-alikes.
        let mut all: Vec<CatalogueFixture> = OWN
            .iter()
            .filter_map(|(maker, key, text)| {
                read_fixture(&serde_json::from_str(text).ok()?, maker, key)
            })
            .collect();
        all.extend(
            serde_json::from_str::<Catalogue>(include_str!(
                "../../../../apps/web/site/assets/ofl.json"
            ))
            .map(|index| index.fixtures)
            .unwrap_or_default(),
        );
        all
    })
}

/// Fixtures whose brand and model hold every word typed ("robe spot", "mac aura").
#[must_use]
pub fn search(query: &str, max: usize) -> Vec<&'static CatalogueFixture> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return vec![];
    }
    catalogue()
        .iter()
        .filter(|real| {
            let haystack = format!("{} {}", real.brand, real.model).to_lowercase();
            words.iter().all(|w| haystack.contains(w.as_str()))
        })
        .take(max)
        .collect()
}

/// Every brand with how many fixtures it has, A to Z (D159), as on the Open Fixture
/// Library's manufacturers page.
#[must_use]
pub fn brands() -> Vec<(&'static str, usize)> {
    let mut brands: Vec<(&'static str, usize)> = vec![];
    for real in catalogue() {
        match brands.iter_mut().find(|(brand, _)| *brand == real.brand) {
            Some(x) => x.1 += 1,
            None => brands.push((&real.brand, 1)),
        }
    }
    brands.sort_by_key(|(brand, _)| brand.to_lowercase());
    brands
}

/// The letter a brand is filed under: A to Z, `#` for the rest.
#[must_use]
pub fn letter(brand: &str) -> char {
    brand
        .chars()
        .next()
        .map(|letter| letter.to_ascii_uppercase())
        .filter(char::is_ascii_alphabetic)
        .unwrap_or('#')
}

/// Every fixture of one brand.
#[must_use]
pub fn of_brand(brand: &str) -> Vec<&'static CatalogueFixture> {
    catalogue()
        .iter()
        .filter(|real| real.brand == brand)
        .collect()
}

impl CatalogueFixture {
    /// A fixture type for mode `mode`: it looks like its built-in type in 3D and sends DMX
    /// the way the real fixture reads it.
    #[must_use]
    pub fn to_type(&self, mode: usize) -> FixtureType {
        let lib = builtin();
        let look = lib
            .iter()
            .find(|(key, _)| *key == self.look)
            .or_else(|| lib.first())
            .map(|(_, template)| template.clone())
            .unwrap_or_default();
        let mode_ref = self.modes.get(mode).or_else(|| self.modes.first());
        let zoom = self.zoom > 0;
        let name: String = self.model.chars().take(30).collect();
        FixtureType {
            name,
            pan_tilt: self.pan_tilt > 0,
            col: self.col > 0,
            zoom,
            ang: zoom.then(|| look.ang.unwrap_or(1.0)),
            deg: if zoom {
                None
            } else {
                Some(
                    self.deg
                        .map_or(look.deg.unwrap_or(25.0), |degrees| degrees[0]),
                )
            },
            white: if self.col > 0 || look.haze {
                None
            } else {
                Some(look.white.unwrap_or([32.0, 40.0]))
            },
            channels: mode_ref.map(|mode| mode.1),
            look: Some(self.look.clone()),
            ofl: true,
            maker: Some(self.brand.clone()).filter(|maker| !maker.is_empty()),
            mode: mode_ref.map(|mode| mode.0.clone()),
            modes: self.modes.clone(),
            map: mode_ref
                .map(|mode| mode.2.clone())
                .filter(|text| !text.is_empty()),
            fixed: mode_ref.map(|mode| mode.3.clone()).unwrap_or_default(),
            range: self.range,
            wheel: self.wheel.clone(),
            watts: self.watts.or(look.watts),
            ..look
        }
    }
}

#[cfg(test)]
#[path = "../../tests/catalogue/open_fixture_library.rs"]
mod tests;
