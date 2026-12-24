//! Running the line-up of artists and songs: the scenes in order, the show
//! clock, fog timers and resuming after a power cut.

mod blocks;
mod chart;
pub(crate) mod countdown;
pub(crate) mod fog;
mod interlude;
#[allow(clippy::module_inception)]
pub(crate) mod lineup;
mod play;
pub mod resume;
mod scene_edit;
mod scene_values;
