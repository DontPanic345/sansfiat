# #557 CI image probe

On 2026-12-05 UTC, the GitHub Actions runner executes Codex CLI 0.174.0 with
`codex -a never exec --json -m gpt-6.2-sol -c model_reasoning_effort=medium -s danger-full-access -o relay/runs/557-probe/last-message.txt -`.
The prompt uses Codex's built-in image generation tool and asks for the resulting file at
`relay/specs/557/image-probe.png`. The image prompt is “Single hand-painted ochre clay cup, simple
early agricultural pottery, centered on a plain warm pale background.”

The command exits 0 and returns the path. The file decodes with the game's PNG reader as
1312 × 1199 RGB, and opening it shows the cup. SHA-256
`bab847f7182425a7222c1cc23942333e5f507890aa5add7d3170458df197c468`.

[Runner output](image-probe.png)
