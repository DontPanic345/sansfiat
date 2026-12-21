#!/usr/bin/env bash
# apply.sh NAME ENGINE_DIR: swap the decoy's planner into a head's units/ai.rs (build-4's decoys.mjs does this
# and refuses a head with no `fn plan_with(`).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
f="$2/core/src/units/ai.rs"
grep -q '^fn plan_with(' "$f" || { echo "the decoy doesn't apply" >&2; exit 1; }
sed -i 's/^fn plan_with(/fn plan_with_inner(/' "$f"
printf '\n' >> "$f"
cat "$here/$1.rs" >> "$f"
