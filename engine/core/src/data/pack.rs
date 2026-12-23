//! Pack animals (`pack.rs`): what an animal carries and what it takes to lead one.

/// The pack rule's numbers.
pub struct PackRules {
    /// Loads an animal carries, each its leader's (`Carry.load`).
    pub loads: f64,
    /// The most animals a person leads.
    pub each: f64,
    /// How much deeper an animal a person makes a pack, a share of `Carry.pack`.
    pub deep: f64,
    /// The share of an army's animals lost a turn.
    pub wear: f64,
    /// Animals a horseman takes from his clan's herd.
    pub mount: f64,
    /// The least stock a herd must have to give a mount.
    pub spare: f64,
    pub note: &'static str,
}

pub const PACK: PackRules = PackRules {
    loads: 2.0,
    each: 1.0,
    deep: 0.5,
    wear: 0.1,
    mount: 1.0,
    spare: 2.0,
    note: "Tried one at a time on the seven retro maps and twelve others (relay/specs/551/probe.md). A beast works \
           about ten years, hence the wear. A herd of one \
           gives no mount, so it isn't ridden away.",
};
