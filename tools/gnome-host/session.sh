#!/bin/bash
# One run of one pass (tools/gnome-host/passes.sh), inside its own dbus-run-session: GNOME's settings through
# dconf, the headless GNOME Shell on a 1680 x 1050 virtual monitor with the probe extension
# (shell-extension/), the desktop portal as the session activates it, then the pass's probes
# (tools/gnome-host/probe/). Writes into $2: session.txt (each step and its exit status), shell.log, and
# one folder or log per probe.
set -u
pass=$1
dir=$2
here=tools/gnome-host
P=$here/probe
log="$dir/session.txt"
note() { echo "$*" | tee -a "$log"; }
gs() {
  gsettings set "$@" >>"$log" 2>&1 || note "gsettings set $*: failed"
}
py() {  # py NAME TIMEOUT SCRIPT ARGS...: one probe, its output in $dir/NAME.log
  local name=$1 t=$2
  shift 2
  timeout "$t" python3 -I "$P/$1" "${@:2}" >"$dir/$name.log" 2>&1
  local st=$?
  note "$name: exit $st, $(grep -c 'ERROR' "$dir/$name.log") lines with ERROR"
  return $st
}
dumpkeys() {  # the schema's keys and values as the session holds them
  gsettings list-recursively "$1" >"$dir/gsettings-$1.txt" 2>&1
}

note "session $pass in $dir, $(date -u '+%T UTC')"
gs org.gnome.shell welcome-dialog-last-shown-version '999'
gs org.gnome.shell disable-extension-version-validation true
gs org.gnome.shell disable-user-extensions false
gs org.gnome.shell enabled-extensions "['nt-probe@native-theme']"
gs org.gnome.desktop.background picture-uri ''
gs org.gnome.desktop.background picture-uri-dark ''
gs org.gnome.desktop.background picture-options 'none'
gs org.gnome.desktop.background color-shading-type 'solid'
gs org.gnome.desktop.background primary-color '#ffffff'
gs org.gnome.desktop.screensaver lock-enabled false
gs org.gnome.desktop.session idle-delay 0
gs org.gnome.desktop.notifications show-banners false
# the overview kept out of the reads (run 51627957800: it covered the windows after the pointer moved)
gs org.gnome.desktop.interface enable-hot-corners false
case "$pass" in
  P7) gs org.gnome.desktop.input-sources sources "[('ibus', 'hangul')]" ;;
esac
for s in org.gnome.desktop.interface org.gnome.desktop.a11y.interface org.gnome.mutter org.gnome.desktop.wm.preferences; do
  dumpkeys $s
done

if [ "$pass" = P7 ]; then
  ibus-daemon --daemonize --replace --panel=disable >>"$log" 2>&1
  note "ibus-daemon: exit $?"
  sleep 2
fi

# --force-animations: without it the portal told the applications enable-animations false while the
# gsetting was true (run 51627957800, Mesa's software renderer)
help=$(gnome-shell --help-all 2>&1)
args=()
for o in --headless --no-x11 --unsafe-mode --force-animations; do
  if grep -q -- "$o" <<<"$help"; then args+=("$o"); fi
done
if grep -q -- '--virtual-monitor' <<<"$help"; then args+=(--virtual-monitor 1680x1050); fi
if grep -q -- '--wayland-display' <<<"$help"; then args+=(--wayland-display=nt-wayland); fi
note "gnome-shell ${args[*]}"
gnome-shell "${args[@]}" >"$dir/shell.log" 2>&1 &
shell=$!
socket=
for _ in $(seq 1 300); do
  for s in nt-wayland wayland-0 wayland-1; do
    if [ -S "$XDG_RUNTIME_DIR/$s" ]; then socket=$s; break; fi
  done
  [ -n "$socket" ] && break
  kill -0 "$shell" 2>/dev/null || break
  sleep 0.2
done
if [ -z "$socket" ]; then
  note "gnome-shell: no Wayland socket; alive: $(kill -0 "$shell" 2>/dev/null && echo yes || echo no)"
  tail -50 "$dir/shell.log"
  kill "$shell" 2>/dev/null
  exit 1
fi
export WAYLAND_DISPLAY=$socket
dbus-update-activation-environment WAYLAND_DISPLAY XDG_CURRENT_DESKTOP XDG_SESSION_TYPE GDK_BACKEND >>"$log" 2>&1
note "gnome-shell: up on $socket"
py waitshell 90 waitshell.py 60 "$dir/screen-start.png"
ws=$?
gnome-extensions info nt-probe@native-theme >"$dir/extension-info.txt" 2>&1
gdbus introspect --session --dest org.gnome.Shell --object-path /org/nativetheme/Probe >>"$dir/extension-info.txt" 2>&1
if [ $ws -ne 0 ]; then
  note "the probe extension did not answer"
  cat "$dir/waitshell.log" "$dir/extension-info.txt"
  tail -80 "$dir/shell.log"
  kill "$shell" 2>/dev/null
  exit 1
fi
py display-start 30 display.py show

failed=0
run() { "$@" || failed=1; }
hc() { gs org.gnome.desktop.a11y.interface high-contrast "$1"; sleep 1; }

case "$pass" in
  P1)
    for scale in 1 2; do
      run py "display-$scale" 30 display.py scale $scale "$dir/display-$scale.json"
      for scheme in L D LH DH; do
        case $scheme in L|D) hc false ;; *) hc true ;; esac
        case $scheme in L|LH) s=light ;; *) s=dark ;; esac
        run env PROBE_SESSION_SETTINGS=1 timeout 900 python3 -I "$P/frame.py" "$dir/s$scale/$scheme" $s \
          >"$dir/frame-s$scale-$scheme.log" 2>&1
        note "frame s$scale $scheme: exit $?, $(grep -c '^dumped' "$dir/frame-s$scale-$scheme.log") dumps, $(grep -c 'ERROR' "$dir/frame-s$scale-$scheme.log") lines with ERROR"
      done
      hc false
    done
    ;;
  P2)
    for scale in 1 2; do
      run py "display-$scale" 30 display.py scale $scale "$dir/display-$scale.json"
      for scheme in L D LH; do
        case $scheme in L|D) hc false ;; *) hc true ;; esac
        case $scheme in L|LH) s=light ;; *) s=dark ;; esac
        run env PROBE_SESSION_SETTINGS=1 timeout 300 python3 -I "$P/tooltip.py" "$dir/s$scale/$scheme" $s \
          >"$dir/tooltip-s$scale-$scheme.log" 2>&1
        note "tooltip s$scale $scheme: exit $?, $(grep -c '^dumped' "$dir/tooltip-s$scale-$scheme.log") dumps"
      done
      hc false
    done
    ;;
  P3)
    for scale in 1 1.25 1.5 1.75; do
      py "display-$scale" 30 display.py scale $scale "$dir/display-$scale.json"
      note "display $scale: $?"
      run env PROBE_SESSION_SETTINGS=1 PROBE_RENDER_SCALE=surface SHEET_SHOT=1 timeout 1500 \
        python3 -I "$P/sheet.py" "$dir/s$scale" light 1 >"$dir/sheet-s$scale.log" 2>&1
      note "sheet s$scale: exit $?, $(grep -c '^dumped' "$dir/sheet-s$scale.log") dumps, $(grep -c 'CASE ERROR' "$dir/sheet-s$scale.log") case errors"
    done
    ;;
  P4)
    mkdir -p "$dir/forced" "$dir/session"
    run env FONTOPTS_SHOT=1 timeout 300 python3 -I "$P/fontopts.py" "$dir/forced/fontopts.txt" >"$dir/fontopts-forced.log" 2>&1
    note "fontopts forced: exit $?"
    run env PROBE_SESSION_SETTINGS=1 FONTOPTS_SHOT=1 timeout 300 python3 -I "$P/fontopts.py" "$dir/session/fontopts.txt" \
      >"$dir/fontopts-session.log" 2>&1
    note "fontopts session: exit $?"
    for m in forced session; do
      e=; [ $m = session ] && e=PROBE_SESSION_SETTINGS=1
      run env $e SHEET_SHOT=1 timeout 600 python3 -I "$P/sheet.py" "$dir/$m/sheet" light 1 \
        button_text entry label_link rich_label header_window prefs_group >"$dir/sheet-$m.log" 2>&1
      note "sheet $m: exit $?, $(grep -c '^dumped' "$dir/sheet-$m.log") dumps"
    done
    run py settings 60 settings.py "$dir/settings.txt"
    ;;
  P5)
    py portal-default 30 portal.py "$dir/portal-default.txt"
    run py settings-default 60 settings.py "$dir/settings-default.txt"
    gsettings range org.gnome.desktop.interface accent-color >"$dir/accent-range.txt" 2>&1
    for a in $(gsettings range org.gnome.desktop.interface accent-color | tail -n +2); do
      a=${a//\'/}
      gs org.gnome.desktop.interface accent-color "$a"
      sleep 1
      py "portal-accent-$a" 30 portal.py "$dir/portal-accent-$a.txt"
      run py "settings-accent-$a" 60 settings.py "$dir/settings-accent-$a.txt"
      run env PROBE_SESSION_SETTINGS=1 SHEET_SHOT=1 timeout 300 python3 -I "$P/sheet.py" "$dir/accent-$a" light 1 \
        button_suggested check_on switch_on progress >"$dir/sheet-accent-$a.log" 2>&1
      note "sheet accent $a: exit $?, $(grep -c '^dumped' "$dir/sheet-accent-$a.log") dumps"
    done
    gsettings reset org.gnome.desktop.interface accent-color
    gs org.gnome.desktop.interface color-scheme 'prefer-dark'; sleep 1
    py portal-prefer-dark 30 portal.py "$dir/portal-prefer-dark.txt"
    run py settings-prefer-dark 60 settings.py "$dir/settings-prefer-dark.txt"
    gs org.gnome.desktop.interface color-scheme 'default'
    hc true
    py portal-hc 30 portal.py "$dir/portal-hc.txt"
    run py settings-hc 60 settings.py "$dir/settings-hc.txt"
    hc false
    gs org.gnome.desktop.interface enable-animations false; sleep 1
    py portal-animations-off 30 portal.py "$dir/portal-animations-off.txt"
    run py settings-animations-off 60 settings.py "$dir/settings-animations-off.txt"
    gs org.gnome.desktop.interface enable-animations true
    for s in org.gnome.desktop.interface org.gnome.desktop.a11y.interface org.gnome.desktop.a11y; do
      for k in $(gsettings list-keys $s 2>/dev/null | grep -i -E 'motion'); do
        r=$(gsettings range $s "$k" 2>&1)
        note "motion key: $s $k range: $(echo $r)"
        v=
        case "$r" in
          *reduce*) v=reduce ;;
          type\ b*) v=true ;;
        esac
        if [ -n "$v" ]; then
          gs $s "$k" "$v"; sleep 1
          py "portal-$k" 30 portal.py "$dir/portal-$s-$k.txt"
          run py "settings-$k" 60 settings.py "$dir/settings-$s-$k.txt"
          gsettings reset $s "$k"
        fi
      done
    done
    gs org.gnome.desktop.interface cursor-size 48; sleep 1
    run py settings-cursor48 60 settings.py "$dir/settings-cursor48.txt"
    gsettings reset org.gnome.desktop.interface cursor-size
    # libadwaita given an accent no GNOME setting names: the portal stand-in on a private bus of its own
    cat >"$dir/custom.sh" <<EOF
python3 -I $P/fakeportal.py $dir/fakeportal.log 0.2 0.4 0.9 &
fp=\$!
sleep 1.5
timeout 120 python3 -I $P/accents.py $dir/accents.txt >$dir/accents.log 2>&1
echo "accents: exit \$?"
kill \$fp
EOF
    dbus-run-session -- bash "$dir/custom.sh" >>"$log" 2>&1
    note "custom accents: exit $?"
    ;;
  P6)
    run env PROBE_SESSION_SETTINGS=1 PROBE_INJECT=shell timeout 900 python3 -I "$P/interact.py" "$dir/inter" light \
      motion caret >"$dir/interact.log" 2>&1
    note "interact: exit $?, $(grep -c 'TEST ERROR' "$dir/interact.log") test errors"
    python3 -I "$P/analyse_interact.py" "$dir/interact.log" >"$dir/analysis.txt" 2>&1
    note "analysis: exit $?"
    ;;
  P7)
    ibus list-engine >"$dir/ibus-engines.txt" 2>&1
    note "ibus engine now: $(ibus engine 2>&1)"
    gsettings list-recursively org.freedesktop.ibus.engine.hangul >"$dir/gsettings-hangul.txt" 2>&1
    for scheme in light dark; do
      run env PROBE_SESSION_SETTINGS=1 timeout 300 python3 -I "$P/preedit.py" "$dir/$scheme" $scheme ibus \
        >"$dir/preedit-ibus-$scheme.log" 2>&1
      note "preedit ibus $scheme: exit $?, engine $(ibus engine 2>&1)"
      run env PROBE_SESSION_SETTINGS=1 GTK_IM_MODULE=gtk-im-context-simple timeout 300 python3 -I "$P/preedit.py" \
        "$dir/$scheme" $scheme simple >"$dir/preedit-simple-$scheme.log" 2>&1
      note "preedit simple $scheme: exit $?"
    done
    ;;
  P8)
    # 0.8.3's notebook and status bar questions: GN-46's notebook (the hovered tab's line), the scrollable
    # notebook's arrows, GN-52's status bar with a second label and with a toggle, light and dark, left to
    # right and right to left; the notebook with tab-expand on every tab and without (the tabs node's
    # padding against the tabs' margins); the notebooks at text scale 2 (the session's text-scaling-factor)
    cases="notebook notebook_scroll notebook_fill notebook_natural statusbar statusbar_label2 statusbar_toggle"
    for scheme in light dark; do
      for d in ltr rtl; do
        r=0; [ $d = rtl ] && r=1
        run env PROBE_SESSION_SETTINGS=1 SHEET_SHOT=1 SHEET_RTL=$r timeout 900 python3 -I "$P/sheet.py" \
          "$dir/${scheme}_$d" $scheme 1 $cases >"$dir/sheet-${scheme}_$d.log" 2>&1
        note "sheet $scheme $d: exit $?, $(grep -c '^dumped' "$dir/sheet-${scheme}_$d.log") dumps, $(grep -c 'CASE ERROR' "$dir/sheet-${scheme}_$d.log") case errors"
      done
    done
    gs org.gnome.desktop.interface text-scaling-factor 2.0; sleep 1
    for scheme in light dark; do
      run env PROBE_SESSION_SETTINGS=1 SHEET_SHOT=1 timeout 600 python3 -I "$P/sheet.py" "$dir/${scheme}_t2" $scheme 2 \
        notebook notebook_scroll >"$dir/sheet-${scheme}_t2.log" 2>&1
      note "sheet $scheme t2: exit $?, $(grep -c '^dumped' "$dir/sheet-${scheme}_t2.log") dumps, $(grep -c 'CASE ERROR' "$dir/sheet-${scheme}_t2.log") case errors"
    done
    gsettings reset org.gnome.desktop.interface text-scaling-factor
    ;;
  R1)
    # the 0.8.4 look-through's run R1, frames at 60 Hz: panel transitions, dialog entrance and exit, the submenu's
    # hover, the tooltip's direct move, context-menu dismissal, libadwaita's close button pressed, a scheme switch
    run env PROBE_SESSION_SETTINGS=1 timeout 1500 python3 -I "$P/r1.py" "$dir/r1" light \
      menu popover tooltip dialog submenu glide context close scheme >"$dir/r1.log" 2>&1
    note "r1: exit $?, $(grep -c 'TEST ERROR' "$dir/r1.log") test errors, $(grep -c '^frames ' "$dir/r1.log") recordings"
    ;;
  R2)
    # the 0.8.4 look-through's run R2, timings on an idle machine: the spin button's repeat, the focus ring's
    # time-out, the mnemonic delay, the spinner and pulse, overscroll, the overlay bar; the motion test, the spinner
    # and the pulse with enable-animations false; the portal's settings and GTK's font-rendering per font key; a
    # switch with show-status-shapes false and true
    run env PROBE_SESSION_SETTINGS=1 timeout 1500 python3 -I "$P/r2.py" "$dir/r2" light \
      spin focus mnemonic spinner pulse overscroll overlay switch >"$dir/r2.log" 2>&1
    note "r2: exit $?, $(grep -c 'TEST ERROR' "$dir/r2.log") test errors, $(grep -c '^frames ' "$dir/r2.log") recordings"
    py portal-default 30 portal.py "$dir/portal-default.txt"
    run py settings-default 60 settings.py "$dir/settings-default.txt"
    gs org.gnome.desktop.interface enable-animations false; sleep 1
    py portal-animations-off 30 portal.py "$dir/portal-animations-off.txt"
    run env PROBE_SESSION_SETTINGS=1 PROBE_INJECT=shell PROBE_ANIM=session timeout 900 python3 -I "$P/interact.py" \
      "$dir/inter-off" light motion >"$dir/interact-off.log" 2>&1
    note "interact animations off: exit $?, $(grep -c 'TEST ERROR' "$dir/interact-off.log") test errors"
    run env PROBE_SESSION_SETTINGS=1 timeout 600 python3 -I "$P/r2.py" "$dir/r2-off" light spinner pulse \
      >"$dir/r2-off.log" 2>&1
    note "r2 animations off: exit $?, $(grep -c 'TEST ERROR' "$dir/r2-off.log") test errors"
    gsettings reset org.gnome.desktop.interface enable-animations
    for kv in font-rendering=manual font-antialiasing=rgba font-antialiasing=none font-hinting=full font-hinting=none; do
      k=${kv%%=*}; v=${kv#*=}
      gs org.gnome.desktop.interface "$k" "$v"; sleep 1
      py "portal-$k-$v" 30 portal.py "$dir/portal-$k-$v.txt"
      run py "settings-$k-$v" 60 settings.py "$dir/settings-$k-$v.txt"
      gsettings reset org.gnome.desktop.interface "$k"
    done
    gs org.gnome.desktop.a11y.interface show-status-shapes true; sleep 1
    py portal-status-shapes 30 portal.py "$dir/portal-status-shapes.txt"
    run env PROBE_SESSION_SETTINGS=1 timeout 300 python3 -I "$P/r2.py" "$dir/r2-shapes" light switch \
      >"$dir/r2-shapes.log" 2>&1
    note "r2 show-status-shapes: exit $?, $(grep -c 'TEST ERROR' "$dir/r2-shapes.log") test errors"
    gsettings reset org.gnome.desktop.a11y.interface show-status-shapes
    ;;
  *)
    note "unknown pass $pass"
    failed=1
    ;;
esac

py display-end 30 display.py show
note "shell alive at the end: $(kill -0 "$shell" 2>/dev/null && echo yes || echo no)"
kill "$shell" 2>/dev/null
wait "$shell" 2>/dev/null
[ "$pass" = P7 ] && ibus exit >>"$log" 2>&1
note "session $pass end $(date -u '+%T UTC'), failed=$failed"
exit $failed
