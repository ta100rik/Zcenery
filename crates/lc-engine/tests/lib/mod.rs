//! The engine tests, one file per subject. Shared helpers live here.

mod effects;
mod lineup;
mod playback;
mod show;
mod stage;

use lc_model::{Attribute, PieceKind, Show};

use crate::{Block, Engine, Key, Place};

fn dim(engine: &Engine, id: u32) -> f64 {
    engine.output.fixtures[&id].dim
}

/// Nothing plays: only the walk-in lamps are on (D138).
fn only_walk_in(engine: &Engine) -> bool {
    engine.output.fixtures.iter().all(|(id, look)| {
        (look.dim > 0.0)
            == (engine.output.walk
                && engine.output.grand_master > 0.0
                && engine.show.walk.ids.contains(id))
    })
}

/// The example's rig with a new line-up: the venue, one artist, one song (D109).
fn bare() -> Engine {
    Engine::new(Show {
        lineup: lc_model::Lineup::default(),
        ..crate::generic_example()
    })
}

/// Plays the example's first scene (Amber wash: the washes at 80 %) and lets it fade in.
fn play(engine: &mut Engine) {
    engine.cue_song(0, 0);
    engine.scene_go(0);
    engine.tick(engine.now + 100.0);
}
