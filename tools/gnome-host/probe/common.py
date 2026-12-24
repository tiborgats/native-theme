"""Shared set-up for the GNOME black-box probes: GTK 4 and libadwaita through PyGObject.

Black box only: widgets are built and shown through the public API, and what is read back is the public
API's answers (sizes, bounds, colours, settings) and the render nodes and pixels GTK produces. No GTK or
libadwaita source or stylesheet is read.
"""
import gi, json, os, sys, time
gi.require_version('Gtk', '4.0'); gi.require_version('Adw', '1')
from gi.repository import Gtk, Adw, GLib, Gdk, Gsk, Graphene, Gio, Pango

HERE = os.path.dirname(os.path.abspath(__file__))

GNOME_GTK_SETTINGS = {
    # The GTK settings a GNOME session sets from its gsettings (schema defaults, out/gsettings_defaults_run*.txt):
    # font-name, font-hinting 'slight', font-antialiasing 'grayscale', cursor-theme 'Adwaita' 24,
    # wm.preferences button-layout 'appmenu:close', peripherals.mouse double-click 400, drag-threshold 8,
    # cursor-blink-time 1200, cursor-blink-timeout 10, overlay-scrolling true, enable-animations true,
    # gtk-enable-primary-paste false. Which gsetting feeds which GTK setting is GTK's documented GtkSettings
    # property list, not read from any source.
    'gtk-font-name': 'Adwaita Sans 11',
    'gtk-xft-antialias': 1,
    'gtk-xft-hinting': 1,
    'gtk-xft-hintstyle': 'hintslight',
    'gtk-xft-rgba': 'none',
    'gtk-cursor-theme-name': 'Adwaita',
    'gtk-cursor-theme-size': 24,
    'gtk-decoration-layout': 'appmenu:close',
    'gtk-double-click-time': 400,
    'gtk-dnd-drag-threshold': 8,
    'gtk-cursor-blink-time': 1200,
    'gtk-cursor-blink-timeout': 10,
    'gtk-overlay-scrolling': True,
    'gtk-enable-animations': True,
    'gtk-enable-primary-paste': False,
    'gtk-icon-theme-name': 'Adwaita',
}


def log(*a):
    print(*a, flush=True)


SESSION = os.environ.get('PROBE_SESSION_SETTINGS') == '1'


def setup(scheme='light', text_scale=1.0, extra=None):
    """Initialise libadwaita, set GNOME's GTK settings, force the colour scheme. High contrast comes from the
    gsettings key file the runner's case folder holds (org.gnome.desktop.a11y.interface high-contrast); the
    accent from ADW_DEBUG_ACCENT_COLOR in the environment.
    In a GNOME Shell session (PROBE_SESSION_SETTINGS=1) GTK's settings are the session's own (its portal and
    gsettings): only `extra` is set, and the values GTK holds are logged; scheme 'session' leaves the colour scheme
    to the session too."""
    Adw.init()
    s = Gtk.Settings.get_default()
    vals = {} if SESSION else dict(GNOME_GTK_SETTINGS)
    if not SESSION:
        vals['gtk-xft-dpi'] = int(round(96 * 1024 * text_scale))
    if extra:
        vals.update(extra)
    for k, v in vals.items():
        s.set_property(k, v)
    if SESSION:
        vals = dict(vals)
        for k in list(GNOME_GTK_SETTINGS) + ['gtk-xft-dpi', 'gtk-font-rendering', 'gtk-interface-reduced-motion']:
            vals.setdefault(k, None)
    sm = Adw.StyleManager.get_default()
    if scheme != 'session':
        sm.set_color_scheme(Adw.ColorScheme.FORCE_DARK if scheme == 'dark' else Adw.ColorScheme.FORCE_LIGHT)
    log('date', time.strftime('%Y-%m-%d %H:%M:%S %Z'))
    log('versions gtk %d.%d.%d adw %d.%d.%d pygobject %s' % (
        Gtk.get_major_version(), Gtk.get_minor_version(), Gtk.get_micro_version(),
        Adw.get_major_version(), Adw.get_minor_version(), Adw.get_micro_version(), gi.__version__))
    log('style dark=%s hc=%s accent=%s %s scale_env=%s text_scale=%s' % (
        sm.get_dark(), sm.get_high_contrast(), sm.get_accent_color(), sm.get_accent_color_rgba().to_string(),
        os.environ.get('GDK_SCALE', '1'), text_scale))
    for k in sorted(vals):
        try:
            log('setting', k, s.get_property(k))
        except Exception as ex:
            log('setting', k, 'not a property: %s' % ex)
    return s, sm


def watch_input(win, tag):
    """Logs every pointer, button and key event the window receives (capture phase, never consumed): which
    input reached GTK, and where in the window's coordinates."""
    c = Gtk.EventControllerLegacy()
    c.set_propagation_phase(Gtk.PropagationPhase.CAPTURE)
    T = Gdk.EventType

    def on_event(ctl, e):
        t = e.get_event_type()
        if t in (T.MOTION_NOTIFY, T.ENTER_NOTIFY, T.LEAVE_NOTIFY, T.BUTTON_PRESS, T.BUTTON_RELEASE, T.KEY_PRESS,
                 T.KEY_RELEASE):
            ok, x, y = e.get_position()
            extra = ''
            if t in (T.BUTTON_PRESS, T.BUTTON_RELEASE):
                extra = 'button %d' % e.get_button()
            elif t in (T.KEY_PRESS, T.KEY_RELEASE):
                extra = 'keyval %#x' % e.get_keyval()
            log('input', tag, t.value_nick, round(x, 1) if ok else None, round(y, 1) if ok else None, extra,
                '%.1f' % (GLib.get_monotonic_time() / 1000.0))
        return False
    c.connect('event', on_event)
    win.add_controller(c)


def rgba(c):
    if c is None:
        return None
    return '#%02x%02x%02x%02x' % tuple(int(round(max(0, min(1, x)) * 255)) for x in (c.red, c.green, c.blue, c.alpha))


def flags_str(f):
    names = []
    for n in ('ACTIVE', 'PRELIGHT', 'SELECTED', 'INSENSITIVE', 'INCONSISTENT', 'FOCUSED', 'BACKDROP', 'DIR_LTR',
              'DIR_RTL', 'LINK', 'VISITED', 'CHECKED', 'DROP_ACTIVE', 'FOCUS_VISIBLE', 'FOCUS_WITHIN'):
        if f & getattr(Gtk.StateFlags, n):
            names.append(n)
    return '|'.join(names)


def tree(widget, relative_to, depth=0, out=None):
    if out is None:
        out = []
    ok, b = widget.compute_bounds(relative_to)
    e = {
        'depth': depth, 'type': type(widget).__name__, 'css': widget.get_css_name(),
        'classes': list(widget.get_css_classes()),
        'bounds': [round(b.get_x(), 3), round(b.get_y(), 3), round(b.get_width(), 3), round(b.get_height(), 3)] if ok else None,
        'size': [widget.get_width(), widget.get_height()],
        'visible': widget.get_visible() and widget.get_mapped(),
        'color': rgba(widget.get_color()), 'opacity': widget.get_opacity(),
        'state': flags_str(widget.get_state_flags()),
        'margin': [widget.get_margin_top(), widget.get_margin_end(), widget.get_margin_bottom(), widget.get_margin_start()],
    }
    if isinstance(widget, Gtk.Label):
        lay = widget.get_layout()
        ink, logical = lay.get_pixel_extents()
        e['text'] = widget.get_text()
        e['layout_logical'] = [logical.x, logical.y, logical.width, logical.height]
        e['layout_ink'] = [ink.x, ink.y, ink.width, ink.height]
        e['baseline_px'] = lay.get_baseline() / Pango.SCALE
        fd = lay.get_context().get_font_description()
        e['font'] = fd.to_string() if fd else None
    if isinstance(widget, Gtk.Image):
        e['pixel_size'] = widget.get_pixel_size()
        e['icon_name'] = widget.get_icon_name()
    out.append(e)
    c = widget.get_first_child()
    while c is not None:
        tree(c, relative_to, depth + 1, out)
        c = c.get_next_sibling()
    return out


def measure(widget):
    r = {}
    for name, o in (('w', Gtk.Orientation.HORIZONTAL), ('h', Gtk.Orientation.VERTICAL)):
        mn, nat, mb, nb = widget.measure(o, -1)
        r[name] = [mn, nat]
    return r


def snapshot_native(native_widget):
    """The render node of a whole native surface (a window or a popover), in its own coordinates."""
    p = Gtk.WidgetPaintable.new(native_widget)
    w, h = p.get_intrinsic_width(), p.get_intrinsic_height()
    snap = Gtk.Snapshot()
    p.snapshot(snap, w, h)
    return snap.to_node(), w, h


RENDER_SCALE = os.environ.get('PROBE_RENDER_SCALE', '1')
RENDER_BOUNDS = os.environ.get('PROBE_RENDER_BOUNDS', 'widget')


def save_node(native_widget, base):
    """The node file and a PNG of it. PROBE_RENDER_SCALE=surface renders at the surface's own scale (the device
    pixels of a fractional or integer scale; the PNG is then <base>.device.png); PROBE_RENDER_BOUNDS=node renders
    the node's whole bounds (what is drawn outside the widget, a shadow, included), the bounds logged."""
    node, w, h = snapshot_native(native_widget)
    if node is None:
        open(base + '.nodes.txt', 'w').write('(no node)\n')
        return None
    open(base + '.nodes.txt', 'w').write(node.serialize().get_data().decode())
    try:
        renderer = native_widget.get_native().get_renderer()
        rect = Graphene.Rect().init(0, 0, w, h)
        if RENDER_BOUNDS == 'node':
            rect = node.get_bounds()
            log('render bounds', base, rect.get_x(), rect.get_y(), rect.get_width(), rect.get_height())
        scale = 1.0
        if RENDER_SCALE == 'surface':
            surf = native_widget.get_native().get_surface()
            scale = surf.get_scale() if surf is not None else None
            if scale is None:
                log('render scale unknown', base)
                return node
        if scale == 1.0:
            tex = renderer.render_texture(node, rect)
            tex.save_to_png(base + '.png')
        else:
            snap = Gtk.Snapshot()
            snap.scale(scale, scale)
            snap.append_node(node)
            scaled = snap.to_node()
            r2 = Graphene.Rect().init(rect.get_x() * scale, rect.get_y() * scale, rect.get_width() * scale,
                                      rect.get_height() * scale)
            tex = renderer.render_texture(scaled, r2)
            tex.save_to_png(base + '.device.png')
            log('render scale', base, scale, tex.get_width(), tex.get_height())
    except Exception as ex:  # report, never hide
        log('render_texture failed', base, ex)
    return node


class Runner:
    """Runs a list of steps (callables) one after another on the main loop, each after `wait` ms."""

    def __init__(self, wait=700):
        self.steps = []
        self.wait = wait
        self.loop = GLib.MainLoop()

    def add(self, fn, wait=None):
        self.steps.append((fn, self.wait if wait is None else wait))

    def run(self):
        def nxt():
            if not self.steps:
                self.loop.quit()
                return False
            fn, w = self.steps.pop(0)
            try:
                fn()
            except Exception as ex:
                import traceback
                log('STEP ERROR', ex)
                traceback.print_exc()
            GLib.timeout_add(w, nxt)
            return False
        GLib.timeout_add(500, nxt)
        self.loop.run()
