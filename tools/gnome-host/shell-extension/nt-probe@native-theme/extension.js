// The probe extension of tools/gnome-host/passes.sh, loaded only in the GNOME container's headless shell.
// It exports /org/nativetheme/Probe on the shell's own bus name: the windows' places, pointer and key input
// through Clutter's virtual devices, and a function runner; and it sets the shell's unsafe mode, which opens
// org.gnome.Shell.Screenshot to the probes.
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import St from 'gi://St';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as Config from 'resource:///org/gnome/shell/misc/config.js';

const IFACE = `<node>
  <interface name="org.nativetheme.Probe">
    <method name="Ping"><arg type="s" direction="out"/></method>
    <method name="Windows"><arg type="s" direction="out"/></method>
    <method name="Activate"><arg type="s" direction="in"/><arg type="b" direction="out"/></method>
    <method name="Pointer"><arg type="d" direction="in"/><arg type="d" direction="in"/></method>
    <method name="Button"><arg type="u" direction="in"/><arg type="b" direction="in"/></method>
    <method name="Key"><arg type="u" direction="in"/><arg type="b" direction="in"/></method>
    <method name="Run"><arg type="s" direction="in"/><arg type="s" direction="out"/></method>
  </interface>
</node>`;

function attempt(fn) {
    try {
        return fn();
    } catch (e) {
        return `ERROR ${e.message}`;
    }
}

export default class NtProbe extends Extension {
    enable() {
        this._unsafe = attempt(() => {
            global.context.unsafe_mode = true;
            return global.context.unsafe_mode;
        });
        console.log(`nt-probe: unsafe mode ${this._unsafe}`);
        this._dbus = Gio.DBusExportedObject.wrapJSObject(IFACE, this);
        this._dbus.export(Gio.DBus.session, '/org/nativetheme/Probe');
        this._seatFrom = null;
        let seat = null;
        for (const [name, fn] of [
            ['global.stage.context.get_backend()', () => global.stage.context.get_backend().get_default_seat()],
            ['global.backend', () => global.backend.get_default_seat()],
            ['Clutter.get_default_backend()', () => Clutter.get_default_backend().get_default_seat()],
        ]) {
            try {
                seat = fn();
            } catch (e) {
                console.log(`nt-probe: seat through ${name}: ${e.message}`);
            }
            if (seat) {
                this._seatFrom = name;
                break;
            }
        }
        this._pointer = seat?.create_virtual_device(Clutter.InputDeviceType.POINTER_DEVICE) ?? null;
        this._keyboard = seat?.create_virtual_device(Clutter.InputDeviceType.KEYBOARD_DEVICE) ?? null;
        console.log(`nt-probe: seat through ${this._seatFrom}, pointer ${!!this._pointer}, keyboard ${!!this._keyboard}`);
        const hide = () => attempt(() => Main.overview.hide());
        if (Main.layoutManager._startingUp)
            this._startup = Main.layoutManager.connect('startup-complete', hide);
        else
            hide();
        console.log('nt-probe: exported /org/nativetheme/Probe');
    }

    disable() {
        if (this._startup)
            Main.layoutManager.disconnect(this._startup);
        this._startup = null;
        this._dbus?.unexport();
        this._dbus = null;
        this._pointer = null;
        this._keyboard = null;
    }

    _find(title) {
        for (const a of global.get_window_actors()) {
            const w = a.get_meta_window();
            if (w && w.get_title() === title)
                return w;
        }
        return null;
    }

    Ping() {
        return JSON.stringify({
            shell: Config.PACKAGE_VERSION,
            unsafe_set: this._unsafe,
            unsafe_now: attempt(() => global.context.unsafe_mode),
            seat_from: this._seatFrom,
            pointer: !!this._pointer,
            keyboard: !!this._keyboard,
            starting_up: attempt(() => Main.layoutManager._startingUp),
            overview: attempt(() => Main.overview.visible),
        });
    }

    Windows() {
        const stage = [0, 0, global.stage.width, global.stage.height];
        const windows = [];
        for (const a of global.get_window_actors()) {
            const w = a.get_meta_window();
            if (!w)
                continue;
            const f = w.get_frame_rect();
            const b = w.get_buffer_rect();
            const e = {
                title: w.get_title(),
                type: w.get_window_type(),
                focus: w.has_focus(),
                frame: [f.x, f.y, f.width, f.height],
                buffer: [b.x, b.y, b.width, b.height],
                actor: [a.x, a.y, a.width, a.height],
                stage,
            };
            for (const [k, fn] of [
                ['monitor', () => w.get_monitor()],
                ['monitor_scale', () => global.display.get_monitor_scale(w.get_monitor())],
                ['fullscreen', () => w.is_fullscreen()],
                ['maximized', () => w.is_maximized()],
                ['maximized_horizontally', () => w.maximized_horizontally],
                ['maximized_vertically', () => w.maximized_vertically],
                ['client_type', () => w.get_client_type()],
                ['decorated', () => w.decorated],
                ['opacity', () => a.opacity],
            ])
                e[k] = attempt(fn);
            windows.push(e);
        }
        const monitors = [];
        for (let i = 0; i < global.display.get_n_monitors(); i++) {
            const g = global.display.get_monitor_geometry(i);
            monitors.push({
                geometry: [g.x, g.y, g.width, g.height],
                scale: attempt(() => global.display.get_monitor_scale(i)),
            });
        }
        return JSON.stringify({stage, monitors, windows});
    }

    Activate(title) {
        const w = this._find(title);
        if (!w)
            return false;
        attempt(() => Main.activateWindow(w));
        return true;
    }

    _device(d) {
        if (!d)
            throw new Error('nt-probe: no virtual input device (no seat found)');
        return d;
    }

    Pointer(x, y) {
        this._device(this._pointer).notify_absolute_motion(GLib.get_monotonic_time(), x, y);
    }

    Button(code, pressed) {
        this._device(this._pointer).notify_button(GLib.get_monotonic_time(), code,
            pressed ? Clutter.ButtonState.PRESSED : Clutter.ButtonState.RELEASED);
    }

    Key(keyval, pressed) {
        this._device(this._keyboard).notify_keyval(GLib.get_monotonic_time(), keyval,
            pressed ? Clutter.KeyState.PRESSED : Clutter.KeyState.RELEASED);
    }

    Run(code) {
        return attempt(() => {
            // eslint-disable-next-line no-new-func
            const fn = new Function('Main', 'Meta', 'Clutter', 'Shell', 'St', 'GLib', code);
            const r = fn(Main, Meta, Clutter, Shell, St, GLib);
            return r === undefined ? 'undefined' : JSON.stringify(r);
        });
    }
}
