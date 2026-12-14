# #638 readings on the base (fe5fe53), taken by the spec

Binary: `cargo build --release -p sansfiat` on `relay/638`, before any change.

## Clan changes after the pick, all on the AI, 200 turns past the pick

`sansfiat run --seed N --size S --turns PICK+200 --events-json`, events counted by kind and `by` after
the first `clanJoined` (about the pick; a rough cut, read as the order of size). This is the motion
the claim made, which the piece hands to armies: the canvas's target order of size.

| map | joined by land | left by land | joined by gift / trade | claims taken | capitals fell |
|---|---|---|---|---|---|
| small 2 | 30 | 8 | 1 / 1 | 14 | 1 |
| small 3 | 54 | 3 | 0 / 0 | 5 | 1 |
| small 6 | 28 | 4 | 0 / 6 | 3 | 2 |
| small 9 | 45 | 1 | 5 / 0 | 5 | 0 |
| medium 8 | 19 | 0 | 0 / 0 | 0 | 0 |
| medium 9 | 35 | 0 | 1 / 0 | 0 | 0 |
| large 8 | 41 | 2 | 0 / 2 | 6 | 1 |

Leaning moves 1 to 6 clans a game. Nearly all of the game's clan motion is the claim.

## The pick: what the founding claim brings

`sansfiat play --game F --seed N --size S --civ 1` at the pick, its clans line, on the base and with
`leaning::land(w, true)` at founding switched off (a temporary patch, reverted). Standing at the pick
is the same both ways (the `land` part counted the unjoined clans), but the led civ's clans:

| map, civ 1 | clans at the pick | without the founding land join |
|---|---|---|
| small 2 Red | 27 (163.5 people) | 15 (97.7) |
| small 3 Red | — | 10 (45.9) |
| small 6 Red | — | 7 (42.6) |
| small 9 Red | — | 11 (57.7) |
| medium 8 Red | — | 9 (51.2) |
| medium 9 Red | — | 5 (28.8) |
| large 8 Red | — | 8 (52.2) |

So dropping the founding join would cut a civ's clans at the pick by about 40% and, with the `land`
part gone, its Standing with them. The spec keeps founding's join (founding.md Decided 3; spec D-3).

Standing at the pick on the base (civ: share): small 2 Red 21.5, Blue 21.2, Gold 8.4; small 3 Red
13.7, Blue 6.4, Gold 5.4; small 6 Red 11.5, Gold 10.0, Blue 9.6; small 9 Gold 13.6, Red 9.9, Blue 6.3;
medium 8 Red 5.9, Gold 4.2, Blue 3.8; medium 9 Red 7.6, Gold 5.1, Blue 5.1; large 8 Blue 4.3, Gold
2.6, Red 2.6. With the founding join kept, these hold after the piece.

A whole small game of 200 turns past the pick runs in about 2 s on the runner.
