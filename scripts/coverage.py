"""Collect Linux Rust line coverage, including the native window test."""
import json
import os
from pathlib import Path
import subprocess
import tempfile


def output(*args):
    return subprocess.check_output(args, text=True)


os.chdir(Path(__file__).resolve().parents[1])
host = next(line.split()[1] for line in output("rustc", "-vV").splitlines()
            if line.startswith("host:"))
tools = Path(output("rustc", "--print", "sysroot").strip()) / "lib/rustlib" / host / "bin"
if not (tools / "llvm-cov").exists():
    raise SystemExit("Install coverage tools with rustup component add llvm-tools-preview")

# Instrument the application only, reusing Cargo's normal dependency builds.
build = output("cargo", "rustc", "--locked", "--tests", "--message-format=json-render-diagnostics",
               "--", "-C", "instrument-coverage")
(binary,) = [item["executable"] for item in map(json.loads, build.splitlines())
             if item.get("executable") and item["profile"]["test"]]
report = Path("target/coverage").resolve()
report.mkdir(parents=True, exist_ok=True)
profile = report / "coverage.profdata"
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    env = dict(os.environ, LLVM_PROFILE_FILE=str(root / "unit.profraw"))
    subprocess.run([binary], env=env, check=True)
    env.update(LLVM_PROFILE_FILE=str(root / "native.profraw"), GDK_BACKEND="x11",
               STINGRAY_PRIVATE_DISPLAY="1", XDG_CONFIG_HOME=str(root / "config"),
               XDG_CACHE_HOME=str(root / "cache"), XDG_DATA_HOME=str(root / "data"))
    subprocess.run(["xvfb-run", "-a", binary, "--ignored", "--exact",
                    "tests::Should_Open_The_Native_Window_And_Exit_After_Ready"], env=env, check=True, timeout=60)
    subprocess.run([tools / "llvm-profdata", "merge", "-sparse", root / "unit.profraw",
                    root / "native.profraw", "-o", profile], check=True)

args = [binary, f"-instr-profile={profile}", r"-ignore-filename-regex=/tests\.rs$", "src"]
cov = tools / "llvm-cov"
subprocess.run([cov, "report", *args], check=True)
(report / "lcov.info").write_text(output(cov, "export", "-format=lcov", *args))
subprocess.run([cov, "show", "-format=html", f"-output-dir={report / 'html'}", *args], check=True)
lines = json.loads(output(cov, "export", "-summary-only", *args))["data"][0]["totals"]["lines"]
print(f"Line coverage: {lines['covered']}/{lines['count']} ({lines['percent']:.2f}%)")
if lines["covered"] * 100 < lines["count"] * 90:
    raise SystemExit("Line coverage is below 90%")

# Shields endpoint served with the documentation for the main branch.
(report / "coverage.json").write_text(json.dumps({
    "schemaVersion": 1, "label": "coverage",
    "message": f"{lines['percent']:.2f}%", "color": "brightgreen",
}))
