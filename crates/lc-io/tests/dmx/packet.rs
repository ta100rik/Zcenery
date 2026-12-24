use super::*;

#[test]
fn artnet_layout() {
    let mut data = [0u8; 512];
    data[0] = 255;
    let packet = artnet(7, 0x123, &data);
    assert_eq!(packet.len(), 530);
    assert_eq!(&packet[..8], b"Art-Net\0");
    assert_eq!(
        &packet[8..18],
        &[0x00, 0x50, 0, 14, 7, 0, 0x23, 0x01, 0x02, 0x00]
    );
    assert_eq!(packet[18], 255);
}

#[test]
fn sacn_layout() {
    let mut data = [0u8; 512];
    data[511] = 9;
    let packet = sacn(&[1; 16], "Zcenery", 3, 2, &data);
    assert_eq!(packet.len(), 638);
    assert_eq!(&packet[16..18], &[0x72, 0x6e]);
    assert_eq!(&packet[38..40], &[0x72, 0x58]);
    assert_eq!(&packet[44..51], b"Zcenery");
    assert_eq!((packet[108], packet[111]), (100, 3));
    assert_eq!(&packet[113..115], &[0, 2]);
    assert_eq!(&packet[115..117], &[0x72, 0x0b]);
    assert_eq!(&packet[123..126], &[0x02, 0x01, 0]);
    assert_eq!(packet[637], 9);
}
