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

download_verified() {
    local url=$1 destination=$2 checksum=$3 file=$2
    if [[ ! -f "$destination" ]]; then
        mkdir -p "$(dirname "$destination")"
        file="$work/download"
        curl -fsSL "$url" -o "$file"
    fi
    echo "$checksum  $file" | sha256sum --check
    if [[ "$file" != "$destination" ]]; then
        mv "$file" "$destination"
    fi
}

prepare_nfpm() {
    local host checksum archive
    case "$(uname -m)" in
        x86_64) host=x86_64; checksum=22aa6d3bc2ec239d62d3d190bcb036a47f2b24e0c3c6edfccebb6a55fbb2078e ;;
        aarch64) host=arm64; checksum=f20852f79109c8a77cb19150d26fc5c5a0d3bbde33bf46a76341e434ea411225 ;;
        *) echo "Unsupported nFPM host architecture" >&2; return 1 ;;
    esac
    archive="target/nfpm_2.41.3_Linux_$host.tar.gz"
    download_verified "https://github.com/goreleaser/nfpm/releases/download/v2.41.3/${archive##*/}" "$archive" "$checksum"
    tar -xzf "$archive" -C "$work" nfpm
}

package_linux_native() {
    local package_arch=${cpu/x86_64/amd64} format suffix
    if [[ ! -x "$work/nfpm" ]]; then
        prepare_nfpm
    fi
    sed -e "s/@ARCH@/$package_arch/g" -e "s/@VERSION@/$version/g" -e "s|@BINARY@|$release/$binary|g" \
        packaging/nfpm.yaml > "$stage/nfpm.yaml"
    for format in deb rpm archlinux; do
        suffix=${format/archlinux/pkg.tar.zst}
        "$work/nfpm" package -f "$stage/nfpm.yaml" -p "$format" -t "${package%.AppImage}.$suffix"
    done
    mv "${package%.AppImage}".{deb,rpm,pkg.tar.zst} "$out/"
}

package_linux() {
    local app="$stage/AppDir" runtime="target/appimage/runtime-$arch" checksum
    case "$arch" in
        x86_64) checksum=617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46 ;;
        aarch64) checksum=9a72a744d221576c9347ec074243acc5c3c7568896b12714e0e82e9f0bf47900 ;;
    esac
    download_verified "https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-$arch" "$runtime" "$checksum"

    mkdir "$app"
    cp "$release/$binary" "$app/"
    local app_id=io.github.GregFinzer.StingrayGeneratePassword.Native
    sed "s/io.github.GregFinzer.StingrayGeneratePassword.Installed/$app_id/g" "packaging/$binary.desktop" > "$app/$app_id.desktop"
    cp assets/Icon.png "$app/$app_id.png"
    ln -s "$app_id.png" "$app/.DirIcon"
    ln -s "$binary" "$app/AppRun"
    mksquashfs "$app" "$package" -offset "$(stat -c %s "$runtime")" \
        -comp zstd -noappend -all-root -no-progress
    dd if="$runtime" of="$package" conv=notrunc status=none
    chmod +x "$package"
    package_linux_native
}

package_windows() {
    cp "$release/$binary.exe" "$stage/$name.exe"
    local files=("$name.exe")
    if [[ "$platform" == pc-windows-msvc ]]; then
        local pdb="${binary//-/_}.pdb"
        cp "$release/$pdb" "$stage/$pdb"
        files+=("$pdb")
        if [[ ${RUNNER_OS:-} == Windows || $OSTYPE == msys* ]]; then
            local installer="${package%.zip}-Installer.exe"
            ISCC.exe "-DAppVersion=$version" "-DCpu=$cpu" "-DArchitecture=${cpu/x86_64/x64os}" \
                "-DStage=$(cygpath -aw "$stage")" "-O$(cygpath -aw "$stage")" packaging/windows.iss
            test -s "$installer"
            mv "$installer" "$out/"
        fi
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
    cargo build --locked --release --target "$triple" --target-dir target
    "package_${target%-*}"
    mv "$package" "$out/"
    echo "Created $out/${package##*/}"
done
