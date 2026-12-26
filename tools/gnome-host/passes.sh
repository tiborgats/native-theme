#!/bin/bash
# The GNOME session passes P1 to P7 (the 0.8.4 GNOME measurement's probe-passes.md), P8 (0.8.3's
# notebook and status bar questions) and R1 and R2 (the 0.8.4 look-through's runner runs: frames at 60 Hz,
# timings on an idle machine), inside the GNOME
# container's session image (tools/linux-containers/gnome, target `session`), from the repository's root:
# each pass runs twice, each run in a fresh GNOME Shell session of its own (a new home folder, session bus
# and headless shell, tools/gnome-host/session.sh), and the two runs are compared file by file
# (probe/compare.py). Black box: the probes read GTK's and libadwaita's public API, their render nodes, the
# compositor's screenshots and the portal's answers; no GTK or libadwaita source or stylesheet.
# Writes into $2: run.txt (each step's exit status, the versions), the shell's and mutter's --help-all,
# run1/ and run2/ (session.sh's output), compare.txt.
set -u
pass=$1
out=$2
here=tools/gnome-host
mkdir -p "$out"
log="$out/run.txt"
note() { echo "$*" | tee -a "$log"; }

note "pass $pass, start $(date -u '+%F %T UTC')"
note "cpu: $(grep -m1 '^model name' /proc/cpuinfo | cut -d: -f2-), $(nproc) threads"
note "snapshot: $(cat /usr/share/native-theme/snapshot.txt)"
grep -E '^(gnome-shell|mutter|gtk4|libadwaita|gsettings-desktop-schemas|xdg-desktop-portal|xdg-desktop-portal-gnome|ibus|ibus-hangul|python-gobject|gjs|mesa|adwaita-fonts|adwaita-cursors|adwaita-icon-theme) ' \
  /usr/share/native-theme/packages.txt | tee -a "$log"
gnome-shell --help-all >"$out/gnome-shell-help.txt" 2>&1
mutter --help-all >"$out/mutter-help.txt" 2>&1
gnome-shell --version 2>&1 | tee -a "$log"

if [ ! -s /etc/machine-id ]; then
  dbus-uuidgen --ensure=/etc/machine-id
  note "machine-id: made ($?)"
fi
mkdir -p /run/dbus
dbus-daemon --config-file="$here/system-bus.conf" --fork --nopidfile >"$out/system-bus.txt" 2>&1
note "system bus: exit $?"
for t in logind upower polkitd; do
  python3 -m dbusmock --system --template $t >"$out/dbusmock-$t.txt" 2>&1 &
done
sleep 3
python3 -I "$here/probe/mocks.py" >"$out/mocks.txt" 2>&1
note "system bus stand-ins: exit $?, $(tr '\n' ' ' <"$out/mocks.txt")"

failed=0
for run in 1 2; do
  dir="$out/run$run"
  mkdir -p "$dir"
  home=$(mktemp -d /tmp/nt-home.XXXXXX)
  rt=$(mktemp -d /tmp/nt-runtime.XXXXXX)
  chmod 700 "$rt"
  mkdir -p "$home/.local/share/gnome-shell/extensions"
  cp -r "$here/shell-extension/nt-probe@native-theme" "$home/.local/share/gnome-shell/extensions/"
  note "run $run: start $(date -u '+%T UTC')"
  env -u DISPLAY -u GSETTINGS_BACKEND \
    HOME="$home" XDG_CONFIG_HOME="$home/.config" XDG_DATA_HOME="$home/.local/share" XDG_CACHE_HOME="$home/.cache" \
    XDG_RUNTIME_DIR="$rt" XDG_CURRENT_DESKTOP=GNOME XDG_SESSION_DESKTOP=gnome XDG_SESSION_TYPE=wayland XDG_SESSION_ID=c1 \
    WAYLAND_DISPLAY=nt-wayland GDK_BACKEND=wayland GSK_RENDERER=gl NO_AT_BRIDGE=1 LANG=C.UTF-8 \
    timeout 5400 dbus-run-session -- bash "$here/session.sh" "$pass" "$dir"
  status=$?
  note "run $run: exit $status, end $(date -u '+%T UTC')"
  [ $status -eq 0 ] || failed=1
done

python3 -I "$here/probe/compare.py" "$out/run1" "$out/run2" >"$out/compare.txt" 2>&1
note "compare: exit $?; $(grep '^total:' "$out/compare.txt")"
note "pass $pass, end $(date -u '+%F %T UTC')"
exit $failed
