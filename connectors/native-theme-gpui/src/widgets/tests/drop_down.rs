//! G8's tests for the drop-down (0.8.3 spec, the gpui part, G8, Tests):
//! the trigger's field and arrow column, the open list's panel, its place
//! and rows, the keys of `QComboBox` (K185), a disabled row, the choices
//! reported, the pointer moving the current row (K132), and the matched
//! text's mark.

use std::time::Duration;

use gpui::{Focusable as _, Hsla, SharedString};
use gpui_component::IndexPath;
use gpui_component::searchable_list::{SearchableListItem, SearchableVec};
use native_theme::WidgetState;

use super::*;

#[path = "drop_down_keys.rs"]
mod toolkit_keys;

/// A row of the tests' lists, disabled where `off`.
#[derive(Clone)]
struct Item {
    title: SharedString,
    off: bool,
}

impl SearchableListItem for Item {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.title.clone()
    }

    fn value(&self) -> &SharedString {
        &self.title
    }

    fn disabled(&self) -> bool {
        self.off
    }
}

/// Eleven titles: one more than kde-breeze's `combo_box.max_rows`.
const NAMES: [&str; 11] = [
    "Adwaita",
    "Breeze",
    "Cinnamon",
    "Dracula",
    "Elementary",
    "Fluent",
    "Gruvbox",
    "Moka",
    "Nord",
    "Oxygen",
    "Papirus",
];

type State = Entity<DropDownState<SearchableVec<Item>>>;

/// What a drop-down's window keeps: its state, the values handed to each
/// `on_change`, and how many Enter presses reached the parent.
struct Opened {
    state: Rc<RefCell<Option<State>>>,
    log: Rc<RefCell<Vec<Vec<SharedString>>>>,
    enters: Rc<Cell<usize>>,
}

impl Opened {
    fn state(&self) -> State {
        self.state.borrow().clone().expect("the state was made")
    }
}

/// How a test's drop-down is set up.
#[derive(Clone)]
struct Setup {
    preset: Preset,
    ctx: ThemeContext,
    /// The rows, the first `count` of `names`, [`NAMES`] but where a test
    /// needs others.
    names: &'static [&'static str],
    count: usize,
    /// The disabled row.
    off: Option<usize>,
    /// The row chosen at the start.
    chosen: Option<usize>,
    multiple: bool,
    disabled: bool,
    /// Searchable, with the matches marked.
    searched: bool,
    /// The trigger's top, in the window.
    top: f32,
    /// What is changed in the preset's resolved theme before it is installed.
    edit: fn(&mut native_theme::ResolvedTheme),
}

impl Setup {
    fn kde() -> Self {
        Self {
            preset: Preset::KdeBreeze,
            ctx: ThemeContext::light(),
            names: &NAMES,
            count: NAMES.len(),
            off: None,
            chosen: Some(0),
            multiple: false,
            disabled: false,
            searched: false,
            top: 20.0,
            edit: |_| {},
        }
    }
}

/// A window drawing a drop-down "dd" 150 wide as `setup` says.
fn drop_window(cx: &mut TestAppContext, setup: Setup) -> (&mut VisualTestContext, Opened) {
    let opened = Opened {
        state: Rc::new(RefCell::new(None)),
        log: Rc::new(RefCell::new(Vec::new())),
        enters: Rc::new(Cell::new(0)),
    };
    let (slot, log, enters) = (
        opened.state.clone(),
        opened.log.clone(),
        opened.enters.clone(),
    );
    let items: Vec<Item> = setup
        .names
        .iter()
        .take(setup.count)
        .enumerate()
        .map(|(ix, title)| Item {
            title: (*title).into(),
            off: Some(ix) == setup.off,
        })
        .collect();
    let cx = window_with_resolved(
        cx,
        setup.preset,
        setup.ctx.clone(),
        setup.edit,
        Box::new(move |window, cx| {
            let items = items.clone();
            let state = window.use_keyed_state("dd-state", cx, move |window, cx| {
                DropDownState::new(
                    SearchableVec::new(items),
                    setup
                        .chosen
                        .map(|row| IndexPath::default().row(row))
                        .into_iter()
                        .collect(),
                    window,
                    cx,
                )
            });
            *slot.borrow_mut() = Some(state.clone());
            let (log, enters) = (log.clone(), enters.clone());
            div()
                .size_full()
                .relative()
                .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                    if event.keystroke.key == "enter" {
                        enters.set(enters.get() + 1);
                    }
                })
                .child(
                    div()
                        .absolute()
                        .top(px(setup.top))
                        .left(px(20.))
                        .w(px(150.))
                        .child(
                            DropDown::new(&state)
                                .id("dd")
                                .placeholder("Pick one")
                                .multiple(setup.multiple)
                                .disabled(setup.disabled)
                                .searchable(setup.searched)
                                .highlight_matches(setup.searched)
                                .on_change(move |values, _, cx| {
                                    // An application may change the state.
                                    state.update(cx, |_, cx| cx.notify());
                                    log.borrow_mut().push(values.to_vec())
                                }),
                        ),
                )
                .into_any_element()
        }),
    );
    (cx, opened)
}

/// Draws, lets every fade end, and draws again.
fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    redraw(cx);
    cx.executor().advance_clock(Duration::from_millis(1000));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    redraw(cx);
}

/// A key pressed and released on the focused element, then everything it
/// set off run and the window drawn again.
fn press(cx: &mut VisualTestContext, key: &str) {
    activate_key(cx, key);
    settle(cx);
}

/// The last quad painted exactly over `b` (logical) with a line.
fn framed(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Option<gpui::Quad> {
    cx.update(|window, _| {
        let b = b.scale(window.scale_factor());
        let near = |x: f32, y: f32| (x - y).abs() < 0.01;
        part_quads(window).into_iter().rfind(|q| {
            near(q.bounds.origin.x.0, b.origin.x.0)
                && near(q.bounds.origin.y.0, b.origin.y.0)
                && near(q.bounds.size.width.0, b.size.width.0)
                && near(q.bounds.size.height.0, b.size.height.0)
                && q.border_widths.top.0 > 0.0
        })
    })
}

/// The last quad painted exactly over `b` (logical).
fn filled(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Option<gpui::Quad> {
    cx.update(|window, _| {
        let b = b.scale(window.scale_factor());
        let near = |x: f32, y: f32| (x - y).abs() < 0.01;
        part_quads(window).into_iter().rfind(|q| {
            near(q.bounds.origin.x.0, b.origin.x.0)
                && near(q.bounds.origin.y.0, b.origin.y.0)
                && near(q.bounds.size.width.0, b.size.width.0)
                && near(q.bounds.size.height.0, b.size.height.0)
        })
    })
}

fn same(a: Hsla, b: Hsla) -> bool {
    let bits = |c: Hsla| {
        let c = c.to_rgb();
        [c.r, c.g, c.b, c.a].map(|v| (v * 255.0).round() as u8)
    };
    bits(a) == bits(b)
}

fn fill_of(part: &native_theme::PartStyle) -> Hsla {
    crate::fill(part, "fill").expect("a stated fill")
}

/// The field of a drop-down whose box is `b` under `r`: the box less
/// `combo_box.field(NONE).margin` (K250, K254).
fn field_in(b: Bounds<Pixels>, r: &native_theme::ResolvedTheme) -> Bounds<Pixels> {
    let m = r.combo_box.field(WidgetState::NONE).margin;
    Bounds::from_corners(
        point(b.left() + px(m.left), b.top() + px(m.top)),
        point(b.right() - px(m.right), b.bottom() - px(m.bottom)),
    )
}

fn line_of(part: &native_theme::PartStyle) -> Hsla {
    crate::stroke_color_of(part).expect("a stated line")
}

/// Opens the list by a click on the trigger.
fn open(cx: &mut VisualTestContext) {
    let trigger = bounds(cx, "dd");
    cx.simulate_click(centre(trigger), Modifiers::default());
    settle(cx);
}

/// The field is `combo_box.field` at rest, disabled and open, in both
/// schemes, as tall as its least height; the arrow's column is
/// `arrow_area_width` wide, `arrow_inset` from the field's trailing edge
/// (K250: Breeze's line of 1, not the 1.001 pen).
#[gpui::test]
fn the_trigger_is_the_field_part_with_its_arrow_column(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        check_trigger(cx, &ctx);
    }
}

/// [`the_trigger_is_the_field_part_with_its_arrow_column`] in `ctx`.
fn check_trigger(cx: &mut TestAppContext, ctx: &ThemeContext) {
    let r = preset_resolved(Preset::KdeBreeze, ctx);
    let field = |s: WidgetState| r.combo_box.field(s);
    for (disabled, opened, state) in [
        (false, false, WidgetState::NONE),
        (true, false, WidgetState::DISABLED),
        (false, true, WidgetState::OPEN),
    ] {
        let (cx, _) = drop_window(
            cx,
            Setup {
                ctx: ctx.clone(),
                disabled,
                ..Setup::kde()
            },
        );
        cx.simulate_mouse_move(point(px(600.), px(600.)), None, Modifiers::default());
        settle(cx);
        if opened {
            open(cx);
            cx.simulate_mouse_move(point(px(600.), px(600.)), None, Modifiers::default());
            settle(cx);
        }
        let trigger = field_in(bounds(cx, "dd"), &r);
        let quad = framed(cx, trigger).expect("the field is painted with its line");
        let want = field(state);
        assert!(
            quad.background
                .as_solid()
                .is_some_and(|c| same(c, fill_of(&want))),
            "{state:?}: the field's fill"
        );
        assert!(
            same(quad.border_color, line_of(&want)),
            "{state:?}: the field's line"
        );
        assert_eq!(
            Some(f32::from(trigger.size.height)),
            field(WidgetState::NONE).min_size[1],
            "{state:?}: the least height"
        );
        let arrow = bounds(cx, "dd-arrow");
        let inset = r
            .combo_box
            .arrow_inset
            .expect("kde-breeze states arrow_inset");
        assert_eq!(
            Some(f32::from(arrow.size.width)),
            r.combo_box.arrow_area_width,
            "the arrow's column"
        );
        assert_eq!(
            arrow.origin.x + arrow.size.width,
            trigger.origin.x + trigger.size.width - px(inset),
            "the column arrow_inset from the field's edge"
        );
        // K250, from the widget's edge: the column ends 2 in, its centre
        // (the arrow's) 12, its leading edge 22.
        let edge = bounds(cx, "dd").right();
        let from_edge = |x: Pixels| f32::from(edge - x);
        assert_eq!(from_edge(arrow.right()), 2.0, "K250: the column's end");
        assert_eq!(
            from_edge(arrow.center().x),
            12.0,
            "K250: the arrow's centre"
        );
        assert_eq!(
            from_edge(arrow.left()),
            22.0,
            "K250: the column's leading edge"
        );
    }
}

/// Backlog 3564: under the pointer the field is `combo_box.field(HOVER)`, its
/// fill and its line, in both schemes, and at rest again once the pointer has
/// left. gpui-component's own `Select` has no hovered look (1.2.0
/// `select.rs`).
#[gpui::test]
fn the_field_under_the_pointer_is_the_hovered_one(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let (rest, hovered) = (
            r.combo_box.field(WidgetState::NONE),
            r.combo_box.field(WidgetState::HOVER),
        );
        assert!(
            !same(line_of(&rest), line_of(&hovered)),
            "precondition: kde-breeze tells the two lines apart"
        );
        let (cx, _) = drop_window(
            cx,
            Setup {
                ctx: ctx.clone(),
                ..Setup::kde()
            },
        );
        let trigger = field_in(bounds(cx, "dd"), &r);
        for (at, want, what) in [
            (point(px(600.), px(600.)), &rest, "before"),
            (centre(trigger), &hovered, "under the pointer"),
            (point(px(600.), px(600.)), &rest, "after"),
        ] {
            cx.simulate_mouse_move(at, None, Modifiers::default());
            settle(cx);
            let quad = framed(cx, trigger).expect("the field is painted with its line");
            assert!(
                quad.background
                    .as_solid()
                    .is_some_and(|c| same(c, fill_of(want))),
                "{:?}, {what}: the field's fill",
                ctx.scheme
            );
            assert!(
                same(quad.border_color, line_of(want)),
                "{:?}, {what}: the field's line",
                ctx.scheme
            );
        }
    }
}

/// windows-11 states a column of its own (38) and no `marks.arrow`.
#[gpui::test]
fn the_arrow_column_is_each_themes(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let (cx, _) = drop_window(
        cx,
        Setup {
            preset: Preset::Windows11,
            ..Setup::kde()
        },
    );
    settle(cx);
    let arrow = bounds(cx, "dd-arrow");
    assert_eq!(
        Some(f32::from(arrow.size.width)),
        r.combo_box.arrow_area_width
    );
}

/// `DropDown::on_part_bounds` hands over the field, its text and its arrow,
/// each once a frame: the text as wide as its letters and not as its room,
/// at the room's start, the arrow in the middle of its column, as large as
/// the theme draws it; the widget is laid out as one nobody observes is.
/// Without its two parts only the field is handed over.
#[gpui::test]
fn the_field_hands_over_its_text_and_its_arrow(cx: &mut TestAppContext) {
    type Seen = Rc<RefCell<Vec<(Part, Bounds<Pixels>)>>>;
    let seen: Seen = Rc::new(RefCell::new(Vec::new()));
    let kept = seen.clone();
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let item = |title: &'static str| Item {
                title: title.into(),
                off: false,
            };
            let state = window.use_keyed_state("dd-state", cx, move |window, cx| {
                DropDownState::new(
                    SearchableVec::new(vec![item("Nord")]),
                    vec![IndexPath::default()],
                    window,
                    cx,
                )
            });
            let plain = window.use_keyed_state("plain-state", cx, move |window, cx| {
                DropDownState::new(
                    SearchableVec::new(vec![item("Nord")]),
                    vec![IndexPath::default()],
                    window,
                    cx,
                )
            });
            let kept = kept.clone();
            let observer: PartBounds =
                Rc::new(move |part, bounds, _, _| kept.borrow_mut().push((part, bounds)));
            div()
                .w(px(150.))
                .child(DropDown::new(&state).id("dd").on_part_bounds(observer))
                .child(DropDown::new(&plain).id("plain"))
                .into_any_element()
        }),
    );
    settle(cx);
    seen.borrow_mut().clear();
    repaint(cx);
    let parts = seen.borrow().clone();
    let of = |part: Part| -> Bounds<Pixels> {
        let found: Vec<_> = parts.iter().filter(|(p, _)| *p == part).collect();
        match found.as_slice() {
            [(_, bounds)] => *bounds,
            _ => panic!("{part:?} once a frame: {parts:?}"),
        }
    };
    let (field, text, mark) = (of(Part::Frame), of(Part::Label), of(Part::Mark));
    let (room, column) = (bounds(cx, "dd-label"), bounds(cx, "dd-arrow"));
    assert!(
        field.contains(&text.center()) && field.contains(&mark.center()),
        "{text:?} and {mark:?} in {field:?}"
    );
    assert_eq!(text.left(), room.left(), "at the room's start");
    assert!(
        text.size.width > Pixels::ZERO && text.size.width < room.size.width,
        "{text:?}, its room {room:?}"
    );
    assert!(
        (f32::from(mark.center().x) - f32::from(column.center().x)).abs() <= 0.5,
        "{mark:?} in {column:?}"
    );
    assert_eq!(
        mark.size.width,
        px(r.combo_box.chevron(WidgetState::NONE).size),
        "the arrow's size"
    );
    for (observed, plain) in [("dd-label", "plain-label"), ("dd-arrow", "plain-arrow")] {
        let (observed, plain) = (bounds(cx, observed), bounds(cx, plain));
        assert_eq!(observed.size, plain.size);
        assert_eq!(observed.left(), plain.left());
    }
}

/// The open list is `combo_box.list` (K131, K2, K132): its fill and line,
/// touching the field's lower edge and 1 px wider at each side (its side
/// margins), ten rows of eleven, the first 31 high and the others 30 (K982),
/// from the panel's outer edge; `popover.panel` where a theme states no list.
#[gpui::test]
fn the_open_list_is_the_list_part(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (v, _) = drop_window(cx, Setup::kde());
    settle(v);
    open(v);
    let trigger = field_in(bounds(v, "dd"), &r);
    let panel = bounds(v, "native-drop-down-panel");
    let list = r.combo_box.list(WidgetState::NONE);
    let quad = framed(v, panel).expect("the panel is painted with its line");
    assert!(
        quad.background
            .as_solid()
            .is_some_and(|c| same(c, fill_of(&list))),
        "the panel's fill"
    );
    assert!(same(quad.border_color, line_of(&list)), "the panel's line");
    assert_eq!(
        panel.origin.y,
        trigger.origin.y + trigger.size.height,
        "touching"
    );
    assert_eq!(
        panel.origin.x,
        trigger.origin.x + px(list.margin.left),
        "the left margin"
    );
    assert_eq!(
        panel.size.width,
        trigger.size.width - px(list.margin.left + list.margin.right),
        "the side margins"
    );
    let row = bounds(v, "native-drop-row-0-0");
    assert_eq!(f32::from(row.size.height), 31.0, "K982: the first row");
    let second = bounds(v, "native-drop-row-0-1");
    assert_eq!(f32::from(second.size.height), 30.0, "K132: rows 30 high");
    assert_eq!(row.origin.x, panel.origin.x, "rows from the outer edge");
    assert_eq!(f32::from(panel.size.height), 301.0, "ten rows of eleven");

    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    assert!(r.combo_box.list(WidgetState::NONE).stated.is_empty());
    let (cx, _) = drop_window(
        cx,
        Setup {
            preset: Preset::Material3,
            ..Setup::kde()
        },
    );
    settle(cx);
    open(cx);
    let panel = bounds(cx, "native-drop-down-panel");
    let quad = filled(cx, panel).expect("the panel is painted");
    assert!(
        quad.background
            .as_solid()
            .is_some_and(|c| same(c, fill_of(&r.popover.panel))),
        "material-3: the popover's panel"
    );
}

/// At the window's lower edge the list opens above, touching the field's
/// upper edge.
#[gpui::test]
fn the_list_opens_above_at_the_lower_edge(cx: &mut TestAppContext) {
    let height = {
        let (v, _) = drop_window(cx, Setup::kde());
        v.update(|window, _| f32::from(window.viewport_size().height))
    };
    let (cx, _) = drop_window(
        cx,
        Setup {
            top: height - 40.0,
            ..Setup::kde()
        },
    );
    settle(cx);
    open(cx);
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let trigger = field_in(bounds(cx, "dd"), &r);
    let panel = bounds(cx, "native-drop-down-panel");
    assert_eq!(panel.origin.y + panel.size.height, trigger.origin.y);
}

/// kde-breeze's drop-down box is K254's widget, its field 1 inside it
/// (`combo_box.field`'s margin, K250): the box the field's least height and
/// 2 high, 2 wider than the field, the field's frame drawn 1 inside it and
/// nothing over the margin; a press in the margin opens the list, which
/// hangs from the field: from the box's left edge to its right one (the
/// list's side margins of -1), from the field's foot, the box's last row.
#[gpui::test]
fn a_drop_downs_box_is_k254s_widget_its_field_1_inside(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let field = r.combo_box.field(WidgetState::NONE);
    assert_eq!(field.margin, native_theme::Edges::all(1.0), "K250");
    let least = field.min_size[1].expect("a least height");
    let (cx, _) = drop_window(cx, Setup::kde());
    settle(cx);
    let at = bounds(cx, "dd");
    assert_eq!(f32::from(at.size.height), least + 2.0, "the box");
    let inner = field_in(at, &r);
    assert_eq!(inner.size.height, at.size.height - px(2.0));
    assert!(framed(cx, inner).is_some(), "the frame 1 inside the box");
    assert!(filled(cx, at).is_none(), "nothing over the margin");
    cx.simulate_click(
        point(at.left() + px(0.5), at.center().y),
        Modifiers::default(),
    );
    settle(cx);
    assert!(
        cx.debug_bounds("native-drop-down-panel").is_some(),
        "a press in the margin opens"
    );
    let panel = bounds(cx, "native-drop-down-panel");
    assert_eq!(
        (panel.left(), panel.right(), panel.top()),
        (at.left(), at.right(), at.bottom() - px(1.0)),
        "the list from the field"
    );
}

/// K185, closed: Down, Up, Alt+Up, End, Home and a letter choose without
/// opening; Enter reaches the parent; Space, Alt+Down and F4 open.
#[gpui::test]
fn the_closed_keys_are_qcomboboxs(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(cx, Setup::kde());
    settle(cx);
    focus_next(cx);
    settle(cx);
    let state = opened.state();
    let chosen =
        |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).selected_value().cloned());
    for (key, want) in [
        ("down", "Breeze"),
        ("pagedown", "Cinnamon"),
        ("up", "Breeze"),
        ("end", "Papirus"),
        ("home", "Adwaita"),
        ("n", "Nord"),
        ("pageup", "Moka"),
        ("alt-up", "Gruvbox"),
    ] {
        press(cx, key);
        assert_eq!(chosen(cx).as_deref(), Some(want), "{key}");
        assert!(
            !cx.update(|_, cx| state.read(cx).is_open()),
            "{key} opens nothing"
        );
    }
    assert_eq!(opened.log.borrow().len(), 8, "one change per key");
    press(cx, "enter");
    assert_eq!(opened.enters.get(), 1, "Enter reaches the parent");
    assert!(!cx.update(|_, cx| state.read(cx).is_open()));
    for key in ["space", "alt-down", "f4"] {
        press(cx, key);
        assert!(cx.update(|_, cx| state.read(cx).is_open()), "{key} opens");
        press(cx, "escape");
        assert!(
            !cx.update(|_, cx| state.read(cx).is_open()),
            "Escape closes"
        );
    }
    assert_eq!(
        opened.log.borrow().len(),
        8,
        "opening and closing chose nothing"
    );
}

/// K185's gate: under a theme that states no `combo_box.interaction`
/// (adwaita, its own taken out), the closed drop-down chooses by no key, and
/// gpui's click on Space opens it.
#[gpui::test]
fn without_qcombobox_the_closed_keys_choose_nothing(cx: &mut TestAppContext) {
    let setup = Setup {
        preset: Preset::Adwaita,
        edit: |r| r.combo_box.interaction = None,
        ..Setup::kde()
    };
    let (cx, opened) = drop_window(cx, setup);
    settle(cx);
    focus_next(cx);
    settle(cx);
    let state = opened.state();
    for key in ["down", "pagedown", "end", "n", "alt-up"] {
        press(cx, key);
        assert_eq!(
            cx.update(|_, cx| state.read(cx).selected_value().cloned())
                .as_deref(),
            Some("Adwaita"),
            "{key} chooses nothing"
        );
        assert!(
            !cx.update(|_, cx| state.read(cx).is_open()),
            "{key} opens nothing"
        );
    }
    press(cx, "space");
    assert!(cx.update(|_, cx| state.read(cx).is_open()), "Space opens");
    press(cx, "escape");
    assert!(
        !cx.update(|_, cx| state.read(cx).is_open()),
        "Escape closes it, as gpui-component's Select"
    );
    let field = cx.update(|_, cx| gpui::Focusable::focus_handle(state.read(cx), cx));
    assert!(
        cx.update(|window, _| field.is_focused(window)),
        "the field has the focus"
    );
}

/// K185, open: Down, Up, End and Home move the current row; Enter chooses
/// it and closes; Escape closes with the choice unchanged.
#[gpui::test]
fn the_open_keys_move_choose_and_close(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(cx, Setup::kde());
    settle(cx);
    focus_next(cx);
    let state = opened.state();
    let current = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).current(cx));
    press(cx, "space");
    assert_eq!(current(cx), Some(IndexPath::default().row(0)));
    press(cx, "down");
    press(cx, "down");
    assert_eq!(current(cx), Some(IndexPath::default().row(2)));
    press(cx, "end");
    assert_eq!(current(cx), Some(IndexPath::default().row(10)));
    press(cx, "home");
    assert_eq!(current(cx), Some(IndexPath::default().row(0)));
    press(cx, "down");
    press(cx, "escape");
    assert!(!cx.update(|_, cx| state.read(cx).is_open()));
    assert_eq!(
        cx.update(|_, cx| state.read(cx).selected_value().cloned())
            .as_deref(),
        Some("Adwaita"),
        "Escape chose nothing"
    );
    assert_eq!(
        current(cx),
        Some(IndexPath::default().row(0)),
        "back on the choice"
    );
    assert!(opened.log.borrow().is_empty());
    press(cx, "space");
    press(cx, "down");
    press(cx, "enter");
    assert!(!cx.update(|_, cx| state.read(cx).is_open()), "Enter closes");
    assert_eq!(*opened.log.borrow(), [vec![SharedString::from("Breeze")]]);
}

/// A disabled row: the open list's keys pass over it, the pointer does not
/// make it current (K219: it draws no highlight; the rest not measured), a click
/// neither chooses it nor takes the current row away, and the keys of the
/// closed trigger pass over it.
#[gpui::test]
fn a_disabled_row_is_not_chosen(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(
        cx,
        Setup {
            off: Some(1),
            ..Setup::kde()
        },
    );
    settle(cx);
    focus_next(cx);
    let state = opened.state();
    let current = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).current(cx));
    press(cx, "space");
    press(cx, "down");
    assert_eq!(current(cx), Some(IndexPath::default().row(2)), "past it");
    press(cx, "up");
    assert_eq!(
        current(cx),
        Some(IndexPath::default().row(0)),
        "back past it"
    );
    let row = bounds(cx, "native-drop-row-0-1");
    cx.simulate_mouse_move(centre(row), None, Modifiers::default());
    settle(cx);
    assert_eq!(
        current(cx),
        Some(IndexPath::default().row(0)),
        "not the pointer's"
    );
    cx.simulate_click(centre(row), Modifiers::default());
    settle(cx);
    assert!(opened.log.borrow().is_empty(), "nothing chosen");
    assert_eq!(
        current(cx),
        Some(IndexPath::default().row(0)),
        "still current after the click"
    );
    press(cx, "escape");
    press(cx, "down");
    assert_eq!(
        cx.update(|_, cx| state.read(cx).selected_value().cloned())
            .as_deref(),
        Some("Cinnamon"),
        "Down passes over the disabled row"
    );
}

/// With the disabled row chosen, the closed trigger's Down goes to the
/// first enabled row after it and Up to the one before (`QComboBox` steps
/// from its index); with nothing chosen Up chooses nothing and Down the
/// first row (the index steps from -1).
#[gpui::test]
fn the_closed_keys_step_from_the_choice(cx: &mut TestAppContext) {
    for (chosen, key, want) in [
        (Some(1), "down", Some("Cinnamon")),
        (Some(1), "up", Some("Adwaita")),
        (None, "up", None),
        (None, "down", Some("Adwaita")),
    ] {
        let (v, opened) = drop_window(
            cx,
            Setup {
                off: Some(1),
                chosen,
                ..Setup::kde()
            },
        );
        settle(v);
        focus_next(v);
        settle(v);
        press(v, key);
        let state = opened.state();
        assert_eq!(
            v.update(|_, cx| state.read(cx).selected_value().cloned())
                .as_deref(),
            want,
            "{chosen:?} {key}"
        );
    }
}

/// The open list stops at its ends: Down on the last row and Up on the
/// first keep it current (not measured), where component's
/// `List` would wrap round.
#[gpui::test]
fn the_open_list_does_not_wrap(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(cx, Setup::kde());
    settle(cx);
    focus_next(cx);
    let state = opened.state();
    let current = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).current(cx));
    press(cx, "space");
    press(cx, "up");
    assert_eq!(current(cx), Some(IndexPath::default().row(0)), "the first");
    press(cx, "end");
    press(cx, "down");
    assert_eq!(current(cx), Some(IndexPath::default().row(10)), "the last");
}

/// Enter on the open list chooses the current row, closes, and still
/// reaches the parent once (K185).
#[gpui::test]
fn enter_on_the_open_list_chooses_and_reaches_the_parent(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(cx, Setup::kde());
    settle(cx);
    focus_next(cx);
    let state = opened.state();
    press(cx, "space");
    press(cx, "down");
    press(cx, "enter");
    assert!(!cx.update(|_, cx| state.read(cx).is_open()), "closed");
    assert_eq!(*opened.log.borrow(), [vec![SharedString::from("Breeze")]]);
    assert_eq!(opened.enters.get(), 1, "Enter reaches the parent");
    let trigger = cx.update(|_, cx| state.read(cx).focus_handle(cx));
    assert!(
        cx.update(|window, _| trigger.is_focused(window)),
        "the trigger has the focus"
    );
}

/// Under a theme that does not say `combo_box.list_enter_reaches_parent`,
/// Enter on the open list chooses and closes alone.
#[gpui::test]
fn enter_on_the_open_list_stays_there_where_the_theme_says_no_more(cx: &mut TestAppContext) {
    let (preset, ctx) = (Preset::Adwaita, ThemeContext::light());
    let stated = preset_resolved(preset, &ctx)
        .combo_box
        .list_enter_reaches_parent;
    assert_eq!(stated, None, "precondition: adwaita states nothing");
    let (cx, opened) = drop_window(
        cx,
        Setup {
            preset,
            ..Setup::kde()
        },
    );
    settle(cx);
    focus_next(cx);
    let state = opened.state();
    press(cx, "space");
    press(cx, "down");
    press(cx, "enter");
    assert!(!cx.update(|_, cx| state.read(cx).is_open()), "closed");
    assert_eq!(*opened.log.borrow(), [vec![SharedString::from("Breeze")]]);
    assert_eq!(opened.enters.get(), 0, "Enter reached the parent");
}

/// With no current row, a search matching nothing, Enter keeps the list
/// open and reaches no parent (K185: the list chooses only an enabled
/// row; with none current not measured).
#[gpui::test]
fn enter_on_no_row_keeps_the_list_open(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(
        cx,
        Setup {
            searched: true,
            ..Setup::kde()
        },
    );
    settle(cx);
    open(cx);
    cx.simulate_input("zzz");
    settle(cx);
    let state = opened.state();
    assert_eq!(cx.update(|_, cx| state.read(cx).current(cx)), None);
    press(cx, "enter");
    assert!(cx.update(|_, cx| state.read(cx).is_open()), "still open");
    assert_eq!(opened.enters.get(), 0, "Enter kept");
    assert!(opened.log.borrow().is_empty(), "nothing chosen");
}

/// Under a theme that states no `combo_box.interaction` (adwaita), as
/// gpui's click on gpui-component's `Select`: a right or a middle press on
/// the trigger opens nothing, a left click opens the list, and a right or a
/// middle press outside it closes it, as a left one does.
#[gpui::test]
fn without_qcombobox_only_the_left_click_opens_and_any_outside_press_closes(
    cx: &mut TestAppContext,
) {
    let setup = Setup {
        preset: Preset::Adwaita,
        ..Setup::kde()
    };
    let (cx, opened) = drop_window(cx, setup);
    settle(cx);
    let state = opened.state();
    let is_open = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).is_open());
    let trigger = centre(bounds(cx, "dd"));
    let outside = point(px(400.), px(500.));
    for button in [gpui::MouseButton::Right, gpui::MouseButton::Middle] {
        cx.simulate_mouse_down(trigger, button, Modifiers::default());
        cx.simulate_mouse_up(trigger, button, Modifiers::default());
        settle(cx);
        assert!(!is_open(cx), "{button:?} on the trigger opened the list");
        open(cx);
        assert!(is_open(cx), "the left click opens the list");
        cx.simulate_mouse_down(outside, button, Modifiers::default());
        cx.simulate_mouse_up(outside, button, Modifiers::default());
        settle(cx);
        assert!(!is_open(cx), "{button:?} outside left the list open");
    }
    assert!(opened.log.borrow().is_empty(), "nothing chosen");
}

/// A press outside the open list closes it and gives the trigger the
/// focus back.
#[gpui::test]
fn a_press_outside_closes_and_focuses_the_trigger(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(cx, Setup::kde());
    settle(cx);
    open(cx);
    let state = opened.state();
    assert!(cx.update(|_, cx| state.read(cx).is_open()));
    cx.simulate_click(point(px(400.), px(500.)), Modifiers::default());
    settle(cx);
    assert!(!cx.update(|_, cx| state.read(cx).is_open()), "closed");
    let trigger = cx.update(|_, cx| state.read(cx).focus_handle(cx));
    assert!(
        cx.update(|window, _| trigger.is_focused(window)),
        "the trigger has the focus"
    );
    assert!(opened.log.borrow().is_empty(), "nothing chosen");
}

/// A window under `r` drawing `field`, 150 wide, over a page whose clicks it
/// counts.
fn over_a_page(
    cx: &mut TestAppContext,
    r: &native_theme::ResolvedTheme,
    field: Build,
) -> (VisualTestContext, Rc<Cell<usize>>) {
    use gpui::StatefulInteractiveElement as _;
    let clicks = Rc::new(Cell::new(0));
    let count = clicks.clone();
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |window, cx| {
            let count = count.clone();
            let page = div().id("page").absolute().top_0().left_0().size_full();
            div()
                .size_full()
                .relative()
                .child(page.on_click(move |_, _, _| count.set(count.get() + 1)))
                .child(div().p(px(20.)).w(px(190.)).child(field(window, cx)))
                .into_any_element()
        }),
    );
    settle(cx);
    (cx.clone(), clicks)
}

/// The three fields with a list, each by its name, the first of its rows
/// chosen.
fn fields_with_a_list() -> [(&'static str, Build); 3] {
    fn names(window: &mut Window, cx: &mut App) -> State {
        window.use_keyed_state("names", cx, |window, cx| {
            let items = NAMES.map(|title| Item {
                title: title.into(),
                off: false,
            });
            let items = SearchableVec::new(items);
            DropDownState::new(items, vec![IndexPath::default()], window, cx)
        })
    }
    [
        (
            "dd",
            Box::new(|window, cx| {
                let state = names(window, cx);
                DropDown::new(&state).id("dd").into_any_element()
            }),
        ),
        (
            "ec",
            Box::new(|window, cx| {
                let state = names(window, cx);
                let input = window.use_keyed_state("text", cx, |window, cx| {
                    gpui_component::input::InputState::new(window, cx).default_value(NAMES[0])
                });
                let field = EditableDropDown::new(&state, &input);
                field.id("ec").into_any_element()
            }),
        ),
        (
            "cf",
            Box::new(|window, cx| {
                let state = window.use_keyed_state("colours", cx, |window, cx| {
                    DropDownState::colors(colours(), Some(gpui::red()), window, cx)
                });
                ColorField::new(&state).id("cf").into_any_element()
            }),
        ),
    ]
}

/// K909 (`combo_box.edit_list_as_plain`): under kde-breeze a plain and an
/// editable box of one size open the same list, at the widget's x and
/// width; without the datum the editable box's list counts its margin from
/// the editable field, the whole widget, and stands elsewhere.
#[gpui::test]
fn an_editable_boxs_list_stands_as_a_plain_ones(cx: &mut TestAppContext) {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(kde.combo_box.edit_list_as_plain, Some(true), "precondition");
    let mut unstated = kde.clone();
    unstated.combo_box.edit_list_as_plain = None;
    let panels = |r: &native_theme::ResolvedTheme| -> Vec<Bounds<Pixels>> {
        fields_with_a_list()
            .into_iter()
            .take(2)
            .map(|(_, field)| {
                let mut app = cx.new_app();
                let (mut cx, _) = over_a_page(&mut app, r, field);
                focus_next(&mut cx);
                press(&mut cx, "f4");
                bounds(&mut cx, "native-drop-down-panel")
            })
            .collect()
    };
    let stated = panels(&kde);
    assert_eq!(stated[0], stated[1], "kde-breeze: the plain box's list");
    assert_eq!(stated[0].left(), px(20.), "at the widget's x");
    let own = panels(&unstated);
    assert_eq!(own[0], stated[0], "the plain box's is the same");
    assert_ne!(own[1], own[0], "without the datum, from the editable field");
}

/// K59: a closed list vanishes over `combo_box.list_exit_transition`, 600 ms
/// ease-out quart, as it was drawn last: half way its opacity is
/// 1 - (1 - 0.5^4) = 0.0625. It takes no input: what lies under it is
/// pressed, the wheel does not move it, no row follows the pointer, the field
/// has the focus and a screen reader hears of no list.
#[gpui::test]
fn a_closed_list_vanishes_and_takes_no_input(cx: &mut TestAppContext) {
    use super::overlay::{fill_on, later, shown};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for (name, field) in fields_with_a_list() {
        let mut app = cx.new_app();
        let (mut cx, clicks) = over_a_page(&mut app, &r, field);
        let cx = &mut cx;
        cx.simulate_accessibility_activation();
        focus_next(cx);
        press(cx, "f4");
        press(cx, "down");
        let panel = bounds(cx, "native-drop-down-panel");
        let row = bounds(cx, "native-drop-row-0-1");
        let first = bounds(cx, "native-drop-row-0-0");
        // A colour's highlight lies a little inside its row.
        let alpha = |cx: &mut VisualTestContext, b: Bounds<Pixels>| {
            super::overlay::fills(cx)
                .into_iter()
                .rfind(|(q, _)| {
                    let wide = b.size.width - q.size.width;
                    (px(-0.5)..px(5.)).contains(&wide) && b.contains(&q.center())
                })
                .map(|(_, fill)| fill.a)
        };
        let whole = |cx: &mut VisualTestContext| fill_on(cx, panel).map(|fill| fill.a);
        let current = alpha(cx, row);
        assert_eq!(whole(cx), Some(1.0), "{name}: whole");
        assert!(current.is_some(), "{name}: the current row's highlight");

        activate_key(cx, "escape");
        redraw(cx);
        assert!(!shown(cx, "native-drop-down-panel"), "{name}: still open");
        assert_eq!(alpha(cx, row), current, "{name}: as it was drawn last");
        let tree = super::a11y_tree(cx);
        assert!(
            !tree.iter().any(|aria| aria["role"] == "ListBoxOption"),
            "{name}: a screen reader still hears the list"
        );
        later(cx, 300);
        let half = whole(cx);
        assert!(
            half.is_some_and(|a| (a - 0.0625).abs() < 0.002),
            "{name}, half way out: {half:?}"
        );
        assert!(alpha(cx, row).is_some(), "{name}: its rows too");
        cx.simulate_mouse_move(centre(first), None, Modifiers::default());
        cx.simulate_event(gpui::ScrollEvent {
            position: centre(first),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-20.))),
            ..Default::default()
        });
        redraw(cx);
        assert_eq!(bounds(cx, "native-drop-row-0-0"), first, "{name}: scrolled");
        assert!(alpha(cx, first).is_none(), "{name}: a row took the pointer");
        assert!(alpha(cx, row).is_some(), "{name}: the current row moved");
        cx.simulate_click(centre(first), Modifiers::default());
        assert_eq!(clicks.get(), 1, "{name}: the list took the press");
        later(cx, 300);
        later(cx, 1);
        assert!(!shown(cx, "native-drop-down-vanishing"), "{name}: gone");
        assert_eq!(whole(cx), None, "{name}: gone after 600 ms");
    }
}

/// A row chosen, the list goes with that row current; opened again on its way
/// out it turns round from where it stood, its current row the chosen one.
#[gpui::test]
fn a_list_opened_on_its_way_out_turns_round(cx: &mut TestAppContext) {
    use super::overlay::{fill_on, later, shown};
    let (cx, opened) = drop_window(cx, Setup::kde());
    settle(cx);
    open(cx);
    let panel = bounds(cx, "native-drop-down-panel");
    let row = bounds(cx, "native-drop-row-0-4");
    cx.simulate_mouse_move(centre(row), None, Modifiers::default());
    settle(cx);
    cx.simulate_click(centre(row), Modifiers::default());
    redraw(cx);
    assert!(fill_on(cx, row).is_some(), "the row chosen");
    later(cx, 300);
    activate_key(cx, "f4");
    redraw(cx);
    let turned = fill_on(cx, panel).map(|fill| fill.a);
    assert!(
        turned.is_some_and(|a| (a - 0.0625).abs() < 0.01),
        "where it stood: {turned:?}"
    );
    assert_eq!(
        cx.update(|_, cx| opened.state().read(cx).current(cx)),
        Some(IndexPath::default().row(4))
    );
    settle(cx);
    assert_eq!(fill_on(cx, panel).map(|fill| fill.a), Some(1.0));

    // Closed without a choice the current row is the chosen one next time.
    press(cx, "down");
    press(cx, "escape");
    assert!(!shown(cx, "native-drop-down-vanishing"));
    press(cx, "f4");
    assert_eq!(
        cx.update(|_, cx| opened.state().read(cx).current(cx)),
        Some(IndexPath::default().row(4))
    );
}

/// Where the list cannot be drawn as stated, or there is no theme, the
/// component's panel goes at once; so does a list that was searched, whose
/// rows come back with the search's end.
#[gpui::test]
fn a_list_without_a_panel_of_ours_goes_at_once(cx: &mut TestAppContext) {
    use super::overlay::shown;
    let mut undrawn = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let far = native_theme::ShadowLayer {
        blur: 1e6,
        color: native_theme::Color::new(0.0, 0.0, 0.0, 1.0),
        ..Default::default()
    };
    let part = native_theme::PartPatch::new().shadows(Some(vec![far].into()));
    let rule = native_theme::ComboBoxRule::new().list(part);
    undrawn.apply_patch(&native_theme::ThemePatch::new().combo_box(rule));
    let [(_, field), ..] = fields_with_a_list();
    let mut app = cx.new_app();
    let (mut window, _) = over_a_page(&mut app, &undrawn, field);
    focus_next(&mut window);
    press(&mut window, "f4");
    assert!(shown(&mut window, "native-drop-down-panel"));
    activate_key(&mut window, "escape");
    redraw(&mut window);
    assert!(!shown(&mut window, "native-drop-down-panel"));
    assert!(!shown(&mut window, "native-drop-down-vanishing"), "undrawn");

    let (cx, _) = drop_window(
        cx,
        Setup {
            searched: true,
            ..Setup::kde()
        },
    );
    settle(cx);
    open(cx);
    cx.simulate_input("mo");
    settle(cx);
    activate_key(cx, "escape");
    redraw(cx);
    assert!(!shown(cx, "native-drop-down-panel"));
    assert!(!shown(cx, "native-drop-down-vanishing"), "searched");
}

/// A multiple choice made under a search keeps each value's row in the
/// whole list once the search is gone.
#[gpui::test]
fn a_multiple_choice_under_a_search_keeps_the_whole_lists_rows(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(
        cx,
        Setup {
            multiple: true,
            searched: true,
            chosen: None,
            ..Setup::kde()
        },
    );
    settle(cx);
    open(cx);
    cx.simulate_input("nord");
    settle(cx);
    let row = bounds(cx, "native-drop-row-0-0");
    cx.simulate_click(centre(row), Modifiers::default());
    settle(cx);
    press(cx, "escape");
    let state = opened.state();
    assert!(!cx.update(|_, cx| state.read(cx).is_open()));
    assert_eq!(
        cx.update(|_, cx| state.read(cx).selected_index()),
        Some(IndexPath::default().row(8)),
        "Nord's row in the whole list"
    );
}

/// A click chooses once and closes; a multiple choice turns each row on or
/// off and stays open.
#[gpui::test]
fn on_change_runs_once_per_choice(cx: &mut TestAppContext) {
    {
        let (v, opened) = drop_window(cx, Setup::kde());
        settle(v);
        open(v);
        let row = bounds(v, "native-drop-row-0-3");
        v.simulate_click(centre(row), Modifiers::default());
        settle(v);
        assert_eq!(*opened.log.borrow(), [vec![SharedString::from("Dracula")]]);
        assert!(!v.update(|_, cx| opened.state().read(cx).is_open()));
    }
    let (cx, opened) = drop_window(
        cx,
        Setup {
            multiple: true,
            chosen: None,
            ..Setup::kde()
        },
    );
    settle(cx);
    open(cx);
    for row in [
        "native-drop-row-0-1",
        "native-drop-row-0-2",
        "native-drop-row-0-1",
    ] {
        let b = bounds(cx, row);
        cx.simulate_click(centre(b), Modifiers::default());
        settle(cx);
    }
    let log = opened.log.borrow();
    let values: Vec<Vec<&str>> = log
        .iter()
        .map(|v| v.iter().map(SharedString::as_str).collect())
        .collect();
    assert_eq!(
        values,
        [vec!["Breeze"], vec!["Breeze", "Cinnamon"], vec!["Cinnamon"]]
    );
    assert!(
        cx.update(|_, cx| opened.state().read(cx).is_open()),
        "stays open"
    );
}

/// K132: the pointer moves the current row, drawn as
/// `combo_box.item(SELECTED)`.
#[gpui::test]
fn the_pointer_moves_the_current_row(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (cx, opened) = drop_window(cx, Setup::kde());
    settle(cx);
    open(cx);
    let row = bounds(cx, "native-drop-row-0-4");
    cx.simulate_mouse_move(centre(row), None, Modifiers::default());
    settle(cx);
    assert_eq!(
        cx.update(|_, cx| opened.state().read(cx).current(cx)),
        Some(IndexPath::default().row(4))
    );
    let quad = framed(cx, row).expect("the current row's frame");
    let item = r.combo_box.item(WidgetState::SELECTED);
    assert!(
        quad.background
            .as_solid()
            .is_some_and(|c| same(c, fill_of(&item))),
        "the current row's fill"
    );
    assert!(
        same(quad.border_color, line_of(&item)),
        "the current row's line"
    );
}

/// `match_highlighted` marks each case-insensitive match on the theme's
/// `find_highlight`, on character boundaries.
#[test]
fn matches_are_found_on_character_boundaries() {
    use crate::widgets::drop_down::match_ranges;
    assert_eq!(match_ranges("Breeze Dark", "e"), [2..3, 3..4, 5..6]);
    assert_eq!(match_ranges("Breeze Dark", "DARK"), vec![7..11]);
    assert_eq!(match_ranges("Ärger ärger", "är"), [0..3, 7..10]);
    assert!(match_ranges("Breeze", "").is_empty());
}

/// "İ" is two characters in lowercase, so in "İİİ" the second one ends a
/// match of the dot above and an "i" and begins the next. Without the check
/// the ranges are 0..4 and 2..6, and that letter stands twice in the row.
#[test]
fn a_letter_of_two_lowercase_ones_is_in_one_match() {
    use crate::widgets::drop_down::match_ranges;
    let one = 0..4;
    let found = match_ranges("İİİ", "\u{307}i");
    assert_eq!(found, std::slice::from_ref(&one));
}

/// The trigger rings on a focus by key, round the field.
#[gpui::test]
fn the_ring_is_the_themes(cx: &mut TestAppContext) {
    let (cx, _) = drop_window(cx, Setup::kde());
    settle(cx);
    assert!(
        cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR)
            .is_none()
    );
    focus_next(cx);
    settle(cx);
    assert!(
        cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR)
            .is_none(),
        "kde-breeze rings on a key alone"
    );
    cx.update(|window, cx| window.blur(cx));
    settle(cx);
    // The harness binds no Tab: the key is pressed, and the focus moved as
    // the key would move it.
    cx.simulate_keystrokes("tab");
    focus_next(cx);
    settle(cx);
    let ring = bounds(cx, crate::widgets::FOCUS_RING_SELECTOR);
    let trigger = bounds(cx, "dd");
    assert!(ring.contains(&trigger.center()), "round the field");
    assert!(ring.size.width >= trigger.size.width);
}

/// K44: focused, the arrow is `combo_box.chevron(FOCUSED)`'s colour (the
/// window's text under kde-breeze) and turns to the hovered one under the
/// pointer; at rest it is the resting one.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_focused_arrow_turns_with_the_pointer(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let colour = |s: WidgetState| crate::hsla(r.combo_box.chevron(s).color);
    let (rest, focused, hovered) = (
        colour(WidgetState::NONE),
        colour(WidgetState::FOCUSED),
        colour(WidgetState::FOCUSED | WidgetState::HOVER),
    );
    assert!(!same(focused, hovered), "kde-breeze tells them apart");
    let (cx, _) = drop_window(cx, Setup::kde());
    settle(cx);
    let arrow = bounds(cx, "dd-arrow");
    let painted = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let b = arrow.scale(window.scale_factor());
            scene_read::scene_paths(window)
                .into_iter()
                .filter(|(p, _)| b.contains(&p.center()))
                .filter_map(|(_, c)| c)
                .collect::<Vec<_>>()
        })
    };
    let only = |cx: &mut VisualTestContext, want: Hsla, what: &str| {
        let colours = painted(cx);
        assert!(!colours.is_empty(), "{what}: the arrow is painted");
        assert!(
            colours.iter().all(|c| same(*c, want)),
            "{what}: {colours:?}"
        );
    };
    only(cx, rest, "at rest");
    // Focused by no key: the arrow turns on any focus, unlike the ring.
    focus_next(cx);
    settle(cx);
    only(cx, focused, "focused");
    cx.simulate_mouse_move(centre(arrow), None, Modifiers::default());
    settle(cx);
    only(cx, hovered, "focused and hovered");
}

/// K44's gate (the gpui audit's row 20): where the theme states no
/// `combo_box.interaction`, the arrow answers the focus the field shows, so
/// focused by no key it keeps its resting colour, as the field does.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn without_qcombobox_the_arrow_answers_the_shown_focus(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let rest = crate::hsla(r.combo_box.chevron(WidgetState::NONE).color);
    let focused = crate::hsla(r.combo_box.chevron(WidgetState::FOCUSED).color);
    assert!(
        !same(rest, focused),
        "precondition: kde-breeze tells them apart"
    );
    let (cx, _) = drop_window(
        cx,
        Setup {
            edit: |r| r.combo_box.interaction = None,
            ..Setup::kde()
        },
    );
    settle(cx);
    let arrow = bounds(cx, "dd-arrow");
    focus_next(cx);
    settle(cx);
    let colours = cx.update(|window, _| {
        let b = arrow.scale(window.scale_factor());
        scene_read::scene_paths(window)
            .into_iter()
            .filter(|(p, _)| b.contains(&p.center()))
            .filter_map(|(_, c)| c)
            .collect::<Vec<_>>()
    });
    assert!(
        !colours.is_empty() && colours.iter().all(|c| same(*c, rest)),
        "focused by no key: {colours:?}"
    );
}

/// The trigger's text in both schemes: the title in `combo_box.label`'s
/// colour, the placeholder in `combo_box.placeholder`'s (K820, K896),
/// disabled in the disabled ones', each once and with no fade on top. GPUI
/// Fast alone, as the
/// arrow's and the rows' colour tests: gpui's test API gives the painted
/// quads and underlines, no glyph and no path.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_triggers_text_is_in_its_own_colours(base: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        for (disabled, at) in [(false, WidgetState::NONE), (true, WidgetState::DISABLED)] {
            let label = crate::text_color_of(&r.combo_box.label(at));
            let placeholder = crate::text_color_of(&r.combo_box.placeholder(at));
            for (chosen, want) in [(Some(0), label), (None, placeholder)] {
                let what = format!("{:?} {at:?} {chosen:?}", ctx.scheme);
                let want = want.expect("kde-breeze states the text's colour");
                let mut app = TestAppContext::build_with_text_system(
                    base.dispatcher.clone(),
                    None,
                    std::sync::Arc::new(scene_read::PaintedGlyphs),
                );
                let (cx, _) = drop_window(
                    &mut app,
                    Setup {
                        ctx: ctx.clone(),
                        chosen,
                        disabled,
                        ..Setup::kde()
                    },
                );
                settle(cx);
                let trigger = bounds(cx, "dd");
                let arrow = bounds(cx, "dd-arrow");
                let glyphs = cx.update(|window, _| {
                    let scale = window.scale_factor();
                    let (b, arrow) = (trigger.scale(scale), arrow.scale(scale));
                    scene_read::scene_glyphs(window)
                        .into_iter()
                        .filter(|(g, _)| b.contains(&g.center()) && !arrow.contains(&g.center()))
                        .map(|(_, c)| c)
                        .collect::<Vec<_>>()
                });
                assert!(!glyphs.is_empty(), "{what}: the text is painted");
                assert!(glyphs.iter().all(|c| same(*c, want)), "{what}: {glyphs:?}");
            }
        }
    }
}

/// K820: the placeholder is in `combo_box.placeholder`'s colour where the
/// theme states it. kde-breeze's is its line edit's (`input.placeholder`),
/// so it is marked here to tell the two apart. GPUI Fast alone, as
/// [`the_triggers_text_is_in_its_own_colours`].
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_placeholder_is_in_the_combo_boxs_colour(base: &mut TestAppContext) {
    let mark = native_theme::Color::new(0.8, 0.1, 0.1, 1.0);
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    let (cx, _) = drop_window(
        &mut app,
        Setup {
            chosen: None,
            edit: |r| {
                r.apply_patch(
                    &native_theme::ThemePatch::new().combo_box(
                        native_theme::ComboBoxRule::new().placeholder(
                            native_theme::TextPatch::new()
                                .color(native_theme::Color::new(0.8, 0.1, 0.1, 1.0)),
                        ),
                    ),
                );
            },
            ..Setup::kde()
        },
    );
    settle(cx);
    let trigger = bounds(cx, "dd");
    let arrow = bounds(cx, "dd-arrow");
    let glyphs = cx.update(|window, _| {
        let scale = window.scale_factor();
        let (b, arrow) = (trigger.scale(scale), arrow.scale(scale));
        scene_read::scene_glyphs(window)
            .into_iter()
            .filter(|(g, _)| b.contains(&g.center()) && !arrow.contains(&g.center()))
            .map(|(_, c)| c)
            .collect::<Vec<_>>()
    });
    let want = crate::to_hsla(mark);
    assert!(!glyphs.is_empty(), "the placeholder is painted");
    assert!(
        glyphs.iter().all(|c| same(*c, want)),
        "the placeholder in combo_box.placeholder's colour: {glyphs:?}"
    );
}

/// The accessibility tree holds the trigger as a combo box with its value,
/// closed and open, and the open list as a list of its rows.
#[gpui::test]
fn the_accessibility_tree_has_the_combo_box_and_its_list(cx: &mut TestAppContext) {
    let (cx, _) = drop_window(cx, Setup::kde());
    settle(cx);
    let of = |nodes: &[serde_json::Value], role: &str| -> Vec<serde_json::Value> {
        nodes
            .iter()
            .filter(|n| n["role"] == role)
            .cloned()
            .collect()
    };
    let nodes = a11y_tree(cx);
    let combo = of(&nodes, "ComboBox");
    assert_eq!(combo.len(), 1, "{nodes:?}");
    assert_eq!(combo[0]["value"], "Adwaita");
    assert!(of(&nodes, "ListItem").is_empty(), "closed");
    open(cx);
    let nodes = a11y_tree(cx);
    assert_eq!(of(&nodes, "ComboBox").len(), 1);
    assert_eq!(of(&nodes, "List").len(), 1, "{nodes:?}");
    assert!(!of(&nodes, "ListItem").is_empty(), "{nodes:?}");
}

/// The current row stands inside the panel when the list opens on a row
/// past its end, and when End and Home move it there and back.
#[gpui::test]
fn the_current_row_is_in_view(cx: &mut TestAppContext) {
    let (cx, _) = drop_window(
        cx,
        Setup {
            chosen: Some(10),
            ..Setup::kde()
        },
    );
    settle(cx);
    open(cx);
    let inside = |cx: &mut VisualTestContext, row: &'static str| {
        let panel = bounds(cx, "native-drop-down-panel");
        let row = bounds(cx, row);
        row.top() >= panel.top() && row.bottom() <= panel.bottom()
    };
    assert!(inside(cx, "native-drop-row-0-10"), "opened on the last row");
    press(cx, "home");
    assert!(inside(cx, "native-drop-row-0-0"), "Home");
    press(cx, "end");
    assert!(inside(cx, "native-drop-row-0-10"), "End");
}

/// A list open above its trigger keeps its height and its place while a
/// search shortens it.
#[gpui::test]
fn a_list_above_keeps_its_height_under_a_search(cx: &mut TestAppContext) {
    let height = {
        let (v, _) = drop_window(cx, Setup::kde());
        v.update(|window, _| f32::from(window.viewport_size().height))
    };
    let (cx, _) = drop_window(
        cx,
        Setup {
            top: height - 40.0,
            searched: true,
            ..Setup::kde()
        },
    );
    settle(cx);
    open(cx);
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let trigger = field_in(bounds(cx, "dd"), &r);
    let before = bounds(cx, "native-drop-down-panel");
    assert_eq!(before.bottom(), trigger.top(), "above");
    cx.simulate_input("nord");
    settle(cx);
    assert!(cx.debug_bounds("native-drop-row-0-1").is_none(), "one row");
    assert_eq!(bounds(cx, "native-drop-down-panel"), before);
}

/// K132: a row's text keeps `combo_box.item_label`'s colour on the current
/// row.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_current_rows_text_keeps_its_colour(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    let cx = &mut app;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let want = crate::text_color_of(&r.combo_box.item_label(WidgetState::SELECTED))
        .expect("kde-breeze states the row's text");
    let (cx, _) = drop_window(cx, Setup::kde());
    settle(cx);
    open(cx);
    let row = bounds(cx, "native-drop-row-0-0");
    let glyphs = cx.update(|window, _| {
        let b = row.scale(window.scale_factor());
        scene_read::scene_glyphs(window)
            .into_iter()
            .filter(|(g, _)| b.contains(&g.center()))
            .map(|(_, c)| c)
            .collect::<Vec<_>>()
    });
    assert!(!glyphs.is_empty(), "the row's title is painted");
    assert!(glyphs.iter().all(|c| same(*c, want)), "{glyphs:?}");
}

/// A search filters the rows and marks each match on
/// `colors.find_highlight` (K71).
#[gpui::test]
fn search_filters_and_highlights(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let mark = crate::hsla(r.colors.find_highlight.expect("kde-breeze states it"));
    let (cx, _) = drop_window(
        cx,
        Setup {
            searched: true,
            ..Setup::kde()
        },
    );
    settle(cx);
    open(cx);
    cx.simulate_input("ee");
    settle(cx);
    assert!(
        cx.debug_bounds("native-drop-row-0-0").is_some(),
        "Breeze is the one row"
    );
    assert!(
        cx.debug_bounds("native-drop-row-0-1").is_none(),
        "the rest are filtered out"
    );
    let marks = cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid().is_some_and(|c| same(c, mark)))
            .count()
    });
    assert_eq!(marks, 1, "one match, one mark");
}

/// Space is typed in the search field: "Breeze" holds "br" and no title
/// "b r".
#[gpui::test]
fn space_is_typed_in_the_search(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(
        cx,
        Setup {
            searched: true,
            ..Setup::kde()
        },
    );
    settle(cx);
    open(cx);
    for (typed, found) in [("b r", true), ("backspace backspace b space r", false)] {
        cx.simulate_keystrokes(typed);
        settle(cx);
        let row = cx.debug_bounds("native-drop-row-0-0").is_some();
        assert_eq!(row, found, "{typed}");
    }
    assert!(opened.log.borrow().is_empty(), "nothing chosen");
}

/// A search matching nothing leaves no current row: the keys move and
/// choose nothing, and Escape brings every row and the choice back.
#[gpui::test]
fn a_search_without_a_match_chooses_nothing(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(
        cx,
        Setup {
            searched: true,
            ..Setup::kde()
        },
    );
    settle(cx);
    let state = opened.state();
    let is_open = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).is_open());
    let current = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).current(cx));
    for close in ["escape", "alt-down", "f4"] {
        open(cx);
        cx.simulate_input("zzz");
        settle(cx);
        for key in ["down", "up", "home", "end", "enter"] {
            press(cx, key);
            assert_eq!(current(cx), None, "{key}");
            assert!(is_open(cx), "{key}");
        }
        press(cx, close);
        assert!(!is_open(cx), "{close} closes");
        let chosen = cx.update(|_, cx| state.read(cx).selected_value().cloned());
        assert_eq!(chosen, Some("Adwaita".into()), "{close}");
        open(cx);
        assert_eq!(current(cx), Some(IndexPath::default()), "every row is back");
        press(cx, "escape");
    }
    assert!(opened.log.borrow().is_empty());
}

/// Alt+Down and F4 on the open list choose its current row and close it
/// (K185), and no Enter follows; a disabled row or a multiple choice they
/// leave as it was.
#[gpui::test]
fn the_keys_that_open_the_list_take_its_row_and_close_it(cx: &mut TestAppContext) {
    for key in ["alt-down", "f4"] {
        let (cx, opened) = drop_window(cx, Setup::kde());
        settle(cx);
        focus_next(cx);
        let state = opened.state();
        press(cx, key);
        press(cx, "down");
        press(cx, key);
        assert!(!cx.update(|_, cx| state.read(cx).is_open()), "{key} closes");
        assert_eq!(*opened.log.borrow(), [vec![SharedString::from("Breeze")]]);
        assert_eq!(opened.enters.get(), 0);
    }
    let (cx, opened) = drop_window(
        cx,
        Setup {
            multiple: true,
            ..Setup::kde()
        },
    );
    settle(cx);
    focus_next(cx);
    let state = opened.state();
    press(cx, "f4");
    press(cx, "down");
    press(cx, "f4");
    assert!(!cx.update(|_, cx| state.read(cx).is_open()));
    assert!(opened.log.borrow().is_empty());
}

/// What an editable combo box's window keeps.
struct Edited {
    opened: Opened,
    input: Rc<RefCell<Option<Entity<gpui_component::input::InputState>>>>,
}

impl Edited {
    fn input(&self) -> Entity<gpui_component::input::InputState> {
        self.input.borrow().clone().expect("the input was made")
    }
}

/// A kde-breeze window drawing an editable combo box "ec" 150 wide over
/// [`NAMES`], "Adwaita" chosen and its text.
fn edit_window(cx: &mut TestAppContext) -> (&mut VisualTestContext, Edited) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    edit_window_under(cx, &r)
}

/// [`edit_window`] under `r`.
fn edit_window_under<'a>(
    cx: &'a mut TestAppContext,
    r: &native_theme::ResolvedTheme,
) -> (&'a mut VisualTestContext, Edited) {
    let edited = Edited {
        opened: Opened {
            state: Rc::new(RefCell::new(None)),
            log: Rc::new(RefCell::new(Vec::new())),
            enters: Rc::new(Cell::new(0)),
        },
        input: Rc::new(RefCell::new(None)),
    };
    let (slot, input_slot, log, enters) = (
        edited.opened.state.clone(),
        edited.input.clone(),
        edited.opened.log.clone(),
        edited.opened.enters.clone(),
    );
    let items: Vec<Item> = NAMES
        .iter()
        .map(|title| Item {
            title: (*title).into(),
            off: false,
        })
        .collect();
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |window, cx| {
            let items = items.clone();
            let state = window.use_keyed_state("ec-state", cx, move |window, cx| {
                DropDownState::new(
                    SearchableVec::new(items),
                    vec![IndexPath::default()],
                    window,
                    cx,
                )
            });
            let input = window.use_keyed_state("ec-input", cx, |window, cx| {
                gpui_component::input::InputState::new(window, cx).default_value("Adwaita")
            });
            *slot.borrow_mut() = Some(state.clone());
            *input_slot.borrow_mut() = Some(input.clone());
            let (log, enters) = (log.clone(), enters.clone());
            div()
                .size_full()
                .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                    if event.keystroke.key == "enter" {
                        enters.set(enters.get() + 1);
                    }
                })
                .child(
                    div().p(px(20.)).w(px(190.)).child(
                        EditableDropDown::new(&state, &input)
                            .id("ec")
                            .on_change(move |values, _, _| log.borrow_mut().push(values.to_vec())),
                    ),
                )
                .into_any_element()
        }),
    );
    (cx, edited)
}

/// The editable field's arrow stands in the middle of the field, 32 high,
/// its column as high as the field inside the line (kde-more.md K160: ink in
/// rows 14 to 18). The ink by the painted path, which GPUI Fast alone gives.
#[gpui::test]
fn the_editable_fields_arrow_is_in_its_middle(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (cx, _) = edit_window(cx);
    settle(cx);
    let field = bounds(cx, "ec");
    let arrow = bounds(cx, "ec-arrow");
    assert_eq!(field.size.height, px(32.));
    assert_eq!(arrow.center().y, field.center().y, "the arrow's column");
    assert!(arrow.size.height >= px(30.), "{arrow:?}");
    #[cfg(feature = "gpui-fast")]
    {
        let colour = crate::icon_color(&r.combo_box.edit_chevron(WidgetState::NONE));
        let ink: Vec<[f32; 2]> = cx.update(|window, _| {
            super::scene_read::scene_paths(window)
                .into_iter()
                .filter(|(_, drawn)| drawn.is_some_and(|c| same(c, colour)))
                .map(|(path, _)| path.center().y.0 / window.scale_factor())
                .map(|y| y - f32::from(field.top()))
                .map(|y| [y, y - 16.5])
                .collect()
        });
        assert!(
            matches!(ink[..], [[_, off]] if off.abs() <= 1.0),
            "the arrow's ink from the field's top, and from Breeze's middle: {ink:?}"
        );
    }
    #[cfg(not(feature = "gpui-fast"))]
    let _ = r;
}

/// The editable field is `input.field`'s frame with the arrow's column,
/// `arrow_area_width` wide, `edit_arrow_inset` from the trailing edge (K160,
/// K250).
#[gpui::test]
fn the_editable_field_is_the_input_part_with_its_arrow(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (cx, _) = edit_window(cx);
    settle(cx);
    let field = bounds(cx, "ec");
    let quad = framed(cx, field).expect("the field is painted with its line");
    let rest = r.input.field(WidgetState::NONE);
    assert!(
        quad.background
            .as_solid()
            .is_some_and(|c| same(c, fill_of(&rest))),
        "the field's fill"
    );
    assert!(same(quad.border_color, line_of(&rest)), "the field's line");
    let arrow = bounds(cx, "ec-arrow");
    assert_eq!(
        Some(f32::from(arrow.size.width)),
        r.combo_box.arrow_area_width
    );
    let inset = r.combo_box.edit_arrow_inset;
    assert_eq!(inset, Some(2.0), "K250: kde-breeze's editable arrow column");
    let (Some(inset), Some(column)) = (inset, r.combo_box.arrow_area_width) else {
        return;
    };
    assert_eq!(
        arrow.origin.x + arrow.size.width,
        field.origin.x + field.size.width - px(inset),
        "the column edit_arrow_inset from the trailing edge"
    );
    assert_eq!(
        field.right() - arrow.center().x,
        px(inset + column / 2.),
        "the arrow's centre, 12 from the edge (K250)"
    );
}

/// Under every preset that states neither the arrow's column nor its inset
/// for an editable field, nor another size of it, nor the box behind it
/// (adwaita's, gnome-rows.md GN-92.28, whose bounds are then the arrow's),
/// its arrow stands as far from the field's trailing
/// edge as a plain drop-down's from its own and is as large, in both
/// reading directions.
#[gpui::test]
fn an_editable_fields_arrow_stands_as_a_plain_ones(cx: &mut TestAppContext) {
    use native_theme::{Direction, IconStated};
    let (mut told, mut faults) = (0, Vec::new());
    for &preset in Preset::ALL {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let context = ThemeContext::light().with_direction(direction);
            let r = preset_resolved(preset, &context);
            let combo = &r.combo_box;
            let own = combo.edit_chevron(WidgetState::NONE);
            if combo.arrow_area_width.is_some()
                || combo.edit_arrow_inset.is_some()
                || own.stated.contains(IconStated::SIZE)
                || !combo.edit_arrow_button(WidgetState::NONE).stated.is_empty()
            {
                continue;
            }
            told += 1;
            let rtl = direction == Direction::Rtl;
            let laid = if rtl {
                gpui_base::LayoutDirection::Rtl
            } else {
                gpui_base::LayoutDirection::Ltr
            };
            let mut app = cx.clone();
            app.update(|cx| laid.set_global(cx));
            let window = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(|window, cx| {
                    let state = window.use_keyed_state("plain", cx, |window, cx| {
                        let items = SearchableVec::new(vec!["One", "Two"]);
                        DropDownState::new(items, vec![IndexPath::default()], window, cx)
                    });
                    DropDown::new(&state).id("dd").into_any_element()
                }),
            );
            settle(window);
            let plain = ends(window, ["dd", "dd-arrow"], rtl);
            let mut app = cx.clone();
            let (window, _) = edit_window_under(&mut app, &r);
            settle(window);
            let edit = ends(window, ["ec", "ec-arrow"], rtl);
            let what = format!("{preset:?} {direction:?}");
            if edit != plain {
                faults.push(format!(
                    "{what}: {edit:?} from the edge and wide, {plain:?}"
                ));
            }
        }
    }
    assert!(told > 0, "precondition");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The same arrow's colour: under every preset, light and dark, that states
/// `combo_box.edit_chevron` none, a plain drop-down's, at rest, under the
/// pointer and disabled, given a mark for it, which a scene shows where it
/// shows no svg.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn an_editable_fields_arrow_is_coloured_as_a_plain_ones(cx: &mut TestAppContext) {
    use native_theme::{ComboBoxRule, IconPatch, IconStated, ThemePatch};
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let shape = || IconPatch::new().size(9.0).stroke_width(Some(1.5));
    let patch =
        ThemePatch::new().combo_box(ComboBoxRule::new().chevron(shape()).edit_chevron(shape()));
    let (mut told, mut faults) = (0, Vec::new());
    for &preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = preset_resolved(preset, &context);
            let own = r.combo_box.edit_chevron(WidgetState::NONE);
            if own.stated.contains(IconStated::COLOR) || r.marks.arrow.is_some() {
                continue;
            }
            told += 1;
            r.marks.arrow = kde.marks.arrow.clone();
            // macos-monterey's plain one is a pair of chevrons of its own.
            r.combo_box.chevron_shape = None;
            r.apply_patch(&patch);
            for (off, over) in [(false, false), (false, true), (true, false)] {
                let inks = |name: &'static str, build: Build| {
                    let mut app = cx.clone();
                    let window = window_with_preset_resolved(&mut app, &r, build);
                    settle(window);
                    let arrow = bounds(window, name);
                    if over {
                        window.simulate_mouse_move(arrow.center(), None, Modifiers::default());
                        settle(window);
                    }
                    window.update(|window, _| {
                        let arrow = arrow.scale(window.scale_factor());
                        super::scene_read::scene_paths(window)
                            .into_iter()
                            .filter(|(path, _)| arrow.contains(&path.center()))
                            .filter_map(|(_, colour)| colour.map(gpui::Rgba::from))
                            .map(|c| [c.r, c.g, c.b, c.a].map(|c| (c * 255.0).round() as u8))
                            .collect::<Vec<_>>()
                    })
                };
                let plain = inks(
                    "dd-arrow",
                    Box::new(move |window, cx| {
                        let state = window.use_keyed_state("plain", cx, |window, cx| {
                            let items = SearchableVec::new(vec!["One", "Two"]);
                            DropDownState::new(items, vec![IndexPath::default()], window, cx)
                        });
                        DropDown::new(&state)
                            .id("dd")
                            .disabled(off)
                            .into_any_element()
                    }),
                );
                let edit = inks(
                    "ec-arrow",
                    Box::new(move |window, cx| {
                        let state = window.use_keyed_state("choices", cx, |window, cx| {
                            let items = SearchableVec::new(vec!["One", "Two"]);
                            DropDownState::new(items, Vec::new(), window, cx)
                        });
                        let input = window.use_keyed_state(
                            "typed",
                            cx,
                            gpui_component::input::InputState::new,
                        );
                        EditableDropDown::new(&state, &input)
                            .id("ec")
                            .disabled(off)
                            .into_any_element()
                    }),
                );
                if plain.is_empty() || plain != edit {
                    let at = context.scheme;
                    faults.push(format!(
                        "{preset:?} {at:?}, disabled {off}, pointed {over}: {edit:?} for {plain:?}"
                    ));
                }
            }
        }
    }
    assert!(told > 0, "precondition");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The distance of the arrow of `field`'s selectors from the field's
/// trailing edge, and the arrow's width.
fn ends(cx: &mut VisualTestContext, field: [&'static str; 2], rtl: bool) -> [Pixels; 2] {
    let [field, arrow] = field.map(|selector| bounds(cx, selector));
    let from = if rtl {
        arrow.left() - field.left()
    } else {
        field.right() - arrow.right()
    };
    [from, arrow.size.width]
}

/// The rows' titles in `text`'s font, one under the other, the column as
/// wide as the widest, under `selector`.
fn widest(text: &native_theme::TextStyle, selector: &'static str) -> gpui::Div {
    column_of(text, selector, &NAMES)
}

/// The widest of `texts` in `text`'s font as KDE's Qt measures it at
/// `scale` (K251), where the system's face measures every one of them, as a
/// drop-down sized to its rows takes it; `None` where it measures none, and
/// the drop-down takes their advance.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
fn qt_widest(text: &native_theme::TextStyle, texts: &[&str], scale: f32) -> Option<f32> {
    let family: std::sync::Arc<str> = crate::font_family(&text.family).as_ref().into();
    let widths: Vec<Option<f32>> = texts
        .iter()
        .map(|each| {
            crate::widgets::bounding::bounding_width(
                (&family, text.weight, text.style),
                text.size_px,
                each,
                scale,
            )
        })
        .collect();
    assert!(
        widths.iter().all(Option::is_some) || widths.iter().all(Option::is_none),
        "every text measured or none: {widths:?}"
    );
    widths
        .into_iter()
        .collect::<Option<Vec<f32>>>()
        .and_then(|widths| widths.into_iter().reduce(f32::max))
}

/// Without the system's faces no text is measured as Qt measures it.
#[cfg(not(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
)))]
fn qt_widest(_: &native_theme::TextStyle, _: &[&str], _: f32) -> Option<f32> {
    None
}

/// `texts` in `text`'s font, one under the other, the column as wide as the
/// widest, under `selector`.
fn column_of(
    text: &native_theme::TextStyle,
    selector: &'static str,
    texts: &[&'static str],
) -> gpui::Div {
    let face = crate::uncoloured_font(text, "the rows' font");
    assert!(face.is_ok(), "{:?}", face.as_ref().err());
    let Ok(face) = face else {
        return div();
    };
    let mut column = div()
        .debug_selector(move || selector.into())
        .flex()
        .flex_col()
        .flex_none()
        .font_family(crate::font_family(face.family))
        .text_size(px(face.size))
        .font_weight(gpui::FontWeight(f32::from(face.weight)))
        .children(texts.iter().copied());
    column.text_style().font_style = Some(face.style);
    column
}

/// K250: gpui's `Input` adds no room of its own that clips the widest row
/// of an editable combo box sized to its rows. That row's title, the text,
/// is laid unscrolled, and its width as the field measured it (K251, else
/// its advance) ends inside the editor, 8 before the arrow's column, as in
/// Breeze: 30 from the text's end to the frame's trailing edge, of which
/// the column takes 20 and `edit_arrow_inset` 2.
#[gpui::test]
fn an_editable_drop_downs_widest_row_is_not_clipped(cx: &mut TestAppContext) {
    let (cx, edited) = edit_window(cx);
    settle(cx);
    let input = edited.input();
    // Every letter of gpui's test text system is as wide as every other.
    let widest = NAMES.iter().copied().max_by_key(|name| name.len());
    assert_eq!(widest, Some("Elementary"));
    cx.update(|window, cx| input.update(cx, |input, cx| input.set_value("Elementary", window, cx)));
    settle(cx);
    let (text, area, scroll) = cx.update(|_, cx| {
        let s = input.read(cx);
        (
            s.range_to_bounds(&(0..s.value().len())),
            s.text_bounds(),
            s.scroll_offset(),
        )
    });
    let (Some(text), Some(area)) = (text, area) else {
        panic!("the text is laid out: {text:?} in {area:?}");
    };
    assert_eq!(scroll.x, px(0.), "the editor is not scrolled");
    // The field is sized by the widest row as Qt measures it (K251) where
    // the system's face measures it, which the text laid in gpui's test
    // text system is not: that width from the text's start.
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let scale = cx.update(|window, _| window.scale_factor());
    let laid = f32::from(text.size.width);
    let sized = qt_widest(&r.input.text(WidgetState::NONE), &NAMES, scale).unwrap_or(laid);
    let end = f32::from(text.left()) + sized;
    assert!(
        end <= f32::from(area.right()) + 0.01,
        "the widest row's end {end} inside the editor's {:?}",
        area.right()
    );
    let arrow = bounds(cx, "ec-arrow");
    let free = f32::from(arrow.left()) - end;
    assert!(
        (free - 8.).abs() < 0.01,
        "{free} between the widest row's end and the arrow's column, Breeze's 8"
    );
}

/// K250: a drop-down sized to its rows with no row takes 7 times the
/// advance of "x", in whole pixels; it counts its placeholder as one more
/// row, and an editable one does not count its field's placeholder, which
/// Qt leaves to the line edit (the placeholder's share not measured).
#[gpui::test]
fn a_drop_down_counts_its_placeholder_and_without_rows_seven_xs(cx: &mut TestAppContext) {
    const WIDE: &str = "A placeholder wider than every row";
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let items: Vec<Item> = NAMES
        .iter()
        .map(|title| Item {
            title: (*title).into(),
            off: false,
        })
        .collect();
    let fonts = (
        r.combo_box.label(WidgetState::NONE),
        r.input.text(WidgetState::NONE),
    );
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let (one, two) = (items.clone(), items.clone());
            let empty = window.use_keyed_state("sized-empty", cx, |window, cx| {
                DropDownState::new(SearchableVec::new(Vec::<Item>::new()), vec![], window, cx)
            });
            let shown = window.use_keyed_state("sized-shown", cx, move |window, cx| {
                DropDownState::new(SearchableVec::new(one), vec![], window, cx)
            });
            let edited = window.use_keyed_state("sized-edited", cx, move |window, cx| {
                DropDownState::new(SearchableVec::new(two), vec![], window, cx)
            });
            let input = window.use_keyed_state("sized-input", cx, |window, cx| {
                gpui_component::input::InputState::new(window, cx).placeholder(WIDE)
            });
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(10.))
                .p(px(20.))
                .w(px(600.))
                .child(DropDown::new(&empty).id("empty"))
                .child(DropDown::new(&shown).id("shown").placeholder(WIDE))
                .child(EditableDropDown::new(&edited, &input).id("edited"))
                .child(column_of(&fonts.0, "x-column", &["x"]))
                .child(column_of(&fonts.0, "plain-wide", &[WIDE]))
                .child(column_of(&fonts.1, "edited-rows", &NAMES))
                .into_any_element()
        }),
    );
    settle(cx);
    let x = f32::from(bounds(cx, "x-column").size.width);
    assert!(x > 0., "the advance of x is measured");
    let scale = cx.update(|window, _| window.scale_factor());
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (label, edited) = (
        r.combo_box.label(WidgetState::NONE),
        r.input.text(WidgetState::NONE),
    );
    for (id, field, field_home, text) in [
        (
            "empty",
            r.combo_box.field(WidgetState::NONE),
            "combo_box.field",
            7. * x.round(),
        ),
        (
            "shown",
            r.combo_box.field(WidgetState::NONE),
            "combo_box.field",
            qt_widest(&label, &[WIDE], scale)
                .unwrap_or_else(|| f32::from(bounds(cx, "plain-wide").size.width)),
        ),
        (
            "edited",
            r.input.field(WidgetState::NONE),
            "input.field",
            qt_widest(&edited, &NAMES, scale)
                .unwrap_or_else(|| f32::from(bounds(cx, "edited-rows").size.width)),
        ),
    ] {
        let lead = crate::padding_of(&field)[3].unwrap_or_default();
        let band = crate::widgets::button::bands_inside(&field, field_home)[3].unwrap_or_default();
        // A plain one's box is its field and the field's margin (K250).
        let margin = if field_home == "combo_box.field" {
            field.margin.left + field.margin.right
        } else {
            0.
        };
        let want = lead + band + text + 30. + margin;
        let drawn = f32::from(bounds(cx, id).size.width);
        assert!(
            (drawn - want).abs() < 0.01,
            "{id}: {drawn} wide, {want} by its text ({lead} + {band} + {text} + 30 + {margin})"
        );
    }
}

/// K251's bounding width and K250's seven xs are Qt's measure,
/// `typography.text_metrics` `QtFontMetrics`, kde-breeze's alone: with it
/// unstated a drop-down sized to its rows takes its placeholder's width as
/// gpui lays the text out, and one with no row takes no width of seven xs.
#[gpui::test]
fn without_qts_text_metrics_a_drop_down_measures_as_gpui_does(cx: &mut TestAppContext) {
    const WIDE: &str = "A placeholder wider than every row";
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.typography.text_metrics = None;
    let font = r.combo_box.label(WidgetState::NONE);
    let items: Vec<Item> = NAMES
        .iter()
        .map(|title| Item {
            title: (*title).into(),
            off: false,
        })
        .collect();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let one = items.clone();
            let empty = window.use_keyed_state("sized-empty", cx, |window, cx| {
                DropDownState::new(SearchableVec::new(Vec::<Item>::new()), vec![], window, cx)
            });
            let shown = window.use_keyed_state("sized-shown", cx, move |window, cx| {
                DropDownState::new(SearchableVec::new(one), vec![], window, cx)
            });
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(10.))
                .p(px(20.))
                .w(px(600.))
                .child(DropDown::new(&empty).id("empty"))
                .child(DropDown::new(&shown).id("shown").placeholder(WIDE))
                .child(column_of(&font, "x-column", &["x"]))
                .child(column_of(&font, "plain-wide", &[WIDE]))
                .into_any_element()
        }),
    );
    settle(cx);
    let field = r.combo_box.field(WidgetState::NONE);
    let lead = crate::padding_of(&field)[3].unwrap_or_default();
    let band =
        crate::widgets::button::bands_inside(&field, "combo_box.field")[3].unwrap_or_default();
    let around = lead + band + 30. + field.margin.left + field.margin.right;
    let wide = f32::from(bounds(cx, "plain-wide").size.width);
    let shown = f32::from(bounds(cx, "shown").size.width);
    assert!(
        (shown - (around + wide)).abs() < 0.01,
        "shown: {shown} wide, {around} + gpui's {wide}"
    );
    let x = f32::from(bounds(cx, "x-column").size.width);
    let empty = f32::from(bounds(cx, "empty").size.width);
    assert!(
        (empty - (around + 7. * x.round())).abs() >= 0.01,
        "empty: {empty} wide, K250's seven xs without Qt's metrics"
    );
}

/// K250: a drop-down the application gives no width is as wide as its
/// field's line and padding on the leading side, its widest row's text in
/// the label's font and `combo_box.text_end_room`, plain or editable, an
/// editable one's line and padding `input.field`'s.
#[gpui::test]
fn a_drop_down_sizes_itself_to_its_rows(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.combo_box.text_end_room, Some(30.0), "K250");
    let items: Vec<Item> = NAMES
        .iter()
        .map(|title| Item {
            title: (*title).into(),
            off: false,
        })
        .collect();
    let fonts = (
        r.combo_box.label(WidgetState::NONE),
        r.input.text(WidgetState::NONE),
    );
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let (one, two) = (items.clone(), items.clone());
            let plain = window.use_keyed_state("sized-plain", cx, move |window, cx| {
                DropDownState::new(SearchableVec::new(one), vec![], window, cx)
            });
            let edited = window.use_keyed_state("sized-edited", cx, move |window, cx| {
                DropDownState::new(SearchableVec::new(two), vec![], window, cx)
            });
            let input = window.use_keyed_state("sized-input", cx, |window, cx| {
                gpui_component::input::InputState::new(window, cx)
            });
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(10.))
                .p(px(20.))
                .w(px(400.))
                .child(DropDown::new(&plain).id("plain"))
                .child(EditableDropDown::new(&edited, &input).id("edited"))
                .child(widest(&fonts.0, "plain-titles"))
                .child(widest(&fonts.1, "edited-titles"))
                .into_any_element()
        }),
    );
    settle(cx);
    let scale = cx.update(|window, _| window.scale_factor());
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for (id, field, field_home, titles, font) in [
        (
            "plain",
            r.combo_box.field(WidgetState::NONE),
            "combo_box.field",
            "plain-titles",
            r.combo_box.label(WidgetState::NONE),
        ),
        (
            "edited",
            r.input.field(WidgetState::NONE),
            "input.field",
            "edited-titles",
            r.input.text(WidgetState::NONE),
        ),
    ] {
        let lead = crate::padding_of(&field)[3].unwrap_or_default();
        let band = crate::widgets::button::bands_inside(&field, field_home)[3].unwrap_or_default();
        let text = qt_widest(&font, &NAMES, scale)
            .unwrap_or_else(|| f32::from(bounds(cx, titles).size.width));
        assert!(text > 0., "{id}: the rows' text is measured");
        // A plain one's box is its field and the field's margin (K250).
        let margin = if field_home == "combo_box.field" {
            field.margin.left + field.margin.right
        } else {
            0.
        };
        let want = lead + band + text + 30. + margin;
        let drawn = f32::from(bounds(cx, id).size.width);
        assert!(
            (drawn - want).abs() < 0.01,
            "{id}: {drawn} wide, {want} by its rows ({lead} + {band} + {text} + 30 + {margin})"
        );
    }
}

/// A drop-down sized to its rows lays its rows' texts out once: frames
/// drawn again with the same rows and theme, under the pointer and in its
/// fades, lay none.
#[gpui::test]
fn a_drop_down_measures_its_rows_once(cx: &mut TestAppContext) {
    let (cx, opened) = drop_window(cx, Setup::kde());
    settle(cx);
    let state = opened.state();
    let laid = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).laid.get());
    let first = laid(cx);
    assert_eq!(
        first,
        NAMES.len() + 1,
        "each row's text and the placeholder laid out once"
    );
    let trigger = bounds(cx, "dd");
    cx.simulate_mouse_move(centre(trigger), None, Modifiers::default());
    redraw(cx);
    settle(cx);
    assert_eq!(laid(cx), first, "frames drawn again lay no text");
}

/// K948: an editable drop-down's field is ringed by `combo_box.edit_focus`
/// where the theme states it, after a key alone, its offset from the
/// widget's edge; without it by `input.field`'s focus. kde-breeze states
/// both alike, so the test moves `edit_focus` 3 further out.
#[gpui::test]
fn the_editable_field_takes_edit_focus_where_stated(cx: &mut TestAppContext) {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(stated) = kde.combo_box.edit_focus.clone() else {
        panic!("kde-breeze states combo_box.edit_focus");
    };
    let ringed = |r: &native_theme::ResolvedTheme, cx: &mut TestAppContext| {
        let mut app = cx.clone();
        let (cx, edited) = edit_window_under(&mut app, r);
        settle(cx);
        let input = edited.input();
        cx.update(|window, cx| input.read(cx).focus_handle(cx).focus(window, cx));
        settle(cx);
        let clicked = cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR);
        cx.update(|window, cx| window.blur(cx));
        settle(cx);
        cx.simulate_keystrokes("tab");
        cx.update(|window, cx| input.read(cx).focus_handle(cx).focus(window, cx));
        settle(cx);
        let ring = cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR);
        (clicked, ring, bounds(cx, "ec"))
    };
    let mut moved = kde.clone();
    let mut further = stated;
    further.offset += 3.;
    moved.combo_box.edit_focus = Some(further);
    let mut unstated = kde.clone();
    unstated.combo_box.edit_focus = None;
    let mut grown = Vec::new();
    for r in [&moved, &unstated] {
        let (clicked, ring, field) = ringed(r, cx);
        assert!(clicked.is_none(), "no ring after a click: {clicked:?}");
        let Some(ring) = ring else {
            panic!("no ring after a key");
        };
        grown.push(f32::from(ring.size.width - field.size.width) / 2.);
    }
    assert!(
        (grown[0] - grown[1] - 3.).abs() < 0.01,
        "edit_focus's offset decides the ring: {grown:?}"
    );
}

/// K185, editable: Up, Down, Page Up and Page Down choose and set the text
/// without opening; Space types; Enter reaches the parent; Alt+Down and F4
/// open; a press on the arrow opens and a second one closes; a row chosen
/// sets the text; Enter on the open list chooses and reaches the parent.
#[gpui::test]
fn the_editable_keys_are_qcomboboxs(cx: &mut TestAppContext) {
    let (cx, edited) = edit_window(cx);
    settle(cx);
    let (state, input) = (edited.opened.state(), edited.input());
    cx.update(|window, cx| input.read(cx).focus_handle(cx).focus(window, cx));
    settle(cx);
    let text = |cx: &mut VisualTestContext| cx.update(|_, cx| input.read(cx).value().to_string());
    let is_open = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).is_open());
    press(cx, "down");
    assert_eq!(text(cx), "Breeze");
    assert!(!is_open(cx), "Down opens nothing");
    press(cx, "down");
    press(cx, "up");
    assert_eq!(text(cx), "Breeze");
    press(cx, "pagedown");
    assert_eq!(text(cx), "Cinnamon", "Page Down");
    press(cx, "pageup");
    assert_eq!(text(cx), "Breeze", "Page Up");
    press(cx, "down");
    press(cx, "alt-up");
    assert_eq!(text(cx), "Breeze", "Alt+Up");
    assert!(!is_open(cx), "they open nothing");
    assert_eq!(edited.opened.log.borrow().len(), 7, "one change per key");
    cx.simulate_input(" x");
    settle(cx);
    assert!(text(cx).ends_with(" x"), "Space types: {}", text(cx));
    press(cx, "enter");
    assert_eq!(edited.opened.enters.get(), 1, "Enter reaches the parent");
    assert!(!is_open(cx));
    for key in ["alt-down", "f4"] {
        press(cx, key);
        assert!(is_open(cx), "{key} opens");
        press(cx, "escape");
        assert!(!is_open(cx), "Escape closes");
    }
    let arrow = bounds(cx, "ec-arrow");
    cx.simulate_click(centre(arrow), Modifiers::default());
    settle(cx);
    assert!(is_open(cx), "a press on the arrow opens");
    cx.simulate_click(centre(arrow), Modifiers::default());
    settle(cx);
    assert!(!is_open(cx), "a second press closes");
    cx.simulate_click(centre(arrow), Modifiers::default());
    settle(cx);
    assert!(is_open(cx), "a third opens again");
    let row = bounds(cx, "native-drop-row-0-4");
    cx.simulate_click(centre(row), Modifiers::default());
    settle(cx);
    assert!(!is_open(cx));
    assert_eq!(text(cx), "Elementary", "a row chosen is the text");
    assert!(
        cx.update(|window, cx| input.read(cx).focus_handle(cx).is_focused(window)),
        "the field has the focus back"
    );
    press(cx, "alt-down");
    press(cx, "down");
    press(cx, "enter");
    assert!(!is_open(cx), "Enter closes");
    assert_eq!(text(cx), "Fluent", "Enter chose the current row");
    assert_eq!(edited.opened.enters.get(), 2, "and reaches the parent");
}

/// Right to left the arrow's column is on the left: in a drop-down
/// `arrow_inset` from the field's edge, in an editable combo box
/// `edit_arrow_inset` from the edge (K250).
#[gpui::test]
fn right_to_left_the_arrow_is_at_the_left_edge(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    {
        let (v, _) = drop_window(cx, Setup::kde());
        settle(v);
        let trigger = field_in(bounds(v, "dd"), &r);
        let arrow = bounds(v, "dd-arrow");
        let inset = r
            .combo_box
            .arrow_inset
            .expect("kde-breeze states arrow_inset");
        assert_eq!(
            Some(f32::from(arrow.size.width)),
            r.combo_box.arrow_area_width
        );
        assert_eq!(arrow.origin.x, trigger.origin.x + px(inset), "drop-down");
    }
    let (v, _) = edit_window(cx);
    settle(v);
    let field = bounds(v, "ec");
    let arrow = bounds(v, "ec-arrow");
    assert_eq!(
        Some(f32::from(arrow.size.width)),
        r.combo_box.arrow_area_width
    );
    let inset = r.combo_box.edit_arrow_inset.unwrap_or_default();
    assert_eq!(
        arrow.origin.x,
        field.origin.x + px(inset),
        "editable, edit_arrow_inset from the edge (K250)"
    );
}

/// K246: right to left a drop-down's text stands at the right of its label,
/// the label as far from the box's right edge as left to right from its
/// left, and its open list's rows' text at their right; left to right at
/// the left. GPUI Fast's glyphs, under a theme resolved for the direction.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn right_to_left_the_text_stands_at_the_right(base: &mut TestAppContext) {
    let mut leads = Vec::new();
    for rtl in [false, true] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        );
        let direction = if rtl {
            gpui_base::LayoutDirection::Rtl
        } else {
            gpui_base::LayoutDirection::Ltr
        };
        app.update(|cx| direction.set_global(cx));
        // The theme resolved for the direction, its sides swapped.
        let ctx = if rtl {
            ThemeContext::light().with_direction(native_theme::Direction::Rtl)
        } else {
            ThemeContext::light()
        };
        let (cx, _) = drop_window(
            &mut app,
            Setup {
                ctx,
                ..Setup::kde()
            },
        );
        settle(cx);
        // From the box's left and right edges to its glyphs' ink.
        let ink = |cx: &mut VisualTestContext, b: Bounds<Pixels>| {
            cx.update(|window, _| {
                let scale = window.scale_factor();
                let area = b.scale(scale);
                let glyphs: Vec<_> = scene_read::scene_glyphs(window)
                    .into_iter()
                    .filter(|(glyph, _)| area.contains(&glyph.center()))
                    .map(|(glyph, _)| glyph)
                    .collect();
                let left = glyphs.iter().map(|g| g.left().0).min_by(f32::total_cmp)?;
                let right = glyphs.iter().map(|g| g.right().0).max_by(f32::total_cmp)?;
                Some((
                    (left - area.left().0) / scale,
                    (area.right().0 - right) / scale,
                ))
            })
        };
        let label = bounds(cx, "dd-label");
        let Some((from_left, from_right)) = ink(cx, label) else {
            panic!("rtl {rtl}: no text in the label");
        };
        assert_eq!(
            from_right < from_left,
            rtl,
            "rtl {rtl}: the label's text {from_left} from its left, {from_right} from its right"
        );
        let whole = bounds(cx, "dd");
        leads.push(if rtl {
            whole.right() - label.right()
        } else {
            label.left() - whole.left()
        });
        open(cx);
        settle(cx);
        let row = bounds(cx, "native-drop-row-0-1");
        let Some((from_left, from_right)) = ink(cx, row) else {
            panic!("rtl {rtl}: no text in the open list's row");
        };
        assert_eq!(
            from_right < from_left,
            rtl,
            "rtl {rtl}: the row's text {from_left} from its left, {from_right} from its right"
        );
    }
    assert_eq!(
        leads.first(),
        leads.last(),
        "the label as far from the box's leading edge in both directions"
    );
}

/// Three colours a colour field offers.
fn colours() -> Vec<ColorChoice> {
    vec![
        ColorChoice::new("Red", gpui::red()),
        ColorChoice::new("Green", gpui::green()),
        ColorChoice::new("Blue", gpui::blue()),
    ]
}

/// Where a colour field's window keeps its state.
type ColourSlot = Rc<RefCell<Option<Entity<ColorFieldState>>>>;

/// A window under `preset` drawing a colour field "cf" 150 wide, red
/// chosen; its state and the colours each `on_change` was handed.
fn colour_window(
    cx: &mut TestAppContext,
    preset: Preset,
) -> (&mut VisualTestContext, ColourSlot, Rc<RefCell<Vec<Hsla>>>) {
    let slot = Rc::new(RefCell::new(None));
    let log = Rc::new(RefCell::new(Vec::new()));
    let (s, l) = (slot.clone(), log.clone());
    let cx = window_with(
        cx,
        Some((preset, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("cf-state", cx, |window, cx| {
                DropDownState::colors(colours(), Some(gpui::red()), window, cx)
            });
            *s.borrow_mut() = Some(state.clone());
            let l = l.clone();
            div()
                .p(px(20.))
                .w(px(190.))
                .child(
                    ColorField::new(&state)
                        .id("cf")
                        .on_change(move |colour, _, _| l.borrow_mut().push(colour)),
                )
                .into_any_element()
        }),
    );
    (cx, slot, log)
}

/// What a [`colour_list`] window keeps.
struct ColourList {
    state: ColourSlot,
    /// The colours `on_change` was handed.
    log: Rc<RefCell<Vec<Hsla>>>,
    /// How often `on_custom` ran.
    asked: Rc<Cell<usize>>,
    /// What else `on_custom` does.
    then: Rc<RefCell<Option<Asked>>>,
}

type Asked = Rc<dyn Fn(&mut Window, &mut App)>;

impl ColourList {
    fn state(&self) -> Entity<ColorFieldState> {
        self.state.borrow().clone().expect("the window was drawn")
    }

    fn colour(&self, cx: &mut VisualTestContext) -> Option<Hsla> {
        let state = self.state();
        cx.update(|_, cx| state.read(cx).color())
    }

    fn set(&self, cx: &mut VisualTestContext, colour: Hsla) -> bool {
        let state = self.state();
        let shown = cx
            .update(|window, cx| state.update(cx, |state, cx| state.set_color(colour, window, cx)));
        settle(cx);
        shown
    }
}

/// A grey of eight bits.
fn grey(level: u8) -> Hsla {
    let rgb = u32::from_be_bytes([0, level, level, level]);
    gpui::rgb(rgb).into()
}

/// The custom row and 26 greys, the first chosen, the third row disabled,
/// in a colour field "cf" 150 wide under `preset` for `ctx`.
fn colour_list(
    cx: &mut TestAppContext,
    preset: Preset,
    ctx: ThemeContext,
) -> (&mut VisualTestContext, ColourList) {
    colour_list_edited(cx, preset, ctx, |_| ())
}

/// [`colour_list`] with `edit` applied to the theme.
fn colour_list_edited(
    cx: &mut TestAppContext,
    preset: Preset,
    ctx: ThemeContext,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> (&mut VisualTestContext, ColourList) {
    let opened = ColourList {
        state: Rc::default(),
        log: Rc::default(),
        asked: Rc::default(),
        then: Rc::default(),
    };
    let (s, l, a, t) = (
        opened.state.clone(),
        opened.log.clone(),
        opened.asked.clone(),
        opened.then.clone(),
    );
    let cx = window_with_resolved(
        cx,
        preset,
        ctx,
        edit,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("cf-state", cx, |window, cx| {
                let greys = (1..=26_u8).map(|level| {
                    ColorChoice::new(format!("Grey {level}"), grey(level)).disabled(level == 2)
                });
                let choices = std::iter::once(ColorChoice::custom("Custom")).chain(greys);
                DropDownState::colors(choices.collect(), Some(grey(1)), window, cx)
            });
            *s.borrow_mut() = Some(state.clone());
            let (l, a, t) = (l.clone(), a.clone(), t.clone());
            div()
                .size_full()
                .p(px(20.))
                .child(
                    ColorField::new(&state)
                        .id("cf")
                        .w(px(150.))
                        .on_change(move |colour, _, _| l.borrow_mut().push(colour))
                        .on_custom(move |window, cx| {
                            a.set(a.get() + 1);
                            let then = t.borrow().clone();
                            if let Some(then) = then {
                                then(window, cx);
                            }
                        }),
                )
                .into_any_element()
        }),
    );
    cx.simulate_resize(gpui::size(px(400.), px(600.)));
    settle(cx);
    (cx, opened)
}

/// The colour field's list opened.
fn open_colours(cx: &mut VisualTestContext) {
    let field = bounds(cx, "cf");
    cx.simulate_click(centre(field), Modifiers::default());
    settle(cx);
}

/// K213: a colour's row is a list's row: no highlight at rest, the current
/// one's, the current one's under the pointer, held or not, and the pointer's
/// once a key moved the current row away, 2 inside the row at its sides and 1
/// above and below, under the colour's box. A disabled row under the pointer
/// takes the disabled highlight, held or not, and is never the current one.
/// Official GPUI's scene.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_colours_row_is_a_lists_row(cx: &mut TestAppContext) {
    use super::scroll_bars::{composited, near};
    for (ctx, fill, line, muted) in [
        (ThemeContext::light(), 0xbcdff1, 0x57b8ea, 0xe3e5e7),
        (ThemeContext::dark(), 0x264a5e, 0x399acd, 0x1f2124),
    ] {
        let what = format!("{:?}", ctx.scheme);
        let (cx, opened) = colour_list(cx, Preset::KdeBreeze, ctx);
        let scale = 2.0_f32;
        cx.simulate_scale_factor_change(scale);
        settle(cx);
        open_colours(cx);
        // The composited device pixel `x`, `y` of the row `at`, from its
        // right or lower edge where negative.
        let pixel = |cx: &mut VisualTestContext, at: &'static str, x: f32, y: f32| {
            let row = bounds(cx, at);
            let of = |v: f32, from: Pixels, to: Pixels| {
                0.5 + v + f32::from(if v < 0.0 { to } else { from }) * scale
            };
            let (x, y) = (
                of(x, row.left(), row.right()),
                of(y, row.top(), row.bottom()),
            );
            composited(cx, x, y, gpui::white())
        };
        // A row reaches over the panel's line at its sides (K131).
        let panel = pixel(cx, "native-drop-row-0-4", 120.0, 0.0);
        // The edges of the highlight on `at`: the inner half of its line,
        // which lies over the fill, its fill between line and box, and the
        // panel outside.
        let ring = |cx: &mut VisualTestContext, at: &'static str, line: u32, fill: u32| {
            for (x, y, want) in [
                (5.0, 24.0, Some(line)),
                (-6.0, 24.0, Some(line)),
                (120.0, 3.0, Some(line)),
                (120.0, -4.0, Some(line)),
                (120.0, 4.0, Some(fill)),
                (120.0, -5.0, Some(fill)),
                (3.0, 24.0, None),
                (-4.0, 24.0, None),
                (120.0, 1.0, None),
                (120.0, -2.0, None),
            ] {
                let got = pixel(cx, at, x, y);
                match want {
                    Some(want) => {
                        assert!(near(got, want), "{what}, {at} ({x}, {y}): {got:02x?}")
                    }
                    None => assert_eq!(got, panel, "{what}, {at} ({x}, {y})"),
                }
            }
        };
        assert_eq!(bounds(cx, "native-drop-row-0-1").size.height, px(24.));
        for (x, y) in [(5.0, 24.0), (120.0, 3.0), (120.0, 4.0)] {
            assert_eq!(pixel(cx, "native-drop-row-0-4", x, y), panel, "{what}");
        }
        ring(cx, "native-drop-row-0-1", 0x3daee9, 0x3daee9);
        let box_pixel = pixel(cx, "native-drop-row-0-1", 120.0, 24.0);
        assert!(near(box_pixel, 0x010101), "{what}: {box_pixel:02x?}");

        let third = centre(bounds(cx, "native-drop-row-0-3"));
        cx.simulate_mouse_move(third, None, Modifiers::default());
        settle(cx);
        ring(cx, "native-drop-row-0-3", 0x44bfff, 0x44bfff);
        press(cx, "down");
        ring(cx, "native-drop-row-0-3", line, fill);
        ring(cx, "native-drop-row-0-4", 0x3daee9, 0x3daee9);
        press(cx, "up");
        cx.simulate_mouse_down(third, gpui::MouseButton::Left, Modifiers::default());
        settle(cx);
        ring(cx, "native-drop-row-0-3", 0x44bfff, 0x44bfff);
        cx.simulate_mouse_up(
            gpui::point(px(1.), px(1.)),
            gpui::MouseButton::Left,
            Modifiers::default(),
        );
        settle(cx);

        let off = "native-drop-row-0-2";
        let second = centre(bounds(cx, off));
        cx.simulate_mouse_move(second, None, Modifiers::default());
        settle(cx);
        let [_, r, g, b] = u32::to_be_bytes(muted);
        let over = |from: [u8; 3], share: f32| {
            let mut to = [r, g, b];
            for (to, from) in to.iter_mut().zip(from) {
                let mixed = f32::from(*to) * share + f32::from(from) * (1.0 - share);
                *to = mixed.round() as u8;
            }
            to
        };
        let hex = |[r, g, b]: [u8; 3]| u32::from_be_bytes([0, r, g, b]);
        let fill = over(panel, 0.3);
        let line = over(fill, 0.8);
        ring(cx, off, hex(line), hex(fill));
        cx.simulate_mouse_down(second, gpui::MouseButton::Left, Modifiers::default());
        settle(cx);
        ring(cx, off, hex(line), hex(fill));
        cx.simulate_mouse_up(second, gpui::MouseButton::Left, Modifiers::default());
        settle(cx);
        let state = opened.state();
        let current = cx.update(|_, cx| state.read(cx).current(cx));
        assert_eq!(current.map(|row| row.row), Some(3), "{what}: still current");
        ring(cx, "native-drop-row-0-3", 0x3daee9, 0x3daee9);
        assert_eq!(opened.colour(cx), Some(grey(1)), "{what}: not chosen");
        assert!(opened.log.borrow().is_empty());
    }
}

/// K213: 27 rows show 13 of 24 at a time, 312 high.
#[gpui::test]
fn a_colour_fields_list_shows_thirteen_rows(cx: &mut TestAppContext) {
    let (cx, _) = colour_list(cx, Preset::KdeBreeze, ThemeContext::light());
    open_colours(cx);
    assert_eq!(bounds(cx, "native-drop-down-rows").size.height, px(312.));
}

/// K214: the custom row's text starts 4 from its left in both directions and
/// 4 from its top, alone until a colour is set, then over that colour's box.
#[gpui::test]
fn the_custom_rows_text_starts_at_the_left(cx: &mut TestAppContext) {
    for rtl in [false, true] {
        let (cx, opened) = colour_list(cx, Preset::KdeBreeze, ThemeContext::light());
        if rtl {
            cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
        }
        settle(cx);
        open_colours(cx);
        let four = gpui::point(px(4.), px(4.));
        let row = bounds(cx, "native-drop-row-0-0");
        assert_eq!(bounds(cx, "native-colour-text").origin, row.origin + four);
        press(cx, "escape");
        let colour = grey(200);
        assert!(opened.set(cx, colour));
        open_colours(cx);
        let row = bounds(cx, "native-drop-row-0-0");
        assert_eq!(bounds(cx, "native-colour-text").origin, row.origin + four);
        let (b, _) = colour_quad(cx, row, colour).expect("the custom colour's box");
        let three = gpui::point(px(3.), px(3.));
        assert_eq!(b.origin, row.origin + three);
    }
}

/// K214: the custom row's letters are the list's, the highlighted ones on
/// the current row, and over its colour's box black where that is brighter
/// than 128 of 255, else white, current or not. GPUI Fast's glyphs.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_custom_rows_letters_are_the_lists_or_read_on_its_colour(base: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        );
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let label = |s: WidgetState| {
            crate::text_color_of(&r.list.item_label(s)).expect("kde-breeze states it")
        };
        let (cx, opened) = colour_list(&mut app, Preset::KdeBreeze, ctx);
        let letters = |cx: &mut VisualTestContext, want: Hsla, what: &str| {
            let row = bounds(cx, "native-drop-row-0-0");
            let glyphs = cx.update(|window, _| {
                let b = row.scale(window.scale_factor());
                scene_read::scene_glyphs(window)
                    .into_iter()
                    .filter(|(g, _)| b.contains(&g.center()))
                    .map(|(_, c)| c)
                    .collect::<Vec<_>>()
            });
            assert!(!glyphs.is_empty(), "{what}: the text is painted");
            assert!(glyphs.iter().all(|c| same(*c, want)), "{what}: {glyphs:?}");
        };
        open_colours(cx);
        letters(cx, label(WidgetState::NONE), "another row current");
        press(cx, "home");
        letters(cx, label(WidgetState::SELECTED), "current");
        press(cx, "escape");
        for (level, want) in [(128, gpui::white()), (129, gpui::black())] {
            assert!(opened.set(cx, grey(level)));
            open_colours(cx);
            letters(cx, want, "current, over its colour");
            press(cx, "end");
            press(cx, "home");
            press(cx, "down");
            letters(cx, want, "over its colour");
            press(cx, "escape");
        }
    }
}

/// The custom row asks the application and changes nothing by itself, from
/// the list or a key on the closed field; `set_color` gives it a colour in
/// no other row, which the field shows, and chooses the row of a listed one.
#[gpui::test]
fn the_custom_row_asks_and_takes_a_colour_of_its_own(cx: &mut TestAppContext) {
    let (cx, opened) = colour_list(cx, Preset::KdeBreeze, ThemeContext::light());
    open_colours(cx);
    let custom = centre(bounds(cx, "native-drop-row-0-0"));
    cx.simulate_click(custom, Modifiers::default());
    settle(cx);
    assert!(cx.debug_bounds("native-drop-row-0-0").is_none(), "closed");
    assert_eq!(opened.asked.get(), 1);
    press(cx, "up");
    assert_eq!(opened.asked.get(), 2, "Up from the first colour");
    assert_eq!(opened.colour(cx), Some(grey(1)), "still the same");
    assert!(opened.log.borrow().is_empty());

    let own = gpui::rgb(0x00c8_6432).into();
    assert!(opened.set(cx, own));
    assert_eq!(opened.colour(cx), Some(own));
    let room = bounds(cx, "cf-label");
    assert!(colour_quad(cx, room, own).is_some(), "the field shows it");
    press(cx, "down");
    assert_eq!(*opened.log.borrow(), [grey(1)], "the row after the custom");
    assert!(opened.set(cx, grey(5)));
    let state = opened.state();
    let (row, kept) = cx.update(|_, cx| {
        let state = state.read(cx);
        (state.selected_index(), state.custom_color(cx))
    });
    assert_eq!(row.map(|row| row.row), Some(5), "the listed colour's row");
    assert_eq!(kept, Some(own), "the custom row keeps its colour");
    assert_eq!(opened.asked.get(), 2);

    let (cx, state, _) = colour_window(&mut cx.cx, Preset::KdeBreeze);
    let state = state.borrow().clone().expect("drawn");
    let shown =
        cx.update(|window, cx| state.update(cx, |state, cx| state.set_color(own, window, cx)));
    assert!(!shown, "no custom row");
    let kept = cx.update(|_, cx| state.read(cx).color());
    assert_eq!(kept, Some(gpui::red()));
}

/// The text of the custom row begins 4 from its left in both directions, its
/// first letter there. GPUI Fast's glyphs.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_custom_rows_first_letter_is_at_the_left(base: &mut TestAppContext) {
    for rtl in [false, true] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        );
        let (cx, _) = colour_list(&mut app, Preset::KdeBreeze, ThemeContext::light());
        if rtl {
            cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
        }
        settle(cx);
        open_colours(cx);
        let row = bounds(cx, "native-drop-row-0-0");
        let first = cx.update(|window, _| {
            let scale = window.scale_factor();
            let b = row.scale(scale);
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(glyph, _)| b.contains(&glyph.center()))
                .map(|(glyph, _)| (glyph.left().0 - b.left().0) / scale)
                .min_by(f32::total_cmp)
        });
        assert_eq!(first, Some(4.0), "right to left: {rtl}");
    }
}

/// Enter and Alt+Down on the custom row of the open list ask the application
/// and close the list, the field's colour the same. A callback may set the
/// rows anew, where the custom row keeps the colour it has unless another
/// row has it now, and it may close the window.
#[gpui::test]
fn the_keys_on_the_custom_row_ask_and_the_callback_may_do_anything(cx: &mut TestAppContext) {
    let (cx, opened) = colour_list(cx, Preset::KdeBreeze, ThemeContext::light());
    let state = opened.state();
    let is_open = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).is_open());
    focus_next(cx);
    for (at, key) in ["enter", "alt-down"].into_iter().enumerate() {
        press(cx, "space");
        press(cx, "home");
        press(cx, key);
        assert_eq!(opened.asked.get(), at + 1, "{key}");
        assert!(!is_open(cx), "{key}");
        assert_eq!(opened.colour(cx), Some(grey(1)), "{key}");
    }

    let own = grey(200);
    assert!(opened.set(cx, own));
    for (listed, row) in [(false, 0), (true, 2)] {
        let field = state.clone();
        *opened.then.borrow_mut() = Some(Rc::new(move |window, cx| {
            let mut choices = vec![
                ColorChoice::custom("Custom"),
                ColorChoice::new("Red", gpui::red()),
            ];
            if listed {
                choices.push(ColorChoice::new("Own", own));
            }
            field.update(cx, |field, cx| {
                field.set_items(SearchableVec::new(choices), window, cx);
            });
        }));
        press(cx, "space");
        press(cx, "home");
        press(cx, "enter");
        let (chosen, custom) = cx.update(|_, cx| {
            let field = state.read(cx);
            (field.selected_index(), field.custom_color(cx))
        });
        assert_eq!(opened.colour(cx), Some(own), "listed: {listed}");
        assert_eq!(chosen.map(|chosen| chosen.row), Some(row));
        assert_eq!(custom, (!listed).then_some(own));
    }

    *opened.then.borrow_mut() = Some(Rc::new(|window, _| window.remove_window()));
    press(cx, "space");
    press(cx, "home");
    super::button::key_down(cx, "enter", false);
    assert!(cx.cx.update(|cx| cx.windows().is_empty()), "closed");
}

/// Without an `on_custom` the custom row is disabled until it has a colour:
/// no key of the closed field stops on it and the list's pass over it.
#[gpui::test]
fn a_custom_row_nobody_answers_is_disabled(cx: &mut TestAppContext) {
    let slot: ColourSlot = Rc::default();
    let s = slot.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("cf-state", cx, |window, cx| {
                let mut choices = colours();
                choices.insert(1, ColorChoice::custom("Custom"));
                DropDownState::colors(choices, Some(gpui::red()), window, cx)
            });
            *s.borrow_mut() = Some(state.clone());
            ColorField::new(&state)
                .id("cf")
                .w(px(150.))
                .into_any_element()
        }),
    );
    settle(cx);
    let state = slot.borrow().clone().expect("drawn");
    let colour = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).color());
    focus_next(cx);
    press(cx, "down");
    assert_eq!(colour(cx), Some(gpui::green()), "past it");
    press(cx, "space");
    press(cx, "up");
    let current = cx.update(|_, cx| state.read(cx).current(cx));
    assert_eq!(current.map(|row| row.row), Some(0), "past it in the list");
    press(cx, "escape");
    cx.update(|window, cx| {
        state.update(cx, |state, cx| state.set_color(grey(9), window, cx));
        state.update(cx, |state, cx| state.set_color(gpui::red(), window, cx));
    });
    settle(cx);
    press(cx, "down");
    assert_eq!(colour(cx), Some(grey(9)), "a row as any with a colour");
}

/// Where gpui cannot draw the theme's highlight of the current row, its
/// shadow far too wide, the row is gpui-component's, so it shows still which
/// one is current.
#[gpui::test]
fn a_current_row_gpui_cannot_draw_is_the_components(cx: &mut TestAppContext) {
    use native_theme::{Color, ListRule, PartPatch, ShadowLayer, ThemePatch};
    let far = ShadowLayer {
        blur: 1e6,
        color: Color::new(0.0, 0.0, 0.0, 1.0),
        ..ShadowLayer::default()
    };
    let (cx, _) = colour_list_edited(cx, Preset::KdeBreeze, ThemeContext::light(), |r| {
        let part = PartPatch::new().shadows(Some(vec![far].into()));
        let rule = ListRule::new()
            .states(WidgetState::SELECTED)
            .highlight(part);
        r.apply_patch(&ThemePatch::new().list(rule));
    });
    open_colours(cx);
    let active = cx.update(|_, cx| gpui_component::ActiveTheme::theme(cx).list_active);
    let boxed = bounds(cx, "native-colour-box-row");
    assert!(boxed.size.height > px(10.), "{boxed:?}");
    let panel = bounds(cx, "native-drop-down-panel");
    let (row, _) = colour_quad(cx, panel, active).expect("the current row is filled");
    let second = panel.top() + px(24.)..panel.top() + px(48.);
    assert!(second.contains(&row.top()), "{row:?} in {panel:?}");
}

/// The pointer's row, hovered still after a key (K213), is the one under the
/// pointer after the wheel too, at once and later: no row takes the look
/// with it. GPUI Fast, which keeps what it painted of a scrolled list and
/// holds hover still for 100 ms.
#[gpui::test]
fn the_wheel_leaves_the_pointers_look_under_the_pointer(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let fill = |state: WidgetState| {
        let part = r.list.highlight(state);
        crate::fill_of(&part, "list.highlight").ok().flatten()
    };
    let hover = fill(WidgetState::HOVER).expect("kde-breeze states it");
    let (cx, _) = colour_list(cx, Preset::KdeBreeze, ThemeContext::light());
    open_colours(cx);
    let at = centre(bounds(cx, "native-drop-row-0-3"));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    settle(cx);
    press(cx, "down");
    let panel = bounds(cx, "native-drop-down-panel");
    let hovered = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let scale = window.scale_factor();
            let (panel, at) = (panel.scale(scale), at.scale(scale));
            scene_quads(window)
                .into_iter()
                .filter(|q| panel.contains(&q.bounds.center()))
                .filter(|q| q.background.as_solid().is_some_and(|c| same(c, hover)))
                .map(|q| q.bounds.contains(&at))
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(hovered(cx), [true]);
    for down in [-48., -120.] {
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(down))),
            modifiers: Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        redraw(cx);
        assert_eq!(hovered(cx), [true], "at once, {down}");
        settle(cx);
        assert_eq!(hovered(cx), [true], "later, {down}");
    }
}

/// Where the theme states no swatch the custom row is a row as the others,
/// its text in its content's room, over its box once it has a colour.
#[gpui::test]
fn without_a_swatch_the_custom_row_is_the_drop_downs(cx: &mut TestAppContext) {
    let (cx, opened) = colour_list(cx, Preset::Windows11, ThemeContext::light());
    open_colours(cx);
    let text = bounds(cx, "native-colour-text");
    let panel = bounds(cx, "native-drop-down-panel");
    assert!(panel.contains(&text.center()));
    // A press outside closes it: windows-11 states no `combo_box.interaction`,
    // so Escape is gpui-component's list's.
    let outside = point(panel.right() + px(10.), panel.bottom() + px(10.));
    cx.simulate_click(outside, Modifiers::default());
    settle(cx);
    assert!(opened.set(cx, grey(200)));
    open_colours(cx);
    let room = bounds(cx, "native-colour-text");
    assert!(colour_quad(cx, room, grey(200)).is_some());
}

/// The last quad filled with `colour` inside `room` (logical), as logical
/// bounds, with its top left corner's radius.
fn colour_quad(
    cx: &mut VisualTestContext,
    room: Bounds<Pixels>,
    colour: Hsla,
) -> Option<(Bounds<Pixels>, f32)> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let b = room.scale(scale);
        scene_quads(window)
            .into_iter()
            .rfind(|q| {
                b.contains(&q.bounds.center())
                    && q.background.as_solid().is_some_and(|c| same(c, colour))
            })
            .map(|q| {
                let o = q.bounds.origin;
                let s = q.bounds.size;
                (
                    Bounds::new(
                        point(px(o.x.0 / scale), px(o.y.0 / scale)),
                        gpui::size(px(s.width.0 / scale), px(s.height.0 / scale)),
                    ),
                    q.corner_radii.top_left.0 / scale,
                )
            })
    })
}

/// K133: under kde-breeze the chosen colour is a box 1 inside the label's
/// room with corners 2; a colour's row is the text's line and 3 above and
/// below high, its box 3 inside it; a choice reports the colour once and
/// shows it.
#[gpui::test]
fn the_colour_field_shows_the_colour_and_its_rows(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let swatch = r.combo_box.swatch.expect("kde-breeze states the swatch");
    let (cx, state, log) = colour_window(cx, Preset::KdeBreeze);
    settle(cx);
    let room = bounds(cx, "cf-label");
    let (b, radius) = colour_quad(cx, room, gpui::red()).expect("the chosen colour's box");
    let inset = swatch.field_inset;
    assert_eq!(b.origin.x, room.origin.x + px(inset.left), "left inset");
    assert_eq!(b.origin.y, room.origin.y + px(inset.top), "top inset");
    assert_eq!(
        b.size.width,
        room.size.width - px(inset.left + inset.right),
        "the room's width less the insets"
    );
    assert_eq!(
        b.size.height,
        room.size.height - px(inset.top + inset.bottom),
        "the room's height less the insets"
    );
    assert_eq!(radius, swatch.radius, "the box's corners");
    let field = bounds(cx, "cf");
    cx.simulate_click(centre(field), Modifiers::default());
    settle(cx);
    let row = bounds(cx, "native-drop-row-0-1");
    let (b, _) = colour_quad(cx, row, gpui::green()).expect("the row's box");
    let i = px(swatch.row_inset);
    assert_eq!(b.origin.x, row.origin.x + i, "the row's box 3 inside, left");
    assert_eq!(b.origin.y, row.origin.y + i, "top");
    assert_eq!(b.size.width, row.size.width - i - i, "width");
    assert_eq!(
        row.size.height,
        b.size.height + i + i,
        "the row its line and twice the inset"
    );
    cx.simulate_click(centre(row), Modifiers::default());
    settle(cx);
    assert_eq!(*log.borrow(), [gpui::green()]);
    let chosen = cx.update(|_, cx| state.borrow().as_ref().and_then(|s| s.read(cx).color()));
    assert_eq!(chosen, Some(gpui::green()));
    let room = bounds(cx, "cf-label");
    assert!(
        colour_quad(cx, room, gpui::green()).is_some(),
        "the field shows it"
    );
}

/// Where the theme states no swatch, the box fills the label's room with
/// square corners.
#[gpui::test]
fn an_unstated_swatch_fills_its_room(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert!(r.combo_box.swatch.is_none());
    let (cx, _, _) = colour_window(cx, Preset::Adwaita);
    settle(cx);
    let room = bounds(cx, "cf-label");
    let (b, radius) = colour_quad(cx, room, gpui::red()).expect("the chosen colour's box");
    assert_eq!(b.origin, room.origin);
    assert_eq!(b.size.width, room.size.width);
    assert_eq!(radius, 0.0);
}

/// The review of gpui round 24, S1 (K558): on X11, under kde-breeze's
/// `layout.popup_placement`, the open list is placed by the connector's
/// `QtPlaced`, so it moves by `global_rounded_shift` of its place in the
/// window; at some scale of 0.75, 1.25, 1.5 and 1.75 that shift is not 0.
/// Elsewhere it stays.
#[gpui::test]
fn the_open_list_lies_where_kdes_qt_puts_it_on_x11(cx: &mut TestAppContext) {
    use crate::widgets::popup::{global_rounded_shift, take_x11_in_test};
    let (cx, _) = drop_window(cx, Setup::kde());
    settle(cx);
    open(cx);
    let mut moved = false;
    for scale in [0.75_f32, 1.25, 1.5, 1.75] {
        take_x11_in_test(false);
        cx.simulate_scale_factor_change(scale);
        settle(cx);
        let laid = bounds(cx, "native-drop-down-panel").origin;
        take_x11_in_test(true);
        redraw(cx);
        let placed = bounds(cx, "native-drop-down-panel").origin;
        take_x11_in_test(false);
        let window = cx.update(|window, _| window.bounds().origin);
        let shift = global_rounded_shift(laid, window, scale).expect("a shift");
        let near = |a: Pixels, b: Pixels| (f32::from(a) - f32::from(b)).abs() < 1e-3;
        assert!(
            near(placed.x - laid.x, shift.x) && near(placed.y - laid.y, shift.y),
            "{scale}: moved by {:?}, Qt's {shift:?}",
            placed - laid
        );
        moved |= shift != gpui::point(px(0.0), px(0.0));
    }
    assert!(moved, "a scale where Qt's place differs");
}
