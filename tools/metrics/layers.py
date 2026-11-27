#!/usr/bin/env python3
"""Upward dependencies against an intended layering of the core's top-level modules.

Reads tools/maint/out/modgraph.json (run `sh tools/maint/run_all.sh` first) and prints every
component edge that points from a lower layer to a higher one (the items: REPORT.md's mutual pairs).

    python3 -B tools/metrics/layers.py

The layers are a proposal (docs/MAINTENANCE_REVIEW.md), lowest first: a module may use its own
layer and those below."""
import json
import os

LAYERS = [
    ("0 leaf", {"math", "grid", "sun", "json", "js", "(root)"}),
    ("1 data and geometry", {"plan", "terrain", "roads", "world", "tex", "meshgen", "models", "gfx", "weather", "face"}),
    ("2 town builders", {"town", "docks"}),
    ("3 simulation", {"sim", "animals", "bus", "crowd", "driven", "fight", "boxing", "gang", "prejudice",
                      "stealth", "strays", "garden", "busker", "radio", "jobs", "ragdoll", "gesture", "fx", "record"}),
    ("4 story", {"story"}),
    ("5 shell registry", {"feature"}),
    ("6 posing", {"render", "beasts"}),
    ("7 app", {"app"}),
]
LEVEL = {m: i for i, (_, ms) in enumerate(LAYERS) for m in ms}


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
    unknown = sorted(set(edges) - set(LEVEL))
    if unknown:
        print(f"\nnot placed in a layer: {unknown}")


if __name__ == "__main__":
    main()
