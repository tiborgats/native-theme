"""Does GTK's text follow the gtk-xft-* settings? For each setting set, the Pango context's font options of a label and
whether a rendered label's pixels hold colour fringes (subpixel) . usage: fontopts.py OUTFILE
FONTOPTS_SHOT=1 (in a GNOME Shell session) counts the shell's screenshot of the window too (shellio.py)."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *
gi.require_version('PangoCairo', '1.0')
from gi.repository import PangoCairo
OUT = sys.argv[1]
TITLE = 'nt-fontopts'
SHOT = os.environ.get('FONTOPTS_SHOT') == '1'
if SHOT:
    import shellio


def count(png):
    """(grey, coloured): the PNG's pixels darker than 240 with no channel 12 or more from the others, and those
    with a channel spread over 12 (colour fringes of subpixel text), read through Gdk.TextureDownloader."""
    tex = Gdk.Texture.new_from_filename(png)
    dl = Gdk.TextureDownloader.new(tex)
    dl.set_format(Gdk.MemoryFormat.R8G8B8A8)
    data, stride = dl.download_bytes()
    buf = data.get_data()
    grey = fringe = 0
    for y in range(tex.get_height()):
        row = y * stride
        for x in range(tex.get_width()):
            i = row + 4 * x
            r_, g_, b_ = buf[i], buf[i + 1], buf[i + 2]
            if max(r_, g_, b_) - min(r_, g_, b_) > 12:
                fringe += 1
            elif r_ < 240:
                grey += 1
    return grey, fringe

setup('light', 1.0, extra={'gtk-enable-animations': False})
s = Gtk.Settings.get_default()
o = open(OUT, 'w')
win = Gtk.Window(title=TITLE); lab = Gtk.Label(label='Hamburgefonstiv 0123'); win.set_child(lab); win.present()
cases = [
    ('gnome-default', {}),
    ('rgba-rgb', {'gtk-xft-rgba': 'rgb'}),
    ('hint-full', {'gtk-xft-hintstyle': 'hintfull'}),
    ('antialias-off', {'gtk-xft-antialias': 0}),
    ('rendering-manual+rgb', {'gtk-font-rendering': Gtk.FontRendering.MANUAL, 'gtk-xft-rgba': 'rgb'}),
    ('rendering-manual+hintfull', {'gtk-font-rendering': Gtk.FontRendering.MANUAL, 'gtk-xft-hintstyle': 'hintfull', 'gtk-xft-rgba': 'none'}),
]
o.write('gtk-font-rendering default %r\n' % s.get_property('gtk-font-rendering'))
saved = {}
def mk(name, props):
    def f():
        for k, v in props.items():
            saved.setdefault(k, s.get_property(k)); s.set_property(k, v)
    def g():
        fo = PangoCairo.context_get_font_options(lab.get_pango_context())
        base = os.path.join(os.path.dirname(OUT), 'fontopts_' + name)
        save_node(win, base)
        grey, fringe = count(base + '.png')
        if SHOT:
            shot = shellio.shot_window(TITLE, base + '.screen.png')
            log('shot', name, shot)
            if os.path.exists(base + '.screen.png'):
                sg, sf = count(base + '.screen.png')
                o.write('%s: the shell\'s screenshot: text pixels grey %d coloured %d\n' % (name, sg, sf))
            else:
                o.write('%s: the shell\'s screenshot failed: %r\n' % (name, shot))
        o.write('%s: props %r -> antialias %s hint_style %s hint_metrics %s subpixel %s; text pixels grey %d coloured %d\n' % (
            name, props, fo.get_antialias() if fo else None, fo.get_hint_style() if fo else None,
            fo.get_hint_metrics() if fo else None, fo.get_subpixel_order() if fo else None, grey, fringe))
        for k, v in saved.items():
            s.set_property(k, v)
        saved.clear()
    return f, g
r = Runner(wait=700)
for n, p in cases:
    f, g = mk(n, p); r.add(f); r.add(g)
r.run(); o.close()
