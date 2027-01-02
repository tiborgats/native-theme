#!/usr/bin/env bash
# The trial that changes the accent and the scroll bars of this macOS user and
# puts them back while the watcher's observers listen: the test target
# `macos_settings` of native-theme, which does nothing in any other run. It
# prints which notification came on which center at each step, and the accent and
# the scroll bars' style of a theme read after it. Which of AppKit's
# came is for the reader of its lines; it fails where a setting was not written or
# put back, or where the program's run loop handed on nothing at all.
#
#   bash scripts/check_macos_settings.sh --features macos,watch,system-icons,toml
#
# The arguments are cargo's for native-theme. The run's last line is checked, so a
# run that leaves the trial out fails.
set -euo pipefail

log=$(mktemp)
trap 'rm -f "$log"' EXIT

cargo test -p native-theme "$@" --features __watch-trial --test macos_settings -- --ignored | tee "$log"
grep -Fx 'the settings are as they were' "$log"
