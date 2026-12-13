# Two places to play

Measured on relay/639 at 0bebbea, identical to origin/relay/639-base. The game starts from fe5fe53. These are observations of the old rules.

| Small map | Action | Observed result |
|---|---|---|
| Seed 2, Red #453, turn 281 | Lead Red and click tile 307, hills at (−3, −5) | Clan #429 is selected. Its civ is null. Red shows 21.5%, Blue 21.2%, Gold 8.4%. The clan has 6.2 people and trades at market #105. |
| Same turn | Click the Red chip, Claim (P), then tile 307 | The page gives clan #429 civ 453 and Red 22.3%. No turn passes. |
| Same pick in text | Send the advertised “the claim in reach” order (existing 43 tiles plus 307) | Red goes from 27 clans with 163.5 people to 28 with 169.8. Feed says “Clan 429 joins Red: its home is on Red's land”. No army stands there. Raise one warrior is legal at the pick. |
| Seed 6, Red #410, turn 250 | Give only end orders | Blue takes Red's capital (tile 472) at +4. This is an early pressure window. Select Blue, watch, or defend Red's capital to keep a led game running. A capital fall alone does not demonstrate defence of a clan. |

To reproduce the first two rows from engine, build-web.sh then use www/play/live.mjs start with the small 2 query, followed by lead Red, click 307, inspect '#429', button Red, button 'Claim (P)', click 307 and inspect '#429'. The probe used the same clicks through www/play.mjs. For the text rows use target/release/sansfiat play --game with a fresh temporary path, --size small --seed 2 (or 6) --civ 1. The control observes the same ID immediately before and after the order. Start the post-change game fresh because the rules change the replay version. The pick still comes from the same pre-game, but founding allegiances and later residents must be read again.
