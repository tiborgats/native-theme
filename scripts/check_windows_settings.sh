#!/usr/bin/env bash
# The tests that change a setting of this Windows user and put it back, one at a
# time (native-theme/tests/windows_settings.rs), which are ignored in every other
# run, and before them the probe that prints what one `UnwatchedSettings::read`
# costs, which an application pays at each activation of a window.
#
#   bash scripts/check_windows_settings.sh --features windows,watch,system-icons,toml
#
# The arguments are cargo's for native-theme; its features must hold `windows`
# and `watch`. Each run's count of passed tests is checked, so a run that finds
# none of them fails.
set -euo pipefail

log=$(mktemp)
trap 'rm -f "$log"' EXIT

cargo test -p native-theme "$@" --test timings -- --ignored --nocapture --exact unwatched_settings | tee "$log"
grep -F 'test result: ok. 1 passed;' "$log"
cargo test -p native-theme "$@" --test windows_settings -- --ignored --test-threads=1 | tee "$log"
grep -F 'test result: ok. 4 passed;' "$log"
