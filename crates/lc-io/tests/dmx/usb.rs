use super::*;

#[test]
fn pro_message_layout() {
    let message = pro_message(&[1; 512]);
    assert_eq!(message.len(), 518);
    assert_eq!(&message[..5], &[0x7e, 6, 0x01, 0x02, 0]);
    assert_eq!((message[5], message[517]), (1, 0xe7));
}

#[test]
fn a_dmx_interface_is_recognised_by_its_usb_name_or_serial_number() {
    assert_eq!(kind_of(FTDI, "DMX USB PRO", ""), Some(UsbKind::Pro));
    let on_windows = "USB Serial Port (COM3)";
    assert_eq!(kind_of(FTDI, on_windows, "EN172589A"), Some(UsbKind::Pro));
    assert_eq!(kind_of(FTDI, on_windows, "A50285BIA"), Some(UsbKind::Open));
    assert_eq!(kind_of(RASPBERRY_PI, "Pico", ""), Some(UsbKind::Pro));
    assert_eq!(kind_of(0x1a86, "USB Serial", ""), None, "an Arduino clone");
}

/// What an Enttec DMX USB Pro does with the bytes it gets: finds each message
/// (0x7E, label, length LSB-first, data, 0xE7) and returns the DMX frames of label 6.
fn as_a_pro_reads(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut out = vec![];
    let mut i = 0;
    while let Some(offset) = bytes[i..].iter().position(|&byte| byte == 0x7e) {
        let message = &bytes[i + offset..];
        let Some(&[label, lo, hi]) = message.get(1..4) else {
            break;
        };
        let len = usize::from(u16::from_le_bytes([lo, hi]));
        let Some(&end) = message.get(4 + len) else {
            break;
        };
        assert_eq!(end, 0xe7, "every message ends with 0xE7");
        assert!(
            (25..=513).contains(&len),
            "the Pro takes 24 to 512 channels"
        );
        if label == 6 {
            assert_eq!(message[4], 0, "start code 0");
            out.push(message[5..4 + len].to_vec());
        }
        i += offset + 5 + len;
    }
    out
}

/// The output thread drives a serial port the way a real stick would be driven:
/// the other end of a pseudo-terminal reads the bytes back as a Pro does.
#[test]
fn a_pro_on_a_serial_port_gets_every_channel() {
    use std::io::Read;
    let (mut stick, console) = serialport::TTYPort::pair().expect("a pty pair");
    let path = console.name().expect("pty name");
    stick.set_timeout(Duration::from_millis(200)).ok();
    let link = crate::start(crate::Outputs {
        sacn: false,
        usb: vec![crate::UsbOut {
            port: path,
            kind: UsbKind::Pro,
            universe: 3,
        }],
        ..crate::Outputs::default()
    });
    let mut frame = [0u8; 512];
    for (i, value) in frame.iter_mut().enumerate() {
        *value = u8::try_from(i % 251).unwrap_or(0);
    }
    frame[0] = 255;
    frame[511] = 7;
    crate::lock(&link).frames.insert(3, frame);
    crate::lock(&link).frames.insert(1, [9; 512]);
    let (mut got, mut buf, t0) = (vec![], [0u8; 4096], Instant::now());
    while as_a_pro_reads(&got)
        .iter()
        .filter(|sent| sent[..] == frame[..])
        .count()
        < 5
    {
        assert!(
            t0.elapsed() < Duration::from_secs(3),
            "five frames within 3 s"
        );
        if let Ok(n) = stick.read(&mut buf) {
            got.extend_from_slice(&buf[..n]);
        }
    }
    let frames = as_a_pro_reads(&got);
    assert!(
        frames.iter().all(|sent| sent.len() == 512),
        "full universe each time"
    );
    assert!(
        frames.iter().all(|sent| sent[0] != 9),
        "only universe 3 goes to this stick"
    );
    let st = crate::lock(&link).status.clone();
    assert!(
        st.iter().any(|status| status.name == "DMX 3" && status.ok),
        "{st:?}"
    );
    // Stick pulled out: the status turns red instead of the thread stopping.
    drop(stick);
    drop(console);
    std::thread::sleep(Duration::from_millis(300));
    let st = crate::lock(&link).status.clone();
    assert!(
        st.iter().any(|status| status.name == "DMX 3" && !status.ok),
        "{st:?}"
    );
}

#[test]
fn missing_port_reports_an_error() {
    let mut open = Open::new("/dev/does-not-exist", UsbKind::Pro);
    assert!(open.send(&[0; 512]).is_err());
    assert_eq!(open.send(&[0; 512]), Err("not connected".into()));
}
