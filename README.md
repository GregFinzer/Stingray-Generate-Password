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

## Settings and diagnostics

The application saves its theme and valid generation settings in
`StingrayGeneratePassword/settings.json` under the OS configuration
directory. It uses its own profile, separate from the original .NET app.
The generated batch and check field are excluded from preferences.

**Help → View Log Files** opens the local data directory's
`StingrayGeneratePassword/Logs` folder. Up to five daily files are kept.
When the process ancestry includes RustRover, application events also
go to console output. Logs use fixed event names and exclude passwords,
clipboard contents and settings values.

An error dialog offers a Markdown preview, clipboard copy and local save.
Review any description you enter before sharing it. The GitHub action
opens a blank issue form without uploading the report.

## Source layout

- `src/options.rs`, `generator.rs` and `syllables.rs` implement the rules.
- `src/dictionary.rs` indexes both lists and computes feasible word lengths.
- `src/storage.rs` and `diagnostics.rs` handle preferences and local logs.
- `src/main.rs` and `desktop.rs` connect the desktop window to the embedded
  HTML, CSS and JavaScript in `ui/`. No Node build step is required.
