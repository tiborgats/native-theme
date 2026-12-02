#!/bin/sh
# Usage: ./run.sh <script.py> <scheme> [args...]   scheme: light dark custom custom-vdeco custom-wdeco weak weak-custom
# The 2026-11-20 set-up (docs/evidence/breeze-offscreen/2026-11-20/run.sh) plus private
# XDG_CACHE_HOME and XDG_DATA_HOME: private kdeglobals (and breezerc for "weak" and "weak-custom"), no system
# config, a private HOME, platform offscreen, Plasma's platform theme, scale 1.
D=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$D/cache/$2" "$D/data" "$D/empty" "$D/home"
export XDG_CONFIG_HOME="$D/cfg-$2" XDG_CONFIG_DIRS="$D/empty" HOME="$D/home"
export XDG_CACHE_HOME="$D/cache/$2" XDG_DATA_HOME="$D/data"
export QT_QPA_PLATFORM=offscreen QT_QPA_PLATFORMTHEME=kde QT_SCALE_FACTOR=1
unset QT_STYLE_OVERRIDE QT_SCREEN_SCALE_FACTORS QT_AUTO_SCREEN_SCALE_FACTOR QT_ENABLE_HIGHDPI_SCALING
cd "$D" && exec nice -n 19 ionice -c 3 python3 "$@"
