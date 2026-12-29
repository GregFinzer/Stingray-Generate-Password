#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
id=io.github.GregFinzer.StingrayGeneratePassword
case "$(uname -m)" in
    x86_64) cpu=x86_64 ;;
    aarch64) cpu=arm64 ;;
    *) echo "Unsupported Flatpak architecture" >&2; exit 2 ;;
esac
mkdir -p artifacts
out="$PWD/artifacts"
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
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
    "$work/repo" "$out/Stingray-Generate-Password-Linux-$cpu.flatpak" "$id" stable
