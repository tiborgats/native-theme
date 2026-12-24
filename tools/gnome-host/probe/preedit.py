"""P7, the composition (preedit) text of an input method in a GtkEntry (probe-passes.md P7). Keys come through the
shell's virtual keyboard (shellio.py), so they take the session's own input path: GTK's Wayland text input, the
shell's input method, IBus and its engine (the session sets the input source). A second process with
GTK_IM_MODULE=gtk-im-context-simple reads GTK's own composition (Ctrl+Shift+U and hex digits) for comparison.

Per step: preedit_<step>.nodes.txt, .png, .tree.json, .screen.png (the shell's screenshot of the window), and the
entry's committed text in the log (a preedit string is not part of it).

usage: preedit.py OUTDIR SCHEME ibus|simple
"""
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *
import shellio as sh

OUT, SCHEME, MODE = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(OUT, exist_ok=True)
settings, sm = setup(SCHEME, 1.0, extra={'gtk-cursor-blink': False})
log('shell', sh.available(), 'gtk-im-module', settings.get_property('gtk-im-module'),
    'GTK_IM_MODULE', os.environ.get('GTK_IM_MODULE'))
TITLE = 'nt-preedit-' + MODE
win = Gtk.Window(title=TITLE); win.set_default_size(420, 140)
box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL); box.set_margin_top(40); box.set_margin_start(40)
box.set_margin_end(40); box.set_margin_bottom(40)
entry = Gtk.Entry(); entry.set_size_request(320, -1); box.append(entry); win.set_child(box)
K = sh.keyval


def dump(step):
    base = os.path.join(OUT, 'preedit_%s_%s' % (MODE, step))
    save_node(win, base)
    json.dump({'step': step, 'window': tree(win, win)}, open(base + '.tree.json', 'w'), indent=1)
    log('shot', step, sh.shot_window(TITLE, base + '.screen.png'))
    log('dumped', step, 'text', repr(entry.get_text()), 'position', entry.get_position())


def keys(*names):
    for n in names:
        sh.tap(K(n))


def run():
    win.present()
    yield 1200
    log('activate', sh.activate(TITLE))
    yield 600
    entry.grab_focus()
    entry.set_text('Text ')
    entry.set_position(-1)
    yield 800
    log('focus', type(win.get_focus()).__name__ if win.get_focus() else None, 'active', win.is_active())
    dump('rest')
    if MODE == 'ibus':
        keys('g', 'k')
        yield 1000
        dump('gk')
        keys('Hangul')
        yield 600
        keys('g', 'k')
        yield 1000
        dump('hangul_gk')
        sh.combo(K('Shift_L'), K('space'))
        yield 600
        keys('g', 'k')
        yield 1000
        dump('shift_space_gk')
    else:
        sh.combo(K('Control_L'), K('Shift_L'), K('u'))
        yield 600
        keys('e', '9')
        yield 800
        dump('unicode_e9')
        keys('space')
        yield 800
        dump('unicode_committed')
    yield 300


def driver():
    gens = [run()]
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
