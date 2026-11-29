# M6 play check

Verdict: three maps played as civ 3 (Gold), 100 turns past the pick each: small 2, small 6, medium 8. Gold's Standing against the AI control and the idle control:

| map | pick | end (+100) | AI control | idle |
|---|---|---|---|---|
| small 2 | 8.4% rank 3 | 16.4% rank 3 (Red 34.4, Blue 30.5) | 12.7% rank 2 | 7.5% rank 3 |
| small 6 | 18.4% rank 2 at +19 (Blue out at +3) | 30.0% rank 1 | 0.0% (capital falls at +49) | 8.9% rank 2 |
| medium 8 | 4.2% rank 3 | 14.4% rank 2 (Red 15.2) | 8.2% rank 2 | 6.8% rank 2 |

The led player beats the idle civ by 8.9, 21 and 7.6 points and the AI control on all three. One lever carries every game: claiming land. Each claim brings the clan on it at once. The gift reached no clan on any map for the whole 100 turns. Files: `play/<size>-<seed>.json`, `.lines.jsonl`, `.judge.txt`.

## small 2 (civ 3)

Judge: game 16.4% / control 12.7% / idle 7.5%. Lead changes 2 / 2, spread 0.180 / 0.333. Clans changed 40 / 60, clans left 20 / 7. 39 orders (26 claims), 76 turns with none, 1 refused. Standing fell from 12.7% (+51) to 11.2% (+60) and 11.6% at +61 while clans joined: 6 of 24 clans stood off my land. A 3-warrior army sent 4 tiles up the land (turns 303-322) was cut off, lost 2 warriors to hunger and was disbanded; they rejoin their clan, so no people were lost.

## small 6 (civ 3)

Judge: game 30.0% / control 0.0% (conquest +49) / idle 8.9%. Red took Blue's capital on turn 253 (3 turns past the pick); Blue stood at 0.0% for the rest of the game. 28 orders (22 claims), 78 turns with none. The store sat at its 50 cap from +7 to +19 while the levy posted 55 and went nowhere. In the AI control the led civ's own capital falls at +49, with no army on it.

## medium 8 (civ 3)

Judge: game 14.4% / control 8.2% / idle 6.8%. 25 orders (22 claims), 80 of 102 turns with none, no fight at all. Store 0.6 for most of the game: the levy never built a store, so the second army was raised only at +38. The first warrior and the scout both left the view by +23 with no line saying so; `why 749` prints "no reasons".

## Findings (all `ask`)

- **no result**, gift, all three maps: the view says "gift ... reaches no clan at your market" for 100 turns on every map, and `setGift` of 2, 8, 20 and 0 changed no clan, no "gave" figure and no `why`. Repro: `play/small-6.lines.jsonl` turns 312-317 (gift 20); `play/small-2.lines.jsonl` turn 295 (gift 8).
- **no choice**, land: every claim order the view offered was taken; the claim in reach was the only decision for 76 to 80 of 100 turns on each map, and `end 5` was the other. Repro: any of the three lines files.
- **idle**, small 6 turns 257-269: the store sat at 50 (a cap) with nothing in the view saying so or what to spend it on besides a raise. Repro: `play/small-6.lines.jsonl`, turns 257-269.
- **no result**, army, small 2 turns 303-322: a 3-warrior army moved 4 tiles from its capital showed "carries 3.9 food a turn" then 1.7, 0.9, and "cut off, hungry 3 turns"; nothing warned before the end-4 that starved it. Repro: `play/small-2.lines.jsonl` turns 303-322.
- **no result**, small 2 turns 342-347: 6 of 24 clans stay "off your land" while the claim brings clans in; the view gives no reason on the clans line and no tile count a guard holds. Repro: `play/small-2.lines.jsonl` turn 342, `why` on clan 578.
- **no result**, medium 8 turns 280-303: the first warrior (army count "-0.0") and the scout vanished; `why 749` says "no reasons"; the capital stood unguarded with Red's army 18 to 25 steps off. Repro: `play/medium-8.lines.jsonl` turn 280-318, `why 749`.
- **no result**, pillage and scout: no pillage order was ever listed on any map (no rival tile in reach), and a scout route to an adjacent tile stayed "searching" at the capital on small 2. Repro: `play/small-2.lines.jsonl` turns 303-306.
- **idle**, small 6 control: with every civ on the AI, the led civ's capital falls at +49 (`end ... conquest +49`) while the player, with armies at the capital, held it. The AI has no capital guard. Repro: `play/small-6.judge.txt`, last lines.

## For other angles

| idea | source | value | cost | take |
|---|---|---|---|---|
| Say what a gift reaches, or drop the lever on a map where no clan is at the market | gift finding, three maps | high | low | take |
| Warn when an army's line carries less than its need | small 2 army finding | medium | low | try |
| A line when a unit leaves the view | medium 8 finding | medium | low | try |
| Show the store cap and what is wasted above it | small 6 idle | medium | low | try |
| Guard the AI's capital with its first raise | small 6 control | high | low | try |
