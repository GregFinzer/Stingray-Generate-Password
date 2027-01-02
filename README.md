# Stingray Generate Password

A desktop password generator and rule checker for Windows, macOS and Linux.
The application uses Rust, Tao and Wry. The interface, icon and
[English word lists](WORDLISTS.md) are embedded in the executable.
Generation and checking work offline.

## Using the application

Choose a word style and enter minimum and maximum counts. Each word
starts with one uppercase letter. **Unreadable** mixes individual letters
and disables the word count. **Readable Nonsense** builds syllables and
rejects dictionary words. **All Words** uses both dictionaries and
**Popular Words** uses the shorter curated list.

Choose Left, Center, Random or Right for numbers and symbols. Set the
special character minimum to zero and clear the symbol list to omit
symbols. The maximum length is 1,024 characters and the maximum batch
is 10,000 passwords.

**Generate Passwords** runs in the background. **Copy all** puts the
batch on the system clipboard. **Clear** clears both fields in the app
and leaves the system clipboard alone. **Check** tests the masked input
against the current rules. It does not estimate password strength.

## Building

Use stable Rust with the 2024 edition and Cargo. Open the directory
containing `Cargo.toml` in RustRover or use the commands below.

- Windows MSVC needs the C++ build tools, Windows SDK and WebView2 runtime.
- Windows x64 GNU needs MinGW binutils including dlltool and the WebView2
  runtime. Run `./build-windows-gnu.ps1 -Release` in PowerShell to build
  and place WebView2Loader.dll beside the executable. Omit `-Release` for
  a debug build before using Cargo Run in RustRover.
- Linux needs GTK 3 and WebKitGTK 4.1 development packages. On Debian or
  Ubuntu install `build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev
  libxdo-dev`. The file picker uses the desktop portal.
- macOS uses the system WebKit and Xcode command line tools.

```sh
cargo run --locked
cargo build --release --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test --workspace --release
```

Run the form validation tests with Node.js 20 or later using `node --test --test-concurrency=2 ui/tests/*.test.js`.

## Password generation performance

Run the four word styles one at a time to see their individual timings.

```sh
cargo test --release Should_Generate_10000 -- --nocapture --test-threads=1
```

Each test requires 10,000 passwords in under one second with all other
settings at their defaults. Timing includes generator setup and batch
generation. The tests load the dictionary before timing and check every
password afterward.

## Unit test coverage

On Ubuntu, install the Linux build dependencies above, then run

```sh
sudo apt-get install python3 xvfb xauth
rustup component add llvm-tools-preview
python3 scripts/coverage.py
```

The script runs the Rust unit tests and a native window test under Xvfb
with a private clipboard and temporary settings. It measures Linux line
coverage for Rust code in `src/`, excluding `tests.rs` files. The Wayland
title bar test requires a Wayland session and runs separately.

Open `target/coverage/html/index.html` for line-by-line results or import
`target/coverage/lcov.info` into a coverage viewer. GitHub Actions runs the
same script on pushes and pull requests, uploads both reports, and fails
the check if line coverage falls below 90%.

## Release packages

For all six builds, select **Actions → Build releases → Run workflow** on
GitHub. Each job runs the Bash script and uploads its package for download.
After downloading a Linux artifact, extract it and run `chmod +x *.AppImage`
in the extraction directory.

For local builds, run `./packaging/build-releases.sh` on the target OS.
Linux builds the host architecture. Windows and Mac build both by default.
Pass one or more target names to select specific packages in `artifacts/`.

| Target | Package |
| --- | --- |
| `linux-x86_64` | Stingray-Generate-Password-Linux-x86_64.AppImage |
| `linux-arm64` | Stingray-Generate-Password-Linux-arm64.AppImage |
| `windows-x86_64` | Stingray-Generate-Password-Windows-x86_64.zip |
| `windows-arm64` | Stingray-Generate-Password-Windows-arm64.zip |
| `mac-x86_64` | Stingray-Generate-Password-Mac-x86_64.zip |
| `mac-arm64` | Stingray-Generate-Password-Mac-arm64.zip |

- Linux needs the build dependencies above, `curl` and `squashfs-tools`.
  The script verifies and caches the AppImage runtime in `target/appimage/`.
  The destination system needs GTK 3 and WebKitGTK 4.1.
- On Windows use Git Bash with Visual Studio C++ tools for x64 and ARM64.
  Run `rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc`.
  The ZIP contains the executable and requires WebView2 on the destination.
- On Mac run `rustup target add x86_64-apple-darwin aarch64-apple-darwin`.
  The ZIP contains an ad hoc signed .app without Apple notarization.

## Settings and diagnostics

The application saves its theme and valid generation settings in
`StingrayGeneratePassword/settings.json` under the OS configuration
directory. It uses its own profile, separate from the original .NET app.
The generated batch and check field are excluded from preferences.

**Help → View Log Files** opens the local data directory's
`StingrayGeneratePassword/Logs` folder. Up to five daily files are kept.
The first entry on each launch includes the application name and version.
Before each batch, the app logs all validated settings, including the
special character set and dark mode. Generated passwords, passwords
entered for checking and clipboard contents are excluded. Error reports
include the current settings, including unsaved edits, once the app has
loaded its preferences.

Reports also include the build target, Rust compiler version, Git commit
when available, detected installation type, OS and kernel, OS and process
architectures, available processors and memory, app memory usage, WebView
version, and whether the error was fatal and occurred on the UI thread.
Release reports include the source file, line, column and a stack trace
without requiring `RUST_BACKTRACE`. For handled errors the location is
where the app captured the failure. For caught panics it is the panic site.
Optimizations and missing symbols can limit the detail in individual frames.
Keep the PDB next to the Windows MSVC executable. Native macOS packaging
saves a separate matching dSYM archive for debugging.
On Linux, reports include the desktop environment and session type when
available. Desktop reports include the active window, theme, screen
resolution, scaling, language and time zone.

When launched from RustRover, the app also writes logs to the console
and offers **Help → Test Error Dialog**. This triggers a caught panic
with the message `This is a test`. Choose **Show Details** to see the panic
location and stack trace.

An error dialog offers a Markdown preview, clipboard copy and local save.
Review any description you enter before sharing it. The GitHub action
opens a blank issue form without uploading the report.

## Source layout

- `src/options.rs`, `generator.rs` and `syllables.rs` implement the rules.
- `src/dictionary.rs` indexes both lists and computes feasible word lengths.
- `src/storage.rs` and `diagnostics.rs` handle preferences and local logs.
- `src/main.rs` and `desktop.rs` connect the desktop window to the embedded
  HTML, CSS and JavaScript in `ui/`. No Node build step is required.
