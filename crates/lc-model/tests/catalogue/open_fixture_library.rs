use super::import::hue_and_saturation;
use super::*;

#[test]
fn our_own_fixtures_are_in_the_catalogue() {
    let bar = search("beamz lcb144", 4);
    assert_eq!(bar.len(), 1, "the BeamZ LCB144 bar");
    assert_eq!(bar[0].modes[0].2, "RGBDS");
    assert_eq!(search("zq02622", 4)[0].modes[0].1, 28);
    assert_eq!(search("mini ledspot", 4)[0].look, "spot");
    assert_eq!(search("mini led wash", 4)[0].modes[0].2, "PpTt-DSRGBW");
    assert_eq!(OWN.len(), 4);
    assert!(
        catalogue()
            .iter()
            .filter(|real| real.key.starts_with("zcenery/"))
            .count()
            == 4
    );
}

#[test]
fn the_catalogue_has_real_brands() {
    let capability = catalogue();
    assert!(capability.len() > 500, "{}", capability.len());
    assert!(capability.iter().any(|real| real.brand == "Robe"));
    let hits = search("robin spot", 20);
    assert!(
        !hits.is_empty()
            && hits
                .iter()
                .all(|real| real.model.to_lowercase().contains("robin"))
    );
}

#[test]
fn a_moving_head_gets_its_real_channels() {
    let j = serde_json::json!({
        "name": "Test Spot",
        "categories": ["Moving Head"],
        "availableChannels": {
            "Pan": {"fineChannelAliases": ["Pan fine"], "capability": {"type": "Pan", "angleStart": "0deg", "angleEnd": "540deg"}},
            "Tilt": {"capability": {"type": "Tilt", "angleStart": "0deg", "angleEnd": "270deg"}},
            "Shutter": {"capabilities": [
                {"dmxRange": [0, 7], "type": "ShutterStrobe", "shutterEffect": "Closed"},
                {"dmxRange": [8, 15], "type": "ShutterStrobe", "shutterEffect": "Open"}]},
            "Dimmer": {"capability": {"type": "Intensity"}},
            "Gobo": {"defaultValue": 0, "capability": {"type": "WheelSlot"}},
            "Red": {"capability": {"type": "ColorIntensity", "color": "Red"}}
        },
        "modes": [{"name": "7ch", "channels": ["Pan", "Pan fine", "Tilt", "Shutter", "Dimmer", "Gobo", "Red"]}]
    });
    let real = read_fixture(&j, "Acme", "acme/test-spot").expect("reads");
    assert_eq!(real.look, "spot");
    assert_eq!(real.range, Some([540.0, 270.0]));
    assert_eq!(real.modes[0].2, "PpTSD-R");
    assert_eq!(real.modes[0].3, vec![[3, 8]], "the shutter opens");
    let kind_type = real.to_type(0);
    assert_eq!(kind_type.footprint(), 7);
    assert_eq!(kind_type.maker.as_deref(), Some("Acme"));
}

#[test]
fn a_colour_wheel_gets_its_colours() {
    let j = serde_json::json!({
        "name": "Wheel Spot", "categories": ["Moving Head"],
        "wheels": {"Color Wheel": {"slots": [{"type": "Open"}, {"type": "Color", "colors": ["#ff0000"]}, {"type": "Color", "colors": ["#0000ff"]}]}},
        "availableChannels": {
            "Dimmer": {"capability": {"type": "Intensity"}},
            "Color Wheel": {"capabilities": [
                {"dmxRange": [0, 9], "type": "WheelSlot", "slotNumber": 1},
                {"dmxRange": [10, 19], "type": "WheelSlot", "slotNumber": 2},
                {"dmxRange": [20, 29], "type": "WheelSlot", "slotNumber": 3},
                {"dmxRange": [30, 255], "type": "WheelRotation"}]}
        },
        "modes": [{"name": "2ch", "channels": ["Dimmer", "Color Wheel"]}]
    });
    let real = read_fixture(&j, "Acme", "acme/wheel-spot").expect("reads");
    assert_eq!(real.modes[0].2, "DK");
    assert_eq!(real.wheel, vec![[4, 0, 0], [14, 0, 100], [24, 240, 100]]);
    assert_eq!(real.col, 1);
    assert_eq!(real.to_type(0).wheel, real.wheel);
    assert_eq!(hue_and_saturation("#00ff00"), Some([120, 100]));
}

#[test]
fn brands_go_a_to_z_with_their_counts() {
    let brands = brands();
    assert!(brands.len() > 100, "{}", brands.len());
    assert!(
        brands
            .windows(2)
            .all(|w| w[0].0.to_lowercase() <= w[1].0.to_lowercase())
    );
    let robe = brands.iter().find(|x| x.0 == "Robe").expect("Robe");
    assert_eq!(robe.1, of_brand("Robe").len());
    assert_eq!(letter("Robe"), 'R');
    assert_eq!(letter("4Wall"), '#');
    let rows: Vec<_> = brands
        .iter()
        .filter(|x| letter(x.0) == 'R')
        .map(|x| x.0)
        .collect();
    assert!(
        rows.contains(&"Renkforce") && rows.contains(&"Robert Juliat"),
        "{rows:?}"
    );
    assert!(
        catalogue().iter().any(|real| !real.wheel.is_empty()),
        "colour wheels in the catalogue"
    );
}

#[test]
fn a_pixel_bar_writes_out_its_pixels() {
    let j = serde_json::json!({
        "name": "Bar", "categories": ["Pixel Bar"],
        "matrix": {"pixelCount": [4, 1, 1]},
        "templateChannels": {
            "Red $pixelKey": {"capability": {"type": "ColorIntensity", "color": "Red"}},
            "Green $pixelKey": {"capability": {"type": "ColorIntensity", "color": "Green"}}
        },
        "availableChannels": {"Dimmer": {"capability": {"type": "Intensity"}}},
        "modes": [{"name": "9ch", "channels": ["Dimmer", {"insert": "matrixChannels", "repeatFor": "eachPixelXYZ", "channelOrder": "perPixel", "templateChannels": ["Red $pixelKey", "Green $pixelKey"]}]}]
    });
    let real = read_fixture(&j, "Acme", "acme/bar").expect("reads");
    assert_eq!(real.modes[0].2, "DRGRGRGRG");
}
