#!/bin/sh
# The anonymous stats end to end against a real sentinalysis daemon and hub (telemetry.mjs beside
# this says what it does). On the Studio, after a build:
#   CAG_SLOT=telemetry harness/remote.sh build --no-test
#   CAG_SLOT=telemetry harness/remote.sh sh 'sh harness/integration/telemetry.sh'
set -e
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
export PROTOC="${PROTOC:-$HOME/.cache/sentinel-protoc/bin/protoc}"
cd "$(dirname "$0")/../.."
exec node harness/integration/telemetry.mjs "$@"
