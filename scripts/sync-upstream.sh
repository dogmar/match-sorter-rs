#!/usr/bin/env bash
# Regenerates everything derived from upstream for one match-sorter release:
#   - src/diacritics_table.rs from the remove-accents version that release pins
#   - tests/fixtures/upstream.json from that release's test suite, plus our
#     own inputs in tests/cases.json run through that release
#   - upstream.json, the record of which versions those came from
#
#   scripts/sync-upstream.sh            # the version in upstream.json
#   scripts/sync-upstream.sh 8.4.0      # a new upstream release
#
# Needs git, node and npm. Set MATCH_SORTER_WORK to keep the work directory.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

pinned() { node -p "require('./upstream.json')['$1']"; }
version="${1:-$(pinned match-sorter)}"
version="${version#v}"
esbuild_version="$(pinned esbuild)"

work="${MATCH_SORTER_WORK:-$(mktemp -d)}"
mkdir -p "$work"
echo "work dir: $work" >&2

rm -rf "$work/match-sorter"
git -c advice.detachedHead=false clone --quiet --depth 1 --branch "v$version" \
  https://github.com/kentcdodds/match-sorter.git "$work/match-sorter"

accents_version="$(node -p "require('$work/match-sorter/package.json').dependencies['remove-accents']")"
case "$accents_version" in
  [0-9]*) ;;
  *) echo "remove-accents is not pinned to an exact version: $accents_version" >&2; exit 1 ;;
esac

echo '{"private": true}' > "$work/package.json"
npm install --prefix "$work" --no-save --no-package-lock --ignore-scripts=false --silent \
  "remove-accents@$accents_version" "esbuild@$esbuild_version"

# Both are written to the work dir first, so a failure leaves the repo as it was.
node scripts/gen-diacritics.mjs \
  "$work/node_modules/remove-accents/index.js" "$accents_version" \
  > "$work/diacritics_table.rs"
node scripts/extract-fixtures.mjs "$work/match-sorter" "$work" "$version" tests/cases.json \
  > "$work/upstream.json"
mv "$work/diacritics_table.rs" src/diacritics_table.rs
mv "$work/upstream.json" tests/fixtures/upstream.json

node -e '
const fs = require("fs")
const pins = JSON.parse(fs.readFileSync("upstream.json", "utf8"))
pins["match-sorter"] = process.argv[1]
pins["remove-accents"] = process.argv[2]
fs.writeFileSync("upstream.json", JSON.stringify(pins, null, 2) + "\n")
' "$version" "$accents_version"

echo "synced match-sorter $version (remove-accents $accents_version)" >&2
