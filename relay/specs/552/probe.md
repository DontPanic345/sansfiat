# #552 probe: what the page and the maps show on main (495ff0a)

## The gift and the store (`probe/reach.txt`, from `probe/reach.rs`, 100 turns past the pick)

| map, civ, on the AI | turns with a clan to reach at the capital | at any store of its | settlement-turns |
|---|---|---|---|
| small 61288 Red | 4 | 48 | 168 |
| small 2 Red | 0 | 35 | 61 |
| small 2 Blue | 0 | 29 | 126 |
| medium 9, each civ | 0, 0, 5 | 0, 0, 5 | 0 |

- Giving at settlements is what reaches clans on small 61288 and small 2. On the medium maps no civ has a settlement
  by +100, so there the named market is the answer.
- An idle store sits near 50 because the levy (8 food a turn) meets spoiling (5.8) and the scout's food (1.9). Nothing on the
  page says so.
- On the AI the units draw 5 to 15 food a turn, the most of what leaves a store.
- Led and idle, Gold on small 61288 falls at +27 and Red at +39; Blue stands to +100. On medium 9 all three stand.

## The herds map: medium 9

Red ends at 20 herding clans with 179 animals on the AI, and has an obsidian source at (13, -9) beside its capital.
It is a retro map, and #550 and #551 were watched on it.

## The baselines for AC4 (counted from the saved logs, turns past the pick)

| play | turns | orders | per 100 | without claims, per 100 | levers pulled more than once |
|---|---|---|---|---|---|
| M5 play check, small 2 | 110 | 18 | 16.4 | 6.4 | 2 (claim, gift) |
| #338, small 61288, Gold | 101 | 58 | 57.4 | 12.9 | 4 (claim, move, gift, raise) |
| #338, small 2, Red | 102 | 103 | 101.0 | 16.7 | 3 (claim, gift, raise) |

In #338 a claim brought a clan by itself, so claims are 77% and 83% of its orders. Since #547 a claim brings no clan.

## Levers pressed through the page (`probe/*.live.jsonl`: Red on small 61288 to +19, Red on medium 9 to +33)

| lever | what showed | fault |
|---|---|---|
| Gift | 5 clans came by gifts on 61288 in 18 turns; on medium 9 `reaches no clan · gave 0.0` for 30 turns | `reaches 1 clan · gave 0.0 · left 3.0` with 54 in the store: now and last turn in one line |
| Keep | the Keep row; nothing else | no line says what keeping more does |
| Raise… warriors, horsemen | an army | nothing shows its strength, or what obsidian adds. A second Raise… at the capital makes a second army, not a bigger one |
| Army strength | Attack and Defence rows | they leave out the obsidian edge the fight uses (`panels-army.js`, `strengthOf`; `units/fight.rs`, `might`) |
| Move to… a clan's home | the clan joined on both maps | the army then starved there on both. The panel says `Cut off: its line can't feed it`, never when it starves, nor that the walk home is longer than its pack |
| Forage, Resupply | the pack moved a little | nothing says what the order brought |
| Pack animals | the button reads on | the row stays `none`, with no reason |
| Paint, one warrior | `up to 1 tiles` | the button is live though no tile can be added |
| Signpost… | posted | taken at (-9, 0), which feeds a daughter 0%: the worth shows only after. A refusal shows only in the top line |
| Scout route | built in 2 to 3 turns on both maps | days with no turns, and nothing says what the built route saves |
| End turn | | most alerts are rivals' joins far off: only those stopped 12 of the 23 runs that ended on a new alert |
| Capital | a line in the panel | on 61288 Gold's army stood 4 steps off for turns, then took it at +19. The first alert was the fight that ended the game |
| The button row | | at laptop size the civ's buttons sit under the fold of the panel (`probe/medium-9-red-t327.png`) |
| Salt | 23 went to 0 on medium 9 | nothing says it was used keeping food and paying the army |

`live.sh DIR` in this folder runs the driver's commands from stdin and prints only the lines that changed.

## The gift's rules, run (spec-review; `probe/gift-prototype.diff` on `probe/reach.rs`, readings in `probe/gift-prototype-*.txt`)

Food given a turn over 100 turns, every civ on the AI, main then prototype:

| map, civ | main | prototype | turns it gave |
|---|---|---|---|
| small 61288 Red | 0.03 | 0.21 | 11 |
| small 2 Red | 0.00 | 0.46 | 21 |
| small 2 Blue | 0.00 | 0.04 | 2 |

- The other civs give what they gave: none of them has a settlement by +100. Led and idle, the gift is as on main, but for medium 9 Blue (0.12 to 0.24).
- The turns with a clan to reach fall (small 61288 Red 48 to 16, small 2 Red 35 to 22): a clan given to joins.
- Holding back a scout's whole pack stopped nearly every gift from an idle led civ, so its draw is what `build-1.md` says.
- An army was hungry in 17 army-turns in which its store gave. Each time the store still held 9 to 50 food at the end of the turn: the army had
  marched, or its line carried too little. The gift never took food an army could have had.
- When a gift reaches nobody there is always a market to name: 1 to 8 steps off at the pick, never missing in 100 turns on the eight maps, and the name
  changes 1 to 8 times. At the pick it is no rival's capital market. Medium 9 Red's is (18, -7), 4 steps, 2 clans.
- `relay/specs/551/review-sweep.json.gz` is main's sweep: its Standings at +100 on small 2, small 9 and medium 9 match a fresh run on this branch.
