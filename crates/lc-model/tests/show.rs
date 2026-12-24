use serde_json::Value;

use crate::{
    BASIC_GROUPS, Fixture, Group, KNOWN_KEYS, OpenError, Piece, PieceKind, Room, TrussSide,
    assign_part, effect_library, iso_now, newer_than_me,
};

use super::*;

fn piece(id: &str, kind: PieceKind, [x, z]: [f64; 2], [width, depth, height]: [f64; 3]) -> Piece {
    Piece {
        extra: Default::default(),
        id: id.into(),
        kind,
        x,
        z,
        rot: 0.0,
        width,
        depth,
        height,
        legs: false,
        name: String::new(),
    }
}

#[test]
fn a_chair_stands_on_the_stage_deck_and_a_riser_on_the_deck() {
    let mut show = Show::new("Zaal");
    show.scenery = vec![
        piece("deck", PieceKind::Deck, [0.0, 0.0], [8.0, 4.0, 1.0]),
        piece("riser", PieceKind::Deck, [2.0, 0.0], [2.0, 2.0, 0.4]),
        piece("chair", PieceKind::Chairs, [-2.0, 1.0], [1.0, 1.0, 0.9]),
        piece("drum chair", PieceKind::Chairs, [2.0, 0.5], [0.6, 0.6, 0.9]),
        piece("off", PieceKind::Chairs, [9.0, 0.0], [1.0, 1.0, 0.9]),
        piece("truss", PieceKind::Truss, [0.0, 0.0], [6.0, 0.3, 6.0]),
    ];
    let base = |id: &str| show.base(show.piece(id).unwrap());
    assert!((base("chair") - 1.0).abs() < 1e-9, "on the deck");
    assert!((base("riser") - 1.0).abs() < 1e-9, "the riser on the deck");
    assert!(
        (base("drum chair") - 1.4).abs() < 1e-9,
        "on the riser on the deck"
    );
    assert!(base("off").abs() < 1e-9, "beside the stage: the floor");
    assert!(base("truss").abs() < 1e-9, "a truss stands on the floor");
    assert!(
        base("deck").abs() < 1e-9,
        "a deck never stands on a smaller one"
    );
}

#[test]
fn a_piece_turns_any_way_and_keeps_the_old_quarter_turns() {
    let mut row = piece("row", PieceKind::Chairs, [0.0, 0.0], [4.0, 1.0, 0.9]);
    for (rot, axis, foot) in [
        (0.0, [1.0, 0.0], [4.0, 1.0]),
        (90.0, [0.0, 1.0], [1.0, 4.0]),
        (180.0, [1.0, 0.0], [4.0, 1.0]),
        (270.0, [0.0, 1.0], [1.0, 4.0]),
    ] {
        row.rot = rot;
        assert_eq!(row.axis(), axis, "{rot}");
        let got = row.footprint();
        assert!(
            (got[0] - foot[0]).abs() < 1e-9 && (got[1] - foot[1]).abs() < 1e-9,
            "{rot}"
        );
    }
    // 45°: the box around it grows, and its corner along the axis is under it.
    row.rot = 45.0;
    let [w, d] = row.footprint();
    assert!((w - 5.0 / 2f64.sqrt()).abs() < 1e-9 && (d - w).abs() < 1e-9);
    assert!(row.contains(1.4, 1.4));
    assert!(!row.contains(1.4, -1.4));
    // Facing the other way: the backs swap sides.
    row.rot = 180.0;
    assert!((row.frame().1[1] + 1.0).abs() < 1e-9);
}

#[test]
fn a_venue_template_keeps_the_rig_and_drops_the_line_up_d196() {
    let show = Show::examples()
        .iter()
        .find(|show| !show.lineup.artists.is_empty())
        .expect("an example with a line-up")
        .clone();
    let venue = show.venue_template("  Paradiso / main.zhow ");
    assert_eq!(venue.name, "Paradiso  main");
    assert!(venue.lineup.artists.is_empty());
    assert!(venue.playback.is_none() && venue.author.is_empty());
    assert_eq!(venue.fixtures.len(), show.fixtures.len());
    assert_eq!(venue.scenery.len(), show.scenery.len());
    assert_eq!(venue.room, show.room);
    let again = Show::open(&venue.to_json()).expect("opens");
    assert_eq!(again.fixtures.len(), show.fixtures.len());
}

#[test]
fn fixtures_hang_on_the_legs_of_a_truss() {
    let mut show = Show::example();
    let index = show
        .fixtures
        .iter()
        .position(|fixture| fixture.truss.is_some())
        .unwrap();
    let piece = show
        .piece(show.fixtures[index].truss.as_deref().unwrap())
        .unwrap()
        .clone();
    show.fixtures[index].side = TrussSide::Left;
    show.fixtures[index].y = 2.0;
    let left = show.position(&show.fixtures[index]);
    show.fixtures[index].side = TrussSide::Right;
    let right = show.position(&show.fixtures[index]);
    assert!((left[1] - 2.0).abs() < 1e-9 && (right[1] - 2.0).abs() < 1e-9);
    assert!(
        (right[0] - left[0] - (piece.width - 0.6)).abs() < 1e-9,
        "one leg at each end"
    );
    assert!(left[0] < piece.x && right[0] > piece.x);
    let back = Show::open(&show.to_json()).unwrap();
    assert_eq!(
        (back.fixtures[index].side, back.fixtures[index].y),
        (TrussSide::Right, 2.0)
    );
    // Under, the default, is not written.
    assert_eq!(show.to_json().matches("\"side\"").count(), 1);
}

#[test]
fn the_example_venues_open() {
    let examples = Show::examples();
    let n: Vec<(&str, usize)> = examples
        .iter()
        .map(|show| (show.name.as_str(), show.fixtures.len()))
        .collect();
    assert_eq!(n[1], ("Polderpop-Hoofdpodium", 78));
    assert_eq!(n[2], ("Podium-Kelder", 35));
    assert_eq!(n[3], ("Clubzaal-West", 86));
    assert_eq!(n[4], ("Schoolzaal-Oost", 22));
    for show in examples {
        for fixture in &show.fixtures {
            assert!(
                show.clash(
                    Some(fixture.id),
                    fixture.universe,
                    fixture.addr,
                    show.footprint(fixture)
                )
                .is_none(),
                "{}",
                fixture.name
            );
        }
    }
}

/// Every example has a line-up to show what the console can do (D139) and walk-in
/// lamps (D138); each scene's groups are in the show, and each effect has fixtures that
/// can do it.
#[test]
fn every_example_has_a_line_up_with_effects_and_walk_in_lamps() {
    for show in Show::examples() {
        let groups = show.all_groups();
        let group = |n: &str| {
            groups
                .iter()
                .find(|group| group.0 == n)
                .map(|group| group.1.clone())
        };
        assert!(show.lineup.artists.len() >= 2, "{}: artists", show.name);
        assert!(!show.walk.ids.is_empty(), "{}: walk-in lamps", show.name);
        let mut effects = 0;
        for z in &show.lineup.artists {
            assert!(
                !z.slot.is_empty() && !z.songs.is_empty(),
                "{}: {}",
                show.name,
                z.name
            );
            for sc in z.songs.iter().flat_map(|song| &song.scenes) {
                for group_name in sc.group_values.keys() {
                    assert!(
                        group(group_name).is_some_and(|ids| !ids.is_empty()),
                        "{}: {group_name}",
                        show.name
                    );
                }
                for x in &sc.fx {
                    let group_name = x.grp.as_deref().unwrap_or_default();
                    let ids = group(group_name).unwrap_or_else(|| x.ids.clone());
                    let can = ids
                        .iter()
                        .filter_map(|id| show.fixture(*id))
                        .any(|fixture| {
                            show.fixture_type(&fixture.kind)
                                .is_some_and(|kind_type| kind_type.has(x.fx.attr))
                        });
                    assert!(
                        can,
                        "{}: {:?} on {group_name} in {}",
                        show.name, x.fx.attr, sc.name
                    );
                    effects += 1;
                }
            }
        }
        assert!(effects >= 10, "{}: {effects} effects", show.name);
    }
}

#[test]
fn example_matches_the_prototype() {
    let show = Show::example();
    assert_eq!(show.fixtures.len(), 19);
    let ids: Vec<u32> = show.fixtures.iter().map(|fixture| fixture.id).collect();
    assert_eq!(&ids[..4], &[101, 201, 102, 202]);
    assert!(ids.contains(&1101) && ids.contains(&302));
    // Spots go to universe 1, washes to 2 (their preferred universes), no overlaps.
    for fixture in &show.fixtures {
        assert!(
            show.clash(
                Some(fixture.id),
                fixture.universe,
                fixture.addr,
                show.footprint(fixture)
            )
            .is_none(),
            "{} overlaps",
            fixture.name
        );
    }
    assert_eq!(show.fixture(201).map(|fixture| fixture.universe), Some(2));
    let z = &show.lineup.artists[0];
    assert_eq!(z.songs.len(), 3);
    // Each scene is a full picture: Hot amber keeps what Amber wash set on fixture 1101.
    assert!(z.songs[0].scenes[1].fixture_values.contains_key(&1101));
}

/// The venue's furniture (D147) is saved and opened like any piece, under its own name.
#[test]
fn every_scenery_piece_round_trips() {
    let mut show = Show::new("Zaal");
    for (index, kind) in PieceKind::ALL.into_iter().enumerate() {
        let [w, depth, height] = kind.size();
        show.scenery.push(Piece {
            extra: Default::default(),
            id: format!("p{index}"),
            kind,
            x: 0.0,
            z: 0.0,
            rot: 0.0,
            width: w,
            depth,
            height,
            legs: false,
            name: String::new(),
        });
    }
    let text = show.to_json();
    for n in ["curtain", "chairs", "bar", "table", "desk", "pillar"] {
        assert!(text.contains(&format!("\"type\":\"{n}\"")), "{n}");
    }
    let back = Show::open(&text).expect("opens");
    let kinds: Vec<PieceKind> = back.scenery.iter().map(|piece| piece.kind).collect();
    assert_eq!(kinds, PieceKind::ALL);
}

/// A show from the library names who made it (D151), up to 40 characters.
#[test]
fn a_library_show_names_its_maker() {
    let mut show = Show::new("Club");
    assert!(!show.to_json().contains("\"by\""), "no maker, no field");
    show.author = "Lena Licht".into();
    show.from = "ex-koningsdag-2027".into();
    let back = Show::open(&show.to_json()).expect("opens");
    assert_eq!(
        (back.author.as_str(), back.from.as_str()),
        ("Lena Licht", "ex-koningsdag-2027")
    );
    let bad = show.to_json().replace("ex-koningsdag-2027", "../etc");
    assert_eq!(
        Show::open(&bad).expect("opens").from,
        "",
        "only a library id"
    );
}

/// A show put together in the website's library (D145) opens with its new artists, their
/// own fixture type and the added scene.
#[test]
fn library_show_opens() {
    let text = include_str!("../../../apps/web/tests/data/composed.zhow");
    let show = Show::open(text).expect("opens");
    let names: Vec<&str> = show
        .lineup
        .artists
        .iter()
        .map(|z| z.name.as_str())
        .collect();
    assert_eq!(names[names.len() - 3..], ["Froukje", "Racoon", "Racoon 2"]);
    let own = &show.lineup.artists[names.len() - 2].fixtures[0];
    let kind_type = show
        .fixture_type(&own.kind)
        .expect("their type is in the show");
    assert_eq!(
        (kind_type.name.as_str(), kind_type.footprint()),
        ("Robin 600E Spot", 25)
    );
    let ids: Vec<u32> = show
        .lineup
        .interludes
        .iter()
        .filter_map(|interlude| interlude.id)
        .collect();
    assert!(show.lineup.artists.iter().all(|z| {
        z.interlude_id
            .is_none_or(|interlude_id| ids.contains(&interlude_id))
    }));
}

/// D239: a show from a newer Zcenery keeps what this one doesn't know, at every level
/// that has its own list (show, scenery, fixtures, line-up, artists, songs, scenes).
#[test]
fn parts_from_a_newer_zcenery_survive_a_save_d239() {
    let mut json: Value = serde_json::from_str(&Show::example().to_json()).unwrap();
    json["made_with"] = "99.0.0".into();
    json["lasers"] = serde_json::json!({"zones": 3});
    json["scenery"][0]["glow"] = true.into();
    json["fixtures"][0]["dmx_check"] = "ok".into();
    json["festival"]["poster"] = "x.png".into();
    json["festival"]["zingers"][0]["rider"] = 2.into();
    json["festival"]["zingers"][0]["zongs"][0]["key"] = "Am".into();
    json["festival"]["zingers"][0]["zongs"][0]["zcenes"][0]["mood"] = "warm".into();
    let opened = Show::open(&json.to_string()).expect("opens");
    assert_eq!(opened.newer.as_deref(), Some("99.0.0"));
    // Saved here and opened again: every unknown part is still there.
    let saved: Value = serde_json::from_str(&opened.to_json()).unwrap();
    assert_eq!(saved["lasers"]["zones"], 3);
    assert_eq!(saved["scenery"][0]["glow"], true);
    assert_eq!(saved["fixtures"][0]["dmx_check"], "ok");
    assert_eq!(saved["festival"]["poster"], "x.png");
    let artist = &saved["festival"]["zingers"][0];
    assert_eq!(artist["rider"], 2);
    assert_eq!(artist["zongs"][0]["key"], "Am");
    assert_eq!(artist["zongs"][0]["zcenes"][0]["mood"], "warm");
    // This build's own version is written, so it doesn't call its own shows newer.
    assert_eq!(saved["made_with"], crate::APP_VERSION);
    assert_eq!(Show::open(&opened.to_json()).unwrap().newer, None);
}

/// Every top-level key this build writes is one it knows, so nothing of its own ends up
/// in `extra` (add new fields to KNOWN_KEYS).
#[test]
fn every_key_written_is_known() {
    let json: Value = serde_json::from_str(&Show::example().to_json()).unwrap();
    for key in json.as_object().unwrap().keys() {
        assert!(
            KNOWN_KEYS.contains(&key.as_str()),
            "add {key} to KNOWN_KEYS"
        );
    }
    assert!(
        Show::open(&Show::example().to_json())
            .unwrap()
            .extra
            .is_empty()
    );
    assert!(newer_than_me("99.0.0") && !newer_than_me("0.0.1"));
    assert!(!newer_than_me(crate::APP_VERSION));
}

#[test]
fn saves_and_opens_again() {
    let show = Show::example();
    let text = show.to_json();
    assert!(text.starts_with(r#"{"format":"zcenery-show","version":1,"#));
    assert_eq!(Show::open(&text), Ok(show));
}

#[test]
fn opens_the_programmer_saved_by_the_prototype() {
    let show = Show::example();
    let id = show.fixtures[0].id;
    let pb = format!(
        r#""playback":{{"page":0,"gm":0.5,"faders":[[{{"level":0.6,"cue":1}}]],
        "prog":{{"label":"Programmer","fade":0,"values":{{"{id}":{{"dim":40}}}}}},"sel":[{id},999],"clock":12}},
        "setup":{{"outputs":{{"artnet":true}}}},"scenery""#
    );
    let text = show.to_json().replacen("\"scenery\"", &pb, 1);
    let back = Show::open(&text).unwrap();
    let playback = back.playback.unwrap();
    assert!((playback.grand_master - 0.5).abs() < 1e-9);
    assert_eq!(playback.sel, vec![id]);
    assert_eq!(playback.prog.unwrap().values.len(), 1);
    assert!(back.setup.is_some());
}

/// A show made when the console still had timecode and music to light opens as it was,
/// and a scene that came on timecode waits for Go.
#[test]
fn a_show_with_timecode_and_music_still_opens() {
    let text = r#"{"format":"zcenery-show","version":1,"name":"Old","scenery":[],"fixtures":[],
        "music":[{"name":"Spots","ids":[1]},null,null],
        "setup":{"outputs":{"artnet":true},"tc_in":"Ltc"},
        "festival":{"name":"Night","zingers":[{"name":"Band","slot":"21:00","tc":true,"zongs":[
            {"name":"Opener","tc":75600.0,"live":true,"zcenes":[{"name":"Verse","trig":"tc","at":75630.0}]}]}]}}"#;
    let show = Show::open(text).unwrap();
    let song = &show.lineup.artists[0].songs[0];
    assert_eq!((song.name.as_str(), song.live), ("Opener", true));
    assert_eq!(song.scenes[0].trig, crate::Trigger::Go);
}

/// An older show's cue lists, looks and effect faders open as scenes (D119, D125).
#[test]
fn lamps_of_one_type_may_share_a_dimmer_channel() {
    let mut show = Show::example();
    let one = |show: &Show, fixture: &Fixture| show.footprint(fixture) == 1;
    let first = show
        .fixtures
        .iter()
        .find(|fixture| one(&show, fixture))
        .expect("a dimmer")
        .clone();
    let spot = show
        .fixtures
        .iter()
        .find(|fixture| !one(&show, fixture))
        .expect("a spot")
        .clone();
    assert!(
        show.clash(Some(spot.id), spot.universe, first.addr, 1)
            .is_some()
            || spot.universe != first.universe,
        "only 1-channel lamps share"
    );
    let mut copy = show.new_fixture(&first.kind, None, [0.0, 0.0]).unwrap();
    (copy.universe, copy.addr) = (first.universe, first.addr);
    let id = copy.id;
    show.fixtures.push(copy);
    let n = show.footprint(&first);
    assert!(
        show.clash(Some(id), first.universe, first.addr, n)
            .is_none(),
        "multipatch"
    );
    assert!(
        show.clash(Some(id), first.universe, first.addr + 1, n)
            .is_some(),
        "overlap is a clash"
    );
    assert!(
        show.clash(None, first.universe, first.addr, n).is_some(),
        "a new fixture still finds it"
    );
}

#[test]
fn trusses_are_named_where_they_hang() {
    let make_truss = |x: f64, z: f64, rot: f64| Piece {
        extra: Default::default(),
        id: format!("t{x}{z}{rot}"),
        kind: PieceKind::Truss,
        x,
        z,
        rot,
        width: 6.0,
        depth: 0.3,
        height: 6.0,
        legs: false,
        name: String::new(),
    };
    let mut show = Show::example();
    show.scenery = vec![
        make_truss(0.0, -2.0, 0.0),
        make_truss(0.0, 3.0, 0.0),
        make_truss(0.0, 0.0, 0.0),
        make_truss(0.0, 1.0, 0.0),
        make_truss(-4.0, 0.0, 90.0),
        make_truss(4.0, 0.0, 90.0),
        make_truss(-5.0, 0.0, 90.0),
    ];
    assert_eq!(
        show.truss_names(),
        [
            "Back truss",
            "Front truss",
            "Mid truss 2",
            "Mid truss 1",
            "Left side",
            "Right side",
            "Left side 2"
        ]
    );
}

#[test]
fn every_truss_is_a_group() {
    let mut show = Show::example();
    // One fixture on the floor, so the truss is not the same as All.
    let floor = show.new_fixture("par", None, [0.0, 4.0]).unwrap();
    show.fixtures.push(floor);
    let own = BASIC_GROUPS + show.groups.len();
    let groups = show.all_groups();
    // The groups bar sorts them: basics, own, trusses (D111).
    assert_eq!(show.group_category(0), 0);
    assert_eq!(show.group_category(BASIC_GROUPS - 1), 0);
    assert_eq!(show.group_category(own), 2);
    assert_eq!(groups[BASIC_GROUPS - 1].0, "Even");
    let truss = show
        .scenery
        .iter()
        .find(|piece| piece.kind == PieceKind::Truss)
        .unwrap()
        .id
        .clone();
    let on: Vec<u32> = show
        .fixtures
        .iter()
        .filter(|fixture| fixture.truss.as_deref() == Some(truss.as_str()))
        .map(|fixture| fixture.id)
        .collect();
    assert_eq!(groups[own].0, show.truss_names()[0]);
    assert!(groups[own].0.ends_with("truss") || groups[own].0.contains("side"));
    assert_eq!(groups[own].1.len(), on.len());
    // Per kind only where that is not already a group (here: Spots and Washes are).
    assert!(
        groups[own..]
            .iter()
            .all(|x| x.0.contains("truss") || x.0.contains("side")),
        "{:?}",
        &groups[own..]
    );
    // Your own groups keep their numbers: truss groups come after them.
    show.groups.push(Group {
        name: "Mine".into(),
        ids: vec![on[0]],
    });
    assert_eq!(show.all_groups()[own].0, "Mine");
}

#[test]
fn leaves_out_broken_parts() {
    let json = r#"{"format":"zcenery-show","version":1,"name":"x/y","scenery":[{"id":"p1","type":"rocket"}],
        "fixtures":[{"id":1,"name":"A","type":"spot","u":1,"addr":1,"truss":"p9"},
                    {"id":2,"name":"B","type":"spot","u":99,"addr":1,"truss":null,"x":1,"z":2}]}"#;
    let show = Show::open(json).unwrap();
    assert_eq!(show.name, "xy");
    assert!(show.scenery.is_empty());
    assert_eq!(show.fixtures.len(), 1);
    assert_eq!(show.fixtures[0].universe, MAX_UNIVERSES);
    assert_eq!(
        Show::open(r#"{"format":"zcenery-show","version":1}"#),
        Err(OpenError::Damaged)
    );
}

#[test]
fn date_text() {
    let now = iso_now();
    assert_eq!(now.len(), 20);
    assert!(now.starts_with("20"));
}

#[test]
fn effect_names_are_unique() {
    let lib = effect_library();
    let mut names: Vec<&str> = lib.iter().map(|(n, _)| *n).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), lib.len());
    assert!(lib.len() >= 30);
}

#[test]
fn a_fixture_is_in_one_part_of_a_cue() {
    let mut parts = vec![];
    let first = assign_part(&mut parts, &[101, 102, 103], "Spots");
    let second = assign_part(&mut parts, &[103, 201], "Mixed");
    assert_eq!((first, second), (0, 1));
    assert_eq!(parts[0].ids, vec![101, 102]);
    assert_eq!(parts[1].ids, vec![103, 201]);
    // The same fixtures again: the same part, nothing moves.
    assert_eq!(assign_part(&mut parts, &[201, 103], "x"), 1);
    // Taking all of a part's fixtures drops that part.
    assign_part(&mut parts, &[101, 102, 103, 201], "All");
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].name, "All");
}

#[test]
fn a_room_is_saved_and_an_old_show_gets_one_around_it() {
    let mut show = Show::example();
    show.room = Room {
        width: 24.5,
        depth: 12.0,
        height: 9.0,
    };
    let back = Show::open(&show.to_json()).expect("opens");
    assert_eq!(back.room, show.room);

    // A show from before rooms: the room holds its highest truss and widest piece.
    let mut old: Value = serde_json::from_str(&show.to_json()).unwrap();
    old.as_object_mut().unwrap().remove("room");
    let opened = Show::open(&old.to_string()).expect("opens");
    let (x_from, x_to, _, _) = opened.room.area();
    for piece in &opened.scenery {
        let [width, _] = piece.footprint();
        assert!(piece.height < opened.room.height);
        assert!(piece.x - width / 2.0 >= x_from - 1e-9 && piece.x + width / 2.0 <= x_to + 1e-9);
    }
    assert_eq!(
        Room {
            width: f64::NAN,
            depth: 1e9,
            height: 0.0
        }
        .fitted()
        .depth,
        Room::MAX[1]
    );
}
