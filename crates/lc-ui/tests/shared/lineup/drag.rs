use super::{moved_moment, moved_start};
use lc_model::{Artist, Scene, Song, Trigger};

fn song_with(trigger: Trigger, at: f64) -> Song {
    Song {
        bpm: 120.0,
        len: 180.0,
        scenes: vec![Scene {
            trig: trigger,
            at,
            ..Scene::default()
        }],
        ..Song::new("Song")
    }
}

#[test]
fn an_artist_lands_on_five_minutes() {
    let artist = Artist {
        slot: "21:00".into(),
        ..Artist::new("Artist")
    };
    assert_eq!(moved_start(&artist, 440.0), "21:05");
}

#[test]
fn a_scene_lands_on_a_second_or_a_bar_inside_the_song() {
    let on_time = song_with(Trigger::Time, 10.0);
    assert_eq!(moved_moment(&on_time, 0, 5.4), Some(15.0));
    assert_eq!(moved_moment(&on_time, 0, 999.0), Some(180.0));
    // A bar takes 2 seconds at 120 BPM.
    let on_bar = song_with(Trigger::Bar, 1.0);
    assert_eq!(moved_moment(&on_bar, 0, 4.1), Some(3.0));
    assert_eq!(moved_moment(&on_bar, 0, -50.0), Some(1.0));
    assert_eq!(moved_moment(&on_bar, 7, 0.0), None);
}
