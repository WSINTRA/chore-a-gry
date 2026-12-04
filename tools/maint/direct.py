"""The simulation's people, vehicles and player are nobody's fields outside `sim/`
(docs/MAINTENANCE_REVIEW.md, M34, "(j)").

`Sim`'s `humans`, `cars` and `player` are private to `sim/`, and the compiler holds that. Outside
it a feature reads the town by the questions of `sim::Known`, changes it by a verb of the
simulation (`sim/verbs.rs`, or beside the mechanics it works) or a cue, and holds its own people
and vehicles by the handle it was given for them (`sim::Mine`); the harness's commands and the
tests go in by `sim::Rig`. This stops the run if:

- `core/src/sim.rs` declares one of the three with any `pub` (opened again);
- code outside `sim/` (tests apart) names `.humans`, `.cars` or `.player` on anything but `self`
  (the renderer's own figures are `self.humans`, `self.cars`, `self.player`, and in `render/`
  `r.player` where the renderer is handed about as `r`): a count by pattern, kept at none so
  that no other struct grows a field that reads like the simulation's;
- anything, tests included, assigns to a field of `him()`, `shot()` or `looks()`: the answer is
  a copy, and the write is lost.

    python3 -B tools/maint/direct.py
"""
import re
import sys

from common import TEST_FILES, core_files, core_module, read, short, stripped

USE = re.compile(r'(?<!\bself)\.(humans|cars|player)\b(?!\s*\()')
# (in `render/` the renderer is handed about as `r` too, `r: &mut Render`, and its own figures
# have these names: `r.player.root` is no use of the simulation's)
USE_RENDER = re.compile(r'(?<!\bself)(?<!\br)\.(humans|cars|player)\b(?!\s*\()')
# One of the three declared in `Sim` with a visibility.
OPEN = re.compile(r'^\s*pub(\([^)]*\))?\s+(humans|cars|player)\s*:', re.M)

# A write to a copy: `him()` answers with a copy of what is known of him, so `s.him().x = 1.0`
# (or a tuple assignment with one in it) compiles and changes nothing. Tests included.
# (`shot()` and `looks()`, the camera's answers, are copies too)
LOST = re.compile(r'\b(?:him|shot|looks)\(\)(?:\.\w+)+([ \t]*,[^;=\n]*)?\)?[ \t]*[-+*/|&]?(?<![<>!=])=(?![=>])')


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


def opened():
    """The three as `Sim` declares them, if any has a `pub`."""
    src = read('core/src/sim.rs')
    body = src[src.index('pub struct Sim {'):]
    body = body[:body.index('\n}\n')]
    return sorted({m.group(2) for m in OPEN.finditer(body)})


def main():
    lost = lost_writes()
    if lost:
        sys.exit('direct.py: A WRITE TO A COPY (`him().field = ...`, `shot().pos = ...`, `looks().yaw = ...` change nothing: the answers are copies): '
                 + ', '.join(lost) + '. Change him by a verb of the simulation (`sim/verbs.rs`), the camera by `look_along`, `tilt`, `frame`; a harness command or a test changes him by `rig().him`.')
    how = ('Read by a question of `sim::Known` (`him()`, `his_car()`, `person(id)`, `car(id)`, `people()`, `cars()`), '
           'change by a verb of the simulation (`sim/verbs.rs`) or a cue, hold what the feature itself brought in by its '
           '`sim::Mine`; a harness command or a test goes in by `sim::Rig`.')
    op = opened()
    if op:
        sys.exit('direct.py: `Sim` DECLARES ' + ', '.join(f'`{n}`' for n in op) + ' WITH `pub` (core/src/sim.rs): they are private to `sim/`. ' + how)
    now = count()
    if now:
        sys.exit('direct.py: THE SIMULATION\'S `humans`, `cars` OR `player` NAMED OUTSIDE `sim/`: '
                 + ', '.join(f'{f} {n}' for f, n in sorted(now.items())) + '.\n' + how
                 + ' (A field of another struct with one of these names, on a receiver that is not `self`, is counted too: name it otherwise.)')
    print('direct uses of humans/cars/player outside sim/: none (the three are private to sim/)')


if __name__ == '__main__':
    main()
