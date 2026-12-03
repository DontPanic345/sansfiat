# What the scratch rules change on the retro maps

Control is 46b4a51. judge-main.json holds its existing full judge report: 7/7 by centres,
0 panics, 0 digest mismatches; armies kept 14/21, 179 warriors starved, 25 camps lost,
people/control 0.9831. The judge compares two runs *of the same version*. Its mismatch
count does not compare the branch to main.

Spec-review ran the release CLI's watched `digest --size SIZE --seed SEED --turns T`
on the seven maps. T is the pick plus the greater of 200 and the judge's ending age.
trace-main.json.gz preserves the control's entire series. The following scratch changes
are cumulative. Each cell is the **first different absolute turn against the preceding
column**; “same” is equality at every turn. Horizons here are main's. The builds record
their own judge reports, horizons, digests and causes in health.md.

| Map | T | Main digest at T | Fresh walk | Drop fled tile | Hold losing march | Siege stops all own clans' harvest | March wears trail |
|---|---:|---|---:|---:|---:|---:|---:|
| small 2 | 481 | 4a281d778dadfb82 | same | 296 | 296 | same | 282 |
| small 3 | 379 | 9340e4d49adfef20 | same | 186 | same | same | 180 |
| small 6 | 450 | f641d33032c2e25f | same | 280 | same | same | 251 |
| small 9 | 449 | 0726b4cbb4446f5c | same | 290 | 319 | same | 250 |
| medium 8 | 530 | 7354b001c0598bdb | same | same | same | same | 281 |
| medium 9 | 544 | 161d5b6427005d0e | same | same | same | same | 295 |
| large 8 | 609 | dfa64d2c5ab1086d | same | 314 | same | same | 310 |

On large 8, small 3 and small 6 the retreat series differ and then end on identical
digests. Comparing final hashes alone misses the change. On large 8 the first difference
is army #1619's retained territory. On small 9 the march correction leaves #356 at tile
448 on turn 319 where the previous rules took it through to 539. On medium 8 the traffic
correction first adds a warrior's walk to tiles including 213 (627.90105 → 628.90105).
The changes to retreat and to continuing a march happen in the same turn on small 2;
a sweep of both together cannot attribute the second one.

The fresh rule changes no watched digest here. On the ordered small 2 pick in
review-maps.md it changes scout #458's tile at turn 285. Neither the fresh rule nor the
siege fix needs to move a watched score to be real. Do not change AI orders, numbers or a
pin to manufacture a divergence. The normal save compatibility invariant still applies.

## Recording a build checkpoint

Keep the actual compacted judge report and trace beside the ledger, under names for the
rule, e.g. judge-fresh.json.gz and trace-fresh.json.gz. With a release binary built for
the checkpoint, from this directory:

```sh
"$cli" sweep --judge --json > "$tmp/judge.json"
python health-trace.py "$cli" "$tmp/judge.json" trace-main.json.gz trace-fresh.json.gz
gzip -nc "$tmp/judge.json" > judge-fresh.json.gz
```

Use the preceding checkpoint's trace for the next change. Read health and armies from
the two reports, and compare the old/new versions of the differing subject at the same
turn with `inspect --size SIZE --seed SEED --turn T '#ID'` (or a tile). `--diff`
compares two turns within one version. The full sweep need only run once per actual
rule checkpoint. Reuse saved reports and series thereafter.
