"""File discovery and module naming shared by the analysis scripts."""
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from rustlex import strip, strip_tests  # noqa: E402

REPO = os.environ.get('REPO', os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..')))
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'out')
os.makedirs(OUT, exist_ok=True)

EXCLUDE = re.compile(r'^(game/assets|target|pkg|\.claude/|node_modules|executor-wasm/pkg|webgpu/target)')


def tracked(pattern=None):
    files = subprocess.run(['git', '-C', REPO, 'ls-files'], capture_output=True, text=True).stdout.split('\n')
    files = [f for f in files if f and not EXCLUDE.match(f)]
    if pattern:
        files = [f for f in files if re.search(pattern, f)]
    return files


def read(rel):
    with open(os.path.join(REPO, rel), encoding='utf-8', errors='replace') as fh:
        return fh.read()


# The core is two crates since M19: chore_map (map/src) under chore_core (core/src), which
# re-exports every map module at the same path. The analyses treat them as one module tree.
CORE_SRC = ('core/src/', 'map/src/')
CRATES = {'core/src/': 'chore_core', 'map/src/': 'chore_map'}


def is_core(rel):
    return rel.startswith(CORE_SRC)


def crate_of(rel):
    return next(c for p, c in CRATES.items() if rel.startswith(p))


def short(rel):
    """core/src/sim.rs -> 'sim.rs', map/src/town/graph.rs -> 'town/graph.rs'"""
    for p in CORE_SRC:
        if rel.startswith(p):
            return rel[len(p):]
    return rel


def core_module(rel):
    """map/src/town/graph.rs -> 'town::graph'; core/src/lib.rs -> ''; map/src/lib.rs -> '(map)'"""
    p = short(rel)[:-3]
    if p == 'lib':
        return '' if rel.startswith('core/') else '(map)'
    return p.replace('/', '::')


class _TestFiles:
    """Core files that hold only tests: roads' three, the town graph's `wheels` and `invariants`
    (each declared `#[cfg(test)] mod`), and any `<module>::tests` (a module's
    tests in a file of their own, `<crate>/src/<module>/tests.rs`) or file under it
    (`app::tests::told`, a helper of app's tests), the simulation's two (`sim::traffic_tests`, `sim::lip_tests`) and the ride's
    (`ride_on::moor_ride_tests`: each declared `#[cfg(test)] mod`). Their tests count for the module they
    belong to (`test_owner`)."""
    NAMED = {'roads::tests', 'roads::tests_graph', 'roads::tests_height', 'town::graph::wheels', 'town::graph::invariants', 'sim::traffic_tests', 'sim::lip_tests', 'ride_on::moor_ride_tests'}

    def __contains__(self, mod):
        return mod in self.NAMED or mod.endswith('::tests') or '::tests::' in mod


TEST_FILES = _TestFiles()


def test_owner(mod):
    """The module whose tests a core module holds: itself, or for a test file its parent."""
    if '::tests::' in mod:
        return mod.split('::tests::')[0]
    return mod.rsplit('::', 1)[0] if mod in TEST_FILES else (mod or '(lib)')


def core_files():
    return [f for f in tracked(r'^(core|map)/src/.*\.rs$')]


def client_files():
    return [f for f in tracked(r'^(webgpu|tools/maps)/src/.*\.rs$')]


def component(mod):
    return mod.split('::')[0] if mod else '(root)'


def client_of(rel):
    if rel.startswith('webgpu/'):
        return 'webgpu'
    return 'tools'


_cache = {}


def stripped(rel, tests=False):
    """comment/string stripped source; tests=False also blanks inline #[cfg(test)] modules."""
    key = (rel, tests)
    if key not in _cache:
        s = strip(read(rel))
        _cache[key] = s if tests else strip_tests(s)
    return _cache[key]


def md_table(rows, headers):
    out = ['| ' + ' | '.join(headers) + ' |', '|' + '|'.join(['---'] * len(headers)) + '|']
    for r in rows:
        out.append('| ' + ' | '.join(str(x) for x in r) + ' |')
    return '\n'.join(out)
