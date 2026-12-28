"""Update the Cargo revision without checking out or executing PR code."""
import os
import re
import subprocess
import sys
import tempfile
import tomllib


def git(*args, data=None):
    return subprocess.check_output(["git", *args], input=data, text=True).strip()


def version(manifest):
    value = tomllib.loads(manifest)["package"]["version"]
    if not re.fullmatch(r"\d+\.\d+\.\d+", value):
        raise ValueError("Expected major.minor.revision")
    return tuple(map(int, value.split(".")))


def update(base, head, branch):
    manifest = git("show", f"{head}:Cargo.toml")
    current = version(manifest)
    if current > base:
        return
    major, minor, revision = base
    new = f"{major}.{minor}.{revision + 1}"
    old = ".".join(map(str, current))
    git("read-tree", head)
    for path, prefix in [("Cargo.toml", ""), ("Cargo.lock", 'name = "stingray-generate-password"\n')]:
        source = git("show", f"{head}:{path}") + "\n"
        before = f'{prefix}version = "{old}"'
        if source.count(before) != 1:
            raise ValueError(f"Unexpected version in {path}")
        content = source.replace(before, f'{prefix}version = "{new}"')
        blob = git("hash-object", "-w", "--stdin", data=content)
        git("update-index", "--add", "--cacheinfo", f"100644,{blob},{path}")
    commit = git("commit-tree", git("write-tree"), "-p", head, "-m", f"Bump revision to {new}")
    git("push", "origin", f"{commit}:refs/heads/{branch}")


if __name__ == "__main__":
    base = version(git("show", f"{sys.argv[2]}:Cargo.toml"))
    if sys.argv[1] == "--check":
        if version(git("show", "HEAD:Cargo.toml")) <= base:
            sys.exit("Increase the application revision relative to the target branch")
    elif sys.argv[1] == "--update":
        with tempfile.TemporaryDirectory() as temp:
            os.environ["GIT_INDEX_FILE"] = os.path.join(temp, "index")
            update(base, sys.argv[3], sys.argv[4])
    else:
        sys.exit("Expected --check or --update")
