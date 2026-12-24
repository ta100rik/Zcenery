use super::*;

#[test]
fn turning_goes_clockwise_from_the_audience() {
    let ahead = [0.0, 0.0, 1.0];
    let right = turn(ahead, 90.0);
    assert!((right[0] - 1.0).abs() < 1e-9 && right[2].abs() < 1e-9);
    let back = turn(ahead, 180.0);
    assert!((back[2] + 1.0).abs() < 1e-9);
}

#[test]
fn every_built_in_kind_has_its_own_model() {
    let get = |kind: &str| {
        let fixture_type = lc_model::fixture_types::builtin()
            .into_iter()
            .find(|(name, _)| *name == kind)
            .map(|(_, fixture_type)| fixture_type)
            .unwrap();
        Body::of(kind, &fixture_type)
    };
    assert_eq!(
        get("spot"),
        Body::Head {
            big: false,
            slim: false
        }
    );
    assert_eq!(
        get("wash"),
        Body::Head {
            big: true,
            slim: false
        }
    );
    assert_eq!(
        get("beam"),
        Body::Head {
            big: false,
            slim: true
        }
    );
    assert_eq!(get("par"), Body::Par);
    assert_eq!(get("bar"), Body::Bar);
    assert_eq!(get("profile"), Body::Profile);
    assert_eq!(get("fresnel"), Body::Fresnel);
    assert_eq!(get("strobe"), Body::Panel);
    assert_eq!(get("blinder"), Body::Panel);
    assert_eq!(get("laser"), Body::Laser);
    assert_eq!(get("hazer"), Body::Machine);
    assert_eq!(get("fog"), Body::Machine);
}
