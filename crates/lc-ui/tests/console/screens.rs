use super::*;

#[test]
fn reads_what_zcenery_screens_writes() {
    let text = r#"{"screens":[{"name":"eDP-1","id":"BOE 0x0A1B Unknown","label":"BOE 0x0A1B","size":"1920x1080","number":1},{"name":"HDMI-A-1","id":"Dell Inc. U2419H ABC123","label":"Dell Inc. U2419H","size":"1920x1080","number":2}],"touch":[{"id":"1267:12345:ELAN_Touchscreen","name":"ELAN Touchscreen","where":"built-in","screen":"HDMI-A-1","chosen":true}]}"#;
    let found: Found = serde_json::from_str(text).unwrap();
    assert_eq!(found.screens.len(), 2);
    assert_eq!(found.screens[1].number, 2);
    assert_eq!(found.touch[0].place, "built-in");
    assert!(found.touch[0].chosen);
    let none: Found = serde_json::from_str(r#"{"screens":[],"touch":[]}"#).unwrap();
    assert!(none.touch.is_empty());
}
