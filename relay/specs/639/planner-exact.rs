// Run on the new rules with the easel planner copied unchanged as units/ai_easel.rs.
use engine::{Action, Save, World, units};
use std::fs;
fn main() {
    let save: Save = serde_json::from_str(&fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    let original = World::replay(&save).unwrap();
    if original.player.is_none() {
        let mut w = original;
        w.act(Action::EndTurn).unwrap();
        w.act(Action::EndTurn).unwrap();
        return;
    }
    for control in [false, true] {
        let mut w = original.clone();
        for n in 0..=3 {
            let k = &w.clans[&222];
            println!("easel={} turn={} #222 owner={:?} people={} freed={:?}",control,w.turn,k.civ,k.people,k.freed);
            for u in w.units.values().filter(|u|u.camp().is_some()) {
                println!("  {} civ={} tile={} dest={:?} people={} pack={} notes={:?}",u.id,u.civ,u.home,u.dest(),u.people,engine::market::total(&u.store),w.notes.get(&u.id).map(|v|v.iter().filter(|n|n.turn+1==w.turn).map(|n|&n.text).collect::<Vec<_>>()));
            }
            if n == 3 { break; }
            if control {
                for civ in [410,412] {
                    let plan = if civ == 410 { units::plan_easel } else { units::plan };
                    plan(&mut w,civ,&mut |w,civ,d| match d {
                        units::Decision::Order(order)=>w.order(civ,order),
                        units::Decision::Gift(food)=>w.set_gift(civ,food),
                    });
                }
                w.config.ai=false;
            }
            w.act(Action::EndTurn).unwrap();
            w.config.ai=true;
        }
    }
}
