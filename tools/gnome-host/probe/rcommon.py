"""Shared parts of the runner passes R1 (frames at 60 Hz) and R2 (timings on an idle machine): r1.py and r2.py.

Black box: widgets are built through GTK's and libadwaita's public API; what is read back is the public API's
answers, the render nodes GTK produces (flattened by flat.py), the times of GTK's signals and of the frame clock,
and, from the shell, its window actors' state per painted stage frame (the probe extension's Run, shellio.py).
No GTK, libadwaita, mutter or GNOME Shell source is read.

Times: `now()` and every frame time are GLib's monotonic clock in ms, which the probe process, GTK's frame clock
and the shell (GLib.get_monotonic_time in the extension) share. Each recorded frame is logged as
"TAG CASE FRAME_MS WALL_MS JSON": FRAME_MS is the frame clock's time less the case's t0 (the moment just before
the input or the API call that starts the case), WALL_MS when the probe's tick callback ran, less t0.
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *
import flat
import shellio as sh

F = Gtk.StateFlags
EV = []


def now():
    return GLib.get_monotonic_time() / 1000.0


def ev(*a):
    EV.append(a)
    log(*[('%.1f' % x) if isinstance(x, float) else x for x in a])


def secondary():
    """The secondary button's number for the shell's virtual pointer, on the numbering the primary's calibration
    found: Clutter's 3 beside its 1, or evdev's BTN_RIGHT 0x111 beside BTN_LEFT 0x110."""
    return 3 if sh.primary() == 1 else 0x111


def watch_buttons_keys(win, tag):
    """Capture-phase controllers that log every button press and release and every key the window receives, with
    GTK's time of receipt (never consumed)."""
    g = Gtk.GestureClick(button=0)
    g.set_propagation_phase(Gtk.PropagationPhase.CAPTURE)
    g.connect('pressed', lambda c, n, x, y: ev('input', tag, 'pressed', c.get_current_button(), round(x, 1), round(y, 1), now()))
    g.connect('released', lambda c, n, x, y: ev('input', tag, 'released', c.get_current_button(), round(x, 1), round(y, 1), now()))
    win.add_controller(g)
    k = Gtk.EventControllerKey()
    k.set_propagation_phase(Gtk.PropagationPhase.CAPTURE)
    k.connect('key-pressed', lambda c, kv, code, st: (ev('input', tag, 'key-pressed', '%#x' % kv, now()), False)[1])
    k.connect('key-released', lambda c, kv, code, st: ev('input', tag, 'key-released', '%#x' % kv, now()))
    win.add_controller(k)


def node_items(node, keep_path=True, text=True):
    """A render node flattened by flat.py (the node's own coordinates). keep_path False drops path strings (long);
    text False drops text nodes' glyph details but keeps their colour and bounds."""
    out = []
    if node is not None:
        flat.walk(node, 0, 0, 1.0, out, [])
    for e in out:
        e.pop('colorf', None)
        if not keep_path:
            e.pop('path', None)
        if e.get('t') == 'text-node' and not text:
            e.pop('font', None)
            e.pop('glyphs', None)
    return out


def widget_node(w):
    p = Gtk.WidgetPaintable.new(w)
    sn = Gtk.Snapshot()
    p.snapshot(sn, p.get_intrinsic_width(), p.get_intrinsic_height())
    return sn.to_node()


def native_node(n):
    node, _, _ = snapshot_native(n)
    return node


def bounds(w, rel):
    ok, b = w.compute_bounds(rel)
    if not ok:
        return None
    return [round(b.get_x(), 2), round(b.get_y(), 2), round(b.get_width(), 2), round(b.get_height(), 2)]


def walk_widgets(root):
    stack = [root]
    while stack:
        c = stack.pop()
        yield c
        ch = c.get_first_child()
        while ch is not None:
            stack.append(ch)
            ch = ch.get_next_sibling()


def natives(root):
    return [c for c in walk_widgets(root) if c is not root and isinstance(c, Gtk.Native)]


def label_of(w):
    """The text of the first label under w in widget order, not looking into nested natives (a nested submenu's
    popover is a child of its item: run 51931111166 read 'Sub B' for 'More')."""
    if isinstance(w, Gtk.Label):
        return w.get_text()

    def first(x):
        c = x.get_first_child()
        while c is not None:
            if isinstance(c, Gtk.Label):
                return c.get_text()
            if not isinstance(c, Gtk.Native):
                r = first(c)
                if r is not None:
                    return r
            c = c.get_next_sibling()
        return None
    return first(w)


def _cb(n):
    b = n.get_bounds()
    return [round(b.get_x(), 2), round(b.get_y(), 2), round(b.get_width(), 2), round(b.get_height(), 2)]


def layers(node, out=None, depth=0):
    """What flat.walk folds away, read through GSK's node getters: every opacity node (its value and its child's
    bounds), every transform node that is not the identity (its transform as GSK writes it and its child's bounds;
    a plain translation only where its child is 5000 px2 or more, the dialog-sized layers), every radial gradient
    (bounds, centre, radii, start, end, stops) and every cross-fade (progress). depth counts the opacity and
    transform nodes above an entry. flat.walk reads a scale as a translation (run 51931111166's dialogs)."""
    if out is None:
        out = []
    if node is None:
        return out
    if isinstance(node, Gsk.ContainerNode):
        for i in range(node.get_n_children()):
            layers(node.get_child(i), out, depth)
        return out
    if isinstance(node, Gsk.TransformNode):
        tr = node.get_transform()
        cat = tr.get_category() if tr is not None else Gsk.TransformCategory.IDENTITY
        if cat != Gsk.TransformCategory.IDENTITY:
            b = _cb(node.get_child())
            if cat != getattr(Gsk.TransformCategory, '2D_TRANSLATE') or b[2] * b[3] >= 5000:
                out.append(['transform', depth, tr.to_string(), b])
        layers(node.get_child(), out, depth + 1)
        return out
    if isinstance(node, Gsk.OpacityNode):
        out.append(['opacity', depth, round(node.get_opacity(), 4), _cb(node.get_child())])
        layers(node.get_child(), out, depth + 1)
        return out
    if isinstance(node, Gsk.RadialGradientNode):
        c = node.get_center()
        out.append(['radial', depth, _cb(node), [round(c.x, 2), round(c.y, 2)], round(node.get_hradius(), 2),
                    round(node.get_vradius(), 2), round(node.get_start(), 4), round(node.get_end(), 4),
                    [[round(s.offset, 4), flat.col(s.color)] for s in node.get_color_stops()]])
        return out
    if isinstance(node, Gsk.CrossFadeNode):
        out.append(['crossfade', depth, round(node.get_progress(), 4), _cb(node)])
        layers(node.get_start_child(), out, depth + 1)
        layers(node.get_end_child(), out, depth + 1)
        return out
    for g in ('get_child', 'get_source', 'get_mask', 'get_bottom_child', 'get_top_child'):
        if hasattr(node, g):
            try:
                layers(getattr(node, g)(), out, depth)
            except Exception:
                pass
    return out


# ---- places on the stage ----------------------------------------------------------------------------------------
def surface_origin(surf, title):
    """(x, y, k): the stage place of a GDK surface's (0, 0) and the stage units per surface unit. A toplevel's from
    the shell's buffer rectangle of the window titled `title`; a popup's from its parent's plus its position
    relative to the parent (Gdk.Popup's position_x / position_y)."""
    if hasattr(surf, 'get_position_x'):
        o = surface_origin(surf.get_parent(), title)
        if o is None:
            return None
        return o[0] + surf.get_position_x() * o[2], o[1] + surf.get_position_y() * o[2], o[2]
    w = sh.find(title)
    if w is None:
        return None
    bx, by, bw, bh = w['buffer']
    sw = surf.get_width()
    return bx, by, (bw / sw) if sw else 1.0


def on_stage(widget, title, fx=0.5, fy=0.5):
    """The stage point at (fx, fy) of widget's box, the widget in a window titled `title` or in a popup of it."""
    nat = widget.get_native()
    if nat is None or nat.get_surface() is None:
        return None
    o = surface_origin(nat.get_surface(), title)
    if o is None:
        return None
    tx, ty = nat.get_surface_transform()
    ok, b = widget.compute_bounds(nat)
    if not ok:
        return None
    return (o[0] + (tx + b.get_x() + b.get_width() * fx) * o[2], o[1] + (ty + b.get_y() + b.get_height() * fy) * o[2])


# ---- recording per frame ----------------------------------------------------------------------------------------
class Rec:
    """Calls fn() after every painted frame of widget's frame clock (its after-paint signal; a tick callback keeps
    frames coming) and keeps (frame time, wall time, fn's answer); an exception in fn is kept as its text. Read in
    the tick callback instead, a widget whose redraw was queued in that frame gives an empty node (run
    51931111166: every spinner frame, most frames of a pulsed bar); GN-82 reads after the paint too."""

    def __init__(self, widget, fn):
        self.w, self.fn, self.frames = widget, fn, []
        self.id = widget.add_tick_callback(lambda w, clock: True)
        self.clock = widget.get_frame_clock()
        self.hid = self.clock.connect('after-paint', self._paint)

    def _paint(self, clock):
        try:
            v = self.fn()
        except Exception as ex:
            v = 'ERROR %s' % ex
        self.frames.append((clock.get_frame_time() / 1000.0, now(), v))

    def stop(self):
        if self.id is not None:
            self.w.remove_tick_callback(self.id)
            self.clock.disconnect(self.hid)
            self.id = None

    def dump(self, tag, case, t0):
        for ft, t, v in self.frames:
            log(tag, case, '%.1f' % (ft - t0), '%.1f' % (t - t0), json.dumps(v))
        ev('frames', tag, case, len(self.frames))


STAGE_START = r'''
const r = globalThis.__ntStage = {frames: [], sig: null, err: [], id: null};
const push = () => {
  if (r.frames.length >= 3000) return;
  const a = [];
  for (const act of global.get_window_actors()) {
    const w = act.get_meta_window();
    a.push([w ? w.get_title() : null, w ? w.get_window_type() : null, act.opacity,
            Math.round(act.scale_x * 10000) / 10000, Math.round(act.scale_y * 10000) / 10000,
            act.translation_x, act.translation_y, act.x, act.y, act.width, act.height, act.visible]);
  }
  r.frames.push([GLib.get_monotonic_time() / 1000, a]);
};
for (const s of ['after-paint', 'presented', 'after-update']) {
  try { r.id = global.stage.connect(s, push); r.sig = s; break; } catch (e) { r.err.push(s + ': ' + e.message); }
}
return [r.sig, r.err];
'''

STAGE_STOP = r'''
const r = globalThis.__ntStage;
if (!r) return null;
if (r.id !== null) global.stage.disconnect(r.id);
const f = r.frames;
globalThis.__ntStage = null;
return f;
'''


class StageRec:
    """The shell's window actors per painted stage frame: title, window type, opacity, scale x and y, translation x
    and y, place and size, visible (each actor of global.get_window_actors(), recorded on the stage's after-paint
    signal, or the first of the named signals that connects)."""

    def __init__(self):
        self.start = sh.eval_js(STAGE_START)

    def dump(self, case, t0):
        raw = sh.eval_js(STAGE_STOP)
        ev('stage_signal', case, self.start)
        try:
            frames = json.loads(raw) or []
        except Exception:
            ev('stage_frames', case, 'ERROR', raw[:300])
            return
        for t, actors in frames:
            log('stage', case, '%.1f' % (t - t0), json.dumps(actors))
        ev('frames', 'stage', case, len(frames))


# ---- the shell's set-up and the driver --------------------------------------------------------------------------
def shell_setup(win, title, calib):
    """The window activated, the overview kept out, the pointer parked, the primary button calibrated on `calib`
    (a plain GtkButton: calibrating on a caption button left it unhovered in run 51634506234)."""
    yield 600
    ev('activate', title, sh.activate(title), now())
    yield 600
    ev('stage', json.dumps(sh.windows()['stage']), 'window', json.dumps(sh.find(title)))
    sh.pointer(*sh.park_point())
    yield 800
    ev('overview', json.dumps(sh.no_overview()), now())
    yield 600
    if sh.PRIMARY[0] is None:
        ev('primary_button', json.dumps(sh.calibrate_primary(calib, win, title)), now())
    sh.pointer(*sh.park_point())
    yield 600


def drive(gens, labels):
    """Runs generator tests one after another on the main loop; each yields the ms to wait."""
    loop = GLib.MainLoop()

    def step():
        while gens:
            try:
                ms = next(gens[0])
                GLib.timeout_add(max(1, int(ms)), step)
                return False
            except StopIteration:
                log('test done', labels[0], '%.1f' % now())
                gens.pop(0); labels.pop(0)
                if gens:
                    log('test start', labels[0], '%.1f' % now())
            except Exception as ex:
                import traceback
                log('TEST ERROR', labels[0], ex); traceback.print_exc(); gens.pop(0); labels.pop(0)
        loop.quit()
        return False
    GLib.timeout_add(1000, step)
    loop.run()
    log('done')
