//! MIDI bytes in USB-MIDI 1.0 event packets (4 bytes each: cable and code index, then up
//! to 3 MIDI bytes). The programmer's firmware packs what [`crate::midi`] writes and
//! unpacks what the console sends; on the console the operating system does this.

/// Packs whole MIDI messages (channel messages, SysEx, real-time bytes) on cable 0 and gives
/// each packet to `packet`. Bytes that start no message are skipped.
pub fn pack(bytes: &[u8], mut packet: impl FnMut([u8; 4])) {
    let mut at = 0;
    while at < bytes.len() {
        let status = bytes[at];
        match status {
            0x80..=0xEF => {
                let len = if matches!(status & 0xF0, 0xC0 | 0xD0) {
                    2
                } else {
                    3
                };
                let Some(message) = bytes.get(at..at + len) else {
                    return;
                };
                let mut out = [status >> 4, 0, 0, 0];
                out[1..=len].copy_from_slice(message);
                packet(out);
                at += len;
            }
            0xF0 => {
                let end = bytes[at..]
                    .iter()
                    .position(|byte| *byte == 0xF7)
                    .map_or(bytes.len(), |end| at + end + 1);
                for chunk in bytes[at..end].chunks(3) {
                    let last = chunk.last() == Some(&0xF7);
                    let code = if last { 0x4 + chunk.len() as u8 } else { 0x4 };
                    let mut out = [code, 0, 0, 0];
                    out[1..=chunk.len()].copy_from_slice(chunk);
                    packet(out);
                }
                at = end;
            }
            0xF8..=0xFF => {
                packet([0xF, status, 0, 0]);
                at += 1;
            }
            _ => at += 1,
        }
    }
}

/// The MIDI bytes in one packet.
#[must_use]
pub fn unpack(packet: &[u8; 4]) -> &[u8] {
    let len = match packet[0] & 0x0F {
        0x5 | 0xF => 1,
        0x2 | 0x6 | 0xC | 0xD => 2,
        0x3 | 0x4 | 0x7 | 0x8 | 0x9 | 0xA | 0xB | 0xE => 3,
        _ => 0,
    };
    &packet[1..=len.max(1)][..len]
}

#[cfg(test)]
#[path = "../tests/usb.rs"]
mod tests;
