"""R2, the runner pass of timings on an idle machine (the 0.8.4 GNOME look-through's run R2), under the headless
GNOME Shell with real pointer, key and scroll input through the shell (shellio.py; scrolling through a virtual
pointer the probe makes in the shell with the extension's Run). Every recorded case logs, per frame of GTK's frame
clock, what the case reads (rcommon.Rec), with GTK's time of receipt of each key and button (capture controllers).

Cases (usage: r2.py OUTDIR SCHEME CASE [CASE ...], 'all' for every one):
  spin      GtkSpinButton (0 to 1000000, step 1, page 10, from 0): the plus button held 5 s by the pointer, then the
            Up key held 3 s: the value per frame
  focus     a button focused by a click, then Tab, three times 6.5 s apart: focus-visible's changes and, per frame,
            the window's focus-visible and the focused widget's border nodes (its ring)
  mnemonic  Alt held 1.5 s, three times: mnemonics-visible's changes and, per frame, the mnemonic label's nodes
  spinner   an AdwSpinner and a GtkSpinner (spinning), 32 x 32, 3 s each: their nodes per frame, paths kept
  pulse     a GtkProgressBar 240 wide in pulse mode: one pulse() then 3 s; pulse() every 100 ms for 3 s; the nodes
            per frame
  overscroll a GtkListView of 60 rows in a GtkScrolledWindow 220 x 300: kinetic (finger) scrolls toward the end
            and toward the start, a slow pull past the end, three wheel notches at the end: the adjustment's value
            and the scrolled window's nodes per frame
  overlay   the same list's overlay scroll bar: a wheel notch over the list, motion into the list, the pointer at
            the list's trailing edge, the pointer on the bar's slider: the bar's opacity, classes and nodes per frame
  switch    a GtkSwitch off and on: its nodes, paths kept (run once with show-status-shapes false, once true)
"""
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from rcommon import *

OUT, SCHEME = sys.argv[1], sys.argv[2]
CASES = sys.argv[3:]
os.makedirs(OUT, exist_ok=True)
settings, sm = setup(SCHEME, 1.0, extra={'gtk-cursor-blink': False})
log('shell', sh.available())

TITLE = 'nt-r2'
win = Gtk.Window(title=TITLE); win.set_default_size(1100, 700)
fx = Gtk.Fixed(); win.set_child(fx)
W = {}


def put(name, w, x, y):
    fx.put(w, x, y); W[name] = w
    return w


put('calib', Gtk.Button(label='Calibrate'), 40, 600)
put('first', Gtk.Button(label='First'), 40, 40)
put('second', Gtk.Button(label='Second'), 160, 40)
put('mnem', Gtk.Button.new_with_mnemonic('_Mnemonic'), 300, 40)
spin = Gtk.SpinButton.new_with_range(0, 1000000, 1); spin.set_value(0); spin.get_adjustment().set_page_increment(10)
spin.set_size_request(200, -1)
put('spin', spin, 40, 120)
pbar = Gtk.ProgressBar(); pbar.set_size_request(240, -1); put('pbar', pbar, 300, 130)
put('aspin', Adw.Spinner(), 600, 120); W['aspin'].set_size_request(32, 32)
gsp = Gtk.Spinner(); gsp.set_size_request(32, 32); put('gspin', gsp, 680, 120)
sw = Gtk.Switch(); put('switch', sw, 760, 120)
store = Gtk.StringList.new(['Row %02d' % i for i in range(60)])
fac = Gtk.SignalListItemFactory()
fac.connect('setup', lambda f, li: li.set_child(Gtk.Label(xalign=0)))
fac.connect('bind', lambda f, li: li.get_child().set_text(li.get_item().get_string()))
lv = Gtk.ListView(model=Gtk.SingleSelection.new(store), factory=fac)
lsw = Gtk.ScrolledWindow(); lsw.set_child(lv); lsw.set_size_request(220, 300)
put('list', lsw, 40, 220)
spin.connect('value-changed', lambda s: ev('spin_value', s.get_value(), now()))
win.connect('notify::focus-visible', lambda w, p: ev('focus_visible', w.get_focus_visible(), now()))
win.connect('notify::mnemonics-visible', lambda w, p: ev('mnemonics_visible', w.get_mnemonics_visible(), now()))
watch_buttons_keys(win, TITLE)
win.present()


def park():
    sh.pointer(*sh.park_point())


def c_spin():
    up = None
    for c in walk_widgets(spin):
        if c.get_css_name() == 'button' and 'up' in c.get_css_classes():
            up = c
    if up is None:
        ev('spin_no_up_button')
        return
    p = on_stage(up, TITLE)
    ev('spin_up_button', json.dumps(p), json.dumps(bounds(up, win)))
    sh.pointer(*p)
    yield 800
    spin.set_value(0)
    yield 300
    rec = Rec(win, lambda: spin.get_value())
    yield 100
    t0 = now(); sh.button(sh.primary(), True); ev('spin_press', t0)
    yield 5000
    t1 = now(); sh.button(sh.primary(), False); ev('spin_release', t1 - t0)
    yield 600
    rec.stop(); rec.dump('frame', 'spin_hold', t0)
    park()
    spin.set_value(0)
    spin.grab_focus()
    yield 600
    ev('spin_focus', type(win.get_focus()).__name__ if win.get_focus() else None)
    rec = Rec(win, lambda: spin.get_value())
    yield 100
    k = sh.keyval('Up')
    t0 = now(); sh.key(k, True); ev('spin_key_down', t0)
    yield 3000
    sh.key(k, False); ev('spin_key_up', now() - t0)
    yield 600
    rec.stop(); rec.dump('frame', 'spin_key', t0)


def ring(w):
    return [[e['colors'][0], e['outline'], e['widths'][0], e['op']] for e in node_items(widget_node(w), keep_path=False)
            if e['t'] == 'border-node']


def c_focus():
    for trial in (1, 2, 3):
        p = on_stage(W['first'], TITLE)
        sh.pointer(*p)
        yield 300
        sh.button(sh.primary(), True); sh.button(sh.primary(), False)
        yield 300
        park()
        yield 900
        ev('focus_before', trial, type(win.get_focus()).__name__ if win.get_focus() else None, win.get_focus_visible())
        rec = Rec(win, lambda: [win.get_focus_visible(), label_of(win.get_focus()) if win.get_focus() else None,
                                ring(win.get_focus()) if win.get_focus() else None])
        yield 100
        t0 = now(); sh.tap(sh.keyval('Tab')); ev('tab', trial, t0)
        yield 6500
        rec.stop(); rec.dump('frame', 'focus_%d' % trial, t0)
        yield 300


def c_mnemonic():
    lab = None
    for c in walk_widgets(W['mnem']):
        if isinstance(c, Gtk.Label):
            lab = c
    for trial in (1, 2, 3):
        W['first'].grab_focus()
        yield 800
        rec = Rec(win, lambda: [win.get_mnemonics_visible(),
                                [e for e in node_items(widget_node(lab), keep_path=False) if e['t'] != 'text-node']])
        yield 100
        k = sh.keyval('Alt_L')
        t0 = now(); sh.key(k, True); ev('alt_down', trial, t0)
        yield 1500
        sh.key(k, False); ev('alt_up', trial, now() - t0)
        yield 800
        rec.stop(); rec.dump('frame', 'mnemonic_%d' % trial, t0)
        yield 300


def node_frame(w):
    """A widget's nodes, paths kept, and its layers (rcommon.layers)."""
    node = widget_node(w)
    return {'nodes': node_items(node, keep_path=True), 'layers': layers(node)}


def c_spinner():
    gsp.start()
    yield 1000
    for name in ('aspin', 'gspin'):
        w = W[name]
        rec = Rec(win, lambda w=w: node_frame(w))
        t0 = now()
        yield 3000
        rec.stop(); rec.dump('frame', 'spinner_' + name, t0)
        yield 300
    gsp.stop()


def c_pulse():
    pbar.set_fraction(0)
    yield 500
    rec = Rec(win, lambda: node_frame(pbar))
    yield 100
    t0 = now(); pbar.pulse(); ev('pulse', 'once', t0)
    yield 3000
    rec.stop(); rec.dump('frame', 'pulse_once', t0)
    yield 500
    rec = Rec(win, lambda: node_frame(pbar))
    yield 100
    t0 = now()
    for i in range(30):
        pbar.pulse(); ev('pulse', 'every_100', i, now() - t0)
        yield 100
    yield 500
    rec.stop(); rec.dump('frame', 'pulse_every_100', t0)
    yield 300


SCROLL_DEV = r'''
if (!globalThis.__ntScroll) {
  const seat = global.stage.context.get_backend().get_default_seat();
  globalThis.__ntScroll = seat.create_virtual_device(Clutter.InputDeviceType.POINTER_DEVICE);
}
return !!globalThis.__ntScroll;
'''


def scroll_js(steps, interval_ms, dx, dy, source, finish):
    """JS for the shell: `steps` continuous scroll events of (dx, dy) every interval_ms on the shell's own timer,
    then, when `finish`, one event of (0, 0) with the vertical finish flag (a finger lifted)."""
    return r'''
const d = globalThis.__ntScroll;
let i = 0;
const times = [];
const one = () => {
  if (i < %d) {
    d.notify_scroll_continuous(GLib.get_monotonic_time(), %f, %f, Clutter.ScrollSource.%s, Clutter.ScrollFinishFlags.NONE);
    times.push(GLib.get_monotonic_time() / 1000);
    i++;
    return GLib.SOURCE_CONTINUE;
  }
  if (%s) {
    d.notify_scroll_continuous(GLib.get_monotonic_time(), 0, 0, Clutter.ScrollSource.%s, Clutter.ScrollFinishFlags.VERTICAL);
    times.push(GLib.get_monotonic_time() / 1000);
  }
  globalThis.__ntScrollTimes = times;
  return GLib.SOURCE_REMOVE;
};
GLib.timeout_add(GLib.PRIORITY_DEFAULT, %d, one);
return true;
''' % (steps, dx, dy, source, 'true' if finish else 'false', source, interval_ms)


WHEEL_JS = r'''
const d = globalThis.__ntScroll;
let i = 0;
const times = [];
GLib.timeout_add(GLib.PRIORITY_DEFAULT, %d, () => {
  d.notify_discrete_scroll(GLib.get_monotonic_time(), Clutter.ScrollDirection.%s, Clutter.ScrollSource.WHEEL);
  times.push(GLib.get_monotonic_time() / 1000);
  i++;
  if (i < %d) return GLib.SOURCE_CONTINUE;
  globalThis.__ntScrollTimes = times;
  return GLib.SOURCE_REMOVE;
});
return true;
'''


def scroll_times(t0):
    """The shell's times of the scroll events sent (ms after t0), or the shell's answer where it is no list."""
    r = sh.eval_js('const t = globalThis.__ntScrollTimes; globalThis.__ntScrollTimes = null; return t;')
    try:
        return [round(x - t0, 1) for x in json.loads(r)]
    except Exception:
        return r


def sw_frame():
    """The scrolled window's adjustment and its nodes other than text (the list's rows are text), its own
    coordinates."""
    a = lsw.get_vadjustment()
    node = widget_node(lsw)
    return [round(a.get_value(), 3), [e for e in node_items(node, keep_path=False) if e['t'] != 'text-node'], layers(node)]


def c_overscroll():
    ev('scroll_device', sh.eval_js(SCROLL_DEV))
    a = lsw.get_vadjustment()
    ev('list_range', a.get_lower(), a.get_upper(), a.get_page_size())
    end = a.get_upper() - a.get_page_size()
    cases = [
        ('kinetic_to_end', end - 150, scroll_js(12, 8, 0, 15, 'FINGER', True)),
        ('kinetic_to_start', 150, scroll_js(12, 8, 0, -15, 'FINGER', True)),
        ('pull_past_end', end, scroll_js(40, 16, 0, 4, 'FINGER', True)),
        ('wheel_at_end', end, WHEEL_JS % (100, 'DOWN', 3)),
    ]
    for case, start, js in cases:
        sh.pointer(*on_stage(lsw, TITLE))
        yield 400
        a.set_value(start)
        yield 1000
        rec = Rec(win, sw_frame)
        yield 100
        t0 = now(); r = sh.eval_js(js); ev('scroll_start', case, start, r, t0)
        yield 3000
        rec.stop()
        ev('scroll_times', case, json.dumps(scroll_times(t0)))
        rec.dump('frame', 'scroll_' + case, t0)
        park()
        yield 2500


def bars():
    return [c for c in walk_widgets(lsw) if isinstance(c, Gtk.Scrollbar)]


def bar_frame():
    sz = [lsw.get_width(), lsw.get_height()]
    out = {'sw_classes': list(lsw.get_css_classes()), 'value': round(lsw.get_vadjustment().get_value(), 3)}
    out['bars'] = [[b.get_orientation() == Gtk.Orientation.VERTICAL, b.get_mapped(), round(b.get_opacity(), 4),
                    list(b.get_css_classes()), flags_str(b.get_state_flags()), bounds(b, lsw)] for b in bars()]
    node = widget_node(lsw)
    out['layers'] = layers(node)
    out['nodes'] = [e for e in node_items(node, keep_path=False)
                    if e['t'] != 'text-node' and ((e.get('rect') or e.get('bounds') or (e.get('outline') or {}).get('rect') or [0])[0] >= sz[0] - 24)]
    return out


def c_overlay():
    a = lsw.get_vadjustment()
    ev('scroll_device', sh.eval_js(SCROLL_DEV))
    ev('bars', json.dumps([[type(b).__name__, b.get_orientation() == Gtk.Orientation.VERTICAL, bounds(b, lsw),
                            list(b.get_css_classes())] for b in bars()]))
    a.set_value(300)
    park()
    yield 4000
    # a wheel notch over the list: the pointer arrives first, so the motion is waited out before the notch
    sh.pointer(*on_stage(lsw, TITLE, 0.3, 0.5))
    yield 4000
    rec = Rec(win, bar_frame)
    yield 100
    t0 = now(); r = sh.eval_js(WHEEL_JS % (1, 'DOWN', 1)); ev('overlay_wheel', r, t0)
    yield 4000
    rec.stop(); rec.dump('frame', 'overlay_wheel', t0)
    park()
    yield 4000
    # motion into the list
    rec = Rec(win, bar_frame)
    yield 100
    t0 = now(); sh.pointer(*on_stage(lsw, TITLE, 0.3, 0.5)); ev('overlay_enter', t0)
    yield 100
    sh.pointer(*on_stage(lsw, TITLE, 0.35, 0.55))
    yield 4000
    rec.stop(); rec.dump('frame', 'overlay_motion', t0)
    park()
    yield 4000
    # the pointer near the trailing edge (3 px in from it), then on the slider
    rec = Rec(win, bar_frame)
    yield 100
    t0 = now(); p = on_stage(lsw, TITLE, 1.0, 0.5); sh.pointer(p[0] - 3, p[1]); ev('overlay_edge', json.dumps(p), t0)
    yield 3000
    vb = [b for b in bars() if b.get_orientation() == Gtk.Orientation.VERTICAL]
    slider = None
    if vb:
        for c in walk_widgets(vb[0]):
            if c.get_css_name() == 'slider':
                slider = c
    ev('slider', json.dumps(bounds(slider, lsw) if slider else None))
    t1 = now()
    if slider is not None and slider.get_mapped():
        sh.pointer(*on_stage(slider, TITLE)); ev('overlay_slider', t1 - t0)
    yield 3000
    park(); ev('overlay_leave', now() - t0)
    yield 4000
    rec.stop(); rec.dump('frame', 'overlay_edge_slider', t0)


def c_switch():
    for state in (False, True):
        sw.set_active(state)
        yield 1200
        ev('switch', state, json.dumps(node_items(widget_node(sw), keep_path=True)))


TABLE = {'spin': c_spin, 'focus': c_focus, 'mnemonic': c_mnemonic, 'spinner': c_spinner, 'pulse': c_pulse,
         'overscroll': c_overscroll, 'overlay': c_overlay, 'switch': c_switch}
names = list(TABLE) if CASES == ['all'] else CASES
drive([shell_setup(win, TITLE, W['calib'])] + [TABLE[n]() for n in names], ['setup'] + list(names))
