#!/usr/bin/env python3
"""Which files the feature branches merged since BASE touched, and which were changed on both
sides of a merge (where merge friction comes from). Read-only, from git.

    python3 -B tools/metrics/merges.py [BASE] [HEAD]

BASE defaults to 2cd20de (the last maintainability commit)."""
import collections
import subprocess
import sys

BASE = sys.argv[1] if len(sys.argv) > 1 else "2cd20de"
HEAD = sys.argv[2] if len(sys.argv) > 2 else "HEAD"


def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout


def names(a, b):
    return {f for f in git("diff", "--name-only", f"{a}...{b}").split() if f}


def main():
    merges = git("rev-list", "--merges", f"{BASE}..{HEAD}").split()
    branch = collections.Counter()
    both = collections.Counter()
    n = 0
    for m in merges:
        parents = git("rev-list", "--parents", "-n1", m).split()[1:]
        if len(parents) != 2:
            continue
        p1, p2 = parents
        # skip "merge main into the branch" merges: their second side is main itself
        subj = git("log", "-1", "--format=%s", m)
        if "Merge branch 'main'" in subj:
            continue
        n += 1
        theirs, ours = names(p1, p2), names(p2, p1)
        branch.update(theirs)
        both.update(theirs & ours)
    print(f"{n} merges in {BASE}..{HEAD}\n")
    print("| file | branches that changed it | merges where both sides changed it |")
    print("|---|---|---|")
    for f, c in sorted(branch.items(), key=lambda x: (-both[x[0]], -x[1]))[:45]:
        print(f"| {f} | {c} | {both[f]} |")


if __name__ == "__main__":
    main()
