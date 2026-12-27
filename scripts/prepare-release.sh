#!/usr/bin/env bash
# Writes a version number everywhere it belongs and dates its section of
# CHANGELOG.md, which has to exist already.
# Usage: scripts/prepare-release.sh 0.2.0

set -euo pipefail
cd "$(dirname "$0")/.."

new=${1:-}
if ! [[ $new =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Usage: scripts/prepare-release.sh 0.2.0" >&2
  exit 2
fi
if ! grep -q "^## $new (" CHANGELOG.md; then
  echo "CHANGELOG.md has no section \"## $new (belum dirilis)\"" >&2
  exit 1
fi
old=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)

# Perl edits files in place the same way on every system.
OLD=$old NEW=$new perl -pi -e 's/^version = "\Q$ENV{OLD}\E"/version = "$ENV{NEW}"/' Cargo.toml
# The lock file also has packages of others, so only the lines after our names.
NEW=$new perl -0pi -e 's/(name = "mandailang-\w+"\r?\nversion = ")[^"]+/$1$ENV{NEW}/g' Cargo.lock
NEW=$new perl -0pi -e 's/("version": ")[^"]+/$1$ENV{NEW}/' web/package.json editors/vscode/package.json
NEW=$new perl -0pi -e 's/^(\{\s+"name": "[^"]+",\s+"version": ")[^"]+/$1$ENV{NEW}/; s/("packages": \{\s+"": \{\s+"name": "[^"]+",\s+"version": ")[^"]+/$1$ENV{NEW}/' web/package-lock.json
NEW=$new perl -pi -e 's/^version: \S+/version: $ENV{NEW}/' CITATION.cff
NEW=$new perl -pi -e 's/mandailang-[\d.]+\.vsix/mandailang-$ENV{NEW}.vsix/' editors/vscode/README.md
NEW=$new DATE=$(date +%F) perl -pi -e 's/^## \Q$ENV{NEW}\E \(belum dirilis\)/## $ENV{NEW} ($ENV{DATE})/' CHANGELOG.md

git --no-pager diff --stat
echo "Next: cargo test -p mandailang-core --test release, then merge into main."
