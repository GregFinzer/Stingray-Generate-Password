# Getting Started

Follow [Environment Setup](Environment-Setup.md) first. Open the directory containing `Cargo.toml`.

## Technology Highlights

- Rust 2024 implements a single desktop binary and its password rules.
- Tao manages the native window. Wry renders embedded HTML, CSS and plain JavaScript.
- Rust unit tests and Node's built-in test runner cover application logic and form behavior. Linux coverage uses LLVM.
- Bash packages releases. Python collects coverage and MkDocs Material builds the documentation.

## Packages

- `tao`, `wry` and Linux `gtk` connect the window, event loop and WebView.
- `rand` samples feasible choices and shuffles characters.
- `flate2` decompresses the bundled English list. `unicode_categories` classifies allowed symbols.
- `serde` and `serde_json` handle messages and preferences.
- `dirs` and `tempfile` locate user directories and replace settings atomically.
- GTK on Linux and `arboard` on Windows and macOS handle clipboard access. `open` and `rfd` handle external links and system dialogs.
- `chrono` and `sysinfo` supply timestamps and system details for diagnostics. `image` decodes the window icon.

## Project Overview

| Location | Responsibility |
| --- | --- |
| `Cargo.toml`, `Cargo.lock`, `build.rs` | Package metadata, dependency versions and build diagnostics |
| `.cargo/` | Windows GNU linker configuration |
| `src/` | Entry point, generator, options, dictionary, syllables, storage, diagnostics and tests |
| `src/desktop/`, `src/diagnostics/`, `src/dictionary/` | Module-specific tests |
| `ui/`, `ui/tests/` | Embedded interface and Node form tests |
| `assets/` | Icon and two word lists. See [word list sources](https://github.com/GregFinzer/Stingray-Generate-Password/blob/main/WORDLISTS.md) |
| `scripts/` | Coverage and documentation helpers |
| `packaging/`, `build-windows-gnu.ps1` | Release script, platform metadata and alternate Windows build |
| `.github/workflows/` | Coverage, release artifacts and Pages deployment |
| `docs/` | User and developer guides and their screenshots |
| `target/`, `artifacts/` | Generated builds, coverage reports and distributable packages |

## Platform notes

- **Windows** uses WebView2. Release jobs use MSVC. Run packaging commands in Git Bash.
- **Mac** uses system WebKit. The package includes an ad hoc signature. Distribution signing and notarization are separate tasks.
- **Linux** uses GTK 3 and WebKitGTK 4.1. Run the application in a graphical session. The AppImage relies on host libraries. Native builds and AppImages use the desktop ID `io.github.GregFinzer.StingrayGeneratePassword.Native`. When no matching desktop integration is installed, the app creates a hidden, per-user desktop entry and an icon under `$XDG_DATA_HOME` (normally `~/.local/share`), so Wayland compositors such as KWin can resolve the application icon. It preserves existing launchers. Flatpak uses its exported desktop entry instead.

## Build, run and check in either editor

In **VS Code**, select **Terminal → New Terminal** at the project root. In **RustRover**, open **View → Tool Windows → Terminal** there. Run each row in either terminal. Use Bash for the test glob. RustRover may also expose **Help → Test Error Dialog** when the app detects the IDE.

| Task | Command |
| --- | --- |
| Build | `cargo build --locked` |
| Run the desktop app | `cargo run --locked` |
| Run Rust tests | `cargo test --locked` |
| Run interface tests | `node --test --test-concurrency=2 ui/tests/*.test.js` |
| Format source | `cargo fmt --all` |
| Check Clippy warnings | `cargo clippy --locked --all-targets -- -D warnings` |
| Audit locked dependencies | `cargo audit` |

To run one test, select **Run Test** above it in VS Code or the gutter arrow in RustRover.

## Package the application

Run the matching command on the target OS. Replace `x86_64` with `arm64` for an ARM build.

- **Windows** — `bash packaging/build-releases.sh windows-x86_64`; then run `./packaging/build-portableapps.ps1 -Architecture x86_64` in PowerShell for the PortableApps.com installer.
- **Linux** — `bash packaging/build-releases.sh linux-x86_64`; `bash packaging/build-flatpak.sh` builds a Flatpak for the host architecture.
- **Mac** — `bash packaging/build-releases.sh mac-x86_64`

See [Build, Test and Package](Build-Test-And-Package.md) for release checks, artifacts and documentation previews.
