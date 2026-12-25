"""The widget sheet: every control GNOME has for a part of the model, in its states, one window per case.
Writes per case and state: <out>/<case>__<state>.nodes.txt (the window's render nodes), .png (rendered by the
window's own renderer), .tree.json (the widget tree with bounds, colours, fonts), and, where a popup is open,
the popup's own files with suffix @popup.

usage: sheet.py OUTDIR SCHEME TEXTSCALE [CASE ...]
In a GNOME Shell session SHEET_SHOT=1 adds the shell's screenshot of each window (<case>__<state>.screen.png,
the compositor's own pixels at the monitor's scale; shellio.py).
"""
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *

OUT, SCHEME, TSCALE = sys.argv[1], sys.argv[2], float(sys.argv[3])
ONLY = set(sys.argv[4:])
os.makedirs(OUT, exist_ok=True)
ANIM = os.environ.get('SHEET_ANIM', '0') == '1'
SHOT = os.environ.get('SHEET_SHOT') == '1'
if SHOT:
    import shellio
settings, sm = setup(SCHEME, TSCALE, extra={'gtk-cursor-blink': False, 'gtk-enable-animations': ANIM})
if os.environ.get('SHEET_RTL') == '1':
    Gtk.Widget.set_default_direction(Gtk.TextDirection.RTL)
log('sheet animations', ANIM, 'direction', Gtk.Widget.get_default_direction())
F = Gtk.StateFlags


def flags(w, f):
    return (lambda: w.set_state_flags(f, False), lambda: w.unset_state_flags(f))


def focus(w):
    f = F.FOCUSED | F.FOCUS_VISIBLE | F.FOCUS_WITHIN
    def on():
        w.get_root().set_focus_visible(True)
        w.grab_focus()
        w.set_state_flags(f, False)
    return (on, lambda: w.unset_state_flags(f))


def insensitive(w):
    return (lambda: w.set_sensitive(False), lambda: w.set_sensitive(True))


def std_states(w, checked=False):
    s = [('rest', (lambda: None, lambda: None)), ('hover', flags(w, F.PRELIGHT)),
         ('pressed', flags(w, F.PRELIGHT | F.ACTIVE)), ('focus', focus(w)), ('disabled', insensitive(w))]
    return s


def box(orient=Gtk.Orientation.VERTICAL, spacing=12):
    return Gtk.Box(orientation=orient, spacing=spacing)


CASES = {}


def case(fn):
    CASES[fn.__name__] = fn
    return fn


@case
def button_text():
    b = Gtk.Button(label='OK')
    return b, std_states(b)


@case
def button_long():
    b = Gtk.Button(label='Open the file')
    return b, [('rest', (lambda: None, lambda: None))]


@case
def button_icon():
    b = Gtk.Button(icon_name='document-open-symbolic')
    return b, std_states(b)


@case
def button_icon_label():
    b = Gtk.Button()
    b.set_child(Adw.ButtonContent(icon_name='document-open-symbolic', label='Open'))
    return b, std_states(b)


@case
def button_suggested():
    b = Gtk.Button(label='Save'); b.add_css_class('suggested-action')
    return b, std_states(b)


@case
def button_destructive():
    b = Gtk.Button(label='Delete'); b.add_css_class('destructive-action')
    return b, std_states(b)


@case
def button_flat():
    b = Gtk.Button(label='Flat'); b.add_css_class('flat')
    return b, std_states(b)


@case
def button_toggle():
    b = Gtk.ToggleButton(label='Bold'); b.set_active(True)
    return b, std_states(b)


@case
def toolbar():
    bar = box(Gtk.Orientation.HORIZONTAL, 0); bar.add_css_class('toolbar')
    a = Gtk.Button(icon_name='edit-copy-symbolic'); t = Gtk.ToggleButton(icon_name='format-text-bold-symbolic')
    t.set_active(True); l = Gtk.Button(label='Text')
    sep = Gtk.Separator(orientation=Gtk.Orientation.VERTICAL)
    for w in (a, t, sep, l, Gtk.Button(icon_name='edit-paste-symbolic')):
        bar.append(w)
    return bar, [('rest', (lambda: None, lambda: None)), ('btn_hover', flags(a, F.PRELIGHT)),
                 ('btn_pressed', flags(a, F.PRELIGHT | F.ACTIVE)), ('checked_hover', flags(t, F.PRELIGHT)),
                 ('checked_pressed', flags(t, F.PRELIGHT | F.ACTIVE)), ('btn_disabled', insensitive(a)),
                 ('checked_disabled', insensitive(t)), ('btn_focus', focus(a))]


@case
def entry():
    e = Gtk.Entry(); e.set_text('Text'); e.set_size_request(200, -1)
    return e, std_states(e)


@case
def entry_placeholder():
    e = Gtk.Entry(); e.set_placeholder_text('Search'); e.set_size_request(200, -1)
    return e, [('rest', (lambda: None, lambda: None)), ('disabled', insensitive(e))]


@case
def entry_selected():
    v = box(); e = Gtk.Entry(); e.set_text('Selected text'); other = Gtk.Button(label='x')
    v.append(e); v.append(other)
    def on():
        e.grab_focus(); e.select_region(0, 8)
    def off_focus():
        other.grab_focus()
    return v, [('focused_sel', (on, lambda: None)), ('unfocused_sel', (off_focus, lambda: None))]


@case
def spin():
    s = Gtk.SpinButton.new_with_range(0, 100, 1); s.set_value(42)
    return s, std_states(s)


@case
def textview():
    sw = Gtk.ScrolledWindow(); sw.set_size_request(240, 90)
    tv = Gtk.TextView(); tv.get_buffer().set_text('Line one\nLine two'); sw.set_child(tv)
    return sw, [('rest', (lambda: None, lambda: None)), ('focus', focus(tv)), ('disabled', insensitive(tv))]


def _check(radio=False, active=False, mixed=False):
    c = Gtk.CheckButton(label='Option')
    if radio:
        c.set_group(Gtk.CheckButton())
    c.set_active(active); c.set_inconsistent(mixed)
    return c


for _n, _kw in (('check_off', {}), ('check_on', {'active': True}), ('check_mixed', {'mixed': True}),
                ('radio_off', {'radio': True}), ('radio_on', {'radio': True, 'active': True})):
    def _mk(kw=_kw):
        c = _check(**kw)
        return c, std_states(c)
    _mk.__name__ = _n
    CASES[_n] = _mk


@case
def switch_off():
    s = Gtk.Switch()
    return s, std_states(s)


@case
def switch_on():
    s = Gtk.Switch(); s.set_active(True)
    return s, std_states(s)


@case
def switch_row():
    lb = Gtk.ListBox(); lb.add_css_class('boxed-list'); lb.set_size_request(360, -1)
    r = Adw.SwitchRow(title='Wi-Fi'); lb.append(r)
    return lb, [('rest', (lambda: None, lambda: None))]


@case
def scale():
    s = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, 0, 100, 1); s.set_value(40); s.set_size_request(240, -1)
    st = std_states(s)
    def slider():
        c = s.get_first_child()
        while c is not None:
            if c.get_css_name() == 'trough':
                k = c.get_first_child()
                while k is not None:
                    if k.get_css_name() == 'slider':
                        return k
                    k = k.get_next_sibling()
            c = c.get_next_sibling()
    def sh_on():
        k = slider(); k.set_state_flags(F.PRELIGHT, False)
    def sh_off():
        k = slider(); k.unset_state_flags(F.PRELIGHT)
    def sp_on():
        k = slider(); k.set_state_flags(F.PRELIGHT | F.ACTIVE, False)
    def sp_off():
        k = slider(); k.unset_state_flags(F.PRELIGHT | F.ACTIVE)
    return s, st + [('slider_hover', (sh_on, sh_off)), ('slider_pressed', (sp_on, sp_off))]


@case
def scale_marks():
    s = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, 0, 100, 1); s.set_value(40); s.set_size_request(240, -1)
    for v in (0, 25, 50, 75, 100):
        s.add_mark(v, Gtk.PositionType.BOTTOM, str(v) if v in (0, 100) else None)
    s.set_draw_value(True)
    return s, [('rest', (lambda: None, lambda: None))]


@case
def progress():
    p = Gtk.ProgressBar(); p.set_fraction(0.4)
    return p, [('rest', (lambda: None, lambda: None)), ('disabled', insensitive(p))]


@case
def progress_text():
    p = Gtk.ProgressBar(); p.set_fraction(0.427); p.set_show_text(True)
    return p, [('rest', (lambda: None, lambda: None))]


@case
def progress_pulse():
    p = Gtk.ProgressBar(); p.set_size_request(240, -1); p.set_pulse_step(0.1)
    def on():
        for _ in range(3):
            p.pulse()
    return p, [('pulsed', (on, lambda: None))]


def _scrolled(overlay=True):
    sw = Gtk.ScrolledWindow(); sw.set_size_request(240, 160); sw.set_overlay_scrolling(overlay)
    lb = Gtk.ListBox()
    for i in range(40):
        lb.append(Gtk.Label(label='Row %d' % i, xalign=0))
    sw.set_child(lb)
    return sw


@case
def scroll_overlay():
    sw = _scrolled(True)
    return sw, [('rest', (lambda: None, lambda: None))]


@case
def scroll_classic():
    sw = _scrolled(False)
    def bar():
        c = sw.get_first_child()
        while c is not None:
            if isinstance(c, Gtk.Scrollbar) and c.get_orientation() == Gtk.Orientation.VERTICAL:
                return c
            c = c.get_next_sibling()
    def find(css, w):
        c = w.get_first_child()
        while c is not None:
            if c.get_css_name() == css:
                return c
            r = find(css, c)
            if r:
                return r
            c = c.get_next_sibling()
    st = [('rest', (lambda: None, lambda: None))]
    def h_on(): find('slider', bar()).set_state_flags(F.PRELIGHT, False); bar().set_state_flags(F.PRELIGHT, False)
    def h_off(): find('slider', bar()).unset_state_flags(F.PRELIGHT); bar().unset_state_flags(F.PRELIGHT)
    def p_on(): find('slider', bar()).set_state_flags(F.PRELIGHT | F.ACTIVE, False); bar().set_state_flags(F.PRELIGHT, False)
    def p_off(): find('slider', bar()).unset_state_flags(F.PRELIGHT | F.ACTIVE); bar().unset_state_flags(F.PRELIGHT)
    return sw, st + [('thumb_hover', (h_on, h_off)), ('thumb_pressed', (p_on, p_off))]


@case
def scroll_scrolled_mid():
    sw = _scrolled(False)
    def on():
        a = sw.get_vadjustment(); a.set_value((a.get_upper() - a.get_page_size()) / 2)
    return sw, [('mid', (on, lambda: None))]


@case
def notebook():
    nb = Gtk.Notebook(); nb.set_size_request(360, 120)
    for t in ('First', 'Second', 'Third'):
        nb.append_page(Gtk.Label(label=t + ' page'), Gtk.Label(label=t))
    tabs = []
    def tab(i):
        # the tab widgets are the labels' parents
        return nb.get_tab_label(nb.get_nth_page(i)).get_parent()
    return nb, [('rest', (lambda: None, lambda: None)),
                ('tab2_hover', (lambda: tab(1).set_state_flags(F.PRELIGHT, False), lambda: tab(1).unset_state_flags(F.PRELIGHT))),
                ('tab1_hover', (lambda: tab(0).set_state_flags(F.PRELIGHT, False), lambda: tab(0).unset_state_flags(F.PRELIGHT))),
                ('tab2_pressed', (lambda: tab(1).set_state_flags(F.PRELIGHT | F.ACTIVE, False), lambda: tab(1).unset_state_flags(F.PRELIGHT | F.ACTIVE)))]


def _by_css(w, name, acc=None):
    """The widgets under w whose CSS name is `name`, in the widget tree's order."""
    if acc is None:
        acc = []
    c = w.get_first_child()
    while c is not None:
        if c.get_css_name() == name:
            acc.append(c)
        _by_css(c, name, acc)
        c = c.get_next_sibling()
    return acc


NB_TABS = 12


@case
def notebook_scroll():
    # GN-46's notebook with scrollable tabs: 12 tabs in a 360 px wide notebook (Adw.Clamp holds its width at 360),
    # the overflow arrows per page shown and state; enable-popup false (the default) and true
    nb = Gtk.Notebook(); nb.set_scrollable(True); nb.set_size_request(360, 120)
    for i in range(NB_TABS):
        nb.append_page(Gtk.Label(label='Page %d' % (i + 1)), Gtk.Label(label='Tab %d' % (i + 1)))
    holder = Adw.Clamp(maximum_size=360, tightening_threshold=360); holder.set_child(nb)
    def arrows():
        a = _by_css(nb, 'arrow')
        log('notebook_scroll arrows', len(a), [(x.get_css_name(), list(x.get_css_classes()), flags_str(x.get_state_flags()),
                                                 x.get_sensitive()) for x in a])
        return a
    def page(i):
        def on():
            nb.set_current_page(i)
            log('notebook_scroll page', nb.get_current_page(), 'scrollable', nb.get_scrollable(), 'popup', nb.get_property('enable-popup'))
        return on
    states = []
    for pname, pi in (('first', 0), ('last', NB_TABS - 1)):
        states.append((pname, (page(pi), lambda: None)))
        for ai in range(4):
            for sname, f in (('hover', F.PRELIGHT), ('pressed', F.PRELIGHT | F.ACTIVE)):
                def on(pi=pi, ai=ai, f=f):
                    page(pi)()
                    a = arrows()
                    if ai < len(a):
                        a[ai].set_state_flags(f, False)
                    else:
                        log('notebook_scroll no arrow', ai)
                def off(ai=ai, f=f):
                    a = arrows()
                    if ai < len(a):
                        a[ai].unset_state_flags(f)
                states.append(('%s_arrow%d_%s' % (pname, ai, sname), (on, off)))
    def popup_on():
        nb.set_current_page(0); nb.popup_enable(); arrows()
        log('notebook_scroll popup', nb.get_property('enable-popup'))
    states.append(('popup_enabled', (popup_on, lambda: nb.popup_disable())))
    def unscrolled_on():
        nb.set_scrollable(False); nb.set_current_page(0); arrows()
    states.append(('not_scrollable', (unscrolled_on, lambda: nb.set_scrollable(True))))
    return holder, states


def _notebook_measures(nb, tag):
    """Logs, for the `tabs` node and each tab: its box (compute_bounds, against the window, and against itself:
    the widget's own origin is its content box's corner, so this tells the padding and border before it), its content size
    (get_width / get_height), its allocation (get_allocation, in its parent's coordinates) and gtk_widget_measure
    (minimum and natural), which tell what lies outside each box."""
    for w in _by_css(nb, 'tabs') + _by_css(nb, 'tab'):
        ok, b = w.compute_bounds(nb.get_root())
        oks, bs = w.compute_bounds(w)  # its box in its own coordinates, whose origin is its content box's corner
        a = w.get_allocation()
        mh = w.measure(Gtk.Orientation.HORIZONTAL, -1)
        mv = w.measure(Gtk.Orientation.VERTICAL, -1)
        log('notebook measure', tag, w.get_css_name(), 'box', [b.get_x(), b.get_y(), b.get_width(), b.get_height()] if ok else None,
            'self', [bs.get_x(), bs.get_y(), bs.get_width(), bs.get_height()] if oks else None,
            'content', [w.get_width(), w.get_height()], 'allocation', [a.x, a.y, a.width, a.height],
            'measure_w', list(mh[:2]), 'measure_h', list(mv[:2]))


def _notebook_fill(expand):
    # GN-46's notebook (3 tabs, 360 wide), every tab's tab-expand set before it is shown, so the tabs fill the bar:
    # the gap from the last tab's box to the bar's trailing edge, and the measures of _notebook_measures
    nb = Gtk.Notebook(); nb.set_size_request(360, 120)
    for t in ('First', 'Second', 'Third'):
        nb.append_page(Gtk.Label(label=t + ' page'), Gtk.Label(label=t))
        nb.get_page(nb.get_nth_page(nb.get_n_pages() - 1)).set_property('tab-expand', expand)
    tag = 'expanded' if expand else 'natural'
    return nb, [('rest', (lambda: _notebook_measures(nb, tag), lambda: None))]


@case
def notebook_fill():
    return _notebook_fill(True)


@case
def notebook_natural():
    return _notebook_fill(False)


@case
def tabbar():
    v = box(spacing=0); tv = Adw.TabView(); tb = Adw.TabBar(view=tv); tb.set_autohide(False)
    for t in ('First', 'Second', 'Third'):
        p = tv.append(Gtk.Label(label=t + ' page')); p.set_title(t)
    v.append(tb); v.append(tv); v.set_size_request(480, 120)
    return v, [('rest', (lambda: None, lambda: None))]


def _menu_model():
    m = Gio.Menu()
    s1 = Gio.Menu(); s1.append('New Window', 'app.new'); s1.append('Open…', 'app.open'); m.append_section(None, s1)
    s2 = Gio.Menu(); s2.append('Show Hidden', 'app.hidden'); s2.append('By Name', 'app.sort::name'); s2.append('By Date', 'app.sort::date')
    m.append_section('View', s2)
    sub = Gio.Menu(); sub.append('Recent A', 'app.ra'); sub.append('Recent B', 'app.rb')
    s3 = Gio.Menu(); s3.append_submenu('Recent', sub); s3.append('Quit', 'app.quit'); m.append_section(None, s3)
    return m


def _actions(win):
    g = Gio.SimpleActionGroup()
    for n in ('new', 'open', 'ra', 'rb', 'quit'):
        g.add_action(Gio.SimpleAction.new(n, None))
    g.add_action(Gio.SimpleAction.new_stateful('hidden', None, GLib.Variant('b', True)))
    g.add_action(Gio.SimpleAction.new_stateful('sort', GLib.VariantType.new('s'), GLib.Variant('s', 'name')))
    win.insert_action_group('app', g)
    app = Gtk.Application.get_default()
    return g


POPUPS = []


@case
def menu():
    b = Gtk.MenuButton(label='Menu'); pm = Gtk.PopoverMenu.new_from_model(_menu_model()); b.set_popover(pm)
    def setup_(win):
        _actions(win)
        # accelerators shown in the menu come from the application; set them where an application exists
    def open_():
        pm.popup(); POPUPS.append(pm)
    def item(i):
        rows = []
        def walk(w):
            c = w.get_first_child()
            while c is not None:
                if c.get_css_name() == 'modelbutton':
                    rows.append(c)
                walk(c); c = c.get_next_sibling()
        walk(pm)
        return rows[i] if i < len(rows) else None
    return b, [('open', (open_, lambda: None)),
               ('item_hover', (lambda: item(0).set_state_flags(F.PRELIGHT, False), lambda: item(0).unset_state_flags(F.PRELIGHT))),
               ('item_pressed', (lambda: item(0).set_state_flags(F.PRELIGHT | F.ACTIVE, False), lambda: item(0).unset_state_flags(F.PRELIGHT | F.ACTIVE))),
               ('item_disabled', (lambda: item(1).set_sensitive(False), lambda: item(1).set_sensitive(True)))], setup_


@case
def menubar():
    m = Gio.Menu(); f = Gio.Menu(); f.append('Open', 'app.open'); m.append_submenu('File', f)
    e = Gio.Menu(); e.append('Copy', 'app.new'); m.append_submenu('Edit', e)
    h = Gio.Menu(); h.append('About', 'app.quit'); m.append_submenu('Help', h)
    mb = Gtk.PopoverMenuBar.new_from_model(m); mb.set_size_request(360, -1)
    def first():
        c = mb.get_first_child()
        return c
    return mb, [('rest', (lambda: None, lambda: None)),
                ('item_hover', (lambda: first().set_state_flags(F.PRELIGHT, False), lambda: first().unset_state_flags(F.PRELIGHT)))], _actions


def _listbox(cls=None, n=4):
    lb = Gtk.ListBox(); lb.set_size_request(300, -1)
    if cls:
        lb.add_css_class(cls)
    for i in range(n):
        lb.append(Gtk.Label(label='Item %d' % (i + 1), xalign=0))
    return lb


@case
def listbox_plain():
    lb = _listbox()
    r = lambda i: lb.get_row_at_index(i)
    def sel(): lb.select_row(r(1))
    return lb, [('rest', (lambda: None, lambda: None)), ('row0_hover', flags(r(0), F.PRELIGHT)),
                ('row1_selected', (sel, lambda: lb.unselect_all())),
                ('row1_selected_hover', (lambda: (sel(), r(1).set_state_flags(F.PRELIGHT, False)), lambda: (r(1).unset_state_flags(F.PRELIGHT), lb.unselect_all()))),
                ('row0_pressed', flags(r(0), F.PRELIGHT | F.ACTIVE)), ('row0_focus', focus(r(0))), ('disabled', insensitive(lb))]


@case
def listbox_rich():
    lb = _listbox('rich-list')
    return lb, [('rest', (lambda: None, lambda: None))]


@case
def listbox_boxed():
    lb = Gtk.ListBox(); lb.add_css_class('boxed-list'); lb.set_size_request(360, -1)
    for t in ('Alpha', 'Beta'):
        lb.append(Adw.ActionRow(title=t, subtitle='Subtitle'))
    return lb, [('rest', (lambda: None, lambda: None)), ('row0_hover', flags(lb.get_row_at_index(0), F.PRELIGHT))]


@case
def columnview():
    store = Gio.ListStore.new(Gtk.StringObject)
    for t in ('Charlie', 'alpha', 'Bravo', 'delta'):
        store.append(Gtk.StringObject.new(t))
    cv = Gtk.ColumnView()
    sorter = Gtk.SortListModel.new(store, None)
    selm = Gtk.SingleSelection.new(sorter); cv.set_model(selm)
    for title in ('Name', 'Size'):
        f = Gtk.SignalListItemFactory()
        f.connect('setup', lambda fa, li: li.set_child(Gtk.Label(xalign=0)))
        f.connect('bind', lambda fa, li: li.get_child().set_text(li.get_item().get_string()))
        col = Gtk.ColumnViewColumn(title=title, factory=f); col.set_expand(True)
        col.set_sorter(Gtk.StringSorter.new(Gtk.PropertyExpression.new(Gtk.StringObject, None, 'string')))
        cv.append_column(col)
    sorter.set_sorter(cv.get_sorter())
    cv.set_size_request(320, 180)
    def sort_asc():
        cv.sort_by_column(cv.get_columns().get_item(0), Gtk.SortType.ASCENDING)
    def sort_desc():
        cv.sort_by_column(cv.get_columns().get_item(0), Gtk.SortType.DESCENDING)
    def seps():
        cv.set_show_column_separators(True); cv.set_show_row_separators(True)
    def noseps():
        cv.set_show_column_separators(False); cv.set_show_row_separators(False)
    return cv, [('rest', (lambda: None, lambda: None)), ('sorted_asc', (sort_asc, lambda: None)),
                ('sorted_desc', (sort_desc, lambda: None)), ('separators', (seps, noseps))]


@case
def sidebar_nav():
    lb = _listbox('navigation-sidebar')
    lb.select_row(lb.get_row_at_index(1))
    r = lambda i: lb.get_row_at_index(i)
    return lb, [('rest', (lambda: None, lambda: None)), ('row0_hover', flags(r(0), F.PRELIGHT)),
                ('row1_selected_hover', flags(r(1), F.PRELIGHT)), ('row1_selected_pressed', flags(r(1), F.PRELIGHT | F.ACTIVE))]


@case
def adw_sidebar():
    sb = Adw.Sidebar()
    sec = Adw.SidebarSection(title='Places')
    for t, ic in (('Home', 'user-home-symbolic'), ('Documents', 'folder-documents-symbolic'), ('Music', 'folder-music-symbolic')):
        it = Adw.SidebarItem(title=t, icon_name=ic); sec.append(it)
    sb.append(sec)
    sec2 = Adw.SidebarSection(title='Devices')
    sec2.append(Adw.SidebarItem(title='Disk', icon_name='drive-harddisk-symbolic')); sb.append(sec2)
    sb.set_size_request(260, 300)
    return sb, [('rest', (lambda: None, lambda: None))]


@case
def statusbar():
    sb = Gtk.Statusbar(); sb.push(0, 'Ready'); sb.set_size_request(300, -1)
    return sb, [('rest', (lambda: None, lambda: None))]


def _statusbar_inner(sb):
    inner = sb.get_first_child()
    log('statusbar inner', type(inner).__name__, inner.get_css_name(), list(inner.get_css_classes()),
        'spacing', inner.get_spacing() if isinstance(inner, Gtk.Box) else 'not a GtkBox')
    return inner


def _spacing_states(inner):
    # the gap with the inner box's spacing property at 0 and at 20 tells the property's share from the stylesheet's
    def set_(v):
        def on():
            old = inner.get_spacing(); inner.set_spacing(v); log('statusbar spacing', old, '->', inner.get_spacing())
        return on
    sp0 = inner.get_spacing()
    return [('spacing0', (set_(0), set_(sp0))), ('spacing20', (set_(20), set_(sp0)))]


@case
def statusbar_label2():
    # GN-52's status bar with a second label ("Ln 1") appended to its inner box
    sb = Gtk.Statusbar(); sb.push(0, 'Ready'); sb.set_size_request(300, -1)
    inner = _statusbar_inner(sb)
    inner.append(Gtk.Label(label='Ln 1'))
    return sb, [('rest', (lambda: None, lambda: None))] + _spacing_states(inner)


@case
def statusbar_toggle():
    # GN-52's status bar with a flat toggle button holding a 16 px icon as its inner box's second child
    sb = Gtk.Statusbar(); sb.push(0, 'Ready'); sb.set_size_request(300, -1)
    inner = _statusbar_inner(sb)
    t = Gtk.ToggleButton(icon_name='format-text-bold-symbolic'); t.add_css_class('flat')
    inner.append(t)
    def checked(extra=None):
        def on():
            t.set_active(True)
            if extra is not None:
                t.set_state_flags(extra, False)
        def off():
            if extra is not None:
                t.unset_state_flags(extra)
            t.set_active(False)
        return (on, off)
    return sb, std_states(t) + [('checked', checked()), ('checked_hover', checked(F.PRELIGHT)),
                                ('checked_pressed', checked(F.PRELIGHT | F.ACTIVE))] + _spacing_states(inner)


@case
def dropdown():
    d = Gtk.DropDown.new_from_strings(['One', 'Two', 'Three'])
    def open_():
        d.activate()
    return d, std_states(d) + [('open', (open_, lambda: None))]


@case
def toggle_group():
    tg = Adw.ToggleGroup()
    for n in ('Day', 'Week', 'Month'):
        tg.add(Adw.Toggle(label=n, name=n))
    tg.set_active_name('Week')
    def toggles():
        out = []
        c = tg.get_first_child()
        while c is not None:
            out.append(c); c = c.get_next_sibling()
        return out
    return tg, [('rest', (lambda: None, lambda: None)),
                ('t0_hover', (lambda: toggles()[0].set_state_flags(F.PRELIGHT, False), lambda: toggles()[0].unset_state_flags(F.PRELIGHT))),
                ('t1_hover', (lambda: toggles()[1].set_state_flags(F.PRELIGHT, False), lambda: toggles()[1].unset_state_flags(F.PRELIGHT))),
                ('t0_pressed', (lambda: toggles()[0].set_state_flags(F.PRELIGHT | F.ACTIVE, False), lambda: toggles()[0].unset_state_flags(F.PRELIGHT | F.ACTIVE))),
                ('t1_focus', (lambda: focus(toggles()[1])[0](), lambda: focus(toggles()[1])[1]())),
                ('disabled', insensitive(tg))]


@case
def toggle_group_icons():
    tg = Adw.ToggleGroup()
    for n in ('view-list-symbolic', 'view-grid-symbolic'):
        tg.add(Adw.Toggle(icon_name=n, name=n))
    tg.set_active_name('view-grid-symbolic')
    return tg, [('rest', (lambda: None, lambda: None))]


@case
def expander_row():
    lb = Gtk.ListBox(); lb.add_css_class('boxed-list'); lb.set_size_request(360, -1)
    er = Adw.ExpanderRow(title='Advanced', subtitle='More options')
    er.add_row(Adw.ActionRow(title='Inner'))
    lb.append(er); lb.append(Adw.ActionRow(title='Below'))
    def header():
        # the header row is the first activatable row widget inside the expander
        def walk(w):
            c = w.get_first_child()
            while c is not None:
                if 'header' in c.get_css_classes() or c.get_css_name() == 'row' and c is not er:
                    return c
                r = walk(c)
                if r:
                    return r
                c = c.get_next_sibling()
        return walk(er)
    return lb, [('collapsed', (lambda: None, lambda: None)),
                ('header_hover', (lambda: header().set_state_flags(F.PRELIGHT, False), lambda: header().unset_state_flags(F.PRELIGHT))),
                ('expanded', (lambda: er.set_expanded(True), lambda: er.set_expanded(False)))]


@case
def gtk_expander():
    ex = Gtk.Expander(label='Details'); ex.set_child(Gtk.Label(label='Hidden content'))
    return ex, [('collapsed', (lambda: None, lambda: None)), ('hover', flags(ex, F.PRELIGHT)),
                ('expanded', (lambda: ex.set_expanded(True), lambda: ex.set_expanded(False)))]


@case
def card():
    c = box(); c.add_css_class('card'); c.set_size_request(200, 80)
    c.append(Gtk.Label(label='Card'))
    return c, [('rest', (lambda: None, lambda: None))]


@case
def card_button():
    b = Gtk.Button(label='Activatable card'); b.add_css_class('card'); b.set_size_request(200, 80)
    return b, std_states(b)


@case
def popover():
    b = Gtk.Button(label='Anchor'); p = Gtk.Popover(); p.set_child(Gtk.Label(label='Popover text')); p.set_parent(b)
    def open_():
        p.popup(); POPUPS.append(p)
    return b, [('open', (open_, lambda: None))]


@case
def popover_noarrow():
    b = Gtk.Button(label='Anchor'); p = Gtk.Popover(); p.set_has_arrow(False); p.set_child(Gtk.Label(label='Popover text')); p.set_parent(b)
    def open_():
        p.popup(); POPUPS.append(p)
    return b, [('open', (open_, lambda: None))]


@case
def alert_dialog():
    holder = box(); holder.set_size_request(640, 480)
    d = Adw.AlertDialog(heading='Replace File?', body='A file with this name already exists.')
    d.add_response('cancel', 'Cancel'); d.add_response('replace', 'Replace')
    d.set_response_appearance('replace', Adw.ResponseAppearance.DESTRUCTIVE)
    d.set_default_response('cancel'); d.set_close_response('cancel')
    def open_():
        d.present(holder)
    return holder, [('open', (open_, lambda: None))]


@case
def alert_dialog_long():
    holder = box(); holder.set_size_request(900, 600)
    d = Adw.AlertDialog(heading='A heading', body='A long body text. ' * 30)
    d.add_response('cancel', 'Cancel'); d.add_response('ok', 'OK'); d.set_response_appearance('ok', Adw.ResponseAppearance.SUGGESTED)
    def open_():
        d.present(holder)
    return holder, [('open', (open_, lambda: None))]


@case
def adw_dialog():
    holder = box(); holder.set_size_request(800, 560)
    d = Adw.Dialog(title='Preferences'); d.set_content_width(360); d.set_content_height(200)
    tv = Adw.ToolbarView(); tv.add_top_bar(Adw.HeaderBar()); tv.set_content(Gtk.Label(label='Content'))
    d.set_child(tv)
    def open_():
        d.present(holder)
    return holder, [('open', (open_, lambda: None))]


@case
def spinner():
    h = box(Gtk.Orientation.HORIZONTAL, 24)
    for s in (16, 32, 64):
        sp = Adw.Spinner(); sp.set_size_request(s, s); h.append(sp)
    return h, [('rest', (lambda: None, lambda: None))]


@case
def paned():
    p = Gtk.Paned(orientation=Gtk.Orientation.HORIZONTAL); p.set_size_request(300, 100)
    p.set_start_child(Gtk.Label(label='Left')); p.set_end_child(Gtk.Label(label='Right')); p.set_position(150)
    def sep():
        c = p.get_first_child()
        while c is not None:
            if c.get_css_name() == 'separator':
                return c
            c = c.get_next_sibling()
    return p, [('rest', (lambda: None, lambda: None)),
               ('sep_hover', (lambda: sep().set_state_flags(F.PRELIGHT, False), lambda: sep().unset_state_flags(F.PRELIGHT))),
               ('wide', (lambda: p.set_wide_handle(True), lambda: p.set_wide_handle(False)))]


@case
def separator():
    v = box(spacing=0); v.set_size_request(200, -1)
    v.append(Gtk.Label(label='Above')); v.append(Gtk.Separator()); v.append(Gtk.Label(label='Below'))
    return v, [('rest', (lambda: None, lambda: None))]


@case
def linkbutton():
    l = Gtk.LinkButton.new_with_label('https://example.org/', 'A link')
    return l, std_states(l) + [('visited', (lambda: l.set_visited(True), lambda: l.set_visited(False)))]


@case
def label_link():
    l = Gtk.Label(); l.set_markup('Text with <a href="https://example.org/">a link</a> inside')
    return l, [('rest', (lambda: None, lambda: None))]


@case
def frame():
    f = Gtk.Frame(label='Group'); f.set_child(Gtk.Label(label='Inside the frame')); f.set_size_request(240, 90)
    return f, [('rest', (lambda: None, lambda: None))]


@case
def prefs_group():
    g = Adw.PreferencesGroup(title='Appearance', description='How things look'); g.add(Adw.ActionRow(title='Theme'))
    g.set_size_request(360, -1)
    return g, [('rest', (lambda: None, lambda: None))]


@case
def banner():
    b = Adw.Banner(title='There is an update', button_label='Restart'); b.set_revealed(True); b.set_size_request(480, -1)
    return b, [('rest', (lambda: None, lambda: None))]


@case
def shortcut_label():
    h = box(Gtk.Orientation.HORIZONTAL, 24)
    h.append(Gtk.ShortcutLabel(accelerator='<Control>q'))
    if hasattr(Adw, 'ShortcutLabel'):
        h.append(Adw.ShortcutLabel(accelerator='<Control>q'))
    return h, [('rest', (lambda: None, lambda: None))]


@case
def view_switcher_badge():
    v = box(spacing=0); st = Adw.ViewStack()
    p1 = st.add_titled_with_icon(Gtk.Label(label='A'), 'a', 'Inbox', 'mail-unread-symbolic'); p1.set_badge_number(3); p1.set_needs_attention(True)
    st.add_titled_with_icon(Gtk.Label(label='B'), 'b', 'Sent', 'mail-send-symbolic')
    sw = Adw.ViewSwitcher(stack=st, policy=Adw.ViewSwitcherPolicy.WIDE)
    v.append(sw); v.append(st)
    out = [v]
    if hasattr(Adw, 'InlineViewSwitcher'):
        isw = Adw.InlineViewSwitcher(stack=st); v.append(isw)
    return v, [('rest', (lambda: None, lambda: None))]


@case
def calendar():
    c = Gtk.Calendar(); c.select_day(GLib.DateTime.new_local(2026, 12, 24, 12, 0, 0))
    return c, [('rest', (lambda: None, lambda: None)), ('focus', focus(c))]


@case
def rich_label():
    l = Gtk.Label(); l.set_markup('Run <tt>cargo build</tt> and <b>bold</b> text'); l.set_wrap(True)
    return l, [('rest', (lambda: None, lambda: None))]


@case
def mnemonic():
    b = Gtk.Button.new_with_mnemonic('_Open'); c = Gtk.CheckButton.new_with_mnemonic('_Wrap')
    v = box(); v.append(b); v.append(c)
    def show():
        b.get_root().set_mnemonics_visible(True)
    return v, [('hidden', (lambda: None, lambda: None)), ('shown', (show, lambda: b.get_root().set_mnemonics_visible(False)))]


@case
def header_window():
    # the header bar and caption buttons, drawn in the window as GNOME's applications do (no window manager runs,
    # so GTK's frame shadow is not drawn: see probe-passes.md)
    tv = Adw.ToolbarView(); hb = Adw.HeaderBar(); hb.set_title_widget(Adw.WindowTitle(title='Files', subtitle='Home'))
    hb.pack_start(Gtk.Button(icon_name='go-previous-symbolic')); hb.pack_end(Gtk.MenuButton(icon_name='open-menu-symbolic'))
    tv.add_top_bar(hb); tv.set_content(Gtk.Label(label='Content')); tv.set_size_request(560, 200)
    return tv, [('rest', (lambda: None, lambda: None))]


def run_case(name):
    fn = CASES[name]
    r = fn()
    root, states = r[0], r[1]
    setup_ = r[2] if len(r) > 2 else None
    win = Gtk.Window(); win.set_title(name)
    outer = Gtk.Box(); outer.set_margin_top(40); outer.set_margin_bottom(40); outer.set_margin_start(40); outer.set_margin_end(40)
    outer.set_halign(Gtk.Align.START); outer.set_valign(Gtk.Align.START)
    outer.append(root); win.set_child(outer)
    if setup_:
        setup_(win)
    win.present()
    runner = Runner(wait=int(os.environ.get('SHEET_WAIT', '600')))
    meas = {}
    def m():
        meas['measure'] = measure(root)
    runner.add(m, wait=300)
    for sname, (on, off) in states:
        def do(sname=sname, on=on):
            POPUPS.clear()
            on()
        def dump(sname=sname, off=off):
            base = os.path.join(OUT, '%s__%s' % (name, sname))
            save_node(win, base)
            if SHOT:
                ov = shellio.no_overview()
                if ov[0] is not False:
                    log('overview shown before the shot', name, sname, ov)
                log('shot', name, sname, shellio.shot_window(name, base + '.screen.png'))
            t = {'case': name, 'state': sname, 'window': tree(win, win), 'measure': meas.get('measure')}
            def popovers(w, acc):
                c = w.get_first_child()
                while c is not None:
                    if isinstance(c, Gtk.Popover) and c.get_mapped() and c not in acc:
                        acc.append(c)
                    popovers(c, acc)
                    c = c.get_next_sibling()
                return acc
            for pp in popovers(win, []):
                if pp not in POPUPS:
                    POPUPS.append(pp)
            for i, pp in enumerate(list(POPUPS)):
                save_node(pp, base + '@popup%d' % i)
                t['popup%d' % i] = tree(pp, pp)
            # every other native surface open now (a drop-down's list, a dialog's own surface)
            json.dump(t, open(base + '.tree.json', 'w'), indent=1)
            off()
            for pp in list(POPUPS):
                try:
                    pp.popdown()
                except Exception:
                    pass
            log('dumped', name, sname)
        runner.add(do)
        runner.add(dump, wait=300)
    runner.add(lambda: win.destroy(), wait=200)
    runner.run()


names = [n for n in CASES if not ONLY or n in ONLY]
for n in names:
    try:
        run_case(n)
    except Exception as ex:
        import traceback
        log('CASE ERROR', n, ex); traceback.print_exc()
log('done')
