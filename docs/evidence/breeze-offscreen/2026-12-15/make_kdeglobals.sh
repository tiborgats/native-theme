#!/bin/sh
# Usage: ./make_kdeglobals.sh <BreezeLight|BreezeDark> <breeze|breeze-dark>
# Prints a kdeglobals: the installed Breeze colour scheme, then the fonts and widget style of
# the 2026-11-13 recipe (../2026-11-13/README.md), then the icon theme that Plasma's own global
# theme names for that scheme (/usr/share/plasma/look-and-feel/org.kde.breeze.desktop and
# org.kde.breezedark.desktop, contents/defaults: [kdeglobals][Icons] Theme).
set -eu
cat "/usr/share/color-schemes/$1.colors"
printf '\n[General]\nfont=Noto Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\nmenuFont=Noto Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\ntoolBarFont=Noto Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\nsmallestReadableFont=Noto Sans,8,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\n\n[KDE]\nwidgetStyle=breeze\n\n'
printf '[Icons]\nTheme=%s\n' "$2"
