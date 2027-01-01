#!/usr/bin/env bash
# Fails where `cargo test <args>` has no test to run: cargo leaves out, unasked,
# a target whose required features are off, and a run of no test passes.
#
#   scripts/check_tests_listed.sh -p native-theme-iced --features iced_aw --example showcase-iced
#
# Prints the number of tests `cargo test <args> -- --list` names; where cargo
# fails or names none, its output, and exits 1.
set -euo pipefail

status=0
output=$(cargo test "$@" -- --list 2>&1) || status=$?
listed=$(grep -c ': test$' <<<"$output" || true)
printf '%s tests listed\n' "$listed"
if [ "$status" -ne 0 ] || [ "$listed" -eq 0 ]; then
    printf '%s\n' "$output" >&2
    exit 1
fi
