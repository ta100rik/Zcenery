//! One building block as its own file: `.zinger`, `.zong` (or interlude) or `.zcene`.

use super::lineup::{clean_interlude, clean_scene};
use crate::{Artist, Interlude, Lineup, Scene, Song};

use serde_json::Value;

/// One building block as its own file: `.zinger`, `.zong` (or mini) or `.zcene`.
#[derive(Clone, Debug, PartialEq)]
pub enum LineupFile {
    /// The artist and the library mini .zongs they use by default.
    Artist(Artist, Vec<Interlude>),
    Song(Song),
    Interlude(Interlude),
    Scene(Scene),
}

impl LineupFile {
    /// The file's extension.
    #[must_use]
    pub const fn ext(&self) -> &'static str {
        match self {
            Self::Artist(..) => "zinger",
            Self::Song(_) | Self::Interlude(_) => "zong",
            Self::Scene(_) => "zcene",
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Artist(z, _) => &z.name,
            Self::Song(z) => &z.name,
            Self::Interlude(interlude) => &interlude.name,
            Self::Scene(z) => &z.name,
        }
    }

    /// The file's text, as the prototype writes it.
    #[must_use]
    pub fn to_json(&self) -> String {
        let json = match self {
            Self::Artist(z, lib) => {
                serde_json::json!({"format":"zcenery-zinger","version":1,"zinger":z,"trans":lib})
            }
            Self::Song(z) => serde_json::json!({"format":"zcenery-zong","version":1,"zong":z}),
            Self::Interlude(interlude) => {
                serde_json::json!({"format":"zcenery-zong","version":1,"zong":interlude})
            }
            Self::Scene(z) => serde_json::json!({"format":"zcenery-zcene","version":1,"zcene":z}),
        };
        json.to_string()
    }

    /// Reads a building block's file; None when it is not one (or damaged).
    #[must_use]
    pub fn open(text: &str) -> Option<Self> {
        let json: Value = serde_json::from_str(text).ok()?;
        if json.get("version").and_then(Value::as_u64).unwrap_or(0) > 1 {
            return None;
        }
        let take = |key: &str| json.get(key).cloned().unwrap_or(Value::Null);
        let mut lineup = Lineup::default();
        let block = match json.get("format").and_then(Value::as_str)? {
            "zcenery-zinger" => {
                let z: Artist = serde_json::from_value(take("zinger")).ok()?;
                let lib: Vec<Interlude> = serde_json::from_value(take("trans")).unwrap_or_default();
                lineup.interludes = lib;
                lineup.artists = vec![z];
                lineup.clean();
                let z = lineup.artists.pop()?;
                Self::Artist(z, lineup.interludes)
            }
            "zcenery-zong" if take("zong").get("mini").and_then(Value::as_bool) == Some(true) => {
                let mut interlude: Interlude = serde_json::from_value(take("zong")).ok()?;
                interlude.id = None;
                clean_interlude(&mut interlude);
                Self::Interlude(interlude)
            }
            "zcenery-zong" => {
                let song: Song = serde_json::from_value(take("zong")).ok()?;
                let mut z = Artist::new("");
                z.songs.push(song);
                lineup.artists.push(z);
                lineup.clean();
                Self::Song(lineup.artists.pop()?.songs.pop()?)
            }
            "zcenery-zcene" => {
                let mut z: Scene = serde_json::from_value(take("zcene")).ok()?;
                clean_scene(&mut z);
                Self::Scene(z)
            }
            _ => return None,
        };
        Some(block)
    }
}
