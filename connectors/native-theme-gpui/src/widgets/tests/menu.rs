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

/// K88: the rows stand `menu.panel`'s padding inside its line, which the
/// frame paints without taking room: kde-breeze's 3 inside the 1 px line,
/// 4 from the panel's outer edge on every side.
#[gpui::test]
fn the_panels_padding_starts_inside_its_line(cx: &mut TestAppContext) {
    let r = kde();
    let part = r.menu.panel(WidgetState::NONE);
    let pad = crate::padding_of(&part);
    let line = crate::stroke_sides(&part, "menu.panel")
        .ok()
        .flatten()
        .unwrap_or_default();
    let mut room = [0f32; 4];
    for ((side, pad), line) in room.iter_mut().zip(pad).zip(line) {
        *side = pad.unwrap_or_default() + line.map(|(_, width)| width).unwrap_or_default();
    }
    assert_eq!(room, [4.; 4], "kde-breeze's menu panel is not K88's");
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, |b| {
        b.item(MenuItem::new("Open").action(Box::new(Ping)))
            .item(MenuItem::new("Close").action(Box::new(Ping)))
    });
    let Some(b) = panel(cx, 0) else {
        panic!("the panel was not laid out");
    };
    let (first, last) = (row(cx, 0, 0), row(cx, 0, 1));
    let [top, right, bottom, left] = room;
    assert!(near(first.top() - b.top(), top), "top: {first:?} in {b:?}");
    assert!(
        near(b.right() - first.right(), right),
        "right: {first:?} in {b:?}"
    );
    assert!(
        near(b.bottom() - last.bottom(), bottom),
        "bottom: {last:?} in {b:?}"
    );
    assert!(
        near(first.left() - b.left(), left),
        "left: {first:?} in {b:?}"
    );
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

/// The pointer moved to `at`, and the clock on by `ms`, the frame drawn
/// after each.
fn move_and_wait(cx: &mut VisualTestContext, at: gpui::Point<Pixels>, ms: u64) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    redraw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    redraw(cx);
    redraw(cx);
}

/// G9 review, must 2: Breeze's sloppy submenus (`SH_Menu_SloppySubMenus`,
/// close timeout 300 ms): the pointer crossing another row on its way into
/// a submenu leaves it open, and inside it the submenu's row is highlighted
/// again; resting on the other row longer than the timeout closes it.
#[gpui::test]
fn a_submenu_stays_open_while_the_pointer_crosses_a_row_into_it(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let menu = open(cx, &stage, |b| {
        b.submenu("More", |b| b.item(MenuItem::new("Inner")))
            .item(MenuItem::new("After"))
    });
    let is_open = |cx: &mut VisualTestContext| menu.read_with(cx, |m, _| m.submenu().is_some());
    let (more, after) = (row(cx, 0, 0), row(cx, 0, 1));
    move_and_wait(cx, centre(more), 200);
    assert!(is_open(cx), "the submenu did not open on its row");
    move_and_wait(cx, centre(after), 200);
    assert!(is_open(cx), "crossing a row closed the submenu at once");
    let inner = row(cx, 1, 0);
    move_and_wait(cx, centre(inner), 400);
    assert!(is_open(cx), "the submenu closed under the pointer");
    assert_eq!(
        menu.read_with(cx, |m, _| m.highlighted()),
        Some(0),
        "the submenu's row is not highlighted again"
    );
    move_and_wait(cx, centre(after), 400);
    assert!(
        !is_open(cx),
        "resting on another row past the timeout left the submenu open"
    );
}

/// G9 review, must 3: Right (Left right to left) on a row without a
/// submenu asks for the next menu of the bar, Left (Right) for the one
/// before, as `QMenuBar` reads the keys its menu passes on.
#[gpui::test]
fn the_neighbour_keys_follow_the_reading_direction(cx: &mut TestAppContext) {
    for rtl in [false, true] {
        let r = kde();
        let direction = if rtl {
            gpui_base::LayoutDirection::Rtl
        } else {
            gpui_base::LayoutDirection::Ltr
        };
        cx.update(|cx| direction.set_global(cx));
        let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
        let menu = open(cx, &stage, rows(stage.pinged.clone()));
        let seen: Rc<RefCell<Vec<MenuEvent>>> = Rc::default();
        let heard = seen.clone();
        cx.update(|window, cx| {
            window
                .subscribe(&menu, cx, move |_, e: &MenuEvent, _, _| {
                    heard.borrow_mut().push(*e)
                })
                .detach();
        });
        activate_key(cx, "down");
        let (forward, back) = if rtl {
            ("left", "right")
        } else {
            ("right", "left")
        };
        activate_key(cx, forward);
        activate_key(cx, back);
        assert_eq!(
            *seen.borrow(),
            vec![MenuEvent::Neighbour(true), MenuEvent::Neighbour(false)],
            "right to left {rtl}"
        );
    }
}

/// G9 review, must 4: a checked row's box is the check box's own
/// indicator: the same box and the same mark, at `checkbox.checkmark`'s
/// size (K36, K37), as a `widgets::Checkbox` draws them.
#[gpui::test]
fn a_checked_rows_box_is_the_check_boxs_indicator(cx: &mut TestAppContext) {
    let r = kde();
    assert_eq!(
        r.menu.check_style,
        Some(native_theme::MenuCheckStyle::Indicator)
    );
    let (menu_box, menu_mark) = {
        let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
        open(cx, &stage, |b| b.item(MenuItem::new("Wrap").checked(true)));
        (
            bounds(cx, "native-menu-indicator"),
            bounds(cx, "native-checkbox-mark"),
        )
    };
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            Checkbox::new("c")
                .label("Wrap")
                .checked(true)
                .into_any_element()
        }),
    );
    let (own_box, own_mark) = (
        bounds(cx, "native-checkbox-indicator"),
        bounds(cx, "native-checkbox-mark"),
    );
    assert_eq!(menu_box.size, own_box.size, "the box");
    assert_eq!(menu_mark.size, own_mark.size, "the mark");
    assert_eq!(
        menu_mark.origin - menu_box.origin,
        own_mark.origin - own_box.origin,
        "the mark's place in the box"
    );
}

/// Three rows built at one line of code, each with its context menu.
fn context_rows(handles: Rc<Vec<FocusHandle>>) -> Build {
    Box::new(move |_, _| {
        let rows = handles.iter().enumerate().map(|(ix, handle)| {
            div()
                .id(("context-row", ix))
                .track_focus(handle)
                .h(px(24.))
                .w(px(200.))
                .debug_selector(move || format!("context-row-{ix}"))
                .child(format!("Row {ix}"))
                .native_context_menu(|b| b.item(MenuItem::new("Cut")))
        });
        div()
            .size_full()
            .relative()
            .child(div().absolute().top(px(40.)).left(px(300.)).children(rows))
            .into_any_element()
    })
}

/// The frame drawn once a menu just opened has faded in whole.
fn faded_in(cx: &mut VisualTestContext) {
    redraw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(PANEL_FADE_MS));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    redraw(cx);
}

/// How many panels of the menu are drawn at `b`.
fn panels_at(cx: &mut VisualTestContext, r: &ResolvedTheme, b: Bounds<Pixels>) -> usize {
    let Some(edge) = crate::stroke_color_of(&r.menu.panel(WidgetState::NONE)) else {
        panic!("kde-breeze states the menu panel's line");
    };
    let scaled = b.scale(cx.update(|window, _| window.scale_factor()));
    quads_in(cx, b)
        .iter()
        .filter(|q| q.border_color == edge && q.border_widths.top.0 > 0. && q.bounds == scaled)
        .count()
}

/// G9 review, should 5: of rows built at one line of code, only the one
/// pressed draws the menu, once; Shift+F10 (`ShowContextMenu`) opens it at
/// the focused row's top start corner.
#[gpui::test]
fn a_context_menu_opens_once_on_its_own_row(cx: &mut TestAppContext) {
    let r = kde();
    let handles: Rc<Vec<FocusHandle>> =
        Rc::new(cx.update(|cx| (0..3).map(|_| cx.focus_handle()).collect()));
    let cx = window_with_preset_resolved(cx, &r, context_rows(handles.clone()));
    let second = bounds(cx, "context-row-1");
    let at = centre(second);
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Right, Modifiers::default());
    faded_in(cx);
    let Some(drawn) = panel(cx, 0) else {
        panic!("the context menu did not open");
    };
    assert_eq!(
        panels_at(cx, &r, drawn),
        1,
        "the menu is drawn more than once"
    );
    assert!(
        near(drawn.left(), f32::from(at.x)) && near(drawn.top(), f32::from(at.y)),
        "the menu {drawn:?} not at the pointer {at:?}"
    );
    activate_key(cx, "escape");
    redraw(cx);
    assert!(panel(cx, 0).is_none(), "Escape left the menu open");

    let third = bounds(cx, "context-row-2");
    let focus = handles[2].clone();
    cx.update(|window, cx| focus.focus(window, cx));
    redraw(cx);
    cx.dispatch_action(gpui_component::menu::ShowContextMenu);
    faded_in(cx);
    let Some(drawn) = panel(cx, 0) else {
        panic!("Shift+F10 did not open the menu");
    };
    assert_eq!(
        panels_at(cx, &r, drawn),
        1,
        "the menu is drawn more than once"
    );
    assert!(
        near(drawn.left(), f32::from(third.left())) && near(drawn.top(), f32::from(third.top())),
        "the menu {drawn:?} not at the focused row {third:?}"
    );
}

/// G9 review, should 7: right to left the menu's top right corner lies at
/// the pointer, as `QMenu::popup` moves it left by its width.
#[gpui::test]
fn right_to_left_a_context_menu_opens_left_of_the_pointer(cx: &mut TestAppContext) {
    let r = preset_resolved(
        Preset::KdeBreeze,
        &ThemeContext::light().with_direction(Direction::Rtl),
    );
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let handles: Rc<Vec<FocusHandle>> =
        Rc::new(cx.update(|cx| (0..3).map(|_| cx.focus_handle()).collect()));
    let cx = window_with_preset_resolved(cx, &r, context_rows(handles));
    let at = centre(bounds(cx, "context-row-0"));
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::default());
    redraw(cx);
    redraw(cx);
    let Some(drawn) = panel(cx, 0) else {
        panic!("the context menu did not open");
    };
    assert!(
        near(drawn.right(), f32::from(at.x)) && near(drawn.top(), f32::from(at.y)),
        "the menu {drawn:?} not left of the pointer {at:?}"
    );
}

/// G9 review, should 6: a key moving the highlight in a menu higher than
/// the window scrolls the row into view.
#[gpui::test]
fn keys_scroll_the_highlighted_row_into_view(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let menu = open(cx, &stage, |b| {
        (0..200).fold(b, |b, n| b.item(MenuItem::new(format!("Row {n}"))))
    });
    let shown = |cx: &mut VisualTestContext, ix: usize| {
        redraw(cx);
        redraw(cx);
        let Some(view) = panel(cx, 0) else {
            panic!("the panel was not laid out");
        };
        let at = row(cx, 0, ix);
        at.top() >= view.top() - px(0.01) && at.bottom() <= view.bottom() + px(0.01)
    };
    activate_key(cx, "up");
    assert_eq!(menu.read_with(cx, |m, _| m.highlighted()), Some(199));
    assert!(shown(cx, 199), "Up to the last row did not scroll to it");
    activate_key(cx, "down");
    assert_eq!(menu.read_with(cx, |m, _| m.highlighted()), Some(0));
    assert!(
        shown(cx, 0),
        "Down round to the first row did not scroll back"
    );
}

/// G9 review, should 9 (`QMenu::mouseReleaseEvent`): the row the button
/// comes up on runs, wherever it went down; a release off the menu leaves
/// no row pressed and runs nothing.
#[gpui::test]
fn the_row_under_the_release_runs(cx: &mut TestAppContext) {
    let r = kde();
    let pressed = fill(
        &r.menu.item(WidgetState::HOVER | WidgetState::PRESSED),
        "menu.item(HOVER | PRESSED)",
    );
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let ran: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let built = |ran: Rc<RefCell<Vec<&'static str>>>| {
        move |b: MenuBuilder| {
            let (a, c) = (ran.clone(), ran);
            b.item(MenuItem::new("First").on_click(move |_, _| a.borrow_mut().push("first")))
                .item(MenuItem::new("Second").on_click(move |_, _| c.borrow_mut().push("second")))
        }
    };
    open(cx, &stage, built(ran.clone()));
    let (first, second) = (row(cx, 0, 0), row(cx, 0, 1));
    cx.simulate_mouse_move(centre(first), None, Modifiers::default());
    cx.simulate_mouse_down(centre(first), gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(
        centre(second),
        Some(gpui::MouseButton::Left),
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        centre(second),
        gpui::MouseButton::Left,
        Modifiers::default(),
    );
    redraw(cx);
    assert_eq!(*ran.borrow(), vec!["second"], "the row under the release");

    open(cx, &stage, built(ran.clone()));
    let first = row(cx, 0, 0);
    cx.simulate_mouse_move(centre(first), None, Modifiers::default());
    cx.simulate_mouse_down(centre(first), gpui::MouseButton::Left, Modifiers::default());
    let off = gpui::point(px(5.), px(5.));
    cx.simulate_mouse_move(off, Some(gpui::MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(off, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(
        *ran.borrow(),
        vec!["second"],
        "a release off the menu ran a row"
    );
    assert!(
        !filled(cx, first, pressed),
        "the row stayed pressed after the release"
    );
}

/// The keys as `QMenu::keyPressEvent` under Breeze: Tab and Shift+Tab move
/// as Down and Up; Enter with nothing highlighted highlights the first row
/// and runs nothing; Space does nothing (`SH_Menu_SpaceActivatesItem`
/// false).
#[gpui::test]
fn tab_moves_enter_highlights_space_does_nothing(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let menu = open(cx, &stage, rows(stage.pinged.clone()));
    let lit = |cx: &mut VisualTestContext| menu.read_with(cx, |m, _| m.highlighted());
    activate_key(cx, "enter");
    assert_eq!(lit(cx), Some(OPEN), "Enter with none highlighted");
    assert_eq!(
        stage.pinged.get(),
        0,
        "Enter with none highlighted ran a row"
    );
    activate_key(cx, "tab");
    assert_eq!(lit(cx), Some(WRAP), "Tab as Down");
    activate_key(cx, "shift-tab");
    assert_eq!(lit(cx), Some(OPEN), "Shift+Tab as Up");
    activate_key(cx, "space");
    redraw(cx);
    assert_eq!(stage.pinged.get(), 0, "Space ran the row");
    assert!(panel(cx, 0).is_some(), "Space closed the menu");
}

/// G9 review, should 8: the row's text is laid in `menu.item_label`'s
/// font, not the body's: patched to its own family, weight and size, the
/// look carries them and the text is one line of that size.
#[gpui::test]
fn the_row_text_takes_an_edited_menu_font(cx: &mut TestAppContext) {
    use native_theme::{MenuRule, TextPatch, ThemePatch};
    let (size, weight, family) = (23.0, 700_u16, "Noto Serif");
    let mut r = kde();
    r.apply_patch(
        &ThemePatch::new().menu(
            MenuRule::new().item_label(
                TextPatch::new()
                    .size_px(size)
                    .weight(weight)
                    .family(std::sync::Arc::from(family)),
            ),
        ),
    );
    let label = r.menu.item_label(WidgetState::NONE);
    let body = r.typography.body.clone();
    assert!(
        label.size_px != body.size_px && label.weight != body.weight,
        "the patch did not set the menu text apart from the body"
    );
    let look = MenuLook::of(&r).unwrap_or_else(|e| panic!("the look maps: {e:?}"));
    let style = look.label_font().text().text_style().clone();
    assert_eq!(
        style.font_family,
        Some(crate::font_family(&std::sync::Arc::from(family)))
    );
    assert_eq!(style.font_weight, Some(gpui::FontWeight(f32::from(weight))));
    assert_eq!(style.font_size, Some(px(size).into()));
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, rows(stage.pinged.clone()));
    let text = part(cx, "label", 0, OPEN);
    let scale = cx.update(|window, _| window.scale_factor());
    let one = crate::stated_line(&label).unwrap_or(size * r.typography.line_height_multiplier);
    assert_eq!(
        text.size.height,
        px((one * scale).round() / scale),
        "one line of the menu's size"
    );
}

/// G9 review, should 8: a row's text and its shortcut are lettered in
/// `menu.item_label(q)` and `menu.shortcut(q)` at the row's state: at
/// rest, highlighted and disabled. GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_row_text_and_shortcut_take_their_state_colours(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    let r = kde();
    app.update(|cx| {
        let binding = gpui::KeyBinding::load("ctrl-o", Box::new(Ping), None, false, None, cx);
        let Ok(binding) = binding else {
            panic!("ctrl-o does not parse");
        };
        cx.bind_keys([binding]);
    });
    let (cx, stage) = stage(&mut app, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, |b| {
        b.item(MenuItem::new("Open").action(Box::new(Ping)))
            .item(MenuItem::new("Gone").action(Box::new(Ping)).disabled(true))
    });
    let glyphs = |cx: &mut VisualTestContext, b: Bounds<Pixels>| -> Vec<Hsla> {
        cx.update(|window, _| {
            let b = b.scale(window.scale_factor());
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(g, _)| b.contains(&g.center()))
                .map(|(_, c)| c)
                .collect()
        })
    };
    let colour = |text: native_theme::TextStyle, what: &str| {
        crate::text_color_of(&text).unwrap_or_else(|| panic!("kde-breeze states {what}'s colour"))
    };
    let check = |cx: &mut VisualTestContext, ix: usize, state: WidgetState| {
        for (what, want) in [
            ("label", colour(r.menu.item_label(state), "menu.item_label")),
            ("shortcut", colour(r.menu.shortcut(state), "menu.shortcut")),
        ] {
            let at = part(cx, what, 0, ix);
            let got = glyphs(cx, at);
            assert!(
                !got.is_empty() && got.iter().all(|&c| c == want),
                "row {ix}'s {what} at {state:?} in {want:?}: {got:?}"
            );
        }
    };
    check(cx, 0, WidgetState::NONE);
    check(cx, 1, WidgetState::DISABLED);
    activate_key(cx, "down");
    redraw(cx);
    check(cx, 0, WidgetState::HOVER);
}

/// At text scale 1 and 2 each row holds its text: the text lies inside the
/// row, and the highlight does not move it.
#[gpui::test]
fn a_row_holds_its_text_at_text_scale_1_and_2(cx: &mut TestAppContext) {
    for scale in [1.0, 2.0] {
        let r = preset_resolved(
            Preset::KdeBreeze,
            &ThemeContext::light().with_text_scale(scale),
        );
        let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
        open(cx, &stage, rows(stage.pinged.clone()));
        for ix in [OPEN, WRAP, MORE] {
            let (at, text) = (row(cx, 0, ix), part(cx, "label", 0, ix));
            assert!(
                text.top() >= at.top() - px(0.01) && text.bottom() <= at.bottom() + px(0.01),
                "scale {scale}: row {ix}'s text {text:?} out of {at:?}"
            );
        }
        let rest = part(cx, "label", 0, OPEN);
        activate_key(cx, "down");
        redraw(cx);
        assert_eq!(
            part(cx, "label", 0, OPEN),
            rest,
            "scale {scale}: the highlight moved the text"
        );
    }
}

/// K83: a submenu opens `timings.menu_hover_open_ms` (150 on KDE) after the
/// pointer comes onto its row, not before; the pointer leaving for a row
/// without one before then opens none; where the theme states no delay it
/// opens at once.
#[gpui::test]
fn a_submenu_opens_after_the_hover_delay(cx: &mut TestAppContext) {
    let r = kde();
    let Some(delay) = r.timings.menu_hover_open_ms else {
        panic!("kde-breeze states the hover delay");
    };
    let delay = u64::from(delay);
    let built = |b: MenuBuilder| {
        b.submenu("More", |b| b.item(MenuItem::new("Inner")))
            .item(MenuItem::new("After"))
    };
    let is_open = |cx: &mut VisualTestContext, menu: &Entity<Menu>| {
        menu.read_with(cx, |m, _| m.submenu().is_some())
    };
    let mut unstated = kde();
    unstated.timings.menu_hover_open_ms = None;
    for (theme, stated) in [(r, true), (unstated, false)] {
        let (cx, stage) = stage(cx, &theme, Rc::new(Cell::new(40.)));
        let menu = open(cx, &stage, built);
        let (more, after) = (row(cx, 0, 0), row(cx, 0, 1));
        if !stated {
            cx.simulate_mouse_move(centre(more), None, Modifiers::default());
            redraw(cx);
            assert!(is_open(cx, &menu), "with no delay stated, not open at once");
            continue;
        }
        move_and_wait(cx, centre(more), delay.saturating_sub(20));
        assert!(!is_open(cx, &menu), "open before the delay");
        move_and_wait(cx, centre(more), 40);
        assert!(is_open(cx, &menu), "not open after the delay");

        cx.simulate_mouse_move(centre(after), None, Modifiers::default());
        let menu = open(cx, &stage, built);
        move_and_wait(cx, centre(more), delay / 2);
        move_and_wait(cx, centre(after), delay.saturating_mul(2));
        assert!(
            !is_open(cx, &menu),
            "the pointer left the row and the submenu opened"
        );
    }
}

/// K89: a heading's text stands at `menu.section`'s leading padding,
/// centred across the box inside its top and bottom padding; its line runs
/// from the gap after the text to the trailing padding, centred the same;
/// right to left the same from the right edge.
#[gpui::test]
fn a_section_lays_its_text_and_line_in_its_padding(cx: &mut TestAppContext) {
    for rtl in [false, true] {
        let ctx = if rtl {
            ThemeContext::light().with_direction(Direction::Rtl)
        } else {
            ThemeContext::light()
        };
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let Some(room) = r.menu.section else {
            panic!("kde-breeze states the section");
        };
        let direction = if rtl {
            gpui_base::LayoutDirection::Rtl
        } else {
            gpui_base::LayoutDirection::Ltr
        };
        cx.update(|cx| direction.set_global(cx));
        let p = room.padding;
        let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
        open(cx, &stage, rows(stage.pinged.clone()));
        let heading = bounds(cx, "native-menu-section");
        let text = bounds(cx, "native-menu-section-text");
        let line = bounds(cx, "native-menu-section-line");
        let middle =
            (f32::from(heading.top()) + p.top + f32::from(heading.bottom()) - p.bottom) / 2.;
        let centre_of = |b: Bounds<Pixels>| f32::from(b.top() + b.bottom()) / 2.;
        let (lead, gap, trail) = if rtl {
            (
                heading.right() - text.right(),
                text.left() - line.right(),
                line.left() - heading.left(),
            )
        } else {
            (
                text.left() - heading.left(),
                line.left() - text.right(),
                heading.right() - line.right(),
            )
        };
        assert!(
            near(lead, p.left),
            "rtl {rtl}: the text at {text:?} in {heading:?}"
        );
        assert!(
            near(gap, room.gap),
            "rtl {rtl}: the line {line:?} after the text {text:?}"
        );
        assert!(
            near(trail, p.right),
            "rtl {rtl}: the line {line:?} to the padding"
        );
        assert!(
            (centre_of(text) - middle).abs() < 0.51,
            "rtl {rtl}: the text {text:?} not centred on {middle}"
        );
        assert!(
            (centre_of(line) - middle).abs() < 0.51,
            "rtl {rtl}: the line {line:?} not centred on {middle}"
        );
    }
}

/// A bar of File and View menus beside an element that holds the focus.
fn bar_stage(cx: &mut TestAppContext) -> (&mut VisualTestContext, Entity<MenuBar>, FocusHandle) {
    let r = kde();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown = held.clone();
    let anchor = cx.update(|cx| cx.focus_handle());
    let focus = anchor.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            div()
                .size_full()
                .child(div().children(shown.borrow().clone()))
                .child(div().id("anchor").track_focus(&focus).size(px(10.)))
                .into_any_element()
        }),
    );
    let bar = cx.update(|_, cx| {
        cx.new(|cx| {
            MenuBar::of(Vec::new(), cx)
                .menu("File", |b| b.item(MenuItem::new("Quit")))
                .menu("View", |b| b.item(MenuItem::new("Zoom")))
        })
    });
    *held.borrow_mut() = Some(bar.clone());
    renew(cx);
    let focused = anchor.clone();
    cx.update(|window, cx| focused.focus(window, cx));
    redraw(cx);
    (cx, bar, anchor)
}

/// A bar draws `menu_bar.bar`'s fill once, and none where its row draws it.
#[gpui::test]
fn an_unfilled_bar_draws_no_fill(cx: &mut TestAppContext) {
    let r = kde();
    let bar_fill = fill(&r.menu_bar.bar(WidgetState::NONE), "menu_bar.bar(NONE)");
    for (unfilled, painted) in [(false, 1), (true, 0)] {
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |window, cx| {
                let bar = window.use_keyed_state("bar", cx, |_, cx| {
                    let bar = MenuBar::of(Vec::new(), cx).menu("File", |b| b);
                    if unfilled { bar.unfilled() } else { bar }
                });
                div().child(bar).into_any_element()
            }),
        );
        redraw(cx);
        let fills = cx.update(|window, _| {
            scene_quads(window)
                .iter()
                .filter(|q| q.background.as_solid() == Some(bar_fill))
                .count()
        });
        assert_eq!(fills, painted, "unfilled {unfilled}");
    }
}

/// As `QMenuBar` under Plasma (measured 2026-12-16, Breeze 6.8.4, Qt
/// 6.12.1, `kde-measure/menubar-keys`): Alt alone does nothing; Right and
/// Left move between the open menus; Escape closes the menu, leaves no
/// title current, at rest, and hands the focus back at once.
#[gpui::test]
fn the_bar_takes_the_keys_as_qmenubar_does(cx: &mut TestAppContext) {
    let r = kde();
    let open_fill = fill(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item(OPEN)");
    let hover_fill = fill(&r.menu_bar.item(WidgetState::HOVER), "menu_bar.item(HOVER)");
    let (cx, bar, anchor) = bar_stage(cx);
    let opened =
        |cx: &mut VisualTestContext| bar.read_with(cx, |b, _| b.open_menu().map(|(ix, _)| ix));
    cx.simulate_modifiers_change(Modifiers::alt());
    cx.simulate_modifiers_change(Modifiers::default());
    redraw(cx);
    assert_eq!(opened(cx), None, "Alt alone opened a menu");
    let held = anchor.clone();
    cx.update(|window, _| assert!(held.is_focused(window), "Alt alone took the focus"));

    let file = bounds(cx, "native-menu-title-0");
    cx.simulate_click(centre(file), Modifiers::default());
    redraw(cx);
    assert_eq!(opened(cx), Some(0), "a click did not open File");
    activate_key(cx, "right");
    redraw(cx);
    assert_eq!(opened(cx), Some(1), "Right did not move to View");
    activate_key(cx, "left");
    redraw(cx);
    assert_eq!(opened(cx), Some(0), "Left did not move back to File");

    cx.simulate_mouse_move(gpui::point(px(5.), px(300.)), None, Modifiers::default());
    activate_key(cx, "escape");
    redraw(cx);
    assert_eq!(opened(cx), None, "Escape left the menu open");
    cx.update(|window, _| assert!(anchor.is_focused(window), "the focus was not handed back"));
    let file = bounds(cx, "native-menu-title-0");
    assert!(
        !filled(cx, file, open_fill) && !filled(cx, file, hover_fill),
        "the title is not at rest after Escape"
    );
}
