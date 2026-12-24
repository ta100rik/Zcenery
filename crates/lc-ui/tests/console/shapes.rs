use super::*;

#[test]
fn pick_makes_a_named_effect_on_the_beat() {
    let pick = Pick {
        shape: Shape::Fan,
        attr: Attribute::Pan,
        beats: 2.0,
        size: 0.5,
    };
    let (name, effect) = pick.effect();
    assert_eq!(name, "Fan · Movement · 2 beats");
    assert_eq!(effect.beats, Some(2.0));
    assert!((effect.size - 45.0).abs() < 1e-9);
    assert_eq!(effect.shape, Shape::Fan);
}
