use engine::data::Fighter;
use engine::market::total;
use engine::{units::UnitKind, Action, Config, Order, Phase, World};
fn main() {
    let mut w = World::new(Config { seed: 6, ..Config::default() });
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    let civ = 411;
    w.act(Action::ChooseCiv { civ: Some(civ) }).unwrap();
    let raise = Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into: None, at: None };
    w.act(Action::Order { civ, order: raise }).unwrap();
    let id = w.units.values().find(|u| u.civ == civ && u.camp().is_some()).unwrap().id;
    for n in 0..10 {
        if n == 2 {
            w.act(Action::Order { civ, order: Order::Move { unit: id, to: 505 } }).unwrap();
        }
        println!(
            "turn {} clans {:?}",
            w.turn,
            w.clans
                .values()
                .filter(|k| [505, 593, 669, 499, 714].contains(&k.home))
                .map(|k| (k.id, k.home, k.civ, k.people))
                .collect::<Vec<_>>()
        );
        for u in w.units.values().filter(|u| u.camp().is_some()) {
            println!(
                " {} {} {} {:?} {:.2} food {:.2} {:?}",
                u.id,
                u.civ,
                u.home,
                u.dest(),
                u.people,
                total(&u.store),
                w.notes.get(&u.id).map(|v| v
                    .iter()
                    .filter(|n| n.turn + 1 == w.turn)
                    .map(|n| &n.text)
                    .collect::<Vec<_>>())
            );
        }
        w.act(Action::EndTurn).unwrap();
    }
}
