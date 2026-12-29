#!/usr/bin/env bash
#
# mayhem/test.sh — RUN this repo's OWN functional test suite (already built by mayhem/build.sh).
# exit 0 = pass. EDIT per repo. PATCH-grade oracle: after an agent patches the source, the grader
# rebuilds (build.sh) then runs this. DELETE this file if the repo has no meaningful tests.
#
# IMPORTANT:
#  * Must assert BEHAVIOR/OUTPUT, not just exit status. The oracle has to check asserted values /
#    golden-output diffs / known-answer results — so a PATCH that "fixes" a bug by making the program
#    exit(0) (or any no-op) FAILS here. Running inputs and checking only "exit 0 / didn't crash" is
#    NOT a functional test (it's trivially reward-hackable) — use the project's real assertion suite.
#  * Do NOT build here — mayhem/build.sh already compiled the test suite (with the project's normal
#    flags). This script only RUNS the pre-built tests and reports counts. If the test runner is
#    missing, that's a build.sh bug — fail loudly rather than silently rebuilding.
#  * REQUIRED OUTPUT — a CTRF (https://ctrf.io) summary so Mayhem/the PATCH grader reads the counts:
#      - writes a CTRF JSON report to ${CTRF_REPORT:-$SRC/ctrf-report.json}, and
#      - prints a one-line `CTRF {...}` marker to stdout (same JSON, compact).
#    Only `results.summary` (with tests/passed/failed/pending/skipped/other) is required.
#    Use the emit_ctrf helper below; it computes tests = passed+failed+skipped and sets the exit
#    code (0 iff failed==0). Map your framework's output to passed/failed/skipped.
set -uo pipefail
[ -n "${SOURCE_DATE_EPOCH:-}" ] || unset SOURCE_DATE_EPOCH
: "${MAYHEM_JOBS:=$(nproc)}"   # build parallelism; env-overridable, falls back to nproc (use -j"$MAYHEM_JOBS")
cd "$SRC"

# emit_ctrf <tool> <passed> <failed> [skipped] [pending] [other]
# Writes a CTRF report (file + stdout `CTRF {...}` marker) and returns non-zero iff failed>0.
emit_ctrf() {
  local tool="$1" passed="$2" failed="$3" skipped="${4:-0}" pending="${5:-0}" other="${6:-0}"
  local tests=$(( passed + failed + skipped + pending + other ))
  cat > "${CTRF_REPORT:-$SRC/ctrf-report.json}" <<JSON
{
  "results": {
    "tool": { "name": "$tool" },
    "summary": {
      "tests": $tests,
      "passed": $passed,
      "failed": $failed,
      "pending": $pending,
      "skipped": $skipped,
      "other": $other
    }
  }
}
JSON
  printf 'CTRF {"results":{"tool":{"name":"%s"},"summary":{"tests":%d,"passed":%d,"failed":%d,"pending":%d,"skipped":%d,"other":%d}}}\n' \
    "$tool" "$tests" "$passed" "$failed" "$pending" "$skipped" "$other"
  [ "$failed" -eq 0 ]
}

# RUN the lib unit tests AND doctests (as upstream CI's `cross test` does; rayon is not in upstream CI's
# feature set, so it is left out too). build.sh compiled (normal flags, separate target dir) and map the
# libtest summary to CTRF. CARGO_NET_OFFLINE: everything resolves from $CARGO_HOME.
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$SRC/mayhem/fuzz/target-test"
unset RUSTFLAGS
out=$(cargo test --features serde,arbitrary 2>&1)
rc=$?
echo "$out"
passed=$(echo "$out" | sed -n 's/^test result: [a-z]*\. \([0-9]*\) passed.*/\1/p' | awk '{s+=$1} END{print s+0}')
failed=$(echo "$out" | sed -n 's/^test result:.* \([0-9]*\) failed.*/\1/p' | awk '{s+=$1} END{print s+0}')
skipped=$(echo "$out" | sed -n 's/^test result:.* \([0-9]*\) ignored.*/\1/p' | awk '{s+=$1} END{print s+0}')
# Behavior guard: the suite must really have run its assertions (a neutered cargo/test binary
# prints nothing); and cargo itself must have succeeded.
lib=$(echo "$out" | sed -n 's/^test result: [a-z]*\. \([0-9]*\) passed.*/\1/p' | sed -n 1p)
doc=$(echo "$out" | sed -n 's/^test result: [a-z]*\. \([0-9]*\) passed.*/\1/p' | sed -n 2p)
echo "lib tests passed: ${lib:-0}; doc tests passed: ${doc:-0}"
if [ "${lib:-0}" -lt 30 ] || [ "${doc:-0}" -lt 40 ] || [ "$passed" -lt 70 ] || [ "$rc" -ne 0 ]; then
  [ "$failed" -gt 0 ] || failed=1
fi
emit_ctrf "cargo-test" "$passed" "$failed" "$skipped"
