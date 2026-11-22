#!/bin/bash
# Draws the road network (core/map/network.txt and what the generators add) on the build machine
# and brings the pictures back to harness/out/roads/. Run from the repository root:
#   CAG_SLOT=<yours> harness/roads-picture.sh
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
"$HERE/harness/remote.sh" sh 'cargo test -p chore_core --release network_picture -- --ignored --nocapture 2>&1 | grep -v "^warning\|^ *|\|^ *=\|^ *-->\|^$" | tail -25'
mkdir -p "$HERE/harness/out/roads"
rsync -az -e "ssh -p ${CAG_REMOTE_PORT:-2323} -o BatchMode=yes" "${CAG_REMOTE:-ws@192.168.1.120}:${CAG_REMOTE_DIR:-eggbox/cag-work}/${CAG_SLOT:-main}/harness/out/roads/" "$HERE/harness/out/roads/"
