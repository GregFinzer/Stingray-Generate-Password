# Getting Started

Complete [environment setup](EnvironmentSetup.md) and open the folder containing `Cargo.toml`. For Rider and Visual Studio see the [project guide](../GettingStarted.md).

## Build, run and test

In **VS Code**, use **Terminal → New Terminal**. In **RustRover**, use **View → Tool Windows → Terminal**. Run the commands below at the repository root. The last column also gives RustRover shortcuts.

| Task | VS Code terminal | RustRover terminal or action |
| --- | --- | --- |
| Build | `cargo build --locked` | `cargo build --locked` or **Build → Build Project** |
| Run | `cargo run --locked` | `cargo run --locked` or click the run icon beside `main` in `src/main.rs` |
| Rust tests | `cargo test --locked` | `cargo test --locked` or run a single test from its gutter icon |
| Format | `cargo fmt --all` | `cargo fmt --all` |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| Audit dependencies | `cargo audit` | `cargo audit` |

Close the app before using the same terminal again. A debug build goes to `target/debug`. For optimized builds use `cargo build --release --locked` and `cargo test --release --locked`.

In either editor, run both JavaScript test files separately from Cargo.

```sh
node --test --test-concurrency=2 ui/tests/editing.test.js ui/tests/validation.test.js
```

### Formatting, Clippy and audit

Use `cargo fmt --all -- --check` to check formatting without writing files. Clippy treats warnings as errors with the flags above. Install the audit subcommand once with `cargo install cargo-audit --locked`. Run `cargo audit` from the directory containing `Cargo.lock` with network access to refresh the advisory database. Review affected versions and retest after dependency changes.

### Linux coverage

On Ubuntu with the build dependencies installed, run the same [coverage script](../../scripts/coverage.py) as CI.

```sh
sudo apt install python3 xvfb xauth
rustup component add llvm-tools-preview
python3 scripts/coverage.py
```

The script runs unit tests and the ignored native window test on a private Xvfb display. It enforces 90% Rust line coverage under `src`, excluding `tests.rs` files. Open `target/coverage/html/index.html` or import `target/coverage/lcov.info`. In a Wayland session, run the separate title bar test with `cargo test --locked Should_Allow_Wayland_Titlebar_Button_Clicks -- --ignored`.

## Package the application

Use the [packaging prerequisites](EnvironmentSetup.md#packaging-prerequisites) for each host. The [script](../../packaging/build-releases.sh) writes files to `artifacts/` and replaces matching package names. Pass a single target to build only that architecture.

### Windows

Run in Git Bash with both MSVC architectures installed.

```sh
rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc
bash packaging/build-releases.sh windows-x86_64 windows-arm64
```

Each Windows ZIP contains **Stingray Generate Password.exe** and its PDB. Test the extracted build on a system with WebView2.

### Linux

Run on a native x86_64 or arm64 host. With no arguments the script picks the host architecture. Use one host per architecture.

```sh
bash packaging/build-releases.sh
```

The script verifies the runtime in `target/appimage/` and creates an executable AppImage. A checksum failure stops packaging. Verify the upstream runtime before updating a pin. Test with GTK 3 and WebKitGTK 4.1 installed on the destination.

### macOS

Run in Terminal on a Mac.

```sh
rustup target add x86_64-apple-darwin aarch64-apple-darwin
bash packaging/build-releases.sh mac-x86_64 mac-arm64
```

Each target produces an ad hoc signed application ZIP and a matching dSYM ZIP. Keep the symbols for troubleshooting. The script does not notarize the app.

### Build all six packages in GitHub Actions

With workflow access, select **Actions → Build releases → Run workflow**. Download artifacts from the completed run. The [workflow](../../.github/workflows/build-releases.yml) uploads artifacts without publishing a GitHub Release. Extract the outer archive and follow the [installation steps](../../README.md#installation) to smoke-test each package.
