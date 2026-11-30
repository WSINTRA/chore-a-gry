#!/bin/bash
# Remakes the trailer from the current build, on the build machine (harness/remote.sh, slot
# "trailer"), and brings the MP4 back to ../trailer/ beside the checkout (outside the repository).
#
#   tools/trailer/make.sh            build, capture every shot, render sounds and cards, cut
#   tools/trailer/make.sh build      the client only
#   tools/trailer/make.sh capture [shot ...]
#   tools/trailer/make.sh extras     the game's sounds and the cards
#   tools/trailer/make.sh assemble   cut it again from what is there
#   tools/trailer/make.sh fetch      bring the trailer (and the shots' contact sheets) back
set -euo pipefail
HERE=$(cd "$(dirname "$0")/../.." && pwd)
export CAG_SLOT=${CAG_SLOT:-trailer}
R="$HERE/harness/remote.sh"
HOST=${CAG_REMOTE:-ws@192.168.1.120}; PORT=${CAG_REMOTE_PORT:-2323}
WORK=${CAG_REMOTE_DIR:-eggbox/cag-work}/$CAG_SLOT
# the main checkout's parent (a worktree's too): /Users/Apple/Development/3d_game/trailer
MAIN=$(dirname "$(cd "$HERE" && git rev-parse --path-format=absolute --git-common-dir)")
DEST=${TRAILER_DIR:-$(dirname "$MAIN")/trailer}

fetch() {
  mkdir -p "$DEST" "$HERE/harness/out/trailer/clips"
  rsync -az -e "ssh -p $PORT -o BatchMode=yes" "$HOST:$WORK/harness/out/trailer/chore-a-gry-trailer-720p.mp4" "$DEST/" || true
  rsync -az -e "ssh -p $PORT -o BatchMode=yes" --include '*.jpg' --include '*.json' --exclude '*' "$HOST:$WORK/harness/out/trailer/clips/" "$HERE/harness/out/trailer/clips/"
  echo "$DEST/chore-a-gry-trailer-720p.mp4"
}

case "${1:-all}" in
  build) "$R" build --no-test ;;
  capture) shift; "$R" sh "node tools/trailer/capture.mjs $*" ;;
  extras) "$R" sh 'node tools/trailer/extras.mjs' ;;
  assemble) "$R" sh 'node tools/trailer/assemble.mjs' && fetch ;;
  fetch) fetch ;;
  all)
    "$R" build --no-test
    "$R" sh 'node tools/trailer/capture.mjs && node tools/trailer/extras.mjs && node tools/trailer/assemble.mjs'
    fetch ;;
  *) sed -n '2,10p' "$0"; exit 2 ;;
esac
