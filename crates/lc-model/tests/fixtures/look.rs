use super::*;

#[test]
fn colours() {
    assert_eq!(rgb(0.0, 100.0), [1.0, 0.0, 0.0]);
    assert_eq!(rgb(120.0, 100.0), [0.0, 1.0, 0.0]);
    assert_eq!(rgb(200.0, 0.0), [1.0, 1.0, 1.0]);
}

#[test]
fn clamp_and_wrap() {
    assert!((Attribute::Hue.clamp(370.0) - 10.0).abs() < 1e-9);
    assert!((Attribute::Dim.clamp(140.0) - 100.0).abs() < 1e-9);
    assert!((Attribute::Pan.clamp(-100.0) + 90.0).abs() < 1e-9);
}

#[test]
fn partial_reads_the_prototype() {
    let partial: PartialLook = serde_json::from_str(r#"{"dim":80,"hue":30,"sat":60}"#).unwrap();
    assert_eq!(partial.dim, Some(80.0));
    assert_eq!(
        serde_json::to_string(&partial).unwrap(),
        r#"{"dim":80.0,"hue":30.0,"sat":60.0}"#
    );
}
