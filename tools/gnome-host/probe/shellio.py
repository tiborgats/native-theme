"""Input and screen access in a GNOME Shell session, for the probes: the probe extension's D-Bus object
(tools/gnome-host/shell-extension, /org/nativetheme/Probe on org.gnome.Shell) for the windows' places and for
pointer and key input through Clutter's virtual devices, and the shell's own Screenshot interface (open to any
caller in the shell's unsafe mode, which the extension sets). Mutter's DisplayConfig for the monitor's scale is
tools/gnome-host/probe/display.py.

Stage coordinates are the compositor's; `origin()` maps a GTK window's widget coordinates to them from the
window's buffer rectangle, its surface transform and the ratio of the buffer's stage width to the surface's
width. Every call reports its failure (an exception with the D-Bus error), never a made-up answer.
"""
import json, os, time
import gi
gi.require_version('Gdk', '4.0')
from gi.repository import Gio, GLib, Gdk

BTN_LEFT = 0x110
# The primary button's number for Clutter's virtual pointer: Clutter's own 1 or evdev's BTN_LEFT; which one the
# shell takes is read by calibrate_primary() (run 51627957800: 0x110 did not press a GtkButton).
PRIMARY_CANDIDATES = (1, BTN_LEFT)
PRIMARY = [None]
_bus = [None]
_vdev_time = [0]


def bus():
    if _bus[0] is None:
        _bus[0] = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    return _bus[0]


def call(dest, path, iface, method, sig=None, args=None, timeout=20000):
    v = GLib.Variant(sig, args) if sig else None
    r = bus().call_sync(dest, path, iface, method, v, None, Gio.DBusCallFlags.NONE, timeout, None)
    return r.unpack() if r is not None else None


def probe(method, sig=None, args=None, timeout=20000):
    return call('org.gnome.Shell', '/org/nativetheme/Probe', 'org.nativetheme.Probe', method, sig, args, timeout)


def available():
    try:
        return probe('Ping', timeout=3000)[0]
    except Exception:
        return None


def eval_js(code):
    """The extension runs `code` as a function body with Main, Meta, Clutter, Shell, St and global in scope and
    returns JSON.stringify of its result (or 'ERROR ...')."""
    return probe('Run', '(s)', (code,))[0]


def windows():
    return json.loads(probe('Windows')[0])


def no_overview():
    """Hides the shell's overview where it shows (the window previews then stand in for the windows): (shown
    before, shown after), as the shell reports them."""
    r = eval_js('const b = Main.overview.visible; if (b) Main.overview.hide(); return [b, Main.overview.visible];')
    try:
        b, a = json.loads(r)
    except Exception:
        return (None, r)
    return (b, a)


def park_point():
    """A pointer place away from the stage's edges and corners (the shell reacts to its edges), in its
    bottom-right part."""
    st = windows()['stage']
    return st[2] - 40, st[3] - 40


def find(title, timeout=5.0):
    end = time.monotonic() + timeout
    while True:
        for w in windows().get('windows', []):
            if w.get('title') == title:
                return w
        if time.monotonic() > end:
            return None
        time.sleep(0.1)


def activate(title):
    return probe('Activate', '(s)', (title,))[0]


def pointer(x, y):
    probe('Pointer', '(dd)', (float(x), float(y)))


def button(code, pressed):
    probe('Button', '(ub)', (int(code), bool(pressed)))


def key(keyval, pressed):
    probe('Key', '(ub)', (int(keyval), bool(pressed)))


def pump(ms):
    """Runs the default main context for ms milliseconds, so GTK takes the input sent meanwhile."""
    ctx = GLib.MainContext.default()
    end = time.monotonic() + ms / 1000.0
    while time.monotonic() < end:
        while ctx.pending():
            ctx.iteration(False)
        time.sleep(0.005)


def calibrate_primary(widget, win, title):
    """Presses each candidate number on widget and keeps the first that sets its ACTIVE state, releasing each
    press away from the widget (so a button is not clicked); returns (the number or None, what was seen per
    candidate)."""
    from gi.repository import Gtk
    seen = []
    p = widget_on_stage(widget, win, title)
    if p is None:
        return None, ['the window is not listed']
    pointer(*p)
    pump(400)
    for code in PRIMARY_CANDIDATES:
        button(code, True)
        pump(400)
        active = bool(widget.get_state_flags() & Gtk.StateFlags.ACTIVE)
        pointer(*park_point())
        pump(200)
        button(code, False)
        pump(300)
        pointer(*p)
        pump(300)
        seen.append((code, active))
        if active:
            PRIMARY[0] = code
            return code, seen
    return None, seen


def primary():
    return PRIMARY[0] if PRIMARY[0] is not None else BTN_LEFT


def tap(keyval):
    key(keyval, True)
    key(keyval, False)


def combo(*keyvals):
    for k in keyvals:
        key(k, True)
    for k in reversed(keyvals):
        key(k, False)


def keyval(name):
    k = Gdk.keyval_from_name(name)
    if k == 0 or k == 0xffffff:
        raise ValueError('no keyval named %r' % name)
    return k


def type_text(s):
    for ch in s:
        tap(Gdk.unicode_to_keyval(ord(ch)))


def shot_area(x, y, w, h, path):
    """The shell's screenshot of a stage rectangle into path (PNG, made absolute: the shell resolves a relative
    one against its own folder): (success, the file written), or (False, 'ERROR ...') with the D-Bus error."""
    try:
        return call('org.gnome.Shell.Screenshot', '/org/gnome/Shell/Screenshot', 'org.gnome.Shell.Screenshot',
                    'ScreenshotArea', '(iiiibs)', (int(x), int(y), int(w), int(h), False, os.path.abspath(path)))
    except Exception as ex:
        return (False, 'ERROR %s' % ex)


def shot_screen(path):
    try:
        return call('org.gnome.Shell.Screenshot', '/org/gnome/Shell/Screenshot', 'org.gnome.Shell.Screenshot',
                    'Screenshot', '(bbs)', (False, False, os.path.abspath(path)))
    except Exception as ex:
        return (False, 'ERROR %s' % ex)


def set_background(hexcolor):
    """The desktop's background as one solid colour (no picture), light and dark styles alike."""
    s = Gio.Settings.new('org.gnome.desktop.background')
    s.set_string('picture-uri', '')
    s.set_string('picture-uri-dark', '')
    s.set_string('picture-options', 'none')
    s.set_string('color-shading-type', 'solid')
    s.set_string('primary-color', hexcolor)
    s.set_string('secondary-color', hexcolor)
    Gio.Settings.sync()


def origin(win, title):
    """(x, y, k): the stage position of the window widget's (0, 0) and the stage units per widget px, or None
    when the shell does not list the window."""
    w = find(title)
    if w is None:
        return None
    bx, by, bw, bh = w['buffer']
    surf = win.get_surface()
    sw = surf.get_width() if surf is not None else 0
    k = (bw / sw) if sw else 1.0
    tx, ty = win.get_surface_transform()
    return bx + tx * k, by + ty * k, k


def widget_on_stage(widget, win, title, fx=0.5, fy=0.5):
    o = origin(win, title)
    if o is None:
        return None
    ok, b = widget.compute_bounds(win)
    if not ok:
        return None
    return (o[0] + (b.get_x() + b.get_width() * fx) * o[2], o[1] + (b.get_y() + b.get_height() * fy) * o[2])


def shot_window(title, path, margin=0):
    """A screenshot of the window's buffer rectangle (its client-side shadow included) grown by margin, clamped
    to the stage. Returns the rectangle taken, or None when the shell does not list the window."""
    w = find(title)
    if w is None:
        return None
    sx, sy, sw, sh = w['stage']
    x, y, ww, hh = w['buffer']
    x0, y0 = max(0, int(x) - margin), max(0, int(y) - margin)
    x1, y1 = min(sw, int(x + ww) + margin), min(sh, int(y + hh) + margin)
    ok, fn = shot_area(x0, y0, x1 - x0, y1 - y0, path)
    return [x0, y0, x1 - x0, y1 - y0, ok, fn]


class Xdo:
    """The subset of xdotool's commands interact.py uses, done through the shell."""

    def __init__(self):
        self.pos = (0.0, 0.0)

    def __call__(self, *args):
        a = [str(x) for x in args]
        cmd = a[0]
        if cmd == 'mousemove':
            self.pos = (float(a[1]), float(a[2]))
            pointer(*self.pos)
        elif cmd in ('click', 'mousedown', 'mouseup'):
            if a[1] != '1':
                raise ValueError('xdo through the shell: only button 1 is calibrated')
            if cmd in ('click', 'mousedown'):
                button(primary(), True)
            if cmd in ('click', 'mouseup'):
                button(primary(), False)
        elif cmd == 'type':
            type_text(' '.join(a[1:]))
        elif cmd == 'key':
            for k in a[1:]:
                parts = k.split('+')
                combo(*[keyval({'ctrl': 'Control_L', 'shift': 'Shift_L', 'alt': 'Alt_L', 'super': 'Super_L'}.get(p, p))
                        for p in parts])
        elif cmd == 'keydown':
            key(keyval(a[1]), True)
        elif cmd == 'keyup':
            key(keyval(a[1]), False)
        else:
            raise ValueError('xdo through the shell: no command %r' % cmd)
        return ''
