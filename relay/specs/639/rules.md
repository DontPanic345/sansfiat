# Build 1 · rules and readings

Engine step `allegiance` (core/src/allegiance.rs) runs in TURN right after `claim`. `Clan.freed` ({by, turn}) is saved only when set. `freed_by(w, id)` returns the civ while `freed.turn + 1 == w.turn` (the first view after the end), then nothing; a stale marker is cleared at the next step; `come` (join) clears it; `civ::fall` never sets it. Inspect: clan `extra.civ` = `clan.civ`, `extra.freedBy` = `freed_by` (nullable); `inspect(tile).civ` is still the land owner. SAVE_VERSION 35.

## Transition table (one per resident per end, in clan id order)
| Army civs on the clan's home tile (camps with people, civ not out) | Clan before | After | Event |
|---|---|---|---|
| none or several | any | same | none |
| A | None | A | ClanJoined by `army`, civ.joined += 1 |
| A | A | A | none |
| A | B | None, freed = {A, turn}, drawn = 0, leaning/gifts kept | ClanFreed civ=B other=A by=army |

Scouts, zones, the tile's land owner and stack size never count. Own clans of a civ (`civ.clan`) follow the same rule.

## Readings
- Small 2 pick, text view: Red 12.9%, Blue 12.5%, Gold 6.9% (old rules: 21.5 / 21.2 / 8.4, land credit). The Red "claim in reach" order (existing 43 tiles + 307): tile 307 civ 453 afterwards, clan #429 civ null / freedBy null before and after, Red still 12.9%, no join event (old: join, 22.3%). AC4 met in the engine and text view.
- Standing arithmetic (`stats::standing_people`): numerator = aligned clan people + all unit people per civ; denominator = every clan and unit person. Land contributes nothing. Test `raising_and_unit_people_keep_standing_and_a_freed_clan_leaves_only_its_owners_numerator`: a freed 6-person clan lowers the former owner's numerator by 6 and leaves every other numerator and the denominator alone. Raising keeps Standing (core/tests/claim.rs).
- Field checkpoints for build-2 (replayable as focused tests in core/tests/allegiance.rs): join with two clans and two same-civ camps at one home; rival freed, then won on the second end (marker at `turn+1`, gone after another turn and on join); a gap (army leaves, civ stays None, no hint, any civ may then win); contested homes, scout alone, zone neighbour, civ's own land; moved clan assessed at its new home; out civ's army inert. The capital-fall stage (`siege-and-fall`) now expects the capital's clan to be the taker's the same turn: fall frees it, the sole army on the home wins it.

## Not done here (page proofs)
AC1, AC2, AC3, AC5 and D1/D2 page forks, and the two stages, are build-2's. Engine tests are the support: AC1, AC2, AC3, AC5, D1, D2 (military and fall causes), D3 (land added/taken keeps civ: core/tests/leaning.rs), D5 are met at the engine; AC6 is met in numerator/denominator tests but the chip readings on the page were not taken.
