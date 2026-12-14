#!/usr/bin/env bash
# Self-test for the complexity gate: runs tools/complexity/check.sh on each
# fixture and asserts its exit status and exact `file:function:ccn` output.
# Expected values are the evidence recorded in docs/complexity.md.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
FIX=tools/complexity/fixtures
failures=0

# expect <fixture> <expected exit> [expected offending lines...]
expect() {
  local file="$FIX/$1" want_rc="$2" out rc=0
  shift 2
  out="$(tools/complexity/check.sh "$file" 2>/dev/null)" || rc=$?
  local want_out
  want_out="$(printf '%s\n' "$@")"
  [[ $# -eq 0 ]] && want_out=""
  if [[ "$rc" == "$want_rc" && "$out" == "$want_out" ]]; then
    printf 'ok   %-24s exit=%s %s\n' "$(basename "$file")" "$rc" "${out//$'\n'/ }"
  else
    printf 'FAIL %-24s exit=%s (want %s)\n  got:  %s\n  want: %s\n' \
      "$(basename "$file")" "$rc" "$want_rc" "$out" "$want_out"
    failures=$((failures + 1))
  fi
}

expect cc_7.rs               0
expect cc_8.rs               1 "$FIX/cc_8.rs:classify:8"
expect closure_case.rs       1 "$FIX/closure_case.rs:bucket_all:8"
expect async_case.rs         1 "$FIX/async_case.rs:load:8"
expect match_case.rs         1 "$FIX/match_case.rs:weekday_name:8"
expect question_mark_case.rs 1 "$FIX/question_mark_case.rs:parse_all:8"
expect macro_case.rs         1 "$FIX/macro_case.rs:checked:8"

# A missing path must not silently pass.
rc=0
tools/complexity/check.sh "$FIX/does_not_exist.rs" >/dev/null 2>&1 || rc=$?
if [[ "$rc" == 2 ]]; then
  echo "ok   missing path rejected    exit=2"
else
  echo "FAIL missing path            exit=$rc (want 2)"
  failures=$((failures + 1))
fi

if [[ $failures -ne 0 ]]; then
  echo "complexity self-test: $failures failure(s)" >&2
  exit 1
fi
echo "complexity self-test: all fixtures behave as documented"
