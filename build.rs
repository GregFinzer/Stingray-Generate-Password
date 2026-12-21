use std::{env, path::Path, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output.status.success().then_some(())?;
    Some(String::from_utf8(output.stdout).ok()?.trim().to_owned())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!(
        "cargo:rustc-env=BUILD_TARGET={}",
        env::var("TARGET").unwrap()
    );
    if let Ok(output) = Command::new(env::var_os("RUSTC").unwrap())
        .arg("--version")
        .output()
        && output.status.success()
    {
        println!(
            "cargo:rustc-env=RUST_VERSION={}",
            String::from_utf8_lossy(&output.stdout).trim()
        );
    }

    // Source archives may be unpacked inside an unrelated checkout.
    if !Path::new(".git").exists() {
        return;
    }
    // Watch both branch switches and commits, including in linked worktrees.
    let branch = git(&["symbolic-ref", "-q", "HEAD"]);
    for name in ["HEAD", "packed-refs"].into_iter().chain(branch.as_deref()) {
        if let Some(path) = git(&["rev-parse", "--git-path", name])
            && Path::new(&path).exists()
        {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    if let Some(sha) = git(&["rev-parse", "--verify", "HEAD"])
        && matches!(sha.len(), 40 | 64)
        && sha.bytes().all(|c| c.is_ascii_hexdigit())
    {
        println!("cargo:rustc-env=GIT_SHA={sha}");
    }
}
