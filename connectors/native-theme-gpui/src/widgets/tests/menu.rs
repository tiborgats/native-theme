//! G9's menu tests (0.8.3 spec, the gpui part, G9, Tests): a [`Menu`]'s
//! rows, panel, separator, section, checks and submenu under kde-breeze,
//! its keys and its focus, and a [`MenuBar`]'s open title, read from the
//! laid-out and painted frame on both engines.

use gpui::{Bounds, FocusHandle, Focusable as _, Hsla, Pixels};
use native_theme::{Direction, ResolvedTheme, WidgetState};

use super::*;

gpui::actions!(native_menu_test, [Ping]);

/// The menu shown in the window, once built.
type Slot = Rc<RefCell<Option<Entity<Menu>>>>;

/// What a test window holds: the menu's slot, the element that has the
/// focus before the menu opens, and how often `Ping` reached it.
struct Stage {
    slot: Slot,
    anchor: FocusHandle,
    pinged: Rc<Cell<usize>>,
}

/// A window under `r` whose element `anchor` takes `Ping`s, with the menu
/// of the slot `left` from the window's left edge.
fn stage<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    left: Rc<Cell<f32>>,
) -> (&'a mut VisualTestContext, Stage) {
    let slot: Slot = Rc::default();
    let pinged = Rc::new(Cell::new(0));
    let anchor = cx.update(|cx| cx.focus_handle());
    let (held, focus, count) = (slot.clone(), anchor.clone(), pinged.clone());
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            let count = count.clone();
            div()
                .size_full()
                .relative()
                .child(
                    div()
                        .id("anchor")
                        .track_focus(&focus)
                        .on_action(move |_: &Ping, _, _| count.set(count.get() + 1))
                        .size(px(10.)),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(40.))
                        .left(px(left.get()))
                        .w(px(240.))
                        .children(held.borrow().clone()),
                )
                .into_any_element()
        }),
    );
    (
        cx,
        Stage {
            slot,
            anchor,
            pinged,
        },
    )
}

/// Opens the menu `f` builds with the focus on the anchor, and lays it out
/// twice (a submenu is placed by the bounds of the frame before).
fn open(
    cx: &mut VisualTestContext,
    stage: &Stage,
    f: impl FnOnce(MenuBuilder) -> MenuBuilder,
) -> Entity<Menu> {
    let anchor = stage.anchor.clone();
    let menu = cx.update(|window, cx| {
        anchor.focus(window, cx);
        Menu::build(window, cx, f)
    });
    *stage.slot.borrow_mut() = Some(menu.clone());
    renew(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(PANEL_FADE_MS));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    menu
}

/// Draws the window again with the harness rendered anew, as GPUI Fast
/// keeps a view's last render until it is notified.
fn renew(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        if let Some(Some(root)) = window.root::<Harness>() {
            root.update(cx, |_, cx| cx.notify());
        }
    });
    redraw(cx);
}

/// Longer than kde-breeze's panel fade in (K59, 150 ms), so the panel is
/// drawn whole.
const PANEL_FADE_MS: u64 = 400;

/// The rows the tests open: a row with an action, two checkable rows, a
/// separator, a disabled row, a section and a submenu.
fn rows(pinged: Rc<Cell<usize>>) -> impl FnOnce(MenuBuilder) -> MenuBuilder {
    move |b| {
        b.item(MenuItem::new("Open").action(Box::new(Ping)))
            .item(MenuItem::new("Wrap").checked(true))
            .item(MenuItem::new("Fold").checked(false))
            .separator()
            .item(
                MenuItem::new("Gone")
                    .disabled(true)
                    .on_click(move |_, _| pinged.set(pinged.get() + 100)),
            )
            .section("Recent")
            .submenu("More", |b| b.item(MenuItem::new("Inner")))
    }
}

/// The index of each row of [`rows`].
const OPEN: usize = 0;
const WRAP: usize = 1;
const SEPARATOR: usize = 3;
const GONE: usize = 4;
const SECTION: usize = 5;
const MORE: usize = 6;

fn row(cx: &mut VisualTestContext, depth: usize, ix: usize) -> Bounds<Pixels> {
    let name = format!("native-menu-row-{depth}-{ix}");
    cx.debug_bounds(Box::leak(name.into_boxed_str()))
        .unwrap_or_else(|| panic!("row {depth}-{ix} was not laid out"))
}

fn part(cx: &mut VisualTestContext, what: &str, depth: usize, ix: usize) -> Bounds<Pixels> {
    let name = format!("native-menu-{what}-{depth}-{ix}");
    cx.debug_bounds(Box::leak(name.into_boxed_str()))
        .unwrap_or_else(|| panic!("{what} {depth}-{ix} was not laid out"))
}

fn panel(cx: &mut VisualTestContext, depth: usize) -> Option<Bounds<Pixels>> {
    let name = format!("native-menu-panel-{depth}");
    cx.debug_bounds(Box::leak(name.into_boxed_str()))
}

/// The quads painted inside `b`, in device pixels.
fn quads_in(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let b = b.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| b.contains(&q.bounds.center()))
            .collect()
    })
}

/// Whether a quad covering `b` is filled `fill`.
fn filled(cx: &mut VisualTestContext, b: Bounds<Pixels>, fill: Hsla) -> bool {
    let scale = cx.update(|window, _| window.scale_factor());
    let scaled = b.scale(scale);
    quads_in(cx, b)
        .iter()
        .any(|q| q.background.as_solid() == Some(fill) && q.bounds == scaled)
}

fn fill(part: &native_theme::PartStyle, home: &str) -> Hsla {
    crate::fill_of(part, "menu test")
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("kde-breeze states {home}'s fill"))
}

fn kde() -> ResolvedTheme {
    preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
}

fn near(a: Pixels, b: f32) -> bool {
    (f32::from(a) - b).abs() < 0.01
}

/// kde-breeze light: a row at rest draws no highlight; the highlighted row
/// (by key or pointer) `menu.item(HOVER)`'s fill over the whole row, the
/// pressed one `menu.item(HOVER | PRESSED)`'s; a disabled row is never
/// highlighted. No state moves the row's text (the line is painted, not
/// laid out).
#[gpui::test]
fn menu_rows_draw_each_state(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let hover = fill(&r.menu.item(WidgetState::HOVER), "menu.item(HOVER)");
        let pressed = fill(
            &r.menu.item(WidgetState::HOVER | WidgetState::PRESSED),
            "menu.item(HOVER | PRESSED)",
        );
        let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
        let menu = open(cx, &stage, rows(stage.pinged.clone()));
        let open_row = row(cx, 0, OPEN);
        let label_at_rest = part(cx, "label", 0, OPEN);
        assert!(!filled(cx, open_row, hover), "a row at rest is highlighted");

        activate_key(cx, "down");
        redraw(cx);
        assert_eq!(menu.read_with(cx, |m, _| m.highlighted()), Some(OPEN));
        assert!(filled(cx, open_row, hover), "the highlighted row's fill");
        assert_eq!(
            part(cx, "label", 0, OPEN),
            label_at_rest,
            "the highlight moves the text"
        );

        cx.simulate_mouse_move(centre(open_row), None, Modifiers::default());
        cx.simulate_mouse_down(
            centre(open_row),
            gpui::MouseButton::Left,
            Modifiers::default(),
        );
        redraw(cx);
        assert!(filled(cx, open_row, pressed), "the pressed row's fill");
        assert_eq!(
            part(cx, "label", 0, OPEN),
            label_at_rest,
            "the press moves the text"
        );

        let gone = row(cx, 0, GONE);
        cx.simulate_mouse_move(centre(gone), None, Modifiers::default());
        redraw(cx);
        assert_eq!(
            menu.read_with(cx, |m, _| m.highlighted()),
            None,
            "a disabled row is highlighted"
        );
        assert!(
            !filled(cx, gone, hover),
            "a disabled row draws the highlight"
        );
    }
}

/// The row's text is laid in `menu.item_label`'s font: its line is the
/// line the style states.
#[gpui::test]
fn the_item_text_is_the_menu_font(cx: &mut TestAppContext) {
    let r = kde();
    let label = r.menu.item_label(WidgetState::NONE);
    let line = crate::uncoloured_font(&label, "menu.item_label")
        .ok()
        .and_then(|font| font.line);
    let Some(line) = line else {
        panic!("kde-breeze states the menu text's line");
    };
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, rows(stage.pinged.clone()));
    let text = part(cx, "label", 0, OPEN);
    assert!(
        near(text.size.height, line),
        "the text's line {text:?}, not {line}"
    );
}

/// 2102: the panel draws `menu.panel`'s line, not `popover.panel`'s.
#[gpui::test]
fn the_panel_draws_menu_panel_over_popover_panel(cx: &mut TestAppContext) {
    let r = kde();
    let Some(edge) = crate::stroke_color_of(&r.menu.panel(WidgetState::NONE)) else {
        panic!("kde-breeze states the menu panel's line");
    };
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, rows(stage.pinged.clone()));
    let Some(b) = panel(cx, 0) else {
        panic!("the panel was not laid out");
    };
    let scaled = b.scale(cx.update(|window, _| window.scale_factor()));
    let outlined = quads_in(cx, b)
        .iter()
        .any(|q| q.border_color == edge && q.border_widths.top.0 > 0. && q.bounds == scaled);
    assert!(outlined, "the panel is not outlined in {edge:?}");
}

/// K41, K89: in a menu with checkable rows the box stands 6 from the row's
/// leading edge and every label at 35; in a menu without, the label at 16
/// (`menu.label_inset`). Right to left (the theme resolved so and the
/// layout direction set), the same from the right edge, and the submenu's
/// arrow in its column 4 from the trailing edge (K43).
#[gpui::test]
fn a_checkable_row_puts_its_box_6_from_the_edge(cx: &mut TestAppContext) {
    let r = kde();
    let (Some([check_at, room]), Some(inset), Some([arrow_from, arrow_width])) =
        (r.menu.check_column, r.menu.label_inset, r.menu.arrow_column)
    else {
        panic!("kde-breeze states the check column, the label inset and the arrow column");
    };
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, rows(stage.pinged.clone()));
    let wrap = row(cx, 0, WRAP);
    let check = part(cx, "check", 0, WRAP);
    assert!(
        near(check.left() - wrap.left(), check_at),
        "the box at {check:?} in {wrap:?}"
    );
    for ix in [OPEN, WRAP, MORE] {
        let text = part(cx, "label", 0, ix);
        let at = row(cx, 0, ix);
        assert!(
            near(text.left() - at.left(), inset + room),
            "row {ix}'s label at {text:?} in {at:?}"
        );
    }
    let more = row(cx, 0, MORE);
    let arrow = part(cx, "arrow", 0, MORE);
    assert!(
        near(more.right() - arrow.right(), arrow_from),
        "the arrow at {arrow:?}"
    );
    assert!(
        near(arrow.size.width, arrow_width),
        "the arrow's column {arrow:?}"
    );

    open(cx, &stage, |b| b.item(MenuItem::new("Plain")));
    let plain = row(cx, 0, 0);
    let text = part(cx, "label", 0, 0);
    assert!(
        near(text.left() - plain.left(), inset),
        "a plain row's label at {text:?}"
    );
}

#[gpui::test]
fn right_to_left_mirrors_the_check_column_and_arrow(cx: &mut TestAppContext) {
    let r = preset_resolved(
        Preset::KdeBreeze,
        &ThemeContext::light().with_direction(Direction::Rtl),
    );
    let (Some([check_at, room]), Some(inset), Some([arrow_from, _])) =
        (r.menu.check_column, r.menu.label_inset, r.menu.arrow_column)
    else {
        panic!("kde-breeze states the check column, the label inset and the arrow column");
    };
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, rows(stage.pinged.clone()));
    let wrap = row(cx, 0, WRAP);
    let check = part(cx, "check", 0, WRAP);
    assert!(
        near(wrap.right() - check.right(), check_at),
        "the box at {check:?} in {wrap:?}"
    );
    let text = part(cx, "label", 0, WRAP);
    assert!(
        near(wrap.right() - text.right(), inset + room),
        "the label at {text:?}"
    );
    let more = row(cx, 0, MORE);
    let arrow = part(cx, "arrow", 0, MORE);
    assert!(
        near(arrow.left() - more.left(), arrow_from),
        "the arrow at {arrow:?}"
    );
}

/// K86, K87: the separator's line is `menu.separator`'s thickness with its
/// margins round it; K89: a section is at least its stated height.
#[gpui::test]
fn the_separator_and_the_section_have_their_room(cx: &mut TestAppContext) {
    let r = kde();
    let line = r.menu.separator(WidgetState::NONE);
    let (Some(thick), Some(section)) = (line.min_size[1], r.menu.section) else {
        panic!("kde-breeze states the separator's thickness and the section");
    };
    let m = line.margin;
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, rows(stage.pinged.clone()));
    let room = row(cx, 0, SEPARATOR);
    let drawn = bounds(cx, "native-menu-separator");
    assert!(near(drawn.size.height, thick), "the line {drawn:?}");
    assert!(
        near(drawn.left() - room.left(), m.left),
        "its left margin {drawn:?} {room:?}"
    );
    assert!(
        near(room.right() - drawn.right(), m.right),
        "its right margin"
    );
    assert!(near(drawn.top() - room.top(), m.top), "its top margin");
    assert!(
        near(room.bottom() - drawn.bottom(), m.bottom),
        "its bottom margin"
    );
    let heading = row(cx, 0, SECTION);
    assert!(
        f32::from(heading.size.height) >= section.min_height - 0.01,
        "the section {heading:?} is lower than {}",
        section.min_height
    );
}

/// K84, K85: a submenu overlaps its menu by 4 and stands 4 above its row;
/// where it does not fit on the right it opens on the left, overlapping
/// the same.
#[gpui::test]
fn a_submenu_overlaps_by_4_and_flips(cx: &mut TestAppContext) {
    let r = kde();
    let Some([across, down]) = r.menu.submenu_offset else {
        panic!("kde-breeze states the submenu's offset");
    };
    let left = Rc::new(Cell::new(40.));
    let (cx, stage) = stage(cx, &r, left.clone());
    let menu = open(cx, &stage, rows(stage.pinged.clone()));
    activate_key(cx, "end");
    assert_eq!(menu.read_with(cx, |m, _| m.highlighted()), Some(MORE));
    activate_key(cx, "right");
    redraw(cx);
    redraw(cx);
    let (Some(parent), Some(child)) = (panel(cx, 0), panel(cx, 1)) else {
        panic!("the submenu did not open");
    };
    let more = row(cx, 0, MORE);
    assert!(
        near(child.left() - parent.right(), across),
        "{child:?} beside {parent:?}"
    );
    assert!(
        near(child.top() - more.top(), down),
        "{child:?} level with {more:?}"
    );

    let width = cx.update(|window, _| f32::from(window.viewport_size().width));
    left.set(width - 250.);
    open(cx, &stage, rows(stage.pinged.clone()));
    activate_key(cx, "up");
    activate_key(cx, "right");
    redraw(cx);
    redraw(cx);
    let (Some(parent), Some(child)) = (panel(cx, 0), panel(cx, 1)) else {
        panic!("the submenu did not open");
    };
    assert!(
        near(parent.left() - child.right(), across),
        "flipped {child:?} beside {parent:?}"
    );
}

/// Up and Down skip the disabled row, the separator and the section;
/// Right opens the submenu and Left closes it; Escape closes a submenu
/// alone, then the menu, handing the focus back; Enter dispatches the
/// row's action from the element that had the focus.
#[gpui::test]
fn keys_move_open_and_run(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let menu = open(cx, &stage, rows(stage.pinged.clone()));
    let lit = |cx: &mut VisualTestContext| menu.read_with(cx, |m, _| m.highlighted());
    activate_key(cx, "up");
    assert_eq!(lit(cx), Some(MORE), "Up from none goes to the last row");
    activate_key(cx, "up");
    assert_eq!(
        lit(cx),
        Some(2),
        "Up skips the section, the disabled row, the separator"
    );
    activate_key(cx, "end");
    activate_key(cx, "right");
    redraw(cx);
    let child = menu.read_with(cx, |m, _| m.submenu().cloned());
    let Some(child) = child else {
        panic!("Right did not open the submenu");
    };
    assert_eq!(child.read_with(cx, |m, _| m.highlighted()), Some(0));
    let focused = child.read_with(cx, |m, cx| m.focus_handle(cx));
    cx.update(|window, _| assert!(focused.is_focused(window), "the submenu has no focus"));
    assert!(panel(cx, 1).is_some(), "the submenu was not drawn");
    activate_key(cx, "escape");
    redraw(cx);
    assert!(
        menu.read_with(cx, |m, _| m.submenu().is_none()),
        "Escape left the submenu open"
    );
    assert_eq!(lit(cx), Some(MORE), "Escape closed more than the submenu");
    activate_key(cx, "home");
    activate_key(cx, "enter");
    redraw(cx);
    assert_eq!(
        stage.pinged.get(),
        1,
        "Enter did not dispatch the row's action"
    );
    let anchor = stage.anchor.clone();
    cx.update(|window, _| assert!(anchor.is_focused(window), "the focus was not handed back"));

    let menu = open(cx, &stage, rows(stage.pinged.clone()));
    activate_key(cx, "escape");
    redraw(cx);
    let anchor = stage.anchor.clone();
    cx.update(|window, _| assert!(anchor.is_focused(window), "Escape kept the focus"));
    let _ = menu;
}

/// Q7: kde-breeze's menu is native, and Qt's menus have no destructive
/// row, so a danger row is drawn as any other: highlighted, in
/// `menu.item(HOVER)`'s fill, not gpui-component's danger fill.
#[gpui::test]
fn a_danger_row_under_a_native_menu_is_a_plain_row(cx: &mut TestAppContext) {
    let r = kde();
    assert!(r.menu.is_native(), "kde-breeze's menu is native");
    let hover = fill(&r.menu.item(WidgetState::HOVER), "menu.item(HOVER)");
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, |b| b.item(MenuItem::new("Delete").danger(true)));
    activate_key(cx, "down");
    redraw(cx);
    let danger = row(cx, 0, 0);
    assert!(
        filled(cx, danger, hover),
        "the danger row's highlight is not the plain one"
    );
}

/// A click on a disabled row neither runs it nor closes the menu.
#[gpui::test]
fn a_disabled_row_does_not_click(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let menu = open(cx, &stage, rows(stage.pinged.clone()));
    let closed = Rc::new(Cell::new(false));
    let seen = closed.clone();
    cx.update(|window, cx| {
        window
            .subscribe(&menu, cx, move |_, _: &gpui::DismissEvent, _, _| {
                seen.set(true)
            })
            .detach();
    });
    let gone = row(cx, 0, GONE);
    cx.simulate_click(centre(gone), Modifiers::default());
    redraw(cx);
    assert_eq!(stage.pinged.get(), 0, "the disabled row ran");
    assert!(!closed.get(), "a click on a disabled row closed the menu");
}

/// 3387: a menu higher than the window is cut to the window and scrolls.
#[gpui::test]
fn a_menu_higher_than_the_window_scrolls(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, |b| {
        (0..200).fold(b, |b, n| b.item(MenuItem::new(format!("Row {n}"))))
    });
    let height = cx.update(|window, _| window.viewport_size().height);
    let Some(b) = panel(cx, 0) else {
        panic!("the panel was not laid out");
    };
    assert!(
        b.size.height <= height,
        "the panel {b:?} is higher than the window {height:?}"
    );
}

/// The open title stays `menu_bar.item(OPEN)` under the pointer.
#[gpui::test]
fn the_menu_bar_title_keeps_open_under_the_pointer(cx: &mut TestAppContext) {
    let r = kde();
    let open_fill = fill(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item(OPEN)");
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown = held.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| div().children(shown.borrow().clone()).into_any_element()),
    );
    let bar = cx.update(|_, cx| {
        cx.new(|cx| MenuBar::of(Vec::new(), cx).menu("File", |b| b.item(MenuItem::new("Quit"))))
    });
    *held.borrow_mut() = Some(bar.clone());
    renew(cx);
    let title = bounds(cx, "native-menu-title-0");
    cx.simulate_mouse_move(centre(title), None, Modifiers::default());
    cx.simulate_mouse_down(centre(title), gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    redraw(cx);
    assert!(
        bar.read_with(cx, |b, _| b.open_menu().is_some()),
        "the menu did not open"
    );
    assert!(
        filled(cx, title, open_fill),
        "the open title under the pointer"
    );
}
