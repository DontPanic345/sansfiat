# Played through the text view (seed 2, small, Red, civ 1)

`sansfiat play --game g.json --seed 2 --size small --civ 1`, then lines `raise 3`, `move 459 -> 97`, `end 3`,
`move 459 -> 98`, `end 3`. A player who knows only the text view reads the new "clans not yours" lines and the
reach line ("an army can win an unaligned clan 49 ... raise one and march it there, one turn there").

`sansfiat judge g.json` after the eight turns:

- led civ 453 Standing at +8: **16.4% (rank 1)** in the game, 15.4% (rank 1) with every civ on the AI, 14.7% (rank 2) idle.
- Red began at 12.9% (rank 1), Blue 12.5%. Two clans won by standing on their homes took Red to 15.3%, then 16.4%.
- player orders 3 (raise 1, move 2); 0 refused.

## The AI in games (run --events-json, 450 turns, small)

| seed | clanJoined | by army | by gift | by trade | clanFreed | capitalFell |
|---|---|---|---|---|---|---|
| 1 | 34 | 21 | 3 | 10 | 0 | 0 |
| 2 | 52 | 51 | 1 | 0 | 21 | 2 |
| 3 | 12 | 9 | 3 | 0 | 3 | 1 |

The planner wins unaligned clans and takes rivals' (21 freed on seed 2).
