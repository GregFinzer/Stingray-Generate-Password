# Build, Test and Package

## Verify a checkout

Run in Bash from the repository root after [installing the tools](Environment-Setup.md).

```bash
cargo build --locked --release
cargo fmt --all -- --check
cargo test --locked
node --test --test-concurrency=2 ui/tests/*.test.js
cargo clippy --locked --all-targets -- -D warnings
cargo audit
```

On Linux, install Xvfb, xauth and Python 3, then run `rustup component add llvm-tools-preview` and `python3 scripts/coverage.py`. The script runs the ignored native window test under Xvfb and enforces 90% Rust line coverage. Inspect `target/coverage/html/index.html` and `target/coverage/lcov.info`.

## Produce release artifacts

Use the [platform commands](Getting-Started.md#package-the-application) on a matching host. Without arguments the script targets the host CPU on Linux and both architectures on Windows and Mac. Install the corresponding Rust targets and native build tools first.

| Host | Output in `artifacts/` |
| --- | --- |
| Windows | ZIP with the executable and MSVC symbols |
| Mac | ZIP with the app bundle and a separate dSYM ZIP |
| Linux | Executable AppImage |

For all six builds, select **Actions → Build releases → Run workflow** on GitHub. The workflow uploads build artifacts. Publishing a release is a separate step. Extract each package on a matching system, generate a batch, check a result and restart to verify settings persistence.

## Preview and publish documentation

Use Python 3.12 in a virtual environment. Install the same versions as the Pages workflow.

```bash
python -m pip install -r scripts/docs-requirements.txt
python -m mkdocs build --strict
python -m mkdocs serve
```

Open the local URL printed by MkDocs. The site uses `Documentation/Index.md` as its home page. Keep navigation in `mkdocs.yml` aligned with the index. In repository **Settings → Pages**, select **GitHub Actions** as the source. A push to `main`, including a merged pull request, builds and deploys the site. Use the manual workflow to redeploy.
