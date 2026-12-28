//! Tests: the line-up, the wing and the keys.

use super::*;

#[test]
fn the_line_up_plays_artists_songs_and_interlude_songs() {
    use lc_model::lineup::LineupFile as File;
    use lc_model::{Artist, ArtistFixture, ArtistGroup, Interlude, Song, Trigger};
    let mut engine = bare();
    let all = engine.order();
    // A line-up starts as the venue with one artist and one song (D109).
    let lineup = &engine.show.lineup;
    assert_eq!(
        (lineup.artists.len(), lineup.artists[0].songs.len()),
        (1, 1)
    );
    assert_eq!(lineup.artists[0].name, "Artist 1");
    // The artist brings four floor pars in their own group; the technician places them and
    // merges the group with the venue's Front pars.
    let mut z = Artist::new("The Openers");
    z.slot = "19:30".into();
    z.fixtures = (1..=4)
        .map(|index| ArtistFixture {
            kind: "par".into(),
            name: format!("Floor par {index}"),
            group: "Openers floor".into(),
            id: None,
            def: None,
        })
        .collect();
    z.groups = vec![ArtistGroup {
        name: "Openers floor".into(),
        merge: None,
    }];
    z.songs = vec![Song::new("Intro"), Song::new("First hit")];
    engine.show.lineup.artists = vec![z];
    let own = engine.place_own(0, 0).expect("placed");
    assert!(engine.show.fixture(own).is_some());
    assert_eq!(
        engine.group_fixture_ids("Openers floor", engine.show.lineup.artists.first()),
        vec![own]
    );
    engine.show.lineup.artists[0].groups[0].merge = Some("Front pars".into());
    let fp = engine.group_fixture_ids("Front pars", engine.show.lineup.artists.first());
    assert!(
        fp.contains(&own) && fp.len() > 1,
        "merged: venue pars and the artist's"
    );
    // Store: everything at the same level is stored as the group All.
    engine.key(Key::Clear);
    engine.set_attr(&engine.order(), Attribute::Dim, 50.0);
    let stores = engine.stores;
    assert_eq!(engine.scene_store(0, 0), Some(0));
    // D175: every Store becomes a commit in the show's history, named after the scene.
    assert_eq!(engine.stores, stores + 1);
    assert!(
        engine.last_store.starts_with("Scene 1 in "),
        "{}",
        engine.last_store
    );
    let scene = engine.scene(0, 0, 0).cloned().expect("scene");
    assert_eq!(scene.group_values.keys().collect::<Vec<_>>(), ["All"]);
    assert!(scene.fixture_values.is_empty());
    // A second scene on time: only the spots go red.
    let spots = engine.group_fixture_ids("Spots", None);
    engine.key(Key::Clear);
    engine.set_attr(&spots, Attribute::Hue, 0.0);
    engine.scene_store(0, 0);
    engine.show.lineup.artists[0].songs[0].scenes[1].trig = Trigger::Time;
    engine.show.lineup.artists[0].songs[0].scenes[1].at = 10.0;
    engine.show.lineup.artists[0].songs[0].scenes[1].fade = 0.0;
    engine.key(Key::Clear);
    // Play: scene 1 fades in, scene 2 comes on time and is the full picture (D113).
    engine.song_start(0, 0);
    engine.tick(5.0);
    assert!(
        (dim(&engine, all[0]) - 50.0).abs() < 1.0,
        "scene 1 by group All"
    );
    engine.tick(11.0);
    assert_eq!(
        engine.lineup.play.as_ref().and_then(|part| part.scene),
        Some(1)
    );
    assert!(engine.output.fixtures[&spots[0]].hue.abs() < 1.0);
    assert!(
        dim(&engine, spots[0]) < 1.0 && dim(&engine, all[0]) < 1.0,
        "what scene 2 doesn't light is dark, whatever played before"
    );
    // Next song: the song's own mini .zong plays first, then song 2.
    engine.interlude_own(0, 0);
    engine.show.lineup.artists[0].songs[0].out = Some(Interlude {
        name: "Cut".into(),
        is_interlude: true,
        scenes: vec![lc_model::Scene {
            name: "Black".into(),
            fade: 0.0,
            hold: 2.0,
            group_values: [(
                "All".to_owned(),
                lc_model::PartialLook {
                    dim: Some(0.0),
                    ..Default::default()
                },
            )]
            .into(),
            ..Default::default()
        }],
        ..Interlude::default()
    });
    let plan = engine.plan();
    assert!(
        (plan[0].songs[0].2 - 2.0).abs() < 1e-9,
        "the mini .zong is in the chart"
    );
    engine.next_song(0, 0);
    engine.tick(12.0);
    assert!(matches!(
        engine.lineup.play.as_ref().map(|part| &part.phase),
        Some(crate::Phase::Interlude { .. })
    ));
    engine.tick(15.0);
    assert_eq!(
        engine
            .lineup
            .play
            .as_ref()
            .map(|part| (part.artist, part.song)),
        Some((0, 1))
    );
    // Files: the .zinger leaves placement out; Update from file keeps it and the merge.
    let Some(File::Artist(mut artist, lib)) = engine.artist_out(0) else {
        panic!("no zinger")
    };
    assert!(artist.fixtures.iter().all(|x| x.id.is_none()));
    artist.groups[0].merge = None;
    artist.songs.push(Song::new("New song"));
    let text = File::Artist(artist, lib).to_json();
    let block = File::open(&text).expect("reads");
    engine.block_in(block, true, 0, 0, false);
    let z = &engine.show.lineup.artists[0];
    assert_eq!((z.songs.len(), z.fixtures[0].id), (3, Some(own)));
    assert_eq!(z.groups[0].merge.as_deref(), Some("Front pars"));
    // And it is all in the show file.
    let reopened_show = Show::open(&engine.show.to_json()).expect("opens");
    assert_eq!(reopened_show.lineup.artists[0].songs[0].scenes.len(), 2);
    assert_eq!(reopened_show.lineup.artists[0].fixtures[0].id, Some(own));
}

#[test]
fn a_scene_is_edited_from_the_line_up_and_plays_as_built() {
    let mut engine = bare();
    let spots = engine.group_fixture_ids("Spots", None);
    let washes = engine.group_fixture_ids("Washes", None);
    // Scene 1: the washes at full, made with Edit (a new scene).
    engine.scene_edit(0, 0, None);
    assert!(engine.lineup.editing.is_some() && engine.programmer.values.is_empty());
    engine.set_attr(&washes, Attribute::Dim, 100.0);
    assert_eq!(engine.scene_done(true), Some(0));
    assert!(engine.lineup.editing.is_none() && engine.programmer.values.is_empty());
    // Scene 2: the spots, then edited again to add the washes at half.
    engine.scene_edit(0, 0, None);
    engine.set_attr(&spots, Attribute::Dim, 80.0);
    assert_eq!(engine.scene_done(true), Some(1));
    engine.scene_edit(0, 0, Some(1));
    assert!(
        (engine.programmer.values[&spots[0]].dim.unwrap_or(0.0) - 80.0).abs() < 1e-9,
        "loaded"
    );
    engine.set_attr(&washes, Attribute::Dim, 50.0);
    engine.scene_done(true);
    // Cancel changes nothing.
    engine.scene_edit(0, 0, Some(0));
    engine.set_attr(&spots, Attribute::Dim, 100.0);
    assert_eq!(engine.scene_done(false), None);
    // Play scene 1, then 2: the stage looks exactly as each was built.
    engine.show.lineup.artists[0].songs[0].scenes[0].fade = 0.0;
    engine.show.lineup.artists[0].songs[0].scenes[1].fade = 0.0;
    engine.song_start(0, 0);
    engine.tick(1.0);
    assert!(dim(&engine, washes[0]) > 99.0 && dim(&engine, spots[0]) < 1.0);
    engine.song_go(0, 0);
    engine.tick(2.0);
    assert!(
        (dim(&engine, washes[0]) - 50.0).abs() < 1.0 && (dim(&engine, spots[0]) - 80.0).abs() < 1.0
    );
    // Editing lets go of the line-up, so only the scene shows.
    engine.scene_edit(0, 0, Some(0));
    engine.tick(3.0);
    assert!(engine.lineup.play.is_none() && dim(&engine, spots[0]) < 1.0);
    engine.scene_done(false);
}

/// A scene picked in Studio shows on the 3D stage; the real lights keep what they had.
#[test]
fn a_previewed_scene_is_on_the_screens_only() {
    let mut engine = Engine::new(crate::generic_example());
    let spots = engine.group_fixture_ids("Spots", None);
    engine.scene_edit(0, 0, None);
    engine.set_attr(&spots, Attribute::Dim, 70.0);
    let index = engine.scene_done(true).expect("the scene is stored");
    engine.tick(1.0);
    let real_before = engine.on_stage()[&spots[0]];
    engine.lineup.preview = Some((0, 0, index));
    engine.tick(2.0);
    assert!((engine.output.fixtures[&spots[0]].dim - 70.0).abs() < 1e-9);
    assert_eq!(engine.on_stage()[&spots[0]], real_before);
    engine.scene_edit(0, 0, None);
    engine.tick(3.0);
    assert!(
        engine.output.fixtures[&spots[0]].dim < 1.0,
        "a new scene starts dark, not from the preview"
    );
}

/// A colour in the scene editor lights the fixture too, unless its brightness is set.
#[test]
fn a_coloured_light_goes_on_unless_it_was_set_dark() {
    let mut engine = bare();
    let spots = engine.group_fixture_ids("Spots", None);
    engine.scene_edit(0, 0, None);
    engine.set_attr(&spots[..1], Attribute::Dim, 0.0);
    engine.set_attr(&spots, Attribute::Hue, 225.0);
    engine.light_coloured(&spots);
    let dim_of = |id: u32| engine.programmer.values[&id].dim;
    assert_eq!(dim_of(spots[0]), Some(0.0));
    assert_eq!(dim_of(spots[1]), Some(100.0));
}

/// The wing plays the current song's scenes (D119): Go fires one, Flash and the fader add
/// one on top, the master strip moves between songs.
#[test]
fn the_wing_plays_the_scenes_of_the_song() {
    let mut engine = bare();
    let spots = engine.group_fixture_ids("Spots", None);
    let washes = engine.group_fixture_ids("Washes", None);
    for ids in [&washes, &spots] {
        engine.scene_edit(0, 0, None);
        engine.set_attr(ids, Attribute::Dim, 100.0);
        engine.scene_done(true);
    }
    for scene in &mut engine.show.lineup.artists[0].songs[0].scenes {
        scene.fade = 0.0;
    }
    assert!(engine.wing_scenes().is_empty(), "nothing picked yet");
    engine.cue_song(0, 0);
    assert_eq!(engine.wing_scenes().len(), 2);
    // Go on scene 2 plays the song from there: only the spots.
    engine.scene_go(1);
    engine.tick(1.0);
    assert!(dim(&engine, spots[0]) > 99.0 && dim(&engine, washes[0]) < 1.0);
    // Flash scene 1: the washes on top while held.
    engine.scene_flash(0, true);
    engine.tick(1.1);
    assert!(dim(&engine, washes[0]) > 99.0 && dim(&engine, spots[0]) > 99.0);
    engine.scene_flash(0, false);
    engine.tick(1.2);
    assert!(dim(&engine, washes[0]) < 1.0);
    // Its fader at half: the washes at half.
    engine.scene_fader(0, 0.5);
    engine.tick(1.3);
    assert!((dim(&engine, washes[0]) - 50.0).abs() < 1.0);
    // Next song on the master strip: a new song, every scene fader back at 0.
    engine.show.lineup.add_song(0);
    engine.wing_next();
    assert_eq!(engine.wing_song(), Some((0, 1)));
    assert!(engine.scene_level(0) <= 0.0);
    engine.wing_prev();
    assert_eq!(engine.wing_song(), Some((0, 0)));
}

/// A scene copies into another artist's song (D121), as it was.
#[test]
fn a_scene_copies_into_another_song() {
    let mut engine = Engine::new(crate::generic_example());
    let washes = engine.group_fixture_ids("Washes", None);
    engine.scene_edit(0, 0, None);
    engine.set_attr(&washes, Attribute::Dim, 70.0);
    engine.scene_done(true);
    let artist_index = engine.show.lineup.add_artist(3600.0);
    assert_eq!(
        engine.scene_paste(artist_index, 0),
        None,
        "nothing copied yet"
    );
    engine.scene_copy(0, 0, 0);
    assert_eq!(engine.scene_paste(artist_index, 0), Some(0));
    assert_eq!(engine.scene(artist_index, 0, 0), engine.scene(0, 0, 0));
}

/// Store, Update and Delete work on the current song's scenes (D119), not on cue lists.
#[test]
fn the_keys_store_scenes() {
    let mut engine = Engine::new(crate::generic_example());
    let washes = engine.group_fixture_ids("Washes", None);
    engine.cue_song(0, 0);
    let n = engine.wing_scenes().len();
    // Store, Enter: a new scene from the programmer.
    engine.set_attr(&washes, Attribute::Dim, 40.0);
    engine.key(Key::Store);
    engine.key(Key::Enter);
    assert_eq!(engine.wing_scenes().len(), n + 1);
    assert!(
        engine.programmer.values.is_empty(),
        "stored, so the programmer is empty"
    );
    // Store 1, Enter: into scene 1.
    engine.set_attr(&washes, Attribute::Dim, 90.0);
    engine.key(Key::Store);
    engine.key(Key::Digit(1));
    engine.key(Key::Enter);
    assert_eq!(engine.wing_scenes().len(), n + 1);
    // Delete 1, Enter: scene 1 goes.
    engine.key(Key::Delete);
    engine.key(Key::Digit(1));
    engine.key(Key::Enter);
    assert_eq!(engine.wing_scenes().len(), n);
}

/// A stored scene says in words which lights it uses and what they do.
#[test]
fn a_stored_scene_says_what_its_lights_do() {
    let mut engine = Engine::new(crate::generic_example());
    let spots = engine.group_fixture_ids("Spots", None);
    engine.scene_edit(0, 0, None);
    engine.apply_block(Block::Colour(0), &spots);
    engine.light_coloured(&spots);
    let scene_index = engine.scene_done(true).expect("the scene is stored");
    let scene = engine.scene(0, 0, scene_index).expect("a scene").clone();
    let parts = engine.scene_part_views(&scene, engine.show.lineup.artists.first());
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].ids, spots);
    assert_eq!(parts[0].what, "brightness · colour");
}

/// A scene tells what is in it (D123): its colour, that it moves, and the fixtures it lights.
#[test]
fn a_scene_tells_what_is_in_it() {
    let mut engine = Engine::new(crate::generic_example());
    let spots = engine.group_fixture_ids("Spots", None);
    engine.scene_edit(0, 0, None);
    engine.set_attr(&spots, Attribute::Dim, 100.0);
    engine.set_attr(&spots, Attribute::Hue, 240.0);
    engine.set_attr(&spots, Attribute::Sat, 100.0);
    engine.set_attr(&spots, Attribute::Pan, 30.0);
    engine.scene_done(true);
    engine.cue_song(0, 0);
    let index = engine.wing_scenes().len() - 1;
    let sum = engine.wing_scene_summary(index).expect("a scene");
    assert_eq!(sum.colours, vec![(240.0, 100.0)]);
    assert!(sum.moves && !sum.zoom && sum.fx == 0);
    // The rig map: every fixture, the spots lit in blue, the rest dark.
    assert_eq!(sum.rig.len(), engine.show.fixtures.len());
    let lit: Vec<_> = sum.rig.iter().filter_map(|dims| dims.lit).collect();
    assert_eq!(lit.len(), spots.len());
    assert!(lit.iter().all(|scene| *scene == (240.0, 100.0)));
    // A white scene (no hue, no saturation) still shows its colour.
    engine.scene_edit(0, 0, None);
    engine.set_attr(&spots, Attribute::Dim, 100.0);
    engine.set_attr(&spots, Attribute::Sat, 0.0);
    engine.scene_done(true);
    let second_sum = engine
        .wing_scene_summary(index + 1)
        .expect("a second scene");
    assert_eq!(second_sum.colours, vec![(0.0, 0.0)]);
    assert!(!second_sum.moves);
}

#[test]
fn line_up_changes_can_be_undone() {
    let mut engine = Engine::new(crate::generic_example());
    let before = engine.show.lineup.clone();
    let name = before.artists[0].name.clone();
    engine.show.lineup.artists[0].name.push('X');
    engine.undo_push_lineup(before.clone());
    // Typing on: the same step.
    let typed = engine.show.lineup.clone();
    engine.show.lineup.artists[0].name.push('Y');
    engine.undo_push_lineup(typed);
    // A second later: a step of its own.
    engine.now += 2.0;
    let renamed = engine.show.lineup.clone();
    engine.show.lineup.artists.remove(0);
    engine.undo_push_lineup(renamed);
    engine.undo();
    assert_eq!(engine.show.lineup.artists[0].name, format!("{name}XY"));
    engine.undo();
    assert_eq!(engine.show.lineup, before);
}

/// The undo history (D194) names each step and goes back to any of them.
#[test]
fn the_undo_history_names_steps_and_goes_back_to_one() {
    let mut engine = Engine::new(crate::generic_example());
    let start = engine.show.lineup.clone();
    let renamed = engine.show.lineup.clone();
    engine.show.lineup.artists[0].name.push('X');
    engine.undo_push_lineup(renamed);
    engine.now += 2.0;
    let before_remove = engine.show.lineup.clone();
    engine.show.lineup.artists.remove(1);
    engine.undo_push_lineup(before_remove);
    let steps = engine.undo_steps();
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0].what, "Line-up: artist removed");
    assert_eq!(steps[1].what, "Line-up edited");
    assert!(steps[0].at > steps[1].at);
    engine.undo_to(1);
    assert_eq!(engine.show.lineup, start, "both steps taken back");
    assert!(engine.undo_steps().is_empty());
}
