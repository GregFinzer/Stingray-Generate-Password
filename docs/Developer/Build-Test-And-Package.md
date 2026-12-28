# Build, Test and Package

## Verify a checkout

Run in Bash from the repository root after [installing the tools](Environment-Setup.md).

```bash
cargo build --locked --release
cargo fmt --all -- --check
cargo test --locked
node --test --test-concurrency=2 ui/tests/*.test.js
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo audit
```

On Linux, install Xvfb, xauth and Python 3, then run `rustup component add llvm-tools-preview` and `python3 scripts/coverage.py`. The script runs the ignored native window test under Xvfb and enforces 90% Rust line coverage. Inspect `target/coverage/html/index.html` and `target/coverage/lcov.info`.

For the full UI suite, install Weston and run `bash scripts/wayland.sh` as well.

## Pipeline setup

1. Install the workflows on `main`, `qa` and `develop` before opening feature PRs. Enable GitHub Actions, code scanning, GitHub Pages and merge commits. Keep the promotion branches after merges.
2. Set the repository Actions secret `PIPELINE_TOKEN` to a token scoped to this repository with Actions read, Contents write and Pull requests write. Include Workflows write for promotions that modify workflows. The token lets automated commits and PRs start the next checks. Configure the same secret for Dependabot if its PRs run the revision workflow under Dependabot restrictions.
3. Require a pull request and the `validate` status check on all three branches. Require branches to be current before merging feature PRs into `develop`. Allow merge commits from `develop` into `qa` and from `qa` into `main`. Requiring those branches to include the downstream merge commits would prevent automatic promotion.
4. Open feature PRs against `develop`. The revision workflow edits the package version in both Cargo files on same-repository branches. Fork authors must increment the revision themselves. If two PRs propose the same revision, update the second after the first merges. The validation job rejects stale versions.
5. Review the CI run summary or download `test-results` for detailed logs and coverage. Each promotion requires a successful source push and validation of its proposed merge. A QA merge into `main` publishes a release using the exact Cargo version and links to the QA run. The first release includes the full commit history.

## Produce release artifacts

Use the [platform commands](Getting-Started.md#package-the-application) on a matching host. Without arguments the script targets the host CPU on Linux and both architectures on Windows and Mac. Install the corresponding Rust targets and native build tools first.

| Host | Output in `artifacts/` |
| --- | --- |
| Windows | ZIP with the executable and MSVC symbols |
| Mac | ZIP with the app bundle and a separate dSYM ZIP |
| Linux | Executable AppImage |

After a QA merge into `main`, CI builds x86_64 and ARM64 packages for all three platforms. It publishes the release with the packages, Mac debug symbols and `SHA256SUMS` only after all six builds succeed. To build the same artifacts without publishing a release, select **Actions → Build releases → Run workflow** on GitHub. Extract each package on a matching system, generate a batch, check a result and restart to verify settings persistence.

## Preview and publish documentation

Use Python 3.12 in a virtual environment. Install the same versions as the Pages workflow.

```bash
python -m pip install -r scripts/docs-requirements.txt
python -m mkdocs build --strict
python -m mkdocs serve
```

Open the local URL printed by MkDocs. The site uses `docs/Index.md` as its home page. Keep navigation in `mkdocs.yml` aligned with the index. In repository **Settings → Pages**, select **GitHub Actions** as the source. A push to `main`, including a merged pull request, builds and deploys the site. Use the manual workflow to redeploy.
