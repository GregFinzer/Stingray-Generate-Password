#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
usage() {
    echo "Usage: bash packaging/build-flatpak.sh [--output-dir DIRECTORY]"
    echo "Run on Linux or Ubuntu under WSL 2 (not Git Bash). Builds the host CPU architecture."
    echo "Default output: artifacts/manual/"
}
out="$PWD/artifacts/manual"
case "${1:-}" in
    -h|--help) usage; exit 0 ;;
    --output-dir)
        [[ $# -eq 2 && -n "$2" ]] || { usage >&2; exit 2; }
        out=$2 ;;
    '') ;;
    *) usage >&2; exit 2 ;;
esac
[[ $(uname -s) == Linux ]] || { usage >&2; exit 2; }
for tool in cargo flatpak flatpak-builder; do
    command -v "$tool" >/dev/null || { echo "Missing $tool. See docs/Developer/Manual-Packaging.md for setup." >&2; exit 2; }
done
id=io.github.GregFinzer.StingrayGeneratePassword
case "$(uname -m)" in
    x86_64) cpu=x86_64 ;;
    aarch64) cpu=arm64 ;;
    *) echo "Unsupported Flatpak architecture" >&2; exit 2 ;;
esac
mkdir -p "$out"
out=$(cd "$out" && pwd -P)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
source="$work/source"
mkdir -p "$source/.cargo"
cp -r Cargo.toml Cargo.lock build.rs LICENSE src ui assets packaging "$source/"
cp "packaging/flatpak/$id.yml" "$work/"
# Vendor the locked dependency graph outside the sandbox; builds cannot access the network.
cargo vendor --locked "$source/vendor" > "$source/.cargo/config.toml"
# Cargo uses relative vendor paths inside the Flatpak build directory.
sed -i 's|^directory = .*|directory = "vendor"|' "$source/.cargo/config.toml"
version=$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)
sed -i "/<\/component>/i\  <releases><release version=\"$version\" date=\"$(date -u +%F)\"/></releases>" \
    "$source/packaging/flatpak/$id.metainfo.xml"
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak-builder --user --install-deps-from=flathub --default-branch=stable --repo="$work/repo" \
    --state-dir="$work/state" "$work/build" "$work/$id.yml"
filename="Stingray-Generate-Password-Linux-$cpu.flatpak"
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
    "$work/repo" "$work/$filename" "$id" stable
# Only publish the bundle to the selected Windows or Linux destination after a successful build.
cp "$work/$filename" "$out/$filename"
sha256sum "$out/$filename"
echo "Created $out/$filename"
