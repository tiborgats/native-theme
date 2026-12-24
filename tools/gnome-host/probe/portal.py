"""The desktop portal's settings as an application reads them: org.freedesktop.portal.Settings.ReadAll over every
namespace, and the interface's version. usage: portal.py OUTFILE"""
import sys, json
from gi.repository import Gio, GLib

out = open(sys.argv[1], 'w')
bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
try:
    r = bus.call_sync('org.freedesktop.portal.Desktop', '/org/freedesktop/portal/desktop', 'org.freedesktop.DBus.Properties',
                      'Get', GLib.Variant('(ss)', ('org.freedesktop.portal.Settings', 'version')), None,
                      Gio.DBusCallFlags.NONE, 20000, None)
    out.write('version %s\n' % r.unpack()[0])
    r = bus.call_sync('org.freedesktop.portal.Desktop', '/org/freedesktop/portal/desktop', 'org.freedesktop.portal.Settings',
                      'ReadAll', GLib.Variant('(as)', ([],)), None, Gio.DBusCallFlags.NONE, 20000, None)
    (all_,) = r.unpack()
    for ns in sorted(all_):
        for k in sorted(all_[ns]):
            out.write('%s %s %s\n' % (ns, k, json.dumps(all_[ns][k], default=str)))
except Exception as ex:
    out.write('ERROR %s\n' % ex)
out.close()
