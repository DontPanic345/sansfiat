// Decoy `rush`: the planner's gift, claim and muster stand; each army, every turn, goes to the nearest
// clan home that is not its civ's and not at a capital (more people first on a tie, then the lower tile).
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
    let mut sent: Vec<usize> = Vec::new();
    for unit in armies {
        let Some(at) = w.units.get(&unit).map(|u| u.home) else { continue };
        let goal = w
            .clans
            .values()
            .filter(|c| c.civ != Some(civ) && c.people > 0.0 && !w.civs.values().any(|o| o.capital == c.home) && !sent.contains(&c.home))
            .map(|c| (steps(w, at, c.home), -((c.people * 1000.0) as i64), c.home))
            .min()
            .map(|g| g.2);
        if let Some(to) = goal {
            sent.push(to);
            let _ = give(w, civ, Decision::Order(Order::Move { unit, to }));
        }
    }
}
