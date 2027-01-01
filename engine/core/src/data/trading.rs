//! How a clan's trading route is chosen and what it is worth (`trading.rs`).

use super::DAY;

/// The trading job's numbers.
pub struct TradingRules {
    /// The most days a walker's round trip to the second market costs, on its way there and back.
    pub reach: f64,
    /// The step a share of days moves by in a turn, and the least a new route takes.
    pub notch: f64,
    /// What a route must add to what the land alone would feed (nutrition a person) to be taken.
    pub margin: f64,
    /// An estimate of the current route counts this many times another's.
    pub stay: f64,
    /// The part of an estimated return that is believed.
    pub trust: f64,
    /// Returns a route has brought before they replace the estimate.
    pub learn: u32,
    /// Turns a clan waits after dropping a route before it takes up another.
    pub rest: u32,
    /// The most of the food it brings to its own festival that a trader bids for wares to carry on.
    pub purse: f64,
    /// The most food a unit of a ware is reckoned to fetch.
    pub price_cap: f64,
    /// The weight of the old return a day when a new one comes in.
    pub smooth: f64,
    /// Loads at least this full could carry more with more days; emptier ones could not.
    pub full: f64,
    /// A trip whose load is under this part of what its walkers carry shows, by itself, that the route brings nothing.
    pub empty: f64,
    pub note: &'static str,
}

pub const TRADING: TradingRules = TradingRules {
    reach: 20.0 * DAY,
    notch: 0.05,
    margin: 0.002,
    stay: 1.15,
    trust: 0.7,
    learn: 5,
    rest: 3,
    purse: 0.1,
    price_cap: 5.0,
    smooth: 0.7,
    full: 0.9,
    empty: 0.02,
    note: "relay/specs/554/glaze.md has what was tried. The nearest markets are 16 to 45 days apart there and back, \
           so a reach of 20 keeps a walk to a neighbour; a share moves a notch as fields do; a notch of a clan of \
           eight's days brings about 0.11 food, 0.014 a person, so the margin is well under that; an estimate is \
           trusted at 0.7 and replaced after 5 returns; a dropped route rests 3 turns, so it isn't taken up again \
           the next turn and a clan with new wares soon is.",
};
