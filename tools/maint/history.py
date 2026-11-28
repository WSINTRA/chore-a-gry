"""Change coupling from git history (main branch, first-parent and merged work).

- churn per file (lines added+deleted, commits) over non-merge commits; churn x size hotspots
- ripple width: files / areas touched per non-merge commit
- cross-area coupling: of commits touching core/src, how many also touch each client, harness, page, docs
- temporal coupling: file pairs changed together (support, confidence)
- merge-conflict hotspots: files changed on both sides of a merge (since the merge base)

Generated, data and binary files are excluded from file-level stats (game/assets*, Cargo.lock,
voice/, harness/scenarios/story-* which story.mjs writes).

Output: out/history.json, out/history.md
"""
import json
import re
import subprocess
from collections import Counter, defaultdict
from itertools import combinations

from common import OUT, REPO, md_table

SKIP = re.compile(r'^(game/assets|Cargo\.lock|.*package-lock\.json|voice/|harness/scenarios/story-|executor-wasm/data|data/)')


def git(*a):
    return subprocess.run(['git', '-C', REPO] + list(a), capture_output=True, text=True).stdout


def area(f):
    if f.startswith(('core/src/', 'map/src/')):
        return 'core'
    if f.startswith(('core/map/', 'map/data/')):
        return 'map-data'
    for p, a in (('game/', 'baked-assets'), ('webgpu/', 'webgpu'), ('executor-wasm/main.js', 'page'), ('executor-wasm/index.html', 'page'), ('executor-wasm/styles', 'page'),
                 # the page's own modules since it was split (gamepad.js, beta.js, dev.js, quality.js ...)
                 ('executor-wasm/', 'page'),
                 ('harness/scenarios/', 'scenarios'), ('harness/TASKS.md', 'tasks'), ('harness/tasks/', 'tasks'), ('harness/README.md', 'docs'), ('harness/', 'harness-code'), ('assets/', 'blender'),
                 ('story/', 'story'), ('docs/', 'docs'), ('CLAUDE.md', 'docs'), ('core/MAP.md', 'docs'), ('map/MAP.md', 'docs'), ('README.md', 'docs'), ('tools/', 'tools'), ('executor', 'executor')):
        if f.startswith(p):
            return a
    return 'other'


def commits():
    out = git('log', '--no-merges', '--numstat', '--format=@@%H %s')
    res = []
    cur = None
    for line in out.split('\n'):
        if line.startswith('@@'):
            if cur:
                res.append(cur)
            h, _, subj = line[2:].partition(' ')
            cur = {'hash': h, 'subject': subj, 'files': {}}
        elif line.strip() and cur is not None:
            parts = line.split('\t')
            if len(parts) == 3:
                a, d, f = parts
                if '=>' in f:
                    f = re.sub(r'\{[^}]*=> ([^}]*)\}', r'\1', f).replace('//', '/')
                n = (int(a) if a.isdigit() else 0) + (int(d) if d.isdigit() else 0)
                cur['files'][f] = n
    if cur:
        res.append(cur)
    return res


def merge_overlaps():
    out = git('log', '--merges', '--format=%H %P')
    hot = Counter()
    merges = 0
    for line in out.strip().split('\n'):
        if not line:
            continue
        parts = line.split()
        if len(parts) < 3:
            continue
        h, p1, p2 = parts[:3]
        base = git('merge-base', p1, p2).strip()
        if not base:
            continue
        a = set(git('diff', '--name-only', base, p1).split())
        b = set(git('diff', '--name-only', base, p2).split())
        both = {f for f in a & b if not SKIP.match(f)}
        merges += 1
        for f in both:
            hot[f] += 1
    return merges, hot


def main():
    cs = commits()
    existing = set(git('ls-files').split('\n'))
    churn = Counter()
    ncommits = Counter()
    for c in cs:
        for f, n in c['files'].items():
            if SKIP.match(f):
                continue
            churn[f] += n
            ncommits[f] += 1
    widths = []
    area_w = []
    co = Counter()
    core_commits = 0
    with_area = Counter()
    for c in cs:
        fs = [f for f in c['files'] if not SKIP.match(f)]
        if not fs:
            continue
        widths.append(len(fs))
        areas = {area(f) for f in fs}
        area_w.append(len(areas))
        code = sorted(f for f in fs if re.search(r'\.(rs|mjs|js|py|wesl)$', f) and f in existing)
        if len(code) <= 25:
            for a, b in combinations(code, 2):
                co[(a, b)] += 1
        if 'core' in areas:
            core_commits += 1
            for a in areas - {'core'}:
                with_area[a] += 1
    widths.sort()
    area_w.sort()

    def med(x):
        return x[len(x) // 2] if x else 0

    def pct(x, p):
        return x[min(len(x) - 1, int(p * len(x)))] if x else 0
    # coupling confidence
    pairs = []
    for (a, b), n in co.items():
        if n >= 4:
            pairs.append((a, b, n, n / ncommits[a], n / ncommits[b]))
    pairs.sort(key=lambda p: (-p[2], -max(p[3], p[4])))
    # hotspots: churn x current size
    size = {}
    for f in existing:
        if re.search(r'\.(rs|mjs|js|py|wesl)$', f) and not SKIP.match(f):
            try:
                size[f] = sum(1 for _ in open(f'{REPO}/{f}', errors='replace'))
            except OSError:
                pass
    hs = sorted(((f, ncommits[f], churn[f], size[f], ncommits[f] * size[f]) for f in size if ncommits[f]), key=lambda r: -r[4])
    merges, hot = merge_overlaps()
    md = ['## Change history (generated by history.py)', '',
          f'Non-merge commits: {len(cs)} (history spans {git("log", "--reverse", "--format=%ad", "--date=short").split()[0]} .. {git("log", "-1", "--format=%ad", "--date=short").strip()}); merges: {merges}.',
          f'Files per non-merge commit (code+docs, generated excluded): median {med(widths)}, p75 {pct(widths, 0.75)}, p90 {pct(widths, 0.9)}, max {widths[-1] if widths else 0}.',
          f'Areas per commit (core, webgpu, page, harness-code, scenarios, docs, tasks, blender, story, map-data ...): median {med(area_w)}, p90 {pct(area_w, 0.9)}.', '',
          f'### Of {core_commits} commits that touch core/src, the share that also touch ...', '']
    md.append(md_table([(a, n, f'{n / core_commits:.0%}') for a, n in with_area.most_common()], ['area', 'commits', 'share']))
    md += ['', '### Churn hotspots (commits x current lines)', '']
    md.append(md_table([(f, n, ch, sz, sc) for f, n, ch, sz, sc in hs[:20]], ['file', 'commits', 'lines churned', 'lines now', 'commits x lines']))
    md += ['', '### Temporal coupling: code files changed together in >= 4 commits (confidence = share of each file\'s commits)', '']
    md.append(md_table([(a, b, n, f'{ca:.0%}', f'{cb:.0%}') for a, b, n, ca, cb in pairs[:30]], ['file A', 'file B', 'together', 'of A', 'of B']))
    # cross-boundary pairs specifically
    xb = [(a, b, n, ca, cb) for a, b, n, ca, cb in pairs if area(a) != area(b)]
    md += ['', 'Cross-area pairs among them (the change crossed a boundary): ' + '; '.join(f'{a} + {b} ({n})' for a, b, n, _, _ in xb[:15])]
    md += ['', f'### Merge-conflict hotspots: files changed on both sides of a merge ({merges} merges)', '']
    md.append(md_table([(f, n) for f, n in hot.most_common(25)], ['file', 'merges where both sides changed it']))
    json.dump({'commits': len(cs), 'merges': merges, 'width_median': med(widths), 'width_p90': pct(widths, 0.9), 'areas_median': med(area_w),
               'core_commits': core_commits, 'with_area': dict(with_area), 'hotspots': hs[:40], 'pairs': pairs[:80], 'merge_hot': hot.most_common(60)},
              open(f'{OUT}/history.json', 'w'), indent=1)
    open(f'{OUT}/history.md', 'w').write('\n'.join(md) + '\n')
    print('\n'.join(md))


if __name__ == '__main__':
    main()
