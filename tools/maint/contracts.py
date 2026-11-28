"""Stringly-typed interfaces and whether their two ends agree.

1. Harness commands: `App::commands` (the shell's `COMMANDS` and each feature's `commands`, which
   the page hands the runners at start-up) vs the README tables vs what the scenarios use.
2. Snapshot fields: keys written by the snapshot functions vs keys the scenarios assert on vs README.
3. window.hw bridge: js.rs extern fns vs keys defined on window.hw in executor-wasm/main.js.
4. Key bits: js.rs K_* vs main.js hwTest.bits / key map.
5. HUD string: '|' fields written by App::hud vs f[N] indexes read by main.js.

Output: out/contracts.json, out/contracts.md
"""
import glob
import json
import os
import re

from common import OUT, REPO, core_files, md_table, read
from cohesion import functions
from rustlex import match_brace, strip


def command_arms():
    raw = read('core/src/app/commands.rs')
    s = strip(raw)
    m = re.search(r'fn command\s*\(', s)
    o = s.index('{', m.end())
    c = match_brace(s, o)
    mm = re.search(r'match name\s*\{', s[o:c])
    bo = o + mm.end() - 1
    bc = match_brace(s, bo)
    arms = set()
    depth = 0
    pos = bo + 1
    for sline in s[bo + 1:bc].split('\n'):
        if depth == 0:
            m2 = re.match(r'\s*("[\w-]+"(?:\s*\|\s*"[\w-]+")*)', raw[pos:pos + len(sline)])
            if m2:
                arms |= set(re.findall(r'"([\w-]+)"', m2.group(1)))
        depth += sum(sline.count(x) for x in '{([') - sum(sline.count(x) for x in '})]')
        pos += len(sline) + 1
    # and the commands the features answer (`fn commands` of an `impl Feature for`)
    for rel in [os.path.join(REPO, f) for f in core_files()]:
        t = open(rel, encoding='utf-8').read()
        for m3 in re.finditer(r'impl (?:[\w:]+::)?Feature for \w+ \{', t):
            body = t[m3.end():match_brace(t, m3.end() - 1)]
            c3 = re.search(r'fn commands\(&self\)[^{]*\{\s*&\[([^\]]*)\]', body)
            if c3:
                arms |= set(re.findall(r'"([\w-]+)"', c3.group(1)))
    return arms


def native_steps():
    """The runners' own steps (a `case '...'` of hw.mjs); every other step must be a game command."""
    return set(re.findall(r"case '(\w+)'", read('harness/hw.mjs')))


def docs_sections(head):
    """The sections headed `head` of the harness's reference, one file per subsystem
    (harness/docs/*.md), each to the next `## `."""
    out = []
    for f in sorted(glob.glob(os.path.join(REPO, 'harness/docs/*.md'))):
        t = open(f, encoding='utf-8').read()
        if f'\n{head}\n' in t:
            out.append(t.split(f'\n{head}\n', 1)[1].split('\n## ', 1)[0])
    return '\n'.join(out)


def readme_commands():
    return set(re.findall(r'^\| `(\w+)', docs_sections('## Commands'), re.M))


def scenario_steps():
    ops, fields = {}, {}
    for f in sorted(glob.glob(os.path.join(REPO, 'harness/scenarios/*.hw'))):
        name = os.path.basename(f)[:-3]
        for line in open(f).read().split('\n'):
            for st in line.split('#')[0].split(';'):
                w = st.split()
                if not w:
                    continue
                ops.setdefault(w[0], set()).add(name)
                if w[0] in ('expect', 'until') and len(w) > 1:
                    fields.setdefault(w[1], set()).add(name)
    return ops, fields


def snapshot_keys():
    keys = {}
    for rel in [os.path.join(REPO, f) for f in core_files()]:
        rel = os.path.relpath(rel, REPO)
        raw = read(rel)
        s = strip(raw)
        for name, a, b in functions(s):
            if name in ('snapshot', 'snapshot_json') or name.endswith('_snapshot'):
                for k in re.findall(r'\\"(\w+)\\":', raw[a:b]):
                    keys.setdefault(k, set()).add(f'{rel}:{name}')
    # the lists (app::SNAPSHOT_KEYS, the shell's, and each feature's own SNAPSHOT_KEYS) also name
    # keys made by format (the guards' g0_ .. g3_)
    for rel in [os.path.join(REPO, f) for f in core_files()]:
        rel = os.path.relpath(rel, REPO)
        for m in re.finditer(r'(?:pub(?:\(crate\))?\s+)?const SNAPSHOT_KEYS: &\[&str\] = &\[(.*?)\];', read(rel), re.S):
            for k in re.findall(r'"(\w+)"', m.group(1)):
                keys.setdefault(k, {f'{rel}:SNAPSHOT_KEYS'})
    return keys


def readme_fields():
    sec = docs_sections('## Snapshot fields')
    out = set()
    for tok in re.findall(r'`([^`]+)`', sec):
        for w in tok.split():
            w = re.sub(r'\[\d+\]$', '', w)
            if re.fullmatch(r'[a-z][a-z0-9_]*', w):
                out.add(w)
    return out


def page_snapshot_keys():
    """The snapshot keys the page adds to the core's (`hw.snapshot` in main.js): those of every
    `<object>.state()` it spreads in, and its own `key: value` pairs there."""
    js = read('executor-wasm/main.js')
    m = re.search(r'^\s*snapshot\(\)\s*\{([^\n]*)', js, re.M)
    line = m.group(1) if m else ''
    keys = set(re.findall(r'\b([a-z]\w*): ', line))
    for obj in re.findall(r'\.\.\.(\w+)\.state\(\)', line):
        # an object of main.js's own, or (since the page split into modules) one imported from
        # its own file: `import { gp } from './gamepad.js'` or `import * as dev from './dev.js'`
        src = js
        imp = re.search(r'^import (?:\{[^}]*\b' + obj + r'\b[^}]*\}|\* as ' + obj + r') from \'\./([\w.]+)\'', js, re.M)
        if imp:
            src = read('executor-wasm/' + imp.group(1))
        if imp and imp.group(0).startswith('import *'):
            body = src  # the module's exported state()
        else:
            o = re.search(r'^(?:export )?(?:const|let|var) ' + obj + r' = \{', src, re.M)
            if not o:
                continue
            body = src[o.end() - 1:match_brace(src, o.end() - 1) + 1]
        st = re.search(r'^\s*(?:export function )?state\(\)\s*\{', body, re.M)
        if st:
            keys |= set(re.findall(r'\b([a-z]\w*): ', body[st.end() - 1:match_brace(body, st.end() - 1) + 1]))
    return keys


def bridge():
    s = read('core/src/js.rs')
    imp = s.split('extern "C"', 1)[1].split('\n}\n', 1)[0]
    rust = set()
    for m in re.finditer(r'#\[wasm_bindgen\(js_namespace = hw(?:, js_name = (\w+))?\)\]\s*(?:///[^\n]*\n\s*)*pub fn (\w+)', imp):
        rust.add(m.group(1) or m.group(2))
    js = read('executor-wasm/main.js')
    blk = js.split('window.hw = {', 1)[1]
    depth, end = 1, 0
    for i, ch in enumerate(blk):
        depth += ch == '{'
        depth -= ch == '}'
        if depth == 0:
            end = i
            break
    blk = blk[:end]
    defined = set(re.findall(r'^  (\w+)\s*(?::|\()', blk, re.M)) | set(re.findall(r'window\.hw\.(\w+)\s*=', js))
    return rust, defined


def key_bits():
    s = read('core/src/js.rs')
    rust = {k: int(v) for k, v in re.findall(r'pub const (K_\w+): u32 = (\d+);', s)}
    js = read('executor-wasm/main.js')
    m = re.search(r'bits: \{([^}]*)\}', js)
    if m:
        test = {k: int(v) for k, v in re.findall(r'(\w+): (\d+)', m.group(1))}
    else:
        # one table: js::KEYS (name, constant), which the page builds hwTest.bits from
        t = re.split(r'pub(?:\(crate\))? const KEYS', s, 1)[1].split('];', 1)[0]
        test = {n: rust[k] for n, k in re.findall(r'\("(\w+)", (K_\w+)\)', t)}
    return rust, test


def hud_fields():
    s = read('core/src/app.rs')
    fn = s.split('fn hud(&mut self)', 1)[1].split('\n    fn ', 1)[0]
    js = read('executor-wasm/main.js')
    hud = js.split('hud: (s) => {', 1)[1].split('\n  },', 1)[0]
    idx = sorted({int(x) for x in re.findall(r'\bf\[(\d+)\]', hud)})
    keys = re.findall(r'\\"(\w+)\\":', fn)
    if keys:
        # a JSON object: its named fields
        return len(keys), idx, True
    first = re.search(r'"((?:\{[^}]*\}\|)+)"', fn).group(1)
    extra = sum(m.count('|') for m in re.findall(r'write!\(o, "(\|[^"]*)"', fn))
    return first.count('|') + extra, idx, False


def main():
    arms = command_arms()
    native = native_steps()
    doc = readme_commands()
    ops, fields = scenario_steps()
    keys = snapshot_keys()
    docf = readme_fields()
    rb, jb = bridge()
    kr, kt = key_bits()
    hud_n, hud_idx, hud_keyed = hud_fields()
    # the page's own fields (the radio, the score, the busker ...) come from main.js, not Rust
    js_snap = page_snapshot_keys()
    res = {}
    md = ['## Stringly-typed contracts (generated by contracts.py)', '']
    md += ['### Harness commands', '',
           f'`App::commands`: {len(arms)}; README command rows: {len(doc)}; scenario files: {len(glob.glob(os.path.join(REPO, "harness/scenarios/*.hw")))}', '',
           f'- commands not documented in README: {sorted(arms - doc) or "none"}',
           f'- README rows that are no command: {sorted(doc - arms - native - {"cmd"}) or "none"}',
           f'- runner steps that hide a command (it never reaches the game): {sorted(arms & native) or "none"}',
           f'- scenario ops neither harness-native nor a command (a run fails "unknown step"): {sorted(set(ops) - arms - native) or "none"}',
           f'- arms never used by any scenario: {sorted(arms - set(ops)) or "none"}', '']
    used = set(fields)
    produced = set(keys) | js_snap
    md += ['### Snapshot fields', '',
           f'Keys produced by the {len({w for v in keys.values() for w in v})} snapshot functions: {len(keys)} (+{len(js_snap)} from the page, main.js). Keys the scenarios assert on: {len(used)}. README-documented: {len(docf & produced)} of the produced.', '',
           f'- asserted in scenarios but produced by no snapshot function (assertion can only fail, or pass vacuously with `!=`): {sorted(used - produced) or "none"}',
           f'- produced but never asserted anywhere: {len(produced - used)} ({", ".join(sorted(produced - used)[:40])}{" ..." if len(produced - used) > 40 else ""})',
           f'- produced but not in README: {sorted(produced - docf) or "none"}',
           f'- documented in README but not produced: {sorted((docf - produced) & {k for k in docf if "_" in k or k in ("t", "fps")}) or "none"} (heuristic: only names that look like fields)',
           f'- produced by more than one function (later key silently wins in JSON.parse): {sorted(k for k, v in keys.items() if len(v) > 1) or "none"}', '']
    md += ['### window.hw bridge (js.rs extern fns vs main.js)', '',
           f'Rust imports {len(rb)} functions from `window.hw`; main.js defines {len(jb)}.',
           f'- imported by Rust but not defined in main.js (a wasm-bindgen import that throws at call time): {sorted(rb - jb) or "none"}',
           f'- defined in main.js but not imported: {sorted(jb - rb) or "none"}', '']
    vals_r = set(kr.values())
    vals_t = set(kt.values())
    md += ['### Key bits (js.rs K_* and the table js::KEYS, which main.js builds its key map and hwTest.bits from)', '',
           f'- K_* constants: {len(kr)}; hwTest.bits: {len(kt)}',
           f'- bits in hwTest with no K_* constant (used via numeric literals or not at all): {sorted(v for v in vals_t - vals_r)}',
           f'- K_* bits not drivable from a scenario: {sorted(k for k, v in kr.items() if v not in vals_t) or "none"}', '']
    md += ['### HUD string', '',
           (f'`App::hud` writes a JSON object with {hud_n} named fields; main.js reads positional `f[N]` indexes: {hud_idx or "none"}.' if hud_keyed else
            f'`App::hud` writes about {hud_n + 1} `|`-separated positional fields; main.js reads indexes {hud_idx}. A field inserted in the middle shifts every later index on the JS side with no error.'), '']
    res = {'arms': sorted(arms), 'undoc_rows': sorted(doc - arms - native - {'cmd'}), 'undoc_arms': sorted(arms - doc),
           'unused_arms': sorted(arms - set(ops)), 'snapshot_keys': len(keys), 'asserted': len(used), 'asserted_missing': sorted(used - produced),
           'never_asserted': len(produced - used), 'undocumented_fields': sorted(produced - docf), 'bridge_missing': sorted(rb - jb), 'bridge_extra': sorted(jb - rb),
           'hud_fields': hud_n if hud_keyed else hud_n + 1, 'hud_idx': hud_idx, 'hud_keyed': hud_keyed}
    json.dump(res, open(f'{OUT}/contracts.json', 'w'), indent=1)
    open(f'{OUT}/contracts.md', 'w').write('\n'.join(md) + '\n')
    print('\n'.join(md))


if __name__ == '__main__':
    main()


# ---------------------------------------------------------------- registration points
HUBS = ['core/src/sim.rs', 'core/src/app.rs', 'core/src/render.rs', 'core/src/js.rs', 'core/src/lib.rs', 'core/src/story/director.rs',
        'executor-wasm/main.js', 'harness/hw.mjs', 'harness/README.md']
FEATURES = {'gang': r'\bgang', 'prejudice': r'\bprej', 'boxing': r'\bbox(ing)?\b|\bfists?\b|\bbout', 'moves': r'\bmoves?\b|stamina|\broll', 'fx': r'\bfx\b|ignite', 'story': r'\bstory\b', 'jobs': r'\bjobs?\b', 'radio': r'\bradio'}


def code_only(h):
    """A hub's text without comments (and, for Rust, without its tests): what wires a feature in."""
    t = read(h)
    if h.endswith('.rs'):
        from rustlex import test_spans
        s = strip(t)
        lines = s.split('\n')
        for a, b in test_spans(s):
            for i in range(a - 1, b):
                lines[i] = ''
        return '\n'.join(lines)
    if h.endswith('.js') or h.endswith('.mjs'):
        return re.sub(r'//[^\n]*', '', t)
    return t


def registration(text=read):
    rows = []
    for f, pat in FEATURES.items():
        hits = [h for h in HUBS if re.search(pat, text(h), re.I)]
        rows.append((f, len(hits), ', '.join(os.path.basename(h) for h in hits)))
    return rows


if __name__ == '__main__':
    rows = registration()
    md = ['', '### Registration points: shared hub files a gameplay feature has to be wired into', '',
          md_table(rows, ['feature', f'hub files touched (of {len(HUBS)})', 'which']), '',
          f'Mean: {sum(r[1] for r in rows) / len(rows):.1f} hub files per feature.']
    code = registration(code_only)
    md += ['', 'Counting code only (no comments; for Rust no tests):', '',
           md_table(code, ['feature', f'hub files touched (of {len(HUBS)})', 'which']), '',
           f'Mean, code only: {sum(r[1] for r in code) / len(code):.1f} hub files per feature.']
    open(f'{OUT}/contracts.md', 'a').write('\n'.join(md) + '\n')
    d = json.load(open(f'{OUT}/contracts.json'))
    d['registration'] = rows
    d['registration_mean'] = sum(r[1] for r in rows) / len(rows)
    d['registration_code'] = code
    d['registration_code_mean'] = sum(r[1] for r in code) / len(code)
    json.dump(d, open(f'{OUT}/contracts.json', 'w'), indent=1)
    print('\n'.join(md))
