//! Scanning a USB DMX output for RDM fixtures in the background, and changing a fixture's
//! start address, for the screens.

use super::controller::Rdm;
use super::pro_line::ProLine;
use super::sim;
use lc_engine::rdm::Found;
use std::time::Duration;

/// Scans the fixtures behind a USB DMX Pro at `path`.
///
/// # Errors
/// When the port can't be opened.
pub fn scan_port(path: &str, progress: &mut dyn FnMut(usize, usize)) -> Result<Vec<Found>, String> {
    let port = serialport::new(path, 115_200)
        .timeout(Duration::from_millis(5))
        .open()
        .map_err(|err| err.to_string())?;
    Ok(Rdm::new(ProLine::new(port)).scan(progress))
}

/// Gives the fixture `uid` behind the Pro at `path` a new start address.
///
/// # Errors
/// When the port can't be opened or the fixture said no.
pub fn set_port_address(path: &str, uid: u64, address: u16) -> Result<(), String> {
    let port = serialport::new(path, 115_200)
        .timeout(Duration::from_millis(5))
        .open()
        .map_err(|err| err.to_string())?;
    if Rdm::new(ProLine::new(port)).set_address(uid, address) {
        Ok(())
    } else {
        Err(lc_engine::tx("The fixture didn't take the new address").to_owned())
    }
}

/// An RDM scan running next to the output (D211), for the screen.
#[derive(Clone, Debug, Default)]
pub struct Scan {
    pub universe: u16,
    /// Fixtures asked so far, of how many found.
    pub done: (usize, usize),
    /// Finished: the fixtures, or what went wrong.
    pub result: Option<Result<Vec<Found>, String>>,
}

/// The demo line for `ZCENERY_SIM_RDM=1`: a few fixtures, two of them on the same channels.
#[must_use]
pub fn demo_line() -> sim::SimLine {
    let mut line = sim::SimLine::default();
    for (uid, maker, model, footprint, address, label) in [
        (0x5253_0010_0001u64, "Robe", "Robin Spot 160", 16, 1, "SR 1"),
        (0x5253_0010_0002, "Robe", "Robin Spot 160", 16, 17, "SR 2"),
        (0x4D41_0200_0007, "Martin", "Mac Aura XB wash", 14, 33, ""),
        (0x4D41_0200_0008, "Martin", "Mac Aura XB wash", 14, 40, ""),
        (
            0x4348_0000_0101,
            "Chauvet",
            "Rogue R1 Beam",
            13,
            101,
            "Drum riser",
        ),
    ] {
        let mut fixture = sim::Fixture::new(uid, maker, model, footprint, address);
        fixture.label = label.into();
        // For the health watch (D226): a hot beam, a lamp that has done its hours, a
        // current warning, and a wash that gets unplugged a little later.
        match uid & 0xFFFF {
            0x0001 => {
                fixture.temp = Some((48, 85));
                fixture.lamp_hours = Some(1234);
            }
            0x0002 => fixture.status = vec![(3, 0x0033, 0, 0)],
            0x0007 => fixture.temp = Some((61, 80)),
            0x0008 => fixture.answers_left = Some(8),
            0x0101 => {
                fixture.temp = Some((92, 85));
                fixture.lamp_hours = Some(486);
            }
            _ => {}
        }
        line.fixtures.push(fixture);
    }
    line
}

/// Borrows the USB port of `output` from the DMX output and scans its line in a thread. Set
/// `ZCENERY_SIM_RDM=1` to scan a simulated line instead.
#[must_use]
pub fn start_scan(
    link: &crate::Link,
    output: &crate::UsbOut,
) -> std::sync::Arc<std::sync::Mutex<Scan>> {
    let scan = std::sync::Arc::new(std::sync::Mutex::new(Scan {
        universe: output.universe,
        ..Scan::default()
    }));
    let (job, link, port) = (
        std::sync::Arc::clone(&scan),
        std::sync::Arc::clone(link),
        output.port.clone(),
    );
    crate::lock(&link).lent.insert(port.clone());
    std::thread::spawn(move || {
        // Let the output close the port first.
        std::thread::sleep(Duration::from_millis(80));
        let mut progress = |done: usize, of: usize| crate::lock(&job).done = (done, of);
        let result = if std::env::var_os("ZCENERY_SIM_RDM").is_some() {
            Ok(Rdm::new(demo_line()).scan(&mut progress))
        } else {
            scan_port(&port, &mut progress)
        };
        crate::lock(&link).lent.remove(&port);
        crate::lock(&job).result = Some(result);
    });
    scan
}

/// Gives fixture `uid` on the line of `output` a new start address (the port is borrowed
/// for the moment it takes).
///
/// # Errors
/// When the port can't be opened or the fixture said no.
pub fn change_address(
    link: &crate::Link,
    output: &crate::UsbOut,
    uid: u64,
    address: u16,
) -> Result<(), String> {
    if std::env::var_os("ZCENERY_SIM_RDM").is_some() {
        return Ok(());
    }
    crate::lock(link).lent.insert(output.port.clone());
    std::thread::sleep(Duration::from_millis(80));
    let result = set_port_address(&output.port, uid, address);
    crate::lock(link).lent.remove(&output.port);
    result
}
