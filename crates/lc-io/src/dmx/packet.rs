//! Network packets: Art-Net 4 `ArtDmx` and sACN (ANSI E1.31) data packets.

use crate::Frame;

/// An `ArtDmx` packet for Art-Net port-address `u` (0-based; 15 bits).
#[must_use]
pub fn artnet(seq: u8, universe: u16, data: &Frame) -> Vec<u8> {
    let mut packet = Vec::with_capacity(18 + 512);
    packet.extend_from_slice(b"Art-Net\0");
    packet.extend_from_slice(&0x5000u16.to_le_bytes()); // OpDmx
    packet.extend_from_slice(&14u16.to_be_bytes()); // protocol version
    let [net, sub] = (universe & 0x7fff).to_be_bytes();
    packet.extend_from_slice(&[seq, 0, sub, net]);
    packet.extend_from_slice(&512u16.to_be_bytes());
    packet.extend_from_slice(data);
    packet
}

/// Flags (0x7) and the length of a layer that starts at `at` in a packet of `len` bytes.
fn flen(len: usize, at: usize) -> [u8; 2] {
    (0x7000 | u16::try_from(len - at).unwrap_or(0)).to_be_bytes()
}

/// An E1.31 data packet for universe `u` (1-based) with 512 slots.
#[must_use]
pub fn sacn(cid: &[u8; 16], source: &str, seq: u8, universe: u16, data: &Frame) -> Vec<u8> {
    const LEN: usize = 638;
    let mut packet = Vec::with_capacity(LEN);
    // Root layer
    packet.extend_from_slice(&[0x00, 0x10, 0x00, 0x00]);
    packet.extend_from_slice(b"ASC-E1.17\0\0\0");
    packet.extend_from_slice(&flen(LEN, 16));
    packet.extend_from_slice(&4u32.to_be_bytes());
    packet.extend_from_slice(cid);
    // Framing layer
    packet.extend_from_slice(&flen(LEN, 38));
    packet.extend_from_slice(&2u32.to_be_bytes());
    let mut name = [0u8; 64];
    for (slot, byte) in name.iter_mut().zip(source.bytes().take(63)) {
        *slot = byte;
    }
    packet.extend_from_slice(&name);
    packet.extend_from_slice(&[100, 0, 0, seq, 0]); // priority, sync address, sequence, options
    packet.extend_from_slice(&universe.to_be_bytes());
    // DMP layer
    packet.extend_from_slice(&flen(LEN, 115));
    packet.extend_from_slice(&[0x02, 0xa1, 0, 0, 0, 1]);
    packet.extend_from_slice(&513u16.to_be_bytes());
    packet.push(0); // start code
    packet.extend_from_slice(data);
    packet
}

#[cfg(test)]
#[path = "../../tests/dmx/packet.rs"]
mod tests;
