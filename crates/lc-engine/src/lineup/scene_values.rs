//! What a scene means for one artist: the fixtures behind a group name, the values and
//! effects a scene sets, and the programmer written down as a scene.

use crate::{Engine, Values};
use lc_model::{Artist, Effect, Scene, SceneEffect};

impl Engine {
    /// The fixtures a group name means for an artist: the venue's group, plus the artist's
    /// groups of that name or merged into it (with the venue group they merge with, and
    /// their own placed fixtures).
    #[must_use]
    pub fn group_fixture_ids(&self, name: &str, artist: Option<&Artist>) -> Vec<u32> {
        let all = self.show.all_groups();
        let venue = |group_name: &str| {
            all.iter()
                .find(|group| group.0 == group_name)
                .map(|group| group.1.clone())
        };
        let mut ids = venue(name).unwrap_or_default();
        for group in artist
            .map(|artist| artist.groups.as_slice())
            .unwrap_or_default()
        {
            if group.name != name && group.merge.as_deref() != Some(name) {
                continue;
            }
            ids.extend(group.merge.as_deref().and_then(venue).unwrap_or_default());
            let own = artist
                .map(|artist| artist.fixtures.as_slice())
                .unwrap_or_default();
            ids.extend(
                own.iter()
                    .filter(|own_fixture| own_fixture.group == group.name)
                    .filter_map(|own_fixture| own_fixture.id)
                    .filter(|id| self.show.fixture(*id).is_some()),
            );
        }
        let mut seen = vec![];
        ids.retain(|id| {
            let new = !seen.contains(id);
            seen.push(*id);
            new
        });
        ids
    }

    /// Group names an artist's scenes can use: the venue's and the artist's own.
    #[must_use]
    pub fn artist_group_names(&self, artist: Option<&Artist>) -> Vec<String> {
        let mut names: Vec<String> = self
            .show
            .all_groups()
            .into_iter()
            .map(|group| group.0)
            .collect();
        for group in artist
            .map(|artist| artist.groups.as_slice())
            .unwrap_or_default()
        {
            if !names.contains(&group.name) {
                names.push(group.name.clone());
            }
        }
        names
    }

    /// What a scene sets, per fixture, for this artist.
    #[must_use]
    pub fn scene_values(&self, scene: &Scene, artist: Option<&Artist>) -> Values {
        let mut values = Values::new();
        for (group_name, look) in &scene.group_values {
            for id in self.group_fixture_ids(group_name, artist) {
                values.entry(id).or_default().merge(look);
            }
        }
        for (id, look) in &scene.fixture_values {
            if self.show.fixture(*id).is_some() {
                values.entry(*id).or_default().merge(look);
            }
        }
        values
    }

    /// A scene's effects with their fixtures for this artist.
    #[must_use]
    pub fn scene_effects(&self, scene: &Scene, artist: Option<&Artist>) -> Vec<Effect> {
        scene
            .fx
            .iter()
            .map(|scene_effects| {
                let ids = scene_effects.grp.as_deref().map_or_else(
                    || {
                        scene_effects
                            .ids
                            .iter()
                            .copied()
                            .filter(|id| self.show.fixture(*id).is_some())
                            .collect()
                    },
                    |group| self.group_fixture_ids(group, artist),
                );
                Effect {
                    ids,
                    ..scene_effects.fx.clone()
                }
            })
            .filter(|effect| !effect.ids.is_empty())
            .collect()
    }

    /// The programmer (and running effects) as a scene: per group where a whole group has
    /// the same values (biggest groups first), else per fixture.
    #[must_use]
    pub fn scene_of(&self, artist: Option<&Artist>, name: &str) -> Scene {
        let programmer = &self.programmer.values;
        let mut done: Vec<u32> = vec![];
        let mut groups: Vec<(String, Vec<u32>)> = self
            .artist_group_names(artist)
            .into_iter()
            .map(|group_name| {
                let ids = self.group_fixture_ids(&group_name, artist);
                (group_name, ids)
            })
            .filter(|group| !group.1.is_empty())
            .collect();
        // Biggest first; of two the same size, the operator's own group wins, so the scene
        // says "Back pars" and not the automatic "Front pars" for the same fixtures.
        groups.sort_by_key(|group| {
            (
                std::cmp::Reverse(group.1.len()),
                !self.is_own_group(&group.0, artist),
            )
        });
        let mut scene = Scene {
            name: name.into(),
            fade: 2.0,
            ..Scene::default()
        };
        for (group_name, ids) in groups {
            let first = programmer.get(&ids[0]);
            if first.is_some()
                && ids
                    .iter()
                    .all(|id| !done.contains(id) && programmer.get(id) == first)
            {
                scene
                    .group_values
                    .insert(group_name, first.copied().unwrap_or_default());
                done.extend(ids);
            }
        }
        for (id, look) in programmer {
            if !done.contains(id) {
                scene.fixture_values.insert(*id, *look);
            }
        }
        let fxs = self
            .programmer
            .parts
            .iter()
            .filter_map(|part| part.fx.as_ref());
        for effect in fxs.filter(|effect| !effect.ids.is_empty()) {
            let mut want = effect.ids.clone();
            want.sort_unstable();
            let mut names = self.artist_group_names(artist);
            names.sort_by_key(|group_name| !self.is_own_group(group_name, artist));
            let grp = names.into_iter().find(|group_name| {
                let mut ids = self.group_fixture_ids(group_name, artist);
                ids.sort_unstable();
                ids == want
            });
            scene.fx.push(SceneEffect {
                ids: if grp.is_some() {
                    vec![]
                } else {
                    effect.ids.clone()
                },
                grp,
                fx: Effect {
                    ids: vec![],
                    ..effect.clone()
                },
            });
        }
        scene
    }
}
