"""A stand-in for the desktop portal's Settings interface (org.freedesktop.portal.Settings, version 2, as the
portal's public documentation specifies it), in a private D-Bus session of its own: it answers ReadAll, Read and
ReadOne from a table and emits SettingChanged when org.nativetheme.FakePortal.Set changes a value. It lets the
probe hand libadwaita an accent colour no GNOME setting can name, to read how libadwaita takes it (P5's custom
accent). Every call is logged with its arguments.

usage: fakeportal.py LOGFILE R G B    (the accent colour at start, each 0 to 1)
"""
import sys, fnmatch
from gi.repository import Gio, GLib

XML = '''<node>
  <interface name="org.freedesktop.portal.Settings">
    <method name="ReadAll"><arg type="as" direction="in"/><arg type="a{sa{sv}}" direction="out"/></method>
    <method name="Read"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
    <method name="ReadOne"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
    <signal name="SettingChanged"><arg type="s"/><arg type="s"/><arg type="v"/></signal>
    <property name="version" type="u" access="read"/>
  </interface>
  <interface name="org.nativetheme.FakePortal">
    <method name="Set"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="in"/></method>
  </interface>
</node>'''
PATH = '/org/freedesktop/portal/desktop'
log = open(sys.argv[1], 'w', buffering=1)
r, g, b = (float(x) for x in sys.argv[2:5])
TABLE = {'org.freedesktop.appearance': {
    'color-scheme': GLib.Variant('u', 0),
    'accent-color': GLib.Variant('(ddd)', (r, g, b)),
    'contrast': GLib.Variant('u', 0),
    'reduced-motion': GLib.Variant('u', 0),
}}
node = Gio.DBusNodeInfo.new_for_xml(XML)
conn = [None]


def method(c, sender, path, iface, name, params, inv):
    args = params.unpack()
    log.write('call %s.%s %r from %s\n' % (iface, name, args, sender))
    if iface == 'org.nativetheme.FakePortal' and name == 'Set':
        ns, key, val = params.get_child_value(0).get_string(), params.get_child_value(1).get_string(), \
            params.get_child_value(2).get_variant()
        TABLE.setdefault(ns, {})[key] = val
        c.emit_signal(None, PATH, 'org.freedesktop.portal.Settings', 'SettingChanged',
                      GLib.Variant('(ssv)', (ns, key, val)))
        inv.return_value(None)
        return
    if name == 'ReadAll':
        pats = args[0]
        res = {}
        for ns, kv in TABLE.items():
            if not pats or any(fnmatch.fnmatchcase(ns, p) for p in pats):
                res[ns] = kv
        inv.return_value(GLib.Variant.new_tuple(GLib.Variant('a{sa{sv}}', {}) if not res else
                                                build(res)))
        return
    ns, key = args
    if ns in TABLE and key in TABLE[ns]:
        v = TABLE[ns][key]
        inv.return_value(GLib.Variant.new_tuple(GLib.Variant('v', GLib.Variant('v', v)) if name == 'Read'
                                                else GLib.Variant('v', v)))
    else:
        inv.return_dbus_error('org.freedesktop.portal.Error.NotFound', 'Requested setting not found')


def build(res):
    b = GLib.VariantBuilder.new(GLib.VariantType.new('a{sa{sv}}'))
    for ns, kv in res.items():
        inner = GLib.VariantBuilder.new(GLib.VariantType.new('a{sv}'))
        for k, v in kv.items():
            inner.add_value(GLib.Variant.new_dict_entry(GLib.Variant('s', k), GLib.Variant('v', v)))
        b.add_value(GLib.Variant.new_dict_entry(GLib.Variant('s', ns), inner.end()))
    return b.end()


def prop(c, sender, path, iface, name):
    log.write('get %s.%s from %s\n' % (iface, name, sender))
    return GLib.Variant('u', 2) if name == 'version' else None


def acquired(c, name):
    log.write('owned %s\n' % name)


def on_bus(c, name):
    conn[0] = c
    for iface in node.interfaces:
        c.register_object(PATH, iface, method, prop, None)


Gio.bus_own_name(Gio.BusType.SESSION, 'org.freedesktop.portal.Desktop', Gio.BusNameOwnerFlags.NONE, on_bus, acquired,
                 lambda c, n: log.write('lost %s\n' % n))
GLib.MainLoop().run()
