#!/usr/bin/env bash
set -euo pipefail
version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["version"])')
# Promotion PRs are merged with a merge commit, whose second parent is the tested QA tip.
if ! qa_sha=$(git rev-parse --verify --quiet "$GITHUB_SHA^2"); then
    echo "Skipping release for a direct push without a QA merge."
    exit 0
fi
qa_url=$(gh run list --workflow coverage.yml --branch qa --event push \
    --commit "$qa_sha" --status success --limit 1 --json url --jq '.[0].url')
[[ -n "$qa_url" ]] || { echo "No successful QA run for $qa_sha"; exit 1; }

previous=$(git describe --tags --abbrev=0 "$GITHUB_SHA^1" 2>/dev/null || true)
range=$GITHUB_SHA
if [[ -n "$previous" ]]; then
    range="$previous..$GITHUB_SHA"
fi
notes=$(mktemp)
trap 'rm -f "$notes"' EXIT
git log --format='- %s' "$range" > "$notes"
printf '\n[QA test results](%s)\n' "$qa_url" >> "$notes"
if git rev-parse --verify --quiet "refs/tags/$version" >/dev/null; then
    test "$(git rev-list -1 "refs/tags/$version")" = "$GITHUB_SHA"
fi
gh release create "$version" --target "$GITHUB_SHA" --title "$version" --notes-file "$notes"
