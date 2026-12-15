#!/bin/sh
# Usage: ./run.sh <light|dark> <script.py> [args...]   (from any folder)
# Runs the script on Qt's offscreen platform with Plasma's platform theme, scale 1, and a
# private configuration: a kdeglobals made by make_kdeglobals.sh in a temporary folder that is
# removed afterwards, no system configuration (XDG_CONFIG_DIRS names an empty folder), a private
# empty HOME. The script gets the scheme's name as its last argument.
set -eu
D=$(cd "$(dirname "$0")" && pwd)
S=$1
shift
case "$S" in
  light) C=BreezeLight; I=breeze ;;
  dark) C=BreezeDark; I=breeze-dark ;;
  *) echo "run.sh: the scheme is light or dark, not '$S'" >&2; exit 2 ;;
esac
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT INT TERM
mkdir -p "$T/cfg" "$T/empty" "$T/home"
"$D/make_kdeglobals.sh" "$C" "$I" > "$T/cfg/kdeglobals"
export XDG_CONFIG_HOME="$T/cfg" XDG_CONFIG_DIRS="$T/empty" HOME="$T/home"
export XDG_CACHE_HOME="$T/home/.cache" XDG_DATA_HOME="$T/home/.local/share"
export QT_QPA_PLATFORM=offscreen QT_QPA_PLATFORMTHEME=kde QT_SCALE_FACTOR=1
unset QT_STYLE_OVERRIDE QT_SCREEN_SCALE_FACTORS QT_AUTO_SCREEN_SCALE_FACTOR QT_ENABLE_HIGHDPI_SCALING \
  QT_QUICK_CONTROLS_STYLE QT_QUICK_BACKEND QSG_RHI_BACKEND
cd "$D"
nice -n 19 ionice -c 3 python3 "$@" "$S"
