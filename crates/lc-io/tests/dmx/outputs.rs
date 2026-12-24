use super::*;

#[test]
fn default_outputs_send_sacn_only() {
    let outputs = Outputs::default();
    assert!(outputs.sacn && !outputs.artnet && outputs.usb.is_empty());
}

#[test]
fn thread_sends_art_net() {
    let rx = UdpSocket::bind("127.0.0.1:6454").expect("port 6454 free");
    rx.set_read_timeout(Some(Duration::from_secs(2))).ok();
    let link = start(Outputs {
        artnet: true,
        artnet_to: Ipv4Addr::LOCALHOST,
        sacn: false,
        usb: vec![],
    });
    let mut frame = [0u8; 512];
    frame[2] = 77;
    lock(&link).frames.insert(1, frame);
    let mut buf = [0u8; 600];
    let n = loop {
        let (n, _) = rx.recv_from(&mut buf).expect("a packet");
        if buf[20] == 77 {
            break n;
        }
    };
    assert_eq!(n, 530);
    std::thread::sleep(PERIOD * 2);
    assert!(
        lock(&link)
            .status
            .iter()
            .any(|status| status.name == "Art-Net" && status.ok)
    );
}
