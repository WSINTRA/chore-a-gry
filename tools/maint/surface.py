"""API surface and field-level coupling.

Per core module: pub vs private items; pub items never named outside their file (over-exposed);
per struct with pub fields: how many other files read / write those fields (field coupling).
Field names shared by several structs are 'ambiguous' and left out of the totals (reported apart).

Output: out/surface.json, out/surface.md
"""
import json
import re
from collections import defaultdict

from common import OUT, TEST_FILES, client_files, core_files, core_module, md_table, stripped
from rustlex import match_brace

CORE = [f for f in core_files() if core_module(f) not in TEST_FILES]
ALL = CORE + client_files()

ITEM = re.compile(r'^(\s*)(pub(?:\((?:crate|super|in [\w:]+)\))?\s+)?(?:(?:async|const|unsafe|extern "C")\s+)*(fn|struct|enum|const|static|type|trait|mod)\s+(\w+)', re.M)


def items(rel):
    s = stripped(rel)
    out = []
    for m in ITEM.finditer(s):
        indent, vis, kind, name = len(m.group(1)), (m.group(2) or '').strip(), m.group(3), m.group(4)
        if kind == 'mod':
            continue
        method = indent > 0 and kind in ('fn', 'const', 'type')
        out.append({'name': name, 'kind': kind, 'vis': vis or 'priv', 'method': method, 'line': s.count('\n', 0, m.start()) + 1})
    return out


def structs(rel):
    s = stripped(rel)
    res = []
    for m in re.finditer(r'(pub(?:\([^)]*\))?\s+)?struct\s+(\w+)(?:<[^>{]*>)?\s*\{', s):
        o = m.end() - 1
        c = match_brace(s, o)
        body = s[o + 1:c]
        # only top-level field lines of the body
        fields = []
        depth = 0
        for line in body.split('\n'):
            if depth == 0:
                fm = re.match(r'\s*(pub(?:\([^)]*\))?\s+)?(\w+)\s*:', line)
                if fm:
                    fields.append((fm.group(2), bool(fm.group(1)) and not fm.group(1).startswith('pub(')))
            depth += line.count('{') + line.count('(') + line.count('[') + line.count('<') - line.count('}') - line.count(')') - line.count(']') - line.count('>')
            depth = max(depth, 0)
        res.append({'struct': m.group(2), 'pub_struct': bool(m.group(1)), 'fields': fields})
    return res


WRITE_OPS = r'(?:\[[^\]\n]*\]|\.\w+(?!\s*\())*\s*(?:[+\-*/|&^]|<<|>>)?=(?![=>])'
MUT_METHODS = r'(?:\[[^\]\n]*\]|\.\w+(?!\s*\())*\.(?:push|push_str|insert|remove|retain|clear|extend|truncate|drain|swap_remove|pop|sort\w*|get_mut|iter_mut|entry|take|replace|append|dedup\w*|resize|as_mut|set_\w+)\s*\('


def main():
    per_mod = {}
    all_structs = []
    for rel in CORE:
        mod = core_module(rel) or '(lib)'
        its = items(rel)
        top = [i for i in its if not i['method']]
        meth = [i for i in its if i['method']]
        per_mod[mod] = {
            'file': rel,
            'pub_items': sum(1 for i in top if i['vis'] == 'pub'),
            'crate_items': sum(1 for i in top if i['vis'].startswith('pub(')),
            'priv_items': sum(1 for i in top if i['vis'] == 'priv'),
            'pub_methods': sum(1 for i in meth if i['vis'] == 'pub'),
            'priv_methods': sum(1 for i in meth if i['vis'] != 'pub'),
            'items': its,
        }
        for st in structs(rel):
            st['module'] = mod
            st['file'] = rel
            all_structs.append(st)
    # name -> files mentioning it (outside its own file)
    texts = {rel: stripped(rel) for rel in ALL}
    words = {rel: set(re.findall(r'\b\w+\b', t)) for rel, t in texts.items()}
    over = {}
    for mod, d in per_mod.items():
        unused = []
        for i in d['items']:
            if i['vis'] != 'pub' or i['name'] in ('new', 'default', 'fmt', 'from', 'drop', 'eq', 'hash', 'clone'):
                continue
            used = any(i['name'] in w for r, w in words.items() if r != d['file'])
            if not used:
                unused.append(i['name'])
        over[mod] = unused
        d['pub_unused_outside'] = len(unused)
    # field coupling
    owners = defaultdict(list)
    for st in all_structs:
        for f, pub in st['fields']:
            owners[f].append(st['struct'])
    srows = []
    field_detail = {}
    for st in all_structs:
        pubf = [f for f, p in st['fields'] if p]
        if not pubf:
            continue
        reads, writes, rfiles, wfiles, amb = 0, 0, set(), set(), []
        per_field = {}
        for f in pubf:
            if len(owners[f]) > 1:
                amb.append(f)
                continue
            fr = fw = 0
            ffiles = set()
            for rel, t in texts.items():
                if rel == st['file']:
                    continue
                n = len(re.findall(r'\.' + f + r'\b(?!\s*\()', t))
                if not n:
                    continue
                w = len(re.findall(r'\.' + f + r'\b(?!\s*\()' + WRITE_OPS, t)) + len(re.findall(r'\.' + f + r'\b' + MUT_METHODS, t)) + len(re.findall(r'&mut\s+[\w.\[\]]*\.' + f + r'\b', t))
                fr += n
                fw += w
                rfiles.add(rel)
                ffiles.add(rel)
                if w:
                    wfiles.add(rel)
            reads += fr
            writes += fw
            per_field[f] = {'refs': fr, 'writes': fw, 'files': len(ffiles)}
        field_detail[st['module'] + '::' + st['struct']] = per_field
        srows.append({'struct': st['struct'], 'module': st['module'], 'fields': len(st['fields']), 'pub_fields': len(pubf),
                      'ambiguous': len(amb), 'ext_refs': reads, 'ext_writes': writes, 'ext_files': len(rfiles), 'ext_write_files': len(wfiles),
                      'write_files': sorted(wfiles)})
    srows.sort(key=lambda r: -r['ext_refs'])
    tot_pub_fields = sum(r['pub_fields'] for r in srows)
    tot_fields = sum(len(st['fields']) for st in all_structs)
    json.dump({'total_fields': tot_fields, 'total_pub_fields': tot_pub_fields, 'modules': {k: {kk: vv for kk, vv in v.items() if kk != 'items'} for k, v in per_mod.items()}, 'overexposed': over,
               'structs': srows, 'field_detail': field_detail}, open(f'{OUT}/surface.json', 'w'), indent=1)
    md = ['## API surface (generated by surface.py)', '']
    tp = sum(d['pub_items'] for d in per_mod.values())
    tpr = sum(d['priv_items'] + d['crate_items'] for d in per_mod.values())
    tu = sum(d['pub_unused_outside'] for d in per_mod.values())
    tpm = sum(d['pub_methods'] for d in per_mod.values())
    tprm = sum(d['priv_methods'] for d in per_mod.values())
    md.append(f'Top-level items: {tp} pub, {tpr} private/pub(crate) ({tp / (tp + tpr):.0%} pub). Methods/assoc: {tpm} pub, {tprm} private ({tpm / (tpm + tprm):.0%} pub).')
    md.append(f'pub items (incl. methods) never named in any other file: {tu}.')
    md.append(f'Struct fields in core: {tot_fields}; pub: {tot_pub_fields} in {len(srows)} structs with pub fields ({tot_pub_fields / tot_fields:.0%}).')
    md.append('')
    rows = [(m, d['pub_items'], d['crate_items'], d['priv_items'], d['pub_methods'], d['priv_methods'], d['pub_unused_outside'])
            for m, d in sorted(per_mod.items(), key=lambda kv: -(kv[1]['pub_items'] + kv[1]['pub_methods']))]
    md.append(md_table(rows, ['module', 'pub items', 'pub(crate)', 'private', 'pub methods', 'private methods', 'pub never used outside file']))
    md += ['', '### Field-level coupling: structs whose pub fields are touched from other files (unique field names only)', '']
    rows = [(r['module'] + '::' + r['struct'], r['fields'], r['pub_fields'], r['ambiguous'], r['ext_refs'], r['ext_writes'], r['ext_files'], r['ext_write_files'])
            for r in srows[:30]]
    md.append(md_table(rows, ['struct', 'fields', 'pub fields', 'ambiguous names', 'ext. refs', 'ext. writes', 'files reading', 'files writing']))
    md += ['', 'Total external field refs (unique names): %d; external writes: %d' % (sum(r['ext_refs'] for r in srows), sum(r['ext_writes'] for r in srows))]
    for key in ('sim::Sim', 'sim::Player', 'sim::Car', 'sim::Human', 'app::App', 'world::World', 'story::director::Director', 'jobs::Jobs'):
        if key in field_detail:
            top = sorted(field_detail[key].items(), key=lambda kv: -kv[1]['refs'])[:15]
            md.append(f'- `{key}` most-touched fields: ' + ', '.join(f'{f} ({v["refs"]} refs/{v["writes"]} w/{v["files"]} files)' for f, v in top))
    md += ['', '### Over-exposed: pub items named nowhere outside their file (could be private)', '']
    for m, u in sorted(over.items(), key=lambda kv: -len(kv[1])):
        if u:
            md.append(f'- {m} ({len(u)}): {", ".join(u[:25])}{" ..." if len(u) > 25 else ""}')
    open(f'{OUT}/surface.md', 'w').write('\n'.join(md) + '\n')
    print('\n'.join(md))


if __name__ == '__main__':
    main()
