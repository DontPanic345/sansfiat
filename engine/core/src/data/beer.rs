//! Beer and the feast (`beer.rs`): what brewing takes and what a feast is worth.

use super::DAY;

pub struct BrewRules {
    /// Days a beer takes.
    pub days: f64,
    /// Grain a beer takes.
    pub grain: f64,
    /// Beer a person past which a clan stops brewing.
    pub hold: f64,
    /// Why these numbers.
    pub note: &'static str,
}

pub const BREW: BrewRules = BrewRules {
    days: 0.5 * DAY,
    grain: 1.0,
    hold: 0.5,
    note: "Tried on the seven retro maps and twelve others (relay/specs/553/probe.md). A clan stops at what it holds \
           long before brewing takes much of its days: about 7% of them.",
};

pub struct FeastRules {
    /// Beer a civ's store gives a turn at its market unless told otherwise.
    pub gift: f64,
    /// The most beer a civ's store holds.
    pub cap: f64,
    /// Beer a person at a market for a full feast.
    pub each: f64,
    /// Food a beer counts for in leaning.
    pub worth: f64,
    /// How much of last turn's feast is kept.
    pub memory: f64,
    /// Days a full feast adds to a festival's worth.
    pub draw: f64,
    /// Food a person a turn a full feast is worth to a home on its tile.
    pub home: f64,
    /// Beer under which no feast is held.
    pub least: f64,
    /// Turns without a feast before the next is news.
    pub quiet: u32,
    /// Why these numbers.
    pub note: &'static str,
}

pub const FEAST: FeastRules = FeastRules {
    gift: 4.0,
    cap: 20.0,
    each: 0.1,
    worth: 3.0,
    memory: 0.8,
    draw: 15.0 * DAY,
    home: 1.0,
    least: 0.05,
    quiet: 10,
    note:
        "Tried on the seven retro maps and twelve others (relay/specs/553/probe.md). The draw, 15 days, brings clans \
           to a civ's markets; the home pull is what makes a capital a town.",
};
