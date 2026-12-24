"""P1, the window frame as GNOME Shell composites it (probe-passes.md P1): Adw.Window with an Adw.HeaderBar active,
inactive (another window focused), maximized, tiled left and full screen; a GtkWindow with GTK's default title bar;
an AdwDialog floating and as a bottom sheet; the caption buttons at rest, hovered and pressed (real pointer input
through the shell), and with GNOME's default layout and with all three buttons.

Per case and state: <case>__<state>.nodes.txt (the window's render nodes, Gtk.WidgetPaintable), .png (rendered by
the window's renderer over the node's whole bounds), .tree.json (widget tree, bounds, colours, fonts, state flags),
.shell.json (the shell's window list: frame and buffer rectangles, focus, maximized, full screen), and the shell's
screenshots of the window's buffer rectangle over a solid white and a solid black desktop (.on_white.png,
.on_black.png): from the pair, a pixel's alpha and colour as composited (alpha.py). Black box only.

usage: frame.py OUTDIR SCHEME   (the session sets high contrast and the monitor's scale)
"""
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ.setdefault('PROBE_RENDER_BOUNDS', 'node')
from common import *
import shellio as sh

OUT, SCHEME = sys.argv[1], sys.argv[2]
os.makedirs(OUT, exist_ok=True)
settings, sm = setup(SCHEME, 1.0, extra={'gtk-cursor-blink': False, 'gtk-enable-animations': False})
F = Gtk.StateFlags
log('shell', sh.available())
FAR = [0, 0]


def park():
    sh.pointer(*FAR)


def find_class(root, cls, kind=Gtk.Button):
    stack = [root]
    while stack:
        c = stack.pop()
        if isinstance(c, kind) and cls in c.get_css_classes():
            return c
        ch = c.get_first_child()
        while ch is not None:
            stack.append(ch)
            ch = ch.get_next_sibling()
    return None


def headerbar_window(title):
    w = Adw.Window(title=title)
    tv = Adw.ToolbarView(); hb = Adw.HeaderBar()
    hb.set_title_widget(Adw.WindowTitle(title='Files', subtitle='Home'))
    hb.pack_start(Gtk.Button(icon_name='go-previous-symbolic')); hb.pack_end(Gtk.MenuButton(icon_name='open-menu-symbolic'))
    tv.add_top_bar(hb); tv.set_content(Gtk.Label(label='Content')); w.set_content(tv)
    w.set_default_size(560, 360)
    return w


def show(w, title):
    watch_input(w, title)
    w.present()
    yield 1200
    log('activate', title, sh.activate(title))
    yield 800


def dump(case, state, win, title, shots=True):
    base = os.path.join(OUT, '%s__%s' % (case, state))
    save_node(win, base)
    json.dump({'case': case, 'state': state, 'window': tree(win, win), 'scale_factor': win.get_scale_factor(),
               'surface_scale': win.get_surface().get_scale() if win.get_surface() else None,
               'surface_transform': list(win.get_surface_transform()), 'active': win.is_active(),
               'maximized': win.is_maximized(), 'fullscreen': win.is_fullscreen()},
              open(base + '.tree.json', 'w'), indent=1)
    ov = sh.no_overview()
    log('overview', case, state, ov)
    if ov[0]:
        yield 1000
    info = sh.windows()
    info['overview_before'] = ov[0]
    json.dump(info, open(base + '.shell.json', 'w'), indent=1)
    if shots:
        for name, colour in (('on_white', '#ffffff'), ('on_black', '#000000')):
            sh.set_background(colour)
            yield 1000
            log('shot', case, state, name, sh.shot_window(title, base + '.' + name + '.png'))
    log('dumped', case, state)


def caption_states(case, win, title):
    close = find_class(win, 'close')
    if close is None:
        log('no close button', case)
        return
    p = sh.widget_on_stage(close, win, title)
    ok, b = close.compute_bounds(win)
    log('close button', case, 'stage', p, 'bounds', [b.get_x(), b.get_y(), b.get_width(), b.get_height()] if ok else None)
    if p is None:
        return
    if sh.PRIMARY[0] is None:
        log('primary button', sh.calibrate_primary(close, win, title))
    sh.pointer(*p)
    yield 900
    log('close state hover', flags_str(close.get_state_flags()))
    yield from dump(case, 'close_hover', win, title)
    sh.button(sh.primary(), True)
    yield 600
    log('close state pressed', flags_str(close.get_state_flags()))
    yield from dump(case, 'close_pressed', win, title)
    park()
    yield 300
    sh.button(sh.primary(), False)
    yield 500


def c_adw_window():
    t = 'nt-frame-adw'
    w = headerbar_window(t)
    yield from show(w, t)
    yield from dump('adw_window', 'active', w, t)
    yield from caption_states('adw_window', w, t)
    o = Gtk.Window(title='nt-frame-other'); o.set_default_size(200, 120); o.set_child(Gtk.Label(label='other'))
    yield from show(o, 'nt-frame-other')
    yield from dump('adw_window', 'inactive', w, t)
    o.destroy()
    yield 600
    sh.activate(t)
    yield 600
    w.maximize()
    yield 1500
    yield from dump('adw_window', 'maximized', w, t)
    w.unmaximize()
    yield 1500
    sh.activate(t)
    yield 500
    sh.combo(sh.keyval('Super_L'), sh.keyval('Left'))
    yield 1500
    yield from dump('adw_window', 'tiled_left', w, t)
    sh.combo(sh.keyval('Super_L'), sh.keyval('Down'))
    yield 1200
    w.fullscreen()
    yield 1500
    yield from dump('adw_window', 'fullscreen', w, t)
    w.unfullscreen()
    yield 800
    w.destroy()
    yield 600


def c_adw_window_all_buttons():
    old = settings.get_property('gtk-decoration-layout')
    settings.set_property('gtk-decoration-layout', 'appmenu:minimize,maximize,close')
    t = 'nt-frame-adw-all'
    w = headerbar_window(t)
    yield from show(w, t)
    yield from dump('adw_window_all_buttons', 'active', w, t)
    for cls in ('minimize', 'maximize'):
        b = find_class(w, cls)
        p = sh.widget_on_stage(b, w, t) if b is not None else None
        log('caption button', cls, 'stage', p)
        if p is not None:
            sh.pointer(*p)
            yield 900
            yield from dump('adw_window_all_buttons', cls + '_hover', w, t)
            park()
            yield 400
    o = Gtk.Window(title='nt-frame-other2'); o.set_default_size(200, 120); o.set_child(Gtk.Label(label='other'))
    yield from show(o, 'nt-frame-other2')
    yield from dump('adw_window_all_buttons', 'inactive', w, t)
    o.destroy()
    w.destroy()
    settings.set_property('gtk-decoration-layout', old)
    yield 600


def c_gtk_window():
    t = 'nt-frame-gtk'
    w = Gtk.Window(title=t); w.set_default_size(560, 360); w.set_child(Gtk.Label(label='Content'))
    yield from show(w, t)
    yield from dump('gtk_window', 'active', w, t)
    yield from caption_states('gtk_window', w, t)
    o = Gtk.Window(title='nt-frame-other3'); o.set_default_size(200, 120); o.set_child(Gtk.Label(label='other'))
    yield from show(o, 'nt-frame-other3')
    yield from dump('gtk_window', 'inactive', w, t)
    o.destroy()
    w.destroy()
    yield 600


def c_dialog(case, width, mode):
    t = 'nt-frame-' + case
    w = headerbar_window(t); w.set_default_size(width, 640)
    yield from show(w, t)
    d = Adw.Dialog(title='Preferences'); d.set_content_width(360); d.set_content_height(200)
    dtv = Adw.ToolbarView(); dtv.add_top_bar(Adw.HeaderBar()); dtv.set_content(Gtk.Label(label='Dialog content'))
    d.set_child(dtv)
    try:
        d.set_presentation_mode(mode)
    except Exception as ex:
        log('presentation mode not set', case, ex)
    d.present(w)
    yield 1500
    log('dialog', case, 'presentation', d.get_presentation_mode() if hasattr(d, 'get_presentation_mode') else None)
    yield from dump(case, 'open', w, t)
    d.force_close()
    w.destroy()
    yield 600


CASES = [c_adw_window, c_adw_window_all_buttons, c_gtk_window,
         lambda: c_dialog('adw_dialog_floating', 900, Adw.DialogPresentationMode.FLOATING),
         lambda: c_dialog('adw_dialog_bottom_sheet', 360, Adw.DialogPresentationMode.BOTTOM_SHEET)]


def start():
    info = sh.windows()
    FAR[0], FAR[1] = sh.park_point()
    log('stage', json.dumps(info), 'park', FAR)
    park()
    sh.set_background('#ffffff')
    yield 800
    log('screen', sh.shot_screen(os.path.join(OUT, 'screen_start.png')))


def driver():
    gens = [start()] + [c() for c in CASES]
    def step():
        while gens:
            try:
                ms = next(gens[0])
                GLib.timeout_add(max(1, int(ms)), step)
                return False
            except StopIteration:
                gens.pop(0)
            except Exception as ex:
                import traceback
                log('CASE ERROR', ex); traceback.print_exc(); gens.pop(0)
        loop.quit()
        return False
    GLib.timeout_add(500, step)


loop = GLib.MainLoop()
driver()
loop.run()
log('done')
