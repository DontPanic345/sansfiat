//! The trade judge's crossing count, on a clearing counted by hand. Two clearings at one market: food-only trades,
//! a seller whose lots last sold here, a seller whose sold salt traced elsewhere, a first sale, an unsold return
//! and a buyer. Nothing here is taken from the world: the rows are the clearing's own settled reading.

use engine::data::*;
use engine::judge_trade::{tally, Tally};
use engine::markets::clearing::{Owner, Settled};

/// A basket with `pairs` set and every other good at zero.
fn basket(pairs: &[(usize, f64)]) -> [f64; N] {
    let mut b = [0.0; N];
    for &(g, x) in pairs {
        b[g] = x;
    }
    b
}

/// A row that nets `net` and traced `crossed` of what it sold to another market.
fn row(id: u32, net: &[(usize, f64)], crossed: &[(usize, f64)]) -> Settled {
    Settled {
        owner: Owner::Clan(id),
        from: None,
        brought: [0.0; N],
        kept: [0.0; N],
        worth: [0.0; N],
        net: basket(net),
        crossed: basket(crossed),
        crossing: crossed.iter().any(|&(_, x)| x > 1e-9),
    }
}

/// Clearing one, counted by hand: rows 1 and 7 trade food only or buy; 2 sells 2 salt of which 0.5 traced to
/// another market; 3 sells 1 salt that last sold here; 4 sells 0.5 obsidian of which 1e-12 traced (under `MOVED`,
/// so no crossing); 5 nets nothing; 6 sells 1 salt in a first sale.
fn first_clearing() -> Vec<Settled> {
    vec![
        row(1, &[(GRAIN, 1.0), (FRUIT, -1.0)], &[]),
        row(2, &[(SALT, -2.0), (GRAIN, 1.0)], &[(SALT, 0.5)]),
        row(3, &[(SALT, -1.0), (FRUIT, 1.0)], &[(SALT, 0.0)]),
        row(4, &[(OBSIDIAN, -0.5)], &[(OBSIDIAN, 1e-12)]),
        row(5, &[], &[]),
        row(6, &[(SALT, -1.0)], &[]),
        row(7, &[(SALT, 2.0), (GRAIN, -2.0)], &[]),
    ]
}

/// The same market again, a second clearing: one seller whose sold salt all traced to another market.
fn second_clearing() -> Vec<Settled> {
    vec![row(2, &[(SALT, -0.5)], &[(SALT, 0.5)])]
}

/// The counts exact, the volumes to a rounding.
fn is(t: Tally, want: Tally) {
    assert_eq!((t.trades, t.ware_sellers, t.crossing), (want.trades, want.ware_sellers, want.crossing), "{t:?}");
    assert!((t.volume_sold - want.volume_sold).abs() < 1e-9, "{t:?}");
    assert!((t.cross_volume - want.cross_volume).abs() < 1e-9, "{t:?}");
}

#[test]
fn the_first_clearing_counts_by_hand() {
    is(
        tally(&first_clearing()),
        Tally { trades: 6, ware_sellers: 4, crossing: 1, volume_sold: 4.5, cross_volume: 0.5 },
    );
}

#[test]
fn a_repeated_market_adds_its_clearings_and_no_row_is_counted_twice() {
    let (a, b) = (tally(&first_clearing()), tally(&second_clearing()));
    let pooled = Tally {
        trades: a.trades + b.trades,
        ware_sellers: a.ware_sellers + b.ware_sellers,
        crossing: a.crossing + b.crossing,
        volume_sold: a.volume_sold + b.volume_sold,
        cross_volume: a.cross_volume + b.cross_volume,
    };
    is(pooled, Tally { trades: 7, ware_sellers: 5, crossing: 2, volume_sold: 5.0, cross_volume: 1.0 });
}

#[test]
fn food_only_trades_are_trades_and_no_seller_or_crossing() {
    let food = vec![row(1, &[(GRAIN, 1.0), (FRUIT, -1.0)], &[]), row(2, &[(FISH, 2.0)], &[])];
    is(tally(&food), Tally { trades: 2, ..Tally::default() });
}

#[test]
fn an_empty_clearing_has_no_trades_to_divide_by() {
    assert_eq!(tally(&[]), Tally::default());
}
