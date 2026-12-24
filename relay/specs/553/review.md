# #553 review

Verdict: merge. All nine owner lines met. `origin/main` had not moved.

## Fixed

- **A feast was named long after it ended.** `Market.feast` and `Market.usual` fade by a share a turn and never reach 0, but a clan's reason said "went to
  the feast" for any feast above 0, and the reason "the beer ran short" and the text view's "its clans miss the beer and may leave" held for any
  shortfall above 0. On small 304 to 331, 803 of 12232 moves to a "feast" were to cups under 1% full, and 1464 of 5706 market-turns "missing" the beer were
  worth under a day. Now `beer::held` and `beer::missed` ask for a day or more (`FEAST.felt`), and the clan, festival and civ panels read the same
  number. Words only: `run --events-json` to turn 470 is byte for byte the same on small 9, small 2, medium 8 and small 305, so every sweep stands.

## Checked

- The diff, read whole. Every market clears each turn, empty ones too, so a feast and its habit fade at a market nobody visits.
- Small 9 as Gold on the page: feast at +1 with 3.9 beer, 14 clans at +4, the Feast rows on the civ and the festival, clan 231 "went to the feast at (-6, 10):
  worth 27.8 to it".
- Main's sweep and what a feast is worth to its host: `judge.md`.
- `engine/check.sh` passes.

## Rules in the diff the owner may want to know

- `FEAST.miss` and `FEAST.habit`: clans get used to beer and leave when it runs short (build-3; not in the piece).
- `FEAST.home`: a home weighs its festival's feast, which changes `farming.md`, Decided 4.
- Build-3's bound of half a point more starving is over on two of QA's four fresh map sets (+0.54, +0.59). No check enforces it.
- Both of QA's asks are on the ideas issue: a host that runs dry, and the people a feast costs.
