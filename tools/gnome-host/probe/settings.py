"""The public API's answers with no settings forced: every Gtk.Settings property, Adw.StyleManager's properties, the
font options of a widget's Pango context, and the default font. usage: settings.py OUTFILE"""
import sys, os, gi
gi.require_version('Gtk', '4.0'); gi.require_version('Adw', '1'); gi.require_version('PangoCairo', '1.0')
from gi.repository import Gtk, Adw, GLib, Pango, PangoCairo, Gdk
import subprocess
Adw.init()
out = open(sys.argv[1], 'w')
def w(*a):
    out.write(' '.join(str(x) for x in a) + '\n')
w('date', subprocess.run(['date', '+%F %T %Z'], capture_output=True, text=True).stdout.strip())
w('versions gtk %d.%d.%d adw %d.%d.%d' % (Gtk.get_major_version(), Gtk.get_minor_version(), Gtk.get_micro_version(),
  Adw.get_major_version(), Adw.get_minor_version(), Adw.get_micro_version()))
s = Gtk.Settings.get_default()
for p in sorted(Gtk.Settings.list_properties(), key=lambda p: p.name):
    try:
        v = s.get_property(p.name)
    except Exception as ex:
        v = 'ERROR %s' % ex
    w('gtk-settings', p.name, repr(v))
sm = Adw.StyleManager.get_default()
for n in ('color-scheme', 'dark', 'high-contrast', 'system-supports-color-schemes', 'system-supports-accent-colors',
          'accent-color', 'accent-color-rgba', 'document-font-name', 'monospace-font-name', 'reduced-motion'):
    try:
        w('style-manager', n, repr(sm.get_property(n)))
    except Exception as ex:
        w('style-manager', n, 'not a property: %s' % ex)
l = Gtk.Label(label='x')
ctx = l.get_pango_context()
w('pango-context font', ctx.get_font_description().to_string())
try:
    fo = PangoCairo.context_get_font_options(ctx)
    if fo is not None:
        w('pango-context font-options antialias', fo.get_antialias(), 'hint_style', fo.get_hint_style(), 'hint_metrics', fo.get_hint_metrics(), 'subpixel', fo.get_subpixel_order())
    else:
        w('pango-context font-options None')
except Exception as ex:
    w('pango-context font-options ERROR', ex)
w('pango-context round-glyph-positions', ctx.get_round_glyph_positions())
d = Gdk.Display.get_default()
w('display', type(d).__name__, 'monitors', d.get_monitors().get_n_items())
m = d.get_monitors().get_item(0)
if m:
    g = m.get_geometry(); w('monitor', g.width, g.height, 'scale', m.get_scale_factor(), 'scale(fractional)', m.get_scale())
out.close()
