//! What changed between two versions of a show (Zyad picked it, 20 Dec): Studio shows it
//! before writing a USB stick, so nobody puts an unexpected show on the console. Fixtures,
//! the stage, the room, groups and the line-up down to each scene, in plain lines.

use crate::{tr, trf};
use lc_model::{Fixture, Lineup, Show};

/// One line of what changed, and the part of the show it is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub area: Area,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Area {
    Fixtures,
    Stage,
    Lineup,
}

impl Area {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Fixtures => tr("Fixtures"),
            Self::Stage => tr("Stage"),
            Self::Lineup => tr("Line-up"),
        }
    }
}

/// Two numbers that differ by more than rounding (half a centimetre, half a degree).
fn differ(before: f64, after: f64) -> bool {
    (before - after).abs() > 0.005
}

/// Every change from `before` to `after`, fixtures first, then the stage, then the line-up.
#[must_use]
pub fn changes(before: &Show, after: &Show) -> Vec<Change> {
    let mut out = Vec::new();
    let mut add = |area: Area, text: String| out.push(Change { area, text });
    fixture_changes(before, after, &mut |text| add(Area::Fixtures, text));
    group_changes(before, after, &mut |text| add(Area::Fixtures, text));
    stage_changes(before, after, &mut |text| add(Area::Stage, text));
    lineup_changes(&before.lineup, &after.lineup, &mut add);
    out
}

/// Fixtures, by id: added, changed, then removed.
fn fixture_changes(before: &Show, after: &Show, add: &mut impl FnMut(String)) {
    for fixture in &after.fixtures {
        match before.fixtures.iter().find(|old| old.id == fixture.id) {
            None => add(trf("Added {}", &[&fixture.name])),
            Some(old) => changes_to_one_fixture(old, fixture, add),
        }
    }
    for old in &before.fixtures {
        if !after.fixtures.iter().any(|fixture| fixture.id == old.id) {
            add(trf("Removed {}", &[&old.name]));
        }
    }
}

/// What changed about one fixture: its type, patch, place, turn and name.
fn changes_to_one_fixture(old: &Fixture, fixture: &Fixture, add: &mut impl FnMut(String)) {
    if old.kind != fixture.kind {
        add(trf("{}: now a {}", &[&fixture.name, &fixture.kind]));
    }
    if (old.universe, old.addr) != (fixture.universe, fixture.addr) {
        add(trf(
            "{}: patch {}.{} → {}.{}",
            &[
                &fixture.name,
                &old.universe,
                &old.addr,
                &fixture.universe,
                &fixture.addr,
            ],
        ));
    }
    if moved(old, fixture) {
        add(trf("{}: moved", &[&fixture.name]));
    }
    if differ(old.rot, fixture.rot) {
        add(trf(
            "{}: turned to {}°",
            &[&fixture.name, &format!("{:.0}", fixture.rot)],
        ));
    }
    if old.name != fixture.name {
        add(trf("{} is now called {}", &[&old.name, &fixture.name]));
    }
}

/// Another truss, side or height, another spot on its truss, or another place on the floor.
fn moved(old: &Fixture, fixture: &Fixture) -> bool {
    let on_the_floor = fixture.truss.is_none();
    old.truss != fixture.truss
        || old.side != fixture.side
        || differ(old.along_truss, fixture.along_truss)
        || differ(old.y, fixture.y)
        || (on_the_floor && (differ(old.x, fixture.x) || differ(old.z, fixture.z)))
}

/// Your own groups, by name: new, changed, then removed.
fn group_changes(before: &Show, after: &Show, add: &mut impl FnMut(String)) {
    for group in &after.groups {
        match before.groups.iter().find(|old| old.name == group.name) {
            None => add(trf("New group {}", &[&group.name])),
            Some(old) if old.ids != group.ids => add(trf("Group {} changed", &[&group.name])),
            Some(_) => {}
        }
    }
    for old in &before.groups {
        if !after.groups.iter().any(|group| group.name == old.name) {
            add(trf("Group {} removed", &[&old.name]));
        }
    }
}

/// The stage: pieces by id, the room, and the outputs.
fn stage_changes(before: &Show, after: &Show, add: &mut impl FnMut(String)) {
    for piece in &after.scenery {
        match before.scenery.iter().find(|old| old.id == piece.id) {
            None => add(trf("Added a {}", &[&tr(piece.kind.name())])),
            Some(old) if old != piece => {
                add(trf("{} moved or resized", &[&tr(piece.kind.name())]));
            }
            Some(_) => {}
        }
    }
    for old in &before.scenery {
        if !after.scenery.iter().any(|piece| piece.id == old.id) {
            add(trf("Removed a {}", &[&tr(old.kind.name())]));
        }
    }
    if before.room != after.room {
        add(trf(
            "Room is now {}×{}×{} m",
            &[&after.room.width, &after.room.depth, &after.room.height],
        ));
    }
    if before.setup != after.setup {
        add(tr("DMX outputs changed").into());
    }
}

/// The line-up: artists by name, their songs by name, each song's scenes by name.
fn lineup_changes(before: &Lineup, after: &Lineup, add: &mut impl FnMut(Area, String)) {
    for artist in &after.artists {
        let Some(old) = before.artists.iter().find(|old| old.name == artist.name) else {
            add(
                Area::Lineup,
                trf(
                    "Added {} with {} songs",
                    &[&artist.name, &artist.songs.len()],
                ),
            );
            continue;
        };
        if old.slot != artist.slot {
            add(
                Area::Lineup,
                trf("{} now starts at {}", &[&artist.name, &artist.slot]),
            );
        }
        for song in &artist.songs {
            let Some(old_song) = old.songs.iter().find(|one| one.name == song.name) else {
                add(
                    Area::Lineup,
                    trf("{} › added {}", &[&artist.name, &song.name]),
                );
                continue;
            };
            let at = format!("{} › {}", artist.name, song.name);
            if differ(old_song.bpm, song.bpm) || differ(old_song.len, song.len) {
                add(Area::Lineup, trf("{}: tempo or length", &[&at]));
            }
            for scene in &song.scenes {
                match old_song.scenes.iter().find(|one| one.name == scene.name) {
                    None => add(Area::Lineup, trf("{} › new scene {}", &[&at, &scene.name])),
                    Some(old_scene) if old_scene != scene => {
                        add(
                            Area::Lineup,
                            trf("{} › scene {} changed", &[&at, &scene.name]),
                        );
                    }
                    Some(_) => {}
                }
            }
            for old_scene in &old_song.scenes {
                if !song.scenes.iter().any(|one| one.name == old_scene.name) {
                    add(
                        Area::Lineup,
                        trf("{} › scene {} removed", &[&at, &old_scene.name]),
                    );
                }
            }
        }
        for old_song in &old.songs {
            if !artist.songs.iter().any(|one| one.name == old_song.name) {
                add(
                    Area::Lineup,
                    trf("{} › removed {}", &[&artist.name, &old_song.name]),
                );
            }
        }
    }
    for old in &before.artists {
        if !after.artists.iter().any(|artist| artist.name == old.name) {
            add(Area::Lineup, trf("Removed {}", &[&old.name]));
        }
    }
}

#[cfg(test)]
#[path = "../../tests/studio/diff.rs"]
mod tests;
