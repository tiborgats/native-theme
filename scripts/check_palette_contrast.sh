#!/usr/bin/env bash
# The contrast of the bundled palettes over the presets: the test palette_themes
# writes the theme of each bundled palette over each preset to a folder of this
# run's own, and check_contrast.py judges the texts of them all. CI runs it on
# every commit; no other check does.
#
#   bash scripts/check_palette_contrast.sh
#
# As `check_contrast.py --form`, it lets the open questions of docs/contrast.toml
# stand.
set -euo pipefail

themes=$(mktemp -d)
trap 'rm -rf "$themes"' EXIT

NATIVE_THEME_PALETTE_THEMES="$themes" cargo test -p native-theme --features serde --test palette_themes
python3 -I scripts/check_contrast.py --palettes "$themes" --form
