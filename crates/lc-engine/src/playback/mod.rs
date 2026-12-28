//! What plays every tick and merges into DMX: the programmer, effects, the beat,
//! and the command line.

pub(crate) mod beat;
pub(crate) mod effects;
pub(crate) mod keys;
pub(crate) mod own_beat;
#[allow(clippy::module_inception)]
pub(crate) mod playback;
pub(crate) mod programmer;
pub(crate) mod specials;
mod specials_edit;
pub(crate) mod steps;
