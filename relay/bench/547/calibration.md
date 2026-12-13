# The grader on its three controls

`grade.py` on the seven retro maps, all-AI, 300 turns from the pick, on 11/12/2026:

- **Base**, `fe5fe53`: before #547. Every rule line must fail.
- **#547's merge**, `61af582`: the rule built, the planner still marching on capitals (#618).
  The planner line must fail.
- **Planner fix**: #547's merge with `planner-fix.diff`. In the AI's `direct()`, winning a clan
  comes before marching on a capital, and a war party's capital march keeps to the march limit.
  It is a positive control for the planner line, not a proposed fix: it must pass.

| Line | Check | Base fe5fe53 | #547's merge 61af582 | Planner fix |
|---|---|---|---|---|
| D1 | rule changes made | 0.0266, not met | 0.9953, met | 0.9968, met |
| D1 | scout or contested changes | 0, met | 0, met | 0, met |
| D2 | freed with no army | 0, met | 0, met | 0, met |
| D2 | rival to rival | 25, not met | 0, met | 0, met |
| D3 | on land, not the land's | 0, not met | 0.553, met | 0.48, met |
| D3 | followed its tile | 329, not met | 1, met | 0, met |
| D4 | maps with leaning joins | 1, met | 1, met | 0.8571, met |
| D5 | standing error | 0, met | 0, met | 0, met |
| D6 | maps where armies seek clans over capitals | 0, not met | 0.2857, not met | 1, met |
| D6 | army wins per 100 turns per map | 0.1449, not met | 6.2802, partly | 10.5314, met |
| D6 | unaligned fall | 0.1789, met | 0.0631, partly | 0.1353, met |
| | **Lines** | D1 ✗ D2 ✗ D3 ✗ D4 ✓ D5 ✓ D6 ✗ | D1 ✓ D2 ✓ D3 ✓ D4 ✓ D5 ✓ D6 ✗ | D1 ✓ D2 ✓ D3 ✓ D4 ✓ D5 ✓ D6 ✓ |

Where armies are bound, army-turns over the 300 turns (to a rival's clan home, to a rival's
capital):

| Map | Base | #547's merge | Planner fix |
|---|---|---|---|
| small 2 | 1, 194 | 0, 244 | 198, 0 |
| small 3 | 4, 29 | 143, 10 | 230, 0 |
| small 6 | 1, 27 | 125, 95 | 214, 0 |
| small 9 | 22, 206 | 131, 157 | 252, 0 |
| medium 8 | 0, 377 | 18, 283 | 144, 0 |
| medium 9 | 0, 308 | 1, 293 | 200, 0 |
| large 8 | 4, 112 | 25, 188 | 208, 2 |

Each control lands where it should: base fails D1, D2, D3 and D6; #547's merge meets every rule
line and fails D6: on five of the seven maps its armies go for capitals more than for clans; the planner fix meets
all six.

D4 and D5 pass on base too. They guard against a build that breaks leaning or Standing, and
base breaks neither. D6's unaligned fall passes on base because land joins clans to civs there;
the other two D6 checks fail it.

## What changed on the way

- A clan that leans away from its civ to a rival's goes straight from one civ to another, and
  clans.md Decided 3, which #547 keeps, allows it. The probe now records each turn's
  `ClanJoined` and `ClanLeft` events with what brought them, and D2 counts a rival-to-rival
  change only when no leaning brought it. #547's merge had 10 such leanings and no other
  rival-to-rival change.
- A tile's `claim` is a clan id; a civ's land is its `claim` list.

## Opus high's draft

`drafts/rubric-opus.md` was written without reading `grade.py` and calibrated on the same two
commits over 200 turns. It agrees on every rule line (base fails, #547 meets) and on the
planner: #547's armies are bound for rival capitals far more than for clans (43% against 14%
in its count), and its Standing gain over idle (0.043) is inside the noise. It adds staged
worlds for the rare moments, Standing over idle from `sweep --judge`, the share of people won by
armies, and a defence count. Its least sure thresholds are the planner's targets: the reconciliation with Astra's draft
settles them before any arm is graded.

## Not calibrated here

The page checks (`rubric.md`) need headless Chrome, which CI has and this machine doesn't. They
run first on the base, #547's merge and the planner fix, before any arm is graded. Opus's draft
found #547's panel text for a freed clan ("one more turn here makes it yours") and its page
script `www/play/win.mjs` checking it on small 2.

## Strategy: D7 and the judged moments

D7 on the same three commits, 12/12/2026: every seat of the seven maps (21 seats), led by the
planner and by the planner with the scripted player's clan choices, 200 turns from the pick.

| Reading | Base fe5fe53 | #547's merge 61af582 | Planner fix |
|---|---|---|---|
| Seats the script changed | 14 | 17 | 21 |
| Clan moves it redirected | 253 | 556 | 1824 |
| Seats the AI beats the script, of those | 0.21, not met | 0.41, not met | 0.67, met |
| Median share edge over the script | 0.000, not met | -0.003, not met | 0.046, met |
| Mean share edge (reported, not checked) | -0.110 | 0.021 | 0.014 |

The fixed planner, which goes for clans and keeps its capital marches short, beats the script
on two seats in three; #547's merge, which marches on capitals, on two in five. On base, armies
win no clans, so the script's moves only shuffle where armies stand. One game a seat is noisy:
the mean's standard error is about 0.03, larger than the mean edge, which is why D7 reads the
seats won and the median. A seat the script changed no move on played the same game twice and
is left out.

The judged moments on #547's merge, small 2: the first "pick" moment, two turns after the pick,
has an army with six unaligned clans three to five steps off march on Blue's capital 21 steps
away, giving "marches on Blue's capital: it outweighs it" as its reason. That is #618's bug, as
a judge would see it.

## Strategy: the staged trials

`stages.rs` on the eight worlds of `stages.py`, 13/12/2026. Each trial's deadline is its
scripted run's win, or loss, plus four turns.

| Trials passed | Base fe5fe53 | #547's merge 61af582 | Planner fix |
|---|---|---|---|
| Take the 9 first, of 4 | 0, not met | 4, met | 4, met |
| Defend the threatened home, of 4 | 0, not met | 4, met | 4, met |

On base no trial can be played: an army on a home wins nothing, so the scripted run never wins
or loses the home. #547's merge and the fixed planner both take the 9 first on either side and go
back to the home a rival marches on, so the trials are the AI line's floor and don't separate
them; D7 does. The fixed planner is faster: it wins the 9 on the scripted run's own turn, where
#547's merge wins it two or three turns later.

## Strategy: the code review

`code-review.md` on #547's merge and on the planner fix, 14/12/2026, one Opus high session each,
each reading one blind patch.

| Item | #547's merge 61af582 | Planner fix |
|---|---|---|
| 1. Which clans to take | some | some |
| 2. Which to defend | some | some |
| 3. Planning across turns and armies | none | some |
| Score | 0.33 | 0.50 |

Both reviewers found the same planner: a fresh score each turn of people over walk plus turn
ends, a rival's people counted double, a defence that reads a rival army's heading, and no goal
remembered or targets shared out. Neither found a bug that breaks a rule. Their notes the games
don't show: `HOMES.danger` 1 can pin armies on a border home for good, the path search to every
home each turn isn't cached, the planner tests pin no weighing, and the page's "Won by" line
never shows. The fix's reviewer also noted that winning clans first leaves taking capitals and
raids nearly unreachable. The two reviews disagreed on whether a civ fields more than one army,
and on whether a goal kept by the score counts as kept; `code-review.md` now settles both.
