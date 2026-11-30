"""Scores 0-10 per dimension from the metrics in out/*.json, with the formulas in plain sight, so
re-running `sh run_all.sh` tracks the score over time. lin(x, good, bad): 10 at `good`, 0 at `bad`,
linear between, clamped.

Output: out/score.json, out/score.md
"""
import json

from common import OUT, crate_of, is_core, md_table, read


class Sub(float):
    """A sub-score that remembers the number it came from and where its scale ends."""
    x = bad = None


def lin(x, good, bad):
    if good == bad:
        return 10.0
    t = (x - bad) / (good - bad)
    s = Sub(round(max(0.0, min(1.0, t)) * 10, 1))
    s.x, s.bad = x, bad
    return s


def anchored(text, anchor, where):
    """True; or stops the run: a check that looks for a line of the code must not read "no"
    because the line moved (as the deterministic-stepping check did from M2 to M21)."""
    if anchor not in text:
        raise SystemExit(f'score.py: `{anchor}` is not in {where}: the code moved and this check is stale. Find where it went and fix the check in tools/maint/score.py; do not let it score "no".')
    return True


def load(n):
    return json.load(open(f'{OUT}/{n}.json'))


def main():
    mg, sf, co, cx, ts, hi, du, dc, ct = (load(n) for n in ('modgraph', 'surface', 'cohesion', 'complexity', 'tests', 'history', 'dup', 'docs', 'contracts'))
    comps = [c for c in mg['comp_metrics'] if c != '(root)']
    n = len(comps)
    scc = max((len(c) for c in mg['comp_cycles']), default=1)
    edges = sum(len(v) for v in mg['comp_edges'].values())
    client_mods = [len(d) for d in mg['client_deps'].values() if d]
    client_items = sum(len(v) for d in mg['client_deps'].values() for v in d.values())
    pub_fields = sf['total_pub_fields']
    all_fields = sf['total_fields']
    m = sf['modules']
    top_pub = sum(v['pub_items'] for v in m.values())
    top_all = top_pub + sum(v['priv_items'] + v['crate_items'] for v in m.values())
    # the string contracts are checked by tests (AGILE.md epic 2): the command list, the snapshot
    # key list and the page bridge
    app_rs, js_rs = read('core/src/app.rs') + read('core/src/app/commands.rs'), read('core/src/js.rs')
    schema = anchored(app_rs, ' const COMMANDS: ', 'core/src/app.rs, app/commands.rs') and anchored(app_rs, ' const SNAPSHOT_KEYS: ', 'core/src/app.rs') and anchored(js_rs, 'fn the_page_bridge_agrees_with_main_js', 'core/src/js.rs')
    mismatches = len(ct['undoc_rows']) + len(ct['undoc_arms']) + len(ct['asserted_missing']) + len(ct['bridge_missing']) + len(ct['bridge_extra'])
    code_lines = cx['summary']['code_lines']
    big_share = sum(v['code_lines'] for v in cx['files'].values() if v['code_lines'] > 1000) / code_lines
    biggest = max(v['code_lines'] for v in cx['files'].values())
    core_fns = [f for f in cx['fns'] if is_core(f['file'])]
    dec50 = sum(1 for f in core_fns if f['dec'] > 50)
    hist_with = hi['with_area']
    cc = hi['core_commits']
    top_hub = max((r[1] for r in hi['hotspots']), default=0) / hi['commits']
    merge_top_code = max((n_ for f, n_ in hi['merge_hot'] if f.endswith(('.rs', '.js', '.mjs'))), default=0) / max(hi['merges'], 1)
    readme_merge = dict(hi['merge_hot']).get('harness/README.md', 0) / max(hi['merges'], 1)
    # (the scene's contract: gfx's own tests and, since M19, the reference client following the
    # real game in chore_core's app::tests::mirror)
    if 'gfx' not in ts['modules']:
        raise SystemExit('score.py: tests.py lists no module `gfx`: the scene contract moved and this check is stale; fix it in tools/maint/score.py')
    gfx_tests = ts['modules']['gfx']['tests'] + read('core/src/app/tests/mirror.rs').count('#[test]')
    e2e_share = ts['e2e'] / max(ts['total'], 1)
    per_kloc = ts['total'] / (ts['code_loc'] / 1000)
    checks = sum(s['asserts'] for s in ts['scenarios'].values())
    # the harness runs the game on a fixed step and counts the game's clock (AGILE.md epic 1)
    # (the check follows the code: `js::fixed_step()` is read into a local since the running clock,
    # and the harness's `after` call moved to harness/lib/snap.mjs in M2)
    deterministic = anchored(app_rs, 'js::fixed_step()', 'core/src/app.rs') and anchored(read('harness/hw.mjs') + read('harness/lib/snap.mjs'), "call('after'", 'harness/hw.mjs, harness/lib/snap.mjs')
    crate_loc = {}
    for f, v in cx['files'].items():
        if is_core(f):
            crate_loc[crate_of(f)] = crate_loc.get(crate_of(f), 0) + v['code_lines']
    big_crate = max(crate_loc, key=crate_loc.get)
    core_loc = crate_loc[big_crate]
    inc_client = sum(1 for r, k, p in dc['includes'] if 'game/assets' in p)

    dims = []

    def dim(name, weight, parts, mix=None):
        vals = [p[1] for p in parts]
        score = round(sum(v * w for v, w in zip(vals, mix)) if mix else sum(vals) / len(vals), 1)
        dims.append({'dimension': name, 'weight': weight, 'score': score, 'parts': parts})

    dim('1 Module dependency structure', 15, [
        (f'largest component cycle {scc}/{n}', lin(scc / n, 0.2, 1.0)),
        (f'mutual component pairs {len(mg["mutual_pairs"])}', lin(len(mg['mutual_pairs']), 0, 25)),
        (f'component graph density {edges / (n * (n - 1)):.2f}', lin(edges / (n * (n - 1)), 0.08, 0.3)),
        (f'core modules used per client {client_mods}', lin(sum(client_mods) / max(len(client_mods), 1), 4, 15))], [0.35, 0.25, 0.15, 0.25])
    dim('2 Cohesion', 12, [
        (f'code in files >1000 lines {big_share:.0%}', lin(big_share, 0.1, 0.7)),
        (f'Sim methods {co["Sim"]["methods"]} in {len(co["Sim"]["files"])} files', lin(co['Sim']['methods'], 40, 250)),
        (f'largest file {biggest} code lines', lin(biggest, 800, 4000))])
    dim('3 API surface and encapsulation', 15, [
        (f'pub share of all struct fields {pub_fields / all_fields:.0%}', lin(pub_fields / all_fields, 0.25, 0.85)),
        (f'external writes to Sim fields {co["sim_fields"]["ext_writes"]} from {co["sim_fields"]["files_touching"]} files', lin(co['sim_fields']['ext_writes'], 50, 800)),
        (f'top-level items pub {top_pub / top_all:.0%}', lin(top_pub / top_all, 0.4, 0.9)),
        (f'string contracts: {mismatches} mismatches, schema-checked: {"yes" if schema else "no"}', 0.5 * lin(mismatches, 0, 10) + 0.5 * (10 if schema else 0))], [0.3, 0.3, 0.15, 0.25])
    dim('4 Change coupling (history)', 15, [
        (f'hub files per merge {ct["hubs_mean"]:.1f}/9 (the last {ct["hubs_merges"]} merges)', lin(ct['hubs_mean'], 2, 9)),
        (f'core commits also touching harness code / page {max(hist_with.get("harness-code", 0), hist_with.get("page", 0)) / cc:.0%}', lin(max(hist_with.get('harness-code', 0), hist_with.get('page', 0)) / cc, 0.05, 0.5)),
        (f'busiest file in {top_hub:.0%} of commits', lin(top_hub, 0.08, 0.4)),
        (f'top code merge hotspot in {merge_top_code:.0%} of merges', lin(merge_top_code, 0.1, 0.8)),
        (f'median files per commit {hi["width_median"]}', lin(hi['width_median'], 3, 12))])
    dim('5 Client contract', 10, [
        (f'core commits touching WebGPU client {hist_with.get("webgpu", 0) / cc:.0%}', lin(hist_with.get('webgpu', 0) / cc, 0.05, 0.4)),
        (f'core items imported by the client and tools {client_items}', lin(client_items, 20, 150)),
        (f'contract tests (gfx, app::tests::mirror) {gfx_tests}', lin(gfx_tests, 6, 0))])
    dim('6 Complexity', 8, [
        (f'p90 function length {cx["summary"]["p90"]}', lin(cx['summary']['p90'], 30, 100)),
        (f'core functions >100 lines {cx["summary"]["fns_over_100"]}', lin(cx['summary']['fns_over_100'], 5, 60)),
        (f'core functions >50 decision points {dec50}', lin(dec50, 3, 50)),
        (f'literals per named const {cx["summary"]["magic"] / max(cx["summary"]["consts"], 1):.0f}:1', lin(cx['summary']['magic'] / max(cx['summary']['consts'], 1), 5, 40))])
    dim('7 Tests as a safety net', 12, [
        (f'code in modules without tests {ts["untested_loc"] / ts["code_loc"]:.0%}', lin(ts['untested_loc'] / ts['code_loc'], 0.1, 0.7)),
        (f'end-to-end share of unit tests {e2e_share:.0%}', lin(e2e_share, 0.3, 0.9)),
        (f'tests per kLOC {per_kloc:.1f}', lin(per_kloc, 15, 0)),
        (f'harness checks {checks}, deterministic stepping: {"yes" if deterministic else "no"}', lin(checks, 800, 100) * (1 if deterministic else 0.75))])
    dim('8 Duplication', 5, [
        (f'exact clone lines {du["exact"]["share"]:.1%}', lin(du['exact']['share'], 0.01, 0.12)),
        (f'renamed clone lines {du["renamed"]["share"]:.1%}', lin(du['renamed']['share'], 0.02, 0.15))])
    dim('9 Docs and hygiene', 5, [
        (f'doc code refs resolving {dc["doc_ref_accuracy"]:.1%}', lin(dc['doc_ref_accuracy'], 1.0, 0.8)),
        (f'TODO/FIXME {dc["todo"]}', lin(dc['todo'], 0, 100)),
        (f'dead-code allows {dc["allow"]}', lin(dc['allow'], 0, 30)),
        (f'harness/README.md changed on both sides of {readme_merge:.0%} of merges', lin(readme_merge, 0.1, 0.8))])
    dim('10 Build/asset/parallel-work factors', 3, [
        (f'largest core crate ({big_crate}; ' + ', '.join(f'{c} {n}' for c, n in sorted(crate_loc.items())) + f') {core_loc} code lines in one compilation unit', lin(core_loc, 10000, 50000)),
        (f'core include_bytes! into game/assets {inc_client}', lin(inc_client, 0, 30))])
    overall = round(sum(d['score'] * d['weight'] for d in dims) / sum(d['weight'] for d in dims), 1)
    md = ['## Scores (generated by score.py)', '', f'**Overall (weighted): {overall} / 10**', '']
    md.append(md_table([(d['dimension'], d['weight'], d['score'], '; '.join(f'{p[0]} -> {p[1]:.1f}' for p in d['parts'])) for d in dims], ['dimension', 'weight %', 'score', 'inputs -> sub-scores']))
    # a sub-score at 0 cannot fall: its number is printed against the end of its scale, so that
    # it getting worse still shows
    floored = [f'{label} (0 from {v.bad:g})' for d in dims for label, v in d['parts'] if isinstance(v, Sub) and v == 0]
    md += ['', 'Beyond the floor (sub-scores at 0, which the overall score no longer follows): ' + ('; '.join(floored) or 'none')]
    json.dump({'overall': overall, 'dims': dims}, open(f'{OUT}/score.json', 'w'), indent=1)
    open(f'{OUT}/score.md', 'w').write('\n'.join(md) + '\n')
    print('\n'.join(md))


if __name__ == '__main__':
    main()
