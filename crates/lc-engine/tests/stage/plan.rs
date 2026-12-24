use super::*;

/// Koningsdag with every fixture on its truss's circuit, as by default (the example
/// itself splits the back truss over two, SCRUM-53).
fn by_truss() -> Show {
    let mut show = crate::generic_example();
    show.power.circuits.clear();
    show
}

#[test]
fn every_truss_is_a_circuit_with_its_fixtures_at_full_d183() {
    let engine = Engine::new(by_truss());
    let plan = engine.power_plan();
    let names: Vec<&str> = plan
        .circuits
        .iter()
        .map(|circuit| circuit.name.as_str())
        .collect();
    assert!(
        names.contains(&"Back truss") && names.contains(&"Front truss") && names.contains(&"Floor"),
        "{names:?}"
    );
    let back = plan
        .circuits
        .iter()
        .find(|circuit| circuit.name == "Back truss")
        .unwrap();
    // Six spots (400 W) and six washes (350 W).
    assert!((back.watts - 4500.0).abs() < 1e-9, "{}", back.watts);
    assert!((back.amps - 4500.0 / 230.0 / 0.9).abs() < 1e-9);
    assert!(back.share() > 1.0, "21.7 A on a 16 A breaker trips");
    let total: f64 = plan.circuits.iter().map(|circuit| circuit.watts).sum();
    assert!((plan.watts - total).abs() < 1e-9);
    assert!(
        (plan.phases.iter().sum::<f64>() - plan.amps).abs() < 1e-6,
        "every amp on a phase"
    );
    assert!(
        matches!(plan.supply, Supply::Three(32.0)),
        "{:?} {:?}",
        plan.supply,
        plan.phases
    );
    assert!(
        plan.estimated.contains(&"Spot".to_owned()),
        "built-in watts are typical figures"
    );
}

#[test]
fn imported_types_saved_without_watts_use_the_typical_figure_d183() {
    for show in Show::examples() {
        let engine = Engine::new(show.clone());
        let plan = engine.power_plan();
        for fixture in &engine.show.fixtures {
            let (watts, _) = engine.type_watts(&fixture.kind);
            assert!(watts > 0.0, "{}: {} has no watts", show.name, fixture.name);
        }
        assert!(plan.watts > 0.0, "{}", show.name);
    }
}

#[test]
fn moving_fixtures_and_breakers_changes_the_plan_d183() {
    let mut engine = Engine::new(by_truss());
    for id in [201, 202, 203, 204, 205, 206] {
        engine.set_circuit(id, "Washes");
    }
    engine.set_breaker("Washes", 32.0);
    let plan = engine.power_plan();
    let washes = plan
        .circuits
        .iter()
        .find(|circuit| circuit.name == "Washes")
        .unwrap();
    assert_eq!(washes.fixtures.len(), 6);
    assert!((washes.breaker - 32.0).abs() < 1e-9);
    let back = plan
        .circuits
        .iter()
        .find(|circuit| circuit.name == "Back truss")
        .unwrap();
    assert!(back.share() < SAFE, "the spots alone fit");
    // Back to its truss: no entry left.
    engine.set_circuit(201, "Back truss");
    assert!(!engine.show.power.circuits.contains_key(&201));
    // Typed-in watts win; at 120 V the same rig draws more amps.
    engine.set_type_watts("spot", Some(200.0));
    engine.set_volts(120.0);
    let plan = engine.power_plan();
    let back = plan
        .circuits
        .iter()
        .find(|circuit| circuit.name == "Back truss")
        .unwrap();
    assert!(
        (back.watts - (6.0 * 200.0 + 350.0)).abs() < 1e-9,
        "{}",
        back.watts
    );
    assert!((back.amps - back.watts / 120.0 / 0.9).abs() < 1e-9);
    assert!(!plan.estimated.contains(&"Spot".to_owned()));
    // Saved and opened again.
    let again = Show::open(&engine.show_json()).unwrap();
    assert_eq!(again.power, engine.show.power);
}

#[test]
fn a_small_rig_needs_one_plug_and_a_huge_one_more_supplies_d183() {
    let mut show = crate::generic_example();
    show.fixtures.truncate(2);
    let plan = Engine::new(show).power_plan();
    assert_eq!(plan.supply, Supply::Single(16.0));
    let mut engine = Engine::new(crate::generic_example());
    engine.set_type_watts("spot", Some(20_000.0));
    assert_eq!(engine.power_plan().supply, Supply::TooMuch);
}

#[test]
fn dmx_counts_channels_and_finds_overlaps_and_addresses_past_512_d183() {
    let mut engine = Engine::new(crate::generic_example());
    let plan = engine.dmx_plan();
    let one = plan.iter().find(|universe| universe.universe == 1).unwrap();
    assert!(one.overlaps.is_empty() && one.beyond.is_empty());
    assert_eq!(one.highest, 71);
    assert_eq!(one.used, 71);
    let at = |engine: &Engine, id: u32| {
        engine
            .show
            .fixtures
            .iter()
            .position(|fixture| fixture.id == id)
            .unwrap()
    };
    let (second, third) = (at(&engine, 102), at(&engine, 103));
    engine.show.fixtures[second].addr = 3;
    engine.show.fixtures[third].addr = 510;
    let plan = engine.dmx_plan();
    let one = plan.iter().find(|universe| universe.universe == 1).unwrap();
    assert_eq!(one.overlaps, vec![(101, 102)]);
    assert_eq!(one.beyond, vec![103]);
}
