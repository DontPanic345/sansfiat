#!/usr/bin/env bash
# The dependency rules, docs/architecture.md §4. A breach prints one line to stderr,
#   rule 4.N (<the rule's words>): <path>:<line>: <the line>
# and the script exits 1 if there is any. Grep and awk only, and no allow-list: a breach is fixed
# at its root, or the rule is changed in docs/architecture.md first.
set -euo pipefail
cd "$(dirname "$0")"

W1='data/ depends on nothing'
W2='The judge and `inspect` read the world and never change it'
W3='The page draws from the view model'
W4='The CLI and the page are front ends over `core`'

# 4.1: a data file names nothing of the crate outside data/, and of other crates only std, core, serde.
rule_41() {
  local prog
  prog=$(cat <<'AWK'
FNR == 1 { mod = (FILENAME ~ /data\/mod\.rs$/) }
/^[ \t]*\/\// { next }
{
  code = $0
  sub(/\/\/.*$/, "", code)
  bad = 0
  if (code ~ /super::super/ || (mod && code ~ /super::/)) bad = 1
  if (code ~ /(^|[^A-Za-z0-9_:])(engine|libm|serde_json|rand)::/) bad = 1
  if (code ~ /^[ \t]*(pub[ \t]+)?use[ \t]/) {
    root = code
    sub(/^[ \t]*(pub[ \t]+)?use[ \t]+/, "", root)
    sub(/^::/, "", root)
    sub(/[^A-Za-z0-9_].*$/, "", root)
    if (root != "" && root !~ /^(std|core|serde|self|super|crate)$/) bad = 1
  }
  s = code
  while (match(s, /crate::[A-Za-z_][A-Za-z0-9_]*/)) {
    if (substr(s, RSTART + 7, RLENGTH - 7) != "data") bad = 1
    s = substr(s, RSTART + RLENGTH)
  }
  if (bad) printf "rule 4.1 (%s): %s:%d: %s\n", W, FILENAME, FNR, $0
}
AWK
)
  awk -v W="$W1" "$prog" core/src/data/*.rs
}

# 4.2: the judge and inspect never lend the world mutably, build or replay one, act on it, or draw.
# `&mut w.clans.values()...` lends an iterator over the world, not the world: it is not matched.
rule_42() {
  local prog
  prog=$(cat <<'AWK'
/^[ \t]*\/\// { next }
{
  code = $0
  sub(/\/\/.*$/, "", code)
  if (code ~ /mut[ \t]+World([^A-Za-z0-9_]|$)/ \
      || code ~ /&[ \t]*mut[ \t]+(w|world)([^A-Za-z0-9_.]|$)/ \
      || code ~ /World::(new|replay)/ \
      || code ~ /\.(act|order|run)\(/ \
      || code ~ /rng::rand\(/) {
    printf "rule 4.2 (%s): %s:%d: %s\n", W, FILENAME, FNR, $0
  }
}
AWK
)
  awk -v W="$W2" "$prog" core/src/judge*.rs core/src/inspect.rs
}

# 4.3, the page: only main.js names pkg/ (the wasm), and the map never names the Sim.
rule_43_pkg() {
  local prog
  prog=$(cat <<'AWK'
{
  if ($0 ~ /pkg\//) printf "rule 4.3 (%s): %s:%d: %s\n", W, FILENAME, FNR, $0
}
AWK
)
  find www -name '*.js' ! -path 'www/pkg/*' ! -path www/main.js -print0 | xargs -0 -r awk -v W="$W3" "$prog"
}

rule_43_sim() {
  local prog
  prog=$(cat <<'AWK'
/^[ \t]*(\/\/|\/\*|\*)/ { next }
{
  code = $0
  sub(/[ \t]\/\/.*$/, "", code)
  if (code ~ /(^|[^A-Za-z0-9_])[Ss]im([^A-Za-z0-9_]|$)/) printf "rule 4.3 (%s): %s:%d: %s\n", W, FILENAME, FNR, $0
}
AWK
)
  find www/map -name '*.js' -print0 | xargs -0 -r awk -v W="$W3" "$prog"
}

# 4.3, the map's imports stay in www/map/ and www/assets/: the map draws from what it is given.
rule_43_imports() {
  local prog f n spec text dest
  prog=$(cat <<'AWK'
/^[ \t]*(\/\/|\/\*|\*)/ { next }
{
  code = $0
  if (match(code, /(from[ \t]*|import[ \t]*\(?[ \t]*)['"][^'"]*['"]/)) {
    spec = substr(code, RSTART, RLENGTH)
    sub(/^[^'"]*['"]/, "", spec)
    sub(/['"]$/, "", spec)
    printf "%s\t%d\t%s\t%s\n", FILENAME, FNR, spec, $0
  }
}
AWK
)
  find www/map -name '*.js' -print0 | xargs -0 -r awk "$prog" | while IFS=$'\t' read -r f n spec text; do
    case $spec in
      ./*|../*) dest=$(realpath -m --relative-to=. "$(dirname "$f")/$spec") ;;
      *) dest=$spec ;;
    esac
    case $dest in
      www/map/*|www/assets/*) ;;
      *) printf 'rule 4.3 (%s): %s:%s: %s\n' "$W3" "$f" "$n" "$text" ;;
    esac
  done
}

# 4.4: the crates point one way, and a front end writes no world state and draws no rng outside
# its tests. web/src/stage_test.rs is the page's stage door, not a test: it is checked whole.
rule_44_manifests() {
  local prog
  prog=$(cat <<'AWK'
{
  if ($0 ~ ("(^|[^A-Za-z0-9_-])(" names ")([^A-Za-z0-9_-]|$)")) printf "rule 4.4 (%s): %s:%d: %s\n", W, FILENAME, FNR, $0
}
AWK
)
  awk -v W="$W4" -v names='sansfiat|web' "$prog" core/Cargo.toml
  awk -v W="$W4" -v names='web' "$prog" cli/Cargo.toml
  awk -v W="$W4" -v names='sansfiat' "$prog" web/Cargo.toml
}

rule_44_src() {
  local prog
  prog=$(cat <<'AWK'
FNR == 1 { done = 0; whole = (FILENAME ~ /web\/src\/stage_test\.rs$/) }
/^[ \t]*\/\// { next }
!whole && /^[ \t]*#\[cfg\(test\)\]/ { done = 1 }
done { next }
{
  code = $0
  sub(/\/\/.*$/, "", code)
  bad = 0
  if (code ~ /&[ \t]*mut[ \t]+(self\.)?(w|world)\./) bad = 1
  if (code ~ /(^|[^A-Za-z0-9_])(w|world)\.[A-Za-z_][A-Za-z0-9_.]*(\[[^]]*\])*[ \t]*([-+*%|&^\/]|<<|>>)?=([^=>]|$)/) bad = 1
  if (code ~ /(^|[^A-Za-z0-9_])(w|world)\.([A-Za-z_][A-Za-z0-9_]*\.)*(get_mut|insert|remove|push|clear|entry|[a-z_]*_mut)\(/) bad = 1
  if (code ~ /(^|[^A-Za-z0-9_])(rand|rand_index)\(/ || code ~ /(^|[^A-Za-z0-9_])rng::/) bad = 1
  if (bad) printf "rule 4.4 (%s): %s:%d: %s\n", W, FILENAME, FNR, $0
}
AWK
)
  find cli/src web/src -name '*.rs' -print0 | sort -z | xargs -0 -r awk -v W="$W4" "$prog"
}

breaches=$({
  rule_41
  rule_42
  rule_43_pkg
  rule_43_sim
  rule_43_imports
  rule_44_manifests
  rule_44_src
} 2>&1)

if [ -n "$breaches" ]; then
  printf '%s\n' "$breaches" >&2
  exit 1
fi
