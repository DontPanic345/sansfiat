mod bench;
mod clear;
mod compare;
mod digest;
mod game_judge;
mod inspect;
mod map;
mod play;
mod replay;
mod report;
mod retro;
mod run;
mod story;
mod sweep;
mod sweep_fields;
mod sweep_goods;
mod sweep_judge;
mod sweep_led;
mod sweep_reach;
mod sweep_settle;
mod sweep_settling;
mod sweep_text;
mod sweep_total;
mod sweep_towns;
mod sweep_trade;
mod view;
mod view_clans;
mod view_goods;
mod view_land;

use std::{env, process::exit};

use engine::data::{size_radius, SIZES};
use engine::GOODS;

use bench::bench;
use clear::clear_file;
use compare::compare_files;
use digest::digest;
use game_judge::judge_game;
use inspect::inspect;
use map::map;
use play::play;
use replay::replay;
use run::run;
use story::story;
use sweep::sweep;

pub(crate) const USAGE: &str = "\
sansfiat run [--seed N] [--turns N] [--radius N | --size small|medium|large] [--every N] [--save file.json] [--json | --events-json] [--no-events] [--why ID]   (--why prints the reasons of a clan, market, civ or unit, newest first)
sansfiat map [--seed N] [--radius N | --size small|medium|large]   (the map as text, with counts)
sansfiat replay <file.json> [--json | --events-json] [--no-events]
sansfiat play --game FILE [--seed N --size NAME [--civ K] [--no-fight] [--easel]]   (a game a line at a time: the file is a save, resumed by each call; without --civ a new game prints the civs' cards; lines on stdin, the view after each accepted one; FILE.lines.jsonl records every line; --no-fight starts a new game with fighting off, --easel with the planner that doesn't choose clan homes)
sansfiat inspect (FILE | --seed N [--size NAME]) [--turn N] (TARGET | --id N | --tile T | --list KIND) [--diff N] [--compact]   (one thing as JSON: TARGET is #ID (a unit, clan, civ, market or settlement), Q,R or a tile index; its place, its state, its reasons and its latest events, at the end of turn N (the save's last by default; a new world needs --turn); --diff N prints what changed in it from that turn to turn N, field by field, with the newer reasons and events; --list units|clans|civs|markets|settlements prints each one's id and place)
sansfiat judge FILE [--json]   (a played game judged turn by turn, beside the same map with every civ on the AI: Standing, doubt, motion and the player's decisions)
sansfiat judge --compare A.json B.json [--all]   (two sweep --judge --json reports side by side: each metric's A, B, change and noise floor, flagged with * when the change is past the floor; the totals, or with --all every map's too)
sansfiat story skirmish|stack|surrender|conquest [--seed N --size NAME --civ K] [--no-fight] [--turns N] --save FILE   (a scripted story of war on a retro map: the led civ K (1-based, id order) gives its orders through the engine's door and the AI plays the rest, until the game ends or N turns pass (0: to the end); the save is a normal save that `judge FILE` scores and `play --game FILE` resumes; --no-fight is the control; --trace prints a line a turn)
sansfiat sweep [seed ...] [--turns N] [--radius N | --size small|medium|large|all] [--every N]   (seeds default 1..=10, size small; a series line every N turns, default 50)
sansfiat sweep --judge [--json] [--floor [--nulls N]] [--solo]   (the retro maps, every civ on the AI: the army run twice, the --no-army, no-claims, no-fight and no-fields controls, scored by the judge over 200 turns past the pick; --solo adds each civ claiming alone; --floor adds each metric's noise floor: the sweep N more times (default 1), each with one harmless extra roll at the pick, the largest change a metric took; a report, with no verdict)
sansfiat sweep --four-ways FILE.json   (the four-way rows of a saved sweep --judge --json report as the sweep prints them: each civ of each retro map's Standing and place watched on the AI, idle, led by the planner and led by the Reach player, each at its own end)
sansfiat sweep --trace-reach [--size NAME] [--seed N] [--civ K] [--control reach|piece|idle] [--press PEOPLE:TILE (idle, then the player's raise and march)] [--fork-at T [--no-clans] [--no-defend] [--skip-clans ID,..]] [--turns N] [--sample N] [--save-at T,..] [--out FILE]   (one civ of one retro map led by a control for N turns past the pick: a JSON line a turn of its orders, armies, reasons, wins, frees, losses, people, Standing and place, and every N turns the homes it competes for and defends; --save-at writes FILE.tT.json saves; --fork-at T plays the piece's clans differently from turn T (--no-clans: the easel planner for the led civ, --easel: for every civ from the pick, --yield: no civ defends a home, --watch ID,..: each turn's civ, releasing civ, home and people of those clans, --no-defend: an own home is left to the rival, --skip-clans: no such target); the last line checks the save replays to the same digest)
sansfiat sweep --after N [--maps retro | seed ... [--size NAME]] [--no-army] [--no-gifts] [--no-zone] [--no-claims] [--lever G]   (the camps and the clans: run to the pick, all on the AI, N turns on; per civ its camp, the clans that joined and the totals; --no-army, --no-gifts, --no-zone (AI camps paint no zone) and --no-claims (no civ claims land) are the controls; --lever G leads the lowest civ with gift G, its camp posted where the AI would; --maps retro is the seven maps)
sansfiat bench [seed ...] [--turns N | --after N] [--radius N | --size NAME]   (--after N runs each seed to the pick, picks no civ and times N turns past it)
sansfiat digest [--seed N] [--radius N | --size NAME] [--turns N] [--lead] [--state] | --game FILE   (prints turn and digest, from turn 0; --game replays a save and prints its turn and digest; --lead plays the scripted game: picks the first civ and gives orders; --state hashes the world without its log; --no-exchange turns exchange off, the control)
sansfiat clear <file.json | ->   {\"baskets\": [{\"grain\": 4}, {\"fish\": 2}], \"prices\"?: {\"grain\": 1}}
sansfiat goods";

/// The radius of the map size called `name`.
pub(crate) fn size(name: &str) -> Result<i32, String> {
    size_radius(name).ok_or_else(|| {
        format!("unknown size {name}; sizes: {}", SIZES.iter().map(|s| s.0).collect::<Vec<_>>().join(" "))
    })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("run") => run(&args[1..]),
        Some("replay") => match args.get(1) {
            Some(path) => replay(path, &args[2..]),
            None => Err(USAGE.to_string()),
        },
        Some("sweep") => sweep(&args[1..]),
        Some("bench") => bench(&args[1..]),
        Some("digest") => digest(&args[1..]),
        Some("map") => map(&args[1..]),
        Some("play") => play(&args[1..]),
        Some("judge") if args.get(1).map(String::as_str) == Some("--compare") => compare_files(&args[2..]),
        Some("judge") => judge_game(&args[1..]),
        Some("story") => story(&args[1..]),
        Some("inspect") => inspect(&args[1..]),
        Some("clear") => clear_file(args.get(1).map(String::as_str).unwrap_or("-")),
        Some("goods") => {
            println!("{}", GOODS.join(" "));
            Ok(())
        }
        _ => Err(USAGE.to_string()),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        exit(2);
    }
}
