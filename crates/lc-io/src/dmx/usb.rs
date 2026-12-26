//! USB DMX interfaces: Enttec DMX USB Pro and Open DMX USB (both FTDI serial chips).

use std::io::Write;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serialport::SerialPort;

use crate::Frame;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UsbKind {
    /// Enttec DMX USB Pro, and the console's own port (its Pico speaks the same protocol).
    Pro,
    /// Open DMX USB: a bare FTDI chip; the console makes the DMX timing itself.
    Open,
}

impl UsbKind {
    /// The other kind, for when the guess from the USB name was wrong.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Pro => Self::Open,
            Self::Open => Self::Pro,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pro => "Enttec DMX USB Pro",
            Self::Open => "Open DMX USB",
        }
    }
}

/// A USB serial port that may be a DMX interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsbPort {
    pub port: String,
    pub product: String,
    /// What it most likely is, from the USB product name.
    pub kind: UsbKind,
}

const FTDI: u16 = 0x0403;
const RASPBERRY_PI: u16 = 0x2e8a;

/// What a USB serial device most likely is; None when it can't be a DMX interface. Windows
/// says "USB Serial Port" for every FTDI chip, but Enttec's serial numbers start with "EN".
fn kind_of(vendor: u16, product: &str, serial: &str) -> Option<UsbKind> {
    match vendor {
        RASPBERRY_PI => Some(UsbKind::Pro),
        FTDI if product.to_uppercase().contains("PRO") || serial.starts_with("EN") => {
            Some(UsbKind::Pro)
        }
        FTDI => Some(UsbKind::Open),
        _ => None,
    }
}

/// Finds the serial ports that may be a DMX interface: FTDI chips and Raspberry Pi Picos.
#[must_use]
pub fn find_ports() -> Vec<UsbPort> {
    let mut ports = system::usb_ports();
    ports.sort_by(|first, second| first.port.cmp(&second.port));
    ports
}

/// Linux: through sysfs, so the console image needs no libudev.
#[cfg(target_os = "linux")]
mod system {
    use std::path::Path;

    use super::{UsbPort, kind_of};

    pub fn usb_ports() -> Vec<UsbPort> {
        let Ok(dir) = std::fs::read_dir("/sys/class/tty") else {
            return vec![];
        };
        dir.flatten()
            .filter_map(|entry| usb_port(&entry.path()))
            .collect()
    }

    fn usb_port(tty: &Path) -> Option<UsbPort> {
        let name = tty.file_name()?.to_string_lossy().into_owned();
        if !(name.starts_with("ttyUSB") || name.starts_with("ttyACM")) {
            return None;
        }
        // tty -> interface -> USB device: the first parent with idVendor.
        let device = std::fs::canonicalize(tty.join("device")).ok()?;
        let usb = device
            .ancestors()
            .find(|ancestor| ancestor.join("idVendor").exists())?;
        let vendor = u16::from_str_radix(&read(&usb.join("idVendor")), 16).ok()?;
        let product = read(&usb.join("product"));
        let kind = kind_of(vendor, &product, &read(&usb.join("serial")))?;
        Some(UsbPort {
            port: format!("/dev/{name}"),
            product,
            kind,
        })
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path)
            .map(|text| text.trim().to_owned())
            .unwrap_or_default()
    }
}

/// Windows and macOS: the system's own list of serial ports.
#[cfg(not(target_os = "linux"))]
mod system {
    use serialport::{SerialPortInfo, SerialPortType};

    use super::{UsbPort, kind_of};

    pub fn usb_ports() -> Vec<UsbPort> {
        serialport::available_ports()
            .unwrap_or_default()
            .into_iter()
            .filter_map(usb_port)
            .collect()
    }

    fn usb_port(found: SerialPortInfo) -> Option<UsbPort> {
        // A Mac lists each port twice; the tty one waits for a modem signal DMX doesn't give.
        if found.port_name.starts_with("/dev/tty.") {
            return None;
        }
        let SerialPortType::UsbPort(usb) = found.port_type else {
            return None;
        };
        let product = usb.product.unwrap_or_default();
        let serial = usb.serial_number.unwrap_or_default();
        let kind = kind_of(usb.vid, &product, &serial)?;
        Some(UsbPort {
            port: found.port_name,
            product,
            kind,
        })
    }
}

/// The Enttec Pro "send DMX" message (label 6) with start code 0.
#[must_use]
pub fn pro_message(data: &Frame) -> Vec<u8> {
    let mut message = Vec::with_capacity(518);
    message.extend_from_slice(&[0x7e, 6]);
    message.extend_from_slice(&513u16.to_le_bytes());
    message.push(0);
    message.extend_from_slice(data);
    message.push(0xe7);
    message
}

/// An opened (or not yet opened) interface. Reopens after the stick was pulled out.
pub struct Open {
    path: String,
    kind: UsbKind,
    port: Option<Box<dyn SerialPort>>,
    retry: Instant,
}

impl Open {
    #[must_use]
    pub fn new(path: &str, kind: UsbKind) -> Self {
        Self {
            path: path.into(),
            kind,
            port: None,
            retry: Instant::now(),
        }
    }

    fn open(&self) -> serialport::Result<Box<dyn SerialPort>> {
        let builder = serialport::new(
            &self.path,
            if self.kind == UsbKind::Pro {
                115_200
            } else {
                250_000
            },
        )
        .timeout(Duration::from_millis(50));
        match self.kind {
            UsbKind::Pro => builder.open(),
            UsbKind::Open => builder.stop_bits(serialport::StopBits::Two).open(),
        }
    }

    /// The open line of a DMX USB Pro for one short RDM question (D226); None for an Open
    /// DMX or while it is not connected.
    pub(crate) fn rdm_line(
        &mut self,
    ) -> Option<crate::dmx::rdm::pro_line::ProLine<&mut Box<dyn SerialPort>>> {
        if self.kind != UsbKind::Pro {
            return None;
        }
        Some(
            crate::dmx::rdm::pro_line::ProLine::new(self.port.as_mut()?)
                .with_wait(crate::dmx::health::WAIT),
        )
    }

    /// Sends one frame.
    ///
    /// # Errors
    /// A short text for the Outputs tab when the interface is missing or failed.
    pub fn send(&mut self, data: &Frame) -> Result<(), String> {
        if self.port.is_none() {
            if Instant::now() < self.retry {
                return Err("not connected".into());
            }
            self.retry = Instant::now() + Duration::from_secs(2);
            self.port = Some(self.open().map_err(|error| error.to_string())?);
        }
        let Some(port) = self.port.as_mut() else {
            return Err("not connected".into());
        };
        let result = match self.kind {
            UsbKind::Pro => port.write_all(&pro_message(data)),
            UsbKind::Open => {
                // Break (at least 88 µs) and mark-after-break, then start code and the channels.
                port.set_break()
                    .map_err(std::io::Error::from)
                    .and_then(|()| {
                        std::thread::sleep(Duration::from_micros(120));
                        port.clear_break()?;
                        std::thread::sleep(Duration::from_micros(12));
                        port.write_all(&[0])?;
                        port.write_all(data)
                    })
            }
        };
        result.map_err(|error| {
            self.port = None;
            error.to_string()
        })
    }
}

#[cfg(test)]
#[path = "../../tests/dmx/usb.rs"]
mod tests;
