# Build, Test and Package

## Verify a checkout

Run in Bash from the repository root after [installing the tools](Environment-Setup.md).

```bash
cargo build --locked --release
cargo fmt --all -- --check
cargo test --locked
bash scripts/test-pipeline.sh
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo audit
```

On Linux with Python 3.11 or later, run `rustup component add llvm-tools-preview` and `python3 scripts/coverage.py`. The script enforces 90% Rust line coverage outside the native UI entry point (`src/main.rs`) and test code. Inspect `target/coverage/html/index.html` and `target/coverage/lcov.info`.

CI skips UI tests. To check forms locally, run `node --test --test-concurrency=2 ui/tests/*.test.js`. For the Wayland test, install Weston and run `bash scripts/wayland.sh`.

## Pipeline setup

1. Enable GitHub Actions, code scanning, GitHub Pages and merge commits on the repository.
2. Set the Actions secret `PIPELINE_TOKEN` to a repository-scoped token with Contents write access so revision commits trigger CI. Configure the same secret for Dependabot if its PRs run under Dependabot restrictions.
3. Require a pull request and the `validate` status check on `main`. Require branches to be current before merging.
4. Open feature PRs against `main`. The revision workflow edits the package version in both Cargo files on same-repository branches. Fork authors must increment the revision themselves. If two PRs propose the same revision, update the second after the first merges. The validation job rejects stale versions.
5. Review the CI run summary or download `test-results` for detailed logs and coverage. Use a merge commit to publish a release. Direct pushes without a merge commit, squash merges and rebases skip publication. Release notes link to the current CI run and include commits since the previous tag, or the full history for the first release.

## Produce release artifacts

Use the [platform commands](Getting-Started.md#package-the-application) on a matching host. Without arguments the script targets the host CPU on Linux and both architectures on Windows and Mac. Install the corresponding Rust targets and native build tools first.

| Host | Output in `artifacts/` |
| --- | --- |
| Windows | Per-user `-Installer.exe` installer and ZIP with the executable and MSVC symbols |
| Mac | ZIP with the app bundle |
| Linux | AppImage, Debian `.deb`, Fedora `.rpm` and Arch Linux `.pkg.tar.zst` |

For each Linux target, the script uses the same release binary for all four formats. nFPM reads the package metadata and distribution dependencies from the template in `packaging/nfpm.yaml`. The native packages install `/usr/bin/stingray-generate-password`, a desktop launcher, the application icon and the license.

Flatpak and PortableApps.com are built separately, never in the release pipeline. See [Manual Packaging and Store Submission](Manual-Packaging.md) for building on Windows, testing, attaching the portable installer to GitHub Releases, and submitting to stores.

After CI passes on a merge into `main`, **Build releases** builds x86_64 and ARM64 packages for all three platforms. It publishes the release with the packages and `SHA256SUMS` only after all six builds succeed. To build the same artifacts without publishing a release, select **Actions → Build releases → Run workflow** on GitHub. Install or extract each package on a matching system, generate a batch, check a result and restart to verify settings persistence.

## Refresh packaging icons

The canonical artwork is `docs/images/Logo.png`. After replacing it with a square 512×512 RGBA PNG, run `python3 scripts/package-icons.py` with Pillow installed to regenerate the native, Flatpak and PortableApps.com icon variants.

## Refresh interface screenshots

Run from the repository root in a normal graphical-capable development environment. The script uses the embedded HTML, CSS and JavaScript with synthetic data, so no real passwords or user settings are captured.

```bash
python3 -m venv target/screenshot-env
target/screenshot-env/bin/pip install playwright
target/screenshot-env/bin/python scripts/refresh-screenshots.py
```

If Google Chrome is not installed, run `target/screenshot-env/bin/playwright install chromium` before the capture. The native save and startup error dialogs are unchanged by the theme selector.

## Preview and publish documentation

Use Python 3.12 in a virtual environment. Install the same versions as the Pages workflow.

```bash
python -m pip install -r scripts/docs-requirements.txt
python -m mkdocs build --strict
python -m mkdocs serve
```

Open the local URL printed by MkDocs. The site uses `docs/Index.md` as its home page. Keep navigation in `mkdocs.yml` aligned with the index. In repository **Settings → Pages**, select **GitHub Actions** as the source. When CI passes on `main`, Pages deploys the site and the coverage badge from that CI run independently of packaging. Use the manual workflow to redeploy.
