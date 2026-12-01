#!/usr/bin/env bash
# Opens a PR that moves this port to upstream match-sorter's latest release.
# Run by .github/workflows/upstream.yml; it does nothing when we're current or
# a PR branch for that release already exists.
#
# The PR carries the regenerated fixtures and diacritics table, upstream's diff
# of src/index.ts and its tests, the upstream tests added or removed, and the
# result of running them against the port. If regenerating fails, the PR
# carries the error instead, so the release isn't missed.
#
# Needs git, node, npm, cargo and gh (with GH_TOKEN able to push and open PRs).
# DRY_RUN=1 prints the PR body instead of pushing; the regenerated files stay
# in the working tree.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

repo=kentcdodds/match-sorter
pinned() { node -p "require('./upstream.json')['$1']"; }
current="$(pinned match-sorter)"
latest="$(gh api "repos/$repo/releases/latest" --jq .tag_name)"
latest="${latest#v}"

if [ "$latest" = "$current" ]; then
  echo "up to date with match-sorter $current"
  exit 0
fi
branch="upstream/v$latest"
if git ls-remote --exit-code --heads origin "$branch" > /dev/null 2>&1; then
  echo "$branch already exists"
  exit 0
fi

work="$(mktemp -d)"
cp tests/fixtures/upstream.json "$work/old-fixtures.json"
old_accents="$(pinned remove-accents)"

set +e
MATCH_SORTER_WORK="$work" scripts/sync-upstream.sh "$latest" > "$work/sync.log" 2>&1
sync_status=$?
set -e
cat "$work/sync.log"
new_accents="$(pinned remove-accents)"

git clone --quiet --filter=blob:none --no-checkout "https://github.com/$repo.git" "$work/history"
git -C "$work/history" diff "v$current" "v$latest" -- src/index.ts src/__tests__/index.ts \
  > "$work/upstream.diff"

[ "$sync_status" -eq 0 ] && node -e '
const [oldPath, newPath] = process.argv.slice(1)
const titles = path => new Set(require(path).tests.map(t => t.title))
const before = titles(oldPath), after = titles(newPath)
for (const t of after) if (!before.has(t)) console.log(`- added: ${t}`)
for (const t of before) if (!after.has(t)) console.log(`- removed: ${t}`)
' "$work/old-fixtures.json" "$root/tests/fixtures/upstream.json" > "$work/changed-tests.md"

test_status=1
if [ "$sync_status" -eq 0 ]; then
  set +e
  cargo test --test upstream > "$work/test.log" 2>&1
  test_status=$?
  set -e
fi
grep -E '^test .* \.\.\. FAILED$' "$work/test.log" \
  | sed -E 's/^test (.*) \.\.\. FAILED$/- \1/' > "$work/failing.md" || true

{
  echo "Upstream released [match-sorter v$latest](https://github.com/$repo/releases/tag/v$latest)."
  if [ "$sync_status" -ne 0 ]; then
    echo
    echo "**Regenerating from it failed**, so this PR changes nothing yet. Fix"
    echo "\`scripts/sync-upstream.sh $latest\` (often \`scripts/extract-fixtures.mjs\`"
    echo "needs to stand in for a new jest feature), run it, and push here."
    echo
    echo '```'
    tail -n 40 "$work/sync.log"
    echo '```'
  else
    echo "This PR regenerates the test fixtures"
    if [ "$old_accents" != "$new_accents" ]; then
      echo "and the diacritics table (remove-accents $old_accents → $new_accents)"
    fi
    echo "from it. Port any behaviour change in \`src/\` before merging."
  fi
  echo
  echo "## Upstream tests"
  echo
  if [ "$sync_status" -ne 0 ]; then
    echo "Unknown until regenerating works; see the diff below."
  elif [ -s "$work/changed-tests.md" ]; then
    cat "$work/changed-tests.md"
  else
    echo "No tests added or removed."
  fi
  echo
  echo "## Against this port"
  echo
  if [ "$sync_status" -ne 0 ]; then
    echo "Not run."
  elif [ "$test_status" -eq 0 ]; then
    echo "All upstream tests pass."
  elif [ -s "$work/failing.md" ]; then
    echo "Failing:"
    echo
    cat "$work/failing.md"
  else
    echo "The test run failed before running the tests:"
    echo
    echo '```'
    tail -n 40 "$work/test.log"
    echo '```'
  fi
  echo
  echo "## Upstream diff (v$current → v$latest)"
  echo
  echo "[Full comparison](https://github.com/$repo/compare/v$current...v$latest)"
  echo
  echo '```diff'
  # PR bodies are capped at 65536 characters.
  head -c 45000 "$work/upstream.diff"
  echo '```'
} > "$work/body.md"

if [ -n "${DRY_RUN:-}" ]; then
  cat "$work/body.md"
  exit 0
fi

git switch --create "$branch"
git add --all
# With nothing regenerated there is nothing to commit; the PR still needs one.
git commit --quiet --allow-empty --message "Sync with upstream match-sorter v$latest"
git push --quiet origin "$branch"
gh pr create --base main --head "$branch" \
  --title "Sync with upstream match-sorter v$latest" \
  --body-file "$work/body.md"
