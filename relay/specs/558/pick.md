# #558 spec-pick

## Version A on its own: good enough

All four rules are settled to the exact thing the check reads. A read main and found its one real
breach: `cli/src/sweep_judge.rs:128` and `sweep_led.rs:139` call `rng::rand(&mut w.rng)` from a
front end. A gives the root fix, `World::roll(draws)` in core, which takes the same draws in the
same place, so no digest moves. A also saw that `engine/AGENTS.md` is at 8179 of 8192 bytes
(confirmed with `wc -c`) and leaves it alone. The brief gives the plantings and `plant.sh`.

One flaw: rule 4.2 banned `&mut w`, and `core/src/inspect.rs:105`–`107` pass
`&mut w.clans.values()…` iterators to a helper. That pattern fires on main. A Haiku build would
find out on its first run, and might then loosen the rule or, worse, exempt the file.

## Version B on its own: not good enough

It reads the rules much as A does and catches the `inspect.rs:105` false hit. It has two faults
a later step would have to redo:
- B says main has no breaches, which is wrong. The sweeps' `rng::rand(&mut w.rng)` breaks B's own
  rule 4.4. The build would find it with no guidance, and its brief lets it "narrow the rule"
  when it can't fix the root.
- Step 4 adds a line to `engine/AGENTS.md`. Only 13 bytes are left, so `check.sh`'s size check
  would fail or the line would be squeezed to fit.

## Extras: significant

A's extra is the breach found and its digest-safe root fix, which is what D2 asks for. B's one
extra is the `inspect.rs:105` warning. It is small, but without it A's 4.2 pattern fails AC1 on
main.

## Chose: both

Landed A whole. From B, the `inspect.rs:105`–`107` false-hit warning went into A's rule 4.2 in
`spec.md` and the 4.2 line of `build-1.md`: the pattern matches the world lent mutably, not
`&mut` on an iterator.
