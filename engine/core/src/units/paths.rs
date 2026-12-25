//! The planner's paths, found once a turn. `ai` keeps one `Paths` for its turn and every civ's
//! planning reads it: nothing the planner's step does changes what `path_between` reads (terrain,
//! trails and rivers change only in the turn's `wear` and `tend`), so a path found once is the path
//! all turn.

use std::collections::BTreeMap;

use super::line::{path_between, walkable};
use crate::land::{neighbours, step_cost};
use crate::world::World;

/// The planner's caches for one turn: the paths it has found by their ends, and the tiles
/// reachable by land from each start.
#[derive(Default)]
pub(crate) struct Paths {
    paths: BTreeMap<(usize, usize), Option<Vec<usize>>>,
    reach: Vec<Option<usize>>,
}

impl Paths {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}

/// `path_between`'s tiles from `from` to `to`, found once in `paths`.
pub(super) fn path_cached(w: &World, paths: &mut Paths, from: usize, to: usize) -> Option<Vec<usize>> {
    paths.paths.entry((from, to)).or_insert_with(|| path_between(w, from, to).map(|(p, _)| p)).clone()
}

/// Whether a walk is possible. Passable tiles in the same connected component share a label
/// for the turn. River crossings change the cost of a step without changing which steps exist.
pub(crate) fn reaches(w: &World, paths: &mut Paths, from: usize, to: usize) -> bool {
    if to == from {
        return true;
    }
    if !walkable(w, to) {
        return false;
    }
    if paths.reach.is_empty() {
        paths.reach.resize(w.tiles.len(), None);
    }
    if paths.reach[to].is_none() {
        flood(w, to, &mut paths.reach);
    }
    let target = paths.reach[to];
    if walkable(w, from) {
        paths.reach[from] == target
    } else {
        neighbours(w, from).any(|t| paths.reach[t] == target && step_cost(w, from, t).is_some())
    }
}

fn flood(w: &World, from: usize, labels: &mut [Option<usize>]) {
    let mut todo = vec![from];
    labels[from] = Some(from);
    while let Some(i) = todo.pop() {
        for j in neighbours(w, i) {
            if labels[j].is_none() && walkable(w, j) && step_cost(w, i, j).is_some() {
                labels[j] = Some(from);
                todo.push(j);
            }
        }
    }
}
