"""The simulation is in no dependency cycle, and stays out of one (docs/MAINTENANCE_REVIEW.md,
M26a, M34).

The knot was the large cycle of the core's top-level modules that the simulation was in: 26
modules when M34 began, cut to none at M34 (i3), when the last feature whose state was a field
of `Sim` (`jobs`) left it. Reads out/modgraph.json (modgraph.py makes it; run_all.sh runs this
after it) and stops, naming them and what each uses of the others, if any cycle has `sim` in
it again. A module makes one when the simulation comes to depend on it while it depends on the
simulation: a feature's state kept as a field of `Sim`, its behaviour as `impl Sim`, or the
simulation calling it by name (CLAUDE.md, "Working in parallel"). Keep the state in a struct
the feature holds (or with the world, `sim::Parts`), tell it by `sim::Event` and ask it by the
lists the simulation is handed (`sim::Systems`), and there is none.

The other cycles are held a line each in cycles.txt: it stops if one of them has a module that
is not on its line, or if there is a cycle that has no line. Names and lines only ever come
out of that file.

It also stops when what it reads has moved (M29): no graph, or `sim` no longer a module.

    python3 -B tools/maint/knot.py
"""
import json
import os
import sys

from common import OUT

HERE = os.path.dirname(os.path.abspath(__file__))
OTHERS = os.path.join(HERE, 'cycles.txt')
FIX_OTHERS = 'tools/maint/cycles.txt'


def others():
    """The cycles beside the simulation's, each the set of modules on its line."""
    if not os.path.isfile(OTHERS):
        sys.exit(f'knot.py: {FIX_OTHERS} is gone: the other dependency cycles, a line each, the modules with spaces between.')
    return [set(ln.split()) for ln in open(OTHERS, encoding='utf-8') if ln.strip() and not ln.startswith('#')]


def main():
    path = os.path.join(OUT, 'modgraph.json')
    if not os.path.isfile(path):
        sys.exit('knot.py: no out/modgraph.json: run modgraph.py first (run_all.sh does).')
    g = json.load(open(path))
    if 'comp_cycles' not in g or 'comp_metrics' not in g:
        sys.exit('knot.py: out/modgraph.json has no comp_cycles or comp_metrics: modgraph.py has changed what it writes; read it here as it is now.')
    if 'sim' not in g['comp_metrics']:
        sys.exit('knot.py: `sim` is not a module any more (renamed?): name the simulation\'s module here.')
    for knot in (set(c) for c in g['comp_cycles'] if 'sim' in c):
        why = []
        for m in sorted(knot):
            uses = sorted(set(g['comp_edges'].get(m, ())) & knot)
            why.append(f'  {m}: uses {", ".join(uses)}')
        sys.exit(f'knot.py: THE SIMULATION IS IN A DEPENDENCY CYCLE AGAIN, {len(knot)} modules: {", ".join(sorted(knot))}.\n'
                 + '\n'.join(why) + '\n'
                 'See out/modgraph.md, "Cycles", for the items each way, and cut the simulation\'s use of the other: a '
                 'feature\'s state is a struct the feature (or the shell) holds, or its own part kept with the world '
                 '(`sim::Parts`), not a field of `Sim` with `impl Sim` methods; the simulation tells it (`sim::Event`) and '
                 'asks the lists it is handed (`sim::Systems`), and names no feature (CLAUDE.md, "Working in parallel").')
    known = others()
    for c in g['comp_cycles']:
        if 'sim' in c:
            continue
        if not any(set(c) <= k for k in known):
            near = max(known, key=lambda k: len(k & set(c)), default=set())
            new = sorted(set(c) - near) if near & set(c) else sorted(c)
            sys.exit(f'knot.py: ANOTHER CYCLE HAS GROWN OR BEGUN: {", ".join(sorted(c))} (not on a line of {FIX_OTHERS}: {", ".join(new)}). '
                     'See out/modgraph.md, "Cycles", for the items each way; cut one direction. Do not add the name to the file.')
    print(f'the simulation is in no dependency cycle; the other cycles: {len(g["comp_cycles"])}, none grown ({FIX_OTHERS})')


if __name__ == '__main__':
    main()
