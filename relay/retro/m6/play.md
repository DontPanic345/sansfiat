# M6 play check

Verdict: one map played (small 2, civ 1, 101 turns past the pick at 281); medium 8 and small 6 were not played. Standing 21.5% at the pick, 37.7% at the end (rank 1), against 33.2% (rank 1) with every civ on the AI and 26.4% (rank 2) idle. Files: `play/small-2.json`, `play/small-2.lines.jsonl`.

## small 2

Judge Standing: game 37.7% / AI control 33.2% / idle 26.4%. Lead changes 0 / 2, swings 0 / 2. Clans changed 58 / 60, land 71 / 53 tiles claimed. 26 orders (claim 21, forage 1, raise 1, route 1, setGift 1, zone 1), 80 of 101 turns with none, longest run 4. 0 refused. Fight: 0 people fallen, 0 tiles taken in the game (control 6.75 / 2).

The lead came from the claim: 21 claims, each adding the one clan in reach. Gift, army and scout moved nothing. The player never lost ground; Blue held 25 to 27% throughout.

## Findings (all `ask`)

- **no result**, gift, turns 281-382: gift 10 posted 50 food a turn and "gave 0.0" for all 101 turns; every unaligned clan in reach traded at another market ("your gift doesn't reach it"). Joins all came from claims. Repro: `play/small-2.lines.jsonl`, the `setGift` line and every view after.
- **no result**, army, turns 289-382: the one army (484, 2 warriors) sat at the capital with `forage` and a zone on 167; the view showed no change from either. No pillage order was listed at any point; Blue's capital is 11+ tiles away. Repro: lines file, `forage` and `zone` lines, turn 312.
- **no result**, scout: `route` 166 to 167 built a route ("2.7 days, 0 tiles to search") and the scout stayed idle at its capital for 100 turns. Repro: lines file, the `route` line, turn 289.
- **reason**, fight line: Gold's capital fell to Blue at turn 326 (`why 455`: "its capital fell to Blue's army: no army of its own stood on it") and Gold went from 10.5% to 0.0%, yet the judge's fight line reports 0 tiles taken and 0 people fallen for the game. A player cannot tell from the judge or the fight counts that a civ was taken. Repro: `sansfiat judge play/small-2.json`, turns 321-331; `why 455` on a copy.
- **idle**, turns 281-382: 80 of 101 turns had no order, with Standing rising, which is right, but the store held 40 to 50 food unused and nothing offered a use for it. Same shape as M4's idle finding. Repro: lines file, any `end 5` run after turn 300.
- **no choice**, claim: each turn the view offered one "claim in reach" adding one clan, and taking it was always right; the player's decision was only when to end. Repro: lines file, turns 289-377.

## For other angles

| idea | source | value | cost | take |
|---|---|---|---|---|
| Let a gift reach clans that trade elsewhere, or say what would | gift finding | high | medium | try |
| Count a fallen capital in the fight line | reason finding | medium | low | take |
| Give idle food and armies a visible use when no rival is in reach | idle, army findings | medium | medium | later |
| Play medium 8 and small 6 | this check | medium | one session | later |
