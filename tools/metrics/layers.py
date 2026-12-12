#!/usr/bin/env python3
"""Upward dependencies against an intended layering of the core's top-level modules.

Reads tools/maint/out/modgraph.json (run `sh tools/maint/run_all.sh` first) and prints every
component edge that points from a lower layer to a higher one (the items: REPORT.md's mutual pairs).

    python3 -B tools/metrics/layers.py

The layers are a proposal (docs/MAINTENANCE_REVIEW.md), lowest first: a module may use its own
layer and those below. Since M19 the modules in map/src are the crate chore_map, which cannot use
chore_core: the compiler holds that line; the script prints the edges across it (none).

Exits non-zero, naming it, if a module is in no layer: a new one is placed in LAYERS here."""
import json
import os
import sys

LAYERS = [
    # (coats, signfont: placed 2026-11-28, M29; they use nothing; compare: 2026-12-02, the same)
    ("0 leaf", {"math", "grid", "sun", "json", "js", "(root)", "(map)", "coats", "signfont", "compare"}),
    ("1 data and geometry", {"plan", "terrain", "roads", "world", "tex", "meshgen", "models", "gfx", "weather", "face", "look"}),
    ("2 town builders", {"town", "docks"}),
    # added 2026-11-28 (M23): what stands on the map, over the builders and under the simulation
    ("2b footing", {"footing"}),
    # placed 2026-12-11: the scooter race routes (map/src/courses.rs), laid on the footing
    ("2c routes", {"courses"}),
    ("3 simulation", {"sim", "animals", "bus", "crowd", "driven", "fight", "boxing", "gang", "prejudice",
                      "stealth", "strays", "garden", "busker", "radio", "jobs", "ragdoll", "gesture", "fx", "record",
                      # added 2026-11-28 (modules since M19): features and their data
                      "clocks", "signals", "scramblers", "ride", "ride_on", "dev", "act", "daytime", "varder",
                      # placed 2026-11-28 (M29: they had been skipped without a word)
                      "eggs", "farmyard",
                      # placed 2026-12-02 (M26a: the run stopped on them): features
                      "plant", "site",
                      # placed 2026-12-03 (M34: the harness's `act` out of gesture.rs, and its
                      # handles on what the townsfolk carry and on his moves out of `sim/`)
                      "puppets", "carrying", "moveset",
                      # placed 2026-12-05 (first-ten.md FT1, FT5): features
                      "firsts", "onhome",
                      # placed 2026-12-03 (M34 h1): the match on the pubs' screens, out of
                      # garden.rs; it names nothing of the simulation (the time and the map only)
                      "matchday",
                      # placed 2026-12-05 (horsemanship H6, H11): features over the simulation
                      "cob", "trotting",
                      # placed 2026-12-05: the cattle grid's rattle and the cob's refusal, a feature
                      "cattle_grid",
                      # placed 2026-12-05: the harness's show of a match's animations, a feature
                      "trotshow",
                      # placed 2026-12-09: the demolition derby on The Green, a feature
                      "derby",
                      # placed 2026-12-11: the mobility scooters, the Pavement Proficiency and the
                      # scooter races, features over the simulation
                      "scooters", "proficiency", "races"}),

    ("4 story", {"story"}),
    ("5 shell registry", {"feature"}),
    ("6 posing", {"render", "beasts"}),
    ("7 app", {"app"}),
]
LEVEL = {m: i for i, (_, ms) in enumerate(LAYERS) for m in ms}
# the crate chore_map (map/src); everything else of the core is chore_core (core/src)
_MAP_SRC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "map", "src")
MAP_CRATE = {"(map)"} | {f[:-3] for f in (os.listdir(_MAP_SRC) if os.path.isdir(_MAP_SRC) else []) if f.endswith(".rs") and f != "lib.rs"}


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    g = json.load(open(os.path.join(here, "..", "maint", "out", "modgraph.json")))
    edges = g["comp_edges"]
    up = []
    for a, deps in edges.items():
        for b in deps:
            la, lb = LEVEL.get(a), LEVEL.get(b)
            if la is not None and lb is not None and lb > la:
                up.append((la, a, b))
    up.sort()
    print(f"{len(up)} upward edges of {sum(len(d) for d in edges.values())}\n")
    print("| from (layer) | to (layer) |")
    print("|---|---|")
    for la, a, b in up:
        print(f"| {a} ({LAYERS[la][0]}) | {b} ({LAYERS[LEVEL[b]][0]}) |")
    across = sorted((a, b) for a, deps in edges.items() if a in MAP_CRATE for b in deps if b not in MAP_CRATE)
    print(f"\nchore_map -> chore_core edges: {len(across)} {across if across else ''}")
    unknown = sorted((set(edges) | {b for deps in edges.values() for b in deps}) - set(LEVEL))
    if unknown:
        sys.exit(f"\nlayers.py: not placed in a layer: {unknown}. Their edges were not counted: give each a layer in LAYERS (tools/metrics/layers.py).")


if __name__ == "__main__":
    main()
