use super::*;
use crate::midi::wing::is_wing;
use crate::midi::xtouch::is_xtouch;

#[test]
fn the_wing_is_found_by_its_usb_name() {
    let cards = " 0 [PCH            ]: HDA-Intel - HDA Intel PCH\n                      HDA Intel PCH at 0xf\n 2 [Zcenery        ]: USB-Audio - Zcenery Wing\n                      Bites and Bytes Zcenery Wing at usb-0000";
    assert_eq!(card(cards, is_wing), Some(2));
    assert_eq!(card(" 0 [PCH ]: HDA-Intel - HDA Intel PCH", is_wing), None);
}

#[test]
fn both_x_touch_models_are_found_in_the_sound_cards() {
    let cards = " 0 [PCH            ]: HDA-Intel - HDA Intel PCH\n \
                 1 [XTouch         ]: USB-Audio - X-Touch\n";
    assert_eq!(card(cards, is_xtouch), Some(1));
    assert_eq!(
        card(" 2 [COMPACT ]: USB-Audio - X-TOUCH COMPACT\n", is_xtouch),
        Some(2)
    );
    assert_eq!(
        card(" 0 [Zcenery ]: USB-Audio - Zcenery\n", is_xtouch),
        None
    );
}

#[test]
fn windows_names_are_recognised_too() {
    assert!(is_xtouch("X-Touch INT"));
    assert!(is_wing("Zcenery Wing"));
    assert!(!is_wing("Microsoft GS Wavetable Synth"));
}
