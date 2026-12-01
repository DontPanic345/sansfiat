# #556 the control: M5's throughput

From `relay/retro/m5/ladder.md` (Verdict, "By role", M4 against M5).

| | M5 |
|---|---|
| Steps run | 115: whole 9, spec 15, spec-review 15, build 45, review 22, play 8, check 1 |
| Weekly points | 135 by step, at least 156 by the window's range |
| Steps per weekly point | 0.74 by range (0.85 by step) |
| Steps a full week's line allows (95 points) | about **70** by range (81 by step), all on Claude |
| Calendar | 12 Nov 09:27 to 24 Nov 14:38, 12.2 days: 66 steps a calendar week, with 58% of the hours waiting on the owner |
| Send-backs | reviews that said `merge: false` or gave no verdict: X once, K three times |

**The measure, for the M6 retro.** Throughput is steps a week's line allows across both
vendors: for each vendor, its steps ÷ its weekly points × 95, summed. Claude's alone is the
control's footing (about 70). A **send-back** is a review whose verdict is `merge: false`, and
every step its piece runs after it; those steps are taken off the vendor that ran most of the
List $ the review judged (the review's `judged` field), so net throughput is steps a week less
send-back steps, read per vendor. Each step's block carries `vendor`, `ran` (the vendor's model
and effort), its weekly points on that vendor, and a review's `merge`, `judged` and `sameVendor`,
which is all the retro needs.

The piece itself can't move the number before it merges: no session holds a Codex sign-in, and
the crew that runs this piece is main's. The first reading is the owner's §6.9 step 5, a piece
pinned to Codex; the M6 retro's relay angle reads the rest.
