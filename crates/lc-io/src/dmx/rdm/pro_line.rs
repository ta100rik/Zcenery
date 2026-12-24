//! RDM over an Enttec DMX USB Pro (or a compatible widget): its labels 7 (request),
//! 11 (discovery), 5 (reply) and 12 (no more reply).

use super::controller::Line;
use super::packet::START;
use std::io::{Read, Write};
use std::time::{Duration, Instant};

/// An Enttec DMX USB Pro (or compatible) as an RDM line, on its serial port.
pub struct ProLine<P: Read + Write> {
    port: P,
    buf: Vec<u8>,
    wait: Duration,
}

impl<P: Read + Write> ProLine<P> {
    pub fn new(port: P) -> Self {
        Self {
            port,
            buf: vec![],
            wait: Duration::from_millis(100),
        }
    }

    /// How long to wait for an answer (the health watch keeps it short, D226).
    #[must_use]
    pub const fn with_wait(mut self, wait: Duration) -> Self {
        self.wait = wait;
        self
    }

    fn send(&mut self, label: u8, data: &[u8]) -> bool {
        let mut message = vec![0x7E, label];
        message.extend_from_slice(&u16::try_from(data.len()).unwrap_or(0).to_le_bytes());
        message.extend_from_slice(data);
        message.push(0xE7);
        self.buf.clear();
        self.port
            .write_all(&message)
            .and_then(|()| self.port.flush())
            .is_ok()
    }

    /// The next whole message from the widget: (label, data).
    fn message(&mut self, until: Instant) -> Option<(u8, Vec<u8>)> {
        let mut chunk = [0u8; 600];
        loop {
            if let Some(start) = self.buf.iter().position(|byte| *byte == 0x7E) {
                self.buf.drain(..start);
                if self.buf.len() >= 4 {
                    let len = usize::from(u16::from_le_bytes([self.buf[2], self.buf[3]]));
                    if self.buf.len() > 4 + len {
                        let label = self.buf[1];
                        let data = self.buf[4..4 + len].to_vec();
                        let end = self.buf[4 + len];
                        self.buf.drain(..=4 + len);
                        if end == 0xE7 {
                            return Some((label, data));
                        }
                        continue;
                    }
                }
            } else {
                self.buf.clear();
            }
            if Instant::now() >= until {
                return None;
            }
            match self.port.read(&mut chunk) {
                Ok(0) => std::thread::sleep(Duration::from_millis(1)),
                Ok(n) => self.buf.extend_from_slice(&chunk[..n]),
                Err(err) if err.kind() == std::io::ErrorKind::TimedOut => {}
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(_) => return None,
            }
        }
    }
}

impl<P: Read + Write> Line for ProLine<P> {
    fn request(&mut self, bytes: &[u8]) -> Option<Vec<u8>> {
        if !self.send(7, bytes) {
            return None;
        }
        let until = Instant::now() + self.wait;
        while let Some((label, data)) = self.message(until) {
            match label {
                // Received: status byte, then the reply from its start code.
                5 if data.first() == Some(&0) && data.get(1) == Some(&START) => {
                    return Some(data[1..].to_vec());
                }
                12 => return None,
                _ => {}
            }
        }
        None
    }

    fn branch(&mut self, bytes: &[u8]) -> Option<Vec<u8>> {
        if !self.send(11, bytes) {
            return None;
        }
        let until = Instant::now() + self.wait;
        let mut answer = None;
        // The answer, then always the timeout message: wait for it before the next request.
        while let Some((label, data)) = self.message(until) {
            match label {
                5 if answer.is_none() && !data.is_empty() => {
                    // A broken frame still means somebody answered.
                    answer = Some(if data[0] == 0 {
                        data[1..].to_vec()
                    } else {
                        vec![0]
                    });
                }
                12 => break,
                _ => {}
            }
        }
        answer
    }
}
