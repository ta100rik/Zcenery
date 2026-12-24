use super::controller::{Line, Rdm};
use super::packet::{DEVICE_INFO, GET, Packet, branch_answer, read_branch};
use super::pro_line::ProLine;
use super::sim::{Fixture, SimLine};
use serialport::SerialPort;
use std::io::Write;
use std::time::Duration;

#[test]
fn a_packet_goes_round_with_its_checksum() {
    let packet = Packet::request(0x1234_5678_9ABC, 7, GET, DEVICE_INFO, vec![1, 2]);
    let bytes = packet.bytes();
    assert_eq!(bytes.len(), 26 + 2);
    assert_eq!(Packet::parse(&bytes), Some(packet));
    let mut broken = bytes;
    broken[5] ^= 1;
    assert_eq!(Packet::parse(&broken), None);
    assert_eq!(
        read_branch(&branch_answer(0x4D41_1234_5678)),
        Some(0x4D41_1234_5678)
    );
}

#[test]
fn discovery_finds_every_fixture_and_asks_who_it_is() {
    let mut line = SimLine::default();
    for (n, uid) in [
        0x5253_0000_0001u64,
        0x5253_0000_0002,
        0x4D41_0100_0000,
        0x0001_FFFF_0000,
    ]
    .into_iter()
    .enumerate()
    {
        let address = u16::try_from(n * 16 + 1).unwrap_or(1);
        line.fixtures
            .push(Fixture::new(uid, "Robe", "Spot 160", 16, address));
    }
    line.fixtures[1].label = "Left".into();
    let mut rdm = Rdm::new(line);
    let mut last = (0, 0);
    let found = rdm.scan(&mut |done, of| last = (done, of));
    assert_eq!(last, (4, 4));
    assert_eq!(found.len(), 4);
    let left = found
        .iter()
        .find(|f| f.uid == 0x5253_0000_0002)
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        (
            left.maker.as_str(),
            left.model.as_str(),
            left.label.as_str()
        ),
        ("Robe", "Spot 160", "Left")
    );
    assert_eq!((left.footprint, left.address), (16, 17));
    assert!(rdm.line.sent < 400, "{} messages", rdm.line.sent);

    // A new address, said on the line.
    assert!(rdm.set_address(0x5253_0000_0002, 100));
    assert_eq!(rdm.about(0x5253_0000_0002).address, 100);
}

/// The Pro's side: a pseudo-terminal answers label 7/11 as a widget with fixtures would.
#[test]
fn a_pro_widget_carries_rdm() {
    use std::io::Read;
    let (mut widget, console) = serialport::TTYPort::pair().expect("a pty pair");
    widget.set_timeout(Duration::from_millis(500)).ok();
    let mut line = SimLine::default();
    line.fixtures
        .push(Fixture::new(0x4D41_0000_0009, "Martin", "Mac Aura", 14, 33));
    let server = std::thread::spawn(move || {
        let mut buf = vec![];
        let mut chunk = [0u8; 600];
        let mut handled = 0;
        while handled < 200 {
            let Ok(n) = widget.read(&mut chunk) else {
                break;
            };
            buf.extend_from_slice(&chunk[..n]);
            while buf.len() >= 5 && buf[0] == 0x7E {
                let len = usize::from(u16::from_le_bytes([buf[2], buf[3]]));
                if buf.len() < 5 + len {
                    break;
                }
                let (label, data) = (buf[1], buf[4..4 + len].to_vec());
                buf.drain(..5 + len);
                handled += 1;
                let answer = if label == 11 {
                    line.branch(&data)
                } else {
                    line.request(&data)
                };
                let mut out = vec![];
                if let Some(answer) = answer {
                    let mut reply = vec![0x7E, 5];
                    reply.extend_from_slice(
                        &u16::try_from(answer.len() + 1).unwrap_or(0).to_le_bytes(),
                    );
                    reply.push(0);
                    reply.extend_from_slice(&answer);
                    reply.push(0xE7);
                    out.extend(reply);
                }
                if label == 11 || out.is_empty() {
                    out.extend_from_slice(&[0x7E, 12, 0, 0, 0xE7]);
                }
                if widget.write_all(&out).is_err() {
                    return;
                }
            }
        }
    });
    let found = Rdm::new(ProLine::new(console)).scan(&mut |_, _| {});
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].model, "Mac Aura");
    assert_eq!((found[0].footprint, found[0].address), (14, 33));
    drop(server);
}
