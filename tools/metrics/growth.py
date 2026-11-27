#!/usr/bin/env python3
"""Lines per file and per module at two commits, read from git (no checkout, no build).

    python3 -B tools/metrics/growth.py [BASE] [HEAD]

BASE defaults to 2cd20de, the last maintainability commit (AGILE.md score row 6.3).
Prints the code files over 1500 lines at HEAD, and the growth per module between the two."""
import collections
import subprocess
import sys

BASE = sys.argv[1] if len(sys.argv) > 1 else "2cd20de"
HEAD = sys.argv[2] if len(sys.argv) > 2 else "HEAD"
EXT = (".rs", ".mjs", ".js", ".wgsl", ".wesl", ".py", ".txt", ".md")
ROOTS = ("core/", "map/", "webgpu/src", "harness/", "executor-wasm/", "story/", "tools/", "assets/", "docs/")
SPLIT = ("town", "sim", "story", "render", "roads", "app", "jobs", "tex", "ragdoll")


def sizes(rev):
    out = {}
    files = subprocess.run(["git", "ls-tree", "-r", "--name-only", rev],
                           capture_output=True, text=True, check=True).stdout.split()
    for f in files:
        if not f.endswith(EXT) or not f.startswith(ROOTS):
            continue
        if "/out/" in f or "pkg" in f or "node_modules" in f:
            continue
        blob = subprocess.run(["git", "show", f"{rev}:{f}"], capture_output=True, check=True).stdout
        out[f] = blob.count(b"\n")
    return out


def module(f):
    p = f.split("/")
    # (the core is chore_core in core/src and, since M19, chore_map in map/src: one tree here,
    # so that a module counts the same on either side of the split)
    if f.startswith(("core/src/", "map/src/")):
        top = p[2].removesuffix(".rs")
        return "core+map src/" + (top if top in SPLIT else "(other)")
    if f.startswith(("core/map/", "map/data/")):
        return "map data"
    if f.startswith(("core/", "map/")):
        return p[0] + "/" + p[1]
    if f.startswith("harness/"):
        if len(p) == 2:
            return "harness/*.mjs" if f.endswith(".mjs") else "harness/(top docs)"
        return "harness/" + p[1]
    if p[0] == "webgpu":
        return "webgpu/src"
    return p[0]


def main():
    a, b = sizes(BASE), sizes(HEAD)
    print(f"## Code files over 1500 lines at {HEAD} (lines now | at {BASE})\n")
    for f, n in sorted(b.items(), key=lambda x: -x[1]):
        if n > 1500 and f.endswith((".rs", ".mjs", ".js", ".py")):
            print(f"| {f} | {n} | {a.get(f, 0)} |")
    agg = collections.defaultdict(lambda: [0, 0, 0, 0])
    for f in set(a) | set(b):
        m = agg[module(f)]
        m[0] += a.get(f, 0)
        m[1] += b.get(f, 0)
        m[2] += f not in a
        m[3] += f in b
    print(f"\n## Growth per module {BASE}..{HEAD}\n")
    print("| module | lines before | lines now | change | % | new files | files now |")
    print("|---|---|---|---|---|---|---|")
    for name, (x, y, new, n) in sorted(agg.items(), key=lambda kv: kv[1][0] - kv[1][1]):
        if x or y:
            pct = f"{(y - x) / x * 100:+.0f}%" if x else "new"
            print(f"| {name} | {x} | {y} | {y - x:+} | {pct} | {new} | {n} |")
    for pre in (("core/src/", "map/src/"), ("webgpu/src/",)):
        ta = sum(v for k, v in a.items() if k.startswith(pre) and k.endswith(".rs"))
        tb = sum(v for k, v in b.items() if k.startswith(pre) and k.endswith(".rs"))
        print(f"\n{' + '.join(pre)} .rs lines: {ta} -> {tb} ({(tb - ta) / ta * 100:+.0f}%)")


if __name__ == "__main__":
    main()
