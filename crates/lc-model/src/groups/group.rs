//! Groups of fixtures: the built-in ones, your own and one per truss.

use serde::{Deserialize, Serialize};

use crate::{Fixture, Piece, PieceKind, Show};

/// How many groups [`Show::all_groups`] always starts with: All, the three kinds, odd, even.
pub const BASIC_GROUPS: usize = 6;
/// The categories of the groups bar (D111), see [`Show::group_category`].
pub const GROUP_CATS: [&str; 3] = ["Basics", "Own", "Trusses"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    pub ids: Vec<u32>,
}

impl Show {
    /// The automatic groups (All, Spots …) followed by the operator's own, as (name, ids).
    #[must_use]
    pub fn all_groups(&self) -> Vec<(String, Vec<u32>)> {
        let mut ids: Vec<&Fixture> = self.fixtures.iter().collect();
        ids.sort_by_key(|fixture| fixture.id);
        let pick = |test: &dyn Fn(&Fixture) -> bool| {
            ids.iter()
                .filter(|fixture| test(fixture))
                .map(|fixture| fixture.id)
                .collect::<Vec<_>>()
        };
        // A real fixture counts as the kind it looks like: a real spot is one of the Spots.
        let looks_like = |fixture: &Fixture, kind: &str| {
            self.fixture_type(&fixture.kind)
                .map_or(fixture.kind == kind, |kind_type| {
                    kind_type.look_key(&fixture.kind) == kind
                })
        };
        let mut groups = vec![
            ("All".to_owned(), pick(&|_| true)),
            (
                "Spots".to_owned(),
                pick(&|fixture| looks_like(fixture, "spot")),
            ),
            (
                "Washes".to_owned(),
                pick(&|fixture| looks_like(fixture, "wash")),
            ),
            (
                "Front pars".to_owned(),
                pick(&|fixture| looks_like(fixture, "par")),
            ),
            ("Odd".to_owned(), pick(&|fixture| fixture.id % 2 == 1)),
            ("Even".to_owned(), pick(&|fixture| fixture.id % 2 == 0)),
        ];
        groups.extend(self.groups.iter().map(|x| {
            (
                x.name.clone(),
                x.ids
                    .iter()
                    .copied()
                    .filter(|id| self.fixture(*id).is_some())
                    .collect(),
            )
        }));
        // A truss group that is already there under another name (the show maker names
        // them after the truss) is left out.
        for x in self.truss_groups(&ids) {
            let same = |y: &(String, Vec<u32>)| {
                let (mut first_ids, mut second_ids) = (x.1.clone(), y.1.clone());
                first_ids.sort_unstable();
                second_ids.sort_unstable();
                first_ids == second_ids
            };
            if !groups.iter().any(same) {
                groups.push(x);
            }
        }
        groups
    }

    /// The category of group `i` of [`Self::all_groups`] (D111): 0 basics (All, the kinds,
    /// odd/even), 1 the operator's own, 2 per truss. Names in [`GROUP_CATS`].
    #[must_use]
    pub fn group_category(&self, i: usize) -> usize {
        if i < BASIC_GROUPS {
            0
        } else if i < BASIC_GROUPS + self.groups.len() {
            1
        } else {
            2
        }
    }

    /// A name per truss, in the order of the scenery, from where it hangs as the audience
    /// sees it (D112): trusses across the stage are Front, Mid and Back truss (front is
    /// nearest the audience), trusses along the depth are the Left or Right side truss.
    /// Two of the same get a number ("Mid truss 2", "Left side 2").
    #[must_use]
    pub fn truss_names(&self) -> Vec<String> {
        let ts: Vec<&Piece> = self
            .scenery
            .iter()
            .filter(|piece| piece.kind == PieceKind::Truss)
            .collect();
        let across = |piece: &Piece| piece.axis()[0] > 0.5;
        // Across: front to back (z grows towards the audience).
        let mut zs: Vec<f64> = ts
            .iter()
            .filter(|piece| across(piece))
            .map(|piece| piece.z)
            .collect();
        zs.sort_by(|first, second| second.total_cmp(first));
        let n = zs.len();
        let mids = n.saturating_sub(2);
        let mut seen: Vec<String> = vec![];
        ts.iter()
            .map(|piece| {
                let base = if across(piece) {
                    let index = zs
                        .iter()
                        .position(|z| (*z - piece.z).abs() < 1e-9)
                        .unwrap_or(0);
                    if index == 0 {
                        "Front truss".to_owned()
                    } else if index == n - 1 {
                        "Back truss".to_owned()
                    } else if mids == 1 {
                        "Mid truss".to_owned()
                    } else {
                        format!("Mid truss {index}")
                    }
                } else if piece.x < 0.0 {
                    "Left side".to_owned()
                } else {
                    "Right side".to_owned()
                };
                let same = seen.iter().filter(|x| **x == base).count();
                seen.push(base.clone());
                if same == 0 {
                    base
                } else {
                    format!("{base} {}", same + 1)
                }
            })
            .collect()
    }

    /// Groups that fill themselves per truss (D91), after the operator's own so their
    /// numbers never move: "Front truss" with everything on it (D112), and "Front truss · Wash" per kind
    /// when it carries more than one kind. Trusses are numbered in the order they were added.
    fn truss_groups(&self, sorted: &[&Fixture]) -> Vec<(String, Vec<u32>)> {
        let mut out = vec![];
        let names = self.truss_names();
        let trusses = self
            .scenery
            .iter()
            .filter(|piece| piece.kind == PieceKind::Truss);
        for (piece, name) in trusses.zip(names) {
            let on: Vec<&Fixture> = sorted
                .iter()
                .copied()
                .filter(|fixture| fixture.truss.as_deref() == Some(piece.id.as_str()))
                .collect();
            if on.is_empty() {
                continue;
            }
            out.push((name.clone(), on.iter().map(|fixture| fixture.id).collect()));
            let mut kinds: Vec<&str> = on.iter().map(|fixture| fixture.kind.as_str()).collect();
            kinds.sort_unstable();
            kinds.dedup();
            if kinds.len() > 1 {
                for key in kinds {
                    let label = self
                        .fixture_type(key)
                        .map_or_else(|| key.to_owned(), |kind_type| kind_type.name.clone());
                    let ids = on
                        .iter()
                        .filter(|fixture| fixture.kind == key)
                        .map(|fixture| fixture.id)
                        .collect();
                    out.push((format!("{name} · {label}"), ids));
                }
            }
        }
        out
    }
}
