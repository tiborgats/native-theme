"""Interaction probe: real pointer and keyboard input through xdotool (XTEST) on the private Xvfb, read back through
GTK's public API (signals, properties, adjustments, selection models) and through render-node snapshots taken in
the process at known times. Black box: nothing of GTK's or libadwaita's source is read.

usage: interact.py OUTDIR SCHEME TEST [TEST ...]   (TEST names below; 'all' runs every one)
Every line of output is "key value ..." with a monotonic time in ms where a time matters.
"""
import sys, os, json, subprocess, threading, time, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *

OUT, SCHEME = sys.argv[1], sys.argv[2]
TESTS = sys.argv[3:]
os.makedirs(OUT, exist_ok=True)
ANIM = os.environ.get('PROBE_ANIM', '1') == '1'
# PROBE_ANIM=session: gtk-enable-animations is left to the session (its portal), as GNOME's setting gives it
extra = {} if os.environ.get('PROBE_ANIM') == 'session' else {'gtk-enable-animations': ANIM}
if os.environ.get('PROBE_REDUCED') == '1':
    extra['gtk-interface-reduced-motion'] = 1
settings, sm = setup(SCHEME, float(os.environ.get('PROBE_TSCALE', '1')), extra=extra)
F = Gtk.StateFlags


def now():
    return GLib.get_monotonic_time() / 1000.0


SHELL = os.environ.get('PROBE_INJECT') == 'shell'
if SHELL:
    import shellio
    xdo = shellio.Xdo()
else:
    def xdo(*args):
        r = subprocess.run(['xdotool'] + [str(a) for a in args], capture_output=True, text=True)
        return r.stdout.strip()


def xtree():
    """The mapped top-level X windows: id, x, y, w, h (xwininfo's root tree)."""
    r = subprocess.run(['xwininfo', '-root', '-children'], capture_output=True, text=True).stdout
    out = []
    for m in re.finditer(r'(0x[0-9a-f]+) (?:"[^"]*"|\(has no name\)): \([^)]*\)\s+(\d+)x(\d+)\+(-?\d+)\+(-?\d+)', r):
        out.append((m.group(1), int(m.group(4)), int(m.group(5)), int(m.group(2)), int(m.group(3))))
    return out


class XPoller(threading.Thread):
    """Polls the X tree every `period` s and records each change of the set of mapped top-level windows."""

    def __init__(self, period=0.02):
        super().__init__(daemon=True)
        self.period = period; self.events = []; self.stop_ = False; self.last = None

    def run(self):
        while not self.stop_:
            t = now()
            cur = tuple(sorted(w for w in xtree() if w[3] > 1 and w[4] > 1))
            if cur != self.last:
                self.events.append((t, cur)); self.last = cur
            time.sleep(self.period)


# ---- the window and its widgets -------------------------------------------------------------------------------
win = Gtk.Window(title='probe-interact'); win.set_default_size(1400, 1000)
grid = Gtk.Fixed(); win.set_child(grid)
W = {}


def place(name, w, x, y):
    grid.put(w, x, y); W[name] = w
    return w


place('b1', Gtk.Button(label='Tip one', tooltip_text='First tooltip'), 40, 40)
place('b2', Gtk.Button(label='Tip two', tooltip_text='Second tooltip'), 160, 40)
long_tip = ('A tooltip with a long text that goes on and on, so that GTK has to wrap it at its greatest width '
            'and the width can be read from the window it shows.')
place('b3', Gtk.Button(label='Long tip', tooltip_text=long_tip), 280, 40)
place('b4', Gtk.Button(label='Far tip', tooltip_text='Far tooltip'), 900, 40)
place('click', Gtk.Button(label='Click me'), 40, 120)
place('entry', Gtk.Entry(text='Some text here'), 200, 120)
ro = Gtk.Entry(text='Read only'); ro.set_editable(False); place('ro', ro, 420, 120)
place('entry_bidi', Gtk.Entry(text='abc \u05d0\u05d1\u05d2 def'), 640, 120)
spin = Gtk.SpinButton.new_with_range(0, 1000, 1); spin.set_value(500); spin.get_adjustment().set_page_increment(10)
place('spin', spin, 40, 200)
dd = Gtk.DropDown.new_from_strings(['Alpha', 'Bravo', 'Charlie', 'Delta', 'Echo']); place('dd', dd, 260, 200)
lb_btn = Gtk.Button(label='Long press'); place('lp', lb_btn, 460, 200)
sw = Gtk.Switch(); place('switch', sw, 640, 200)
chk = Gtk.CheckButton(label='Check'); place('check', chk, 760, 200)
ex = Gtk.Expander(label='Expander'); ex.set_child(Gtk.Label(label='x')); place('expander', ex, 880, 200)
sp = Adw.Spinner(); sp.set_size_request(32, 32); place('spinner', sp, 1040, 200)

# a list view of 60 rows in a scrolled window 200 high
store = Gtk.StringList.new(['Row %02d' % i for i in range(60)])
lsel = Gtk.SingleSelection.new(store)
fac = Gtk.SignalListItemFactory()
fac.connect('setup', lambda f, li: li.set_child(Gtk.Label(xalign=0)))
fac.connect('bind', lambda f, li: li.get_child().set_text(li.get_item().get_string()))
lv = Gtk.ListView(model=lsel, factory=fac)
lsw = Gtk.ScrolledWindow(); lsw.set_child(lv); lsw.set_size_request(220, 200)
place('list', lsw, 40, 280)

# nested scrolled windows: an outer one 300 high holding a tall box with an inner one 120 high
outer = Gtk.ScrolledWindow(); outer.set_size_request(240, 300)
obox = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6)
for i in range(6):
    obox.append(Gtk.Label(label='Outer %d' % i))
inner = Gtk.ScrolledWindow(); inner.set_size_request(220, 120)
ibox = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
for i in range(30):
    ibox.append(Gtk.Label(label='Inner %d' % i))
inner.set_child(ibox); obox.append(inner)
for i in range(30):
    obox.append(Gtk.Label(label='Outer more %d' % i))
outer.set_child(obox)
place('outer', outer, 300, 280)

# a context menu area and a target button
ctx = Gtk.Label(label='Right-click area'); ctx.set_size_request(200, 80); ctx.add_css_class('card')
place('ctx', ctx, 600, 280)
target = Gtk.Button(label='Target'); place('target', target, 600, 400)
cmodel = Gio.Menu(); cmodel.append('Cut', 'app.cut'); cmodel.append('Copy', 'app.copy')
csub = Gio.Menu(); csub.append('Sub A', 'app.cut'); cmodel.append_submenu('More', csub)
cmenu = Gtk.PopoverMenu.new_from_model(cmodel); cmenu.set_parent(ctx); cmenu.set_has_arrow(False)
ag = Gio.SimpleActionGroup()
for n in ('cut', 'copy'):
    ag.add_action(Gio.SimpleAction.new(n, None))
win.insert_action_group('app', ag)
gc = Gtk.GestureClick(button=3)


def on_ctx(g, n, x, y):
    r = Gdk.Rectangle(); r.x, r.y, r.width, r.height = int(x), int(y), 1, 1
    cmenu.set_pointing_to(r); cmenu.popup()


gc.connect('pressed', on_ctx); ctx.add_controller(gc)

# a menu button with a model menu (for keys and the submenu's hover delay)
mb = Gtk.MenuButton(label='Menu'); mmodel = Gio.Menu(); mmodel.append('Cut', 'app.cut'); mmodel.append('Copy', 'app.copy')
msub = Gio.Menu(); msub.append('Sub A', 'app.cut'); msub.append('Sub B', 'app.copy'); mmodel.append_submenu('More', msub)
mmodel.append('Last', 'app.cut')
mpop = Gtk.PopoverMenu.new_from_model(mmodel); mb.set_popover(mpop); place('menubutton', mb, 900, 280)
mnem = Gtk.Button.new_with_mnemonic('_Mnemonic'); place('mnem', mnem, 900, 400)

# a navigation sidebar (Adw.Sidebar)
asb = Adw.Sidebar(); sec = Adw.SidebarSection()
for t in ('Home', 'Documents', 'Music', 'Pictures'):
    sec.append(Adw.SidebarItem(title=t))
asb.append(sec); asb.set_size_request(200, 220); place('sidebar', asb, 1100, 280)

for k in ('entry', 'ro', 'entry_bidi'):
    W[k].set_size_request(200, -1)
spin.set_size_request(160, -1)
win.present()

EV = []


def ev(*a):
    EV.append(a)
    log(*[('%.1f' % x) if isinstance(x, float) else x for x in a])


for k in ('click', 'lp', 'b1', 'target'):
    W[k].connect('clicked', lambda b, k=k: ev('clicked', k, now()))
lsel.connect('selection-changed', lambda m, p, n: ev('list_selected', m.get_selected(), now()))
spin.connect('value-changed', lambda s: ev('spin_value', s.get_value(), now()))
dd.connect('notify::selected', lambda d, p: ev('dd_selected', d.get_selected(), now()))
win.connect('notify::focus-visible', lambda w, p: ev('focus_visible', w.get_focus_visible(), now()))
win.connect('notify::mnemonics-visible', lambda w, p: ev('mnemonics_visible', w.get_mnemonics_visible(), now()))
win.connect('notify::focus-widget', lambda w, p: ev('focus_widget', type(w.get_focus()).__name__ if w.get_focus() else None, now()))
for k in ('b1', 'b2', 'b3', 'b4'):
    W[k].connect('query-tooltip', lambda w, x, y, kb, tip, k=k: (ev('query_tooltip', k, now()), False)[1] or None)

ORIGIN = [0, 0]


def screen(name, fx=0.5, fy=0.5, w=None):
    w = w or W[name]
    ok, b = w.compute_bounds(win)
    return int(ORIGIN[0] + b.get_x() + b.get_width() * fx), int(ORIGIN[1] + b.get_y() + b.get_height() * fy)


def bounds(w, rel=None):
    ok, b = w.compute_bounds(rel or win)
    return [round(b.get_x(), 2), round(b.get_y(), 2), round(b.get_width(), 2), round(b.get_height(), 2)]


import flat


def items_in(w, grow=8):
    """The window's drawing nodes (flattened, window coordinates) that fall inside w's bounds grown by `grow`."""
    node, ww, hh = snapshot_native(win)
    out = []
    if node is None:
        return out
    flat.walk(node, 0, 0, 1.0, out, [])
    b = bounds(w)
    x0, y0, x1, y1 = b[0] - grow, b[1] - grow, b[0] + b[2] + grow, b[1] + b[3] + grow
    res = []
    for e in out:
        r = e.get('rect') or e.get('bounds') or (e.get('outline') or {}).get('rect')
        if not r:
            continue
        if r[0] >= x0 and r[1] >= y0 and r[0] + r[2] <= x1 and r[1] + r[3] <= y1:
            res.append(e)
    return res


def node_text(w):
    return json.dumps(items_in(w))


# ---- the tests: generators that yield the ms to wait ---------------------------------------------------------
def t_setup_shell():
    """In a GNOME Shell session: the window's stage place from the shell, input through it (shellio.py). The
    window's widget px are stage px times k (ORIGIN is the widget origin's stage place)."""
    yield 600
    ev('activate', shellio.activate('probe-interact'), now())
    yield 600
    o = shellio.origin(win, 'probe-interact')
    ORIGIN[0], ORIGIN[1] = o[0], o[1]
    if abs(o[2] - 1.0) > 1e-6:
        ev('stage_ratio', o[2], 'screen() positions assume 1')
    st = shellio.windows()['stage']
    ev('window', 'shell', ORIGIN[0], ORIGIN[1], 'scale', win.get_scale_factor(), 'stage', json.dumps(st))
    xdo('mousemove', *shellio.park_point())
    yield 800
    ev('overview', json.dumps(shellio.no_overview()), now())
    yield 600
    ev('primary_button', json.dumps(shellio.calibrate_primary(W['click'], win, 'probe-interact')), now())
    xdo('mousemove', *shellio.park_point())
    yield 600


def t_setup():
    if SHELL:
        yield from t_setup_shell()
        return
    out = xdo('search', '--name', 'probe-interact')
    wid = out.split()[0] if out else None
    geo = subprocess.run(['xwininfo', '-id', wid], capture_output=True, text=True).stdout if wid else ''
    m1 = re.search(r'Absolute upper-left X:\s+(-?\d+)', geo); m2 = re.search(r'Absolute upper-left Y:\s+(-?\d+)', geo)
    ORIGIN[0], ORIGIN[1] = int(m1.group(1)), int(m2.group(1))
    xdo('windowfocus', '--sync', wid)
    ev('window', wid, ORIGIN[0], ORIGIN[1], 'scale', win.get_scale_factor())
    xdo('mousemove', 1300, 900)
    yield 800


def t_tooltip():
    """Show delay, the next tooltip at once (browse mode), hide on leaving, a resting tooltip's lifetime."""
    poll = XPoller(0.015); poll.start()
    yield 500
    base = set(w[0] for w in xtree())
    x, y = screen('b1'); t0 = now(); xdo('mousemove', x, y); ev('move_onto', 'b1', t0)
    yield 2000
    x, y = screen('b2'); t1 = now(); xdo('mousemove', x, y); ev('move_onto', 'b2', t1)
    yield 1500
    x, y = screen('b4'); t2 = now(); xdo('mousemove', x, y); ev('move_onto', 'b4 (far, 120 px of empty space crossed)', t2)
    yield 1500
    t3 = now(); xdo('mousemove', 1300, 900); ev('move_off', 'to empty', t3)
    yield 1500
    x, y = screen('b1'); t4 = now(); xdo('mousemove', x, y); ev('move_onto', 'b1 after 1.5 s away', t4)
    yield 14000
    ev('rested', '14 s on b1', now())
    t5 = now(); xdo('mousemove', 1300, 900); ev('move_off', 'to empty', t5)
    yield 300
    x, y = screen('b2'); t6 = now(); xdo('mousemove', x, y); ev('move_onto', 'b2 0.3 s after leaving b1', t6)
    yield 1500
    xdo('mousemove', 1300, 900); ev('move_off', 'to empty', now())
    yield 1200
    poll.stop_ = True
    yield 100
    for t, cur in poll.events:
        new = [w for w in cur if w[0] not in base]
        ev('xtree', t, json.dumps(new))


def t_tooltip_long():
    poll = XPoller(0.03); poll.start()
    base = set(w[0] for w in xtree())
    x, y = screen('b3'); xdo('mousemove', x, y)
    yield 1500
    new = [w for w in xtree() if w[0] not in base]
    ev('long_tooltip_windows', json.dumps(new))
    for w in new:
        subprocess.run(['import', '-window', w[0], os.path.join(OUT, 'tooltip_long_%s.png' % SCHEME)])
    for w in xtree():
        pass
    xdo('mousemove', 1300, 900)
    yield 800
    x, y = screen('b1'); xdo('mousemove', x, y)
    yield 1500
    new = [w for w in xtree() if w[0] not in base]
    ev('short_tooltip_windows', json.dumps(new))
    for w in new:
        subprocess.run(['import', '-window', w[0], os.path.join(OUT, 'tooltip_short_%s.png' % SCHEME)])
    xdo('mousemove', 1300, 900)
    poll.stop_ = True
    yield 500


DUMPED = set()


def caret_state(w):
    s = node_text(w)
    if id(w) not in DUMPED:
        DUMPED.add(id(w)); open(os.path.join(OUT, 'caret_first_%s.nodes.txt' % type(w).__name__), 'w').write(s)
    # the caret is drawn as a thin colour rectangle: every color node narrower than 4 px and taller than 8
    out = []
    for e in json.loads(s):
        if e['t'] == 'color-node' and e['rect'][2] < 4 and e['rect'][3] > 8:
            out.append(e['rect'] + [e['color']])
    ops = [e['op'] for e in json.loads(s) if e['t'] == 'color-node' and e['rect'][2] < 4 and e['rect'][3] > 8]
    return out, ops


def caret_of(node):
    out = []
    if node is not None:
        flat.walk(node, 0, 0, 1.0, out, [])
    return [e['rect'] + [e['color'], e['op']] for e in out if e['t'] == 'color-node' and e['rect'][2] < 4 and e['rect'][3] > 8]


def record(widget, ms, frames, t0ref):
    """Every frame of the widget's frame clock for `ms` ms: (frame time - t0, the caret nodes)."""
    def tick(wd, clock):
        frames.append((clock.get_frame_time() / 1000.0 - t0ref[0], caret_of(widget_node(wd))))
        return True
    tid = widget.add_tick_callback(tick)
    yield ms
    widget.remove_tick_callback(tid)


def t_caret():
    """Blink on and off times, fade, time-out, typing, read-only and a line of both directions; every frame's caret
    node read through a tick callback (the frame clock's own time)."""
    settings.set_property('gtk-cursor-blink', True)
    if SHELL:
        ev('overview', json.dumps(shellio.no_overview()), now())
        ev('activate', shellio.activate('probe-interact'), now())
        yield 800
        ev('window_active', win.is_active(), now())
    x, y = screen('entry'); xdo('mousemove', x, y); xdo('click', 1)
    yield 300
    e = W['entry']
    fw = win.get_focus()
    if fw is None or not (fw is e or fw.is_ancestor(e)):
        ev('caret_focus_by_api', 'the click did not focus the entry; focus was', type(fw).__name__ if fw else None)
        e.grab_focus()
        yield 300
    ev('caret_debug', 'focus', type(win.get_focus()).__name__ if win.get_focus() else None, 'pos', e.get_position(),
       'bounds', json.dumps(bounds(e)), 'active', win.is_active())
    t0 = [now()]; frames = []
    yield from record(e, 13500, frames, t0)
    for t, c in frames:
        ev('caret_frame', round(t, 1), json.dumps(c))
    # typing after the time-out: a key every 300 ms for 3 s, then 4 s still
    t1 = [now()]; frames = []
    def typer():
        for i in range(10):
            xdo('type', 'x')
            ev('typed', round(now() - t1[0], 1))
            yield 300
    gen = record(e, 7500, frames, t1)
    next(gen)
    yield from typer()
    yield 4500
    try:
        next(gen)
    except StopIteration:
        pass
    for t, c in frames:
        ev('caret_typing_frame', round(t, 1), json.dumps(c))
    # read-only entry
    x, y = screen('ro'); xdo('mousemove', x, y); xdo('click', 1)
    yield 400
    t2 = [now()]; frames = []
    yield from record(W['ro'], 2500, frames, t2)
    ev('caret_readonly_frames', len(frames), json.dumps(frames[:5]), 'node', json.dumps(caret_of(widget_node(W['ro']))))
    # a line of both directions: the caret at the boundary between the Latin and the Hebrew run
    x, y = screen('entry_bidi'); xdo('mousemove', x, y); xdo('click', 1)
    yield 300
    eb = W['entry_bidi']
    for pos in (4, 7, 8):
        eb.set_position(pos)
        yield 300
        ev('caret_bidi', pos, json.dumps(caret_of(widget_node(eb))))
    settings.set_property('gtk-cursor-blink', False)


def ring_present(w):
    return [[e['colors'][0], e['outline'], e['widths'][0]] for e in items_in(w) if e['t'] == 'border-node']


def t_focus():
    """Click versus keyboard focus, the ring's time-out, a text field after a click."""
    x, y = screen('click'); xdo('mousemove', x, y); xdo('click', 1)
    yield 400
    ev('after_click_button', 'focus_visible', win.get_focus_visible(), 'ring', json.dumps(ring_present(W['click'])))
    xdo('mousemove', 1300, 900)
    yield 300
    t0 = now(); xdo('key', 'Tab'); ev('tab', t0)
    for i in range(100):
        f = win.get_focus()
        g = f
        while g is not None and not isinstance(g, (Gtk.Entry, Gtk.Button, Gtk.CheckButton, Gtk.Switch, Gtk.SpinButton, Gtk.DropDown)):
            g = g.get_parent()
        ev('ring_sample', round(now() - t0, 1), win.get_focus_visible(), type(g or f).__name__ if f else None,
           json.dumps(ring_present(g or f) if f else []))
        yield 60
    # the entry after a click
    x, y = screen('entry'); xdo('mousemove', x, y); xdo('click', 1)
    yield 600
    ev('after_click_entry', 'focus_visible', win.get_focus_visible(), 'entry flags', flags_str(W['entry'].get_state_flags()),
       'ring', json.dumps(ring_present(W['entry'])))
    yield 3500
    ev('after_click_entry_4s', 'focus_visible', win.get_focus_visible(), 'ring', json.dumps(ring_present(W['entry'])))
    # a check box and a slider: which box the ring takes, by keyboard
    for k in ('check', 'switch'):
        W[k].grab_focus(); xdo('key', 'shift+Tab'); xdo('key', 'Tab')
        yield 500
        f = win.get_focus()
        ev('ring_on', k, type(f).__name__ if f else None, 'bounds', json.dumps(bounds(W[k])), json.dumps(ring_present(W[k])))


def t_longpress():
    for hold in (100, 600, 1500, 5000):
        x, y = screen('lp'); xdo('mousemove', x, y)
        yield 300
        t0 = now(); xdo('mousedown', 1); ev('press', hold, t0)
        yield hold
        xdo('mouseup', 1); ev('release', hold, now())
        yield 500
    # a release outside after a long press
    x, y = screen('lp'); xdo('mousemove', x, y)
    yield 300
    xdo('mousedown', 1)
    yield 800
    xdo('mousemove', x + 200, y); xdo('mouseup', 1); ev('released_outside', now())
    yield 500


def t_context():
    """A press outside an open context menu: closes it? reaches the widget under it?"""
    for btn in (1, 3):
        x, y = screen('ctx'); xdo('mousemove', x, y); xdo('click', 3)
        yield 700
        ev('ctx_open', cmenu.get_visible(), 'focus', type(win.get_focus()).__name__ if win.get_focus() else None)
        x, y = screen('target'); xdo('mousemove', x, y)
        yield 300
        t0 = now(); xdo('mousedown', btn); ev('outside_press', btn, t0)
        yield 150
        ev('after_press', btn, 'menu_visible', cmenu.get_visible())
        xdo('mouseup', btn)
        yield 600
        ev('after_release', btn, 'menu_visible', cmenu.get_visible(), 'focus', type(win.get_focus()).__name__ if win.get_focus() else None)
        cmenu.popdown()
        yield 400
    # Escape and a second click on the same area
    x, y = screen('ctx'); xdo('mousemove', x, y); xdo('click', 3)
    yield 600
    xdo('key', 'Escape')
    yield 400
    ev('after_escape', 'menu_visible', cmenu.get_visible())


def t_scroll():
    """The wheel at an inner area's end; overshoot at the end."""
    ia = inner.get_vadjustment(); oa = outer.get_vadjustment()
    ev('inner_range', ia.get_lower(), ia.get_upper(), ia.get_page_size(), 'outer', oa.get_upper(), oa.get_page_size())
    ia.set_value(ia.get_upper() - ia.get_page_size()); oa.set_value(0)
    yield 500
    x, y = screen('outer', 0.5, 0.5, inner)
    xdo('mousemove', x, y)
    yield 300
    ev('before', 'inner', ia.get_value(), 'outer', oa.get_value())
    xdo('click', 5)
    yield 400
    ev('after_one_notch', 'inner', ia.get_value(), 'outer', oa.get_value())
    for i in range(3):
        xdo('click', 5)
        yield 150
    yield 400
    ev('after_three_more', 'inner', ia.get_value(), 'outer', oa.get_value())
    yield 1500
    xdo('click', 5)
    yield 400
    ev('after_pause_notch', 'inner', ia.get_value(), 'outer', oa.get_value())
    # one notch on a list: how far it scrolls
    la = lsw.get_vadjustment(); la.set_value(0)
    yield 300
    x, y = screen('list'); xdo('mousemove', x, y)
    yield 200
    v0 = la.get_value(); xdo('click', 5)
    yield 600
    ev('list_notch_px', la.get_value() - v0, 'page', la.get_page_size(), 'row height', bounds(lv)[3] and None)
    # overlay scroll bar: shown on scrolling, hidden after how long
    snaps = []
    t0 = now(); xdo('click', 5)
    for i in range(80):
        its = items_in(lsw, 0)
        bar = [[e['rect'], e['color'], e['op']] for e in its if e['t'] == 'color-node' and e['rect'][2] < 16 and e['rect'][3] > 16]
        snaps.append((round(now() - t0), len(bar), bar))
        yield 50
    xdo('mousemove', 1300, 900)
    for t, n, op in snaps:
        ev('overlay_bar', t, n, json.dumps(op))


def t_spin():
    s = W['spin']; s.grab_focus()
    yield 200
    xdo('windowfocus', xdo('search', '--name', 'probe-interact').split()[0])
    for key in ('Up', 'Down', 'Page_Up', 'Page_Down', 'ctrl+Up', 'ctrl+Down', 'shift+Up', 'Home', 'End', 'Escape'):
        s.set_value(500); yield 100
        v0 = s.get_value(); xdo('key', key)
        yield 250
        ev('spin_key', key, v0, '->', s.get_value(), 'text', s.get_text(), 'selected', json.dumps(s.get_selection_bounds() if hasattr(s, 'get_selection_bounds') else None))
    # the wheel over the field
    s.set_value(500); yield 100
    x, y = screen('spin', 0.3); xdo('mousemove', x, y)
    yield 200
    xdo('click', 4)
    yield 400
    ev('spin_wheel_up_one_notch', s.get_value())
    # a press on the plus button: does the field take the focus?
    W['click'].grab_focus()
    yield 200
    bx = None
    c = s.get_first_child()
    while c is not None:
        if c.get_css_name() == 'button' and 'up' in c.get_css_classes():
            bx = c
        c = c.get_next_sibling()
    if bx:
        x, y = screen(None, 0.5, 0.5, bx); xdo('mousemove', x, y); xdo('click', 1)
        yield 400
        ev('spin_after_plus_click', s.get_value(), 'focus', type(win.get_focus()).__name__ if win.get_focus() else None,
           'plus bounds', json.dumps(bounds(bx)))
        # held: the repeat
        s.set_value(500); yield 100
        t0 = now(); xdo('mousedown', 1)
        vals = []
        for i in range(40):
            vals.append((round(now() - t0), s.get_value()))
            yield 50
        xdo('mouseup', 1)
        for t, v in vals:
            ev('spin_hold', t, v)
    # Escape in a text field
    e = W['entry']; e.set_text('Escape test'); e.grab_focus(); yield 200
    xdo('key', 'Escape'); yield 200
    ev('entry_after_escape', e.get_text(), 'focus', type(win.get_focus()).__name__ if win.get_focus() else None)


def t_dropdown():
    d = W['dd']; d.set_selected(2); d.grab_focus()
    yield 300
    for key in ('Down', 'Up', 'End', 'Home', 'Page_Down'):
        v0 = d.get_selected(); xdo('key', key)
        yield 300
        ev('dd_closed_key', key, v0, '->', d.get_selected())
    xdo('key', 'space')
    yield 600
    pops = []
    def find(w):
        c = w.get_first_child()
        while c is not None:
            if isinstance(c, Gtk.Popover):
                pops.append(c)
            find(c); c = c.get_next_sibling()
    find(d)
    ev('dd_open_after_space', [p.get_visible() for p in pops])
    xdo('key', 'Down'); yield 300
    xdo('key', 'Down'); yield 300
    ev('dd_open_after_two_down', d.get_selected())
    xdo('key', 'Return'); yield 500
    ev('dd_after_return', d.get_selected(), 'open', [p.get_visible() for p in pops])
    # open with the pointer, move over a row, leave the list, press Return
    x, y = screen('dd'); xdo('mousemove', x, y); xdo('click', 1)
    yield 700
    if pops and pops[0].get_visible():
        lv2 = None
        def findlv(w):
            nonlocal lv2
            c = w.get_first_child()
            while c is not None:
                if isinstance(c, Gtk.ListView):
                    lv2 = c
                findlv(c); c = c.get_next_sibling()
        findlv(pops[0])
        rows = []
        if lv2:
            c = lv2.get_first_child()
            while c is not None:
                if c.get_css_name() == 'row':
                    rows.append(c)
                c = c.get_next_sibling()
        ev('dd_list_rows', len(rows), json.dumps([bounds(r, pops[0]) for r in rows]))
        if len(rows) > 3:
            ok, b = rows[3].compute_bounds(win)
            px, py = screen(None, 0.5, 0.5, rows[3]); xdo('mousemove', px, py)
            yield 400
            ev('dd_row3_hover_flags', flags_str(rows[3].get_state_flags()))
            xdo('mousemove', 1300, 900)
            yield 400
            ev('dd_row3_after_leave_flags', flags_str(rows[3].get_state_flags()), json.dumps([flags_str(r.get_state_flags()) for r in rows]))
            xdo('key', 'Return')
            yield 500
            ev('dd_after_leave_return', d.get_selected())
    xdo('key', 'Escape')
    yield 300


def t_list():
    l = lv; lsel.set_selected(5); l.grab_focus()
    yield 200
    l.scroll_to(5, Gtk.ListScrollFlags.FOCUS, None)
    yield 300
    for key in ('Down', 'Up', 'ctrl+Down', 'ctrl+Down', 'space', 'Page_Down', 'Page_Up', 'End', 'Home', 'shift+Down', 'Left', 'Right'):
        v0 = lsel.get_selected(); xdo('key', key)
        yield 300
        f = win.get_focus()
        ev('list_key', key, v0, '->', lsel.get_selected(), 'focus_row_text', getattr(f.get_first_child(), 'get_text', lambda: None)() if f else None)
    # press and release: when is the row selected?
    la = lsw.get_vadjustment(); la.set_value(0); lsel.set_selected(0)
    yield 300
    rows = []
    c = lv.get_first_child()
    while c is not None:
        if c.get_css_name() == 'row':
            rows.append(c)
        c = c.get_next_sibling()
    target_row = rows[3] if len(rows) > 3 else None
    if target_row:
        x, y = screen(None, 0.5, 0.5, target_row); xdo('mousemove', x, y)
        yield 200
        xdo('mousedown', 1)
        yield 400
        ev('list_after_press', lsel.get_selected())
        xdo('mouseup', 1)
        yield 400
        ev('list_after_release', lsel.get_selected())
    # a partly shown row: click it, follow the adjustment
    la.set_value(0)
    yield 300
    rows = []
    c = lv.get_first_child()
    while c is not None:
        if c.get_css_name() == 'row':
            rows.append((bounds(c, lsw), c))
        c = c.get_next_sibling()
    page = la.get_page_size()
    part = [r for b, r in rows if b[1] < page < b[1] + b[3]]
    if part:
        r = part[0]
        x, y = screen(None, 0.5, 0.2, r); t0 = now(); xdo('mousemove', x, y); xdo('click', 1)
        vals = []
        for i in range(40):
            vals.append((round(now() - t0), la.get_value())); yield 25
        for t, v in vals:
            ev('reveal', t, v)
        ev('reveal_row_bounds_before', json.dumps(bounds(r, lsw)), 'page', page)


def t_menu():
    """Keys in a menu, the submenu's hover delay."""
    m = W['menubutton']; m.grab_focus()
    yield 200
    xdo('key', 'Return')
    yield 700
    ev('menu_open', mpop.get_visible())
    def items():
        out = []
        def walk(w):
            c = w.get_first_child()
            while c is not None:
                if c.get_css_name() == 'modelbutton' and c.get_mapped():
                    out.append(c)
                walk(c); c = c.get_next_sibling()
        walk(mpop)
        return out
    def cur():
        it = items()
        return [i for i, w in enumerate(it) if w.get_state_flags() & (F.SELECTED | F.PRELIGHT | F.FOCUSED)]
    ev('menu_items', len(items()), 'current', cur())
    for key in ('Down', 'Down', 'Down', 'Up', 'End', 'Home', 'Right', 'Left', 'Down', 'Right'):
        xdo('key', key)
        yield 350
        ev('menu_key', key, 'current', cur(), 'n_items', len(items()))
    xdo('key', 'Left'); yield 300
    xdo('key', 'Escape'); yield 400
    ev('menu_after_escape', mpop.get_visible(), 'focus', type(win.get_focus()).__name__ if win.get_focus() else None)
    # the pointer: open, rest on "More", time until the submenu shows
    x, y = screen('menubutton'); xdo('mousemove', x, y); xdo('click', 1)
    yield 800
    it = items()
    more = [w for w in it if 'More' in ''.join(c.get_text() for c in [w.get_first_child()] if False)]
    labels = []
    for w in it:
        lab = None
        c = w.get_first_child()
        while c is not None:
            if isinstance(c, Gtk.Label):
                lab = c.get_text()
            c = c.get_next_sibling()
        labels.append(lab)
    ev('menu_labels', json.dumps(labels))
    if 'More' in labels:
        w = it[labels.index('More')]
        x, y = screen(None, 0.5, 0.5, w); t0 = now(); xdo('mousemove', x, y)
        seen = None
        for i in range(60):
            labs = []
            for w2 in items():
                c = w2.get_first_child()
                while c is not None:
                    if isinstance(c, Gtk.Label):
                        labs.append(c.get_text())
                    c = c.get_next_sibling()
            if 'Sub A' in labs and seen is None:
                seen = now() - t0
            yield 20
        ev('submenu_shown_after_ms', seen)
    xdo('key', 'Escape'); yield 300
    xdo('key', 'Escape'); yield 300


def t_mnemonic():
    W['click'].grab_focus(); yield 200
    t0 = now(); xdo('keydown', 'alt'); ev('alt_down', t0)
    yield 800
    ev('mnemonic_node_held_800ms', node_text(W['mnem']))
    xdo('keyup', 'alt'); ev('alt_up', now())
    yield 500
    ev('mnemonic_node_after_release', node_text(W['mnem']))
    # a short tap
    t0 = now(); xdo('key', 'alt'); ev('alt_tap', t0)
    yield 600
    ev('mnemonic_node_after_tap', node_text(W['mnem']))


def widget_node(w):
    p = Gtk.WidgetPaintable.new(w)
    sn = Gtk.Snapshot(); p.snapshot(sn, p.get_intrinsic_width(), p.get_intrinsic_height())
    n = sn.to_node()
    return n


def sample_nodes(w, n, period, tag):
    """Records the widget's own render node at every frame of its frame clock (a tick callback), for about
    n * period ms, then prints each frame's frame time and flattened nodes (widget coordinates)."""
    frames = []
    t0 = now()
    def tick(widget, clock):
        node = widget_node(widget)
        frames.append((clock.get_frame_time() / 1000.0, now(), node))
        return True
    tid = w.add_tick_callback(tick)
    yield n * period
    w.remove_tick_callback(tid)
    for ft, t, node in frames:
        out = []
        if node is not None:
            flat.walk(node, 0, 0, 1.0, out, [])
        for e in out:
            e.pop('path', None); e.pop('colorf', None)
        ev(tag, round(ft - t0, 1), json.dumps(out))


def t_motion():
    """Transitions, each in a small window of its own (fewer pixels per frame on the software renderer): the state
    is changed through the public API at t0 and every frame's node is recorded with its frame time."""
    def small(widget):
        w2 = Gtk.Window(title='motion'); w2.set_default_size(160, 90)
        b = Gtk.Box(); b.set_margin_top(20); b.set_margin_start(20); b.set_halign(Gtk.Align.START); b.set_valign(Gtk.Align.START)
        b.append(widget); w2.set_child(b); w2.present()
        return w2
    cases = []
    s2 = Gtk.Switch(); cases.append(('switch_on', s2, lambda: s2.set_active(True)))
    s3 = Gtk.Switch(); s3.set_active(True); cases.append(('switch_off', s3, lambda: s3.set_active(False)))
    c2 = Gtk.CheckButton(); cases.append(('check_on', c2, lambda: c2.set_active(True)))
    e2 = Gtk.Expander(label='E'); e2.set_child(Gtk.Label(label='x')); cases.append(('expander_open', e2, lambda: e2.set_expanded(True)))
    b2 = Gtk.Button(label='B'); cases.append(('button_hover_in', b2, lambda: b2.set_state_flags(F.PRELIGHT, False)))
    b3 = Gtk.Button(label='B'); b3.set_state_flags(F.PRELIGHT, False); cases.append(('button_hover_out', b3, lambda: b3.unset_state_flags(F.PRELIGHT)))
    b4 = Gtk.Button(label='B'); b4.set_state_flags(F.PRELIGHT, False); cases.append(('button_press', b4, lambda: b4.set_state_flags(F.ACTIVE, False)))
    r2 = Gtk.ListBox(); r2.append(Gtk.Label(label='Row')); cases.append(('row_hover_in', r2, lambda: r2.get_row_at_index(0).set_state_flags(F.PRELIGHT, False)))
    sp2 = Adw.Spinner(); sp2.set_size_request(32, 32); cases.append(('spinner', sp2, lambda: None))
    for name, widget, change in cases:
        w2 = small(widget)
        yield 900
        frames = []
        def tick(wd, clock, frames=frames):
            frames.append((clock.get_frame_time() / 1000.0, widget_node(wd)))
            return True
        tid = widget.add_tick_callback(tick)
        yield 50
        t0 = now(); change()
        yield 1500 if name != 'spinner' else 3000
        widget.remove_tick_callback(tid)
        for ft, node in frames:
            out = []
            if node is not None:
                flat.walk(node, 0, 0, 1.0, out, [])
            for e in out:
                e.pop('path', None); e.pop('colorf', None)
            ev('motion', name, round(ft - t0, 1), json.dumps(out))
        w2.destroy()
        yield 200


TABLE = {'tooltip': t_tooltip, 'tooltip_long': t_tooltip_long, 'caret': t_caret, 'focus': t_focus,
         'longpress': t_longpress, 'context': t_context, 'scroll': t_scroll, 'spin': t_spin, 'dropdown': t_dropdown,
         'list': t_list, 'menu': t_menu, 'mnemonic': t_mnemonic, 'motion': t_motion}
names = list(TABLE) if TESTS == ['all'] else TESTS


def driver():
    gens = [t_setup()] + [TABLE[n]() for n in names]
    labels = ['setup'] + list(names)
    def step():
        while gens:
            try:
                ms = next(gens[0])
                GLib.timeout_add(max(1, int(ms)), step)
                return False
            except StopIteration:
                log('test done', labels[0], now())
                gens.pop(0); labels.pop(0)
                if gens:
                    log('test start', labels[0], now())
            except Exception as ex:
                import traceback
                log('TEST ERROR', labels[0], ex); traceback.print_exc(); gens.pop(0); labels.pop(0)
        loop.quit()
        return False
    GLib.timeout_add(1000, step)


loop = GLib.MainLoop()
driver()
loop.run()
log('done')
