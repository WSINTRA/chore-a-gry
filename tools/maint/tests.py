"""Tests as a safety net.

Per core module: #[test] count, ignored, test LOC vs code LOC, and whether each test is a
boundary/unit test (exercises the module without building the whole game) or end-to-end in
process (builds `Sim::new`, `App::new`, `Render::new`, a whole `World`). Harness scenarios:
which systems their asserted fields / commands touch, and how many assert anything at all.

Output: out/tests.json, out/tests.md
"""
import glob
import json
import os
import re
from collections import defaultdict

from common import OUT, REPO, TEST_FILES, core_files, core_module, md_table, stripped, test_owner

# Files split out of a module in AGILE.md epic 10 by pure moves: their code is tested by the
# parent module's tests, as it was before the split, so it is counted with the parent.
SPLIT = {f'sim::{m}' for m in ('cars', 'people', 'police', 'hazards', 'camera')} | \
    {f'render::{m}' for m in ('people', 'cars', 'traps', 'far', 'lights')} | {'jobs::catalog', 'jobs::run'} | \
    {f'story::director::{m}' for m in ('stage', 'cut', 'camera')}


def owner_of(mod):
    return mod.rsplit('::', 1)[0] if mod in SPLIT else test_owner(mod)
from cohesion import functions
from rustlex import strip, test_spans

E2E = re.compile(r'\b(Sim::new|App::new|Render::new|World::new|Sim::with|sim_at|test_sim|new_sim|fresh_sim|setup)\s*\(')


def main():
    per = defaultdict(lambda: {'tests': 0, 'ignored': 0, 'e2e': 0, 'test_loc': 0, 'code_loc': 0})
    helpers = set()
    for rel in core_files():
        mod = core_module(rel)
        owner = owner_of(mod)
        s = stripped(rel, tests=True)
        raw = open(os.path.join(REPO, rel)).read()
        spans = test_spans(s)
        lines = s.split('\n')
        if mod in TEST_FILES:
            spans = [(1, len(lines))]
        tl = sum(1 for a, b in spans for l in lines[a - 1:b] if l.strip())
        per[owner]['test_loc'] += tl
        per[owner]['code_loc'] += sum(1 for l in lines if l.strip()) - tl
        # helper fns inside test modules that build the world
        for name, a, b in functions(s):
            ln = s.count('\n', 0, a) + 1
            if any(x <= ln <= y for x, y in spans) and E2E.search(s[a:b]):
                helpers.add(name)
        for m in re.finditer(r'#\[test\]\s*(#\[ignore[^\]]*\]\s*)?(?:#\[[^\]]*\]\s*)*fn\s+(\w+)', s):
            per[owner]['tests'] += 1
            if m.group(1) or re.search(r'#\[ignore', s[m.start():m.end()]):
                per[owner]['ignored'] += 1
    # second pass for e2e classification (helpers known now)
    helper_re = re.compile(r'\b(' + '|'.join(sorted(helpers) or ['__none__']) + r')\s*\(')
    for rel in core_files():
        mod = core_module(rel)
        owner = owner_of(mod)
        s = stripped(rel, tests=True)
        for m in re.finditer(r'#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn\s+(\w+)', s):
            o = s.index('{', m.end())
            from rustlex import match_brace
            body = s[o:match_brace(s, o)]
            if E2E.search(body) or helper_re.search(body):
                per[owner]['e2e'] += 1
    # all modules, including those without tests
    for rel in core_files():
        mod = core_module(rel) or '(lib)'
        if mod not in TEST_FILES and mod not in SPLIT:
            per[mod]
    # harness scenarios
    sys_of = [('fight', r'^(box_|bout|onlookers|fists)|^box$'), ('gang', r'^gang'), ('prejudice', r'^(search|shop|mayhem|gazette|has_gun|heat_bias|heat_points|prej)'),
              ('jobs', r'^(job|rep|tier|owned|upgrades|offers|at_board|own|progress|cash)'), ('story', r'^story'), ('bus', r'^bus'),
              ('animals', r'^(on_trap|gait|wind|bolting|horse|course|hare|dog|traps|trap_dist|mount|bolt)'), ('sim::moves', r'^(move|stamina|blown|air_h|jump_peak|land|on|dodge|roll_|fov|ahead)$'),
              ('sim (core loop)', r'^(in_car|car_kmh|car_hp|heat|cops|dead|ragdoll|hp|cars|humans|speed|weapon|spawn|ped|knock|traffic|car_upper)'),
              ('world/town', r'^(cells|place|street|district|nodes|props)'), ('radio', r'^radio'), ('fx', r'^(burn|ignite|carhp)')]
    scen = {}
    for f in sorted(glob.glob(os.path.join(REPO, 'harness/scenarios/*.hw'))):
        name = os.path.basename(f)[:-3]
        steps = [w.split() for line in open(f).read().split('\n') for w in line.split('#')[0].split(';') if w.split()]
        asserts = [w for w in steps if w[0] in ('expect', 'until')]
        words = [w[1] for w in asserts if len(w) > 1] + [w[0] for w in steps]
        systems = sorted({sname for sname, pat in sys_of for x in words if re.search(pat, x)})
        scen[name] = {'steps': len(steps), 'asserts': len(asserts), 'expects': sum(1 for w in asserts if w[0] == 'expect'), 'shots': sum(1 for w in steps if w[0] in ('shot', 'burst')), 'systems': systems}
    cover = defaultdict(list)
    for n, d in scen.items():
        for s_ in d['systems']:
            if d['asserts']:
                cover[s_].append(n)
    total = sum(v['tests'] for v in per.values())
    e2e = sum(v['e2e'] for v in per.values())
    untested = sorted(m for m, v in per.items() if v['tests'] == 0 and v['code_loc'] > 30)
    untested_loc = sum(per[m]['code_loc'] for m in untested)
    code_loc = sum(v['code_loc'] for v in per.values())
    md = ['## Tests (generated by tests.py)', '',
          f'core #[test] functions: {total} ({sum(v["ignored"] for v in per.values())} #[ignore]d: reports/pictures run by hand). '
          f'{e2e} ({e2e / max(total, 1):.0%}) build the whole game state (Sim/App/Render/World) - end-to-end in process; {total - e2e} test a module through its own API.',
          f'Modules with no tests: {len(untested)} holding {untested_loc} of {code_loc} code lines ({untested_loc / code_loc:.0%}).', '']
    rows = [(m, v['code_loc'], v['tests'], v['ignored'], v['e2e'], v['test_loc'], f"{v['tests'] / max(v['code_loc'], 1) * 1000:.1f}")
            for m, v in sorted(per.items(), key=lambda kv: (kv[1]['tests'] > 0, -kv[1]['code_loc']))]
    md.append(md_table(rows, ['module', 'code LOC', 'tests', 'ignored', 'end-to-end', 'test LOC', 'tests per kLOC']))
    comp = defaultdict(lambda: [0, 0])
    for m, v in per.items():
        c = m.split('::')[0]
        comp[c][0] += v['code_loc']
        comp[c][1] += v['tests']
    none_c = sorted((c for c, v in comp.items() if v[1] == 0 and v[0] > 30), key=lambda c: -comp[c][0])
    md += ['', 'By component (a submodule may be covered by its parent\'s tests): no tests at all in ' + ', '.join(f'{c} ({comp[c][0]} LOC)' for c in none_c) +
           '. Test density per component: ' + ', '.join(f'{c} {v[1] / max(v[0], 1) * 1000:.1f}/kLOC' for c, v in sorted(comp.items(), key=lambda kv: -kv[1][0]) if v[0] > 300)]
    md += ['', '### Harness scenarios', '',
           f'{len(scen)} scenarios; {sum(1 for d in scen.values() if d["asserts"] == 0)} assert nothing (pure screenshot/looking); '
           f'{sum(d["asserts"] for d in scen.values())} expect/until checks in all; {sum(d["shots"] for d in scen.values())} shot/burst steps.', '',
           'Scenarios with at least one assertion, by system touched:', '']
    md.append(md_table([(k, len(v), ', '.join(v[:10]) + (' ...' if len(v) > 10 else '')) for k, v in sorted(cover.items(), key=lambda kv: -len(kv[1]))], ['system', 'scenarios', 'which']))
    md += ['', 'Screenshot-only scenarios: ' + ', '.join(n for n, d in scen.items() if d['asserts'] == 0)]
    json.dump({'modules': per, 'scenarios': scen, 'total': total, 'e2e': e2e, 'untested': untested, 'untested_loc': untested_loc, 'code_loc': code_loc},
              open(f'{OUT}/tests.json', 'w'), indent=1)
    open(f'{OUT}/tests.md', 'w').write('\n'.join(md) + '\n')
    print('\n'.join(md))


if __name__ == '__main__':
    main()
