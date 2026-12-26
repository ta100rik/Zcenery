use super::*;
use lc_model::Show;

fn found(uid: u64, model: &str, footprint: u16, address: u16) -> Found {
    Found {
        uid,
        maker: "Robe".into(),
        model: model.into(),
        footprint,
        address,
        ..Found::default()
    }
}

#[test]
fn new_fixtures_are_patched_and_clashes_flagged() {
    let mut engine = Engine::new(Show::new("RDM"));
    let line = vec![
        found(1, "Spot 160", 16, 1),
        found(2, "Wash 300", 12, 17),
        // Overlaps the wash: 20..27 inside 17..28.
        found(3, "Par LED", 8, 20),
        found(4, "Hazer", 0, 0),
    ];
    let states = engine.rdm_states(&line, 1);
    assert_eq!(
        states,
        [
            State::New,
            State::Clash(2),
            State::Clash(1),
            State::NoAddress
        ]
    );
    engine.rdm_patch(&line, 1);
    assert_eq!(engine.show.fixtures.len(), 1);
    let spot = &engine.show.fixtures[0];
    assert_eq!((spot.universe, spot.addr), (1, 1));
    assert_eq!(engine.show.footprint(spot), 16, "the real footprint");
    let kind = engine
        .show
        .fixture_type(&spot.kind)
        .cloned()
        .unwrap_or_default();
    assert!(kind.pan_tilt, "a spot moves");
    // Scanned again: the spot is in the show now, with its RDM id for the health watch.
    assert_eq!(engine.rdm_states(&line, 1)[0], State::InShow(spot.id));
    assert_eq!(spot.rdm, Some(1));
    let spot_id = spot.id;
    engine.show.fixtures[0].rdm = None;
    assert_eq!(engine.rdm_remember(&line, 1), 1);
    assert_eq!(engine.rdm_watch().get(&1), Some(&vec![1]));
    let spot = engine.show.fixture(spot_id).cloned().expect("the spot");
    // A fixture on channels the spot uses, starting elsewhere: taken, not patched.
    let late = [found(5, "Par LED", 8, 9)];
    assert_eq!(engine.rdm_states(&late, 1), [State::Taken(spot.id)]);
    engine.rdm_patch(&late, 1);
    assert_eq!(engine.show.fixtures.len(), 1);
}

#[test]
fn a_type_name_gets_a_look() {
    assert_eq!(guess_look("Robe BMFL Spot"), "spot");
    assert_eq!(guess_look("Martin MAC Aura"), "wash");
    assert_eq!(guess_look("ETC Source Four 26°"), "profile");
    assert_eq!(guess_look("LED Par 64"), "par");
    assert_eq!(guess_look("MDG Hazer"), "hazer");
}
