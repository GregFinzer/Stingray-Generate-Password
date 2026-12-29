#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

usage() {
    echo "Usage: $0 [linux-x86_64 | linux-arm64 | windows-x86_64 | windows-arm64 | mac-x86_64 | mac-arm64] ..."
    echo "Defaults to the host architecture on Linux and both architectures on Windows or Mac."
}

case "${1:-}" in
    -h|--help) usage; exit 0 ;;
    '')
        case "$(uname -s)-$(uname -m)" in
            Linux-x86_64) set -- linux-x86_64 ;;
            Linux-aarch64) set -- linux-arm64 ;;
            Darwin-*) set -- mac-x86_64 mac-arm64 ;;
            MINGW*|MSYS*) set -- windows-x86_64 windows-arm64 ;;
            *) usage >&2; exit 2 ;;
        esac ;;
esac

binary=stingray-generate-password
name="Stingray Generate Password"
version=$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)
out="$PWD/artifacts"
mkdir -p "$out"
work=$(mktemp -d "$out/build.XXXXXXXX")
trap 'rm -rf "$work"' EXIT

package_linux() {
    local app="$stage/AppDir" runtime="target/appimage/runtime-$arch" checksum
    case "$arch" in
        x86_64) checksum=617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46 ;;
        aarch64) checksum=9a72a744d221576c9347ec074243acc5c3c7568896b12714e0e82e9f0bf47900 ;;
    esac
    if [[ ! -f "$runtime" ]]; then
        mkdir -p target/appimage
        curl -fsSL "https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-$arch" -o "$stage/runtime"
        echo "$checksum  $stage/runtime" | sha256sum --check
        mv "$stage/runtime" "$runtime"
    else
        echo "$checksum  $runtime" | sha256sum --check
    fi

    mkdir "$app"
    cp "$release/$binary" "$app/"
    local app_id=io.github.GregFinzer.StingrayGeneratePassword.Native
    cp "packaging/$binary.desktop" "$app/$app_id.desktop"
    cp assets/Icon.png "$app/$app_id.png"
    ln -s "$app_id.png" "$app/.DirIcon"
    ln -s "$binary" "$app/AppRun"
    mksquashfs "$app" "$package" -offset "$(stat -c %s "$runtime")" \
        -comp zstd -noappend -all-root -no-progress
    dd if="$runtime" of="$package" conv=notrunc status=none
    chmod +x "$package"
}

package_windows() {
    cp "$release/$binary.exe" "$stage/$name.exe"
    local files=("$name.exe")
    if [[ "$platform" == pc-windows-msvc ]]; then
        local pdb="${binary//-/_}.pdb"
        cp "$release/$pdb" "$stage/$pdb"
        files+=("$pdb")
    fi
    if [[ "$platform" == pc-windows-gnullvm ]]; then
        local loader="" candidate
        for candidate in "$release"/build/webview2-com-sys{-,/}*/out/"${cpu/x86_64/x64}"/WebView2Loader.dll; do
            if [[ -f "$candidate" && "$candidate" -nt "$loader" ]]; then
                loader="$candidate"
            fi
        done
        cp "${loader:?Missing WebView2 loader}" "$stage/WebView2Loader.dll"
        files+=(WebView2Loader.dll)
    fi
    if command -v zip >/dev/null; then
        (cd "$stage" && zip -q "$package" "${files[@]}")
    else
        (cd "$stage" && tar.exe -a -cf "${package##*/}" "${files[@]}")
    fi
}

package_mac() {
    local app="$stage/$name.app" icons="$stage/Icon.iconset" size
    mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$icons"
    cp "$release/$binary" "$app/Contents/MacOS/"
    sed "s/@VERSION@/$version/g" packaging/Info.plist > "$app/Contents/Info.plist"
    if [[ $(uname -s) != Darwin ]]; then
        python3 -c 'from PIL import Image
import sys
Image.open("assets/Icon.png").save(sys.argv[1], format="ICNS")' "$app/Contents/Resources/Icon.icns"
        rcodesign sign "$app"
        (cd "$stage" && zip -qr "$package" "$name.app")
        return
    fi
    for size in 16 32 128 256; do
        sips -z "$size" "$size" assets/Icon.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    done
    iconutil -c icns "$icons" -o "$app/Contents/Resources/Icon.icns"
    codesign --force --sign - "$app"
    ditto -c -k --keepParent "$app" "$package"
}

for target in "$@"; do
    target=${target/%-x64/-x86_64}
    case "$target" in
        linux-x86_64|linux-arm64) os=Linux; platform=unknown-linux-gnu; extension=AppImage ;;
        windows-x86_64|windows-arm64) os=Windows; platform=pc-windows-${WINDOWS_ABI:-msvc}; extension=zip ;;
        mac-x86_64|mac-arm64) os=Mac; platform=apple-darwin; extension=zip ;;
        *) usage >&2; exit 2 ;;
    esac
    cpu=${target#*-}
    case "$cpu" in
        x86_64) arch=x86_64 ;;
        arm64) arch=aarch64 ;;
    esac
    triple="$arch-$platform"
    stage="$work/$target"
    mkdir -p "$stage"
    package="$stage/Stingray-Generate-Password-$os-$cpu.$extension"
    release="target/$triple/release"
    echo "Building $triple"
    if [[ "$os" == Mac && $(uname -s) == Darwin ]]; then
        CARGO_PROFILE_RELEASE_SPLIT_DEBUGINFO=packed cargo build --locked --release --target "$triple" --target-dir target
        ditto -c -k --keepParent "$release/$binary.dSYM" "$out/Stingray-Generate-Password-Mac-$cpu.dSYM.zip"
    else
        cargo build --locked --release --target "$triple" --target-dir target
    fi
    "package_${target%-*}"
    mv "$package" "$out/"
    echo "Created $out/${package##*/}"
done
