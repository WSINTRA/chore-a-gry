"""What-if: which component cycles remain if the small utility items were moved to leaf modules.
UTIL = items that would move to a new leaf `math`/`grid` module (pure functions and constants)."""
import json
from collections import defaultdict
import modgraph
from common import component, OUT

UTIL = {'rot_x', 'rot_y', 'rot_z', 'smooth', 'smooth01', 'lerp_angle', 'wrap_angle', 'hash', 'Rng', 'V3', 'v3', 'DEFAULT_HOUR',
        'CELL', 'road_x', 'road_z', 'cell_of', 'block_center', 'T_COUNT', 'SHORE', 'mix', 'blend', 'rest_joints', 'is_car', 'PERSON_COUNT',
        'T_CARS', 'T_PEOPLE', 'T_PROPS', 'T_TREES', 'Light', 'horse_stride', 'line_secs', 'NEAR'}
edges = defaultdict(lambda: defaultdict(set))
for mod, rel in modgraph.MODS.items():
    items, _ = modgraph.deps_of(rel, mod)
    for t, its in items.items():
        a, b = component(mod), component(t)
        if a != b:
            edges[a][b] |= its
def sccs(drop):
    e = {a: {b for b, its in bs.items() if not (drop and its <= UTIL)} for a, bs in edges.items()}
    comps = sorted({component(m) for m in modgraph.MODS})
    return modgraph.tarjan(comps, e), e
for drop in (False, True):
    cyc, e = sccs(drop)
    mutual = sorted({tuple(sorted((a, b))) for a in e for b in e[a] if a in e.get(b, ())})
    print('utility edges removed' if drop else 'as is', '-> SCC sizes', sorted((len(c) for c in cyc), reverse=True), 'mutual pairs', len(mutual))
    if drop:
        for c in cyc: print('  remaining SCC:', sorted(c))
        print('  mutual:', mutual)

# step 2: the simulation's shared state (Sim's entities) no longer names the feature modules
# (features own their state and are stepped through a trait), and world gets its cell generator injected.
FEATURES = {'boxing', 'animals', 'bus', 'gang', 'prejudice', 'gesture', 'crowd', 'jobs', 'fight', 'fx', 'driven', 'ragdoll'}
cyc, e = sccs(True)
e2 = {a: set(bs) for a, bs in e.items()}
e2['sim'] -= FEATURES
e2['world'] -= {'town'}
cyc2 = modgraph.tarjan(sorted(e2.keys() | {b for v in e2.values() for b in v}), e2)
print('also sim -/-> features, world -/-> town -> SCCs', [sorted(c) for c in cyc2])
