# #551 Pack animals and horsemen: spec

**Question.** Do animals that carry widen a civ's ring, and do they move the game? In a sketch on main, yes: the 16
civs that keep pack animals go from 41 ring tiles to 106, every one of them up; conquests before the limit go from 0
to between 1 and 3 of 7; and hungry army-turns outside the capital's ring fall from 31% to between 20% and 27%. Twelve maps nothing
was tuned on agree, and there pack animals alone take claimed tiles taken from 83 to 553 (`probe.md`; the sketch is `probe.diff`).

## What the piece delivers

1. **Pack animals** (`Actor.beasts`, a saved number): the animals an actor keeps to carry. They aren't food: nothing
   eats, trades or levies them, and they eat grass.
2. **`PACK`** (`data/pack.rs`), with its `note`:

   | Number | Value | What it is |
   |---|---|---|
   | `loads` | 2 | loads an animal carries, each its leader's (`Carry.load`) |
   | `each` | 1 | the most animals a person leads |
   | `deep` | 0.5 | how much deeper an animal a person makes a pack, a share of `Carry.pack` |
   | `wear` | 0.1 | the share an army loses a turn: a beast works about ten years |
   | `mount` | 1 | animals a horseman takes from his clan's herd |
   | `spare` | 2 | the least stock a herd must have to give a mount |

   Keeping costs days at the herd's own rate: `beasts ÷ HERD.tend` a turn, off the army's labour before its food.
3. **One rule for carrying.** With `b = min(animals ÷ people, each)`, a person carries `load × (1 + loads × b)`
   and packs `pack × (1 + deep × b)`. `Actor::carry` applies it, so the line, the pack and the pay follow. A clan's
   animals are its herd: `Clan::carry` puts its `stock()` through the same rule, so its festival walk takes fewer walkers.
4. **Putting them on a line.** `Order::Pack { unit, on }`, off by default. On, the army takes animals from the store
   its line ends at, each turn, up to one a person, while the line is open. Off, it sends them back there as food.
   They walk, so bringing them costs no labour.
5. **The ring is an army's.** `Unit::stretch()` is the food a person eats over what he carries, against a bare warrior's. An
   army's ring is the civ's ring with every share times it. The civ's own ring stays a bare warrior's.
6. **Horsemen**, the third `Fighter`: eat 1.5, march 2, and a strength the canvas settles (start: attack 1.25, defence 0.75).
   An army of horsemen alone marches at theirs; any walker in it brings it to a walk. A horseman comes from a clan of the
   civ that keeps a herd and goes to that store's market: one person and one animal of its stock.
7. **`Config.pack`**: on by default. Off is the control: animals carry nothing, and nobody rides.
8. **The planner** puts animals on every army's line, and keeps a party of horsemen beside its foot army.
9. **The store keeps a full pack for every army** (`civs::keep`), not only the civ's first: a horse party is a second.
10. **The page and the text view** show all of it. **The sweep** gains the no-pack control.

## Shape: Easel and Canvas

The piece's own. Carrying, horsemen and the page are settled and ported from a running sketch. What a horseman is
worth, and what the AI does with him, only games show: that is the canvas. A last easel step takes the long readings.

The play step plays **medium 9**, leading Red (civ 590): it herds most, and its ring goes from 41 tiles to 110 by +12.

## Left unsettled

- **Horsemen's strength, and when and with how many riders the AI's party sets out** (build-4). In the sketch, parties that leave at once take
  capitals within 15 turns of the pick. With rule 9, a party that leaves at three passes every reading in watched games on both
  map sets (claimed tiles taken 239 against 178, and 648 against 83). It is too hard on a player who does little: led with two
  warriors and nothing more, 5 of 21 civs lose their capital within 22 turns, against 2 in 60 on main. That is the canvas's problem.
- **How a horseman and a loaded army look on the map** (build-3 draws what its brief fixes; the review looks).

## Decisions the piece left open

1. **Design says the ring is the same for every army and scout of a civ (supply.md, Decided 4).** It can't be, once one
   army has animals and another none. The page draws the selected army's; the civ's own is a bare warrior's.
2. **Pack animals belong to an army, by an order**, not to the civ's store. An army marches with them, and loses them if it falls.
3. **They come from the civ's store**, where the levy already brings animals as food. Animals eaten are animals not carrying.
4. **Mounts come from the clans' herds**, so a civ can't buy horsemen with a store: a clan of its own must herd.
5. **A mixed army marches at a walk.** So a civ that wants speed keeps its horsemen apart.
6. **Pack animals and mounts go home with their people** when an army disbands or surrenders, as animals in the clan's store. The dead's are lost.
7. **A scout takes no animals.** Its reach is its pack (supply.md, Decided 6).
8. **The control turns horsemen off too**: riding is carrying, and off is then exactly main.
9. **The store keeps back a pack for each army.** Main keeps one for the first army only, which starves a second.
10. **AC4 is read outside the capital's ring as a bare warrior has it**, the same ground in both runs. Main reads 30.7% now, not 32%.
11. **AC3's tiles taken are read on the seven retro maps and, beside them, with twelve more.** One setting moves the seven-map count
    anywhere from 62 to 312, and one game that ends early is one game.

**Taken from the open ideas:** "Raise refused with an empty store, though listed as legal". Every raise the text view
lists says the food it takes and what the store holds, and one that can't be made says why.

## What the review runs

- `checks.md`, line by line, on the page at medium 9.
- `judge.md` (build-5), read against `probe.md`. No second sweep unless the review changes a rule.
- The PR's description opens `Closes #551`. #343 is already closed.
