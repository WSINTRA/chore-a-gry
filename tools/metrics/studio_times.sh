#!/bin/bash
# Build and test times, wasm size and code metrics, from a clean slot on the build machine:
#   CAG_SLOT=maint harness/remote.sh sh 'bash tools/metrics/studio_times.sh'
# (clean the slot afterwards: harness/remote.sh sh 'cd .. && rm -rf maint' with CAG_SLOT=maint)
# Times depend on the machine's load: the load average is printed first.
# The one-line changes go into sim.rs (chore_core) and town.rs (chore_map since M19; the script
# finds it in either crate, so it also times a checkout from before the split).
set -u
t() { local s=$(date +%s); "$@"; local c=$?; echo "TIME $(( $(date +%s) - s ))s (exit $c): $*"; }
SIM=core/src/sim.rs
TOWN=$(ls map/src/town.rs core/src/town.rs 2>/dev/null | head -1)
touch_line() { echo '// metrics' >> "$1"; }
untouch_line() { sed -i '' -e '$ d' "$1"; }
uptime | sed 's/.*load/load/'
rm -rf target webgpu/target
echo "== core tests: clean build (release, test profile)"
t cargo test --workspace --release --no-run -q 2>&1 | tail -3
echo "== core tests: run"
t sh -c "cargo test --workspace --release -q 2>&1 | grep -E 'test result|FAILED|panicked' | tail -8"
for f in "$SIM" "$TOWN"; do
  echo "== core tests: incremental (one line added to $f)"
  touch_line "$f"
  t cargo test --workspace --release --no-run -q 2>&1 | tail -3
  untouch_line "$f"
done
echo "== client: clean wasm build (hw.mjs build --no-test)"
t sh -c "cd harness && node hw.mjs build --no-test 2>&1 | tail -4"
ls -l executor-wasm/pkg-webgpu/*.wasm 2>/dev/null
echo "== client: incremental wasm build (one line added to $SIM)"
touch_line "$SIM"
t sh -c "cd harness && node hw.mjs build --no-test 2>&1 | tail -2"
untouch_line "$SIM"
echo "== client, iterate profile: first build (hw.mjs build --no-test --iterate)"
t sh -c "cd harness && node hw.mjs build --no-test --iterate 2>&1 | tail -2"
ls -l executor-wasm/pkg-webgpu/*.wasm 2>/dev/null
for f in "$SIM" "$TOWN"; do
  echo "== client, iterate profile: incremental (one line added to $f)"
  touch_line "$f"
  t sh -c "cd harness && node hw.mjs build --no-test --iterate 2>&1 | tail -2"
  untouch_line "$f"
done
echo "== shipped assets"
du -sh game/assets game/assets-webgpu 2>/dev/null
echo "== code metrics (tokei, rust-code-analysis-cli if installed)"
SRC=$(ls -d core/src map/src 2>/dev/null)
command -v tokei >/dev/null && tokei $SRC webgpu/src harness executor-wasm -t Rust,JavaScript,WGSL 2>/dev/null | tail -12
if command -v rust-code-analysis-cli >/dev/null; then
  for d in $SRC; do rust-code-analysis-cli -m -O json -p $d > /tmp/rca-maint-$(dirname $d).json 2>/dev/null && echo "rca json $d $(wc -c < /tmp/rca-maint-$(dirname $d).json) bytes"; done
fi
