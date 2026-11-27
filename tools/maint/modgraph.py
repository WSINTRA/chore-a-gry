"""Module dependency graph of chore_core and the clients' dependencies on it.

Edges come from `use crate::/super::/self::/chore_core::` trees, inline fully qualified paths,
`alias::item` uses of imported modules, and parent->child uses of `mod child;` declarations.
Test code (inline #[cfg(test)] modules, roads/tests*.rs) is excluded.

Output: out/modgraph.json, out/modgraph.md
"""
import json
import re
from collections import defaultdict

from common import (OUT, TEST_FILES, client_files, client_of, component, core_files, core_module,
                    md_table, stripped)

FILES = [f for f in core_files() if core_module(f) not in TEST_FILES]
MODS = {core_module(f): f for f in FILES}
MODSET = set(MODS)


def parse_use_tree(text):
    """'crate::{a::{self, B}, c::*}' -> [['crate','a','self'], ['crate','a','B'], ['crate','c','*']]"""
    toks = re.findall(r'::|\{|\}|,|\*|\bas\b|\w+', text)
    pos = 0

    def tree(prefix):
        nonlocal pos
        paths = []
        cur = list(prefix)
        while pos < len(toks):
            t = toks[pos]
            if t == '{':
                pos += 1
                paths.extend(group(cur))
                cur = None
            elif t == '::':
                pos += 1
            elif t in (',', '}'):
                break
            elif t == 'as':
                pos += 2  # skip alias name: record alias in last element
                if paths:
                    pass
                elif cur is not None:
                    cur = cur + ['@' + toks[pos - 1]]
            else:
                cur.append(t)
                pos += 1
        if cur is not None and len(cur) > len(prefix):
            paths.append(cur)
        return paths

    def group(prefix):
        nonlocal pos
        paths = []
        while pos < len(toks):
            if toks[pos] == '}':
                pos += 1
                break
            if toks[pos] == ',':
                pos += 1
                continue
            paths.extend(tree(prefix))
        return paths

    return tree([])


def resolve(segs, here):
    """Resolve path segments to (module, rest) inside chore_core. here: current module path."""
    segs = [s for s in segs if not s.startswith('@')]
    if not segs:
        return None, []
    head = segs[0]
    if here == '__client__' and head != 'chore_core':
        return None, []
    if head in ('crate', 'chore_core', 'chore_map'):
        base, rest = [], segs[1:]
    elif head == 'super':
        base = here.split('::')[:-1] if here else []
        rest = segs[1:]
        while rest and rest[0] == 'super':
            base = base[:-1]
            rest = rest[1:]
    elif head == 'self':
        base, rest = (here.split('::') if here else []), segs[1:]
    else:
        return None, []
    mod = '::'.join(base)
    i = 0
    while i < len(rest):
        cand = '::'.join(base + rest[:i + 1])
        if cand in MODSET:
            mod = cand
            base = cand.split('::')
            rest = rest[i + 1:]
            i = 0
            continue
        break
    if rest and rest[0] == 'self':
        rest = rest[1:]
    return mod, rest


def deps_of(rel, here, is_client=False):
    s = stripped(rel)
    items = defaultdict(set)      # target module -> item names
    occurrences = defaultdict(int)
    aliases = {}                  # local name -> module
    # use statements
    use_spans = []
    for m in re.finditer(r'\b(?:pub(?:\([^)]*\))?\s+)?use\s+((?:crate|super|self|chore_core|chore_map)\b[^;]*);', s):
        use_spans.append((m.start(), m.end()))
        for p in parse_use_tree(m.group(1)):
            alias = next((x[1:] for x in p if x.startswith('@')), None)
            mod, rest = resolve(p, here)
            if mod is None:
                continue
            if not rest:
                # a module itself is imported
                name = alias or mod.split('::')[-1]
                aliases[name] = mod
                continue
            items[mod].add(rest[0])
            occurrences[mod] += 1
    # child modules declared here
    for m in re.finditer(r'\bmod\s+(\w+)\s*;', s):
        child = (here + '::' if here else '') + m.group(1)
        if child in MODSET:
            aliases.setdefault(m.group(1), child)
    body = list(s)
    for a, b in use_spans:
        body[a:b] = ' ' * (b - a)
    body = ''.join(body)
    # inline qualified paths
    for m in re.finditer(r'\b(crate|super|chore_core|chore_map)((?:::\w+)+)', body):
        segs = [m.group(1)] + m.group(2).split('::')[1:]
        mod, rest = resolve(segs, here)
        if mod is None:
            continue
        items[mod].add(rest[0] if rest else '(module)')
        occurrences[mod] += 1
    # alias::item
    for name, mod in aliases.items():
        for m in re.finditer(r'(?<![\w:])' + re.escape(name) + r'::(\w+)', body):
            nm = m.group(1)
            sub = mod + '::' + nm
            if sub in MODSET:
                continue
            items[mod].add(nm)
            occurrences[mod] += 1
    items.pop(here, None)
    occurrences.pop(here, None)
    if '' in items and not is_client:
        items.pop('')
        occurrences.pop('', None)
    return items, occurrences


def tarjan(nodes, edges):
    index, low, on, stack, out = {}, {}, set(), [], []
    counter = [0]

    def strong(v):
        index[v] = low[v] = counter[0]
        counter[0] += 1
        stack.append(v)
        on.add(v)
        for w in edges.get(v, ()):
            if w not in index:
                strong(w)
                low[v] = min(low[v], low[w])
            elif w in on:
                low[v] = min(low[v], index[w])
        if low[v] == index[v]:
            comp = []
            while True:
                w = stack.pop()
                on.discard(w)
                comp.append(w)
                if w == v:
                    break
            out.append(comp)

    import sys
    sys.setrecursionlimit(10000)
    for v in nodes:
        if v not in index:
            strong(v)
    return [c for c in out if len(c) > 1]


def metrics(nodes, edges):
    ca = defaultdict(set)
    for a, bs in edges.items():
        for b in bs:
            ca[b].add(a)
    rows = {}
    for n in nodes:
        ce = len(edges.get(n, ()))
        c = len(ca.get(n, ()))
        rows[n] = {'Ca': c, 'Ce': ce, 'I': round(ce / (c + ce), 2) if c + ce else 0.0}
    return rows


def main():
    file_edges = {}
    file_items = {}
    for mod, rel in MODS.items():
        items, occ = deps_of(rel, mod)
        file_edges[mod] = set(items)
        file_items[mod] = {k: sorted(v) for k, v in items.items()}
    comp_edges = defaultdict(set)
    comp_items = defaultdict(lambda: defaultdict(set))
    for a, bs in file_edges.items():
        for b in bs:
            ca, cb = component(a), component(b)
            if ca != cb:
                comp_edges[ca].add(cb)
                for it in file_items[a][b]:
                    comp_items[ca][cb].add(it)
    comps = sorted({component(m) for m in MODS})
    fm = metrics(sorted(MODS), file_edges)
    cm = metrics(comps, comp_edges)
    file_cycles = tarjan(sorted(MODS), file_edges)
    comp_cycles = tarjan(comps, comp_edges)
    # mutual (2-cycles) at component level
    mutual = sorted({tuple(sorted((a, b))) for a in comp_edges for b in comp_edges[a] if a in comp_edges.get(b, ())})
    # how many distinct items each component exports to other components
    exported = defaultdict(set)
    for a in comp_items:
        for b, its in comp_items[a].items():
            for it in its:
                exported[b].add(it)
    # clients
    client = defaultdict(lambda: defaultdict(set))
    client_files_used = defaultdict(lambda: defaultdict(set))
    for rel in client_files():
        items, occ = deps_of(rel, '__client__', is_client=True)
        for mod, its in items.items():
            client[client_of(rel)][mod or '(root)'] |= its
            client_files_used[rel][mod or '(root)'] |= its
    loc = {}
    for mod, rel in MODS.items():
        loc[mod] = stripped(rel, tests=True).count('\n') + 1
    comp_loc = defaultdict(int)
    for mod, n in loc.items():
        comp_loc[component(mod)] += n
    res = {
        'file_metrics': fm, 'comp_metrics': cm, 'file_cycles': file_cycles, 'comp_cycles': comp_cycles,
        'mutual_pairs': mutual, 'comp_edges': {k: sorted(v) for k, v in comp_edges.items()},
        'file_edges': {k: sorted(v) for k, v in file_edges.items()},
        'exported_items': {k: len(v) for k, v in exported.items()},
        'client_deps': {c: {m: sorted(v) for m, v in d.items()} for c, d in client.items()},
        'client_file_deps': {f: {m: sorted(v) for m, v in d.items()} for f, d in client_files_used.items()},
        'loc': loc,
    }
    json.dump(res, open(f'{OUT}/modgraph.json', 'w'), indent=1)
    edges_total = sum(len(v) for v in comp_edges.values())
    n = len(comps)
    md = ['## Module graph (generated by modgraph.py)', '',
          f'Components (top-level modules): {n}; component edges: {edges_total}; density {edges_total / (n * (n - 1)):.2f}',
          f'File modules: {len(MODS)}; file edges: {sum(len(v) for v in file_edges.values())}', '',
          '### Components: fan-in / fan-out / instability', '']
    rows = []
    for c in sorted(comps, key=lambda c: (-cm[c]['Ca'], c)):
        rows.append((c, comp_loc[c], cm[c]['Ca'], cm[c]['Ce'], cm[c]['I'], len(exported.get(c, ())),
                     ', '.join(comp_edges.get(c, ()))))
    md.append(md_table(rows, ['component', 'LOC (incl tests)', 'Ca', 'Ce', 'I', 'items used by others', 'depends on']))
    md += ['', '### Cycles', '', f'Component-level strongly connected components (size>1): {len(comp_cycles)}']
    for c in comp_cycles:
        md.append(f'- size {len(c)}: {", ".join(sorted(c))}')
    md += ['', f'Mutual (two-way) component pairs: {len(mutual)} (items used each way; the thin direction is the cheap one to cut)', '']
    md.append(md_table([(a, b, len(comp_items[a][b]), ', '.join(sorted(comp_items[a][b])[:8]), len(comp_items[b][a]), ', '.join(sorted(comp_items[b][a])[:8])) for a, b in mutual],
                       ['A', 'B', 'A->B items', 'A->B', 'B->A items', 'B->A']))
    md += ['',
           f'File-level SCCs (size>1): {len(file_cycles)}']
    for c in file_cycles:
        md.append(f'- size {len(c)}: {", ".join(sorted(c))}')
    md += ['', '### File modules', '']
    rows = [(m or '(lib)', loc[m], fm[m]['Ca'], fm[m]['Ce'], fm[m]['I']) for m in sorted(MODS, key=lambda m: (-fm[m]['Ca'], m))]
    md.append(md_table(rows, ['module', 'LOC', 'Ca', 'Ce', 'I']))
    md += ['', '### Clients -> chore_core', '']
    for c, d in sorted(client.items()):
        md.append(f'- **{c}**: ' + '; '.join(f'`{m}` ({len(v)}: {", ".join(sorted(v)[:12])}{"..." if len(v) > 12 else ""})' for m, v in sorted(d.items())))
    md += ['', '### Client files -> core modules', '']
    for f, d in sorted(client_files_used.items()):
        md.append(f'- {f}: ' + ', '.join(f'{m}({len(v)})' for m, v in sorted(d.items())))
    open(f'{OUT}/modgraph.md', 'w').write('\n'.join(md) + '\n')
    print('\n'.join(md))


if __name__ == '__main__':
    main()
