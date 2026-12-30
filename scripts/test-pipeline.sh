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
python3 "$root/scripts/revision.py" --update main HEAD feature
test "$(git rev-parse origin/feature)" = "$(git rev-parse HEAD)"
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
    test "$1 $2" = "release create"
    test "$3" = "$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)"
    test "$4" = "--target"
    test "$5" = "$GITHUB_SHA"
    test "$8" = "--notes-file"
    cat "$9"
    shift 9
    test "$#" = 15
    diff <(printf '%s\n' "$@" | sort) <(sort expected-assets)
    diff <(awk '{print "artifacts/" $2}' artifacts/SHA256SUMS | sort) <(grep -v '/SHA256SUMS$' expected-assets | sort)
    (cd artifacts && sha256sum --check --quiet SHA256SUMS)
}
export -f gh
export GITHUB_SERVER_URL=https://example.org GITHUB_REPOSITORY=owner/repo GITHUB_RUN_ID=456 CI_RUN_ID=123
GITHUB_SHA=$(git rev-parse HEAD) bash "$root/scripts/release.sh" | grep -q 'Skipping release'
git switch -q main
git merge --no-ff -qm 'Merge feature' origin/feature
mkdir artifacts
echo artifacts/SHA256SUMS > expected-assets
for cpu in arm64 x86_64; do
    for file in Linux-$cpu.{AppImage,deb,rpm,pkg.tar.zst} Windows-$cpu{.zip,-Installer.exe} Mac-$cpu.zip; do
        path="artifacts/Stingray-Generate-Password-$file"
        echo "$file" > "$path"
        echo "$path" >> expected-assets
    done
done
for asset in Windows-{arm64,x86_64}{.zip,-Installer.exe} Linux-{arm64,x86_64}.{AppImage,deb,rpm,pkg.tar.zst} Mac-{arm64,x86_64}.zip; do
    missing="artifacts/Stingray-Generate-Password-$asset"
    mv "$missing" pending
    if GITHUB_SHA=$(git rev-parse HEAD) bash "$root/scripts/release.sh" 2>error; then exit 1; fi
    grep -q 'Missing or empty release asset' error
    mv pending "$missing"
done
GITHUB_SHA=$(git rev-parse HEAD) bash "$root/scripts/release.sh" > first
grep -qx -- '- initial' first
grep -Fxq '[CI test results](https://example.org/owner/repo/actions/runs/123)' first
# Ignore stale debug archives and manual packages when uploading and checksumming.
for cpu in arm64 x86_64; do
    echo stale > "artifacts/Stingray-Generate-Password-Mac-$cpu.dSYM.zip"
done
echo manual > artifacts/Stingray-Generate-Password-Windows-x86_64.paf.exe
echo manual > artifacts/Stingray-Generate-Password-Linux-x86_64.flatpak
git tag previous
git switch -qc next-feature
git commit --allow-empty -qm 'Next change'
git switch -q main
git merge --no-ff -qm 'Merge next-feature' next-feature
GITHUB_SHA=$(git rev-parse HEAD) bash "$root/scripts/release.sh" > second
grep -qx -- '- Next change' second
if grep -q 'initial' second; then exit 1; fi
grep -Fxq '[CI test results](https://example.org/owner/repo/actions/runs/123)' second
echo 'test result: ok. Verified revision, first and subsequent releases, and exclusion of stale and manual packages.'
