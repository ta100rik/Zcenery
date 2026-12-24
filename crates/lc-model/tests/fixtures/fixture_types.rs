use super::*;

#[test]
fn footprints() {
    let lib = builtin();
    let get = |key: &str| lib.iter().find(|(x, _)| *x == key).unwrap().1.footprint();
    assert_eq!(get("spot"), 7);
    assert_eq!(get("par"), 4);
    assert_eq!(get("hazer"), 1);
}

#[test]
fn imports_an_ofl_moving_head() {
    let j = serde_json::json!({
        "name": "Sharpy", "categories": ["Moving Head"],
        "availableChannels": {"Pan": {"capability": {"type": "Pan"}}, "Tilt": {"capability": {"type": "Tilt"}},
            "Color": {"capabilities": [{"type": "WheelSlot"}]}},
        "modes": [{"name": "16ch", "channels": ["Pan", "Tilt", "Color"]}]
    });
    let kind_type = from_ofl(&j).unwrap();
    assert!(kind_type.pan_tilt && kind_type.col && !kind_type.zoom && kind_type.ofl);
    assert_eq!(kind_type.look.as_deref(), Some("beam"));
    assert_eq!(kind_type.footprint(), 3);
    assert!(from_ofl(&serde_json::json!({"name": "x"})).is_none());
}
