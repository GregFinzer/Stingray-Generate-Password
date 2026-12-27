# Environment setup

Install the native tools for your platform, then install Rust and your preferred editor. The [release script](../../packaging/build-releases.sh) uses Bash on every platform.

## Windows

1. Install [Git for Windows](https://gitforwindows.org/) with Git Bash.
2. In the [Visual Studio Build Tools installer](https://visualstudio.microsoft.com/downloads/), select **Desktop development with C++**, the MSVC x64 tools and a Windows SDK. Add ARM64 C++ build tools for ARM packages.
3. Install the [WebView2 Evergreen Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) if absent.
4. Download and run [rustup-init.exe](https://rust-lang.org/tools/install/) for your CPU. Choose the stable MSVC toolchain and reopen your terminal.
5. Run the [VS Code user installer](https://code.visualstudio.com/download) and enable PATH integration. For [RustRover](https://www.jetbrains.com/rust/download/), run the Windows installer and open the project folder.

For the alternative x64 GNU build, select a native x86_64 Windows GNU Rust toolchain and install MinGW binutils including `dlltool`. In PowerShell run `./build-windows-gnu.ps1`, optionally with `-Release`. This also copies the WebView2 loader beside the binary. The standard packaging steps below use MSVC.

## macOS

1. Run `xcode-select --install` and complete the dialog to install Git, Clang and the SDK. The app uses system WebKit.
2. Follow the Unix Rust steps below.
3. Download [VS Code](https://code.visualstudio.com/download), unzip it and move the app to Applications. To use `code`, run **Shell Command: Install 'code' command in PATH** from the Command Palette.
4. For [RustRover](https://www.jetbrains.com/rust/download/), select the Intel or Apple silicon disk image, open it and drag RustRover to Applications.

## Linux

Use a graphical desktop with a working file chooser portal. Install the packages for your distribution, then follow the Unix Rust and editor steps. Package names vary by release. Check for the **4.1** WebKitGTK API even if WebKitGTK 6 is installed.

### Debian and Ubuntu

```sh
sudo apt update
sudo apt install git curl build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev squashfs-tools xdg-desktop-portal xdg-desktop-portal-gtk
```

Download the [VS Code .deb](https://code.visualstudio.com/download) for your CPU and run `sudo apt install ./code*.deb` in the folder containing just that installer.

### Red Hat family

On Fedora or a compatible release with these packages available, run the following.

```sh
sudo dnf install git curl gcc gcc-c++ make pkgconf-pkg-config gtk3-devel webkit2gtk4.1-devel libxdo-devel squashfs-tools xdg-desktop-portal xdg-desktop-portal-gtk
```

On enterprise releases, use `dnf provides '*/webkit2gtk-4.1.pc'` and `dnf provides '*/xdo.h'` to locate missing development packages in your distribution's repositories. Download the [VS Code RPM](https://code.visualstudio.com/download) and run `sudo dnf install ./code*.rpm` in its folder.

### Arch Linux

```sh
sudo pacman -Syu --needed git curl base-devel pkgconf gtk3 webkit2gtk-4.1 xdotool squashfs-tools xdg-desktop-portal xdg-desktop-portal-gtk
```

For Microsoft's VS Code build, download the [Linux tar.gz](https://code.visualstudio.com/download), extract it into a user-owned directory and launch `code` inside the extracted folder. Alternatively install the distribution's Code - OSS package with `sudo pacman -S code`. Extension sources can differ.

### RustRover on all three Linux families

Download [JetBrains Toolbox](https://www.jetbrains.com/toolbox-app/), extract the archive and run `bin/jetbrains-toolbox` from the extracted directory. Select RustRover and click **Install**. See the [RustRover installation guide](https://www.jetbrains.com/help/rust/installation-guide.html) for standalone installation.

## Install Rust on macOS and Linux

Use the [rustup installer](https://rust-lang.org/tools/install/), accept the stable toolchain and load the shell environment.

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
```

## Complete setup on every platform

Use current stable Rust for the 2024 edition. Install [Node.js](https://nodejs.org/en/download) 20 or later for the form tests. The application build uses no Node packages.

```sh
rustup update stable
rustup default stable
rustup component add rustfmt clippy
cargo install cargo-audit --locked
rustc -V
cargo -V
node -v
```

On Linux, verify the native libraries with `pkg-config --modversion gtk+-3.0 webkit2gtk-4.1`.

## Clone the repository

```sh
git clone https://github.com/GregFinzer/Stingray-Generate-Password.git
cd Stingray-Generate-Password
cargo build --locked
```

## Configure the editors

- **VS Code** — Open the cloned folder. In Extensions, install [rust-analyzer](https://code.visualstudio.com/docs/languages/rust) from the Rust Programming Language team, or run `code --install-extension rust-lang.rust-analyzer`. Add `vadimcn.vscode-lldb` for optional LLDB debugging on supported systems. No extension is required for terminal commands.
- **RustRover** — Choose **Open**, select the folder containing `Cargo.toml` and let Cargo finish indexing. If toolchain detection fails, search Settings for **Rust** and select the rustup toolchain in your home directory's `.cargo/bin`.

## Packaging prerequisites

| Host | Additional requirements |
| --- | --- |
| Windows | Git Bash, MSVC tools and SDK for each target, plus `zip` or Windows `tar.exe` |
| macOS | Apple command line tools, Bash, `sips`, `iconutil`, `codesign` and `ditto` |
| Linux | Native build tools above, Bash, curl, GNU coreutils and `mksquashfs` with Zstandard support from squashfs-tools. The first build downloads a checksum-pinned AppImage runtime. |

Continue to [build, test and package](GettingStarted.md) or review the [architecture](Architecture.md).
