#!/usr/bin/env bash
# Prints the notes for one release: its section of CHANGELOG.md, then how to
# install it.
# Usage: scripts/release-notes.sh 1.0.0

set -euo pipefail
cd "$(dirname "$0")/.."

notes=$(awk -v heading="## $1 (" '
  /^## / { inside = index($0, heading) == 1; next }
  inside
' CHANGELOG.md)
if [ -z "$notes" ]; then
  echo "CHANGELOG.md has no section for $1" >&2
  exit 1
fi
printf '%s\n\n' "$notes"
sed "s/VERSION/$1/g" docs/INSTALL-NOTES.md
