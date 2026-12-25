use super::*;
use crate::{FogTimer, LineupFile, Special, SpecialKind};

#[test]
fn a_song_keeps_its_fog_timer_d227() {
    let smoke = FogTimer {
        on: 10.0,
        off: 20.0,
        level: 70.0,
    };
    assert!((smoke.level_at(5.0) - 70.0).abs() < 1e-9);
    assert!(smoke.level_at(15.0) < 1e-9);
    assert!((smoke.level_at(31.0) - 70.0).abs() < 1e-9);
    assert_eq!(
        FogTimer {
            on: 0.0,
            off: -3.0,
            level: 250.0
        }
        .fitted(),
        FogTimer {
            on: 1.0,
            off: 0.0,
            level: 100.0
        }
    );
    let song = Song {
        smoke: Some(smoke),
        ..Song::new("Fog")
    };
    let back: Song = serde_json::from_str(&serde_json::to_string(&song).unwrap()).unwrap();
    assert_eq!(back.smoke, Some(smoke));
    let plain: Song = serde_json::from_str(r#"{"name":"Old"}"#).unwrap();
    assert_eq!(plain.smoke, None);
}

/// D160: an old scene's one special plays on Go on every lamp; a list stays a list.
#[test]
fn an_old_special_becomes_a_list() {
    let scene: Scene =
        serde_json::from_str(r#"{"name":"A","special":{"kind":"strobe","beats":2}}"#).unwrap();
    assert_eq!(
        scene.specials,
        vec![Special {
            beats: 2,
            go: true,
            ..Special::new(SpecialKind::Strobe)
        }]
    );
    let j = serde_json::to_string(&scene).unwrap();
    assert!(
        j.contains(r#""specials":[{"kind":"strobe","beats":2,"go":true}]"#),
        "{j}"
    );
    let back: Scene = serde_json::from_str(&j).unwrap();
    assert_eq!(back, scene);
    let none: Scene = serde_json::from_str(r#"{"name":"B"}"#).unwrap();
    assert!(none.specials.is_empty());
    assert!(!serde_json::to_string(&none).unwrap().contains("special"));
}

#[test]
fn find_names_in_running_order() {
    let mut lineup = Lineup::default();
    lineup.ensure_start("Venue");
    lineup.artists[0].name = "Band Red".into();
    lineup.artists[0].songs[0].name = "Intro".into();
    lineup.artists[0].songs[0].scenes.push(Scene {
        name: "Red wash".into(),
        ..Scene::default()
    });
    assert_eq!(
        lineup.find(" red "),
        [(0, None, None), (0, Some(0), Some(0))]
    );
    assert_eq!(lineup.find("INTRO"), [(0, Some(0), None)]);
    assert!(lineup.find("").is_empty());
}

#[test]
fn a_line_up_starts_with_one_artist_and_one_song() {
    let mut lineup = Lineup::default();
    lineup.ensure_start("Venue");
    assert_eq!(lineup.name, "Venue");
    assert_eq!(lineup.artists.len(), 1);
    assert_eq!(
        (
            lineup.artists[0].slot.as_str(),
            lineup.artists[0].songs.len()
        ),
        ("00:00", 1)
    );
    lineup.ensure_start("Other");
    assert_eq!((lineup.name.as_str(), lineup.artists.len()), ("Venue", 1));
    let artist_index = lineup.add_artist(parse_clock("21:15").unwrap());
    assert_eq!(
        (
            lineup.artists[artist_index].name.as_str(),
            lineup.artists[artist_index].slot.as_str()
        ),
        ("Artist 2", "21:15")
    );
    assert_eq!(lineup.add_song(artist_index), Some(1));
    assert_eq!(lineup.artists[artist_index].songs[1].name, "Song 2");
    assert_eq!(lineup.add_song(9), None);
}

#[test]
fn reads_the_prototype_files() {
    // A .zinger as the prototype saves it: no fixture ids, an effect without fixtures,
    // a song with an own mini .zong, an old song pointing at a library transition.
    let json = r#"{"format":"zcenery-zinger","version":1,"zinger":{"name":"The Openers","slot":"19:30","auto":false,"trans":1,
      "fixtures":[{"type":"par","name":"Floor par 1","group":"Openers floor"}],"groups":[{"name":"Openers floor","merge":null}],
      "zongs":[{"name":"Intro","bpm":100,"len":95,"live":false,"out":{"name":"Cut","mini":true,"zcenes":[{"name":"Black","trig":"go","at":0,"fade":1,"hold":2,"g":{"All":{"dim":0}},"f":{},"fx":[]}]},
        "zcenes":[{"name":"Warm","trig":"go","at":0,"fade":2,"g":{"All":{"dim":70,"hue":30}},"f":{"101":{"dim":10}},
          "fx":[{"grp":"Spots","ids":[],"fx":{"attr":"dim","shape":"Sine","rate":1,"size":50,"spread":90}}]},
          {"name":"Drop","trig":"bar","at":25,"fade":1,"g":{},"f":{},"fx":[]}]}]},
      "trans":[{"id":1,"name":"Blackout","steps":[{"name":"x","fade":1,"hold":1,"g":{},"f":{},"fx":[]}]}]}"#;
    let Some(LineupFile::Artist(z, lib)) = LineupFile::open(json) else {
        panic!("no zinger")
    };
    assert_eq!(z.fixtures[0].id, None);
    assert_eq!(z.songs[0].scenes[0].fx[0].grp.as_deref(), Some("Spots"));
    assert_eq!(z.songs[0].scenes[0].fixture_values[&101].dim, Some(10.0));
    assert_eq!(z.songs[0].scenes[1].trig, Trigger::Bar);
    assert_eq!(z.songs[0].out.as_ref().map(Interlude::len), Some(3.0));
    assert_eq!(lib[0].scenes.len(), 1, "old steps read as scenes");
    assert!((z.start() - 19.5 * 3600.0).abs() < 1e-9);
    // And back: the same file again.
    let again = LineupFile::open(&LineupFile::Artist(z.clone(), lib).to_json());
    assert!(matches!(again, Some(LineupFile::Artist(z2, _)) if z2 == z));
    let interlude = LineupFile::Interlude(z.songs[0].out.clone().unwrap_or_default());
    assert!(matches!(
        LineupFile::open(&interlude.to_json()),
        Some(LineupFile::Interlude(_))
    ));
    assert_eq!(clock_text(21.0 * 3600.0 + 5.0 * 60.0), "21:05");
    assert!(LineupFile::open(r#"{"format":"zcenery-show","version":1}"#).is_none());
}

#[test]
fn a_scene_effect_is_written_without_its_fixtures_and_read_back_the_same() {
    // The website's composed show (apps/web/tests/data/composed.zhow) and the example shows
    // keep a scene's effect without "ids" and "grp": the scene effect around it says them.
    let effect = crate::SceneEffect {
        grp: Some("Spots".into()),
        ids: vec![],
        fx: crate::Effect {
            ids: vec![101, 102],
            grp: "Spots".into(),
            ..crate::Effect::shaped(crate::Attribute::Tilt, crate::Shape::Sine, 4.0, 30.0)
        },
    };
    let json = serde_json::to_value(&effect).unwrap();
    assert!(
        json["fx"].get("ids").is_none() && json["fx"].get("grp").is_none(),
        "{json}"
    );
    let back: crate::SceneEffect = serde_json::from_value(json).unwrap();
    assert_eq!(back.grp.as_deref(), Some("Spots"));
    assert!(back.fx.ids.is_empty());
}
