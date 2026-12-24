use super::*;

const SPOT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<GDTF DataVersion="1.2">
  <FixtureType Name="Test Spot" LongName="Acme Test Spot 300" Manufacturer="Acme" Description="A moving head">
<Geometries>
  <Geometry Name="Base"><Axis Name="Yoke"><Axis Name="Head">
    <Beam Name="Beam" BeamAngle="18" PowerConsumption="300"/>
  </Axis></Axis></Geometry>
</Geometries>
<DMXModes>
  <DMXMode Name="Standard 8ch" Geometry="Base">
    <DMXChannels>
      <DMXChannel DMXBreak="1" Offset="1,2" Default="32768/2"><LogicalChannel Attribute="Pan"/></DMXChannel>
      <DMXChannel DMXBreak="1" Offset="3" Default="128/1"><LogicalChannel Attribute="Tilt"/></DMXChannel>
      <DMXChannel DMXBreak="1" Offset="4"><LogicalChannel Attribute="Color1"/></DMXChannel>
      <DMXChannel DMXBreak="1" Offset="5"><LogicalChannel Attribute="Gobo1"/></DMXChannel>
      <DMXChannel DMXBreak="1" Offset="6" Default="255/1"><LogicalChannel Attribute="Shutter1"/></DMXChannel>
      <DMXChannel DMXBreak="1" Offset="7"><LogicalChannel Attribute="Dimmer"/></DMXChannel>
      <DMXChannel DMXBreak="1" Offset="8"><LogicalChannel Attribute="Zoom"/></DMXChannel>
      <DMXChannel DMXBreak="1" Offset=""><LogicalChannel Attribute="NoFeature"/></DMXChannel>
    </DMXChannels>
  </DMXMode>
</DMXModes>
  </FixtureType>
</GDTF>"#;

#[test]
fn a_gdtf_moving_head_gets_its_real_channels() {
    let real = description(SPOT).unwrap();
    assert_eq!(real.brand, "Acme");
    assert_eq!(real.model, "Test Spot 300");
    assert_eq!(real.look, "spot");
    assert_eq!(real.pan_tilt, 1);
    assert_eq!(real.zoom, 1);
    assert_eq!(real.watts, Some(300.0));
    let mode = &real.modes[0];
    assert_eq!(mode.0, "Standard 8ch");
    assert_eq!(mode.1, 8);
    assert_eq!(mode.2, "PpTK-SDZ");
    assert_eq!(mode.3, vec![[5, 255]]);
    let kind = real.to_type(0);
    assert_eq!(kind.channels, Some(8));
    assert!(kind.pan_tilt);
}

#[test]
fn a_gdtf_file_is_a_zip_with_the_description() {
    let mut bytes = Vec::new();
    {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(&mut bytes));
        zip.start_file("description.xml", zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut zip, SPOT.as_bytes()).unwrap();
        zip.finish().unwrap();
    }
    assert_eq!(read(&bytes).unwrap().model, "Test Spot 300");
    assert!(read(b"not a zip").is_err());
}
