#!/bin/bash
# Remakes the scooter promo on the build machine (harness/remote.sh, slot "promo"; never "play")
# from the current build, and brings both cuts back to ../trailer/ beside the checkout (outside
# the repository). The launch trailer's shots.txt and edit.txt are not touched.
#
#   tools/trailer/promo-scooter/make.sh              build, film, sounds and cards, cut both
#   tools/trailer/promo-scooter/make.sh build        the client only
#   tools/trailer/promo-scooter/make.sh capture [shot ...]
#   tools/trailer/promo-scooter/make.sh extras       the game's sounds and the cards at both sizes
#   tools/trailer/promo-scooter/make.sh assemble     cut both again from what is there, and fetch
#   tools/trailer/promo-scooter/make.sh fetch        bring the cuts (and the shots' contact sheets) back
#
# A run there takes a few minutes; if the SSH session drops, the window in the remote tmux session
# goes on (harness/remote.sh) and `fetch` brings back what it made.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/../../.." && pwd)
export CAG_SLOT=${CAG_SLOT:-promo}
[ "$CAG_SLOT" = play ] && { echo 'not the play slot: it is the deploy'\''s'; exit 2; }
R="$HERE/harness/remote.sh"
HOST=${CAG_REMOTE:-ws@192.168.1.120}; PORT=${CAG_REMOTE_PORT:-2323}
WORK=${CAG_REMOTE_DIR:-eggbox/cag-work}/$CAG_SLOT
MAIN=$(dirname "$(cd "$HERE" && git rev-parse --path-format=absolute --git-common-dir)")
DEST=${TRAILER_DIR:-$(dirname "$MAIN")/trailer}
SET=promo-scooter WIDE=1920x1080 UP=1080x1920
T=tools/trailer

fetch() {
  mkdir -p "$DEST" "$HERE/harness/out/$SET/clips-$WIDE"
  rsync -az -e "ssh -p $PORT -o BatchMode=yes" "$HOST:$WORK/harness/out/$SET/$SET-$WIDE.mp4" "$HOST:$WORK/harness/out/$SET/$SET-$UP.mp4" "$DEST/" || true
  rsync -az -e "ssh -p $PORT -o BatchMode=yes" --include '*.jpg' --include '*.json' --exclude '*' "$HOST:$WORK/harness/out/$SET/clips-$WIDE/" "$HERE/harness/out/$SET/clips-$WIDE/"
  ls -l "$DEST/$SET-$WIDE.mp4" "$DEST/$SET-$UP.mp4"
}
extras="node $T/extras.mjs --set $SET --size $WIDE && node $T/extras.mjs --set $SET --size $UP cards"
# the upright cut is cropped from the wide clips: both are cut from clips-$WIDE
assemble="node $T/assemble.mjs --set $SET --size $WIDE && node $T/assemble.mjs --set $SET --size $UP --clips $WIDE"

case "${1:-all}" in
  build) "$R" build --client webgpu --no-test ;;
  capture) shift; "$R" sh "node $T/capture.mjs --set $SET --size $WIDE $*" ;;
  extras) "$R" sh "$extras" ;;
  assemble) "$R" sh "$assemble" && fetch ;;
  fetch) fetch ;;
  all)
    "$R" build --client webgpu --no-test
    "$R" sh "node $T/capture.mjs --set $SET --size $WIDE && $extras && $assemble"
    fetch ;;
  *) sed -n '2,13p' "$0"; exit 2 ;;
esac
