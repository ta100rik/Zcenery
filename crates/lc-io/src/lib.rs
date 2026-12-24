//! The console's ties to the outside world: DMX out, MIDI controllers, USB sticks and (Studio only) the internet. One folder per subject.

mod dmx;
mod midi;
pub mod online;
mod ports;
pub mod stick;
pub use ports::DmxPort;

pub use dmx::health;
pub use dmx::outputs::*;
pub use dmx::packet::{artnet, sacn};
pub use dmx::rdm;
pub use dmx::usb::{UsbKind, UsbPort, find_ports};
pub use midi::wing;
pub use midi::wing::MidiWing;
pub use midi::xtouch;
pub use midi::xtouch::{Faders, XTouch};
pub use online::live;
pub use online::profile;
pub use online::update;
pub use stick::console_update;
pub use stick::keys;
