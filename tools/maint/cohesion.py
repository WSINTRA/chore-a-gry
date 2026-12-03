"""Cohesion: LCOM4 for the big impl types, file-level function clusters, and the Sim god object.

LCOM4 (Hitz & Montazeri): methods are nodes; two methods are linked when they use a common
self field or one calls the other. LCOM4 = number of connected components (1 = cohesive).
File clusters: functions in a file linked by calls (by name, unique within the file) and shared
self fields; components of size >= 3 are reported as separate 'concerns'.

Output: out/cohesion.json, out/cohesion.md
"""
import json
import re
from collections import defaultdict

from common import OUT, TEST_FILES, client_files, core_files, core_module, md_table, short, stripped
from rustlex import match_brace

CORE = [f for f in core_files() if core_module(f) not in TEST_FILES]
FN = re.compile(r'\bfn\s+(\w+)\s*(?:<[^>{]*>)?\s*\(')


def functions(s, start=0, end=None):
    """(name, body_start, body_end) for every fn in s[start:end] (nested fns included)."""
    end = len(s) if end is None else end
    out = []
    for m in FN.finditer(s, start, end):
        # find the body brace (skip where-clauses/return types); stop at ';' (trait decl)
        j = m.end()
        depth = 1
        while j < end and depth:
            if s[j] == '(':
                depth += 1
            elif s[j] == ')':
                depth -= 1
            j += 1
        k = j
        while k < end and s[k] not in '{;':
            k += 1
        if k >= end or s[k] == ';':
            continue
        c = match_brace(s, k)
        out.append((m.group(1), k, c))
    return out


def impl_blocks(s, ty):
    out = []
    for m in re.finditer(r'\bimpl(?:<[^>]*>)?\s+(?:[\w:]*::)?' + ty + r'\b(?:<[^>]*>)?\s*\{', s):
        o = m.end() - 1
        out.append((o, match_brace(s, o)))
    return out


def top_level_fns(s, a, b):
    fns = functions(s, a, b)
    # drop nested fns
    res = []
    last_end = -1
    for f in fns:
        if f[1] > last_end:
            res.append(f)
            last_end = f[2]
    return res


def lcom(methods, hub_share=None):
    """methods: {name: (fields:set, calls:set)} -> components list.
    hub_share: if set, fields used by (and functions called by) more than this share of the
    methods are treated as shared utilities and do not link methods (a `self.rng` or a
    `wrap_angle` used everywhere says nothing about cohesion)."""
    names = list(methods)
    if hub_share is not None and len(names) >= 8:
        fu, cu = defaultdict(int), defaultdict(int)
        for fs, cs in methods.values():
            for f in fs:
                fu[f] += 1
            for c in cs:
                cu[c] += 1
        lim = max(4, hub_share * len(names))
        hubs_f = {f for f, n in fu.items() if n > lim}
        hubs_c = {c for c, n in cu.items() if n > lim}
        # orchestrators (a `step` that calls a quarter of the file) do not link what they call
        orch = {n for n, (fs, cs) in methods.items() if sum(1 for c in cs if c in methods) > lim}
        methods = {n: ({f for f in fs if f not in hubs_f}, set() if n in orch else {c for c in cs if c not in hubs_c and c not in orch}) for n, (fs, cs) in methods.items()}
    parent = {n: n for n in names}

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    def union(a, b):
        parent[find(a)] = find(b)

    by_field = defaultdict(list)
    for n, (fs, cs) in methods.items():
        for f in fs:
            by_field[f].append(n)
        for c in cs:
            if c in methods and c != n:
                union(n, c)
    for ns in by_field.values():
        for x in ns[1:]:
            union(ns[0], x)
    comps = defaultdict(list)
    for n in names:
        comps[find(n)].append(n)
    return sorted(comps.values(), key=len, reverse=True)


def type_lcom(ty, files):
    methods = {}
    where = defaultdict(list)
    for rel in files:
        s = stripped(rel)
        for a, b in impl_blocks(s, ty):
            for name, bs, be in top_level_fns(s, a + 1, b):
                body = s[bs:be]
                fields = set(re.findall(r'\bself\.(\w+)\b(?!\s*\()', body))
                calls = set(re.findall(r'\bself\.(\w+)\s*\(', body)) | set(re.findall(r'\bSelf::(\w+)\s*\(', body))
                key = name if name not in methods else f'{name}@{rel}'
                methods[key] = (fields, calls)
                where[rel].append(name)
    comps = lcom(methods) if methods else []
    comps_h = lcom(methods, 0.25) if methods else []
    return methods, comps, where, comps_h


def file_clusters(rel):
    s = stripped(rel)
    fns = top_level_fns(s, 0, len(s))
    # methods inside impls are top-level fns of their impl; collect all non-nested fns
    allf = []
    for name, bs, be in functions(s):
        allf.append((name, bs, be))
    # keep outermost only
    allf.sort(key=lambda f: f[1])
    outer, last = [], -1
    for f in allf:
        if f[1] > last:
            outer.append(f)
            last = f[2]
    names = defaultdict(int)
    for f in outer:
        names[f[0]] += 1
    methods = {}
    for name, bs, be in outer:
        body = s[bs:be]
        fields = set('self.' + x for x in re.findall(r'\bself\.(\w+)\b(?!\s*\()', body))
        calls = set(c for c in re.findall(r'\b(\w+)\s*\(', body) if names.get(c) == 1)
        key = name if name not in methods else f'{name}#{bs}'
        methods[key] = (fields, calls)
    comps = lcom(methods, 0.15) if methods else []
    return len(outer), comps


# Sim's own files: sim.rs and the parts of it split out in AGILE.md 10.1 (pure moves). Writes from
# these are the Sim's own, as they were when the code was all in sim.rs; sim/moves.rs and
# sim/graph.rs (always files of their own) stay outside, as before. sim/cue.rs (M26b) is the
# simulation doing what a director outside it asked by a cue: its own writes, not the asker's.
SIM_OWN = {'core/src/sim.rs'} | {f'core/src/sim/{m}.rs' for m in ('cars', 'people', 'police', 'hazards', 'camera', 'cue')}


def sim_field_matrix():
    """Which files touch which Sim fields (receivers: self in `impl Sim`, s./sim./game.sim./app.sim.)."""
    s = stripped('core/src/sim.rs')
    m = re.search(r'pub struct Sim\s*\{', s)
    body = s[m.end():match_brace(s, m.end() - 1)]
    fields = re.findall(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:', body, re.M)
    mat = defaultdict(lambda: defaultdict(int))
    writes = defaultdict(lambda: defaultdict(int))
    for rel in CORE + client_files():
        t = stripped(rel)
        segments = []
        for a, b in impl_blocks(t, 'Sim'):
            segments.append(('self', t[a:b]))
        segments.append(('other', t))
        for kind, seg in segments:
            recv = r'\bself' if kind == 'self' else r'(?:\b(?:s|sim|game\.sim|app\.sim|self\.sim|st\.app\.sim)|\bsim\(\))'
            for f in fields:
                pat = recv + r'\.' + f + r'\b(?!\s*\()'
                n = len(re.findall(pat, seg))
                if n:
                    mat[rel][f] += n
                    w = len(re.findall(pat + r'(?:\[[^\]\n]*\]|\.\w+(?!\s*\())*\s*(?:[+\-*/|&^])?=(?![=>])', seg)) + \
                        len(re.findall(pat + r'(?:\[[^\]\n]*\]|\.\w+(?!\s*\())*\.(?:push|insert|remove|retain|clear|extend|truncate|drain|swap_remove|pop|sort\w*|get_mut|iter_mut|entry|take|replace|append)\s*\(', seg))
                    writes[rel][f] += w
    return fields, mat, writes


def main():
    targets = {
        'Sim': CORE, 'App': ['core/src/app.rs'], 'Render': ['core/src/render.rs', 'core/src/render/fightgfx.rs', 'core/src/render/moves.rs'],
        'Director': ['core/src/story/director.rs'], 'Gen': ['map/src/town.rs', 'map/src/town/graph.rs', 'map/src/town/places.rs', 'map/src/town/dress.rs', 'map/src/town/signs.rs', 'map/src/town/water.rs', 'map/src/town/far.rs'],
        'World': ['map/src/world.rs'], 'Net': [f for f in CORE if '/roads' in f],
    }
    res = {}
    md = ['## Cohesion (generated by cohesion.py)', '', '### LCOM4 of the big types (1 = one cohesive unit; higher = that many unrelated method groups)', '', 'Raw LCOM4 is near 1 for everything because a few hub fields (`self.player`, `self.world`, `self.rng`) link every method; the second column drops fields/calls used by more than 25% of the methods, which exposes the real sub-groups.', '']
    rows = []
    for ty, files in targets.items():
        methods, comps0, where, comps = type_lcom(ty, files)
        big = [c for c in comps if len(c) >= 2]
        res[ty] = {'methods': len(methods), 'lcom4_raw': len(comps0), 'lcom4': len(comps), 'groups_ge2': len(big), 'files': {k: len(v) for k, v in where.items()},
                   'components': comps[:12]}
        rows.append((ty, len(methods), len(where), len(comps0), len(comps), len(big), len(comps[0]) if comps else 0,
                     '; '.join(', '.join(sorted(c)[:4]) + ('...' if len(c) > 4 else '') for c in big[1:4])))
    md.append(md_table(rows, ['type', 'methods', 'files with impl', 'LCOM4 raw', 'LCOM4 (hub fields/calls excluded)', 'groups of >=2', 'largest group', 'other groups (sample)']))
    md += ['', '`Sim` methods per file (the type is extended by `impl Sim` in each of these):', '']
    md.append(', '.join(f'{short(k)} ({v})' for k, v in sorted(res['Sim']['files'].items(), key=lambda kv: -kv[1])))
    md += ['', '### Function clusters per file (calls + shared self fields, utilities called by >15% of the file excluded; clusters of >=3 functions are separate concerns)', '']
    rows = []
    fc = {}
    for rel in sorted(CORE, key=lambda r: -len(stripped(r))):
        n, comps = file_clusters(rel)
        if n < 15:
            continue
        c3 = [c for c in comps if len(c) >= 3]
        single = sum(1 for c in comps if len(c) == 1)
        fc[rel] = {'fns': n, 'components': len(comps), 'clusters_ge3': len(c3), 'singletons': single, 'largest': len(comps[0])}
        rows.append((short(rel), n, len(comps), len(c3), single, f'{len(comps[0]) / n:.0%}',
                     ' / '.join(', '.join(sorted(c)[:3]) for c in c3[1:4])))
    md.append(md_table(rows, ['file', 'fns', 'components', 'clusters >=3', 'singletons', 'largest share', 'secondary clusters (sample)']))
    fields, mat, writes = sim_field_matrix()
    md += ['', '### Who touches `Sim`\'s fields (files other than Sim\'s own; reads incl. writes / writes)', '']
    rows = []
    for rel in sorted(mat, key=lambda r: -sum(mat[r].values())):
        if rel in SIM_OWN:
            continue
        rows.append((short(rel), len(mat[rel]), sum(mat[rel].values()), sum(writes[rel].values()),
                     ', '.join(f'{f}:{n}' for f, n in sorted(mat[rel].items(), key=lambda kv: -kv[1])[:8])))
    md.append(md_table(rows, ['file', 'Sim fields used', 'refs', 'writes', 'top fields']))
    per_field_files = {f: sum(1 for r in mat if r not in SIM_OWN and mat[r].get(f)) for f in fields}
    md += ['', 'Sim fields by number of other files touching them: ' + ', '.join(f'{f}:{n}' for f, n in sorted(per_field_files.items(), key=lambda kv: -kv[1]) if n)]
    res['file_clusters'] = fc
    res['sim_fields'] = {'fields': len(fields), 'files_touching': sum(1 for r in mat if r not in SIM_OWN),
                         'ext_refs': sum(sum(v.values()) for r, v in mat.items() if r not in SIM_OWN),
                         'ext_writes': sum(sum(v.values()) for r, v in writes.items() if r not in SIM_OWN), 'per_field_files': per_field_files,
                         'ext_writes_not_sim_rs': sum(sum(v.values()) for r, v in writes.items() if r != 'core/src/sim.rs')}
    md += ['', f"Sim: {len(fields)} fields; touched from {res['sim_fields']['files_touching']} other files; {res['sim_fields']['ext_refs']} external refs, {res['sim_fields']['ext_writes']} external writes "
           f"(Sim's own files: {', '.join(sorted(short(f) for f in SIM_OWN))}; counting every file but sim.rs as outside: {res['sim_fields']['ext_writes_not_sim_rs']})."]
    json.dump(res, open(f'{OUT}/cohesion.json', 'w'), indent=1)
    open(f'{OUT}/cohesion.md', 'w').write('\n'.join(md) + '\n')
    print('\n'.join(md))


if __name__ == '__main__':
    main()
