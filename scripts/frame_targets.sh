#!/usr/bin/env bash
# The frame oracle (alice-lol/tests/motion_frame_oracle.rs) on the targets the native legs of
# the geometry-digest job do not cover: wasm32-wasip1 under wasmtime, and the iOS simulator.
# Each run compares against the same recorded frame hashes, so a target that draws different
# bits goes red; each must report all of the oracle's tests passed (a run that executed fewer,
# or none, fails).
#
# usage: scripts/frame_targets.sh [wasm|ios|all]   (default: all)
# needs: the rust targets wasm32-wasip1 / aarch64-apple-ios-sim, wasmtime on PATH, Xcode's
# simctl with an available iPhone simulator (macOS only). A missing tool is an error, not a skip.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
want=10
mode="${1:-all}"

require_all_passed() { # <label> <test output file>
  if ! grep -q "^test result: ok\. ${want} passed; 0 failed" "$2"; then
    echo "frame-targets: $1 did not pass all ${want} frame oracle tests:" >&2
    tail -20 "$2" >&2
    exit 1
  fi
  # the hashes this target computed, as the test printed them (they passed the golden check)
  local hashes
  # (with --nocapture the line can follow the test's name on the same line)
  hashes="$(grep -oE "heartbeat frame hashes:( [0-9a-f]{64}){4}" "$2" || true)"
  [ -n "$hashes" ] || { echo "frame-targets: $1 printed no frame hashes" >&2; exit 1; }
  echo "frame-targets: $1: ${want} passed, ${hashes}"
}

wasm() {
  command -v wasmtime >/dev/null || { echo "frame-targets: wasmtime is not on PATH" >&2; exit 2; }
  local out
  out="$(mktemp)"
  # the test reads laws/ by its absolute path, so the repository is mapped at the same path
  CARGO_TARGET_WASM32_WASIP1_RUNNER="wasmtime --dir=${root}::${root}" \
    cargo test -p alice-lol --target wasm32-wasip1 --test motion_frame_oracle -- --test-threads=1 --nocapture 2>&1 | tee "$out"
  require_all_passed wasm32-wasip1 "$out"
}

ios() {
  command -v xcrun >/dev/null || { echo "frame-targets: xcrun is not available (macOS only)" >&2; exit 2; }
  local bin udid out
  bin="$(cargo test -p alice-lol --target aarch64-apple-ios-sim --test motion_frame_oracle --no-run \
    --message-format=json 2>/dev/null | python3 -c '
import json, sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m.get("target", {}).get("name") == "motion_frame_oracle" and m.get("executable"):
        print(m["executable"])
')"
  [ -n "$bin" ] || { echo "frame-targets: no iOS simulator test binary was built" >&2; exit 2; }
  udid="$(xcrun simctl list devices available -j | python3 -c '
import json, sys
d = json.load(sys.stdin)["devices"]
print(next((x["udid"] for k, v in d.items() if "iOS" in k for x in v if "iPhone" in x["name"]), ""))
')"
  [ -n "$udid" ] || { echo "frame-targets: no iPhone simulator is available" >&2; exit 2; }
  xcrun simctl boot "$udid" 2>/dev/null || true
  out="$(mktemp)"
  local status=0
  # the binary runs without cargo, so print cargo's line for it: a log reader pairs each test
  # binary's "running N tests" block with the "Running" line before it
  echo "     Running tests/motion_frame_oracle.rs (${bin#"${root}"/})"
  xcrun simctl spawn "$udid" "$bin" --test-threads=1 --nocapture >"$out" 2>&1 || status=$?
  xcrun simctl shutdown "$udid" 2>/dev/null || true
  cat "$out"
  [ "$status" -eq 0 ] || { echo "frame-targets: the iOS simulator run exited $status" >&2; exit 1; }
  require_all_passed aarch64-apple-ios-sim "$out"
}

# The world laws on wasm32-wasip1: the build with the physics types, then both oracle files under
# wasmtime. Each must report its full test count, so a run that executed fewer, or none, fails.
world_wasm() {
  command -v wasmtime >/dev/null || { echo "frame-targets: wasmtime is not on PATH" >&2; exit 2; }
  cargo build -p alice-lol --target wasm32-wasip1 --features physics
  local out spec file features count
  for spec in "world_law_oracle::29" "world_law_physics:--features physics:9"; do
    file="${spec%%:*}"; count="${spec##*:}"; features="${spec#*:}"; features="${features%:*}"
    out="$(mktemp)"
    # shellcheck disable=SC2086 # the features are two words or none
    CARGO_TARGET_WASM32_WASIP1_RUNNER="wasmtime" \
      cargo test -p alice-lol --target wasm32-wasip1 $features --test "$file" -- --test-threads=1 2>&1 | tee "$out"
    grep -q "^test result: ok\. ${count} passed; 0 failed" "$out" \
      || { echo "frame-targets: ${file} did not pass all ${count} tests on wasm32-wasip1" >&2; exit 1; }
    echo "frame-targets: wasm32-wasip1: ${file}: ${count} passed"
  done
}

case "$mode" in
  wasm) wasm; world_wasm ;;
  ios) ios ;;
  all) wasm; world_wasm; ios ;;
  *) echo "usage: $0 [wasm|ios|all]" >&2; exit 2 ;;
esac
