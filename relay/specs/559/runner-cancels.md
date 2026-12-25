# Build 3: the shard 14 and 15 cancellations

Range 0 to 47 of 512 stops at exit 2. Every identity still outstanding in the range is in shard 14 or 15
(34 identities: 14, 15, 526, 527, 1038, 1039, … 8206, 8207), and each has three attempts with no row, so
`next_request` refuses to submit a wave that holds them. No record, test or limit was changed.

## The three attempts

Shards 14 and 15 are in the same 16-shard group as the rest of 0 to 15, so the group's wave can't go without them.

| Request | Run | Shard job | Runner | Started | Ended | Measured | Ended by |
|---|---|---|---|---|---|---|---|
| `main-20261222071107-b45344` | 50997549666 | 14, 15 | none | | | 0 | no artifact for either shard in the run (cause not checked) |
| `main-20261222082035-0279de` | 51009448756 | 15 | GitHub Actions 1000009085 | 08:20:57 | 08:40:54 | 2 | runner shutdown |
| | | 14 | GitHub Actions 1000009084 | 08:20:58 | 08:43:52 | 2 | runner shutdown |
| `main-20261222090002-f40279` | 51016793241 | 14 | GitHub Actions 1000009087 | 09:00:25 | 09:32:12 | 7 | runner shutdown |
| | | 15 | GitHub Actions 1000009088 | 09:00:24 | 09:20:15 | 7 | runner shutdown |

Shard 8 in run 51009448756 (GitHub Actions 1000009083) ran to its end on its own runner: 17 measured, uploaded,
collected. Shards 2 to 13 of run 50997549666 ran to the end too.

## What the logs say

Each cancelled job's log ends at the same three lines:

```
ERROR interrupted
##[error]The runner has received a shutdown signal. This can happen when the runner service is stopped, or a manually started runner is canceled.
ERROR scenario execution internal error err=interrupted phase=Test
##[error]The operation was canceled.
```

The step was in the middle of a mutant's test phase each time. The mutant in progress was not the same across
attempts: in 0279de shard 14 was on its third identity, in f40279 shard 14 on its eighth (3598), shard 15 on
its eighth (3599). No code error, panic, OOM message or nextest failure appears before the cut. Neither job
reached the 125-minute deadline or the 150-minute job timeout (31 m 47 s and 19 m 51 s at most).

Because the job was cancelled, its upload step was skipped (`if: always()` does not run after a cancel from
the runner), so the rows measured before the cut were never collected. `collect` saw no artifact for those
jobs, but `attempts_of` still counted every identity in their request as an attempt.

## Why this is blocked

- `campaign.py` counts an attempt for every identity of a submitted request whose run is collected, whether
  or not the job uploaded anything. Three runner shutdowns therefore look like three failed measurements.
- The attempt limit (`ATTEMPTS = 3`) exists to stop an identity that keeps failing from looping forever. These
  cuts don't say anything about the identity: the runner was taken away, the mutants before it measured fine,
  and the next attempt on another runner got further.
- Retrying under the current rule is refused by design. Retrying by hand, or raising `ATTEMPTS`, would bypass
  the guard without a decision. Neither was done.

## Options (for the owner)

1. **Recommended:** a job the runner shut down (its log has the shutdown line and it uploaded no artifact)
   doesn't count as an attempt on its identities, but each identity keeps a cap of **6** such cuts, so a
   mutant that really takes its runner down still faults. Changes `attempts_of` and needs a test in
   `test_campaign.py` on a made-up job.
2. Raise `ATTEMPTS` to 5 for this range only. Quickest; it doesn't tell a runner loss from a mutant that
   fails every time, so a deterministic killer costs five runs before it faults.
3. Upload the artifacts when a job is cancelled (`if: always()` is already there, so the step would need
   `if: ${{ !cancelled() }}` replaced by a cancel-safe upload) and keep the rule as it is. Doesn't help the
   two cuts already spent: those rows are lost, not just unseen.

Option 1 is the one I would take. The next step, build-4, is shards 48 onward: it doesn't include 14 or 15, so
it can run while this is settled, but it doesn't finish build-3's range.

## Not done

- No record edited, no identity dropped, no test changed, `ATTEMPTS` not raised, no manual request outside
  `campaign.py`.
- The cancelled runs' rows are not in `mutants/main/`. Shards 14 and 15 stay outstanding.
