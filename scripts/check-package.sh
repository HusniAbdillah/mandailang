#!/usr/bin/env bash
# Runs every sample program with a packaged mdl and compares the result with
# tests/expected, the way crates/cli/tests/cli.rs does with a fresh build.
# Usage: scripts/check-package.sh path/to/mdl [folder with the tests of that version]

set -euo pipefail
mdl=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
cd "${2:-$(dirname "$0")/..}"
export MANDAILANG_SEED=7

errors=$(mktemp)
trap 'rm -f "$errors"' EXIT
passed=0
failed=0
for expected in tests/expected/*.out; do
  name=$(basename "$expected" .out)
  input=tests/input/$name.in
  for folder in examples tests/programs tests/problems; do
    if [ -e "$folder/$name.mdlg" ]; then program=$folder/$name.mdlg; fi
  done
  [ -e "$input" ] || input=/dev/null
  actual=$("$mdl" "$program" < "$input" 2> "$errors" || true)
  if [ -s "$errors" ]; then actual=$(printf '%s\n--- error ---\n' "$actual"; cat "$errors"); fi
  # Output that ends in a question has no line break before the error.
  if [ "$(tr -d '\r\n' <<< "$actual")" = "$(tr -d '\r\n' < "$expected")" ]; then
    passed=$((passed + 1))
  else
    failed=$((failed + 1))
    echo "Different: $name"
    diff <(echo "$actual") "$expected" | head -10 || true
  fi
done

"$mdl" --version
echo "$passed passed, $failed failed"
[ "$passed" -gt 0 ] && [ "$failed" -eq 0 ]
