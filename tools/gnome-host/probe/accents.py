"""P5's custom accent, against fakeportal.py: libadwaita's answers (Adw.StyleManager accent-color, accent-color-rgba,
system-supports-accent-colors, dark, high-contrast) and GTK's gtk-interface-reduced-motion after the portal hands it
each value below. The colours are probe inputs (hues 0 to 345 in steps of 15 at HSV saturation 0.75 and value 0.85,
five greys, and the corners of the RGB cube), not values of any platform.

usage: accents.py OUTFILE   (fakeportal.py owns org.freedesktop.portal.Desktop on the session bus)
"""
import sys, colorsys
import gi
gi.require_version('Gtk', '4.0'); gi.require_version('Adw', '1')
from gi.repository import Gtk, Adw, GLib, Gio

out = open(sys.argv[1], 'w', buffering=1)
Adw.init()
sm = Adw.StyleManager.get_default()
gs = Gtk.Settings.get_default()
bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
log = []
sm.connect('notify', lambda o, p: log.append(p.name))


def fake_set(ns, key, v):
    bus.call_sync('org.freedesktop.portal.Desktop', '/org/freedesktop/portal/desktop', 'org.nativetheme.FakePortal',
                  'Set', GLib.Variant('(ssv)', (ns, key, v)), None, Gio.DBusCallFlags.NONE, 5000, None)


def state():
    rm = None
    try:
        rm = gs.get_property('gtk-interface-reduced-motion')
    except Exception as ex:
        rm = 'not a property: %s' % ex
    return 'accent %s rgba %s supports_accent %s supports_schemes %s dark %s hc %s reduced_motion %r notified %s' % (
        sm.get_accent_color(), sm.get_accent_color_rgba().to_string(), sm.get_system_supports_accent_colors(),
        sm.get_system_supports_color_schemes(), sm.get_dark(), sm.get_high_contrast(), rm, ','.join(log))


colours = [colorsys.hsv_to_rgb(h / 360.0, 0.75, 0.85) for h in range(0, 360, 15)]
colours += [(v, v, v) for v in (0.0, 0.25, 0.5, 0.75, 1.0)]
colours += [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), (1.0, 1.0, 0.0), (0.0, 1.0, 1.0), (1.0, 0.0, 1.0)]
steps = [('start', None)]
for c in colours:
    steps.append(('accent %.4f %.4f %.4f' % c, ('org.freedesktop.appearance', 'accent-color', GLib.Variant('(ddd)', c))))
for name, key, val in (('color-scheme 1', 'color-scheme', 1), ('color-scheme 2', 'color-scheme', 2),
                       ('color-scheme 0', 'color-scheme', 0), ('contrast 1', 'contrast', 1),
                       ('contrast 0', 'contrast', 0), ('reduced-motion 1', 'reduced-motion', 1),
                       ('reduced-motion 0', 'reduced-motion', 0)):
    steps.append((name, ('org.freedesktop.appearance', key, GLib.Variant('u', val))))
loop = GLib.MainLoop()


def step():
    if not steps:
        loop.quit()
        return False
    name, s = steps.pop(0)
    if s is not None:
        log.clear()
        try:
            fake_set(*s)
        except Exception as ex:
            out.write('%s: Set failed %s\n' % (name, ex))
    GLib.timeout_add(400, lambda: (out.write('%s -> %s\n' % (name, state())), GLib.timeout_add(10, step), False)[2])
    return False


GLib.timeout_add(800, step)
loop.run()
out.close()
