#!/usr/bin/env bash
# The iced part painter on real windows (native-theme-iced's spec I1): runs
# connectors/native-theme-iced/examples/window-scale.rs, which takes
# `iced::window::screenshot`s of a part whose shadow is KDE's popover (K11)
# and checks each against S §4 (its scale the one handed in through
# `window_scale`, every pixel outside the box within one colour step of the
# formula, the inside untouched: the bound the crate's README states for a
# wrapped tree), and exits 1 where one misses.
#
# Runs, each on a display of its own, never on the user's desktop:
#   - Xvfb with WINIT_X11_SCALE_FACTOR 1, 1.25 and 2;
#   - Xvfb at 1 with the application's own scale_factor 1.5;
#   - a hidden kwin_wayland (`--virtual`) at 1.25, rescaled to 2 by
#     kscreen-doctor while the window is open, where the machine has
#     kwin_wayland and kscreen-doctor; skipped with a message where it has
#     not. The hidden kwin gets a socket of its own (`--socket`) and a
#     session bus of its own (dbus-run-session), and the example and
#     kscreen-doctor run with WAYLAND_DISPLAY set to that socket
#     explicitly, libkscreen's backend in their own process, so nothing of
#     the run reaches the user's desktop. The run is refused where the
#     socket cannot be set apart or there is no dbus-run-session, and its
#     session refuses to go on where the socket is not there.
# Prints a line per run and exits non-zero when any run misses or fails.
#
#   scripts/check_window_scale_iced.sh
#
# Requires xvfb-run (Xvfb) and jq, and builds the example with cargo first.

set -u

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root" || exit 1

if ! command -v xvfb-run >/dev/null; then
    echo "check_window_scale_iced: xvfb-run is not installed" >&2
    exit 1
fi

cargo build -p native-theme-iced --example window-scale || exit 1
target=$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory) || exit 1
bin="$target/debug/examples/window-scale"
if [ ! -x "$bin" ]; then
    echo "check_window_scale_iced: $bin was not built" >&2
    exit 1
fi

failed=()

# One run under Xvfb: the window scale, then the example's arguments.
x11() {
    local scale=$1
    shift
    echo "== Xvfb, WINIT_X11_SCALE_FACTOR=$scale: $*"
    if ! env -u WAYLAND_DISPLAY WINIT_X11_SCALE_FACTOR="$scale" \
        timeout 120 xvfb-run -a -s "-screen 0 1280x1024x24" "$bin" "$@"; then
        failed+=("Xvfb at $scale: $*")
    fi
}

x11 1 --expect 1
x11 1.25 --expect 1.25
x11 2 --expect 2
x11 1 --expect 1.5 --app-scale 1.5

socket="native-theme-window-scale-$$"
if ! command -v kwin_wayland >/dev/null; then
    echo "== kwin_wayland is not installed: the Wayland run is skipped"
elif ! command -v kscreen-doctor >/dev/null; then
    echo "== kscreen-doctor is not installed: the Wayland run is skipped"
elif ! command -v dbus-run-session >/dev/null; then
    echo "== no dbus-run-session: the Wayland run is refused, as kscreen-doctor would reach the user's session bus"
    failed+=("kwin_wayland: no session bus of its own")
elif [ "$socket" = "${WAYLAND_DISPLAY:-}" ] || [ -z "${XDG_RUNTIME_DIR:-}" ]; then
    echo "== the hidden kwin's socket cannot be set apart from the user's: the Wayland run is refused"
    failed+=("kwin_wayland: no socket of its own")
else
    work=$(mktemp -d) || exit 1
    session="$work/session.sh"
    status="$work/status"
    # kwin_wayland starts the session and exits after it. The session sets
    # WAYLAND_DISPLAY to the hidden kwin's socket itself and refuses to go
    # on unless that socket is there; then it sets the virtual output's
    # scale (kwin's `--scale` leaves a virtual output at 1), opens the
    # window at 1.25, changes the scale to 2 while it is open, and keeps
    # the example's exit status.
    cat >"$session" <<EOF
#!/bin/sh
unset DISPLAY
WAYLAND_DISPLAY="$socket"
KSCREEN_BACKEND_INPROCESS=1
export WAYLAND_DISPLAY KSCREEN_BACKEND_INPROCESS
if [ ! -S "$XDG_RUNTIME_DIR/$socket" ]; then
    echo "no socket $XDG_RUNTIME_DIR/$socket: refused" >"$work/app.log"
    echo 1 > "$status"
    exit 1
fi
output=\$(kscreen-doctor -o 2>/dev/null | sed 's/\x1b\[[0-9;]*m//g' | awk '/^Output:/ { print \$3; exit }')
kscreen-doctor "output.\$output.scale.1.25" >/dev/null 2>&1
"$bin" --expect 1.25,2 >"$work/app.log" 2>&1 &
app=\$!
sleep 4
kscreen-doctor "output.\$output.scale.2" >/dev/null 2>&1
wait \$app
echo \$? > "$status"
EOF
    chmod +x "$session"
    echo "== kwin_wayland --virtual on its own socket $socket at 1.25, then 2 while the window is open: --expect 1.25,2"
    # The private bus's daemon, which starts any service a client asks
    # for, has the hidden socket as its WAYLAND_DISPLAY too.
    env -u DISPLAY WAYLAND_DISPLAY="$socket" KSCREEN_BACKEND_INPROCESS=1 \
        timeout 180 dbus-run-session -- kwin_wayland --virtual --no-lockscreen \
        --no-global-shortcuts --socket "$socket" --width 1024 --height 768 \
        --exit-with-session "$session" >"$work/kwin.log" 2>&1
    grep '^screenshot' "$work/app.log" 2>/dev/null
    if [ "$(cat "$status" 2>/dev/null)" != 0 ]; then
        echo "kwin_wayland's log:"
        tail -n 20 "$work/kwin.log"
        tail -n 5 "$work/app.log" 2>/dev/null
        failed+=("kwin_wayland at 1.25, then 2")
    fi
    rm -rf "$work"
fi

if [ ${#failed[@]} -gt 0 ]; then
    echo "check_window_scale_iced: ${#failed[@]} run(s) missed:"
    printf '  %s\n' "${failed[@]}"
    exit 1
fi
echo "check_window_scale_iced: every run met S §4"
