#!/usr/bin/env bash
# Cyclomatic complexity gate: fail if any Rust function has CCN > 7.
#
# Usage: tools/complexity/check.sh [path...]
#   default paths: crates/ and app/ (whichever exist)
# Output on failure: one `file:function:ccn` line per offending function.
# Tool, version and counting rules: docs/complexity.md.
set -euo pipefail

MAX_CCN=7
# Generated code exclusions (lizard -x globs). Keep narrow and documented in
# docs/complexity.md. Currently none.
EXCLUDES=()

cd "$(dirname "${BASH_SOURCE[0]}")/../.."

paths=("$@")
if [[ ${#paths[@]} -eq 0 ]]; then
  for d in crates app; do
    [[ -d "$d" ]] && paths+=("$d")
  done
fi
if [[ ${#paths[@]} -eq 0 ]]; then
  echo "complexity: nothing to check" >&2
  exit 0
fi
# lizard silently accepts missing paths; refuse them so typos cannot pass.
for p in "${paths[@]}"; do
  [[ -e "$p" ]] || { echo "complexity: no such path: $p" >&2; exit 2; }
done

exclude_args=()
for x in "${EXCLUDES[@]+"${EXCLUDES[@]}"}"; do
  exclude_args+=(-x "$x")
done

# The threshold is applied below, not by lizard: in --csv mode lizard exits 0
# regardless of CCN, so its exit status only reflects real errors.
csv="$(lizard --languages rust --csv --working_threads 1 \
  "${exclude_args[@]+"${exclude_args[@]}"}" "${paths[@]}")"

python3 - "$MAX_CCN" "$csv" <<'PY'
import csv
import io
import sys

max_ccn = int(sys.argv[1])
# lizard --csv columns: nloc, ccn, tokens, params, length, location, file,
# function, long_name, start_line, end_line
bad = [
    (row[6], row[7], int(row[1]))
    for row in csv.reader(io.StringIO(sys.argv[2]))
    if row and int(row[1]) > max_ccn
]
for path, func, ccn in bad:
    print(f"{path}:{func}:{ccn}")
if bad:
    print(f"complexity: {len(bad)} function(s) exceed CCN {max_ccn}", file=sys.stderr)
    sys.exit(1)
PY
