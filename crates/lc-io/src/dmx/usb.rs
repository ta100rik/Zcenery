//! USB DMX interfaces: Enttec DMX USB Pro and Open DMX USB (both FTDI serial chips).

use std::io::Write;
use std::path::Path;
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

fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .map(|text| text.trim().to_owned())
        .unwrap_or_default()
}

/// Finds FTDI (0403) and Raspberry Pi Pico (2e8a) serial ports through sysfs.
#[must_use]
pub fn find_ports() -> Vec<UsbPort> {
    let Ok(dir) = std::fs::read_dir("/sys/class/tty") else {
        return vec![];
    };
    let mut ports: Vec<UsbPort> = dir
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !(name.starts_with("ttyUSB") || name.starts_with("ttyACM")) {
                return None;
            }
            // tty -> interface -> USB device: the first parent with idVendor.
            let dev = std::fs::canonicalize(entry.path().join("device")).ok()?;
            let usb = dev
                .ancestors()
                .find(|ancestor| ancestor.join("idVendor").exists())?;
            let vendor = read(&usb.join("idVendor"));
            let product = read(&usb.join("product"));
            let kind = match vendor.as_str() {
                "2e8a" => UsbKind::Pro,
                "0403" if product.to_uppercase().contains("PRO") => UsbKind::Pro,
                "0403" => UsbKind::Open,
                _ => return None,
            };
            Some(UsbPort {
                port: format!("/dev/{name}"),
                product,
                kind,
            })
        })
        .collect();
    ports.sort_by(|first, second| first.port.cmp(&second.port));
    ports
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
