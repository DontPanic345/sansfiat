// Decoy `random`: the planner's gift, claim and muster stand; each army, every turn, goes to a tile
// within its march picked by a hash of turn, civ and unit id (never `w.rng`, so the world's rolls stay the head's).
// Appended to units/ai.rs after its `fn plan_with(` is renamed `plan_with_inner`.
fn plan_with(w: &mut World, civ: u32, paths: &mut Paths, give: Give) {
    plan_with_inner(w, civ, paths, &mut |w, c, d| match d {
        Decision::Order(Order::Move { unit, .. }) if w.units.get(&unit).is_some_and(|u| u.camp().is_some()) => Ok(()),
        d => give(w, c, d),
    });
    if !w.config.army || w.civs.get(&civ).is_none_or(|c| c.is_out()) {
        return;
    }
    let armies: Vec<u32> = w.units.values().filter(|u| u.civ == civ && u.camp().is_some()).map(|u| u.id).collect();
    for unit in armies {
        let Some(at) = w.units.get(&unit).map(|u| u.home) else { continue };
        let tiles: Vec<usize> = within_march(w, at).keys().copied().filter(|&t| t != at).collect();
        if tiles.is_empty() {
            continue;
        }
        let mut h = (w.turn as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (civ as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (unit as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
        h ^= h >> 29;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 32;
        let to = tiles[(h % tiles.len() as u64) as usize];
        let _ = give(w, civ, Decision::Order(Order::Move { unit, to }));
    }
}
