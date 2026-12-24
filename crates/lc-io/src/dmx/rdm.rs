//! RDM (ANSI E1.20) on a USB DMX line (D211): finds the fixtures on the line, asks each who
//! it is and where it listens, and can give one a new start address. The Enttec DMX USB Pro
//! (and compatible widgets) carry RDM with labels 7 (request), 11 (discovery), 5 (reply)
//! and 12 (no more reply).

pub(crate) mod controller;
pub(crate) mod packet;
pub(crate) mod pro_line;
mod scan;
pub mod sim;

pub use packet::CONSOLE_UID;
pub(crate) use scan::demo_line;
pub use scan::{Scan, change_address, start_scan};

#[cfg(test)]
#[path = "../../tests/dmx/rdm.rs"]
mod tests;
