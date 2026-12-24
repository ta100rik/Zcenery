//! The real fixtures the library shows first, in place of the generic ones (Zyad, 24 Dec:
//! "replace the fixture default one for real ones"). All come from the Open Fixture Library
//! that is built in (MIT licence), so they work offline. Each is shown in a mode with a
//! dimmer, so it dims and blacks out like the generic one did. The generic types stay
//! available under "Generic", and shows that use them stay as they are.

use super::open_fixture_library::{CatalogueFixture, catalogue};

/// One real fixture the library offers first: which one, in which mode, and under which
/// heading of the library.
#[derive(Clone, Copy, Debug)]
pub struct Starter {
    pub fixture: &'static CatalogueFixture,
    /// Index into `fixture.modes`.
    pub mode: usize,
    /// "Moving heads", "Static" or "Effects", as the generic types are filed.
    pub category: &'static str,
}

/// The picks, as Open Fixture Library key, mode name and library heading. Common makes
/// for small venues and rental (Showtec, Chauvet DJ, Stairville, Cameo, Eurolite) with a
/// few theatre and touring classics (Martin, Robe, ETC).
const PICKS: [(&str, &str, &str); 14] = [
    ("showtec/phantom-50-led-spot", "13ch", "Moving heads"),
    ("chauvet-dj/intimidator-spot-260", "14ch", "Moving heads"),
    ("martin/mac-aura", "std", "Moving heads"),
    ("eurolite/led-tmh-x25", "Standard", "Moving heads"),
    ("showtec/phantom-3r-beam", "14ch", "Moving heads"),
    ("robe/robin-ledbeam-150", "2-8bitRGBW", "Moving heads"),
    ("chauvet-dj/slimpar-pro-qz12", "6ch", "Static"),
    ("cameo/flat-pro-18", "8ch", "Static"),
    ("etc/colorsource-par", "5ch", "Static"),
    ("showtec/pixel-bar-12-mkii", "4ch", "Static"),
    ("stairville/led-bar-240-8", "5ch", "Static"),
    ("etc/source-four-led-series-2-lustr", "Direct", "Static"),
    ("martin/atomic-3000", "4ch", "Effects"),
    ("showtec/led-blinder-2-cob", "1ch", "Effects"),
];

/// The real fixtures the library shows first, in library order. A pick the built-in
/// catalogue no longer has is left out.
#[must_use]
pub fn starters() -> Vec<Starter> {
    PICKS
        .iter()
        .filter_map(|&(key, mode_name, category)| {
            let fixture = catalogue().iter().find(|real| real.key == key)?;
            let mode = fixture.modes.iter().position(|mode| mode.0 == mode_name)?;
            Some(Starter {
                fixture,
                mode,
                category,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "../../tests/catalogue/starters.rs"]
mod tests;
