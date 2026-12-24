"""Mutter's monitor configuration through its public D-Bus interface org.gnome.Mutter.DisplayConfig.

usage: display.py show                -> the current state as JSON (monitors, modes, supported scales, logical monitors)
       display.py scale WANT [OUT]    -> applies, temporarily, the supported scale of the current mode nearest to
                                         WANT to the one logical monitor, prints what was asked, chosen and then
                                         reported; exit 2 when the nearest supported scale differs from WANT by more
                                         than 0.01 (the scale is then still applied and reported)
"""
import json, sys, time
from gi.repository import Gio, GLib

BUS = Gio.bus_get_sync(Gio.BusType.SESSION, None)


def call(method, args=None, sig=None):
    v = GLib.Variant(sig, args) if sig else None
    r = BUS.call_sync('org.gnome.Mutter.DisplayConfig', '/org/gnome/Mutter/DisplayConfig',
                      'org.gnome.Mutter.DisplayConfig', method, v, None, Gio.DBusCallFlags.NONE, 20000, None)
    return r.unpack()


def state():
    serial, monitors, logical, props = call('GetCurrentState')
    mons = []
    for (spec, modes, mprops) in monitors:
        ms = []
        for (mid, w, h, refresh, pref, scales, mp) in modes:
            ms.append({'id': mid, 'size': [w, h], 'refresh': refresh, 'preferred_scale': pref,
                       'supported_scales': list(scales), 'current': bool(mp.get('is-current', False)),
                       'preferred': bool(mp.get('is-preferred', False))})
        mons.append({'connector': spec[0], 'vendor': spec[1], 'product': spec[2], 'serial': spec[3], 'modes': ms,
                     'properties': {k: str(v) for k, v in mprops.items()}})
    logi = [{'x': x, 'y': y, 'scale': s, 'transform': t, 'primary': p, 'monitors': [m[0] for m in ml],
             'properties': {k: str(v) for k, v in lp.items()}} for (x, y, s, t, p, ml, lp) in logical]
    return {'serial': serial, 'monitors': mons, 'logical_monitors': logi,
            'properties': {k: str(v) for k, v in props.items()}}


def main():
    if sys.argv[1] == 'show':
        print(json.dumps(state(), indent=1))
        return 0
    want = float(sys.argv[2])
    st = state()
    mon = st['monitors'][0]
    mode = next(m for m in mon['modes'] if m['current'])
    chosen = min(mode['supported_scales'], key=lambda s: abs(s - want))
    lm = st['logical_monitors'][0]
    args = (st['serial'], 1, [(0, 0, chosen, lm['transform'], True, [(mon['connector'], mode['id'], {})])], {})
    call('ApplyMonitorsConfig', args, '(uua(iiduba(ssa{sv}))a{sv})')
    time.sleep(1.5)
    after = state()
    res = {'asked': want, 'chosen': chosen, 'mode': mode['id'], 'supported_scales': mode['supported_scales'],
           'reported_scale': after['logical_monitors'][0]['scale'], 'after': after}
    out = json.dumps(res, indent=1)
    print(out)
    if len(sys.argv) > 3:
        open(sys.argv[3], 'w').write(out + '\n')
    return 0 if abs(chosen - want) <= 0.01 else 2


if __name__ == '__main__':
    sys.exit(main())
