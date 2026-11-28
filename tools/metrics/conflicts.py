#!/usr/bin/env python3
"""Which merges since BASE really conflicted, and in which files: every two-parent merge replayed
with `git merge-tree` (nothing is checked out or written to the work tree). Read-only, from git.

    python3 -B tools/metrics/conflicts.py [BASE] [HEAD] [--hunks FILE]

BASE defaults to f3c13cd (M19). With --hunks FILE, the conflict hunks of that file are printed
for each merge it conflicted in."""
import collections
import re
import subprocess
import sys

args = [a for a in sys.argv[1:] if not a.startswith("--")]
BASE = args[0] if len(args) > 0 else "f3c13cd"
HEAD = args[1] if len(args) > 1 else "HEAD"
HUNKS = sys.argv[sys.argv.index("--hunks") + 1] if "--hunks" in sys.argv else None


def git(*a, ok=(0,)):
    r = subprocess.run(["git", *a], capture_output=True, text=True)
    if r.returncode not in ok:
        sys.exit(f"conflicts.py: git {' '.join(a)} failed ({r.returncode}): {r.stderr.strip()}")
    return r.returncode, r.stdout


def replay(p1, p2):
    """(tree, files in conflict) of merging p2 into p1; no files: it merged cleanly."""
    code, out = git("merge-tree", "--write-tree", "--name-only", "--no-messages", p1, p2, ok=(0, 1))
    lines = out.split("\n")
    return lines[0], ([f for f in lines[1:] if f] if code == 1 else [])


def hunks(tree, path):
    _, text = git("show", f"{tree}:{path}")
    return re.findall(r"^<<<<<<<.*?^>>>>>>>[^\n]*\n", text, flags=re.S | re.M)


def main():
    _, out = git("rev-list", "--merges", "--parents", f"{BASE}..{HEAD}")
    merges = [l.split() for l in out.splitlines() if len(l.split()) == 3]
    files = collections.Counter()
    hit = []
    for m, p1, p2 in merges:
        tree, bad = replay(p1, p2)
        if bad:
            hit.append((m, tree, bad))
            files.update(bad)
    print(f"{len(hit)} of {len(merges)} merges in {BASE}..{HEAD} conflicted\n")
    print("| file | merges it conflicted in |")
    print("|---|---|")
    for f, c in sorted(files.items(), key=lambda x: (-x[1], x[0])):
        print(f"| {f} | {c} |")
    print()
    for m, tree, bad in hit:
        _, subj = git("log", "-1", "--format=%h %s", m)
        print(f"{subj.strip()[:110]}\n    {' '.join(bad)}")
        if HUNKS in bad:
            for h in hunks(tree, HUNKS):
                print("".join("      " + l[:160] + "\n" for l in h.splitlines()))


if __name__ == "__main__":
    main()
