use engine::data::*; use engine::{Action,Config,Phase,World}; use engine::land;
fn main(){ for (size,seed) in [("small",2u32),("small",9),("medium",9),("large",8)] {
 let mut w=World::new(Config{seed,radius:size_radius(size).unwrap(),..Config::default()});
 while w.phase==Phase::Pregame{w.run(1);} w.act(Action::ChooseCiv{civ:None}).unwrap(); let pick=w.turn;
 for at in [100,200] { while w.turn<pick+at {w.run(1);}
  println!("== {size} {seed} +{at} markets {} clans {} people {:.0}",w.markets.len(),w.clans.len(),w.clans.values().map(|c|c.people).sum::<f64>());
  let fp=|m:&engine::markets::Market,g:usize|{let f:Vec<f64>=m.goods.iter().filter(|&&f|GOOD[f].eaten).map(|&f|m.prices[f]).collect(); if f.is_empty()||!m.goods.contains(&g){f64::NAN}else{m.prices[g]/(f.iter().sum::<f64>()/f.len() as f64)}};
  let held=|m:u32,g:usize|w.clans.values().filter(|c|c.market==Some(m)).map(|c|c.store[g]).sum::<f64>();
  for m in w.markets.values(){ let near:Vec<String>=w.markets.values().filter(|b|b.id!=m.id).filter_map(|b|land::path(&w,m.tile,b.tile,|i|land::passable(&w,i)).map(|p|(p.1*2.0,b.id))).filter(|x|x.0<45.0).map(|x|format!("{}:{:.0}",x.1,x.0)).collect();
   println!("m{} clans {} vol {:.1} | salt p {:.2} v {:.2} held {:.1} | obs p {:.2} v {:.2} held {:.1} | near {}",m.id,m.traders,m.volume,fp(m,SALT),m.ware[SALT],held(m.id,SALT),fp(m,OBSIDIAN),m.ware[OBSIDIAN],held(m.id,OBSIDIAN),near.join(" ")); } } } }
