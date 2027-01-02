# Environment Setup

Install the tools for your host, then choose either editor. The release workflow builds each platform on its own operating system.

## Windows

1. Install [Git for Windows](https://git-scm.com/download/win) with Git Bash. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with **Desktop development with C++**, MSVC and the Windows SDK. Include ARM64 build tools for ARM packages.
2. Run [rustup-init.exe](https://rustup.rs/) and accept the stable MSVC toolchain. Reopen the terminal. Install the [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) if missing.
3. Run the [VS Code Windows installer](https://code.visualstudio.com/download) with **Add to PATH**, or install [RustRover](https://www.jetbrains.com/rust/download/) using its Windows installer.
4. For MSVC installers, install [Inno Setup 6](https://jrsoftware.org/isdl.php) (6.3 or later) and add its directory to PATH so Git Bash can find `ISCC.exe`. For packaging, use Git Bash with `zip` or Windows `tar.exe`. For the ARM64 target run `rustup target add aarch64-pc-windows-msvc`.

## Mac

Run `xcode-select --install` and accept the prompt for Git, Clang and the SDK. Install Rust using the Unix instructions below. Unzip [VS Code](https://code.visualstudio.com/download) into Applications, or open the [RustRover DMG](https://www.jetbrains.com/rust/download/) for your processor and drag the app into Applications.

Packaging uses Bash, `sips`, `iconutil`, `codesign` and `ditto`. Install both targets with `rustup target add x86_64-apple-darwin aarch64-apple-darwin` to package both architectures.

## Linux

Install the packages for one distribution. They include Git, the compiler, GTK 3 and WebKitGTK development headers, plus the AppImage build tools. Packaging needs Bash, curl, GNU coreutils, tar, gzip and SquashFS with Zstandard. The first build downloads the AppImage runtime and nFPM 2.41.3 into `target/`. The script verifies both SHA-256 checksums on every build.

### Debian and Ubuntu

```bash
sudo apt update
sudo apt install git curl build-essential pkg-config libdbus-1-dev libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev squashfs-tools python3 xvfb xauth weston
```

Download the [VS Code .deb](https://code.visualstudio.com/download) and run `sudo apt install ./code_*.deb` from its folder.

### Fedora and Red Hat distributions

```bash
sudo dnf install git curl gcc gcc-c++ make pkgconf-pkg-config dbus-devel gtk3-devel webkit2gtk4.1-devel libxdo-devel squashfs-tools python3
```

Download the [VS Code RPM](https://code.visualstudio.com/download) and run `sudo dnf install ./code-*.rpm`. Package availability depends on the release. If needed, use `dnf provides '*/xdo.h'` to find the development package in your enabled repositories.

### Arch Linux

```bash
sudo pacman -Syu --needed git curl base-devel gtk3 webkit2gtk-4.1 xdotool squashfs-tools python code
```

The `code` package provides Code OSS. For Microsoft's VS Code distribution, extract the [Linux tarball](https://code.visualstudio.com/download) and run its `bin/code`.

### RustRover on all three Linux families

Download the [RustRover Linux archive](https://www.jetbrains.com/rust/download/) for your architecture, extract it with `tar -xzf RustRover-*.tar.gz`, then launch the RustRover executable in the extracted `bin` directory. Alternatively install RustRover from [JetBrains Toolbox](https://www.jetbrains.com/toolbox-app/).

## Rust on Mac and Linux

Use the [Rust installer](https://rust-lang.org/tools/install/) and select the default stable toolchain.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

## Shared tools and editor configuration

Install [Node.js LTS](https://nodejs.org/en/download) for the form tests. In a new terminal run the following commands.

```bash
rustup update stable
rustup component add rustfmt clippy
cargo install cargo-audit --locked
git clone https://github.com/GregFinzer/Stingray-Generate-Password.git
cd Stingray-Generate-Password
```

- **VS Code** — Open Extensions, install [rust-analyzer](https://code.visualstudio.com/docs/languages/rust) from the Rust project and open the cloned folder. The command-line equivalent is `code --install-extension rust-lang.rust-analyzer`. CodeLLDB is optional for debugging.
- **RustRover** — Open the cloned directory, select the rustup stable toolchain in Rust settings and let Cargo finish loading. Rust support is built in.

Continue with [Getting Started](Getting-Started.md).
