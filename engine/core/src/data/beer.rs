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
    note: "Tried on the seven retro maps and twelve others (relay/specs/553/probe.md): what is brewed is not what limits a feast. A clan stops at what it holds \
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
    /// Days a full feast adds to its festival's worth, to a clan that lives beside it.
    pub draw: f64,
    /// Days of walk to the festival and back at which a feast adds nothing.
    pub far: f64,
    /// How much of what clans are used to at a market lasts a turn.
    pub habit: f64,
    /// What each share of a feast short of what clans are used to takes off it.
    pub miss: f64,
    /// Days a feast adds to its festival's worth, or takes off it, under which nobody speaks of it.
    pub felt: f64,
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
    memory: 0.65,
    draw: 35.0 * DAY,
    far: 18.0 * DAY,
    habit: 0.95,
    miss: 1.0,
    felt: 1.0 * DAY,
    home: 1.0,
    least: 0.05,
    quiet: 10,
    note: "Tried on the seven retro maps and twelve others (relay/specs/553/canvas.md). The draw brings clans to a \
           civ's markets and the home pull makes a capital a town. The draw fades with the walk because clans that \
           walk eight days or more to a feast starve. Missing beer counts because without it a host that stops giving \
           keeps its clans; at 2 it loses nearly all of them. A faster memory brings a dozen clans in one turn.",
};
