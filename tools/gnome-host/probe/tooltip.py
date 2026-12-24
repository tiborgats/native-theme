"""P2, the tooltip as GNOME Shell composites it (probe-passes.md P2): the short and the long tooltip of interact.py,
shown by real pointer input through the shell.

Per tooltip: tooltip_<name>.nodes.txt and .png (the tooltip surface's own render nodes, rendered over the node's
whole bounds), .tree.json, .shell.json (the shell's window list, the tooltip's popup surface included where the
shell lists it), and the shell's screenshots of the stage area round the button over a solid white and a solid
black desktop (.on_white.png, .on_black.png; the area in the log), for the corner radius and shadow with alpha.

usage: tooltip.py OUTDIR SCHEME
"""
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ.setdefault('PROBE_RENDER_BOUNDS', 'node')
from common import *
import shellio as sh

OUT, SCHEME = sys.argv[1], sys.argv[2]
os.makedirs(OUT, exist_ok=True)
settings, sm = setup(SCHEME, 1.0, extra={'gtk-cursor-blink': False})
log('shell', sh.available())
TITLE = 'nt-tooltip'
win = Gtk.Window(title=TITLE); win.set_default_size(900, 420)
fx = Gtk.Fixed(); win.set_child(fx)
long_tip = ('A tooltip with a long text that goes on and on, so that GTK has to wrap it at its greatest width '
            'and the width can be read from the window it shows.')
b1 = Gtk.Button(label='Tip one', tooltip_text='First tooltip'); fx.put(b1, 40, 40)
b3 = Gtk.Button(label='Long tip', tooltip_text=long_tip); fx.put(b3, 280, 40)
FAR = [0, 0]
watch_input(win, 'window')
for _n, _b in (('short', b1), ('long', b3)):
    _b.connect('query-tooltip', lambda w, x, y, kb, tip, n=_n: (log('query_tooltip', n, x, y, kb,
                                                                    '%.1f' % (GLib.get_monotonic_time() / 1000.0)), False)[1])


def natives(root):
    out = []
    stack = [root]
    while stack:
        c = stack.pop()
        if c is not root and isinstance(c, Gtk.Native):
            out.append(c)
        ch = c.get_first_child()
        while ch is not None:
            stack.append(ch)
            ch = ch.get_next_sibling()
    return out


def one(name, button):
    sh.pointer(*FAR)
    yield 1200
    log('overview', name, sh.no_overview())
    yield 600
    p = sh.widget_on_stage(button, win, TITLE)
    log('pointer', name, p)
    sh.pointer(*p)
    yield 1800
    alln = natives(win)
    log('natives', name, [(type(n).__name__, n.get_css_name(), n.get_mapped(), n.get_width(), n.get_height()) for n in alln],
        'toplevels', [type(t).__name__ for t in Gtk.Window.list_toplevels()])
    tips = [n for n in alln if n.get_mapped()]
    base = os.path.join(OUT, 'tooltip_%s' % name)
    for i, n in enumerate(tips):
        b = base if i == 0 else base + '_%d' % i
        save_node(n, b)
        json.dump({'tooltip': tree(n, n), 'surface_transform': list(n.get_surface_transform()),
                   'surface_size': [n.get_surface().get_width(), n.get_surface().get_height()] if n.get_surface() else None},
                  open(b + '.tree.json', 'w'), indent=1)
    info = sh.windows()
    info['overview'] = sh.no_overview()
    json.dump(info, open(base + '.shell.json', 'w'), indent=1)
    o = sh.origin(win, TITLE)
    ok, bb = button.compute_bounds(win)
    x = int(o[0] + (bb.get_x() - 60) * o[2]); y = int(o[1] + (bb.get_y() - 20) * o[2])
    area = [max(0, x), max(0, y), int(760 * o[2]), int(360 * o[2])]
    log('area', name, area)
    for tag, colour in (('on_white', '#ffffff'), ('on_black', '#000000')):
        sh.set_background(colour)
        yield 900
        log('shot', name, tag, sh.shot_area(area[0], area[1], area[2], area[3], base + '.' + tag + '.png'),
            'still shown', [n.get_mapped() for n in tips])
    sh.set_background('#ffffff')
    log('dumped', name)


def start():
    win.present()
    yield 1200
    log('activate', sh.activate(TITLE))
    info = sh.windows()
    FAR[0], FAR[1] = sh.park_point()
    log('stage', json.dumps(info), 'park', FAR)
    yield 600


def driver():
    gens = [start(), one('short', b1), one('long', b3)]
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
