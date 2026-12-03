"""The simulation's people, vehicles and player are named directly by fewer files, never more
(docs/MAINTENANCE_REVIEW.md, M34, "(j)").

`Sim`'s `humans`, `cars` and `player` are still open fields. Outside `sim/` a feature reads the
town by the questions of `sim::Known`, changes it by a verb of the simulation (`sim/verbs.rs`)
or a cue, and holds its own people and vehicles by the handle it was given for them
(`sim::Mine`); the harness's commands and the tests go in by `sim::Rig`. Until the last direct
use is gone and the fields can be private, this holds the line: it counts, file by file, the
places outside `sim/` (tests apart) that name `.humans`, `.cars` or `.player` on anything but
`self` (the renderer's own figures are `self.humans`, `self.cars`, `self.player`, and in
`render/` `r.player` where the renderer is handed about as `r`; a count by
pattern, so another struct's field of the same name on another receiver is counted too), and
stops if a file has more than its line in direct.txt says, or a file has some and no line.
When a file has fewer, its line is lowered (a file at none loses its line): commit direct.txt
with the change that lowered it. Numbers only ever fall. It also stops at an assignment to a
field of `him()` anywhere, tests included: the answer is a copy, and the write is lost.

    python3 -B tools/maint/direct.py
"""
import os
import re
import sys

from common import TEST_FILES, core_files, core_module, short, stripped

HERE = os.path.dirname(os.path.abspath(__file__))
HELD = os.path.join(HERE, 'direct.txt')
FIX = 'tools/maint/direct.txt'
USE = re.compile(r'(?<!\bself)\.(humans|cars|player)\b(?!\s*\()')
# (in `render/` the renderer is handed about as `r` too, `r: &mut Render`, and its own figures
# have these names: `r.player.root` is no use of the simulation's)
USE_RENDER = re.compile(r'(?<!\bself)(?<!\br)\.(humans|cars|player)\b(?!\s*\()')
HEAD = """# Places outside `sim/` (tests apart) that name the simulation's `humans`, `cars` or `player`
# directly, a file a line: file, count (tools/maint/direct.py makes and checks it: it stops the
# run if a file has more than its line or has some and no line, and lowers a line that has
# fallen). Numbers only ever fall: read by `sim::Known`, change by a verb (`sim/verbs.rs`) or
# through `sim::Mine`; the harness and the tests by `sim::Rig`.
"""


# A write to a copy: `him()` answers with a copy of what is known of him, so `s.him().x = 1.0`
# (or a tuple assignment with one in it) compiles and changes nothing. Tests included.
LOST = re.compile(r'\bhim\(\)\.\w+([ \t]*,[^;=\n]*)?\)?[ \t]*[-+*/|&]?(?<![<>!=])=(?![=>])')


def lost_writes():
    out = []
    for f in core_files():
        if f.startswith('core/src/'):
            n = len(LOST.findall(stripped(f, tests=True)))
            if n:
                out.append(f'{short(f)} {n}')
    return out


def outside(rel):
    sh = short(rel)
    return rel.startswith('core/src/') and sh != 'sim.rs' and not sh.startswith('sim/') and core_module(rel) not in TEST_FILES


def count():
    now = {}
    for f in core_files():
        if not outside(f):
            continue
        n = len((USE_RENDER if short(f).startswith('render/') else USE).findall(stripped(f)))
        if n:
            now[short(f)] = n
    return now


def held():
    if not os.path.isfile(HELD):
        return None
    out = {}
    for ln in open(HELD, encoding='utf-8'):
        if ln.strip() and not ln.startswith('#'):
            f, n = ln.split()
            out[f] = int(n)
    return out


def write(now):
    with open(HELD, 'w', encoding='utf-8') as fh:
        fh.write(HEAD)
        for f, n in sorted(now.items(), key=lambda kv: (kv[1], kv[0])):
            fh.write(f'{f} {n}\n')


def main():
    lost = lost_writes()
    if lost:
        sys.exit('direct.py: A WRITE TO A COPY OF HIM (`him().field = ...` changes nothing: `sim::Him` is a copy): '
                 + ', '.join(lost) + '. Change him by a verb of the simulation (`sim/verbs.rs`); a harness command or a test by `rig().him`.')
    now = count()
    was = held()
    if was is None:
        if '--begin' not in sys.argv:
            sys.exit(f'direct.py: {FIX} is gone: the count of direct uses a file may have. Restore it from git; do not make a new one.')
        write(now)
        was = now
    worse = [(f, was.get(f, 0), n) for f, n in sorted(now.items()) if n > was.get(f, 0)]
    if worse:
        sys.exit('direct.py: MORE DIRECT USES OF THE SIMULATION\'S `humans`, `cars` OR `player` OUTSIDE `sim/`: '
                 + ', '.join(f'{f} {a} to {b}' for f, a, b in worse) + '.\n'
                 'Read by a question of `sim::Known` (`him()`, `his_car()`, `person(id)`, `car(id)`, `people()`, `cars()`), '
                 'change by a verb of the simulation (`sim/verbs.rs`) or a cue, hold what the feature itself brought in by its '
                 f'`sim::Mine`; a harness command or a test goes in by `sim::Rig`. Do not raise the number in {FIX}.')
    if now != was:
        write(now)
    total, before = sum(now.values()), sum(was.values())
    fell = f', down from {before} ({FIX} lowered: commit it)' if total < before else ''
    print(f'direct uses of humans/cars/player outside sim/: {total} in {len(now)} files{fell}')


if __name__ == '__main__':
    main()
