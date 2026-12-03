"""The knot may not grow: the largest dependency cycle of the core's top-level modules is held
to the modules named in knot.txt (docs/MAINTENANCE_REVIEW.md, M26a).

Reads out/modgraph.json (modgraph.py makes it; run_all.sh runs this after it) and stops, naming
them, if a module has joined the cycle the simulation is in. A module joins when the simulation
comes to depend on it while it depends on the simulation: a feature's state kept as a field of
`Sim`, or its behaviour as `impl Sim` (CLAUDE.md, "Working in parallel"). Keep the state in a
struct the feature holds and it stays out.

It also stops when what it reads has moved (M29): no graph, no cycle with `sim` in it, a name in
knot.txt that is no longer a module, or one that has left the cycle (take its line out, so that
it cannot come back unseen).

    python3 -B tools/maint/knot.py
"""
import json
import os
import sys

from common import OUT

HERE = os.path.dirname(os.path.abspath(__file__))
PIN = os.path.join(HERE, 'knot.txt')
FIX = 'tools/maint/knot.txt'


def pinned():
    if not os.path.isfile(PIN):
        sys.exit(f'knot.py: {FIX} is gone: the list of the modules in the large cycle, a line each.')
    names = [ln.strip() for ln in open(PIN, encoding='utf-8') if ln.strip() and not ln.startswith('#')]
    if not names:
        sys.exit(f'knot.py: {FIX} names no module.')
    return names


def main():
    path = os.path.join(OUT, 'modgraph.json')
    if not os.path.isfile(path):
        sys.exit('knot.py: no out/modgraph.json: run modgraph.py first (run_all.sh does).')
    g = json.load(open(path))
    if 'comp_cycles' not in g or 'comp_metrics' not in g:
        sys.exit('knot.py: out/modgraph.json has no comp_cycles or comp_metrics: modgraph.py has changed what it writes; read it here as it is now.')
    modules = set(g['comp_metrics'])
    pin = pinned()
    gone = sorted(m for m in pin if m not in modules)
    if gone:
        sys.exit(f'knot.py: {gone} in {FIX} are not modules any more (renamed, or deleted?): correct the list.')
    knots = [c for c in g['comp_cycles'] if 'sim' in c]
    if len(knots) != 1:
        sys.exit('knot.py: no dependency cycle has `sim` in it. Either the knot is cut (then delete this check and say so '
                 'in docs/MAINTENANCE_REVIEW.md) or modgraph.py no longer reads the code as it is: look before trusting it.')
    knot = set(knots[0])
    largest = max(len(c) for c in g['comp_cycles'])
    if len(knot) != largest:
        sys.exit(f'knot.py: a cycle of {largest} modules is larger than the one `sim` is in ({len(knot)}): a new knot. See out/modgraph.md, "Cycles".')
    joined = sorted(knot - set(pin))
    left = sorted(set(pin) - knot)
    if joined:
        why = []
        for m in joined:
            uses = sorted(set(g['comp_edges'].get(m, ())) & knot)
            used_by = sorted(k for k in knot if m in g['comp_edges'].get(k, ()))
            why.append(f'  {m}: uses {", ".join(uses) or "none of it"}; used by {", ".join(used_by) or "none of it"}')
        sys.exit(f'knot.py: THE KNOT HAS GROWN, {len(pin)} -> {len(knot)} modules. Joined: {", ".join(joined)}.\n'
                 + '\n'.join(why) + '\n'
                 'Cut one direction: a feature\'s state is a struct the feature (or the shell) holds, read through `Cx`, '
                 'not a field of `Sim` with `impl Sim` methods (CLAUDE.md, "Working in parallel"; `eggs.rs`, `farmyard.rs`, '
                 f'`dev.rs`). Do not add the name to {FIX}.')
    if left:
        sys.exit(f'knot.py: {", ".join(left)} left the knot ({len(pin)} -> {len(knot)} modules): take the line out of {FIX}, '
                 'so that it cannot come back unseen.')
    print(f'the knot: {len(knot)} modules, none joined ({FIX})')


if __name__ == '__main__':
    main()
