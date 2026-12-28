#!/usr/bin/env bash
# Exercise real Git operations against a local bare remote. Stub only the GitHub API.
set -euo pipefail
root=$PWD
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
git init -q --bare "$temp/remote.git"
git init -q -b main "$temp/local"
cp Cargo.toml Cargo.lock "$temp/local"
cd "$temp/local"
git config user.name Test
git config user.email test@example.invalid
git remote add origin "$temp/remote.git"
git add Cargo.toml Cargo.lock
git commit -qm initial
git branch feature
git push -q origin feature

python3 "$root/scripts/revision.py" --update main feature feature
git switch -q --detach origin/feature
python3 "$root/scripts/revision.py" --check main
git diff --exit-code
test "$(git diff main --name-only)" = $'Cargo.lock\nCargo.toml'
python3 - <<'PY'
import tomllib
import subprocess
before = tomllib.loads(subprocess.check_output(["git", "show", "main:Cargo.toml"], text=True))
major, minor, revision = before["package"]["version"].split(".")
expected = f"{major}.{minor}.{int(revision) + 1}"
with open("Cargo.toml", "rb") as manifest, open("Cargo.lock", "rb") as lock:
    package = tomllib.load(manifest)["package"]
    assert package["version"] == expected
    assert any(p["name"] == package["name"] and p["version"] == expected
               for p in tomllib.load(lock)["package"])
PY

function gh() {
    if [[ "$1 $2" == "run list" ]]; then
        echo https://example.org/qa
    else
        test "$1 $2" = "release create"
        test "$3" = "$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)"
        cat "${!#}"
    fi
}
export -f gh
git switch -q main
git merge --no-ff -qm 'Merge qa' origin/feature
GITHUB_SHA=$(git rev-parse HEAD) bash "$root/scripts/release.sh" > first
grep -qx -- '- initial' first
grep -q 'QA test results.*https://example.org/qa' first
git tag previous
git switch -qc qa
git commit --allow-empty -qm 'Next change'
git switch -q main
git merge --no-ff -qm 'Merge qa again' qa
GITHUB_SHA=$(git rev-parse HEAD) bash "$root/scripts/release.sh" > second
grep -qx -- '- Next change' second
if grep -q 'initial' second; then exit 1; fi
grep -q 'QA test results.*https://example.org/qa' second
echo 'test result: ok. Verified revision, first release and subsequent release.'
