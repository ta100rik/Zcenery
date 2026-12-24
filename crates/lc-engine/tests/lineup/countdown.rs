use super::*;
use lc_model::Show;

#[test]
fn the_clock_counts_down_the_song_and_the_set() {
    let mut engine = Engine::new(Show::example());
    assert_eq!(
        engine.countdown().next,
        Some((0, 0)),
        "nothing plays: the first song"
    );
    let lens: Vec<f64> = engine.show.lineup.artists[0]
        .songs
        .iter()
        .map(|z| z.len)
        .collect();
    engine.song_start(0, 0);
    engine.tick(10.0);
    let now = engine.countdown();
    let sec = engine.lineup.play.as_ref().map_or(0.0, |p| p.sec);
    let left = now.song_left.unwrap_or_default();
    assert!((left - (lens[0] - sec)).abs() < 1e-6);
    let set: f64 = lens.iter().skip(1).sum();
    assert!((now.set_left.unwrap_or_default() - left - set).abs() < 1e-6);
    assert_eq!(now.next, Some((0, 1)));
    assert_eq!(minutes(61.2), "1:02");
    assert_eq!(minutes(3725.0), "1:02:05");
}
