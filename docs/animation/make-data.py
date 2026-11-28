#!/usr/bin/env python3
"""The numbers docs/animation/report.html shows, from two runs of the movement-quality harness
(harness/docs/animq.md): writes docs/animation/data/summary.json and puts the same JSON into the
report between its DATA markers.

    python3 docs/animation/make-data.py [before.json] [regressed.json] [main.json]

By default the three baselines in harness/animq/baselines/: 93a66e1.json (the build before the
animation merges), 0cf9068.json (with them: the regressed build) and main.json (after the feel
fix). Only reads those files; the report's words are not touched.
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
BASE = os.path.join(ROOT, 'harness', 'animq', 'baselines')
CATS = [['feet', 'Foot contact'], ['gait', 'Gait realism'], ['body', 'Root and balance'], ['snap', 'Snappiness'], ['response', 'Responsiveness'],
        ['transition', 'Transition shape'], ['pose', 'Pose validity'], ['camera', 'Camera framing'], ['others', 'Others (people, horses)']]


def band(c):
    lo, hi = c['good']
    r = lambda x: round(x, 2)
    return 'any' if lo is None and hi is None else f'at most {r(hi)}' if lo is None else f'at least {r(lo)}' if hi is None else f'{r(lo)} to {r(hi)}'


def movement(run, mid):
    return next((m for m in run['movements'] if m['id'] == mid), None)


def measured(m):
    return m is not None and not m.get('missing')


def main():
    arg = lambda i, name: json.load(open(sys.argv[i] if len(sys.argv) > i else os.path.join(BASE, name)))
    # a: before the merges; b: with them (regressed); c: main now
    a, b, c = arg(1, '93a66e1.json'), arg(2, '0cf9068.json'), arg(3, 'main.json')
    now = c  # (`c` is reused for a check further down)
    out = {'builds': [{'name': r['name'], 'hash': r['build'].get('hash', '?') + ('+' if r['build'].get('dirty') else ''), 'taken': r['taken'][:10]} for r in (a, b, c)],
           'categories': CATS, 'headline': [a['headline'], b['headline'], c['headline']]}
    # every movement's scores in both
    rows = []
    for mc in c['movements']:
        ma, mb = movement(a, mc['id']), movement(b, mc['id'])
        rows.append({'id': mc['id'], 'title': mc['title'], 'batch': mc['batch'],
                     'a': ma['score'] if measured(ma) else None, 'b': mb['score'] if measured(mb) else None, 'c': mc['score'] if measured(mc) else None})
    out['movements'] = rows
    # the checks both have, by how far the score moved
    moved = []
    for mb in b['movements']:
        ma = movement(a, mb['id'])
        if not measured(ma) or not measured(mb):
            continue
        for cb in mb['checks']:
            if cb['from'] == 'baseline':
                continue
            ca = next((x for x in ma['checks'] if x['cat'] == cb['cat'] and x['id'] == cb['id']), None)
            mc = movement(c, mb['id'])
            cc = next((x for x in mc['checks'] if x['cat'] == cb['cat'] and x['id'] == cb['id']), None) if measured(mc) else None
            if ca:
                moved.append({'move': mb['id'], 'cat': cb['cat'], 'id': cb['id'], 'a': ca['value'], 'b': cb['value'], 'c': cc and cc['value'], 'sa': ca['score'], 'sb': cb['score'], 'sc': cc and cc['score'], 'want': band(cb), 'from': cb['from']})
    out['worse'] = sorted([m for m in moved if m['sb'] < m['sa']], key=lambda m: m['sb'] - m['sa'])[:16]
    out['better'] = sorted([m for m in moved if m['sb'] > m['sa']], key=lambda m: m['sa'] - m['sb'])[:16]
    harm = lambda run: [{'move': m['id'], 'id': x['id'], 'value': x['value'], 'why': x['why']} for m in run['movements'] if measured(m) for x in m['checks'] if x['from'] == 'baseline' and x['score'] < 100]
    out['harm'] = [harm(b), harm(c)]
    # the worst movements of each, with their lowest checks
    def worst(run):
        ms = sorted([m for m in run['movements'] if measured(m) and m['score'].get('overall') is not None], key=lambda m: m['score']['overall'])[:6]
        return [{'id': m['id'], 'title': m['title'], 'score': m['score']['overall'],
                 'low': [{'id': c['id'], 'cat': c['cat'], 'value': c['value'], 'want': band(c), 'from': c['from']} for c in sorted(m['checks'], key=lambda c: c['score'])[:3]]} for m in ms]
    out['worst'] = [worst(a), worst(b), worst(c)]
    # the gaits against people, measure by measure
    gait = {}
    for mid in ('walk', 'run', 'sprint'):
        ma, mb = movement(a, mid), movement(now, mid)
        ids = []
        for m in (mb, ma):
            for c in (m['checks'] if measured(m) else []):
                if c['cat'] in ('gait', 'feet') and c['from'] != 'baseline' and c['id'] not in ids:
                    ids.append(c['id'])
        rows = []
        for cid in ids:
            ca = next((c for c in ma['checks'] if c['id'] == cid), None) if measured(ma) else None
            cb = next((c for c in mb['checks'] if c['id'] == cid), None) if measured(mb) else None
            c = cb or ca
            rows.append({'id': cid, 'cat': c['cat'], 'want': band(c), 'from': c['from'], 'src': c.get('src'), 'a': ca and ca['value'], 'b': cb and cb['value'], 'sa': ca and ca['score'], 'sb': cb and cb['score']})
        gait[mid] = {'speed': (mb or ma)['measures'].get('gait', {}).get('speed'), 'rows': rows}
    out['gait'] = gait
    # single numbers the report quotes
    def val(run, mid, cid):
        m = movement(run, mid)
        c = next((c for c in m['checks'] if c['id'] == cid), None) if measured(m) else None
        return c and c['value']
    quote = {}
    for mid, cid in [('sprint-hitch', 'root_lag_max_cm'), ('run-hitch', 'root_lag_max_cm'), ('sprint-hitch', 'off_screen_pct'), ('sprint-ragged', 'root_lag_max_cm'), ('sprint-ragged', 'off_screen_pct'), ('run-ragged', 'root_lag_max_cm'),
                     ('sprint-slow', 'root_lag_max_cm'), ('run-slow', 'root_lag_max_cm'), ('sprint', 'hip_range_deg'), ('walk', 'pelvis_bob_cm'), ('walk', 'trunk_lean_deg'), ('run', 'flight_pct'), ('run', 'elbow_mean_deg'), ('sprint', 'root_lag_max_cm'), ('turn-spot', 'about 180: heading_off_max_deg'),
                     ('turn-spot', 'about 180: t90_s'), ('knockdown', 'penetration_cm'), ('run-roll', 'penetration_cm'), ('sprint', 'snaps'), ('crouch', 'snaps'), ('car', 'snaps'), ('sprint', 'knee_vel_peak_dps'),
                     ('sprint', 'knee_swing_max_deg'), ('sprint', 'pelvis_bob_cm'), ('run', 'slide_cm_per_step'), ('walk', 'slide_cm_per_step'), ('sprint', 'slide_cm_per_step'), ('run', 'slide_pct'), ('turn-run', 'turn_lean_ratio')]:
        quote[f'{mid}/{cid}'] = [val(a, mid, cid), val(b, mid, cid), val(now, mid, cid)]
    out['quote'] = quote
    # pose strips of a few movements, both builds
    out['strips'] = {mid: [(movement(r, mid) or {}).get('strip') or [] for r in (a, b, now)] for mid in ('run', 'sprint', 'crouch', 'examine')}
    os.makedirs(os.path.join(HERE, 'data'), exist_ok=True)
    text = json.dumps(out, separators=(',', ':'))
    open(os.path.join(HERE, 'data', 'summary.json'), 'w').write(text + '\n')
    page = os.path.join(HERE, 'report.html')
    if os.path.exists(page):
        html = open(page).read()
        new, n = re.subn(r'(<script type="application/json" id="data">)(.*?)(</script>)', lambda m: m.group(1) + text.replace('</', '<\\/') + m.group(3), html, count=1, flags=re.S)
        if n:
            open(page, 'w').write(new)
    print(f'summary.json: {len(text)} bytes; headline {a["headline"]["overall"]} -> {b["headline"]["overall"]} -> {now["headline"]["overall"]}')


main()
