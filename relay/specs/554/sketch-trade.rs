use engine::data::*; use engine::judge::Watch; use engine::{Action, Config, Phase, World, sources}; use engine::market::total;
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};
const R: [(&str, u32); 7] = [("large", 8), ("medium", 8), ("medium", 9), ("small", 2), ("small", 3), ("small", 6), ("small", 9)];
const NAMES:[&str;24]=["steps%S","steps%O","maxS","maxO","stoS","stoO","civS","cross%","crossVol%","cross200%","trades","wtrades","traders","full","traders200","outW","backW","backFood","starve%","people","clans200","foreign","lineMkt","civs"];
fn main(){ let maps:Vec<(&str,u32)>=match std::env::var("SMALL"){Ok(n)=>{let f:u32=std::env::var("FROM").map_or(20,|x|x.parse().unwrap());(f..f+n.parse::<u32>().unwrap()).map(|s|("small",s)).collect()},Err(_)=>R.to_vec()};
 let sets:Vec<bool>=std::env::args().skip(1).map(|x|x!="off").collect(); let out=Mutex::new(vec![]); let next=AtomicUsize::new(0);
 std::thread::scope(|s|for _ in 0..4{s.spawn(||loop{let i=next.fetch_add(1,Ordering::SeqCst); if i>=maps.len(){break}
  let mut w=World::new(Config{seed:maps[i].1,radius:size_radius(maps[i].0).unwrap(),..Config::default()}); while w.phase==Phase::Pregame{w.run(1);}
  for (k,&on) in sets.iter().enumerate(){let mut x=w.clone(); x.config.trade=on; let v=one(x); out.lock().unwrap().push((k,i,v));}});});
 let mut o=out.into_inner().unwrap(); o.sort_by_key(|r|(r.0,r.1)); println!("{}",NAMES.iter().map(|n|format!("{n:>10}")).collect::<String>());
 for k in 0..sets.len(){let rows:Vec<&Vec<f64>>=o.iter().filter(|r|r.0==k).map(|r|&r.2).collect(); if std::env::var("V").is_ok(){for r in &rows{println!("{}",r.iter().map(|x|format!("{x:10.2}")).collect::<String>())}}
  println!("{} {}",(0..NAMES.len()).map(|i|{let t:f64=rows.iter().map(|r|r[i]).sum(); if i<4||NAMES[i].ends_with('%')||["outW","backW","backFood"].contains(&NAMES[i]){format!("{:10.2}",t/rows.len() as f64)}else{format!("{t:10.1}")}}).collect::<String>(),sets[k]);}}
fn one(mut w:World)->Vec<f64>{ w.act(Action::ChooseCiv{civ:None}).unwrap(); let pick=w.turn; let mut watch=Watch::new(&w);
 let (mut st,mut ct,mut tr,mut full,mut n,mut ow,mut bw,mut bf)=(0.,0.,0.,0.,0.,0.,0.,0.); let (mut a,mut b,mut c1,mut d)=(0.,0.,0.,0.); let mut last=(0.,0.);
 while w.turn<pick+200{w.run(1); watch.turn(&w); last=(0.,0.);
  for m in w.markets.values(){a+=m.crossed.0 as f64;b+=m.crossed.1 as f64;c1+=m.crossed.2;d+=m.crossed.3;last.0+=m.crossed.0 as f64;last.1+=m.crossed.1 as f64;}
  for c in w.clans.values(){ct+=1.;st+=c.starving as u8 as f64; if let Some(t)=c.trading.as_ref().filter(|t|t.walkers()>1e-9){tr+=1./200.; full+=(c.trade>=0.95) as u8 as f64/200.; n+=1.; ow+=engine::market::weight(&t.out); bw+=engine::market::weight(&t.back)/(t.walkers()*t.load); bf+=total(&t.back)-total(&t.out);}}}
 let s=watch.scores(&w,&w.civs.keys().copied().collect::<Vec<_>>()); let g=&s.goods.goods; let _=sources::of(&w,SALT);
 vec![g[0].mean_steps_200,g[1].mean_steps_200,g[0].max_steps_200 as f64,g[1].max_steps_200 as f64,g[0].stores_200 as f64,g[1].stores_200 as f64,(g[0].civ_stores_200+g[1].civ_stores_200) as f64,100.*b/f64::max(a,1.),100.*d/f64::max(c1,1e-9),100.*last.1/f64::max(last.0,1.),s.trade.trades as f64,a,tr,full,w.clans.values().filter(|c|c.trading.is_some()).count() as f64,ow/f64::max(n,1.),bw/f64::max(n,1.),bf/f64::max(n,1.),100.*st/ct,w.clans.values().map(|c|c.people).sum(),w.clans.len() as f64,s.trade.army_turns_foreign as f64,s.trade.line_at_market as f64,engine::civs::alive(&w).count() as f64]}
