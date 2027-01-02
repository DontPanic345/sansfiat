// Decoy `nothing`: every decision the planner makes is dropped (no gift, claim, muster or order).
// Appended to units/ai.rs after its `fn plan_with(` is renamed `plan_with_inner`.
fn plan_with(w: &mut World, civ: u32, paths: &mut Paths, give: Give) {
    let _ = give;
    plan_with_inner(w, civ, paths, &mut |_, _, _| Ok(()));
}
