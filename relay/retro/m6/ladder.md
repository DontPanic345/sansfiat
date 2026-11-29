# M6 retro: the ladder

## Verdict

M6 ran no pieces, so there is no ladder to read back. The milestone held two pieces, Herds #342
and Pack animals and horsemen #343. The owner closed both as not planned at 10:56 on 29 Nov,
"Replaced by M6's piece H (#518)" and "piece K (#518)". #518 is the M5 retro's PR. It proposes
M6 and is still open and unmerged. With the milestone empty, the crew opened its retro at once,
and opened it twice (#521 and #522, three seconds apart).

Every step since the M5 ladder angle is already in `relay/retro/m5/ladder.md`, on #518's branch
(`relay/494`). That file covers 114 step issues, #344 to #510, the map-art pieces #439 to #446
and the fixes piece #350 among them. After it, the steps are:

| Step | Issue | Model | Effort | List $ | Min | 5h | wk | Ctx |
|---|---|---|---|---|---|---|---|---|
| #494's angles, retro and proposal | #511 to #517 | | | | | | | |
| #521 check | #524 | sonnet | medium | 0.89 | 11.1 | 11 | 1 | 9% |
| #521 ladder (this one) | #525 | opus | medium | unread | | | | |

- #494's steps are the M5 retro. Their figures go to M5's own count, and the M5 relay angle has
  them. They are not M6 work.
- #519 (QA tooling, PR #520) was the owner's own chore, merged at 11:02. It has no step block.
- The check played `main`, which is M5, its fixes and the map art. It doesn't measure M6 work:
  there is none.

No model, effort, points, size line, brief or `steps.json` exists for M6. Nothing can be checked
against what a build did.

## What this means for the retro

The retro's later steps would read back an empty milestone and propose M7 while M6's own
proposal (#518) waits to be merged. That M7 would be written against the M5 retro's plan,
before any of it has run. The step blocks here for the owner to choose:

1. Close #521 and #522 as premature, merge #518, and let the crew open M6's pieces. M6's retro
   runs when they are built.
2. Or go on: the retro reads back `main` as it stands. The ladder has nothing new past
   `relay/retro/m5/ladder.md`.

The next text of the ladder is drafted in `relay/retro/m5/ladder.md` (its §9) and taken or
changed by #518's `m6-relay.md`. This angle has nothing to add to it.

## For other angles

- **relay**: closing a milestone's last open pieces as not planned starts its retro, even when
  nothing in it was built. The crew opened that retro twice (#521, #522). A retro should start
  only when at least one of the milestone's pieces has merged, and only once per milestone.
- **retro and proposal**: there are no M6 figures. #518's m6-relay.md is the current plan.

## Ideas

| Idea | Source | Value | Cost | Call |
|---|---|---|---|---|
| The crew starts a milestone's retro only when at least one of its pieces merged, and only once per milestone | #342 and #343 closed not planned at 10:56; #521 and #522 opened at 10:56:50 and 10:56:53 | medium | small | take |
