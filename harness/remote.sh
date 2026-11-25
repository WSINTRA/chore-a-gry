#!/bin/bash
# Runs the heavy work (client builds, harness scenarios, Blender bakes) on a faster machine over
# SSH, while files are still edited and screenshots still read on this one.
#
#   harness/remote.sh status
#   harness/remote.sh build [--no-test]                                 sync, build there, fetch the built clients back
#   harness/remote.sh run <scenario...> [--client webgpu]             sync, run there, fetch out/ back
#   harness/remote.sh do "<steps>" [--name x] [--client webgpu]       same, for inline steps
#   harness/remote.sh blender run assets/<script>.py [k=v ...]        sync, bake there, fetch game/assets and assets/out back
#   harness/remote.sh test                                            cargo test for the core, there
#   harness/remote.sh sh '<command>'                                  run a shell command in the remote work folder
#
# Each "slot" is a separate folder on the remote machine with its own build output, so agents that
# use different slots can build at the same time without waiting for, or breaking, each other:
#   CAG_SLOT=materials harness/remote.sh build --client webgpu
# Results always come back into this checkout (harness/out, executor-wasm/pkg*, game/assets).
#
# Commands run in a window of the remote tmux session "chore-a-gry" (CAG_TMUX) when it exists.
# Settings (environment): CAG_REMOTE (ws@192.168.1.120), CAG_REMOTE_PORT (2323),
# CAG_REMOTE_DIR (eggbox/cag-work), CAG_SLOT (main), CAG_BLENDER_PORT (9877 + slot offset).
set -euo pipefail

HOST=${CAG_REMOTE:-ws@192.168.1.120}
PORT=${CAG_REMOTE_PORT:-2323}
SLOT=${CAG_SLOT:-main}
WORK=${CAG_REMOTE_DIR:-eggbox/cag-work}/$SLOT
HERE=$(cd "$(dirname "$0")/.." && pwd)
SSH=(ssh -p "$PORT" -o BatchMode=yes -o ConnectTimeout=10 "$HOST")
RSYNC=(rsync -az -e "ssh -p $PORT -o BatchMode=yes")
ENVP='export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH";'
# a stable Blender bridge port per slot
BPORT=${CAG_BLENDER_PORT:-$((9877 + $(printf '%s' "$SLOT" | cksum | cut -d' ' -f1) % 20))}
[ "$SLOT" = main ] && BPORT=${CAG_BLENDER_PORT:-9877}

TMUX_SESSION=${CAG_TMUX:-chore-a-gry}

# Runs a command in the remote work folder. If the tmux session exists on the remote machine the
# command runs in its own window there (named after the slot), so whoever is sitting at that
# machine can watch it; output and exit status still come back here.
remote() {
  local tag="cag-$SLOT-$$-$RANDOM"
  printf '%s\n' "$ENVP cd ~/$WORK && { $* ; }" | "${SSH[@]}" "cat > /tmp/$tag.sh"
  "${SSH[@]}" "if tmux has-session -t $TMUX_SESSION 2>/dev/null; then
      tmux new-window -d -t $TMUX_SESSION: -n $SLOT \"bash -c 'bash /tmp/$tag.sh 2>&1 | tee /tmp/$tag.log; echo \\\${PIPESTATUS[0]} > /tmp/$tag.code'; tmux wait-for -S $tag\"
      tmux wait-for $tag
      cat /tmp/$tag.log; code=\$(cat /tmp/$tag.code 2>/dev/null || echo 1)
    else
      bash /tmp/$tag.sh; code=\$?
    fi
    rm -f /tmp/$tag.sh /tmp/$tag.log /tmp/$tag.code; exit \$code"
}

sync_up() {
  "${SSH[@]}" "mkdir -p ~/$WORK"
  "${RSYNC[@]}" --delete \
    --exclude '/target' --exclude '/webgpu/target' --exclude '/harness/out' --exclude '/harness/node_modules' \
    --exclude '/assets/out' --exclude '/executor-wasm/pkg' --exclude '/executor-wasm/pkg-webgpu' --exclude '/webgpu/pkg' \
    --exclude '.git' --exclude '/.claude' --exclude '__pycache__' --exclude '.DS_Store' \
    --exclude '/assets/music' \
    "$HERE/" "$HOST:$WORK/"
  # The author's music (assets/music) is kept out of git, so an agent's worktree has none: send
  # it from this checkout, or else from the main checkout the worktree belongs to.
  local music="$HERE/assets/music"
  if [ ! -d "$music" ]; then
    local common; common=$(cd "$HERE" && git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
    [ -n "$common" ] && music="$(dirname "$common")/assets/music"
  fi
  if [ -d "$music" ]; then "${RSYNC[@]}" --delete "$music/" "$HOST:$WORK/assets/music/"; fi
  remote '[ -d harness/node_modules ] || (cd harness && npm install --no-audit --no-fund >/dev/null 2>&1)'
}

fetch_out() { "${RSYNC[@]}" "$HOST:$WORK/harness/out/" "$HERE/harness/out/"; }
fetch_pkg() {
  for d in pkg pkg-webgpu; do
    "${SSH[@]}" "[ -d ~/$WORK/executor-wasm/$d ]" && "${RSYNC[@]}" --delete "$HOST:$WORK/executor-wasm/$d/" "$HERE/executor-wasm/$d/" || true
  done
}

cmd=${1:-}; shift || true
case "$cmd" in
  status)
    "${SSH[@]}" "$ENVP hostname; sysctl -n machdep.cpu.brand_string; uptime | sed 's/.*load/load/'; ls ~/${CAG_REMOTE_DIR:-eggbox/cag-work} 2>/dev/null | tr '\n' ' '; echo; (nc -z 127.0.0.1 $BPORT 2>/dev/null && echo 'blender bridge $BPORT up') || echo 'blender bridge $BPORT down'"
    ;;
  sync) sync_up ;;
  build)
    sync_up
    remote "cd harness && node hw.mjs build $*"
    fetch_pkg
    ;;
  run|do)
    sync_up
    set +e
    if [ "$cmd" = do ]; then steps=$1; shift; remote "cd harness && node hw.mjs do $(printf '%q' "$steps") $*"; else remote "cd harness && node hw.mjs run $*"; fi
    code=$?
    set -e
    fetch_out
    exit $code
    ;;
  test)
    sync_up
    remote "cargo test -p chore_core --release 2>&1 | grep -E '^test |test result|panicked|^error' | tail -60"
    ;;
  blender)
    sync_up
    remote "(nc -z 127.0.0.1 $BPORT 2>/dev/null) || (nohup /Applications/Blender.app/Contents/MacOS/Blender --background --online-mode --command blender_mcp --port $BPORT > /tmp/cag-blender-$BPORT.log 2>&1 & for i in 1 2 3 4 5 6 7 8 9 10; do sleep 1; nc -z 127.0.0.1 $BPORT 2>/dev/null && break; done)"
    set +e
    remote "node harness/blender.mjs $* --port $BPORT"
    code=$?
    set -e
    "${RSYNC[@]}" "$HOST:$WORK/game/assets/" "$HERE/game/assets/"
    "${RSYNC[@]}" "$HOST:$WORK/assets/out/" "$HERE/assets/out/" 2>/dev/null || true
    exit $code
    ;;
  story)
    # the story pipeline's check and generate steps (docs/STORY_PIPELINE.md): run there, and the
    # files it writes (voice scripts, manifest, mouth tracks, story scenarios, harness/out/story) come back
    sync_up
    set +e
    remote "cargo test -p chore_core --release --lib story_pipeline -- --ignored --nocapture 2>&1 | grep -vE '^(running|test result|\s*Finished|\s*Running|\s*Compiling)' | grep -v '^$'; exit \${PIPESTATUS[0]}"
    code=$?
    set -e
    "${RSYNC[@]}" --delete "$HOST:$WORK/voice/scripts/" "$HERE/voice/scripts/" 2>/dev/null || true
    "${RSYNC[@]}" "$HOST:$WORK/voice/manifest.json" "$HERE/voice/manifest.json" 2>/dev/null || true
    "${RSYNC[@]}" "$HOST:$WORK/story/mouth/tracks.txt" "$HERE/story/mouth/tracks.txt" 2>/dev/null || true
    "${RSYNC[@]}" --include 'story-*.hw' --exclude '*' "$HOST:$WORK/harness/scenarios/" "$HERE/harness/scenarios/"
    fetch_out
    exit $code
    ;;
  sh) sync_up; remote "$*" ;;
  *) sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac
