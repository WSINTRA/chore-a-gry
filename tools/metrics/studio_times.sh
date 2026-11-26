#!/bin/bash
# Build and test times, wasm size and code metrics, from a clean slot on the build machine:
#   CAG_SLOT=maint harness/remote.sh sh 'bash tools/metrics/studio_times.sh'
# (clean the slot afterwards: harness/remote.sh sh 'cd .. && rm -rf maint' with CAG_SLOT=maint)
# Times depend on the machine's load: the load average is printed first.
set -u
t() { local s=$(date +%s); "$@"; local c=$?; echo "TIME $(( $(date +%s) - s ))s (exit $c): $*"; }
uptime | sed 's/.*load/load/'
rm -rf target webgpu/target
echo "== core tests: clean build (release, test profile)"
t cargo test -p chore_core --release --no-run -q 2>&1 | tail -3
echo "== core tests: run"
t sh -c "cargo test -p chore_core --release -q 2>&1 | grep -E 'test result|FAILED|panicked' | tail -8"
echo "== core tests: incremental (one line added to sim.rs)"
echo '// metrics' >> core/src/sim.rs
t cargo test -p chore_core --release --no-run -q 2>&1 | tail -3
sed -i '' -e '$ d' core/src/sim.rs
echo "== client: clean wasm build (hw.mjs build --no-test)"
t sh -c "cd harness && node hw.mjs build --no-test 2>&1 | tail -4"
ls -l executor-wasm/pkg-webgpu/*.wasm 2>/dev/null
echo "== client: incremental wasm build (one line added to sim.rs)"
echo '// metrics' >> core/src/sim.rs
t sh -c "cd harness && node hw.mjs build --no-test 2>&1 | tail -2"
sed -i '' -e '$ d' core/src/sim.rs
echo "== client, iterate profile: first build (hw.mjs build --no-test --iterate)"
t sh -c "cd harness && node hw.mjs build --no-test --iterate 2>&1 | tail -2"
ls -l executor-wasm/pkg-webgpu/*.wasm 2>/dev/null
echo "== client, iterate profile: incremental (one line added to sim.rs)"
echo '// metrics' >> core/src/sim.rs
t sh -c "cd harness && node hw.mjs build --no-test --iterate 2>&1 | tail -2"
sed -i '' -e '$ d' core/src/sim.rs
echo "== shipped assets"
du -sh game/assets game/assets-webgpu 2>/dev/null
echo "== code metrics (tokei, rust-code-analysis-cli if installed)"
command -v tokei >/dev/null && tokei core/src webgpu/src harness executor-wasm -t Rust,JavaScript,WGSL 2>/dev/null | tail -12
if command -v rust-code-analysis-cli >/dev/null; then
  rust-code-analysis-cli -m -O json -p core/src > /tmp/rca-maint.json 2>/dev/null && echo "rca json $(wc -c < /tmp/rca-maint.json) bytes"
fi
