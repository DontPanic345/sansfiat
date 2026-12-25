//! The jobs table (`jobs.rs`): each job a row, its share of the days, its tiles and its work; the shares
//! make one; and the dig row digs its days times the good's `dig`.

use engine::data::*;
use engine::fields::ground;
use engine::hex::Hex;
use engine::jobs::{jobs, Job};
use engine::map::index;
use engine::reap::Split;
use engine::stage::Stage;
use engine::World;

/// Half the days to fields, no herd.
const HALF: Split = Split { fields: 0.5, herds: 0.0, head: engine::reap::Head::Steady, trade: 0.0 };

const EPS: f64 = 1e-12;
const RADIUS: i32 = 8;

fn at(q: i32, r: i32) -> usize {
    index(RADIUS, Hex { q, r }).unwrap()
}

/// Makes tile `i` a floodplain that yields: fertility 1 and tame at a hearth, so its grain yields.
fn farm_tile(w: &mut World, i: usize) {
    let t = &mut w.tiles[i];
    t.flood = true;
    t.fertility = 1.0;
    t.tame = TENDING.tame_turns;
}

#[test]
fn the_rows_share_the_days_and_the_dig_row_digs_its_days_times_the_good() {
    let mut s = Stage::flat(RADIUS);
    let w = s.world_mut();
    let (gather, field, source) = (at(0, 0), at(1, 0), at(0, 1));
    farm_tile(w, field);
    w.tiles[source].source = Some(SALT);
    let tiles = [gather, field, source];
    let yearly = [1.0, 1.0, 1.0];
    let w = s.world();
    assert!(ground(w, field) > 0.0, "the field tile has ground");

    let j = jobs(w, 10.0, &[], &tiles, &yearly, HALF, &[true; 3], true, 0.0, (0, 0.0));
    let shares: f64 = j.rows.iter().map(|r| r.share).sum();
    assert!((shares - 1.0).abs() < EPS, "the shares make one: {shares}");
    assert_eq!(j.get(Job::Gather).tiles, vec![0, 1, 2], "gathering takes every tile");
    assert_eq!(j.get(Job::Fields).tiles, vec![1], "the field job takes the tile with ground that yields");
    assert_eq!(j.get(Job::Dig).tiles, vec![2], "the dig job takes the source tile");

    let days: f64 = j.get(Job::Dig).work.iter().sum();
    assert!(days > 0.0, "the dig job works");
    assert!((j.dug[SALT] - days * GOOD[SALT].dig).abs() < EPS, "{} {}", j.dug[SALT], days);
    assert_eq!(j.from.len(), 1);
    assert_eq!((j.from[0].0, j.from[0].1), (source, SALT));
    assert!((j.from[0].2 - j.dug[SALT]).abs() < EPS);
    assert!(j.dug.iter().enumerate().all(|(g, &x)| g == SALT || x == 0.0), "only the source's good is dug");

    let off = jobs(w, 10.0, &[], &tiles, &yearly, HALF, &[true; 3], false, 0.0, (0, 0.0));
    assert!(off.get(Job::Dig).tiles.is_empty() && off.dug.iter().all(|&x| x == 0.0), "dig off digs nothing");
}
