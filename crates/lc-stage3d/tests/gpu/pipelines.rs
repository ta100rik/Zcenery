use super::*;

/// Every graphics card gets these texts, so a mistake in one must not wait for a user to find.
#[test]
fn the_shaders_are_right() {
    for (name, text) in [
        ("things", THINGS),
        ("beams", BEAMS),
        ("shadow", SHADOW),
        ("show", SHOW),
    ] {
        let module = naga::front::wgsl::parse_str(text)
            .unwrap_or_else(|error| panic!("{name}: {}", error.emit_to_string(text)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .unwrap_or_else(|error| panic!("{name}: {}", error.emit_to_string(text)));
    }
}
