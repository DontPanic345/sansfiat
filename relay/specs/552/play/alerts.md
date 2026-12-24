# Alerts in both games (AC3)

Read from the `.live.jsonl` files by `count.py`: every feed line the page marked as an alert, once each.

| Kind | small 61288 | medium 9 | Whose, by the table (`alert_key`) |
|---|---|---|---|
| CampCutOff | 14 | 13 | mine, the loser |
| CampHungry / ScoutHungry | 13 | 14 | mine, the loser |
| ClanFreed | 19 | 0 | mine, the loser |
| ClaimTaken / SettlementTaken | 15 | 0 | mine, the loser |
| Skirmish | 11 | 0 | either side is mine |
| PeopleLeft | 4 | 6 | mine; no longer an alert |
| CapitalThreatened | 7 | 0 | mine |
| WarriorsStarved | 1 | 6 | mine, the loser |
| ArmySurrendered | 4 | 0 | mine, the loser |
| Retreated | 4 | 0 | mine, the loser |
| ClanLeft | 3 | 0 | mine, the loser |
| ScoutKilled | 1 | 0 | mine, the loser |

**No alert in either game is a rival's gain elsewhere, or the led civ's own gain.** Each `ClanFreed` alert is a clan freed *from* the led civ,
and each `ClaimTaken` its land. A clan the led civ frees or wins is an ordinary feed line.

The table is `build-1.md`'s with two changes this step makes:

- `CapitalThreatened` is new. Red's army stood two turns from Gold's capital with nobody on it and the page said nothing. The
  alert came on 5 turns of small (t233, t246, t293, t303, t323; the 7 above count two of them in their old wording too); at t237, t247 and t305 it is the reason the notes give for a raise at home.
- `PeopleLeft` is feed only. It came every few turns, names no clan and no cause, and nothing the player does answers it. The rows
  above are from before the change.

Still a nuisance: `CampCutOff` comes on almost every planned march past the line's reach, when the pack lasts the way there. The panel gives
the pack's turns; the alert doesn't. It is left: whether an army that means to live off its pack is in trouble is a rule's question.

## Small 2 as Red (the review's play)

104 alerts in 82 turns, all Red's own: hungry 42, cut off 30, starved 20, surrendered 5, fights 3, freed 2, retreated 1, capital threatened 1. The one capital
alert (t328) was right and was answered by a raise. Hunger and a cut line are 72 of them, and most are marches meant to outrun their food.
