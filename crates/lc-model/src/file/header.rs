//! The first lines of every show file: its format, version and what went wrong opening it.

use serde::Deserialize;

/// Format name every `.zhow` file starts with (D34).
pub const FORMAT: &str = "zcenery-show";
/// Newest show-file version this build can read.
///
/// When to raise it: only for a change that older code would play WRONG (a field whose
/// meaning changed, a scene that only makes sense with the new part). An older console then
/// refuses the show and asks for an update. A new part that older code can simply leave out
/// (notes, fog timers, groups) does NOT raise it: older code keeps it in [`Extra`], saves it
/// back untouched and says the show was made with a newer Zcenery.
pub const VERSION: u32 = 1;

/// The app version written into every show (`"made_with"`), so an older console can say the
/// show comes from a newer Zcenery.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// JSON keys this build doesn't know, kept as they came (see [`VERSION`]).
pub type Extra = serde_json::Map<String, serde_json::Value>;

/// Why a show file cannot be opened. The text is shown to the user as is.
#[derive(Debug, PartialEq, Eq)]
pub enum OpenError {
    NotJson,
    NotAShow,
    TooNew(u32),
    Damaged,
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotJson => f.write_str("This file is damaged"),
            Self::NotAShow => f.write_str("This is not a Zcenery show file"),
            Self::Damaged => f.write_str("This show file is damaged: parts are missing"),
            Self::TooNew(version) => write!(
                f,
                "This show is from a newer Zcenery (format {version}); update the console to open it"
            ),
        }
    }
}

impl std::error::Error for OpenError {}

/// First fields of a `.zhow` file: enough to decide whether we can open it.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Header {
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub name: String,
}

impl Header {
    /// Reads and checks the header of a show file's text.
    ///
    /// # Errors
    /// Damaged text, another kind of file, or a show from a newer version.
    pub fn read(text: &str) -> Result<Self, OpenError> {
        let header: Self = serde_json::from_str(text).map_err(|error| {
            if error.is_data() {
                OpenError::NotAShow
            } else {
                OpenError::NotJson
            }
        })?;
        if header.format != FORMAT || header.version == 0 {
            return Err(OpenError::NotAShow);
        }
        if header.version > VERSION {
            return Err(OpenError::TooNew(header.version));
        }
        Ok(header)
    }
}

#[cfg(test)]
#[path = "../../tests/file/header.rs"]
mod tests;
