#!/bin/bash
# Draws the road network (map/data/network.txt and what the generators add) on the build machine
# and brings the pictures back to harness/out/roads/. Run from the repository root:
#   CAG_SLOT=<yours> harness/roads-picture.sh
#   CAG_SLOT=<yours> JUNCTIONS="-1005,-453.3;-414.9,-733.1" [JUNCTION_R=50] harness/roads-picture.sh
# Besides the map, junction-*.png: junctions as the tiles draw them, from above at 8 px to the
# metre, 30 m round or JUNCTION_R (town::graph::tests::junction_pictures: tarmac, paving,
# cobbles, grass by what is laid, a lane's worn verge olive, the paint white, the kerbs dark, the
# ground pale, dark red where it is left bare as tarmac and red wherever it comes up through what
# the roads lay), for the junctions that test names and any x,z in JUNCTIONS.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
"$HERE/harness/remote.sh" sh "cargo test -p chore_map --release network_picture -- --ignored --nocapture 2>&1 | grep -v '^warning\|^ *|\|^ *=\|^ *-->\|^\$' | tail -25; JUNCTIONS='${JUNCTIONS:-}' JUNCTION_R='${JUNCTION_R:-30}' cargo test -p chore_map --release junction_pictures -- --ignored --nocapture 2>&1 | grep 'junction-'"
mkdir -p "$HERE/harness/out/roads"
rsync -az -e "ssh -p ${CAG_REMOTE_PORT:-2323} -o BatchMode=yes" "${CAG_REMOTE:-ws@192.168.1.120}:${CAG_REMOTE_DIR:-eggbox/cag-work}/${CAG_SLOT:-main}/harness/out/roads/" "$HERE/harness/out/roads/"
