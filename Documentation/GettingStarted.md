# Getting Started

## Project Overview

The repository builds a single desktop executable. These are the parts you will work with.

| Project or directory | Responsibility |
| --- | --- |
| [stingray-generate-password](../Cargo.toml) | Cargo binary. [Rust modules](../src) handle the window, generation, checking, storage and diagnostics. |
| [ui](../ui) | Embedded HTML, CSS and JavaScript, plus form tests. Cargo embeds the UI on compilation. |
| [assets](../assets) | Icon and two [word lists](../WORDLISTS.md). |
| [build.rs](../build.rs) | Records build target, compiler version and available Git revision. |
| [packaging](../packaging) | Builds Windows and Mac ZIPs and Linux AppImages. |
| [scripts](../scripts) | Measures Rust line coverage on Linux. |

## Technology Highlights

- Rust 2024 and Cargo manage compilation, dependencies and unit tests.
- Tao manages the native window and event loop. Wry hosts the HTML, CSS and JavaScript interface.
- Serde and serde_json encode messages and preferences. Rand supplies random choices. Flate2 decompresses the English list.
- Rust's test harness, Node's built-in test runner and LLVM coverage tools exercise the application.

## Development software

Install [stable Rust](https://rust-lang.org/tools/install/), Git, Node.js 20 or later for UI tests and an editor. Follow [Environment setup](Developer/EnvironmentSetup.md) for commands and download links.

- **Windows** — Install Visual Studio C++ Build Tools, a Windows SDK, WebView2 and Git Bash.
- **Linux** — Install a C/C++ toolchain, pkg-config, GTK 3, WebKitGTK 4.1 and libxdo development packages.
- **macOS** — Run `xcode-select --install` for Git and Apple's build tools.

## Clone the repository

```sh
git clone https://github.com/GregFinzer/Stingray-Generate-Password.git
cd Stingray-Generate-Password
```

## Platform notes

- **Windows** — Use the MSVC toolchain for standard packages. Keep the matching PDB with the executable for diagnostics.
- **Linux** — Run in a graphical session. Use a working desktop portal for file dialogs. The coverage script uses a private Xvfb display.
- **macOS** — Choose arm64 for Apple silicon or x86_64 for Intel. Local packages use ad hoc signing.
- **All platforms** — Restart the app through Cargo after changes to embedded UI files or word lists.

## Command line

Run each command from the folder containing `Cargo.toml`. Close the application to return to the shell after `cargo run`.

```sh
cargo build --locked
cargo run --locked
cargo test --locked
node --test --test-concurrency=2 ui/tests/editing.test.js ui/tests/validation.test.js
```

For a quick manual check, generate one password, paste it into **Check a password**, click **Check**, then **Clear**. Remove the clipboard copy separately.

## Visual Studio Code

Open the repository with **File → Open Folder** and install rust-analyzer. Open **Terminal → New Terminal**. Build with `cargo build --locked`, launch with `cargo run --locked` and test with `cargo test --locked`. Run the Node command above for both form test files.

## JetBrains Rider

Choose **File → Open** and select the repository folder. Open **View → Tool Windows → Terminal** in the project root. Run `cargo build --locked`, `cargo run --locked` and `cargo test --locked`, then the Node command above. This workflow uses the installed Cargo toolchain and needs no .NET solution.

## Visual Studio on Windows

Install the **Desktop development with C++** workload. Choose **File → Open → Folder**, select the repository and open **View → Terminal**. In Developer PowerShell, verify `cargo -V` and change to the repository root. Build with `cargo build --locked`, run with `cargo run --locked` and test with `cargo test --locked`. Use the explicit Node filenames above in PowerShell.

## RustRover and release builds

See [Developer getting started](Developer/GettingStarted.md) for RustRover, formatting, linting, auditing, coverage and packaging. See [Architecture](Developer/Architecture.md) to trace messages between the form and Rust.
