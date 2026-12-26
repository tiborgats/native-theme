"""R1, the runner pass of frames at 60 Hz (the 0.8.4 GNOME look-through's run R1), under the headless GNOME Shell
with real pointer and key input through the probe extension (shellio.py). Every recorded case logs, per frame of
GTK's frame clock, what the case reads (rcommon.Rec), and per painted stage frame the shell's window actors
(rcommon.StageRec: opacity, scale, translation of each window and popup surface).

Cases (usage: r1.py OUTDIR SCHEME CASE [CASE ...], 'all' for every one):
  menu          a GtkPopoverMenu (a GtkMenuButton's) opened by a click and closed by Escape: the popover's own
                nodes, mapped state and opacity per frame
  popover       a plain GtkPopover opened by a click and closed by a click on its button
  tooltip       a tooltip shown by the pointer resting on a button and hidden by the pointer leaving
  dialog        an AdwAlertDialog, an AdwDialog floating and an AdwDialog as a bottom sheet, each presented and
                closed through the API: the window's nodes per frame (transform and opacity of the dialog layer)
  submenu       the pointer resting 2.5 s on a submenu item, in a sliding (default) and a nested GtkPopoverMenu,
                then moved onto another item: which items are mapped per frame
  glide         from one tooltip's button straight to its neighbour's: a jump, and a glide of motion events
  context       a context menu (secondary press) and a press outside it: primary and secondary on another button,
                primary on the window's empty area, primary on the desktop outside the window, then Escape
  close         libadwaita's close button (AdwHeaderBar in an AdwWindow) hovered, then pressed and held: its
                state, its nodes and a screenshot; released off the button (no click)
  scheme        org.gnome.desktop.interface color-scheme switched to prefer-dark and back, libadwaita following
                the system: the window's nodes per frame and the time StyleManager's `dark` changes
"""
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from rcommon import *

OUT, SCHEME = sys.argv[1], sys.argv[2]
CASES = sys.argv[3:]
os.makedirs(OUT, exist_ok=True)
settings, sm = setup(SCHEME, 1.0, extra={'gtk-cursor-blink': False})
log('shell', sh.available())

TITLE = 'nt-r1'
win = Gtk.Window(title=TITLE); win.set_default_size(1100, 700)
fx = Gtk.Fixed(); win.set_child(fx)
W = {}


def put(name, w, x, y):
    fx.put(w, x, y); W[name] = w
    return w


put('calib', Gtk.Button(label='Calibrate'), 40, 600)
put('b1', Gtk.Button(label='Tip one', tooltip_text='First tooltip'), 40, 40)
put('b2', Gtk.Button(label='Tip two', tooltip_text='Second tooltip'), 160, 40)
ag = Gio.SimpleActionGroup()
for n in ('cut', 'copy', 'paste', 'last'):
    ag.add_action(Gio.SimpleAction.new(n, None))
win.insert_action_group('app', ag)


def menu_model():
    m = Gio.Menu(); m.append('Cut', 'app.cut'); m.append('Copy', 'app.copy')
    s = Gio.Menu(); s.append('Sub A', 'app.cut'); s.append('Sub B', 'app.copy')
    m.append_submenu('More', s); m.append('Last', 'app.last')
    return m


mb = put('menubutton', Gtk.MenuButton(label='Menu'), 40, 140)
mpop = Gtk.PopoverMenu.new_from_model(menu_model()); mb.set_popover(mpop)
mbn = put('menubutton_nested', Gtk.MenuButton(label='Nested'), 240, 140)
npop = Gtk.PopoverMenu.new_from_model_full(menu_model(), Gtk.PopoverMenuFlags.NESTED); mbn.set_popover(npop)
pb = put('popbutton', Gtk.MenuButton(label='Popover'), 440, 140)
ppop = Gtk.Popover(); pbox = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6)
pbox.append(Gtk.Label(label='A plain popover')); pbox.append(Gtk.Button(label='Inside'))
ppop.set_child(pbox); pb.set_popover(ppop)

ctx = Gtk.Label(label='Right-click area'); ctx.set_size_request(200, 80); ctx.add_css_class('card')
put('ctx', ctx, 640, 140)
put('target', Gtk.Button(label='Target'), 640, 420)
cmenu = Gtk.PopoverMenu.new_from_model(menu_model()); cmenu.set_parent(ctx); cmenu.set_has_arrow(False)
gc = Gtk.GestureClick(button=3)


def on_ctx(g, n, x, y):
    r = Gdk.Rectangle(); r.x, r.y, r.width, r.height = int(x), int(y), 1, 1
    cmenu.set_pointing_to(r); cmenu.popup()
    ev('ctx_popup', round(x, 1), round(y, 1), now())


gc.connect('pressed', on_ctx); ctx.add_controller(gc)
W['target'].connect('clicked', lambda b: ev('target_clicked', now()))
tg = Gtk.GestureClick(button=0)
tg.connect('pressed', lambda c, n, x, y: ev('target_pressed', c.get_current_button(), now()))
W['target'].add_controller(tg)
cmenu.connect('closed', lambda p: ev('ctx_closed', now()))
for p, n in ((mpop, 'menu'), (npop, 'nested'), (ppop, 'popover'), (cmenu, 'ctx')):
    p.connect('notify::visible', lambda w, _p, n=n: ev('popover_visible', n, w.get_visible(), now()))
for k in ('b1', 'b2'):
    W[k].connect('query-tooltip', lambda w, x, y, kb, tip, k=k: (ev('query_tooltip', k, now()), False)[1])
watch_buttons_keys(win, TITLE)
win.present()


def park():
    sh.pointer(*sh.park_point())


def pop_state(p):
    """A popover's mapped state, opacity, its surface's size and its own render nodes (paths dropped)."""
    s = p.get_surface() if p.get_mapped() else None
    r = {'mapped': p.get_mapped(), 'visible': p.get_visible(), 'opacity': round(p.get_opacity(), 4),
         'surface': [s.get_width(), s.get_height()] if s is not None else None}
    if p.get_mapped():
        node = native_node(p)
        r['nodes'] = node_items(node, keep_path=False, text=False)
        r['layers'] = layers(node)
    return r


def menu_items_state(p):
    """Every modelbutton under popover p (nested popovers included): its label, mapped state and flags."""
    out = []
    for c in walk_widgets(p):
        if c.get_css_name() == 'modelbutton':
            out.append([label_of(c), c.get_mapped(), flags_str(c.get_state_flags())])
    return out


def popover_case(case, button, pop, close):
    p = on_stage(button, TITLE)
    ev('button_stage', case, json.dumps(p))
    sh.pointer(*p)
    yield 800
    st = StageRec(); rec = Rec(win, lambda: pop_state(pop))
    yield 150
    t0 = now(); sh.button(sh.primary(), True); sh.button(sh.primary(), False); ev('open_click', case, t0)
    yield 1500
    rec.stop(); rec.dump('frame', case + '_open', t0); st.dump(case + '_open', t0)
    yield 200
    st = StageRec(); rec = Rec(win, lambda: pop_state(pop))
    yield 150
    t0 = now(); close(); ev('close', case, t0)
    yield 1200
    rec.stop(); rec.dump('frame', case + '_close', t0); st.dump(case + '_close', t0)
    if pop.get_visible():
        pop.popdown()
    park()
    yield 600


def c_menu():
    yield from popover_case('menu', mb, mpop, lambda: sh.tap(sh.keyval('Escape')))


def c_popover():
    def close():
        p = on_stage(pb, TITLE)
        sh.pointer(*p); sh.button(sh.primary(), True); sh.button(sh.primary(), False)
    yield from popover_case('popover', pb, ppop, close)


def tip_state():
    out = []
    for n in natives(win):
        if isinstance(n, (Gtk.Popover,)):
            continue
        e = {'type': type(n).__name__, 'mapped': n.get_mapped(), 'opacity': round(n.get_opacity(), 4)}
        if n.get_mapped():
            e['size'] = [n.get_width(), n.get_height()]
            e['label'] = label_of(n)
            node = native_node(n)
            e['nodes'] = node_items(node, keep_path=False, text=False)
            e['layers'] = layers(node)
        out.append(e)
    return out


def c_tooltip():
    park()
    yield 1500
    p = on_stage(W['b1'], TITLE)
    st = StageRec(); rec = Rec(win, tip_state)
    yield 150
    t0 = now(); sh.pointer(*p); ev('onto', 'b1', t0)
    yield 1800
    rec.stop(); rec.dump('frame', 'tooltip_show', t0); st.dump('tooltip_show', t0)
    st = StageRec(); rec = Rec(win, tip_state)
    yield 150
    t0 = now(); park(); ev('off', 'b1', t0)
    yield 1500
    rec.stop(); rec.dump('frame', 'tooltip_hide', t0); st.dump('tooltip_hide', t0)
    yield 800


def c_glide():
    for mode in ('jump', 'glide'):
        park()
        yield 1500
        p1 = on_stage(W['b1'], TITLE); p2 = on_stage(W['b2'], TITLE)
        sh.pointer(*p1); ev('onto', 'b1', mode, now())
        yield 1500
        ev('before_move', mode, json.dumps(tip_state()))
        st = StageRec(); rec = Rec(win, tip_state)
        yield 100
        t0 = now(); ev('move_start', mode, t0)
        if mode == 'jump':
            sh.pointer(*p2)
        else:
            n = 16
            for i in range(1, n + 1):
                sh.pointer(p1[0] + (p2[0] - p1[0]) * i / n, p1[1])
                yield 16
        ev('arrived', 'b2', mode, now() - t0)
        yield 2000
        rec.stop(); rec.dump('frame', 'glide_' + mode, t0); st.dump('glide_' + mode, t0)
    park()
    yield 800


def dialog_window(t, width, height):
    w = Adw.Window(title=t); w.set_default_size(width, height)
    tv = Adw.ToolbarView(); tv.add_top_bar(Adw.HeaderBar()); tv.set_content(Gtk.Label(label='Content'))
    w.set_content(tv)
    return w


def window_frame(w):
    node = native_node(w)
    return {'nodes': node_items(node, keep_path=False, text=False), 'layers': layers(node)}


def c_dialog():
    for case, width, height in (('alert', 900, 640), ('dialog_floating', 900, 640), ('dialog_sheet', 360, 640)):
        t = 'nt-r1-' + case
        w = dialog_window(t, width, height)
        w.present()
        yield 1200
        ev('activate', t, sh.activate(t))
        yield 600
        if case == 'alert':
            d = Adw.AlertDialog(heading='Replace File?', body='A file with this name already exists.')
            d.add_response('cancel', 'Cancel'); d.add_response('replace', 'Replace')
            d.set_close_response('cancel')
        else:
            d = Adw.Dialog(title='Preferences'); d.set_content_width(360); d.set_content_height(200)
            dtv = Adw.ToolbarView(); dtv.add_top_bar(Adw.HeaderBar()); dtv.set_content(Gtk.Label(label='Dialog content'))
            d.set_child(dtv)
            d.set_presentation_mode(Adw.DialogPresentationMode.FLOATING if case == 'dialog_floating'
                                    else Adw.DialogPresentationMode.BOTTOM_SHEET)
        d.connect('closed', lambda _d, c=case: ev('dialog_closed', c, now()))
        st = StageRec(); rec = Rec(w, lambda w=w: window_frame(w))
        yield 150
        t0 = now(); d.present(w); ev('present', case, t0)
        yield 1500
        rec.stop(); rec.dump('frame', case + '_open', t0); st.dump(case + '_open', t0)
        ev('dialog_tree', case, json.dumps([[e['type'], e['css'], e['bounds'], e['opacity']] for e in tree(w, w)
                                            if e['visible'] and e['depth'] <= 8]))
        st = StageRec(); rec = Rec(w, lambda w=w: window_frame(w))
        yield 150
        t0 = now(); ok = d.close(); ev('close', case, ok, t0)
        yield 1500
        rec.stop(); rec.dump('frame', case + '_close', t0); st.dump(case + '_close', t0)
        w.destroy()
        yield 800


def c_submenu():
    for case, button, pop in (('sliding', mb, mpop), ('nested', mbn, npop)):
        park()
        yield 800
        sh.pointer(*on_stage(button, TITLE))
        yield 600
        sh.button(sh.primary(), True); sh.button(sh.primary(), False)
        yield 900
        items = [c for c in walk_widgets(pop) if c.get_css_name() == 'modelbutton' and c.get_mapped()]
        labels = [label_of(c) for c in items]
        ev('submenu_items', case, json.dumps(labels), 'popup_surface',
           json.dumps([pop.get_surface().get_position_x(), pop.get_surface().get_position_y()]
                      if pop.get_surface() is not None and hasattr(pop.get_surface(), 'get_position_x') else None),
           'shell', json.dumps([w for w in sh.windows()['windows'] if w['title'] != TITLE]))
        if 'More' not in labels:
            ev('submenu_no_more_item', case)
            pop.popdown()
            continue
        more = items[labels.index('More')]
        pm = on_stage(more, TITLE)
        st = StageRec(); rec = Rec(win, lambda pop=pop: menu_items_state(pop))
        yield 150
        t0 = now(); sh.pointer(*pm); ev('rest_on_more', case, json.dumps(pm), t0)
        yield 2500
        cut = items[labels.index('Cut')]
        pc = on_stage(cut, TITLE)
        t1 = now(); sh.pointer(*pc); ev('onto_cut', case, json.dumps(pc), t1 - t0)
        yield 2000
        rec.stop(); rec.dump('frame', 'submenu_' + case, t0); st.dump('submenu_' + case, t0)
        sh.tap(sh.keyval('Escape'))
        yield 300
        if pop.get_visible():
            sh.tap(sh.keyval('Escape'))
            yield 300
        if pop.get_visible():
            pop.popdown()
        yield 500


def c_context():
    outside = {
        'primary_on_button': lambda: on_stage(W['target'], TITLE),
        'secondary_on_button': lambda: on_stage(W['target'], TITLE),
        'primary_on_window': lambda: on_stage(W['target'], TITLE, 0.5, 4.0),
        'primary_on_desktop': lambda: sh.park_point(),
    }
    for case in ('primary_on_button', 'secondary_on_button', 'primary_on_window', 'primary_on_desktop'):
        park()
        yield 600
        sh.activate(TITLE)
        yield 400
        sh.pointer(*on_stage(ctx, TITLE))
        yield 500
        sh.button(secondary(), True); sh.button(secondary(), False)
        yield 900
        ev('ctx_open', case, cmenu.get_visible(), cmenu.get_mapped())
        q = outside[case]()
        sh.pointer(*q)
        yield 400
        btn = secondary() if case.startswith('secondary') else sh.primary()
        st = StageRec(); rec = Rec(win, lambda: [cmenu.get_visible(), cmenu.get_mapped(), round(cmenu.get_opacity(), 4)])
        yield 100
        t0 = now(); sh.button(btn, True); ev('outside_press', case, btn, json.dumps(q), t0)
        yield 300
        ev('after_press', case, 'menu_visible', cmenu.get_visible(), 'focus', type(win.get_focus()).__name__ if win.get_focus() else None)
        sh.button(btn, False); ev('outside_release', case, now() - t0)
        yield 700
        ev('after_release', case, 'menu_visible', cmenu.get_visible(), 'window_active', win.is_active(),
           'focus', type(win.get_focus()).__name__ if win.get_focus() else None)
        rec.stop(); rec.dump('frame', 'context_' + case, t0); st.dump('context_' + case, t0)
        if cmenu.get_visible():
            cmenu.popdown()
        yield 400
    park()
    yield 300
    sh.activate(TITLE)
    yield 400
    sh.pointer(*on_stage(ctx, TITLE))
    yield 400
    sh.button(secondary(), True); sh.button(secondary(), False)
    yield 900
    ev('ctx_open', 'escape', cmenu.get_visible())
    t0 = now(); sh.tap(sh.keyval('Escape')); ev('escape', t0)
    yield 500
    ev('after_escape', 'menu_visible', cmenu.get_visible())
    park()
    yield 400


def find_close(root):
    for c in walk_widgets(root):
        if isinstance(c, Gtk.Button) and 'close' in c.get_css_classes():
            return c
    return None


def c_close():
    t = 'nt-r1-close'
    w = dialog_window(t, 560, 360)
    watch_buttons_keys(w, t)
    w.connect('close-request', lambda _w: (ev('close_request', now()), False)[1])
    w.present()
    yield 1200
    ev('activate', t, sh.activate(t))
    yield 800
    close = find_close(w)
    if close is None:
        ev('no_close_button')
        w.destroy()
        return
    p = on_stage(close, t)
    ev('close_button', json.dumps(p), 'bounds', json.dumps(bounds(close, w)), 'primary', sh.primary())
    park()
    yield 600
    for attempt in (1, 2):
        sh.pointer(p[0] - 30, p[1] + 40)
        yield 300
        sh.pointer(*p)
        yield 900
        fl = flags_str(close.get_state_flags())
        ev('close_hover', attempt, fl)
        if 'PRELIGHT' in fl:
            break
    base = os.path.join(OUT, 'close')
    json.dump(node_items(widget_node(close), keep_path=True), open(base + '_hover.button.json', 'w'), indent=0)
    save_node(w, base + '_hover')
    log('shot', 'hover', sh.shot_window(t, base + '_hover.shot.png'))
    rec = Rec(w, lambda: [flags_str(close.get_state_flags()), node_items(widget_node(close), keep_path=False)])
    t0 = now(); sh.button(sh.primary(), True); ev('close_press', t0)
    yield 600
    rec.stop(); rec.dump('frame', 'close_press', t0)
    ev('close_pressed', flags_str(close.get_state_flags()))
    json.dump(node_items(widget_node(close), keep_path=True), open(base + '_pressed.button.json', 'w'), indent=0)
    save_node(w, base + '_pressed')
    json.dump({'window': tree(w, w)}, open(base + '_pressed.tree.json', 'w'), indent=0)
    log('shot', 'pressed', sh.shot_window(t, base + '_pressed.shot.png'))
    ev('close_pressed_after_shot', flags_str(close.get_state_flags()))
    park()
    yield 400
    ev('close_held_off', flags_str(close.get_state_flags()))
    sh.button(sh.primary(), False)
    yield 600
    ev('close_released_off', flags_str(close.get_state_flags()), 'window_visible', w.get_visible())
    w.destroy()
    yield 600


def c_scheme():
    t = 'nt-r1-scheme'
    w = Adw.Window(title=t); w.set_default_size(480, 320)
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
    for m in ('top', 'bottom', 'start', 'end'):
        getattr(box, 'set_margin_' + m)(24)
    box.append(Gtk.Button(label='Button'))
    sw = Gtk.Switch(active=True); sw.set_halign(Gtk.Align.START); box.append(sw)
    box.append(Gtk.CheckButton(label='Check', active=True))
    box.append(Gtk.Entry(text='Entry'))
    tv = Adw.ToolbarView(); tv.add_top_bar(Adw.HeaderBar()); tv.set_content(box); w.set_content(tv)
    w.present()
    yield 1200
    ev('activate', t, sh.activate(t))
    gs = Gio.Settings.new('org.gnome.desktop.interface')
    sm.set_color_scheme(Adw.ColorScheme.DEFAULT)
    sm.connect('notify::dark', lambda m, _p: ev('style_dark', m.get_dark(), now()))
    yield 1500
    ev('scheme_start', 'dark', sm.get_dark(), 'system color-scheme', gs.get_string('color-scheme'))
    for case, value in (('to_dark', 'prefer-dark'), ('to_light', 'default')):
        st = StageRec(); rec = Rec(w, lambda: window_frame(w))
        yield 150
        t0 = now(); gs.set_string('color-scheme', value); Gio.Settings.sync(); ev('set_scheme', case, value, t0)
        yield 2000
        rec.stop(); rec.dump('frame', 'scheme_' + case, t0); st.dump('scheme_' + case, t0)
        ev('scheme_after', case, 'dark', sm.get_dark())
        yield 600
    gs.reset('color-scheme'); Gio.Settings.sync()
    sm.set_color_scheme(Adw.ColorScheme.FORCE_DARK if SCHEME == 'dark' else Adw.ColorScheme.FORCE_LIGHT)
    w.destroy()
    yield 600


TABLE = {'menu': c_menu, 'popover': c_popover, 'tooltip': c_tooltip, 'dialog': c_dialog, 'submenu': c_submenu,
         'glide': c_glide, 'context': c_context, 'close': c_close, 'scheme': c_scheme}
names = list(TABLE) if CASES == ['all'] else CASES
drive([shell_setup(win, TITLE, W['calib'])] + [TABLE[n]() for n in names], ['setup'] + list(names))
