use super::*;

#[test]
fn every_message_comes_out_on_its_own() {
    let mut messages = Messages::default();
    let sysex = [0xF0, 0x7D, 0x5A, 2, 0xF7];
    let stream = [&[0xE0, 1, 2, 0x90, 24, 127, 0xC1, 5][..], &sysex].concat();
    assert_eq!(
        messages.feed(&stream),
        [
            vec![0xE0, 1, 2],
            vec![0x90, 24, 127],
            vec![0xC1, 5],
            sysex.to_vec()
        ]
    );
}

#[test]
fn a_message_may_arrive_in_two_parts() {
    let mut messages = Messages::default();
    assert!(messages.feed(&[0xF0, 0x7D]).is_empty());
    assert_eq!(messages.feed(&[1, 0xF7]), [vec![0xF0, 0x7D, 1, 0xF7]]);
}

#[test]
fn bytes_that_belong_to_no_message_are_dropped() {
    let mut messages = Messages::default();
    assert_eq!(messages.feed(&[1, 2, 0xF7, 0x80, 3, 0]), [vec![0x80, 3, 0]]);
}
