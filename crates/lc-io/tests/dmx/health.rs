use super::*;
use crate::dmx::rdm::sim::{Fixture, SimLine};

fn line() -> SimLine {
    let mut line = SimLine::default();
    let mut hot = Fixture::new(1, "Robe", "Spot", 16, 1);
    hot.temp = Some((92, 85));
    hot.lamp_hours = Some(1234);
    hot.status = vec![(4, 0x0011, 0, 0), (2, 0x0050, 0, 0)];
    line.fixtures.push(hot);
    let mut cool = Fixture::new(2, "Robe", "Wash", 14, 17);
    cool.temp = Some((41, 85));
    line.fixtures.push(cool);
    let mut gone = Fixture::new(3, "Martin", "Par", 8, 40);
    gone.answers_left = Some(2);
    line.fixtures.push(gone);
    line
}

#[test]
fn the_watch_hears_heat_lamp_hours_errors_and_lost_fixtures() {
    let mut line = line();
    let mut watch = Watch {
        fixtures: BTreeMap::from([(1, vec![1, 2, 3]), (2, vec![9])]),
        ..Watch::default()
    };
    // Universe 2 has no RDM line: its fixture is never asked.
    for _ in 0..60 {
        if let Some((universe, uid)) = watch.next(&[1]) {
            assert_eq!(universe, 1);
            watch.ask(&mut line, uid);
        }
    }
    let hot = &watch.health[&1];
    assert_eq!(hot.temp, Some((92.0, Some(85.0))));
    assert!(hot.hot());
    assert_eq!(hot.lamp_hours, Some(1234));
    assert_eq!(hot.notes.len(), 1, "the advisory is left out");
    assert_eq!(hot.warning().as_deref(), Some("The lamp went out"));
    let cool = &watch.health[&2];
    assert!(!cool.hot() && cool.warning().is_none());
    assert_eq!(cool.lamp_hours, None, "no lamp: not asked again");
    assert!(cool.unknown.contains(&LAMP_HOURS));
    let gone = &watch.health[&3];
    assert!(gone.answered && gone.lost());
    assert!(!watch.health.contains_key(&9));
    let warned: Vec<u64> = watch.warnings().into_iter().map(|(uid, _)| uid).collect();
    assert_eq!(warned, [1, 3]);
    // Cleared by the operator: the heat is still there.
    watch.health.entry(1).or_default().clear_notes();
    assert!(watch.health[&1].warning().is_some_and(|w| w.contains("92")));
}

#[test]
fn a_question_is_one_short_message() {
    let mut line = line();
    let mut watch = Watch {
        fixtures: BTreeMap::from([(1, vec![1])]),
        ..Watch::default()
    };
    let before = line.sent;
    if let Some((_, uid)) = watch.next(&[1]) {
        watch.ask(&mut line, uid);
    }
    assert_eq!(line.sent - before, 1, "one request, no retries");
}
