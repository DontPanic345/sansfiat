use engine::{claim, data::*, exchange, land, market, trading, Action, Config, Order, Phase, World};

fn main() {
    let mut w = World::new(Config { radius: size_radius("small").unwrap(), seed: 2, ..Config::default() });
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    let gold = *w.civs.keys().nth(2).unwrap();
    w.act(Action::ChooseCiv { civ: Some(gold) }).unwrap();
    let capped = std::env::args().nth(1).as_deref() == Some("cap");
    let (turns, clan, mut add) = if capped {
        (41, 509, vec![185, 186, 212, 238, 266, 295, 325, 355, 386, 418, 451, 483, 514, 138, 162, 187, 213, 240, 267])
    } else {
        (14, 531, vec![89, 155, 179, 204, 231, 259, 288, 318, 349, 381])
    };
    w.run(turns);
    let c = &w.clans[&clan];
    let near = c.market.unwrap();
    let t = c.trading.as_ref().unwrap();
    let far = t.market;
    let civ = c.civ.unwrap();
    let a = w.markets[&near].tile;
    let b = w.markets[&far].tile;
    assert!(!exchange::rival(&w, civ, far));
    let mut open = w.clone();
    open.run(1);
    let delivered = open.clans[&clan].trading.as_ref().unwrap();
    assert_eq!(delivered.market, far);
    println!(
        "+{turns}, clan {clan}, {near} at {a} to {far} at {b}; open next turn returns {:.4} food",
        market::total(&delivered.back)
    );
    let cut = |add: &[usize]| -> bool {
        let mut x = w.clone();
        let mut tiles = claim::held(&x, gold);
        tiles.extend(add);
        if x.act(Action::Order { civ: gold, order: Order::Claim { tiles } }).is_err() {
            return false;
        }
        if land::path(&x, a, b, |i| i == b || trading::may(&x, civ, i)).is_some_and(|(_, d)| 2. * d <= 20. * DAY) {
            return false;
        }
        x.run(1);
        let k = &x.clans[&clan];
        k.market == Some(near) && k.civ == Some(civ) && k.trading.is_none() && !exchange::rival(&x, civ, far)
    };
    assert!(cut(&add));
    for i in (0..add.len()).rev() {
        let mut less = add.clone();
        less.remove(i);
        if cut(&less) {
            add = less;
        }
    }
    println!(
        "Gold adds {add:?}; old path {:?}; blocked interiors {:?}",
        t.path,
        t.path.iter().filter(|&&i| i != b && add.contains(&i)).collect::<Vec<_>>()
    );
}
