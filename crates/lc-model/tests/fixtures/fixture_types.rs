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

/// A real fixture's type keeps every mode, so it can be put in another one.
#[test]
fn a_real_type_can_be_put_in_another_mode() {
    let real = crate::open_fixture_library::catalogue()
        .iter()
        .find(|real| real.modes.len() > 1)
        .expect("a fixture with two modes");
    let first = real.to_type(0);
    assert_eq!(first.modes.len(), real.modes.len());
    let other = &real.modes[1];
    let second = first.in_mode(&other.0).expect("that mode");
    assert_eq!(second.mode.as_deref(), Some(other.0.as_str()));
    assert_eq!(second.footprint(), other.1);
    assert!(first.in_mode("no such mode").is_none());
}
