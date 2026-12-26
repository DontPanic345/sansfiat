use engine::{Action,Config,Phase,World,EventKind,script::Auto};
use std::fs;
fn main(){
 let mut w=World::new(Config{seed:2,..Config::default()});
 while w.phase==Phase::Pregame { w.run(1); }
 w.act(Action::ChooseCiv{civ:Some(455)}).unwrap();
 for _ in 0..12 {
  Auto::orders(&mut w);
  w.act(Action::EndTurn).unwrap();
  for e in w.events.iter().filter(|e|e.turn+1==w.turn && matches!(e.kind,EventKind::ClanFreed|EventKind::ClanJoined)){
   println!("{} {:?} {:?} {:?} {:?}",w.turn,e.kind,e.clan,e.civ,e.other);
  }
  fs::write(format!("/tmp/gold-{}.json",w.turn),serde_json::to_string(&w.save()).unwrap()).unwrap();
 }
}
