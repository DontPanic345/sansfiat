# #546 judge

`sansfiat judge --compare judge-main.json judge-wear.json` (main at 46b4a51 against the branch at
build-3; no engine change since). No floor was swept, so no move is called past the drift. The
piece's question is none: the verdict is **not shown**, and health is the score asked.

| Score | Main | Branch |
|---|---|---|
| Standing: top at 200 | 0.2771 | 0.2572 |
| Standing: aligned at 200 | 0.4061 | 0.4049 |
| Doubt: lead changes | 14 | 9 |
| Doubt: swings | 21 | 14 |
| Doubt: spread at 200 | 0.2609 | 0.2172 |
| Decisions: AI orders per 100 | 56.7 | 66.6 |
| Motion: people changed | 2381.6 | 1975.5 |
| Motion: claims taken | 89 | 56 |
| Motion: land changed | 836 | 703 |
| Health: pre-games by centres | 7/7 | 7/7 |
| Health: panics, digest mismatches | 0, 0 | 0, 0 |
| Armies: camps kept / lost of 21 | 14 / 25 | 16 / 27 |
| Armies: people vs control | 0.9831 | 0.9857 |

Where each change parts the digests is `health.md`.
