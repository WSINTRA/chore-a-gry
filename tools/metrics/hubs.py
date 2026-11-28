#!/usr/bin/env python3
"""How many of the shared hub files each merge into main had to touch, and how many told golden
channels it re-blessed: every merge on main's first-parent line against its first parent.
Read-only, from git.

    python3 -B tools/metrics/hubs.py [BASE] [HEAD]

Without BASE, the last 30 merges before HEAD. tools/maint/contracts.py takes its "hub files per
merge" (the score's change-coupling input) from `per_merge` here."""
import os
import subprocess
import sys

# the files a gameplay feature has had to be wired into
HUBS = ['core/src/sim.rs', 'core/src/app.rs', 'core/src/render.rs', 'core/src/js.rs', 'core/src/lib.rs', 'core/src/story/director.rs',
        'executor-wasm/main.js', 'harness/hw.mjs', 'harness/README.md']
TOLD = 'core/src/app/golden/'
LAST = 30


def per_merge(repo, base=None, head='HEAD'):
    """[(short hash, subject, hubs touched, told channels touched)], newest first."""
    def git(*a):
        r = subprocess.run(['git', '-C', repo, *a], capture_output=True, text=True)
        if r.returncode:
            raise SystemExit(f'hubs.py: git {" ".join(a)} failed: {r.stderr.strip()}')
        return r.stdout

    for h in HUBS:
        if not os.path.exists(os.path.join(repo, h)):
            raise SystemExit(f'hubs.py: the hub file {h} is gone: the list HUBS (tools/metrics/hubs.py) is stale; name where its wiring went')
    span = [f'{base}..{head}'] if base else [f'-{LAST}', head]
    rows = []
    for line in git('log', '--first-parent', '--merges', '--format=%h\t%s', *span).splitlines():
        m, subj = line.split('\t', 1)
        files = git('diff', '--name-only', f'{m}^1', m).split('\n')
        rows.append((m, subj, [h for h in HUBS if h in files], sum(1 for f in files if f.startswith(TOLD) and f.endswith('.told'))))
    if not rows:
        raise SystemExit(f'hubs.py: no merges in {" ".join(span)}')
    return rows


def main():
    args = sys.argv[1:]
    repo = os.environ.get('REPO', os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
    rows = per_merge(repo, *args[:2])
    print(f'| merge | hubs (of {len(HUBS)}) | told channels | which hubs |')
    print('|---|---|---|---|')
    for m, subj, hubs, told in sorted(rows, key=lambda r: (-len(r[2]), -r[3])):
        print(f'| {m} {subj[:70]} | {len(hubs)} | {told} | {", ".join(os.path.basename(h) for h in hubs)} |')
    print(f'\nMean: {sum(len(r[2]) for r in rows) / len(rows):.1f} hub files and {sum(r[3] for r in rows) / len(rows):.1f} told channels per merge, over {len(rows)} merges.')


if __name__ == '__main__':
    main()
