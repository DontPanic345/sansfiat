use engine::data::*; use engine::{Action,Config,Phase,World}; use engine::land; use std::collections::BTreeMap;
fn main(){ let only:Vec<String>=std::env::args().skip(1).collect(); std::thread::scope(|sc|{for (size,seed) in [("small",2u32),("small",3),("small",6),("small",9),("medium",8),("medium",9)] { if !only.is_empty()&&!only.contains(&format!("{size}{seed}")){continue} sc.spawn(move||{
 let mut o=String::new(); let mut w=World::new(Config{seed,radius:size_radius(size).unwrap(),..Config::default()});
 while w.phase==Phase::Pregame{w.run(1);} w.act(Action::ChooseCiv{civ:None}).unwrap(); let pick=w.turn;
 let mut runs:BTreeMap<(u32,u32),(u32,u32,f64,f64,f64)>=BTreeMap::new(); let mut cuts=vec![]; let mut re=0; let (mut starts,mut maxs)=(0,0.0f64);
 let mut prev:BTreeMap<u32,(u32,u32,Vec<usize>)>=BTreeMap::new();
 while w.turn<pick+200{ w.run(1); let mut now=BTreeMap::new();
  for c in w.clans.values(){ if let (Some(t),Some(a))=(&c.trading,c.market){ let r=runs.entry((c.id,t.market)).or_insert((w.turn-pick,0,0.,0.,0.)); r.1+=1; r.2=r.2.max(c.trade); r.3+=t.got; r.4+=engine::market::wares(&t.out)+engine::market::wares(&t.back); maxs=maxs.max(c.trade); now.insert(c.id,(a,t.market,t.path.clone())); if !prev.contains_key(&c.id){starts+=1;} } }
  for (id,(a,b,p)) in &prev { let Some(c)=w.clans.get(id) else {continue}; let Some(v)=c.civ else {continue}; if !w.markets.contains_key(a)||!w.markets.contains_key(b){continue}
    if let Some(i)=p.iter().find(|&&i|!engine::trading::may(&w,v,i)) { let same=now.get(id).is_some_and(|n|n.1==*b); if same{re+=1}else{ cuts.push((w.turn-pick,*id,*a,*b,*i,engine::civs::holder(&w,*i)));} } }
  let _=land::steps; prev=now; }
 let mut v:Vec<_>=runs.into_iter().collect(); v.sort_by(|a,b|(b.1).1.cmp(&(a.1).1));
 o+=&format!("== {size} {seed} pick {pick} starts {starts} max share {maxs:.2} blocked-but-kept {re} cuts {}\n",cuts.len());
 for ((c,m),r) in v.iter().take(6){o+=&format!("  clan {c} -> {m}: from +{} turns {} share {:.2} got/turn {:.2} wares/turn {:.2}\n",r.0,r.1,r.2,r.3/r.1 as f64,r.4/r.1 as f64);}
 for c in cuts.iter().take(6){o+=&format!("  cut +{} clan {} {}->{} at tile {} by {:?}\n",c.0,c.1,c.2,c.3,c.4,c.5);}
 print!("{o}"); });} }); }
