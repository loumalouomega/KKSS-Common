"""Read-only inventory of KKSS and its pinned Git objects. Python 3.9+, Git."""
from collections import defaultdict
from pathlib import Path
import argparse
import re
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("kkss", type=Path)
parser.add_argument("--rev", default="71cde79c5550e42083a8d6205fbc538603c34568")
args = parser.parse_args()


def git(repo, *args):
    return subprocess.check_output(["git", "-C", repo, *args])


def tree(repo, rev):
    for row in git(repo, "ls-tree", "-r", "-z", rev).split(b"\0"):
        if row:
            meta, name = row.decode().split("\t", 1)
            mode, kind, oid = meta.split()
            yield kind, name, oid


root = args.kkss
commit = git(root, "rev-parse", "--verify", args.rev + "^{commit}").decode().strip()
pins = {name: oid for kind, name, oid in tree(root, commit) if kind == "commit"}
repos = {"KKSS": (root, commit)}
for name in ("cad", "mesh", "problemtypes"):
    repos[name] = (root / name, pins[name])

# Restrict the Rust scan to simple top-level numeric functions. Exact body
# matches include comments and whitespace. No attempt to prove equivalence.
fn = re.compile(rb"^(?:pub(?:\(crate\))? )?fn (hypot[23]|js_m(?:in|ax)|js_round|round)\([^\n]*?\{(.*?)^\}", re.M | re.S)
bodies = defaultdict(lambda: defaultdict(list))
blobs = defaultdict(list)
for label, (repo, rev) in repos.items():
    rs = []
    wasm = []
    for kind, name, oid in tree(repo, rev):
        if kind != "blob":
            continue
        if name.endswith(("kkss_core.wasm", "cad_core_bg.wasm", "mdpa_core_bg.wasm")):
            wasm.append((name, oid))
        if name.endswith((".ts", ".rs", ".mjs")):
            blobs[oid].append((label, name))
        if name.startswith("crates/") and "/src/" in name and name.endswith(".rs"):
            rs.append((name, oid))
    print(label, rev, len(rs), "Rust source files")
    for path, oid in wasm:
        print("  ", path, len(git(repo, "cat-file", "blob", oid)), "bytes", oid[:12])
    for path, oid in rs:
        for match in fn.finditer(git(repo, "cat-file", "blob", oid)):
            bodies[match[1].decode()][match[2]].append(label + "/" + Path(path).name)

print("\nByte-identical files across repositories")
total = 0
for oid, paths in sorted(blobs.items(), key=lambda entry: entry[1]):
    if len({label for label, _ in paths}) < 2:
        continue
    source = git(repos[paths[0][0]][0], "cat-file", "blob", oid)
    lines = len(source.splitlines())
    total += lines * (len(paths) - 1)
    print(f"{lines:4}", " = ".join(label + "/" + path for label, path in paths))
print("Extra physical lines, including comments and declarations:", total)
for name, variants in sorted(bodies.items()):
    print("\n", name, sum(map(len, variants.values())), "definitions,", len(variants), "distinct bodies")
    for group in variants.values():
        print("  ", ", ".join(group))
