//! The herd (`herds.rs`): what a tile carries, how a herd breeds and is eaten, and who keeps one.

pub struct HerdRules {
    /// Animals a tile carries at fertility 1, by terrain (`TERRAIN`'s order).
    pub graze: [f64; 8],
    /// Animals a herding day keeps for a turn.
    pub tend: f64,
    /// The logistic rate: a herd H on land carrying K grows by `breed × H × (1 − H ÷ K)` a turn.
    pub breed: f64,
    /// The share of K a herd is kept at: the clan eats or trades what stands past it.
    pub keep: f64,
    /// Animals a person a clan starts its herd with.
    pub start: f64,
    /// The most of its herd a hungry clan eats a turn, a share.
    pub lean: f64,
    /// Claimed tiles with grazing a clan needs to take up herding, and to go on with it.
    pub range: usize,
    /// The share of its days a clan's split moves a turn.
    pub notch: f64,
    /// Food a person a turn by which the better split must beat the current one.
    pub margin: f64,
    /// The share from which a clan is a herder.
    pub herder: f64,
    /// A herder's territory radius (others: `CLAN.territory_radius`).
    pub radius: i32,
    /// The weight of a herding walk in the days it costs: the camp moves with the herd.
    pub walk: f64,
    /// Why these numbers.
    pub note: &'static str,
}

pub const HERD: HerdRules = HerdRules {
    // Sea, coast, plains, forest, hills, mountain, desert, marsh.
    graze: [0.0, 3.0, 18.0, 3.0, 18.0 * 0.6667, 0.0, 3.0, 6.0],
    tend: 24.0,
    breed: 0.3,
    keep: 0.5,
    start: 0.5,
    lean: 0.25,
    range: 3,
    notch: 0.1,
    margin: 0.01,
    herder: 0.1,
    radius: 3,
    walk: 0.5,
    note: "Settled by a sketch on the retro maps (relay/specs/550/probe.md): grass civs gain Standing against \
           herds off and herders hold about three times a farmer's land a person. A herd kept at half of what its \
           land carries breeds fastest; three grass tiles keep clans crowded round a capital from herding one tile.",
};
