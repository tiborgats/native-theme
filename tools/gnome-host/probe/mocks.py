"""The system bus's stand-ins for the session passes (passes.sh): lists the names on the bus and gives python-dbusmock's
logind template a seat and an active session c1 for uid 0 (XDG_SESSION_ID=c1 in the session), through the template's
own org.freedesktop.DBus.Mock methods. Prints each answer or error. usage: mocks.py"""
from gi.repository import Gio, GLib

bus = Gio.bus_get_sync(Gio.BusType.SYSTEM, None)


def call(dest, path, iface, method, sig=None, args=None):
    try:
        r = bus.call_sync(dest, path, iface, method, GLib.Variant(sig, args) if sig else None, None,
                          Gio.DBusCallFlags.NONE, 10000, None)
        return r.unpack() if r is not None else None
    except Exception as ex:
        return 'ERROR %s' % ex


print('names', call('org.freedesktop.DBus', '/org/freedesktop/DBus', 'org.freedesktop.DBus', 'ListNames'))
print('AddSeat', call('org.freedesktop.login1', '/org/freedesktop/login1', 'org.freedesktop.DBus.Mock', 'AddSeat',
                      '(s)', ('seat0',)))
print('AddSession', call('org.freedesktop.login1', '/org/freedesktop/login1', 'org.freedesktop.DBus.Mock', 'AddSession',
                         '(ssusb)', ('c1', 'seat0', 0, 'root', True)))
print('ListSessions', call('org.freedesktop.login1', '/org/freedesktop/login1', 'org.freedesktop.login1.Manager',
                           'ListSessions'))
