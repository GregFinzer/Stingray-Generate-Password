# GitHub Actions Workflows

## Overview

CI checks pull requests targeting `main` and pushes to `main`. It calls the reusable Test suite and runs quality and security checks in parallel. When a pull request opens, Increment revision can also push a version update to the source branch, triggering a fresh CI run.

Build releases and Publish documentation listen for CI completion independently. Both require a successful push run on `main` whose tested commit still matches `github.sha` when the follow-up workflow starts. A manual build can also produce packages without publishing a release.

```mermaid
flowchart TD
    PR[Pull request to main] --> CI[CI]
    PR -->|Opened in this repository| Rev[Increment revision]
    Rev -->|Version commit if needed| CI
    Push[Push to main] --> CI
    CI --> Tests[Test suite]
    CI --> Checks[Quality, CodeQL and Gitleaks]
    Tests --> Validate[CI validation]
    Checks --> Validate
    Validate -->|Successful push at current main commit| Build[Build releases]
    Validate -->|Successful push at current main commit| Docs[Publish documentation]
    Tests -.->|test-results artifact| Docs
    Manual[Manual dispatch] --> Build
    Build --> Packages[Package artifacts]
    Packages -->|Automatic run on a merge commit| Release[GitHub Release]
    Docs --> Pages[GitHub Pages]
```

## Increment revision

`.github/workflows/revision.yml` runs once when a pull request opens against `main` from another branch in the same repository. Forks must supply their own version increase.

The job checks out the base commit with `PIPELINE_TOKEN`, configures the Git bot identity and verifies that the fetched pull request head matches the event. It runs the base commit's script against the pull request files.

```bash
git fetch --no-tags origin "refs/pull/$PR/head"
test "$(git rev-parse FETCH_HEAD)" = "$HEAD_SHA"
python3 scripts/revision.py --update "$BASE" "$HEAD_SHA" "$GITHUB_HEAD_REF"
```

If the proposed version already exceeds the base version, the script exits without changes. Otherwise, it increments the base version's revision by one, updates `Cargo.toml` and `Cargo.lock`, and pushes a commit to the source branch. It downloads and uploads no Actions artifacts.

## CI

`.github/workflows/coverage.yml` runs on pushes to `main` and when a pull request targeting `main` opens, receives new commits, reopens or becomes ready for review. A new pull request run cancels an older run for the same ref.

| Job | Commands and checks |
| --- | --- |
| Tests | Calls `tests.yml` to run the [Test suite](#test-suite). |
| Quality | Runs `cargo fmt --all -- --check`, installs Linux build dependencies, runs `cargo clippy --workspace --all-targets --locked -- -D warnings`, installs `cargo-audit` and runs `cargo audit`. |
| CodeQL | Initializes and analyzes Rust and JavaScript/TypeScript without building. Runs `jq -se` over `sarif-results/*.sarif` to print findings and fail if any exist. |
| Gitleaks | Checks out the full Git history and runs `gitleaks/gitleaks-action@v2` to scan for secrets. |
| Validate | Runs `jq -e 'all(.[]; .result == "success")' <<< "$RESULTS"` even if an earlier job failed. After all four jobs pass, pull requests also run `python3 scripts/revision.py --check "$BASE"` to require a newer application version. |

CI needs no artifacts from earlier runs. The CodeQL job reads its own SARIF files. The Test suite uploads `test-results` under the CI run ID, which lets Publish documentation retrieve the matching coverage badge.

## Test suite

`.github/workflows/tests.yml` runs only when called by another workflow through `workflow_call`. CI calls it on Ubuntu with a 30-minute timeout. It starts from the checked-out source and needs no earlier artifacts.

```bash
sudo apt-get update
sudo apt-get install -y libdbus-1-dev libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev
rustup component add llvm-tools-preview
python3 scripts/coverage.py 2>&1 | tee rust-tests.log
bash scripts/test-pipeline.sh 2>&1 | tee pipeline-tests.log
```

The coverage script runs instrumented Rust unit tests and fails below 90% line coverage. The pipeline script tests versioning and release behavior.

Even after a failure, the job uses `grep` to append available test and coverage summaries to `$GITHUB_STEP_SUMMARY`. It attempts to upload the following files as **test-results**. A failed run may have only some of them.

- `rust-tests.log` and `pipeline-tests.log`
- `target/coverage/html/` and `target/coverage/lcov.info`
- `target/coverage/coverage.svg`

## Build releases

`.github/workflows/build-releases.yml` packages the application after a qualifying CI push run or a manual dispatch. Packaging builds from source without downloading CI artifacts.

Linux runners install the Test suite's Linux libraries plus `squashfs-tools`, `flatpak` and `flatpak-builder`. Windows ARM64 and macOS builds use `rustup target add` for the additional Rust targets. Each matrix job runs `bash packaging/build-releases.sh ${{ matrix.target }}`, which invokes `cargo build --locked --release` for each target.

| Matrix target | Files in `artifacts/` |
| --- | --- |
| `linux-x86_64` and `linux-arm64` in separate jobs | One AppImage and one Flatpak bundle per architecture |
| `windows-x86_64` and `windows-arm64` in separate jobs | One ZIP and one PortableApps.com `.paf.exe` installer per architecture |
| `mac-x86_64 mac-arm64` in one job | One application ZIP and one debug symbols ZIP (`.dSYM.zip`) per architecture |

Linux jobs also run `bash packaging/build-flatpak.sh`. The script vendors Cargo's locked dependencies, builds offline inside the GNOME 50 SDK with its Rust extension, exports the application to a temporary repository, and creates a single-file Flatpak bundle. The runtime is supplied by Flathub; the app has no network or broad home-directory permission.

Windows jobs also run `packaging/build-portableapps.ps1 -Architecture x86_64` or `-Architecture arm64`. The script stages the corresponding MSVC executable, PortableApps.com metadata, icons and launcher configuration, downloads the versioned official Launcher Generator and Installer, and builds a `.paf.exe` installer. Its launcher redirects settings, logs and WebView data to the package's `Data` directory; WebView2 must be installed on the host.

Before compiling Rust on Windows, the workflow calls `./packaging/build-portableapps.ps1 -DownloadToolsOnly` to download and verify the two tools. The script selects one native `curl` executable (Windows runners can have both the system and Git copies) and uses HTTPS redirects instead of `Invoke-WebRequest` for binary downloads, whose browser-like user agent can cause SourceForge to return an HTML page instead of the requested executable (see [PowerShell issue #24425](https://github.com/PowerShell/PowerShell/issues/24425)). If ordinary URLs fail, the script can request the public SourceForge mirror-selection dialog and follow its freshly generated direct-download link for the exact requested release rather than hardcoding a temporary token. Download diagnostics include the selected executable, HTTP status, content type and byte count.

Both tools must match the SHA-256 hashes pinned from their official SourceForge download pages. If a mirror returns an error or mismatched file, the script tries alternate SourceForge mirrors and fails the job if none provides the verified release. Only verified files are promoted from temporary downloads; they are reverified during packaging and the tools are installed afresh. To diagnose downloads independently of a Rust build, run `./packaging/build-portableapps.ps1 -DownloadToolsOnly` in PowerShell 7. When upgrading the [Launcher Generator (2.2.9)](https://sourceforge.net/projects/portableapps/files/PortableApps.com%20Launcher/PortableApps.comLauncher_2.2.9.paf.exe/download) or [Installer (3.9.26)](https://sourceforge.net/projects/portableapps/files/PortableApps.com%20Installer/PortableApps.comInstaller_3.9.26.paf.exe/download), update both its version and pinned checksum in the script.

Each job uploads `artifacts/*` as `Stingray-Generate-Password-${{ matrix.target }}`. **Manual runs stop here.**

After all automatic builds succeed, the release job downloads and merges the five package artifacts into `artifacts/` and runs `bash scripts/release.sh`. The script skips commits without a second parent. For a merge commit, it reads the version from `Cargo.toml`, generates notes with `git log`, links to the CI run and verifies all twelve assets. It runs `sha256sum` to create `SHA256SUMS` and `gh release create` to publish the twelve files and checksum manifest under the version tag.

## Publish documentation

`.github/workflows/documentation.yml` builds the GitHub Pages site after a qualifying CI push run. It can deploy independently of packaging, including for a direct push to `main`.

The build uses Python 3.12 and runs the following commands.

```bash
python -m pip install -r scripts/docs-requirements.txt
python -m mkdocs build --strict
grep -Fq 'Repository: <a href="https://github.com/GregFinzer/Stingray-Generate-Password"' target/site/index.html
```

On `main`, the job downloads **test-results** from the triggering CI run into `reports/`. It copies the measured coverage badge into the site and verifies that the SVG title includes a percentage.

```bash
cp reports/target/coverage/coverage.svg target/site/
grep -Eq '<title>Rust unit coverage: [0-9]+[.][0-9]+%</title>' target/site/coverage.svg
```

The build uploads `target/site/` as the **github-pages** artifact. After a successful build on `main`, the deploy job uses `actions/deploy-pages@v4` to publish that artifact to [GitHub Pages](https://gregfinzer.github.io/Stingray-Generate-Password/).
