//! The rules' numbers the page reads, as JSON: the map sizes, the goods and `rules`.

use engine::data::*;
use wasm_bindgen::prelude::*;

/// `[{name, radius}]` as JSON: the map sizes a player can pick.
#[wasm_bindgen]
pub fn sizes() -> String {
    let rows: Vec<_> =
        SIZES.iter().map(|(name, radius)| serde_json::json!({ "name": name, "radius": radius })).collect();
    serde_json::to_string(&rows).unwrap()
}

/// The goods' names (the foods, then salt, obsidian and beer), in the order of every basket, as JSON.
#[wasm_bindgen]
pub fn goods() -> String {
    serde_json::to_string(&GOODS).unwrap()
}

/// Rules the page needs to read the world, as JSON: `{tame_turns, players, unit_labour, unit_food,
/// hungry_turns, store_cap, join, levy, gift_max, trade_learn, trade_rest, notes_shown, save_version, fighters, fight, foods (how many of `goods()` are foods, which come first), arms {edge, each}, beer (`stores::beer_rules`)}`. `join` is the
/// leaning at which a clan joins a civ and `levy` the share of what it brings to market a civ's clan pays; `gift_max` is the most a civ can give a turn (its store cap);
/// `notes_shown` is how many reasons the panel shows. `fighters` is `[{name, attack, defence}]` in
/// `Fighter` order (strength per person attacking and defending); `fight` is `{entrench, entrench_cap,
/// hungry, surrender}`: a defender's strength gained per turn still and its cap, the factor on an army
/// hungry last turn, and the hungry turns that surrender it. `field` is `{farmer}`: the share of its days from
/// which a clan is a farmer (`FIELD.farmer`). `herd` is `{herder}`: the share from which a clan is a herder
/// (`HERD.herder`).
#[wasm_bindgen]
pub fn rules() -> String {
    serde_json::json!({
        "tame_turns": TENDING.tame_turns,
        "players": PREGAME.players,
        "unit_labour": UNIT.labour,
        "unit_food": UNIT.food,
        "hungry_turns": UNIT.hungry_turns,
        "store_cap": CIV.store_cap,
        "join": LEANING.join,
        "levy": CIV.levy,
        "trade_learn": engine::data::TRADING.learn,
        "trade_rest": engine::data::TRADING.rest,
        "gift_max": CIV.store_cap,
        "notes_shown": NOTES.shown,
        "save_version": engine::world::SAVE_VERSION,
        "pack_loads": PACK.loads,
        "fighters": FIGHTERS.iter().map(|f| serde_json::json!({ "name": f.name, "attack": f.attack, "defence": f.defence, "march": f.march })).collect::<Vec<_>>(),
        "fight": { "entrench": FIGHT.entrench, "entrench_cap": FIGHT.entrench_cap, "hungry": FIGHT.hungry, "surrender": FIGHT.surrender },
        "field": { "farmer": FIELD.farmer },
        "herd": { "herder": HERD.herder },
        "settling": { "farms": SETTLING.farms, "gathers": SETTLING.gathers },
        "signposts": SETTLE.signposts,
        "foods": FOODS.len(),
        "arms": { "edge": ARMS.edge, "each": ARMS.each },
        "beer": crate::stores::beer_rules(),
    })
    .to_string()
}
