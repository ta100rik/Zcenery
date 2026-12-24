use super::*;

const SPOT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE FixtureDefinition>
<FixtureDefinition xmlns="http://www.qlcplus.org/FixtureDefinition">
 <Manufacturer>Acme</Manufacturer>
 <Model>Spot 300</Model>
 <Type>Moving Head</Type>
 <Channel Name="Pan" Preset="PositionPan"/>
 <Channel Name="Pan Fine" Preset="PositionPanFine"/>
 <Channel Name="Tilt"><Group Byte="0">Tilt</Group></Channel>
 <Channel Name="Colour"><Group Byte="0">Colour</Group></Channel>
 <Channel Name="Gobo"><Group Byte="0">Gobo</Group></Channel>
 <Channel Name="Shutter">
  <Group Byte="0">Shutter</Group>
  <Capability Min="0" Max="31" Preset="ShutterClose">Closed</Capability>
  <Capability Min="32" Max="63" Preset="ShutterOpen">Open</Capability>
 </Channel>
 <Channel Name="Dimmer" Preset="IntensityDimmer"/>
 <Channel Name="Red"><Group Byte="0">Intensity</Group><Colour>Red</Colour></Channel>
 <Mode Name="8 Channel">
  <Channel Number="0">Pan</Channel>
  <Channel Number="1">Pan Fine</Channel>
  <Channel Number="2">Tilt</Channel>
  <Channel Number="3">Colour</Channel>
  <Channel Number="4">Gobo</Channel>
  <Channel Number="5">Shutter</Channel>
  <Channel Number="6">Dimmer</Channel>
  <Channel Number="7">Red</Channel>
 </Mode>
 <Mode Name="Empty"/>
 <Physical>
  <Lens Name="Other" DegreesMin="12" DegreesMax="24"/>
  <Focus Type="Head" PanMax="540" TiltMax="270"/>
  <Technical PowerConsumption="300"/>
 </Physical>
</FixtureDefinition>"#;

#[test]
fn a_qlc_moving_head_gets_its_real_channels() {
    let real = read(SPOT).unwrap();
    assert_eq!(
        (real.brand.as_str(), real.model.as_str()),
        ("Acme", "Spot 300")
    );
    assert_eq!(real.look, "spot", "a moving head with a gobo wheel");
    assert_eq!(real.modes.len(), 1, "a mode without channels is left out");
    let mode = &real.modes[0];
    assert_eq!(
        (mode.0.as_str(), mode.1, mode.2.as_str()),
        ("8 Channel", 8, "PpTK-SDR")
    );
    assert_eq!(mode.3, [[5, 32]], "the shutter stays open");
    assert_eq!((real.pan_tilt, real.col), (1, 1));
    assert_eq!(real.deg, Some([12.0, 24.0]));
    assert_eq!(real.range, Some([540.0, 270.0]));
    assert_eq!(real.watts, Some(300.0));
}

#[test]
fn the_summary_names_the_maker_model_and_type() {
    let found = summary(SPOT).unwrap();
    assert_eq!(
        (
            found.brand.as_str(),
            found.model.as_str(),
            found.kind.as_str()
        ),
        ("Acme", "Spot 300", "Moving Head")
    );
    assert!(summary("<GDTF/>").is_none());
}

#[test]
fn what_is_not_a_qlc_fixture_is_refused() {
    assert!(read("<GDTF/>").is_err());
    assert!(read("not xml").is_err());
}

/// A maintenance channel whose "Shutter reset" QLC+ marks as ShutterOpen, as in Chauvet's
/// Intimidator Beam 140SR V2.
const WITH_RESET: &str = r#"<FixtureDefinition>
 <Manufacturer>Acme</Manufacturer>
 <Model>Beam</Model>
 <Type>Moving Head</Type>
 <Channel Name="Function">
  <Group Byte="0">Maintenance</Group>
  <Capability Min="0" Max="159">No function</Capability>
  <Capability Min="160" Max="167" Preset="ShutterOpen">Shutter reset</Capability>
 </Channel>
 <Channel Name="Dimmer" Preset="IntensityDimmer"/>
 <Mode Name="2 Channel">
  <Channel Number="0">Function</Channel>
  <Channel Number="1">Dimmer</Channel>
 </Mode>
</FixtureDefinition>"#;

#[test]
fn a_maintenance_channel_is_never_held_on_its_reset() {
    let real = read(WITH_RESET).unwrap();
    assert!(
        real.modes[0].3.is_empty(),
        "nothing held: no constant reset"
    );
}

/// One channel for dimmer and strobe, as on Chauvet's MiN Wash: its "open" is held only
/// while the light is on, so it works as the light's shutter.
const DIMMER_STROBE: &str = r#"<FixtureDefinition>
 <Manufacturer>Acme</Manufacturer>
 <Model>Wash</Model>
 <Type>Color Changer</Type>
 <Channel Name="Dimmer/Strobe">
  <Group Byte="0">Intensity</Group>
  <Capability Min="0" Max="7">Off</Capability>
  <Capability Min="8" Max="134">Dimmer 100% to 0%</Capability>
  <Capability Min="240" Max="255" Preset="ShutterOpen">Open</Capability>
 </Channel>
 <Channel Name="Red" Preset="IntensityRed"/>
 <Mode Name="2 Channel">
  <Channel Number="0">Dimmer/Strobe</Channel>
  <Channel Number="1">Red</Channel>
 </Mode>
</FixtureDefinition>"#;

#[test]
fn a_dimmer_strobe_channel_works_as_the_shutter() {
    let mode = &read(DIMMER_STROBE).unwrap().modes[0];
    assert_eq!(mode.2, "SR", "the colour carries the brightness");
    assert_eq!(mode.3, [[0, 240]]);
}
