//! G9's menu tests (0.8.3 spec, the gpui part, G9, Tests): a [`Menu`]'s
//! rows, panel, separator, section, checks and submenu under kde-breeze,
//! its keys and its focus, and a [`MenuBar`]'s open title, read from the
//! laid-out and painted frame on both engines.

use gpui::{Bounds, FocusHandle, Focusable as _, Hsla, MouseButton, Pixels};
use native_theme::{Direction, ResolvedTheme, WidgetState};

use super::*;

mod own_marks;

gpui::actions!(native_menu_test, [Ping, Pong]);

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
                        // A row, as the popup a menu opens in lays it
                        // (`CoveredBy::new`): the menu as wide as its panel.
                        .flex()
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
        part_quads(window)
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

/// kde-breeze light without its `menu.interaction` (`QMenu`): a menu
/// higher than its room scrolls by gpui-component's scroll bar, not by
/// scrollers (kde-more.md K1005: a `QMenu` has no scroll bar).
fn kde_without_qmenu() -> ResolvedTheme {
    let mut r = kde();
    r.menu.interaction = None;
    r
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

/// K181, `menu.label_centring`: under kde-breeze a row's label and its
/// shortcut stand `padding.top + floor((H − 2 × padding.top − L) / 2)` below
/// the row's top, `H` the row's height and `L` the label's line, at the
/// preset's font and at fonts whose line passes the least height; with the
/// centring unstated gpui centres them between the two paddings.
#[gpui::test]
fn a_menu_items_label_stands_as_the_themes_centring_puts_it(cx: &mut TestAppContext) {
    use native_theme::{MenuRule, TextPatch, ThemePatch};
    let mut themes = vec![("kde-breeze", kde())];
    // Lines whose spare room in the least height is odd (17, 19), even (18)
    // and none (23, past the least height).
    for line in [17.0_f32, 18.0, 19.0, 23.0] {
        let mut r = kde();
        r.apply_patch(
            &ThemePatch::new().menu(MenuRule::new().item_label(TextPatch::new().line_height(line))),
        );
        themes.push(("kde-breeze, another line", r));
    }
    let mut unstated = kde();
    unstated.menu.label_centring = None;
    themes.push(("no centring", unstated));
    cx.update(|cx| {
        let binding = gpui::KeyBinding::load("ctrl-o", Box::new(Ping), None, false, None, cx);
        let Ok(binding) = binding else {
            panic!("ctrl-o does not parse");
        };
        cx.bind_keys([binding]);
    });
    for (name, r) in themes {
        let rest = r.menu.item(WidgetState::NONE);
        let (top, bottom) = (rest.padding.top, rest.padding.bottom);
        let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
        open(cx, &stage, rows(stage.pinged.clone()));
        let row = row(cx, 0, OPEN);
        let label = part(cx, "label", 0, OPEN);
        let shortcut = part(cx, "shortcut", 0, OPEN);
        let (high, line) = (f32::from(row.size.height), f32::from(label.size.height));
        let at = f32::from(label.origin.y - row.origin.y);
        if r.menu.label_centring.is_some() {
            let want = top + ((high - 2.0 * top - line) / 2.0).floor();
            assert_eq!(
                at, want,
                "{name}: the label in a row {high} high, line {line}"
            );
        } else {
            let centre = top + (high - top - bottom - line) / 2.0;
            assert!(
                (at - centre).abs() <= 0.5,
                "{name}: the label at {at}, centred {centre}"
            );
        }
        assert_eq!(
            shortcut.origin.y, label.origin.y,
            "{name}: the shortcut on the label's line"
        );
    }
}

/// The review of round 28, S5: the row `H` of K181's centring is the row
/// as it is laid, whatever sets its height: beside a 24 px icon, taller
/// than the least height leaves room for, the label stands
/// `padding.top + floor((H − 2 × padding.top − L) / 2)` below the taller
/// row's top.
#[gpui::test]
fn beside_a_tall_icon_the_label_is_centred_in_the_laid_row(cx: &mut TestAppContext) {
    use native_theme::{IconPatch, MenuRule, ThemePatch};
    let mut r = kde();
    r.apply_patch(&ThemePatch::new().menu(MenuRule::new().icon(IconPatch::new().size(24.0))));
    assert!(r.menu.label_centring.is_some(), "precondition");
    let rest = r.menu.item(WidgetState::NONE);
    let (top, bottom) = (rest.padding.top, rest.padding.bottom);
    let least = rest.min_size[1].unwrap_or_default();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, |b| {
        b.item(MenuItem::new("Open").icon(gpui_component::IconName::Check))
            .item(MenuItem::new("Close"))
    });
    let row = row(cx, 0, 0);
    let label = part(cx, "label", 0, 0);
    let (high, line) = (f32::from(row.size.height), f32::from(label.size.height));
    assert_eq!(high, 24.0 + top + bottom, "the icon sets the row's height");
    assert!(
        high > least,
        "the row is taller than its least height {least}"
    );
    let at = f32::from(label.origin.y - row.origin.y);
    let want = top + ((high - 2.0 * top - line) / 2.0).floor();
    assert_eq!(at, want, "the label in a row {high} high, line {line}");
}

/// A row is as high as `menu.item(NONE).max_size[1]` states it, an exact
/// height, in a menu and its submenu, checked or not (material-3's 48 states
/// no least height beside it); at a text scale above 1 at least that high.
#[gpui::test]
fn a_row_is_as_high_as_the_theme_states_it(cx: &mut TestAppContext) {
    let mut exact = Vec::new();
    for &preset in Preset::ALL {
        for text_scale in [1.0, 2.0] {
            let ctx = ThemeContext::light().with_text_scale(text_scale);
            let r = preset_resolved(preset, &ctx);
            let Some(height) = r.menu.item(WidgetState::NONE).max_size[1] else {
                continue;
            };
            let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
            open(cx, &stage, rows(stage.pinged.clone()));
            let more = centre(row(cx, 0, MORE));
            move_and_wait(cx, more, 1000);
            assert!(panel(cx, 1).is_some(), "{preset:?}: no submenu is open");
            for (depth, ix) in [(0, OPEN), (0, WRAP), (0, GONE), (0, MORE), (1, 0)] {
                let high = f32::from(row(cx, depth, ix).size.height);
                let as_stated = if text_scale > 1.0 {
                    high >= height
                } else {
                    high == height
                };
                assert!(
                    as_stated,
                    "{preset:?} at {text_scale}: row {depth}-{ix} is {high} high, not {height}"
                );
            }
            exact.push((preset, height));
        }
    }
    for want in [(Preset::Material3, 48.0), (Preset::MacosTahoe, 24.0)] {
        assert!(exact.contains(&want), "{want:?} not among {exact:?}");
    }
}

/// The label of a row of exact height too long for its menu stays on one
/// line: cut with an ellipsis in a menu laid in place in a narrow box, by
/// the window's edge in a popup of a narrow window.
#[gpui::test]
fn a_long_label_stays_on_one_line_of_a_row_of_exact_height(cx: &mut TestAppContext) {
    const LONG: &str = "Open the document in another window of this app";
    for &preset in Preset::ALL {
        let r = preset_resolved(preset, &ThemeContext::light());
        let Some(height) = r.menu.item(WidgetState::NONE).max_size[1] else {
            continue;
        };
        for (inline, wide) in [(false, 800.), (false, 120.), (true, 800.), (true, 120.)] {
            let what = format!("{preset:?}, in place {inline}, {wide} wide");
            #[cfg(feature = "gpui-fast")]
            let mut app = TestAppContext::build_with_text_system(
                cx.dispatcher.clone(),
                None,
                std::sync::Arc::new(scene_read::PaintedGlyphs),
            );
            #[cfg(not(feature = "gpui-fast"))]
            let mut app = cx.clone();
            let held: Slot = Rc::default();
            let page: Build = Box::new(move |_, cx| {
                let rows = |b: MenuBuilder| b.item(MenuItem::new(LONG)).item(MenuItem::new("Last"));
                let page = div().id("page").w(px(wide)).h(px(400.));
                if inline {
                    let mut held = held.borrow_mut();
                    let menu = held.get_or_insert_with(|| Menu::inline(cx, rows));
                    return page.child(menu.clone()).into_any_element();
                }
                page.native_context_menu(rows).into_any_element()
            });
            let cx = window_with_preset_resolved(&mut app, &r, page);
            cx.simulate_resize(gpui::size(px(wide), px(400.)));
            redraw(cx);
            if !inline {
                let at = gpui::point(px(10.), px(10.));
                cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
                cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
                faded_in(cx);
            }
            let (label, first) = (part(cx, "label", 0, 0), row(cx, 0, 0));
            let next = part(cx, "label", 0, 1);
            assert_eq!(f32::from(first.size.height), height, "{what}");
            assert_eq!(label.size.height, next.size.height, "{what}: one line");
            assert!(first.contains(&label.origin), "{what}: {label:?}");
            // A popup is as wide as its label in any window, whose edge cuts
            // it; a menu in place as its box.
            let cut = label.size.width < px(200.);
            assert_eq!(cut, inline && wide < 200., "{what}: {label:?}");
            #[cfg(feature = "gpui-fast")]
            {
                let letters = cx.update(|window, _| {
                    let first = first.scale(window.scale_factor());
                    let glyphs = scene_read::scene_glyphs(window).into_iter();
                    glyphs
                        .filter(|(at, _)| first.contains(&at.center()))
                        .count()
                });
                let all = LONG.chars().count();
                assert_eq!(letters < all, wide < 200., "{what}: {letters} of {all}");
                assert!(letters > 0, "{what}: no letter");
            }
        }
    }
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

/// A menu comes as `menu.panel` states it: the popover's spring is not
/// macOS' menu's, which states none and is there at once.
#[test]
fn a_menu_does_not_come_as_a_popover() {
    let r = preset_resolved(Preset::MacosTahoe, &ThemeContext::light());
    assert!(r.popover.panel.transition.is_some(), "precondition");
    assert_eq!(r.menu.panel(WidgetState::NONE).transition, None);
    assert_eq!(crate::widgets::menu::panel_of(&r).transition, None);
    let r = kde();
    let own = r.menu.panel(WidgetState::NONE).transition;
    assert!(own.is_some(), "precondition: kde-breeze's menu fades");
    assert_eq!(crate::widgets::menu::panel_of(&r).transition, own);
}

/// K873, K897, K899: a menu none of whose items has a shortcut ends each row's label
/// `menu.trailing_padding_without_shortcuts` (kde-breeze's 14) before the
/// row's trailing edge; with a shortcut, or where the datum is unstated,
/// the item's own trailing padding stands (27). A label wide enough to set
/// the menu's width.
#[gpui::test]
fn a_menu_without_shortcuts_takes_its_own_trailing_padding(cx: &mut TestAppContext) {
    const WIDE: &str = "A label wide enough to set the menu's own width";
    let r = kde();
    let item = r.menu.item(WidgetState::NONE).padding.right;
    assert_eq!(
        (r.menu.trailing_padding_without_shortcuts, item),
        (Some(14.0), 27.0),
        "precondition: kde-breeze's"
    );
    assert!(
        crate::stroke_sides(&r.menu.item(WidgetState::NONE), "menu.item")
            .ok()
            .flatten()
            .is_some_and(|sides| sides.iter().all(Option::is_none)),
        "precondition: no line round the item (K1290)"
    );
    cx.update(|cx| {
        let binding = gpui::KeyBinding::load("ctrl-o", Box::new(Ping), None, false, None, cx);
        let Ok(binding) = binding else {
            panic!("ctrl-o does not parse");
        };
        cx.bind_keys([binding]);
    });
    let mut unstated = kde();
    unstated.menu.trailing_padding_without_shortcuts = None;
    for (name, r, shortcut, want) in [
        ("no shortcut", kde(), false, 14.0),
        ("a shortcut", kde(), true, item),
        ("unstated", unstated, false, item),
    ] {
        let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
        open(cx, &stage, move |b| {
            let wide = MenuItem::new(WIDE);
            let other = MenuItem::new("Open");
            if shortcut {
                b.item(wide).item(other.action(Box::new(Ping)))
            } else {
                b.item(wide).item(other)
            }
        });
        let (row, label) = (row(cx, 0, 0), part(cx, "label", 0, 0));
        assert!(
            near(row.right() - label.right(), want),
            "{name}: the label {label:?} in the row {row:?}"
        );
    }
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

/// Right to left each row's label is as wide as its text and begins at the
/// row's right, where the longest does, and the shortcuts stand at the left,
/// 0.75rem or more from the label.
#[gpui::test]
fn right_to_left_a_label_stands_at_the_right_of_its_shortcut(cx: &mut TestAppContext) {
    let r = preset_resolved(
        Preset::KdeBreeze,
        &ThemeContext::light().with_direction(Direction::Rtl),
    );
    cx.update(|cx| {
        gpui_base::LayoutDirection::Rtl.set_global(cx);
        let binding = gpui::KeyBinding::load("ctrl-o", Box::new(Ping), None, false, None, cx);
        cx.bind_keys(binding.ok());
    });
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, |b| {
        b.item(MenuItem::new("Go").action(Box::new(Ping)))
            .item(MenuItem::new("A longer row").action(Box::new(Ping)))
            .item(MenuItem::new("No"))
    });
    let [short, long, bare] = [0, 1, 2].map(|ix| part(cx, "label", 0, ix));
    assert!(
        near(short.right(), f32::from(long.right())) && near(bare.right(), f32::from(long.right())),
        "the labels at {short:?}, {long:?} and {bare:?}"
    );
    assert!(
        short.size.width < long.size.width && bare.size.width < long.size.width,
        "the labels at {short:?}, {long:?} and {bare:?}"
    );
    let [first, second] = [0, 1].map(|ix| part(cx, "shortcut", 0, ix));
    assert!(
        near(first.left(), f32::from(second.left())) && second.right() + px(11.5) < long.left(),
        "the shortcuts at {first:?} and {second:?}, the longer label at {long:?}"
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

/// K84, K85 and probe Q3: a submenu stands at the session's place, under
/// KWin Wayland, kde-breeze's own, overlapping its menu by 4, its top level
/// with its row's (K481, K482), on X11 by 5 and 4 above its row (K483);
/// where it does not fit on the right it opens on the left, overlapping
/// the same.
#[gpui::test]
fn a_submenu_overlaps_by_4_and_flips(cx: &mut TestAppContext) {
    let r = kde();
    assert_eq!(
        r.menu.submenu_offset,
        Some([-4., 0.]),
        "kde-breeze states KWin Wayland's place"
    );
    for offset in [[-4., 0.], [-5., -4.]] {
        let mut r = r.clone();
        r.menu.submenu_offset = Some(offset);
        a_submenu_stands_at(&mut cx.clone(), &r);
    }
}

/// A submenu of `r` at `r.menu.submenu_offset` beside its menu and from
/// its row's top, and flipped where it does not fit on the right.
fn a_submenu_stands_at(cx: &mut TestAppContext, r: &native_theme::ResolvedTheme) {
    let Some([across, down]) = r.menu.submenu_offset else {
        panic!("the theme states the submenu's offset");
    };
    let left = Rc::new(Cell::new(40.));
    let (cx, stage) = stage(cx, r, left.clone());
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

    // The menu 10 from the window's right edge: no room for the submenu.
    let width = cx.update(|window, _| f32::from(window.viewport_size().width));
    left.set(width - f32::from(parent.size.width) - 10.);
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

/// K246: right to left Left opens the submenu, to the left of its menu,
/// overlapping it as left to right, and Right closes it.
#[gpui::test]
fn right_to_left_the_submenu_opens_to_the_left_by_left(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let r = kde();
    let Some([across, down]) = r.menu.submenu_offset else {
        panic!("kde-breeze states the submenu's offset");
    };
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(400.)));
    let menu = open(cx, &stage, rows(stage.pinged.clone()));
    activate_key(cx, "end");
    activate_key(cx, "right");
    redraw(cx);
    assert!(
        menu.read_with(cx, |m, _| m.submenu().is_none()),
        "Right opened the submenu right to left"
    );
    activate_key(cx, "left");
    redraw(cx);
    redraw(cx);
    let (Some(parent), Some(child)) = (panel(cx, 0), panel(cx, 1)) else {
        panic!("Left did not open the submenu");
    };
    let more = row(cx, 0, MORE);
    assert!(
        near(parent.left() - child.right(), across),
        "{child:?} left of {parent:?}"
    );
    assert!(
        near(child.top() - more.top(), down),
        "{child:?} level with {more:?}"
    );
    activate_key(cx, "right");
    redraw(cx);
    assert!(
        menu.read_with(cx, |m, _| m.submenu().is_none()),
        "Right did not close the submenu"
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

/// 3387: a menu higher than the window is cut to the window and scrolls, by
/// its scrollers (kde, K1005: a wheel that turns by pixels as gpui's view
/// does) or with bars lying over the rows (adwaita).
#[gpui::test]
fn a_menu_higher_than_the_window_scrolls(cx: &mut TestAppContext) {
    let adwaita = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    for (name, r) in [("kde", kde()), ("adwaita", adwaita)] {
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
            "{name}: the panel {b:?} is higher than the window {height:?}"
        );
        let first = row(cx, 0, 0);
        cx.simulate_event(gpui::ScrollEvent {
            position: centre(first),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-100.))),
            ..Default::default()
        });
        redraw(cx);
        let by = first.top() - row(cx, 0, 0).top();
        assert!(by > px(50.), "{name}: the wheel scrolled {by:?}");
    }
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

/// G9 review, must 2: Breeze's sloppy submenus (kde-more.md K225, the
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

/// An open submenu stays `timings.menu_hover_close_ms` after the pointer
/// left its row for another; where the theme states none (K225 kde-breeze's
/// alone) it closes at once, as gpui-component's `PopupMenu` closes it, and
/// the pointer leaving the menus leaves it open, as there.
#[gpui::test]
fn a_submenu_stays_for_the_themes_hover_close_time(cx: &mut TestAppContext) {
    {
        let mut r = kde();
        r.timings.menu_hover_close_ms = None;
        let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
        let menu = open(cx, &stage, |b| {
            b.submenu("More", |b| b.item(MenuItem::new("Inner")))
                .item(MenuItem::new("After"))
        });
        let is_open = |cx: &mut VisualTestContext| menu.read_with(cx, |m, _| m.submenu().is_some());
        let (more, other) = (row(cx, 0, 0), row(cx, 0, 1));
        move_and_wait(cx, centre(more), 200);
        assert!(is_open(cx), "unstated: the submenu did not open");
        let panel = panel(cx, 0).expect("the menu's panel");
        let away = gpui::point(panel.left() - px(30.), panel.top());
        move_and_wait(cx, away, 2000);
        assert!(is_open(cx), "unstated: the pointer leaving closed it");
        move_and_wait(cx, centre(other), 0);
        assert!(!is_open(cx), "unstated: another row left it open");
    }
    for (stated, before, after) in [(Some(900), 700, 400), (Some(100), 50, 100)] {
        let mut r = kde();
        r.timings.menu_hover_close_ms = stated;
        let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
        let menu = open(cx, &stage, |b| {
            b.submenu("More", |b| b.item(MenuItem::new("Inner")))
                .item(MenuItem::new("After"))
        });
        let is_open = |cx: &mut VisualTestContext| menu.read_with(cx, |m, _| m.submenu().is_some());
        let (more, other) = (row(cx, 0, 0), row(cx, 0, 1));
        move_and_wait(cx, centre(more), 200);
        assert!(is_open(cx), "{stated:?}: the submenu did not open");
        move_and_wait(cx, centre(other), before);
        assert!(is_open(cx), "{stated:?}: closed within {before} ms");
        super::overlay::later(cx, after);
        assert!(!is_open(cx), "{stated:?}: still open {after} ms later");
    }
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
pub(super) fn faded_in(cx: &mut VisualTestContext) {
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

/// Probe Q27 (K701 to K703, K705, K706): a context menu opens below the
/// pointer, its top left corner there left to right and its top right
/// corner right to left; where it does not fit below it opens above, its
/// bottom at the pointer, in either direction; left to right at the
/// window's right edge it slides back in, its left edge before the
/// pointer. A right press outside it closes it and opens none at the new
/// place, and a left press outside it closes it and clicks nothing under
/// it.
#[gpui::test]
fn a_context_menu_opens_as_kdes_does_at_the_pointer(cx: &mut TestAppContext) {
    for rtl in [false, true] {
        let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
        let r = preset_resolved(
            Preset::KdeBreeze,
            &ThemeContext::light().with_direction(direction),
        );
        cx.update(|cx| {
            if rtl {
                gpui_base::LayoutDirection::Rtl
            } else {
                gpui_base::LayoutDirection::Ltr
            }
            .set_global(cx)
        });
        let clicks = Rc::new(Cell::new(0));
        let counted = clicks.clone();
        let whole: Build = Box::new(move |_, _| {
            use gpui::StatefulInteractiveElement as _;
            let clicks = counted.clone();
            div()
                .id("page")
                .debug_selector(|| "page".into())
                .w(px(200.))
                .h(px(400.))
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                .native_context_menu(|b| b.item(MenuItem::new("Cut")).item(MenuItem::new("Copy")))
                .into_any_element()
        });
        let cx = window_with_preset_resolved(cx, &r, whole);
        // The window as large as the harness's column, which the element
        // with the menu takes the presses in, the page over the whole of it.
        cx.simulate_resize(gpui::size(px(200.), px(400.)));
        redraw(cx);
        let view = cx.update(|window, _| window.viewport_size());
        let page = bounds(cx, "page");
        assert!(
            page.left() <= px(0.) && page.top() <= px(0.) && page.right() >= view.width,
            "{page:?} does not cover the window {view:?}"
        );
        let open_at = |cx: &mut VisualTestContext, at: gpui::Point<Pixels>| {
            cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::default());
            cx.simulate_mouse_up(at, gpui::MouseButton::Right, Modifiers::default());
            faded_in(cx);
            panel(cx, 0)
        };
        let what = if rtl {
            "right to left"
        } else {
            "left to right"
        };
        // Away from the edges.
        // Its start side away from the edge the menu grows to.
        let at = gpui::point(if rtl { view.width - px(10.) } else { px(10.) }, px(60.));
        let Some(drawn) = open_at(cx, at) else {
            panic!("{what}: the menu did not open");
        };
        let start = if rtl { drawn.right() } else { drawn.left() };
        assert!(
            near(start, f32::from(at.x)) && near(drawn.top(), f32::from(at.y)),
            "{what}: K701: the menu {drawn:?} not at the pointer {at:?}"
        );
        // K705: a right press outside closes it and opens none.
        let away = gpui::point(at.x, at.y + drawn.size.height + px(20.));
        assert!(
            page.contains(&away),
            "{what}: the second press off the page"
        );
        cx.simulate_mouse_down(away, gpui::MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(away, gpui::MouseButton::Right, Modifiers::default());
        faded_in(cx);
        super::overlay::later(cx, 700);
        assert!(
            panel(cx, 0).is_none(),
            "{what}: K705: the right press outside opened the menu again"
        );
        // K706: a left press outside closes it and clicks nothing.
        assert!(
            open_at(cx, at).is_some(),
            "{what}: the menu did not open again"
        );
        cx.simulate_click(away, Modifiers::default());
        super::overlay::later(cx, 700);
        assert!(panel(cx, 0).is_none(), "{what}: K706: the menu stayed open");
        assert_eq!(clicks.get(), 0, "{what}: K706: the press clicked the page");
        // K703: at the foot of the window it opens above the pointer.
        let low = gpui::point(at.x, view.height - px(5.));
        let Some(drawn) = open_at(cx, low) else {
            panic!("{what}: the menu did not open at the foot");
        };
        assert!(
            near(drawn.bottom(), f32::from(low.y)),
            "{what}: K703: the menu {drawn:?} not above the pointer {low:?}"
        );
        activate_key(cx, "escape");
        super::overlay::later(cx, 700);
        // K702: left to right at the right edge it slides back in.
        if !rtl {
            let edge = gpui::point(view.width - px(5.), px(60.));
            let Some(drawn) = open_at(cx, edge) else {
                panic!("the menu did not open at the right edge");
            };
            assert!(
                drawn.right() <= view.width && drawn.left() < edge.x,
                "K702: the menu {drawn:?} not slid in at {edge:?}"
            );
            activate_key(cx, "escape");
            super::overlay::later(cx, 700);
        }
    }
}

/// A window of `size` under kde-breeze in `direction`, its page taking the
/// presses for a context menu of two rows over the whole of it.
fn context_window(
    cx: &mut TestAppContext,
    rtl: bool,
    size: gpui::Size<Pixels>,
) -> &mut VisualTestContext {
    let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
    let r = preset_resolved(
        Preset::KdeBreeze,
        &ThemeContext::light().with_direction(direction),
    );
    cx.update(|cx| {
        if rtl {
            gpui_base::LayoutDirection::Rtl
        } else {
            gpui_base::LayoutDirection::Ltr
        }
        .set_global(cx)
    });
    let whole: Build = Box::new(move |_, _| {
        div()
            .id("page")
            .w(size.width)
            .h(size.height)
            .native_context_menu(|b| b.item(MenuItem::new("Cut")).item(MenuItem::new("Copy")))
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &r, whole);
    cx.simulate_resize(size);
    redraw(cx);
    cx
}

/// The context menu's panel opened by a right press at `at`, closed again.
fn context_opened(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) -> Option<Bounds<Pixels>> {
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Right, Modifiers::default());
    faded_in(cx);
    let drawn = panel(cx, 0);
    activate_key(cx, "escape");
    super::overlay::later(cx, 700);
    drawn
}

/// Review 25 S1 and round 26 item 4 (K702, K703): under kde-breeze a
/// context menu keeps no margin from the window's edges. Left to right at
/// the right edge it slides to end on the window's last column; one that
/// fits below the pointer exactly opens below, its bottom on the window's;
/// right to left at the left edge it flips to the pointer's right, its left
/// edge there, not slid to the window's first column.
#[gpui::test]
fn a_context_menu_meets_the_windows_edges_as_kdes_meets_the_screens(cx: &mut TestAppContext) {
    let size = gpui::size(px(200.), px(400.));
    let cx_ltr = context_window(cx, false, size);
    let Some(menu) = context_opened(cx_ltr, gpui::point(px(10.), px(10.))) else {
        panic!("the menu did not open");
    };
    let view = cx_ltr.update(|window, _| window.viewport_size());
    let edge = gpui::point(view.width - px(5.), px(60.));
    let Some(drawn) = context_opened(cx_ltr, edge) else {
        panic!("the menu did not open at the right edge");
    };
    assert!(
        near(drawn.right(), f32::from(view.width)) && near(drawn.top(), f32::from(edge.y)),
        "K702: the menu {drawn:?} not flush with the window's right edge {view:?}"
    );
    let fits = gpui::point(px(10.), view.height - menu.size.height);
    let Some(drawn) = context_opened(cx_ltr, fits) else {
        panic!("the menu did not open where it fits exactly");
    };
    assert!(
        near(drawn.top(), f32::from(fits.y)) && near(drawn.bottom(), f32::from(view.height)),
        "K703: the menu {drawn:?} that fits below {fits:?} not opened below"
    );
    let mut rtl_app = cx.new_app();
    let cx_rtl = context_window(&mut rtl_app, true, size);
    let left = gpui::point(px(5.), px(60.));
    let Some(drawn) = context_opened(cx_rtl, left) else {
        panic!("right to left: the menu did not open at the left edge");
    };
    assert!(
        near(drawn.left(), f32::from(left.x)) && near(drawn.top(), f32::from(left.y)),
        "K702: right to left the menu {drawn:?} not flipped to the pointer's right {left:?}"
    );
}

/// K701 at 1.25 on X11: device 401, 302 is the pointer's logical 320.8,
/// 241.6, which Qt rounds to 321, 242 before it lays the menu at 1.25
/// times that rounded, its first device pixel 401, 303; in the harness's
/// column, the same fractions, device 11, 102 opens it at 11, 103; and,
/// with the
/// window's device origin 127 (its logical 101.6, Qt's 102), a pointer 10.6
/// in is Qt's 112, so the menu stands 13 device pixels in, where rounding
/// the pointer's place in the window (11) puts it 14 in.
#[gpui::test]
fn at_1_25_a_context_menu_stands_at_the_pointer_rounded_on_the_screen(cx: &mut TestAppContext) {
    use crate::widgets::popup::{global_rounded_shift, pointer_offset, take_x11_in_test};
    let size = gpui::size(px(76.), px(153.));
    let laid = Bounds::new(gpui::point(px(11.), px(11.)), size);
    let at = gpui::point(px(10.6), px(10.6));
    let window = gpui::point(px(101.6), px(101.6));
    let Some(offset) = pointer_offset(laid, at, window, 1.25) else {
        panic!("no offset at 1.25");
    };
    let place = laid.origin + offset;
    let Some(shift) = global_rounded_shift(place, window, 1.25) else {
        panic!("no shift at 1.25");
    };
    let device = |v: Pixels| f32::from(v) * 1.25;
    assert_eq!(
        [device(place.x + shift.x), device(place.y + shift.y)],
        [13.0, 13.0],
        "Qt's 112 at 1.25 less the window's 127"
    );
    // Iced review 42 S2's case: the window's device origin 102 (81.6, Qt's
    // 82), the pointer at device 503 on the screen, 320.8 in: Qt's g is
    // r(402.4) = 402, the menu at device 503, 401 in the window, where
    // rounding 320.8 in the window gives 402.
    let window_s2 = gpui::point(px(81.6), px(81.6));
    let at_s2 = gpui::point(px(320.8), px(320.8));
    let laid_s2 = Bounds::new(gpui::point(px(321.), px(321.)), size);
    let Some(offset) = pointer_offset(laid_s2, at_s2, window_s2, 1.25) else {
        panic!("no offset at 1.25");
    };
    let place = laid_s2.origin + offset;
    let Some(shift) = global_rounded_shift(place, window_s2, 1.25) else {
        panic!("no shift at 1.25");
    };
    assert_eq!(
        device(place.x + shift.x).round(),
        401.0,
        "Qt's 402 at 1.25 less the window's 102"
    );
    let rtl = Bounds::new(gpui::point(px(-65.), px(11.)), size);
    let Some(offset) = pointer_offset(rtl, at, window, 1.25) else {
        panic!("no offset at 1.25");
    };
    assert_eq!(
        rtl.left() + offset.x,
        px(10. - 76.),
        "K701: right to left the menu ends at Qt's pointer"
    );
    let cx = context_window(cx, false, gpui::size(px(200.), px(400.)));
    cx.simulate_scale_factor_change(1.25);
    redraw(cx);
    let origin = cx.update(|window, _| window.bounds().origin);
    assert_eq!(
        origin,
        gpui::point(px(0.), px(0.)),
        "the window at the screen's origin"
    );
    take_x11_in_test(true);
    let drawn = context_opened(cx, gpui::point(px(8.8), px(81.6)));
    take_x11_in_test(false);
    let Some(drawn) = drawn else {
        panic!("the menu did not open");
    };
    assert_eq!(
        [device(drawn.left()), device(drawn.top())].map(f32::round),
        [11.0, 103.0],
        "K701: the panel's first device pixel"
    );
}

/// Review 26, minor 4: K701 read a menu opened at the pointer; one opened by
/// Shift+F10 (`ShowContextMenu`) stands at the focused element's corner,
/// which is not rounded as the pointer's place. At 1.25 on X11 the corner
/// at logical 9.6, device 12, keeps device 12, where a right press at the
/// same place opens the menu at Qt's rounded 10, device 13.
#[gpui::test]
fn a_context_menu_opened_by_its_key_keeps_the_elements_corner(cx: &mut TestAppContext) {
    use crate::widgets::popup::take_x11_in_test;
    let r = kde();
    cx.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
    let handle = cx.update(|cx| cx.focus_handle());
    let focus = handle.clone();
    let whole: Build = Box::new(move |_, _| {
        div()
            .size_full()
            .relative()
            .child(
                div().absolute().top(px(9.6)).left(px(9.6)).child(
                    div()
                        .id("keyed")
                        .track_focus(&focus)
                        .h(px(24.))
                        .w(px(100.))
                        .debug_selector(|| "keyed".into())
                        .native_context_menu(|b| b.item(MenuItem::new("Cut"))),
                ),
            )
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &r, whole);
    cx.simulate_resize(gpui::size(px(300.), px(300.)));
    cx.simulate_scale_factor_change(1.25);
    redraw(cx);
    let device = |v: Pixels| (f32::from(v) * 1.25).round();
    let keyed = bounds(cx, "keyed");
    assert_eq!(
        [device(keyed.left()), device(keyed.top())],
        [12.0, 12.0],
        "precondition: the corner on device 12"
    );
    take_x11_in_test(true);
    let pressed = context_opened(cx, keyed.origin);
    cx.update(|window, cx| handle.focus(window, cx));
    redraw(cx);
    cx.dispatch_action(gpui_component::menu::ShowContextMenu);
    faded_in(cx);
    let opened = panel(cx, 0);
    take_x11_in_test(false);
    let (Some(pressed), Some(opened)) = (pressed, opened) else {
        panic!("the menu did not open");
    };
    assert_eq!(
        [device(pressed.left()), device(pressed.top())],
        [13.0, 13.0],
        "K701: the pointer's place rounded"
    );
    assert_eq!(
        [device(opened.left()), device(opened.top())],
        [12.0, 12.0],
        "Shift+F10: the element's corner"
    );
}

/// Review 25 M1: under a theme that states neither KDE's placement
/// (`layout.popup_placement`) nor its dismissal
/// (`layout.context_menu_dismissal`), material-3's, a context menu opened near
/// the window's foot keeps its top left corner at the pointer and slides up
/// into the window, kept `CONTEXT_MENU_MARGIN` from its edge as
/// gpui-component's `ContextMenu` keeps it, not flipped above
/// the pointer; a left press outside it closes it and clicks what lies
/// under it.
#[gpui::test]
fn a_context_menu_where_the_theme_states_no_placement_slides_and_passes_the_press_on(
    cx: &mut TestAppContext,
) {
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    assert_eq!(r.layout.popup_placement, None, "precondition");
    assert_eq!(r.layout.context_menu_dismissal, None, "precondition");
    cx.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
    let clicks = Rc::new(Cell::new(0));
    let counted = clicks.clone();
    let whole: Build = Box::new(move |_, _| {
        use gpui::StatefulInteractiveElement as _;
        let clicks = counted.clone();
        div()
            .id("page")
            .debug_selector(|| "page".into())
            .w(px(200.))
            .h(px(400.))
            .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
            .native_context_menu(|b| b.item(MenuItem::new("Cut")).item(MenuItem::new("Copy")))
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &r, whole);
    cx.simulate_resize(gpui::size(px(200.), px(400.)));
    redraw(cx);
    let view = cx.update(|window, _| window.viewport_size());
    let low = gpui::point(px(10.), view.height - px(30.));
    cx.simulate_mouse_down(low, gpui::MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(low, gpui::MouseButton::Right, Modifiers::default());
    faded_in(cx);
    let Some(drawn) = panel(cx, 0) else {
        panic!("the menu did not open at the foot");
    };
    assert!(
        drawn.size.height > px(40.),
        "the menu {drawn:?} too low to tell a slide from a flip"
    );
    assert!(
        near(drawn.left(), f32::from(low.x))
            && near(
                drawn.bottom(),
                f32::from(view.height) - crate::widgets::menu::CONTEXT_MENU_MARGIN
            ),
        "the menu {drawn:?} not slid up from the pointer {low:?} in {view:?}"
    );
    let away = gpui::point(px(150.), px(40.));
    assert!(
        !drawn.contains(&away),
        "the press outside lands on the menu"
    );
    cx.simulate_click(away, Modifiers::default());
    super::overlay::later(cx, 700);
    assert!(panel(cx, 0).is_none(), "the menu stayed open");
    assert_eq!(clicks.get(), 1, "the press outside did not reach the page");
}

/// G9 review, should 7: right to left the menu's top right corner lies at
/// the pointer, as KDE's Qt opens a context menu by its width left of the
/// pointer (kde-more.md K701).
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

/// G9 review, should 9 (not measured): the row the button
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

/// The keys as `QMenu` takes them under Breeze: Tab and Shift+Tab move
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

/// `menu.width_columns`' shortcut advance: the nearest whole pixel, an exact
/// half rounded up (kde-more.md K1053).
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[test]
fn a_shortcuts_whole_advance_is_the_nearest_pixel_a_tie_rounded_up() {
    use crate::widgets::menu::whole_advance;
    assert_eq!(whole_advance(33 * 64 + 31), 33, "33.48");
    assert_eq!(whole_advance(33 * 64 + 33), 34);
    assert_eq!(whole_advance(33 * 64), 33);
    assert_eq!(whole_advance(33 * 64 + 32), 34, "a tie");
    assert_eq!(whole_advance(0), 0);
}

/// kde-more.md K897 to K903, K938: under kde-breeze a menu is as wide as
/// Qt's rule makes it, 8 (the panel's line 1 and padding 3 a side) plus the
/// widest item, its label's natural width plus 30, 16 more with a
/// shortcut, 22 where any item is checkable, plus the widest shortcut's
/// whole-pixel advance, the shortcut as the menu shows it. Skipped where
/// the system has no face to measure a label or a shortcut in.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn a_menu_is_as_wide_as_width_columns_rule_makes_it(cx: &mut TestAppContext) {
    use crate::widgets::bounding::{advance, natural_width};
    use crate::widgets::menu::whole_advance;
    let r = kde();
    cx.update(|cx| {
        let binding = gpui::KeyBinding::load("ctrl-o", Box::new(Ping), None, false, None, cx);
        let Ok(binding) = binding else {
            panic!("ctrl-o does not parse");
        };
        cx.bind_keys([binding]);
    });
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, |b| {
        b.item(MenuItem::new("Open").action(Box::new(Ping)))
            .item(MenuItem::new("Wrap lines").checked(true))
    });
    let look = MenuLook::of(&r).unwrap_or_else(|e| panic!("the look maps: {e:?}"));
    let font = look.label_font();
    let text = r.menu.item_label(WidgetState::NONE);
    let family = std::sync::Arc::<str>::from(font.family.as_ref());
    let face = (&family, text.weight, text.style);
    let size = f32::from(font.size);
    let scale = cx.update(|window, _| window.scale_factor());
    let key = gpui_component::kbd::Kbd::format(&gpui::Keystroke {
        modifiers: Modifiers::control(),
        key: "o".into(),
        key_char: None,
    });
    let (Some(open), Some(wrap), Some(k)) = (
        natural_width(face, size, "Open", scale),
        natural_width(face, size, "Wrap lines", scale),
        advance(face, size, &key).map(whole_advance),
    ) else {
        println!("width_columns check skipped: no face measures the labels");
        return;
    };
    #[allow(clippy::cast_precision_loss)]
    let k = k as f32;
    let want = 8.0 + (open + 30.0 + 16.0 + 22.0).max(wrap + 30.0 + 22.0) + k;
    let Some(panel) = panel(cx, 0) else {
        panic!("the menu is drawn");
    };
    assert!(
        near(panel.size.width, want),
        "{:?} against {want}",
        panel.size.width
    );
}

/// Under every preset that states no `menu.width_columns` a menu with a very
/// long label is no wider than gpui-component's widest, the label cut
/// inside it: a row, a checkable one, one with a submenu, a heading, and a
/// menu in place. kde-breeze's rule makes its menu as wide as the label.
#[gpui::test]
fn a_very_long_label_makes_no_menu_wider_than_the_toolkits(cx: &mut TestAppContext) {
    let long: SharedString = "A label far longer than any menu is wide ".repeat(8).into();
    type Rows = fn(MenuBuilder, SharedString) -> MenuBuilder;
    let kinds: [(&str, Rows); 4] = [
        ("row", |b, long| b.item(MenuItem::new(long))),
        ("check", |b, long| b.item(MenuItem::new(long).checked(true))),
        ("submenu", |b, long| {
            b.submenu(long, |b| b.item(MenuItem::new("Last")))
        }),
        ("heading", |b, long| {
            b.section(long).item(MenuItem::new("Last"))
        }),
    ];
    for &preset in Preset::ALL {
        let r = preset_resolved(preset, &ThemeContext::light());
        let ruled = r.menu.width_columns.is_some();
        for (kind, rows) in kinds {
            for inline in [false, true] {
                // A menu in place under a rule is as wide as its room.
                if ruled && (inline || kind == "heading") {
                    continue;
                }
                let what = format!("{preset:?}, {kind}, in place {inline}");
                let mut app = cx.clone();
                let held: Slot = Rc::default();
                let long = long.clone();
                let page: Build = Box::new(move |_, cx| {
                    let long = long.clone();
                    let rows = move |b: MenuBuilder| rows(b, long.clone());
                    let page = div().id("page").w(px(4000.)).h(px(400.));
                    if inline {
                        let mut held = held.borrow_mut();
                        let menu = held.get_or_insert_with(|| Menu::inline(cx, rows));
                        return page
                            .flex()
                            .items_start()
                            .child(menu.clone())
                            .into_any_element();
                    }
                    page.native_context_menu(rows).into_any_element()
                });
                let cx = window_with_preset_resolved(&mut app, &r, page);
                cx.simulate_resize(gpui::size(px(5000.), px(400.)));
                redraw(cx);
                if !inline {
                    let at = gpui::point(px(10.), px(10.));
                    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
                    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
                    faded_in(cx);
                }
                let Some(panel) = panel(cx, 0) else {
                    panic!("{what}: no menu is drawn");
                };
                let widest = cx.update(|window, _| window.rem_size()) * 31.25;
                assert_eq!(
                    panel.size.width > widest,
                    ruled,
                    "{what}: {:?} wide, the toolkit's widest {widest:?}",
                    panel.size.width
                );
                if kind != "heading" {
                    let label = part(cx, "label", 0, 0);
                    assert!(
                        label.right() <= panel.right() && label.left() >= panel.left(),
                        "{what}: the label {label:?} in {panel:?}"
                    );
                }
            }
        }
    }
}

/// Without a theme a heading too long for gpui-component's widest menu is
/// cut on its one line, as high as a short one's.
#[gpui::test]
fn a_long_heading_without_a_theme_stays_on_one_line(base: &mut TestAppContext) {
    let height = |label: &'static str| {
        let mut app = base.clone();
        let held: Slot = Rc::default();
        let page: Build = Box::new(move |_, cx| {
            let menu = held
                .borrow_mut()
                .get_or_insert_with(|| Menu::inline(cx, move |b| b.section(label)))
                .clone();
            div()
                .w(px(4000.))
                .flex()
                .items_start()
                .child(menu)
                .into_any_element()
        });
        let cx = window_with(&mut app, None, page);
        cx.simulate_resize(gpui::size(px(5000.), px(400.)));
        redraw(cx);
        let (heading, panel) = (bounds(cx, "native-menu-section"), panel(cx, 0));
        assert!(
            panel.is_some_and(|panel| heading.right() <= panel.right()),
            "{heading:?} in {panel:?}"
        );
        heading.size.height
    };
    const LONG: &str = "A heading far longer than any menu of gpui-component's is wide, \
        so long that a second and a third line would have to take the rest of what it says \
        where nothing kept it on the first";
    assert_eq!(height(LONG), height("Recent"));
}

/// The gpui sweep's F4: where `menu.section_label` states no colour
/// (adwaita, its own taken out), a heading's text takes gpui-component's
/// heading colour, `muted_foreground`, not the window's text. GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn an_unstated_heading_colour_is_gpui_components(base: &mut TestAppContext) {
    use gpui_component::ActiveTheme as _;
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let stated = r.menu.section_label.stated;
    r.menu.section_label.stated = stated.difference(native_theme::TextStated::COLOR);
    assert_eq!(
        crate::text_color_of(&r.menu.section_label),
        None,
        "precondition"
    );
    assert!(
        MenuLook::of(&r).is_ok(),
        "precondition: adwaita's menu is drawn"
    );
    let (cx, stage) = stage(&mut app, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, |b| {
        b.section("Recent")
            .item(MenuItem::new("Open").action(Box::new(Ping)))
    });
    // A glyph's pixel lies on its baseline, which the no-op text system's
    // line (its descent stated below zero, -0.275 em) puts at the bottom of
    // the line's box, below a box as tall as the heading's: the heading's
    // glyphs are those across its text from its top to the next row's text.
    let text = bounds(cx, "native-menu-section-text");
    let next = bounds(cx, "native-menu-label-0-1");
    let (glyphs, want) = cx.update(|window, cx| {
        let scale = window.scale_factor();
        let (left, right) = (text.left().scale(scale), text.right().scale(scale));
        let (top, below) = (text.top().scale(scale), next.top().scale(scale));
        let glyphs: Vec<Hsla> = scene_read::scene_glyphs(window)
            .into_iter()
            .filter(|(g, _)| {
                let at = g.center();
                (left..right).contains(&at.x) && (top..below).contains(&at.y)
            })
            .map(|(_, c)| c)
            .collect();
        (glyphs, cx.theme().muted_foreground)
    });
    assert_eq!(
        glyphs.len(),
        "Recent".len(),
        "the heading's six glyphs are painted: {glyphs:?}"
    );
    assert!(
        glyphs.iter().all(|c| *c == want),
        "{glyphs:?} against {want:?}"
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

/// Where the theme states no colour of `menu.shortcut`, a row's shortcut is
/// lettered as its label, at rest, under the pointer and disabled, its
/// dimming with it: material-3, whose labels have a colour of their own in
/// a state, and ios-13, which dims by `colors.disabled_opacity` once its
/// labels are patched to one colour in every state. GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn an_unstated_shortcut_is_lettered_as_its_label(base: &mut TestAppContext) {
    use native_theme::{MenuRule, TextPatch, ThemePatch};
    for (preset, ctx) in [Preset::Material3, Preset::Ios13]
        .into_iter()
        .flat_map(|p| [(p, ThemeContext::light()), (p, ThemeContext::dark())])
    {
        let mut r = preset_resolved(preset, &ctx);
        if preset == Preset::Ios13 {
            // A rule of no required state clears those of the states.
            let rest = r.menu.item_label(WidgetState::NONE).color;
            let label = MenuRule::new().item_label(TextPatch::new().color(rest));
            r.apply_patch(&ThemePatch::new().menu(label));
        }
        // The test font draws a glyph 0.65 em below the middle of its line.
        r.typography.line_height_multiplier = 1.5;
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        );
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
        let check = |cx: &mut VisualTestContext, ix: usize, state: WidgetState, dim: f32| {
            let what = format!("{preset:?} {:?}, row {ix} at {state:?}", ctx.scheme);
            assert_eq!(
                crate::text_color_of(&r.menu.shortcut(state)),
                None,
                "precondition: {what}"
            );
            let Some(label) = crate::text_color_of(&r.menu.item_label(state)) else {
                panic!("precondition: {what}: the theme states no label colour");
            };
            let at = part(cx, "shortcut", 0, ix);
            let got: Vec<Hsla> = cx.update(|window, _| {
                let place = at.scale(window.scale_factor());
                let place = Bounds::new(
                    place.origin,
                    gpui::size(place.size.width, place.size.height * 1.25),
                );
                scene_read::scene_glyphs(window)
                    .into_iter()
                    .filter(|(glyph, _)| place.contains(&glyph.center()))
                    .map(|(_, colour)| colour)
                    .collect()
            });
            let want = label.opacity(dim);
            assert!(
                !got.is_empty() && got.iter().all(|&c| c == want),
                "{what}: want {want:?}: {got:?}"
            );
        };
        let dim = r.colors.disabled_opacity;
        assert_eq!(dim < 1.0, preset == Preset::Ios13, "precondition");
        check(cx, 0, WidgetState::NONE, 1.0);
        check(cx, 1, WidgetState::DISABLED, dim);
        let first = row(cx, 0, 0);
        cx.simulate_mouse_move(centre(first), None, Modifiers::default());
        redraw(cx);
        check(cx, 0, WidgetState::HOVER, 1.0);
    }
}

/// kde-more.md K224 (measured): a disabled row's icon of one colour is its
/// grey at half its alpha, #8c8e8f on the dark menu's #1c1f22.
#[gpui::test]
fn a_disabled_rows_icon_is_grey_at_half_its_alpha(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let drawn = Rc::new(Cell::new(None));
    let seen = drawn.clone();
    open(cx, &stage, |b| {
        b.item(
            MenuItem::new("Gone")
                .disabled(true)
                .icon_drawn(move |paint| {
                    seen.set(paint.colour);
                    div().size(paint.size).into_any_element()
                }),
        )
    });
    let icon = drawn.get().map(|colour: Hsla| colour.to_rgb());
    let got = icon.map(|icon| {
        [(icon.r, 0x1c), (icon.g, 0x1f), (icon.b, 0x22)].map(|(over, under)| {
            (over * icon.a * 255. + f32::from(under as u8) * (1. - icon.a)).round() as u8
        })
    });
    let want = [0x8c, 0x8e, 0x8f];
    assert!(
        got.is_some_and(|got| got
            .iter()
            .zip(want)
            .all(|(got, want)| got.abs_diff(want) <= 1)),
        "{got:02x?} where {want:02x?} was measured"
    );
}

/// An icon the application draws is handed the whole of `menu.icon` at the
/// row's state: on a disabled row of kde-breeze an icon in its own colours
/// is drawn in its greys at the stated opacity (K224), on an enabled one as
/// it is.
#[gpui::test]
fn a_drawn_icon_is_handed_its_rows_icon_style(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    let off = r.menu.icon(WidgetState::DISABLED);
    assert!(
        off.stated
            .contains(native_theme::IconStated::RENDERING_MODE)
            && off.rendering_mode == native_theme::IconRenderingMode::Grayscale,
        "K224: kde-breeze's disabled row's icon is grey"
    );
    for disabled in [true, false] {
        let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
        let handed: Rc<RefCell<Option<crate::widgets::RowIconPaint>>> = Rc::default();
        let seen = handed.clone();
        open(cx, &stage, |b| {
            b.item(
                MenuItem::new("Gone")
                    .disabled(disabled)
                    .icon_drawn(move |paint| {
                        *seen.borrow_mut() = Some(paint.clone());
                        div().size(paint.size).into_any_element()
                    }),
            )
        });
        let paint = handed.borrow().clone();
        let style = if disabled {
            off.clone()
        } else {
            r.menu.icon(WidgetState::NONE)
        };
        assert!(
            paint.as_ref().is_some_and(|paint| paint.style == style
                && paint.gray == disabled
                && paint.opacity
                    == (style.stated.contains(native_theme::IconStated::OPACITY)
                        && style.opacity.is_finite())
                    .then_some(style.opacity)),
            "disabled {disabled}: {paint:?}"
        );
    }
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

/// K225: one row is highlighted, whatever submenu is open: its row is at rest
/// while the pointer is on another, or on none, and highlighted again once
/// the pointer is in the submenu.
#[gpui::test]
fn one_row_is_highlighted(cx: &mut TestAppContext) {
    let r = kde();
    let hover = fill(&r.menu.item(WidgetState::HOVER), "menu.item(HOVER)");
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, |b| {
        b.submenu("More", |b| b.item(MenuItem::new("Inner")))
            .item(MenuItem::new("After"))
            .separator()
    });
    let (more, after, line) = (row(cx, 0, 0), row(cx, 0, 1), row(cx, 0, 2));
    let lit = |cx: &mut VisualTestContext| [more, after].map(|b| filled(cx, b, hover));
    move_and_wait(cx, centre(more), 400);
    assert_eq!(lit(cx), [true, false], "its submenu is open");
    let inner = centre(row(cx, 1, 0));
    move_and_wait(cx, centre(after), 100);
    assert!(panel(cx, 1).is_some(), "the submenu waits");
    assert_eq!(lit(cx), [false, true], "the pointer is on the other row");
    move_and_wait(cx, inner, 100);
    assert_eq!(lit(cx), [true, false], "the pointer is in the submenu");
    move_and_wait(cx, centre(line), 100);
    assert!(panel(cx, 1).is_some(), "the submenu waits again");
    assert_eq!(lit(cx), [false, false], "the pointer is on no row");
    move_and_wait(cx, centre(line), 300);
    assert!(panel(cx, 1).is_none(), "the submenu closed");
    assert_eq!(lit(cx), [false, false]);
}

/// Where [`over_a_control`] puts its control, `None` for no theme.
type Themed = Option<(Preset, ThemeContext)>;

/// Escape closes an open menu under every theme: by `QMenu`'s keys under
/// kde-breeze, and where the theme states no `menu.interaction` (adwaita,
/// no theme) as gpui-component's `PopupMenu` (the review of round 28's
/// question, decided by the coordinator), with nothing chosen.
#[gpui::test]
fn escape_closes_a_menu_without_qmenu_too(cx: &mut TestAppContext) {
    let themes: [(&str, Themed); 3] = [
        ("kde", Some((Preset::KdeBreeze, ThemeContext::light()))),
        ("adwaita", Some((Preset::Adwaita, ThemeContext::light()))),
        ("no theme", None),
    ];
    for (name, theme) in themes {
        let mut app = cx.new_app();
        let (mut cx, chosen) = over_a_control(&mut app, theme, 200., (6, 3), None);
        let cx = &mut cx;
        assert!(panel(cx, 0).is_some(), "{name}: the menu is not open");
        activate_key(cx, "escape");
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(PANEL_FADE_MS * 4));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        redraw(cx);
        assert_eq!(panel(cx, 0), None, "{name}: Escape closes it");
        assert_eq!(chosen.get(), None, "{name}: and chooses nothing");
    }
}

/// A control 120 by 24 at 300 from the window's left and `top` from its top,
/// in a window 800 by 500, with a menu of `count` rows opened with the row
/// `at` over it, `most` high at most.
fn over_a_control(
    cx: &mut TestAppContext,
    theme: Themed,
    top: f32,
    (count, at): (usize, usize),
    most: Option<f32>,
) -> (VisualTestContext, Rc<Cell<Option<usize>>>) {
    use crate::widgets::menu::popup_at;
    let slot: Slot = Rc::default();
    let held = slot.clone();
    let control = Bounds::new(point(px(300.), px(top)), gpui::size(px(120.), px(24.)));
    let cx = window_with(
        cx,
        theme,
        Box::new(move |_, cx| {
            let menu = held.borrow().clone();
            let corner = if gpui_base::LayoutDirection::global(cx).is_rtl() {
                control.top_right()
            } else {
                control.origin
            };
            div()
                .size_full()
                .children(menu.map(|menu| popup_at(menu, corner, false, cx)))
                .into_any_element()
        }),
    );
    cx.simulate_resize(gpui::size(px(800.), px(500.)));
    let chosen = Rc::new(Cell::new(None));
    let told = chosen.clone();
    let menu = cx.update(|window, cx| {
        Menu::build(window, cx, |b| {
            let b = (0..count).fold(b.opened_at(at), |b, ix| {
                let told = told.clone();
                b.item(MenuItem::new(format!("Row {ix}")).on_click(move |_, _| told.set(Some(ix))))
            });
            match most {
                Some(most) => b.at_most(px(most)),
                None => b,
            }
        })
    });
    *slot.borrow_mut() = Some(menu);
    renew(cx);
    (cx.clone(), chosen)
}

/// K187: a menu opened with a row over its control has that row highlighted
/// and exactly there, from its first frame on, its start edge at the
/// control's, and vanishes there; where the window has no room for that it
/// stands at the window's edge, and one higher than the window under
/// kde-breeze is cut to it from its top (K1005). A height given holds, the
/// row in view, and
/// under kde-breeze's `menu.interaction` a key moves the highlight from it,
/// scrolling no more than it needs, the menu staying; elsewhere (K555's
/// gate) no key moves or chooses, the menu staying too.
#[gpui::test]
fn a_menu_opens_with_its_row_over_the_control(cx: &mut TestAppContext) {
    let light = ThemeContext::light;
    let rtl = || light().with_direction(Direction::Rtl);
    let themes: [(&str, Themed, bool); 5] = [
        ("kde", Some((Preset::KdeBreeze, light())), false),
        ("kde, rtl", Some((Preset::KdeBreeze, rtl())), true),
        ("material-3", Some((Preset::Material3, light())), false),
        ("no theme", None, false),
        ("no theme, rtl", None, true),
    ];
    for (name, theme, rtl) in themes {
        let mut app = cx.new_app();
        if rtl {
            app.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
        }
        let mut opened = |top, rows, most| over_a_control(&mut app, theme.clone(), top, rows, most);
        let whole = |b: Bounds<Pixels>| {
            assert!(
                b.top() >= px(3.9) && b.bottom() <= px(496.1),
                "{name}: {b:?} reaches out of the window"
            );
        };

        let (mut cx, chosen) = opened(200., (6, 3), None);
        let cx = &mut cx;
        let (Some(menu), over) = (panel(cx, 0), row(cx, 0, 3)) else {
            panic!("{name}: the menu is not open");
        };
        let close = |a: Pixels, b: f32| (f32::from(a) - b).abs() <= 0.51;
        assert!(close(over.top(), 200.), "{name}: {over:?}");
        let start = if rtl { menu.right() } else { menu.left() };
        assert!(
            close(start, if rtl { 420. } else { 300. }),
            "{name}: {menu:?}"
        );
        activate_key(cx, "down");
        redraw(cx);
        assert_eq!(panel(cx, 0), Some(menu), "{name}: a key moved the menu");
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(PANEL_FADE_MS));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        redraw(cx);
        activate_key(cx, "enter");
        let qmenu = name.starts_with("kde");
        let after = qmenu.then_some(4);
        assert_eq!(
            chosen.get(),
            after,
            "{name}: the row after it, by QMenu's keys alone"
        );
        if qmenu {
            renew(cx);
            let leaving = bounds(cx, "native-menu-vanishing-0");
            assert_eq!(leaving, menu, "{name}: the vanishing menu moved");
        }

        // No room above or below.
        for (top, at) in [(10., 5), (470., 0)] {
            let (mut cx, _) = opened(top, (6, at), None);
            let Some(menu) = panel(&mut cx, 0) else {
                panic!("{name}: the menu is not open");
            };
            whole(menu);
            let edge = if at == 0 { menu.bottom() } else { menu.top() };
            assert!(
                close(edge, if at == 0 { 496. } else { 4. }),
                "{name}: {menu:?}"
            );
        }

        // More rows than fit, in the height given and in the window.
        for (most, at) in [(Some(120.), 40), (Some(120.), 1), (None, 40)] {
            let (mut cx, chosen) = opened(250., (60, at), most);
            let cx = &mut cx;
            let (Some(menu), over) = (panel(cx, 0), row(cx, 0, at)) else {
                panic!("{name}: the menu is not open");
            };
            if qmenu && most.is_none() {
                // K1005: cut to the window, from its top, 1 less high.
                assert!(
                    near(menu.top(), 0.) && near(menu.size.height, 499.),
                    "{name}: {menu:?} not cut to the window"
                );
            } else {
                whole(menu);
            }
            assert!(
                over.top() >= menu.top() && over.bottom() <= menu.bottom(),
                "{name}: {over:?} is out of view in {menu:?}"
            );
            if let Some(most) = most {
                let height = f32::from(menu.size.height);
                assert!((most..most + 20.).contains(&height), "{name}: {menu:?}");
                assert!(close(over.top(), 250.), "{name}: {over:?}");
            }
            activate_key(cx, "down");
            redraw(cx);
            assert_eq!(panel(cx, 0), Some(menu), "{name}: a key moved the menu");
            if !qmenu {
                activate_key(cx, "enter");
                assert_eq!(chosen.get(), None, "{name}: no key chooses");
                continue;
            }
            let next = row(cx, 0, at + 1);
            assert!(
                next.bottom() <= menu.bottom(),
                "{name}: {next:?} in {menu:?}"
            );
            activate_key(cx, "enter");
            assert_eq!(chosen.get(), Some(at + 1), "{name}");
        }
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
    bar_stage_of(cx, |bar| {
        bar.menu("File", |b| b.item(MenuItem::new("Quit")))
            .menu("View", |b| b.item(MenuItem::new("Zoom")))
    })
}

/// A bar of the menus `menus` adds, beside an element that holds the focus.
fn bar_stage_of(
    cx: &mut TestAppContext,
    menus: impl FnOnce(MenuBar) -> MenuBar,
) -> (&mut VisualTestContext, Entity<MenuBar>, FocusHandle) {
    bar_stage_under(cx, &kde(), menus)
}

/// [`bar_stage_of`] under `r`.
fn bar_stage_under<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    menus: impl FnOnce(MenuBar) -> MenuBar,
) -> (&'a mut VisualTestContext, Entity<MenuBar>, FocusHandle) {
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown = held.clone();
    let anchor = cx.update(|cx| cx.focus_handle());
    let focus = anchor.clone();
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            div()
                .size_full()
                .child(div().children(shown.borrow().clone()))
                .child(div().id("anchor").track_focus(&focus).size(px(10.)))
                .into_any_element()
        }),
    );
    let bar = cx.update(|_, cx| cx.new(|cx| menus(MenuBar::of(Vec::new(), cx))));
    *held.borrow_mut() = Some(bar.clone());
    renew(cx);
    let focused = anchor.clone();
    cx.update(|window, cx| focused.focus(window, cx));
    redraw(cx);
    (cx, bar, anchor)
}

/// A menu under gpui-component's `Root`, where its `List` and `DataTable`
/// bind their keys, and which of their actions ran.
struct Rooted {
    slot: Slot,
    anchor: FocusHandle,
    outer: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for Rooted {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use gpui_base::actions::{
            Cancel, Confirm, SelectDown, SelectFirst, SelectLast, SelectNextColumn, SelectPageDown,
            SelectPageUp, SelectPrevColumn, SelectUp,
        };
        macro_rules! outer {
            ($el:expr, $($action:ident),*) => {{
                let el = $el;
                $(
                    let log = self.outer.clone();
                    let el = el.on_action(move |_: &$action, _, _| {
                        log.borrow_mut().push(stringify!($action));
                    });
                )*
                el
            }};
        }
        outer!(
            div()
                .key_context("List DataTable")
                .size_full()
                .child(gpui_base::Button::new("before").child("before"))
                .child(div().id("anchor").track_focus(&self.anchor).size(px(10.)))
                .children(self.slot.borrow().clone())
                .child(gpui_base::Button::new("after").child("after")),
            Cancel,
            Confirm,
            SelectUp,
            SelectDown,
            SelectFirst,
            SelectLast,
            SelectPrevColumn,
            SelectNextColumn,
            SelectPageUp,
            SelectPageDown,
            Ping
        )
    }
}

/// A window under `Root` drawing a [`Rooted`] with no menu yet, the focus on
/// its anchor.
fn rooted(cx: &mut TestAppContext) -> (VisualTestContext, Entity<Rooted>) {
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&kde(), cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let held: Rc<RefCell<Option<Entity<Rooted>>>> = Rc::default();
    let keep = held.clone();
    let handle = cx.add_window(|window, cx| {
        let page = cx.new(|cx| Rooted {
            slot: Rc::default(),
            anchor: cx.focus_handle(),
            outer: Rc::default(),
        });
        *keep.borrow_mut() = Some(page.clone());
        gpui_component::Root::new(page, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    let page = held.borrow().clone().expect("the window was made");
    cx.update(|window, cx| page.read(cx).anchor.clone().focus(window, cx));
    redraw(&mut cx);
    (cx, page)
}

/// Opens, in `slot`, a menu of Open, which counts its runs, a submenu and
/// Last; how often it ran and how often the menu closed.
fn counted(
    cx: &mut VisualTestContext,
    slot: &Slot,
) -> (Entity<Menu>, Rc<Cell<usize>>, Rc<Cell<usize>>) {
    let (ran, closed) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (count, ends) = (ran.clone(), closed.clone());
    let menu = cx.update(|window, cx| {
        let menu = Menu::build(window, cx, |b| {
            b.item(MenuItem::new("Open").on_click(move |_, _| count.set(count.get() + 1)))
                .submenu("More", |b| b.item(MenuItem::new("Inner")))
                .item(MenuItem::new("Last"))
        });
        window
            .subscribe(&menu, cx, move |_, _: &gpui::DismissEvent, _, _| {
                ends.set(ends.get() + 1);
            })
            .detach();
        // In the same update: a frame without the menu would lose its focus.
        *slot.borrow_mut() = Some(menu.clone());
        window.refresh();
        menu
    });
    redraw(cx);
    redraw(cx);
    (menu, ran, closed)
}

/// M1 of the G9 review: gpui runs the bindings round a menu before its key
/// listeners, so the menu binds its keys in a context of its own: under
/// `Root` and inside gpui-component's `List` and `DataTable`, each key is
/// the menu's, and none of theirs runs.
#[gpui::test]
fn a_menu_in_a_list_under_root_keeps_its_keys(cx: &mut TestAppContext) {
    let (mut cx, page) = rooted(cx);
    let cx = &mut cx;
    let (slot, outer, anchor) = page.read_with(cx, |p, _| {
        (p.slot.clone(), p.outer.clone(), p.anchor.clone())
    });
    let (menu, ran, closed) = counted(cx, &slot);
    let inside = cx.update(|window, cx| window.focused(cx));
    for (key, want) in [
        ("down", 0),
        ("tab", 1),
        ("down", 2),
        ("shift-tab", 1),
        ("up", 0),
        ("end", 2),
        ("home", 0),
        ("pagedown", 2),
        ("pageup", 0),
        ("right", 0),
        ("left", 0),
        ("space", 0),
    ] {
        activate_key(cx, key);
        redraw(cx);
        assert_eq!(
            menu.read_with(cx, |m, _| m.highlighted()),
            Some(want),
            "{key}"
        );
        assert!(
            cx.update(|window, cx| window.focused(cx)) == inside,
            "{key} moved the focus"
        );
    }
    activate_key(cx, "enter");
    assert_eq!((ran.get(), closed.get()), (1, 1), "Enter runs the row");
    assert!(cx.update(|window, _| anchor.is_focused(window)));

    let (_, _, closed) = counted(cx, &slot);
    activate_key(cx, "escape");
    assert_eq!(closed.get(), 1, "Escape closes the menu");
    assert!(cx.update(|window, _| anchor.is_focused(window)));
    assert_eq!(*outer.borrow(), Vec::<&str>::new(), "an outer action ran");
}

/// A menu laid in place keeps its arrows and leaves Escape and Tab to what
/// lies round it.
#[gpui::test]
fn an_inline_menu_leaves_escape_and_tab(cx: &mut TestAppContext) {
    let (mut cx, page) = rooted(cx);
    let cx = &mut cx;
    let (slot, outer) = page.read_with(cx, |p, _| (p.slot.clone(), p.outer.clone()));
    let menu = cx.update(|window, cx| {
        let menu = Menu::inline(cx, |b| {
            b.item(MenuItem::new("Open")).item(MenuItem::new("Last"))
        });
        menu.read(cx).focus_handle(cx).focus(window, cx);
        *slot.borrow_mut() = Some(menu.clone());
        window.refresh();
        menu
    });
    redraw(cx);
    activate_key(cx, "down");
    activate_key(cx, "down");
    assert_eq!(menu.read_with(cx, |m, _| m.highlighted()), Some(1));
    assert!(outer.borrow().is_empty(), "an arrow went on");
    activate_key(cx, "escape");
    assert_eq!(*outer.borrow(), ["Cancel"]);
    activate_key(cx, "tab");
    assert!(
        cx.update(|window, cx| !menu.read(cx).focus_handle(cx).is_focused(window)),
        "Tab stays in the menu"
    );
}

/// Review 24 minor 1: a menu laid in place is no popup, so a letter its
/// mnemonics do not mark goes on to the window's bindings; K694's open
/// menu that uses it up is a bar's.
#[gpui::test]
fn an_inline_menu_passes_an_unmarked_letter_on(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let Ok(binding) = gpui::KeyBinding::load("z", Box::new(Ping), None, false, None, cx) else {
            panic!("the key does not parse");
        };
        cx.bind_keys([binding]);
    });
    let (mut cx, page) = rooted(cx);
    let cx = &mut cx;
    let (slot, outer) = page.read_with(cx, |p, _| (p.slot.clone(), p.outer.clone()));
    let menu = cx.update(|window, cx| {
        let menu = Menu::inline(cx, |b| {
            b.item(MenuItem::new("&Open"))
                .item(MenuItem::new("&Last"))
                .item(MenuItem::new("&Lock"))
                .mnemonics()
        });
        menu.read(cx).focus_handle(cx).focus(window, cx);
        *slot.borrow_mut() = Some(menu.clone());
        window.refresh();
        menu
    });
    redraw(cx);
    key(cx, "z");
    assert_eq!(*outer.borrow(), ["Ping"], "the binding did not run");
    key(cx, "l");
    assert_eq!(
        menu.read_with(cx, |m, _| m.highlighted()),
        Some(1),
        "K606: l"
    );
}

/// The same inside gpui-component's `Dialog`, which binds Escape and Enter:
/// Escape closes the menu and not the dialog, Enter runs the row and not
/// the dialog's OK.
#[gpui::test]
fn a_menu_in_a_dialog_keeps_its_keys(cx: &mut TestAppContext) {
    use gpui_component::WindowExt as _;
    let (mut cx, _) = rooted(cx);
    let cx = &mut cx;
    let slot: Slot = Rc::default();
    let accepted = Rc::new(Cell::new(0));
    let (shown, count) = (slot.clone(), accepted.clone());
    cx.update(|window, cx| {
        window.open_dialog(cx, move |dialog, _, _| {
            let count = count.clone();
            dialog
                .title("Title")
                .child(
                    div()
                        .debug_selector(|| "in-dialog".into())
                        .size(px(200.))
                        .children(shown.borrow().clone()),
                )
                .on_ok(move |_, _, _| {
                    count.set(count.get() + 1);
                    false
                })
        });
    });
    // The dialog takes the focus as it opens.
    faded_in(cx);
    let (menu, ran, closed) = counted(cx, &slot);
    activate_key(cx, "tab");
    assert_eq!(menu.read_with(cx, |m, _| m.highlighted()), Some(OPEN));
    activate_key(cx, "enter");
    assert_eq!((ran.get(), closed.get()), (1, 1), "Enter runs the row");
    let (_, _, closed) = counted(cx, &slot);
    activate_key(cx, "escape");
    redraw(cx);
    assert_eq!(closed.get(), 1, "Escape closes the menu");
    assert!(
        cx.debug_bounds("in-dialog").is_some(),
        "Escape closed the dialog too"
    );
    assert_eq!(accepted.get(), 0, "Enter reached the dialog's OK");
}

/// S3 of the G9 review (kde-more.md K225; past the second level not
/// measured): the pointer inside a submenu keeps every menu above it open,
/// wherever in the submenu it is, a separator too, and from the third level
/// as from the second.
#[gpui::test]
fn a_submenu_stays_open_under_the_pointer_at_any_depth(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(20.)));
    let menu = open(cx, &stage, |b| {
        b.submenu("A", |b| {
            b.item(MenuItem::new("First"))
                .separator()
                .submenu("B", |b| b.item(MenuItem::new("Inner")))
        })
        .item(MenuItem::new("After"))
    });
    let second = |cx: &mut VisualTestContext| menu.read_with(cx, |m, _| m.submenu().cloned());
    let third = |cx: &mut VisualTestContext| {
        second(cx).and_then(|sub| sub.read_with(cx, |m, _| m.submenu().cloned()))
    };
    let (a, after) = (row(cx, 0, 0), row(cx, 0, 1));
    move_and_wait(cx, centre(a), 200);
    assert!(second(cx).is_some(), "the submenu did not open");
    move_and_wait(cx, centre(after), 200);
    let separator = row(cx, 1, 1);
    move_and_wait(cx, centre(separator), 400);
    assert!(
        second(cx).is_some(),
        "the submenu closed under the pointer on its separator"
    );

    let b = row(cx, 1, 2);
    move_and_wait(cx, centre(b), 200);
    assert!(third(cx).is_some(), "the third menu did not open");
    move_and_wait(cx, centre(after), 200);
    let inner = row(cx, 2, 0);
    move_and_wait(cx, centre(inner), 400);
    assert!(third(cx).is_some(), "a menu above the pointer's closed");
    assert_eq!(menu.read_with(cx, |m, _| m.highlighted()), Some(0));
}

/// S8 of the G9 review: the highlight goes when the pointer rests on a
/// separator or leaves the menu, as `QMenu` clears its current action; one
/// the keys set stays while the pointer does not move.
#[gpui::test]
fn the_highlight_goes_with_the_pointer(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let menu = open(cx, &stage, rows(stage.pinged.clone()));
    let lit = |cx: &mut VisualTestContext| menu.read_with(cx, |m, _| m.highlighted());
    let (first, separator) = (row(cx, 0, OPEN), row(cx, 0, SEPARATOR));
    let off = point(px(5.), px(5.));
    move_and_wait(cx, centre(first), 0);
    assert_eq!(lit(cx), Some(OPEN));
    move_and_wait(cx, centre(separator), 0);
    assert_eq!(lit(cx), None, "on the separator");
    move_and_wait(cx, centre(first), 0);
    move_and_wait(cx, off, 0);
    assert_eq!(lit(cx), None, "off the menu");

    move_and_wait(cx, centre(first), 0);
    activate_key(cx, "down");
    redraw(cx);
    redraw(cx);
    assert_eq!(lit(cx), Some(WRAP), "the keys' own highlight");
}

/// S5 of the G9 review: in a submenu, the key
/// towards the next menu asks the bar for it on a row without a submenu,
/// and the one back closes the submenu alone (K576); right to left Left
/// and Right swap (not measured in a submenu; K630 read the bar's titles
/// alone).
#[gpui::test]
fn right_in_a_submenu_asks_for_the_bars_next_menu(base: &mut TestAppContext) {
    for rtl in [false, true] {
        let mut app = base.clone();
        set_direction(&mut app, rtl);
        let r = kde();
        let (cx, stage) = stage(&mut app, &r, Rc::new(Cell::new(40.)));
        let menu = open(cx, &stage, |b| {
            b.submenu("More", |b| b.item(MenuItem::new("Inner")))
        });
        let seen: Rc<RefCell<Vec<MenuEvent>>> = Rc::default();
        let heard = seen.clone();
        cx.update(|window, cx| {
            window
                .subscribe(&menu, cx, move |_, e: &MenuEvent, _, _| {
                    heard.borrow_mut().push(*e)
                })
                .detach();
        });
        let is_open = |cx: &mut VisualTestContext| menu.read_with(cx, |m, _| m.submenu().is_some());
        let (towards, back) = (mirrored("right", rtl), mirrored("left", rtl));
        for key in ["down", towards] {
            activate_key(cx, key);
            redraw(cx);
        }
        assert!(is_open(cx), "rtl {rtl}: {towards} did not open the submenu");
        activate_key(cx, back);
        redraw(cx);
        assert!(!is_open(cx), "rtl {rtl}: {back} did not close the submenu");
        assert_eq!(
            *seen.borrow(),
            [],
            "rtl {rtl}: {back} closed it and asked the bar too"
        );
        for key in [towards, towards] {
            activate_key(cx, key);
            redraw(cx);
        }
        assert_eq!(*seen.borrow(), [MenuEvent::Neighbour(true)], "rtl {rtl}");
    }
}

/// S7 of the G9 review: a submenu of a menu laid in place closes when the
/// pointer leaves both, and on a press outside them, the focus back where
/// it was.
#[gpui::test]
fn an_inline_menus_submenu_closes_and_hands_the_focus_back(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let menu = cx.update(|window, cx| {
        stage.anchor.focus(window, cx);
        Menu::inline(cx, |b| {
            b.submenu("More", |b| b.item(MenuItem::new("Inner")))
                .item(MenuItem::new("After"))
        })
    });
    *stage.slot.borrow_mut() = Some(menu.clone());
    renew(cx);
    redraw(cx);
    let is_open = |cx: &mut VisualTestContext| menu.read_with(cx, |m, _| m.submenu().is_some());
    let more = row(cx, 0, 0);
    let off = point(px(300.), px(350.));
    for pressed in [false, true] {
        move_and_wait(cx, centre(more), 200);
        assert!(is_open(cx), "the submenu did not open");
        let inner = row(cx, 1, 0);
        move_and_wait(cx, centre(inner), 400);
        assert!(is_open(cx), "the submenu closed under the pointer");
        if pressed {
            cx.simulate_mouse_down(off, gpui::MouseButton::Left, Modifiers::default());
            redraw(cx);
        } else {
            move_and_wait(cx, off, 400);
        }
        assert!(!is_open(cx), "pressed outside {pressed}: still open");
        assert!(
            cx.update(|window, _| stage.anchor.is_focused(window)),
            "pressed outside {pressed}: the focus was not handed back"
        );
        move_and_wait(cx, off, 400);
    }
}

/// Escape in an inline menu closes its open submenu and leaves the menu.
#[gpui::test]
fn escape_closes_an_inline_menus_submenu_first(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let menu = cx.update(|window, cx| {
        stage.anchor.focus(window, cx);
        Menu::inline(cx, |b| {
            b.submenu("More", |b| b.item(MenuItem::new("Inner")))
        })
    });
    *stage.slot.borrow_mut() = Some(menu.clone());
    renew(cx);
    redraw(cx);
    let more = centre(row(cx, 0, 0));
    cx.simulate_click(more, Modifiers::default());
    redraw(cx);
    let is_open = |cx: &mut VisualTestContext| menu.read_with(cx, |m, _| m.submenu().is_some());
    assert!(is_open(cx), "the submenu did not open");
    activate_key(cx, "escape");
    redraw(cx);
    assert!(!is_open(cx), "Escape left the submenu open");
    assert!(panel(cx, 0).is_some(), "Escape closed the inline menu");
}

/// Space in a menu no row of which is highlighted goes no further, though
/// the application gave the element round the menu a key context named as
/// gpui-component's text field's.
#[gpui::test]
fn space_stays_in_a_menu_inside_a_context_named_input(cx: &mut TestAppContext) {
    let slot: Slot = Rc::default();
    let heard = Rc::new(Cell::new(0));
    let (held, count) = (slot.clone(), heard.clone());
    let cx = window_with_preset_resolved(
        cx,
        &kde(),
        Box::new(move |_, _| {
            let count = count.clone();
            div()
                .size_full()
                .key_context("Input")
                .on_key_down(move |_, _, _| count.set(count.get() + 1))
                .children(held.borrow().clone())
                .into_any_element()
        }),
    );
    let menu = cx.update(|window, cx| Menu::build(window, cx, |b| b.item(MenuItem::new("First"))));
    *slot.borrow_mut() = Some(menu);
    renew(cx);
    redraw(cx);
    activate_key(cx, "space");
    assert_eq!(
        heard.get(),
        0,
        "the key went on to what lies under the menu"
    );
}

/// A click on a row with a submenu opens it with none of its rows
/// highlighted, as `QMenu` does; a key highlights the first.
#[gpui::test]
fn a_click_opens_a_submenu_without_a_highlight(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    for by_key in [false, true] {
        let menu = open(cx, &stage, |b| {
            b.submenu("More", |b| b.item(MenuItem::new("Inner")))
        });
        if by_key {
            activate_key(cx, "down");
            activate_key(cx, "enter");
        } else {
            let more = row(cx, 0, 0);
            cx.simulate_click(centre(more), Modifiers::default());
        }
        redraw(cx);
        let inner = menu.read_with(cx, |m, cx| m.submenu().map(|s| s.read(cx).highlighted()));
        assert_eq!(inner, Some(by_key.then_some(0)), "by key {by_key}");
    }
}

/// kde-more.md K1090's menu of 37 rows popped up at (100, 40) on a window
/// 800 by 600 device px at `scale`, under kde-breeze: from Home, each key of
/// `keys` gives the highlighted row and the first row's top from the
/// menu's outer top edge, in logical px (K1090, K1091: rows 29 high, the
/// first at 4 at rest, the menu 599 high at 1 and 299 at 2).
fn page_keys(cx: &mut TestAppContext, scale: f32, keys: &[(&str, usize, f32)]) {
    let (cx, menu) = popped(cx, &kde(), 37);
    cx.simulate_resize(gpui::size(px(800. / scale), px(600. / scale)));
    cx.simulate_scale_factor_change(scale);
    redraw(cx);
    redraw(cx);
    let state = |cx: &mut VisualTestContext| {
        redraw(cx);
        redraw(cx);
        let Some(panel) = panel(cx, 0) else {
            panic!("the menu is not open");
        };
        let first = f32::from(row(cx, 0, 0).top() - panel.top());
        (menu.read_with(cx, |m, _| m.highlighted()), first, panel)
    };
    let (none, rest, panel) = state(cx);
    assert!(
        near(panel.size.height, 600. / scale - 1.0) && near(row(cx, 0, 0).size.height, 29.0),
        "precondition: K1090's menu at {scale}: {panel:?}, {:?}",
        row(cx, 0, 0)
    );
    // K1092: with no row highlighted the page keys do nothing.
    for key in ["pagedown", "pageup"] {
        activate_key(cx, key);
        let (lit, first, _) = state(cx);
        assert_eq!((lit, first), (none, rest), "{scale}: {key} with none");
    }
    assert_eq!(none, None, "{scale}: a fresh menu highlights nothing");
    activate_key(cx, "home");
    assert_eq!(state(cx).0, Some(0), "{scale}: Home");
    for &(key, want, at) in keys {
        activate_key(cx, key);
        let (lit, first, _) = state(cx);
        assert!(
            lit == Some(want) && (first - at).abs() < 0.01,
            "{scale}: {key} to {lit:?} with the first row at {first}, not {want} at {at}"
        );
    }
}

/// kde-more.md K1090 and K1091, at scale 2: Page Down highlights
/// the row under the bottom scroller's first pixel row (the menu's row
/// H - 10) and brings its top to 0 from rest, to 10 once scrolled, clamped
/// at the end; Page Up mirrors it, its row under the top scroller's last
/// pixel row brought to H at the end, to H - 10 elsewhere, clamped at the
/// top.
#[gpui::test]
fn the_page_keys_jump_to_the_row_under_the_far_scroller(cx: &mut TestAppContext) {
    page_keys(
        cx,
        2.0,
        &[
            ("pagedown", 9, -261.0),
            ("pagedown", 18, -512.0),
            ("pagedown", 27, -773.0),
            ("pagedown", 36, -778.0),
            ("pageup", 27, -513.0),
            ("pageup", 18, -262.0),
            ("pageup", 9, -1.0),
            ("pageup", 0, 4.0),
        ],
    );
}

/// kde-more.md K1090 and K1091, at scale 1: the first Page Down
/// reaches the end of the scroll at once, the next highlights the last row
/// with no scroll; Page Up mirrors it.
#[gpui::test]
fn at_scale_one_the_page_keys_reach_the_scrolls_end_at_once(cx: &mut TestAppContext) {
    page_keys(
        cx,
        1.0,
        &[
            ("pagedown", 20, -478.0),
            ("pagedown", 36, -478.0),
            ("pageup", 16, 4.0),
            ("pageup", 0, 4.0),
        ],
    );
}

/// A wheel notch over `at`.
fn notch(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-20.))),
        modifiers: Modifiers::default(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    redraw(cx);
}

/// S4 of the G9 review: while a context menu is open a wheel outside it
/// scrolls nothing under it; and the menu stays open and drawn, where it
/// opened, when the row it opened on goes.
#[gpui::test]
fn an_open_context_menu_holds_its_place(cx: &mut TestAppContext) {
    use gpui::StatefulInteractiveElement as _;
    let r = kde();
    let scroll = gpui::ScrollHandle::new();
    let shown = Rc::new(Cell::new(3_usize));
    let (handle, count) = (scroll.clone(), shown.clone());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let rows = (0..3_usize).rev().take(count.get()).map(|ix| {
                div()
                    .id(("context-row", ix))
                    .h(px(24.))
                    .debug_selector(move || format!("context-row-{ix}"))
                    .child(format!("Row {ix}"))
                    .native_context_menu(|b| b.item(MenuItem::new("Cut")))
            });
            div()
                .id("scrolled")
                .h(px(200.))
                .w(px(200.))
                .overflow_y_scroll()
                .track_scroll(&handle)
                .children(rows)
                .child(div().flex_none().h(px(900.)))
                .into_any_element()
        }),
    );
    redraw(cx);
    let aside = point(px(10.), px(190.));
    notch(cx, aside);
    assert_eq!(scroll.offset().y, px(-20.), "the area scrolls");
    scroll.set_offset(point(px(0.), px(0.)));
    renew(cx);

    let at = centre(bounds(cx, "context-row-0"));
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Right, Modifiers::default());
    faded_in(cx);
    let Some(drawn) = panel(cx, 0) else {
        panic!("the context menu did not open");
    };
    assert!(!drawn.contains(&aside), "the menu lies over the wheel");
    notch(cx, aside);
    assert_eq!(scroll.offset().y, px(0.), "the wheel went through");

    shown.set(1);
    renew(cx);
    redraw(cx);
    assert!(
        cx.debug_bounds("context-row-0").is_none(),
        "the row is still there"
    );
    assert_eq!(panel(cx, 0), Some(drawn), "the menu moved or vanished");
    assert_eq!(panels_at(cx, &r, drawn), 1);
    activate_key(cx, "escape");
    redraw(cx);
    notch(cx, aside);
    assert_eq!(scroll.offset().y, px(-20.), "closed, the area scrolls");
}

/// While a menu bar's menu is open a wheel outside it scrolls nothing under
/// it, as with a context menu.
#[gpui::test]
fn an_open_bar_menu_holds_the_page(cx: &mut TestAppContext) {
    use gpui::StatefulInteractiveElement as _;
    let scroll = gpui::ScrollHandle::new();
    let handle = scroll.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown = held.clone();
    let cx = window_with_preset_resolved(
        cx,
        &kde(),
        Box::new(move |_, _| {
            div()
                .children(shown.borrow().clone())
                .child(
                    div()
                        .id("scrolled")
                        .h(px(300.))
                        .w(px(300.))
                        .overflow_y_scroll()
                        .track_scroll(&handle)
                        .child(div().flex_none().h(px(900.))),
                )
                .into_any_element()
        }),
    );
    let bar = cx.update(|_, cx| {
        cx.new(|cx| MenuBar::of(Vec::new(), cx).menu("File", |b| b.item(MenuItem::new("Quit"))))
    });
    *held.borrow_mut() = Some(bar.clone());
    renew(cx);
    redraw(cx);
    let aside = point(px(280.), px(280.));
    notch(cx, aside);
    assert_eq!(scroll.offset().y, px(-20.), "the page scrolls");
    cx.update(|window, cx| bar.update(cx, |bar, cx| bar.open(0, false, window, cx)));
    faded_in(cx);
    assert!(panel(cx, 0).is_some(), "the bar's menu did not open");
    notch(cx, aside);
    assert_eq!(scroll.offset().y, px(-20.), "the wheel went through");
    cx.update(|window, cx| bar.update(cx, |bar, cx| bar.close(window, cx)));
    redraw(cx);
    notch(cx, aside);
    assert_eq!(scroll.offset().y, px(-40.), "closed, the page scrolls");
}

/// Each node of the window's accessibility tree with `role`: its name and
/// whether it is selected, by name.
fn nodes(cx: &mut VisualTestContext, role: &str) -> Vec<(String, Option<bool>)> {
    redraw(cx);
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("the tree is built");
    let tree: serde_json::Value = serde_json::from_str(&json).expect("the tree is json");
    let mut nodes: Vec<_> = tree["nodes"]
        .as_object()
        .expect("the tree has nodes")
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["role"] == role)
        .map(|aria| {
            let name = aria["label"].as_str().unwrap_or_default().to_owned();
            (name, aria["selected"].as_bool())
        })
        .collect();
    nodes.sort();
    nodes
}

/// S6 of the G9 review: a bar's menu is named by its title and a submenu by
/// its row, and a row says whether it is highlighted, as gpui-component's
/// `PopupMenu` says it.
#[gpui::test]
fn a_menu_names_itself_and_its_selected_row(cx: &mut TestAppContext) {
    let r = kde();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown = held.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| div().children(shown.borrow().clone()).into_any_element()),
    );
    let bar = cx.update(|_, cx| {
        cx.new(|cx| {
            MenuBar::of(Vec::new(), cx).menu("File", |b| {
                b.item(MenuItem::new("Quit"))
                    .submenu("More", |b| b.item(MenuItem::new("Inner")))
            })
        })
    });
    *held.borrow_mut() = Some(bar.clone());
    cx.simulate_accessibility_activation();
    renew(cx);
    cx.update(|window, cx| bar.update(cx, |bar, cx| bar.open(0, true, window, cx)));
    redraw(cx);
    assert_eq!(nodes(cx, "Menu"), [("File".to_owned(), None)]);
    let rows = nodes(cx, "MenuItem");
    for want in [
        ("Quit".to_owned(), Some(true)),
        ("More".to_owned(), Some(false)),
    ] {
        assert!(rows.contains(&want), "{want:?} in {rows:?}");
    }
    for key in ["down", "right"] {
        activate_key(cx, key);
        redraw(cx);
    }
    assert_eq!(
        nodes(cx, "Menu"),
        [("File".to_owned(), None), ("More".to_owned(), None)]
    );
}

/// K246: right to left the bar's first title stands at the right, as far
/// from the right edge as left to right from the left, the next one left
/// of it.
#[gpui::test]
fn right_to_left_the_bars_first_title_is_at_the_right(cx: &mut TestAppContext) {
    let mut gaps = Vec::new();
    for rtl in [false, true] {
        cx.update(|cx| {
            let direction = if rtl {
                gpui_base::LayoutDirection::Rtl
            } else {
                gpui_base::LayoutDirection::Ltr
            };
            direction.set_global(cx);
        });
        let r = kde();
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(|window, cx| {
                let bar = window.use_keyed_state("bar", cx, |_, cx| {
                    MenuBar::of(Vec::new(), cx)
                        .menu("File", |b| b)
                        .menu("View", |b| b)
                });
                div()
                    .debug_selector(|| "bar-row".into())
                    .w(px(400.))
                    .child(bar)
                    .into_any_element()
            }),
        );
        redraw(cx);
        let (row, first, second) = (
            bounds(cx, "bar-row"),
            bounds(cx, "native-menu-title-0"),
            bounds(cx, "native-menu-title-1"),
        );
        if rtl {
            assert!(
                second.right() <= first.left(),
                "the second title left of the first: {first:?} {second:?}"
            );
            gaps.push(row.right() - first.right());
        } else {
            assert!(second.left() >= first.right(), "{first:?} {second:?}");
            gaps.push(first.left() - row.left());
        }
    }
    assert_eq!(
        gaps.first(),
        gaps.last(),
        "the first title as far from the right edge right to left as from the left"
    );
}

/// A title is laid in `menu_bar.item_label`'s font: one line of its size.
#[gpui::test]
fn the_titles_take_the_menu_bars_font(cx: &mut TestAppContext) {
    use native_theme::{MenuBarRule, TextPatch, ThemePatch};
    let mut r = kde();
    let size = 23.0;
    r.apply_patch(
        &ThemePatch::new().menu_bar(MenuBarRule::new().item_label(TextPatch::new().size_px(size))),
    );
    let label = r.menu_bar.item_label(WidgetState::NONE);
    let line = crate::stated_line(&label).unwrap_or(size * r.typography.line_height_multiplier);
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|window, cx| {
            let bar = window.use_keyed_state("bar", cx, |_, cx| {
                MenuBar::of(Vec::new(), cx).menu("File", |b| b)
            });
            div().child(bar).into_any_element()
        }),
    );
    redraw(cx);
    let text = bounds(cx, "native-menu-title-label");
    let scale = cx.update(|window, _| window.scale_factor());
    assert_eq!(
        text.size.height,
        px((line * scale).round() / scale),
        "one line of the title's size"
    );
}

/// M3 of the G9 review: where the theme states no fill for a title open
/// (material-3), and without a theme, the title is filled as gpui-component's
/// own, its `AppMenuBar`'s ghost Button: `secondary_active` open, `accent`
/// under the pointer (0.8.0 spec §10, rule 0). A theme's hovered title it
/// states no fill for is a hovered menu row's, `menu.item(HOVER).fill`,
/// whole in dark too, as v0.8.2 drew it.
#[gpui::test]
fn an_unstated_title_fill_is_gpui_components_own(cx: &mut TestAppContext) {
    for ctx in [
        Some(ThemeContext::light()),
        Some(ThemeContext::dark()),
        None,
    ] {
        let dark = ctx.as_ref() == Some(&ThemeContext::dark());
        let mut row = None;
        if let Some(ctx) = &ctx {
            let r = preset_resolved(Preset::Material3, ctx);
            let hovered = r.menu.item(WidgetState::HOVER);
            row = crate::state_fill_of(&hovered, "menu.item").ok().flatten();
            assert!(row.is_some(), "material-3 states a hovered row's fill");
            for state in [WidgetState::HOVER, WidgetState::OPEN] {
                let part = r.menu_bar.item(state);
                assert_eq!(
                    crate::state_fill_of(&part, "menu_bar.item").ok().flatten(),
                    None,
                    "material-3 states a title's fill"
                );
            }
        }
        let cx = window_with(
            cx,
            ctx.map(|ctx| (Preset::Material3, ctx)),
            Box::new(|window, cx| {
                let bar = window.use_keyed_state("bar", cx, |_, cx| {
                    MenuBar::of(Vec::new(), cx).menu("File", |b| b.item(MenuItem::new("Quit")))
                });
                div().child(bar).into_any_element()
            }),
        );
        redraw(cx);
        let (hover, open) = cx.update(|_, cx| {
            let t = gpui_component::Theme::global(cx);
            (row.unwrap_or(t.accent), t.secondary_active)
        });
        let title = bounds(cx, "native-menu-title-0");
        cx.simulate_mouse_move(point(px(300.), px(300.)), None, Modifiers::default());
        redraw(cx);
        assert!(!filled(cx, title, hover), "filled at rest");
        cx.simulate_mouse_move(centre(title), None, Modifiers::default());
        redraw(cx);
        assert!(filled(cx, title, hover), "dark {dark}: under the pointer");
        cx.simulate_click(centre(title), Modifiers::default());
        redraw(cx);
        assert!(filled(cx, title, open), "dark {dark}: open");
    }
}

/// The text on those fills: a menu row's where the theme states no look of
/// a title (adwaita), under the pointer the one the connector gives
/// gpui-component's `accent_foreground`, open the row's at rest, adwaita's
/// `secondary_foreground` too; and a title's stated text where it states one
/// (kde-breeze). GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_titles_text_follows_its_fill(base: &mut TestAppContext) {
    for preset in [Preset::Adwaita, Preset::KdeBreeze] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        );
        let r = preset_resolved(preset, &ThemeContext::light());
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|window, cx| {
                let bar = window.use_keyed_state("bar", cx, |_, cx| {
                    MenuBar::of(Vec::new(), cx).menu("File", |b| b.item(MenuItem::new("Quit")))
                });
                div().child(bar).into_any_element()
            }),
        );
        redraw(cx);
        let title = bounds(cx, "native-menu-title-label");
        let lettered = |cx: &mut VisualTestContext, want: Option<Hsla>, what: &str| {
            let got: Vec<Hsla> = cx.update(|window, _| {
                let b = title.scale(window.scale_factor());
                // The test font's baseline may lie a little below the line; the
                // open menu's first is a line further down.
                let b = Bounds::new(b.origin, gpui::size(b.size.width, b.size.height * 1.25));
                scene_read::scene_glyphs(window)
                    .into_iter()
                    .filter(|(g, _)| b.contains(&g.center()))
                    .map(|(_, c)| c)
                    .collect()
            });
            assert!(
                !got.is_empty() && got.iter().all(|&c| Some(c) == want),
                "{preset:?} {what}: {got:?}, want {want:?}"
            );
        };
        let want = |cx: &mut VisualTestContext, state: WidgetState| {
            let stated = crate::state_text_color_of(&r.menu_bar.item_label(state));
            stated.or_else(|| {
                cx.update(|_, cx| {
                    let t = gpui_component::Theme::global(cx);
                    Some(if state == WidgetState::OPEN {
                        t.secondary_foreground
                    } else {
                        t.accent_foreground
                    })
                })
            })
        };
        cx.simulate_mouse_move(centre(title), None, Modifiers::default());
        redraw(cx);
        let hovered = want(cx, WidgetState::HOVER);
        lettered(cx, hovered, "under the pointer");
        cx.simulate_click(centre(title), Modifiers::default());
        redraw(cx);
        let open = want(cx, WidgetState::OPEN);
        lettered(cx, open, "open");
        app.update(|cx| cx.quit());
    }
}

/// A disabled bar asks every part with `DISABLED` (`WidgetState::DISABLED`'s
/// contract): its fill `menu_bar.bar(DISABLED)`'s, a title under the pointer
/// `menu_bar.item(DISABLED | HOVER)`, which kde-breeze fills with nothing
/// (K222), and no gpui-component fill in its place; a press opens no menu.
/// The title's text, `menu_bar.item_label(DISABLED)`'s, is read on GPUI
/// Fast.
#[gpui::test]
fn a_disabled_bar_draws_its_disabled_parts_and_opens_nothing(base: &mut TestAppContext) {
    #[cfg(feature = "gpui-fast")]
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    #[cfg(feature = "gpui-fast")]
    let base = &mut app;
    // kde-breeze fills the disabled bar as the bar at rest, so a fill of
    // its own is stated for it, to tell which the bar asks.
    let mut r = kde();
    r.apply_patch(
        &native_theme::ThemePatch::new().menu_bar(
            native_theme::MenuBarRule::new()
                .states(WidgetState::DISABLED)
                .bar(
                    native_theme::PartPatch::new().fill(native_theme::Paint::Solid(
                        native_theme::Color::new(0.8, 0.1, 0.1, 1.0),
                    )),
                ),
        ),
    );
    let bar_fill = fill(
        &r.menu_bar.bar(WidgetState::DISABLED),
        "menu_bar.bar(DISABLED)",
    );
    assert_ne!(
        bar_fill,
        fill(&r.menu_bar.bar(WidgetState::NONE), "menu_bar.bar(NONE)"),
        "the disabled fill is told from the resting one"
    );
    let hovered = WidgetState::DISABLED | WidgetState::HOVER;
    let under = crate::state_fill_of(&r.menu_bar.item(hovered), "menu_bar.item");
    assert!(
        matches!(under, Ok(None)) || matches!(under, Ok(Some(c)) if c.a == 0.),
        "K222: no fill under the pointer: {under:?}"
    );
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let slot = held.clone();
    let cx = window_with_preset_resolved(
        base,
        &r,
        Box::new(move |window, cx| {
            let bar = window.use_keyed_state("bar", cx, |_, cx| {
                MenuBar::of(Vec::new(), cx)
                    .menu("File", |b| b.item(MenuItem::new("Quit")))
                    .disabled(true)
            });
            *slot.borrow_mut() = Some(bar.clone());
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
    assert_eq!(fills, 1, "menu_bar.bar(DISABLED)'s fill");
    let title = bounds(cx, "native-menu-title-0");
    cx.simulate_mouse_move(centre(title), None, Modifiers::default());
    redraw(cx);
    let painted = quads_in(cx, title)
        .iter()
        .filter(|q| {
            q.background
                .as_solid()
                .is_some_and(|c| c.a > 0. && c != bar_fill)
        })
        .count();
    assert_eq!(painted, 0, "no fill under the pointer");
    cx.simulate_click(centre(title), Modifiers::default());
    redraw(cx);
    let bar = held.borrow().clone();
    assert!(
        bar.as_ref()
            .is_some_and(|bar| cx.update(|_, cx| bar.read(cx).open_menu().is_none())),
        "a press opens no menu"
    );
    let opened = bar.is_none_or(|bar| {
        cx.update(|window, cx| {
            bar.update(cx, |bar, cx| bar.open(0, true, window, cx));
            bar.read(cx).open_menu().is_some()
        })
    });
    assert!(!opened, "MenuBar::open opens no menu on a disabled bar");
    #[cfg(feature = "gpui-fast")]
    {
        let want = crate::text_color_of(&r.menu_bar.item_label(WidgetState::DISABLED));
        assert!(
            want.is_some(),
            "kde-breeze states the disabled title's text"
        );
        let label = bounds(cx, "native-menu-title-label");
        let got: Vec<Hsla> = cx.update(|window, _| {
            let b = label.scale(window.scale_factor());
            let b = Bounds::new(b.origin, gpui::size(b.size.width, b.size.height * 1.25));
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(g, _)| b.contains(&g.center()))
                .map(|(_, c)| c)
                .collect()
        });
        assert!(
            !got.is_empty() && got.iter().all(|&c| Some(c) == want),
            "the title's text: {got:?}, want {want:?}"
        );
        app.update(|cx| cx.quit());
    }
}

/// Core rounds 89 (M1) and 90 (M2): where the Header set's colours are
/// ones the reader does not know (`OsColors::kde_header_unread`), core
/// states neither `menu_bar.item_label`'s colour at rest nor its DISABLED
/// rule. A title at rest and a disabled one then set no colour of their
/// own: each is lettered in the colour it inherits, as a plain text beside
/// the bar is, and no colour stands in. GPUI Fast only, as
/// [`a_titles_text_follows_its_fill`] is.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn an_unread_header_text_leaves_the_titles_text_unset(base: &mut TestAppContext) {
    use native_theme::{Contrast, OsColors, Scheme, SystemOverrides, Theme};
    let mut colours = OsColors::default();
    colours.kde_header_unread = [true; 2];
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colours)];
    system.scheme = Some(Scheme::Light);
    let r = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light());
    let bundled = kde();
    for state in [WidgetState::NONE, WidgetState::DISABLED] {
        assert!(
            crate::text_color_of(&r.menu_bar.item_label(state)).is_none()
                && crate::text_color_of(&bundled.menu_bar.item_label(state)).is_some(),
            "precondition: {state:?}: unstated, and stated by kde-breeze as bundled"
        );
    }
    for disabled in [false, true] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        );
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |window, cx| {
                let bar = window.use_keyed_state("bar", cx, |_, cx| {
                    MenuBar::of(Vec::new(), cx)
                        .menu("File", |b| b.item(MenuItem::new("Quit")))
                        .disabled(disabled)
                });
                div()
                    .child(bar)
                    .child(div().debug_selector(|| "plain-text".into()).child("Plain"))
                    .into_any_element()
            }),
        );
        cx.simulate_mouse_move(point(px(300.), px(300.)), None, Modifiers::default());
        redraw(cx);
        let lettered = |cx: &mut VisualTestContext, selector: &'static str| {
            let b = bounds(cx, selector);
            cx.update(|window, _| {
                let b = b.scale(window.scale_factor());
                let b = Bounds::new(b.origin, gpui::size(b.size.width, b.size.height * 1.25));
                scene_read::scene_glyphs(window)
                    .into_iter()
                    .filter(|(g, _)| b.contains(&g.center()))
                    .map(|(_, c)| c)
                    .collect::<Vec<Hsla>>()
            })
        };
        let title = lettered(cx, "native-menu-title-label");
        let plain = lettered(cx, "plain-text");
        let inherited = plain.first().copied();
        assert!(
            inherited.is_some() && plain.iter().all(|&c| Some(c) == inherited),
            "disabled {disabled}: the plain text's colour: {plain:?}"
        );
        assert!(
            !title.is_empty() && title.iter().all(|&c| Some(c) == inherited),
            "disabled {disabled}: the title's text {title:?}, not the inherited {inherited:?}"
        );
        app.update(|cx| cx.quit());
    }
}

/// kde-breeze light read with the inactive Header text unread
/// (`OsColors::kde_header_inactive_foreground_unread`): the theme resolved
/// for an active window and the one resolved for an inactive window.
fn kde_inactive_header_text_unread() -> (ResolvedTheme, ResolvedTheme) {
    use native_theme::{Contrast, OsColors, Scheme, SystemOverrides, Theme};
    let mut colours = OsColors::default();
    colours.kde_header_inactive_foreground_unread = true;
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colours)];
    system.scheme = Some(Scheme::Light);
    let theme = Theme::preset(Preset::KdeBreeze).with_system_overrides(system);
    (
        theme.resolve(&ThemeContext::light()),
        theme.resolve(&ThemeContext::light().with_window_active(false)),
    )
}

/// Review gpui 37g S2: `menu_bar_title_unmapped` names the title colours a
/// theme leaves unstated, at rest and disabled: none under kde-breeze as
/// bundled, in either scheme and window state; both where the Header text
/// is unread (`OsColors::kde_header_unread`); in an inactive window whose
/// inactive Header text is unread (core round 90 S2), both of the theme
/// resolved for it and none of the active one's.
#[test]
fn menu_bar_title_unmapped_names_the_unstated_title_colours() {
    use native_theme::{Contrast, OsColors, Scheme, SystemOverrides, Theme};
    let homes = |r: &ResolvedTheme| {
        crate::widgets::menu_bar_title_unmapped(r)
            .iter()
            .map(crate::Unmapped::home)
            .collect::<Vec<_>>()
    };
    let both = [
        "menu_bar.item_label(NONE).color",
        "menu_bar.item_label(DISABLED).color",
    ];
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for active in [true, false] {
            let r = preset_resolved(Preset::KdeBreeze, &ctx.clone().with_window_active(active));
            assert!(homes(&r).is_empty(), "{:?}, active {active}", ctx.scheme);
        }
    }
    let mut colours = OsColors::default();
    colours.kde_header_unread = [true; 2];
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colours)];
    system.scheme = Some(Scheme::Light);
    let unread = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light());
    assert_eq!(homes(&unread), both, "the Header text unread");
    let (r, inactive) = kde_inactive_header_text_unread();
    assert!(homes(&r).is_empty(), "the active window's");
    assert_eq!(homes(&inactive), both, "the inactive window's");
}

/// Round 37h, known item (a) of round 37g: a bar given the theme resolved
/// for an inactive window (`MenuBar::inactive`) letters its titles at rest
/// from that theme while the window is not the active one, and from the
/// installed theme while it is. Where that theme states the title's colour
/// (here patched to one no theme states) the title takes it; where it
/// leaves it unstated (the inactive Header text unread, core round 90 S2)
/// the title takes the colour it inherits, as a plain text beside the bar
/// does, the active one's not standing in, and `menu_bar_title_unmapped`
/// names it. GPUI Fast only, as [`an_unread_header_text_leaves_the_titles_text_unset`]
/// is.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn an_inactive_windows_titles_take_the_inactive_theme(base: &mut TestAppContext) {
    let (mut r, unread) = kde_inactive_header_text_unread();
    // The installed title's colour one the window's text is not, so that
    // neither stands for the other.
    r.apply_patch(
        &native_theme::ThemePatch::new().menu_bar(
            native_theme::MenuBarRule::new()
                .states(WidgetState::NONE)
                .item_label(
                    native_theme::TextPatch::new().color(native_theme::Color::rgb(0.1, 0.2, 0.9)),
                ),
        ),
    );
    let active = crate::text_color_of(&r.menu_bar.item_label(WidgetState::NONE));
    assert!(
        active.is_some()
            && crate::text_color_of(&unread.menu_bar.item_label(WidgetState::NONE)).is_none(),
        "precondition: the active title's colour stated, the inactive one's not"
    );
    let red = native_theme::Color::rgb(0.9, 0.1, 0.1);
    let mut patched = unread.clone();
    patched.apply_patch(&native_theme::ThemePatch::new().menu_bar(
        native_theme::MenuBarRule::new().item_label(native_theme::TextPatch::new().color(red)),
    ));
    let red = crate::text_color_of(&patched.menu_bar.item_label(WidgetState::NONE));
    assert!(
        red.is_some() && red != active,
        "precondition: the patched inactive colour {red:?}"
    );
    for (inactive, want) in [(patched, red), (unread, None)] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        );
        let inactive = Rc::new(inactive);
        let given = inactive.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |window, cx| {
                let given = given.clone();
                let bar = window.use_keyed_state("bar", cx, |_, cx| {
                    MenuBar::of(Vec::new(), cx)
                        .menu("File", |b| b.item(MenuItem::new("Quit")))
                        .inactive(given)
                });
                div()
                    .child(bar)
                    .child(div().debug_selector(|| "plain-text".into()).child("Plain"))
                    .into_any_element()
            }),
        );
        let lettered = |cx: &mut VisualTestContext, selector: &'static str| {
            let b = bounds(cx, selector);
            cx.update(|window, _| {
                let b = b.scale(window.scale_factor());
                let b = Bounds::new(b.origin, gpui::size(b.size.width, b.size.height * 1.25));
                scene_read::scene_glyphs(window)
                    .into_iter()
                    .filter(|(g, _)| b.contains(&g.center()))
                    .map(|(_, c)| c)
                    .collect::<Vec<Hsla>>()
            })
        };
        cx.update(|window, _| window.activate_window());
        cx.simulate_mouse_move(point(px(300.), px(300.)), None, Modifiers::default());
        redraw(cx);
        let title = lettered(cx, "native-menu-title-label");
        assert!(
            !title.is_empty() && title.iter().all(|&c| Some(c) == active),
            "an active window: the title's text {title:?}, not the installed {active:?}"
        );
        cx.deactivate_window();
        cx.simulate_mouse_move(point(px(300.), px(300.)), None, Modifiers::default());
        redraw(cx);
        let title = lettered(cx, "native-menu-title-label");
        let plain = lettered(cx, "plain-text");
        let inherited = plain.first().copied();
        let want = want.or(inherited);
        assert!(
            want.is_some() && want != active,
            "precondition: the inactive window's colour {want:?} is not the active one's"
        );
        assert!(
            !title.is_empty() && title.iter().all(|&c| Some(c) == want),
            "an inactive window: the title's text {title:?}, not {want:?}"
        );
        let reported = crate::widgets::menu_bar_title_unmapped(&inactive)
            .iter()
            .any(|u| u.home() == "menu_bar.item_label(NONE).color");
        assert_eq!(
            reported,
            crate::text_color_of(&inactive.menu_bar.item_label(WidgetState::NONE)).is_none(),
            "the rest colour reported where unstated"
        );
        app.update(|cx| cx.quit());
    }
}

/// A bar draws `menu_bar.bar`'s fill once, and none where its row draws it;
/// here kde-breeze with the bar's fill stated as the tools area's, since
/// kde-breeze itself states it as none (§16.4, K950, K968), and then the
/// bar paints nothing over its own box.
#[gpui::test]
fn an_unfilled_bar_draws_no_fill(cx: &mut TestAppContext) {
    use native_theme::{MenuBarRule, Paint, PartPatch, ThemePatch, WindowState};
    let mut r = kde();
    assert_eq!(
        r.menu_bar.bar(WidgetState::NONE).fill,
        Paint::None,
        "precondition: kde-breeze states the bar's fill as none"
    );
    let none = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|window, cx| {
            let bar = window.use_keyed_state("bar", cx, |_, cx| {
                MenuBar::of(Vec::new(), cx).menu("File", |b| b)
            });
            div().child(bar).into_any_element()
        }),
    );
    redraw(none);
    let bar = bounds(none, "native-menu-bar");
    let own = none.update(|window, _| {
        let bar = bar.scale(window.scale_factor());
        scene_quads(window)
            .iter()
            .filter(|q| q.bounds == bar && !q.background.is_transparent())
            .count()
    });
    assert_eq!(own, 0, "a fill stated as none paints nothing");
    r.apply_patch(
        &ThemePatch::new().menu_bar(
            MenuBarRule::new()
                .bar(PartPatch::new().fill(r.window.tools_area(WindowState::default()).fill)),
        ),
    );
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

/// A bar draws `menu_bar.bar`'s line along its whole width, outside its
/// titles: under adwaita 1 px on its bottom row, the titles 26 high in a bar
/// of 27 (gnome-black-box.md GN-48); and none, nor its room, where its row
/// draws it.
#[gpui::test]
fn the_bar_draws_its_line_below_its_titles(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let mut r = preset_resolved(Preset::Adwaita, &ctx);
        let part = r.menu_bar.bar(WidgetState::NONE);
        let Ok([None, None, Some((line, width)), None]) =
            crate::widgets::stroke_sides_of(&part, "menu_bar.bar(NONE)")
        else {
            panic!("precondition: adwaita states the bar's line below alone");
        };
        assert_eq!(width, 1.0, "precondition");
        // GN-48's label, 18 high, whatever the font's own line.
        r.typography.line_height_multiplier = 18.0 / r.menu.item_label(WidgetState::NONE).size_px;
        for (unfilled, below) in [(false, 1.0), (true, 0.0)] {
            let mut app = cx.clone();
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(move |window, cx| {
                    let bar = window.use_keyed_state("bar", cx, |_, cx| {
                        let bar = MenuBar::of(Vec::new(), cx).menu("File", |b| b);
                        if unfilled { bar.unfilled() } else { bar }
                    });
                    div().w(px(300.)).child(bar).into_any_element()
                }),
            );
            redraw(cx);
            let (bar, title) = (
                bounds(cx, "native-menu-bar"),
                bounds(cx, "native-menu-title-0"),
            );
            assert_eq!(title.size.height, px(26.));
            assert_eq!(bar.size, gpui::size(px(300.), px(26. + below)));
            let foot = Bounds::new(
                gpui::point(bar.left(), title.bottom()),
                gpui::size(bar.size.width, px(1.)),
            );
            let drawn = cx.update(|window, _| {
                let foot = foot.scale(window.scale_factor());
                scene_quads(window)
                    .iter()
                    .filter(|q| q.bounds == foot && q.background.as_solid() == Some(line))
                    .count()
            });
            assert_eq!(drawn, usize::from(!unfilled), "unfilled {unfilled}");
        }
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

/// A bar of File, View with no rows, and Help, beside the anchor.
fn empty_title_stage(
    cx: &mut TestAppContext,
) -> (&mut VisualTestContext, Entity<MenuBar>, FocusHandle) {
    bar_stage_of(cx, |bar| {
        bar.menu("File", |b| b.item(MenuItem::new("Quit")))
            .menu("View", |b| b)
            .menu("Help", |b| b.item(MenuItem::new("About")))
    })
}

/// Probe QW (KQ-W-1 to KQ-W-4), nothing focused before: on the idle bar
/// (after Left from File's click-opened menu to Help's, and Escape) a
/// further Escape does nothing, the bar keeping the focus with nothing lit;
/// Left, Right, Down and Return go on to the window round the bar, opening
/// and lighting nothing; Alt pressed and released alone lights nothing.
/// The bar still holds the focus after them: View lit by a click takes
/// Right.
#[gpui::test]
fn the_idle_bar_passes_its_keys_on(cx: &mut TestAppContext) {
    let r = kde();
    let open_fill = fill(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item(OPEN)");
    let heard: Rc<RefCell<Vec<String>>> = Rc::default();
    let log = heard.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown = held.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let log = log.clone();
            div()
                .size_full()
                .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                    log.borrow_mut().push(event.keystroke.key.clone());
                })
                .child(div().children(shown.borrow().clone()))
                .into_any_element()
        }),
    );
    let bar = cx.update(|_, cx| {
        cx.new(|cx| {
            MenuBar::of(Vec::new(), cx)
                .menu("File", |b| b.item(MenuItem::new("Quit")))
                .menu("View", |b| b)
                .menu("Help", |b| b.item(MenuItem::new("About")))
        })
    });
    *held.borrow_mut() = Some(bar.clone());
    renew(cx);
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
    let (file, view) = (
        bounds(cx, "native-menu-title-0"),
        bounds(cx, "native-menu-title-1"),
    );
    let open =
        |cx: &mut VisualTestContext| bar.read_with(cx, |b, _| b.open_menu().map(|(ix, _)| ix));
    let click = |cx: &mut VisualTestContext, at: Bounds<Pixels>| {
        cx.simulate_mouse_move(centre(at), None, Modifiers::default());
        cx.simulate_click(centre(at), Modifiers::default());
        cx.simulate_mouse_move(off_the_bar(), None, Modifiers::default());
        redraw(cx);
    };
    let idle = |cx: &mut VisualTestContext, what: &str| {
        assert_eq!(open(cx), None, "{what}: a menu opened");
        assert!(!filled(cx, view, open_fill), "{what}: View lit");
        let focused = cx.update(|window, cx| window.focused(cx).is_some());
        assert!(focused, "{what}: the bar let the focus go");
    };
    click(cx, file);
    key(cx, "left");
    assert_eq!(open(cx), Some(2), "Left to Help's menu");
    key(cx, "escape");
    idle(cx, "Escape");
    heard.borrow_mut().clear();
    key(cx, "escape");
    idle(cx, "KQ-W-1: a further Escape");
    for k in ["left", "right", "down", "enter"] {
        heard.borrow_mut().clear();
        key(cx, k);
        idle(cx, k);
        assert_eq!(
            *heard.borrow(),
            vec![k.to_string()],
            "KQ-W-2, KQ-W-3: {k} did not go on"
        );
    }
    cx.simulate_modifiers_change(Modifiers {
        alt: true,
        ..Modifiers::default()
    });
    redraw(cx);
    cx.simulate_modifiers_change(Modifiers::default());
    redraw(cx);
    idle(cx, "KQ-W-4: Alt alone");
    click(cx, view);
    key(cx, "right");
    assert_eq!(
        open(cx),
        Some(2),
        "Right from the clicked View: the bar lost the focus"
    );
}

/// Where the pointer rests off the bar, and a press there falls on the
/// window's body.
fn off_the_bar() -> gpui::Point<Pixels> {
    gpui::point(px(300.), px(300.))
}

/// Probe Q13 (K555, K556): a click on a title whose menu has no rows opens
/// nothing and lights the title in `menu_bar.item(OPEN)`'s fill, as a
/// title whose menu is open; the focus stays where it was. It stays lit:
/// 10 s on, after a second click on it, a press on the window's body, the
/// pointer gone, and Escape that reaches the focused element, not the bar.
/// The pointer onto another title opens its menu without a click; Escape
/// then closes it and leaves the bar at rest, the focus handed back. A bar
/// disabled lets the lit title go.
#[gpui::test]
fn an_empty_title_lights_at_a_click_and_stays_lit(cx: &mut TestAppContext) {
    let r = kde();
    let open_fill = fill(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item(OPEN)");
    let (cx, bar, anchor) = empty_title_stage(cx);
    let opened =
        |cx: &mut VisualTestContext| bar.read_with(cx, |b, _| b.open_menu().map(|(ix, _)| ix));
    let view = bounds(cx, "native-menu-title-1");
    let lit = |cx: &mut VisualTestContext, what: &str| {
        cx.simulate_mouse_move(off_the_bar(), None, Modifiers::default());
        redraw(cx);
        assert_eq!(opened(cx), None, "{what}: a menu opened");
        assert!(filled(cx, view, open_fill), "{what}: View is not lit");
    };
    cx.simulate_mouse_move(centre(view), None, Modifiers::default());
    cx.simulate_click(centre(view), Modifiers::default());
    lit(cx, "the click");
    let held = anchor.clone();
    cx.update(|window, _| assert!(held.is_focused(window), "the click took the focus"));
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(10));
    lit(cx, "10 s on");
    cx.simulate_click(centre(view), Modifiers::default());
    lit(cx, "a second click");
    cx.simulate_click(off_the_bar(), Modifiers::default());
    lit(cx, "a press on the body");
    activate_key(cx, "escape");
    lit(cx, "Escape to the focused element");

    let (file, help) = (
        bounds(cx, "native-menu-title-0"),
        bounds(cx, "native-menu-title-2"),
    );
    cx.simulate_mouse_move(centre(help), None, Modifiers::default());
    redraw(cx);
    assert_eq!(opened(cx), Some(2), "the pointer onto Help did not open it");
    assert!(!filled(cx, view, open_fill), "View is still lit");
    cx.simulate_mouse_move(centre(file), None, Modifiers::default());
    redraw(cx);
    assert_eq!(opened(cx), Some(0), "the pointer onto File did not open it");
    cx.simulate_mouse_move(off_the_bar(), None, Modifiers::default());
    activate_key(cx, "escape");
    redraw(cx);
    assert_eq!(opened(cx), None, "Escape left File open");
    assert!(
        !filled(cx, file, open_fill) && !filled(cx, view, open_fill),
        "the bar is not at rest after Escape"
    );
    cx.update(|window, _| assert!(anchor.is_focused(window), "the focus was not handed back"));

    cx.simulate_click(centre(view), Modifiers::default());
    lit(cx, "a click again");
    cx.update(|window, cx| {
        bar.update(cx, |bar, cx| {
            bar.set_disabled(true, window, cx);
            bar.set_disabled(false, window, cx);
        });
    });
    redraw(cx);
    assert!(!filled(cx, view, open_fill), "a disabled bar left View lit");
}

/// Probe Q13 (K557) and probe Q14 (K568): with File's menu open, the
/// pointer onto View, whose menu has no rows, closes File's menu at once
/// and lights View; onto Help opens Help's menu, back onto View closes it
/// again. A press on the body or on View changes nothing. With nothing
/// focused before File opened, the bar holds the focus and Escape leaves
/// it at rest, the focus still on the bar; with an element focused, the
/// focus goes back to it, which keeps Escape, and View stays lit after two.
#[gpui::test]
fn a_menu_closes_as_the_pointer_reaches_an_empty_title(cx: &mut TestAppContext) {
    let r = kde();
    let open_fill = fill(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item(OPEN)");
    for focused in [false, true] {
        let mut app = cx.clone();
        let (cx, bar, anchor) = empty_title_stage(&mut app);
        if !focused {
            cx.update(|window, cx| window.blur(cx));
        }
        let opened =
            |cx: &mut VisualTestContext| bar.read_with(cx, |b, _| b.open_menu().map(|(ix, _)| ix));
        let (file, view, help) = (
            bounds(cx, "native-menu-title-0"),
            bounds(cx, "native-menu-title-1"),
            bounds(cx, "native-menu-title-2"),
        );
        cx.simulate_mouse_move(centre(file), None, Modifiers::default());
        cx.simulate_click(centre(file), Modifiers::default());
        redraw(cx);
        assert_eq!(opened(cx), Some(0), "{focused}: a click did not open File");
        let onto_view = |cx: &mut VisualTestContext, what: &str| {
            cx.simulate_mouse_move(centre(view), None, Modifiers::default());
            redraw(cx);
            assert_eq!(opened(cx), None, "{focused}, {what}: the menu stayed open");
            assert!(
                filled(cx, view, open_fill),
                "{focused}, {what}: View is not lit"
            );
        };
        onto_view(cx, "from File");
        let held = anchor.clone();
        cx.update(|window, cx| {
            assert_eq!(
                held.is_focused(window),
                focused,
                "the focus is not where it was before File opened"
            );
            assert!(
                window.focused(cx).is_some(),
                "nothing holds the focus with View lit"
            );
        });
        cx.simulate_mouse_move(centre(help), None, Modifiers::default());
        redraw(cx);
        assert_eq!(
            opened(cx),
            Some(2),
            "{focused}: the pointer onto Help did not open it"
        );
        onto_view(cx, "from Help");
        for (at, what) in [
            (off_the_bar(), "a press on the body"),
            (centre(view), "a press on View"),
        ] {
            cx.simulate_click(at, Modifiers::default());
            cx.simulate_mouse_move(off_the_bar(), None, Modifiers::default());
            redraw(cx);
            assert_eq!(opened(cx), None, "{focused}, {what}: a menu opened");
            assert!(
                filled(cx, view, open_fill),
                "{focused}, {what}: View is not lit"
            );
        }
        if focused {
            activate_key(cx, "escape");
            activate_key(cx, "escape");
            redraw(cx);
            assert!(filled(cx, view, open_fill), "two Escapes to the field");
            cx.update(|window, _| assert!(anchor.is_focused(window), "the field lost the focus"));
        } else {
            activate_key(cx, "escape");
            redraw(cx);
            assert!(!filled(cx, view, open_fill), "Escape left View lit");
        }
    }
}

/// Probe Q14 (K568): View lit by the pointer from File's open menu with
/// nothing focused before, the bar has the keys: Left opens File's menu and
/// Right Help's, each with its first row highlighted, a second Left or
/// Right the next menu round the bar; Up, Down, Enter and Space do nothing.
/// With an element focused before, no key reaches the bar. A title lit by a
/// click takes no key, with nothing focused too (K567). Right to left Left
/// and Right swap, as the titles' order does: Right goes to the title right
/// of it on the screen (K630, from a click-opened menu; from a hover-lit
/// title not measured right to left).
#[gpui::test]
fn the_keys_on_a_lit_empty_title(cx: &mut TestAppContext) {
    let r = kde();
    let open_fill = fill(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item(OPEN)");
    let do_nothing = ["up", "down", "enter", "space", "left", "right", "escape"];
    // (how View is lit, whether an element had the focus, the keys, then
    // the menus opened in turn, or none where View stays lit; right to
    // left).
    type Case<'a> = (&'a str, bool, &'a [&'a str], &'a [usize], bool);
    let cases: [Case; 8] = [
        ("hover", false, &["left", "left"], &[0, 2], false),
        ("hover", false, &["right", "right"], &[2, 0], false),
        ("hover", false, &["right", "right"], &[0, 2], true),
        ("hover", false, &["left", "left"], &[2, 0], true),
        (
            "hover",
            false,
            &["up", "down", "enter", "space"],
            &[],
            false,
        ),
        ("hover", true, &do_nothing, &[], false),
        ("click", false, &do_nothing, &[], false),
        ("click", true, &do_nothing, &[], false),
    ];
    for (how, focused, keys, menus, rtl) in cases {
        let mut app = cx.clone();
        set_direction(&mut app, rtl);
        let (cx, bar, _) = empty_title_stage(&mut app);
        if !focused {
            cx.update(|window, cx| window.blur(cx));
        }
        let (file, view) = (
            bounds(cx, "native-menu-title-0"),
            bounds(cx, "native-menu-title-1"),
        );
        if how == "hover" {
            cx.simulate_mouse_move(centre(file), None, Modifiers::default());
            cx.simulate_click(centre(file), Modifiers::default());
            cx.simulate_mouse_move(centre(view), None, Modifiers::default());
        } else {
            cx.simulate_mouse_move(centre(view), None, Modifiers::default());
            cx.simulate_click(centre(view), Modifiers::default());
        }
        cx.simulate_mouse_move(off_the_bar(), None, Modifiers::default());
        redraw(cx);
        assert!(
            filled(cx, view, open_fill),
            "{how}, {focused}: View is not lit"
        );
        let open = |cx: &mut VisualTestContext| {
            bar.read_with(cx, |b, cx| {
                b.open_menu()
                    .map(|(ix, menu)| (ix, menu.read(cx).highlighted()))
            })
        };
        let mut opened = Vec::new();
        for key in keys {
            activate_key(cx, key);
            redraw(cx);
            if let Some((ix, highlighted)) = open(cx) {
                assert_eq!(
                    highlighted,
                    Some(0),
                    "{how}, {focused}, {key}: the first row is not highlighted"
                );
                opened.push(ix);
            }
        }
        assert_eq!(
            opened, menus,
            "{how}, {focused}, {keys:?}, right to left {rtl}"
        );
        if menus.is_empty() {
            assert!(
                filled(cx, view, open_fill),
                "{how}, {focused}, {keys:?}: View is not lit"
            );
        }
    }
}

/// K634 to K636, nothing
/// focused before, left to right and right to left: after Left from File's
/// click-opened menu to Help's, Escape closes it, nothing lit, and the bar
/// keeps the focus idle: Left, Right, Down and Enter open nothing. View lit
/// by a click then takes the keys: Down and Enter do nothing, Right and
/// Left open the menu after and before it with its first row highlighted
/// (Right the title right of it on the screen, K630), Escape lets View
/// go. Two clicks on File with the bar focused open and close its menu, and
/// the bar keeps the focus: a click on View then takes Right again.
#[gpui::test]
fn with_the_bar_focused_a_clicked_empty_title_takes_the_keys(cx: &mut TestAppContext) {
    let r = kde();
    let open_fill = fill(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item(OPEN)");
    for rtl in [false, true] {
        let mut app = cx.clone();
        set_direction(&mut app, rtl);
        let (cx, bar, _) = empty_title_stage(&mut app);
        cx.update(|window, cx| window.blur(cx));
        let (file, view) = (
            bounds(cx, "native-menu-title-0"),
            bounds(cx, "native-menu-title-1"),
        );
        let open = |cx: &mut VisualTestContext| {
            bar.read_with(cx, |b, cx| {
                b.open_menu()
                    .map(|(ix, menu)| (ix, menu.read(cx).highlighted()))
            })
        };
        let click = |cx: &mut VisualTestContext, at: Bounds<Pixels>| {
            cx.simulate_mouse_move(centre(at), None, Modifiers::default());
            cx.simulate_click(centre(at), Modifiers::default());
            cx.simulate_mouse_move(off_the_bar(), None, Modifiers::default());
            redraw(cx);
        };
        let key = |cx: &mut VisualTestContext, key: &str| {
            activate_key(cx, key);
            redraw(cx);
        };
        click(cx, file);
        assert_eq!(open(cx), Some((0, None)), "{rtl}: File's menu by a click");
        key(cx, mirrored("left", rtl));
        assert_eq!(open(cx), Some((2, Some(0))), "{rtl}: Left to Help's menu");
        key(cx, "escape");
        assert_eq!(open(cx), None, "{rtl}: Escape left a menu open");
        for k in ["left", "right", "down", "enter"] {
            key(cx, k);
            assert_eq!(open(cx), None, "{rtl}, {k} on the idle bar: a menu opened");
            assert!(!filled(cx, view, open_fill), "{rtl}, {k}: View lit");
        }
        for (step, want) in [("right", 2), ("left", 0)] {
            click(cx, view);
            assert!(filled(cx, view, open_fill), "{rtl}: the click lit no View");
            for k in ["down", "enter"] {
                key(cx, k);
                assert_eq!(open(cx), None, "{rtl}, {k} on the lit View: a menu opened");
            }
            key(cx, mirrored(step, rtl));
            assert_eq!(
                open(cx),
                Some((want, Some(0))),
                "{rtl}, {step} from the clicked View"
            );
            key(cx, "escape");
        }
        click(cx, view);
        key(cx, "escape");
        assert!(!filled(cx, view, open_fill), "{rtl}: Escape left View lit");
        click(cx, file);
        click(cx, file);
        assert_eq!(open(cx), None, "{rtl}: the second click left File open");
        click(cx, view);
        key(cx, mirrored("right", rtl));
        assert_eq!(
            open(cx),
            Some((2, Some(0))),
            "{rtl}: after two clicks on File the bar lost the focus"
        );
    }
}

/// A press of `button` at `at`, and its release.
fn press(cx: &mut VisualTestContext, at: gpui::Point<Pixels>, button: MouseButton) {
    cx.simulate_mouse_down(at, button, Modifiers::default());
    cx.simulate_mouse_up(at, button, Modifiers::default());
    redraw(cx);
}

/// Probe Q15 (K570 to K572): a title lit by a click, its menu with no
/// rows, stays lit with the pointer on the bar's empty part, after a right
/// press there too; a left press there lets it go, the focus where it was.
/// With Help's menu open from the lit title, the pointer on the empty part
/// leaves it open, a right press there too; a left press closes it and
/// leaves the bar at rest.
#[gpui::test]
fn the_bars_empty_part_as_kdes(cx: &mut TestAppContext) {
    let r = kde();
    let open_fill = fill(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item(OPEN)");
    let (cx, bar, anchor) = empty_title_stage(cx);
    let opened =
        |cx: &mut VisualTestContext| bar.read_with(cx, |b, _| b.open_menu().map(|(ix, _)| ix));
    let (view, help) = (
        bounds(cx, "native-menu-title-1"),
        bounds(cx, "native-menu-title-2"),
    );
    let whole = bounds(cx, "native-menu-bar");
    let empty = gpui::point((help.right() + whole.right()) / 2., centre(view).y);
    assert!(
        whole.contains(&empty),
        "the bar {whole:?} does not hold {empty:?}"
    );
    cx.simulate_mouse_move(centre(view), None, Modifiers::default());
    cx.simulate_click(centre(view), Modifiers::default());
    cx.simulate_mouse_move(empty, None, Modifiers::default());
    redraw(cx);
    assert!(filled(cx, view, open_fill), "the pointer on the empty part");
    press(cx, empty, MouseButton::Right);
    assert!(
        filled(cx, view, open_fill),
        "a right press on the empty part"
    );
    press(cx, empty, MouseButton::Left);
    assert!(!filled(cx, view, open_fill), "a left press left View lit");
    assert_eq!(opened(cx), None, "a left press opened a menu");
    cx.update(|window, _| assert!(anchor.is_focused(window), "the focus moved"));

    cx.simulate_mouse_move(centre(view), None, Modifiers::default());
    cx.simulate_click(centre(view), Modifiers::default());
    cx.simulate_mouse_move(centre(help), None, Modifiers::default());
    redraw(cx);
    assert_eq!(opened(cx), Some(2), "the pointer onto Help");
    cx.simulate_mouse_move(empty, None, Modifiers::default());
    redraw(cx);
    assert_eq!(
        opened(cx),
        Some(2),
        "Help on the pointer's way to the empty part"
    );
    press(cx, empty, MouseButton::Right);
    assert_eq!(opened(cx), Some(2), "a right press on the empty part");
    press(cx, empty, MouseButton::Left);
    assert_eq!(opened(cx), None, "a left press left Help open");
    assert!(
        !filled(cx, view, open_fill) && !filled(cx, help, open_fill),
        "the bar is not at rest"
    );
}

/// Sets the reading direction, right to left where `rtl`.
fn set_direction(cx: &mut TestAppContext, rtl: bool) {
    let direction = if rtl {
        gpui_base::LayoutDirection::Rtl
    } else {
        gpui_base::LayoutDirection::Ltr
    };
    cx.update(|cx| direction.set_global(cx));
}

/// `key` as it reads right to left where `rtl`: Left and Right swapped.
fn mirrored(key: &'static str, rtl: bool) -> &'static str {
    match key {
        "left" if rtl => "right",
        "right" if rtl => "left",
        key => key,
    }
}

/// Probe Q15 (K575): in File's menu opened by a click, with nothing
/// focused before, Right lights View, whose menu has no rows, with nothing
/// open; Right again opens Help's menu, its first row highlighted, and
/// Right again File's, wrapping; Left goes round the other way, View lit in
/// its turn. Right to left the two keys swap, as the titles' order does
/// (K630: Right to the title right of it on the
/// screen, wrapping, the empty one lit in its turn).
#[gpui::test]
fn the_arrows_walk_the_titles_and_light_the_empty_one(cx: &mut TestAppContext) {
    let r = kde();
    let open_fill = fill(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item(OPEN)");
    let cases = [false, true].map(|rtl| {
        [
            ("right", [None, Some(2), Some(0)]),
            ("left", [Some(2), None, Some(0)]),
        ]
        .map(|(key, steps)| (rtl, mirrored(key, rtl), steps))
    });
    for (rtl, keys, steps) in cases.into_iter().flatten() {
        let mut app = cx.clone();
        set_direction(&mut app, rtl);
        let (cx, bar, _) = empty_title_stage(&mut app);
        cx.update(|window, cx| window.blur(cx));
        let (file, view) = (
            bounds(cx, "native-menu-title-0"),
            bounds(cx, "native-menu-title-1"),
        );
        cx.simulate_mouse_move(centre(file), None, Modifiers::default());
        cx.simulate_click(centre(file), Modifiers::default());
        redraw(cx);
        for (n, step) in steps.into_iter().enumerate() {
            activate_key(cx, keys);
            redraw(cx);
            let open = bar.read_with(cx, |b, cx| {
                b.open_menu()
                    .map(|(ix, menu)| (ix, menu.read(cx).highlighted()))
            });
            let what = format!("right to left {rtl}, {keys} {}", n + 1);
            assert_eq!(open.map(|(ix, _)| ix), step, "{what}: the menu open");
            match open {
                Some((_, highlighted)) => {
                    assert_eq!(highlighted, Some(0), "{what}: the first row")
                }
                None => assert!(filled(cx, view, open_fill), "{what}: View lit"),
            }
        }
    }
}

/// Probe Q15 (K574, K576, K577): in a menu that does not scroll,
/// Page Down and Page Up with no row highlighted do nothing, with one they
/// go to the last and the first enabled row; Space on the submenu's row
/// does nothing, Enter opens the submenu with its first row highlighted,
/// and Left then closes it alone.
#[gpui::test]
fn the_page_keys_and_enter_in_a_short_menu(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    let menu = open(cx, &stage, rows(stage.pinged.clone()));
    let lit = |cx: &mut VisualTestContext| {
        redraw(cx);
        menu.read_with(cx, |m, _| m.highlighted())
    };
    activate_key(cx, "pagedown");
    assert_eq!(lit(cx), None, "Page Down with none highlighted");
    activate_key(cx, "pageup");
    assert_eq!(lit(cx), None, "Page Up with none highlighted");
    activate_key(cx, "down");
    activate_key(cx, "pagedown");
    assert_eq!(lit(cx), Some(MORE), "Page Down to the last row");
    activate_key(cx, "pageup");
    assert_eq!(lit(cx), Some(OPEN), "Page Up to the first row");
    activate_key(cx, "end");
    activate_key(cx, "space");
    redraw(cx);
    assert!(
        menu.read_with(cx, |m, _| m.submenu().is_none()),
        "Space opened the submenu"
    );
    activate_key(cx, "enter");
    redraw(cx);
    let child = menu.read_with(cx, |m, _| m.submenu().cloned());
    let Some(child) = child else {
        panic!("Enter did not open the submenu");
    };
    assert_eq!(child.read_with(cx, |m, _| m.highlighted()), Some(0));
    activate_key(cx, "left");
    redraw(cx);
    assert!(
        menu.read_with(cx, |m, _| m.submenu().is_none()),
        "Left left the submenu open"
    );
    assert_eq!(lit(cx), Some(MORE), "Left closed more than the submenu");
}

/// A page with a context menu on it, a submenu in the menu, and how often
/// the page under them is clicked.
fn page_with_a_context_menu(clicks: Rc<Cell<usize>>) -> Build {
    use gpui::StatefulInteractiveElement as _;
    Box::new(move |_, _| {
        let clicks = clicks.clone();
        div()
            .id("page")
            .debug_selector(|| "page".into())
            .size(px(400.))
            .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
            .native_context_menu(|b| {
                b.item(MenuItem::new("Cut"))
                    .submenu("More", |b| b.item(MenuItem::new("Deep")))
            })
            .into_any_element()
    })
}

/// The context menu of [`page_with_a_context_menu`] opened at 60, 60 with
/// its submenu, both faded in, and the bounds of the two panels.
fn opened_with_its_submenu(cx: &mut VisualTestContext) -> [Bounds<Pixels>; 2] {
    let at = gpui::point(px(60.), px(60.));
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Right, Modifiers::default());
    faded_in(cx);
    activate_key(cx, "end");
    activate_key(cx, "right");
    faded_in(cx);
    let (Some(menu), Some(submenu)) = (panel(cx, 0), panel(cx, 1)) else {
        panic!("the menu and its submenu are not both open");
    };
    [menu, submenu]
}

/// The alpha of the panel's fill at `b`; `None` where nothing is drawn.
fn shown_at(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Option<f32> {
    super::overlay::fill_on(cx, b).map(|fill| fill.a)
}

/// G15: a closed menu vanishes over `menu.exit_transition`, 600 ms ease-out
/// quart (K59), its submenus with it as they were drawn last: half way its
/// opacity is 1 - (1 - 0.5^4) = 0.0625. As KWin fades the picture of a
/// window already closed, it takes no input: what lies under it is pressed,
/// the focus is back at once, and a screen reader hears of no menu.
#[gpui::test]
fn a_closed_menu_vanishes_and_takes_no_input(cx: &mut TestAppContext) {
    let r = kde();
    let chosen = fill(&r.menu.item(WidgetState::HOVER), "menu.item(HOVER)");
    let clicks = Rc::new(Cell::new(0));
    let cx = window_with_preset_resolved(cx, &r, page_with_a_context_menu(clicks.clone()));
    cx.simulate_accessibility_activation();
    let panels = opened_with_its_submenu(cx);
    for b in panels {
        assert_eq!(shown_at(cx, b), Some(1.0), "a whole panel");
    }
    let more = row(cx, 0, 1);

    activate_key(cx, "enter");
    redraw(cx);
    assert!(
        panel(cx, 0).is_none() && panel(cx, 1).is_none(),
        "a row chosen left a menu open"
    );
    assert!(nodes(cx, "Menu").is_empty() && nodes(cx, "MenuItem").is_empty());
    assert!(
        filled(cx, more, chosen),
        "the submenu's row lost its highlight on the way out"
    );
    super::overlay::later(cx, 300);
    for b in panels {
        let half = shown_at(cx, b);
        assert!(
            half.is_some_and(|a| (a - 0.0625).abs() < 0.002),
            "half way out: {half:?}"
        );
    }
    let on_a_row = more.center();
    cx.simulate_click(on_a_row, Modifiers::default());
    assert_eq!(clicks.get(), 1, "the vanishing menu took the press");
    super::overlay::later(cx, 300);
    super::overlay::later(cx, 1);
    for b in panels {
        assert_eq!(shown_at(cx, b), None, "gone after 600 ms");
    }
}

/// A menu higher than the window hears nothing on its way out either: the
/// wheel and a press on its scroll bar go to what lies under it, and no row
/// takes the pointer.
#[gpui::test]
fn a_vanishing_menu_does_not_scroll(cx: &mut TestAppContext) {
    let r = kde();
    let under = gpui::ScrollHandle::new();
    let (tracked, clicks) = (under.clone(), Rc::new(Cell::new(0)));
    let count = clicks.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            use gpui::StatefulInteractiveElement as _;
            let count = count.clone();
            let page = div()
                .id("page")
                .h(px(3000.))
                .on_click(move |_, _, _| count.set(count.get() + 1))
                .native_context_menu(|b| {
                    (0..80).fold(b, |b, row| b.item(MenuItem::new(format!("Row {row}"))))
                });
            let area = div().id("area").size(px(700.)).overflow_y_scroll();
            area.track_scroll(&tracked).child(page).into_any_element()
        }),
    );
    let at = gpui::point(px(60.), px(60.));
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Right, Modifiers::default());
    faded_in(cx);
    activate_key(cx, "down");
    redraw(cx);
    let (Some(menu), first, next) = (panel(cx, 0), row(cx, 0, 0), row(cx, 0, 1)) else {
        panic!("the menu is not open");
    };
    activate_key(cx, "escape");
    redraw(cx);
    super::overlay::later(cx, 100);
    assert!(shown_at(cx, menu).is_some(), "precondition: on its way out");
    let highlit = |cx: &mut VisualTestContext, b| shown_at(cx, b).is_some();
    assert!(highlit(cx, first), "precondition: its current row");
    let on = gpui::point(next.left() + px(20.), next.center().y);
    cx.simulate_mouse_move(on, None, Modifiers::default());
    redraw(cx);
    assert!(!highlit(cx, next), "a row took the pointer");
    notch(cx, on);
    assert!(highlit(cx, first), "the wheel scrolled the menu");
    assert!(under.offset().y < px(0.), "the wheel did not go through");
    let bar = gpui::point(menu.right() - px(6.), menu.center().y);
    cx.simulate_click(bar, Modifiers::default());
    redraw(cx);
    assert_eq!(clicks.get(), 1, "the scroll bar took the press");
    assert!(highlit(cx, first), "the press scrolled the menu");
}

/// A menu closed while a press holds its scroll bar's handle lets go of it:
/// the pointer moving on with the button down scrolls nothing. Under a
/// theme without `menu.interaction` `QMenu`, whose menu has gpui-component's
/// scroll bar (a `QMenu` has none, kde-more.md K1005).
#[gpui::test]
fn a_menu_closed_during_a_drag_of_its_scroll_bar_ends_the_drag(cx: &mut TestAppContext) {
    let cx = window_with_preset_resolved(
        cx,
        &kde_without_qmenu(),
        Box::new(|_, _| {
            div()
                .id("page")
                .size(px(700.))
                .native_context_menu(|b| {
                    (0..80).fold(b, |b, row| b.item(MenuItem::new(format!("Row {row}"))))
                })
                .into_any_element()
        }),
    );
    let at = gpui::point(px(60.), px(60.));
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Right, Modifiers::default());
    faded_in(cx);
    let left = Some(gpui::MouseButton::Left);
    let thumb = "native-scroll-bar-vertical-thumb";
    let on = bounds(cx, thumb).center();
    let first = row(cx, 0, 0);
    cx.simulate_mouse_move(on, None, Modifiers::default());
    cx.simulate_mouse_down(on, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    cx.simulate_mouse_move(
        on + gpui::point(px(0.), px(10.)),
        left,
        Modifiers::default(),
    );
    redraw(cx);
    assert!(
        row(cx, 0, 0).top() < first.top(),
        "precondition: the held handle scrolls the open menu"
    );
    cx.simulate_mouse_move(on, left, Modifiers::default());
    redraw(cx);
    let (Some(menu), held) = (panel(cx, 0), bounds(cx, thumb)) else {
        panic!("the menu is not open");
    };
    activate_key(cx, "escape");
    redraw(cx);
    super::overlay::later(cx, 100);
    assert!(shown_at(cx, menu).is_some(), "precondition: on its way out");
    cx.simulate_mouse_move(
        on + gpui::point(px(0.), px(60.)),
        left,
        Modifiers::default(),
    );
    redraw(cx);
    assert_eq!(
        cx.debug_bounds(thumb),
        Some(held),
        "the held handle scrolled the closed menu"
    );
}

/// G15: a menu bar's menu left for its neighbour vanishes while the
/// neighbour appears.
#[gpui::test]
fn a_bars_menu_vanishes_as_the_next_one_appears(cx: &mut TestAppContext) {
    let (cx, bar, _) = bar_stage(cx);
    cx.update(|window, cx| bar.update(cx, |bar, cx| bar.open(0, true, window, cx)));
    faded_in(cx);
    let Some(file) = panel(cx, 0) else {
        panic!("File is not open");
    };
    activate_key(cx, "right");
    redraw(cx);
    super::overlay::later(cx, 300);
    let Some(view) = panel(cx, 0) else {
        panic!("View is not open");
    };
    assert_ne!(view.origin, file.origin, "precondition: two places");
    assert_eq!(shown_at(cx, view), Some(1.0), "View has appeared");
    let half = shown_at(cx, file);
    assert!(
        half.is_some_and(|a| (a - 0.0625).abs() < 0.002),
        "File half way out: {half:?}"
    );
    super::overlay::later(cx, 301);
    super::overlay::later(cx, 1);
    assert_eq!(shown_at(cx, file), None, "File is gone");
    assert_eq!(shown_at(cx, view), Some(1.0), "View stays");
}

/// G15: a menu closed while it still appears goes on from the opacity it
/// had reached.
#[gpui::test]
fn a_menu_closed_on_its_way_in_turns_round(cx: &mut TestAppContext) {
    let r = kde();
    let cx = window_with_preset_resolved(cx, &r, page_with_a_context_menu(Rc::default()));
    let at = gpui::point(px(60.), px(60.));
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::default());
    redraw(cx);
    super::overlay::later(cx, 75);
    let Some(b) = panel(cx, 0) else {
        panic!("the menu is not open");
    };
    let in_way = shown_at(cx, b);
    assert!(
        in_way.is_some_and(|a| (a - 0.5).abs() < 0.02),
        "half way in, 75 of 150 ms: {in_way:?}"
    );
    activate_key(cx, "escape");
    redraw(cx);
    let turned = shown_at(cx, b);
    assert!(
        turned.is_some_and(|a| (a - 0.5).abs() < 0.02),
        "where it stood: {turned:?}"
    );
}

/// G15: at once where the theme states no exit, where it lasts 0 ms, and
/// where the application asks for less motion.
#[gpui::test]
fn a_menu_without_an_exit_is_gone_at_once(base: &mut TestAppContext) {
    for (what, exit_ms, reduced) in [
        ("unstated", None, false),
        ("0 ms", Some(0), false),
        ("reduced", Some(600), true),
    ] {
        let mut r = kde();
        r.menu.exit_transition = match (exit_ms, r.menu.exit_transition) {
            (Some(ms), Some(mut exit)) => {
                exit.duration_ms = ms;
                Some(exit)
            }
            _ => None,
        };
        assert_eq!(r.menu.exit_transition.map(|t| t.duration_ms), exit_ms);
        // A host of its own for each theme.
        let mut cx = base.new_app();
        let cx = window_with_preset_resolved(&mut cx, &r, page_with_a_context_menu(Rc::default()));
        let panels = opened_with_its_submenu(cx);
        cx.update(|_, cx| cx.set_reduce_motion(reduced));
        activate_key(cx, "escape");
        activate_key(cx, "escape");
        redraw(cx);
        for b in panels {
            assert_eq!(shown_at(cx, b), None, "{what}: still drawn");
        }
    }
}

/// The rows chosen, by name.
type Chosen = Rc<RefCell<Vec<&'static str>>>;

/// Probe M's and Q17's bar, read with mnemonics: `&File` (`&New`, `&Open`,
/// `&Close`, `&Recent` with `&One` and `&Two`), `&Edit` (`&Undo`, `&Delete`
/// disabled, `D&uplicate`, which marks u, and `&Duplicate`), `&View`
/// (`&Save`, `&Settings`, `&Zoom`), `&Help` (`&About`); each row chosen
/// logged in `chosen`.
fn mnemonic_bar(chosen: &Chosen) -> impl FnOnce(MenuBar) -> MenuBar + use<> {
    let chosen = chosen.clone();
    move |bar| {
        let row = move |label: &'static str, name: &'static str| {
            let chosen = chosen.clone();
            MenuItem::new(label).on_click(move |_, _| chosen.borrow_mut().push(name))
        };
        let (file, edit, view, help) = (row.clone(), row.clone(), row.clone(), row);
        bar.menu("&File", move |b| {
            let sub = file.clone();
            b.item(file("&New", "New"))
                .item(file("&Open", "Open"))
                .item(file("&Close", "Close"))
                .submenu("&Recent", move |b| {
                    b.item(sub("&One", "One")).item(sub("&Two", "Two"))
                })
        })
        .menu("&Edit", move |b| {
            b.item(edit("&Undo", "Undo"))
                .item(edit("&Delete", "Delete").disabled(true))
                .item(edit("D&uplicate", "Uplicate"))
                .item(edit("&Duplicate", "Duplicate"))
        })
        .menu("&View", move |b| {
            b.item(view("&Save", "Save"))
                .item(view("&Settings", "Settings"))
                .item(view("&Zoom", "Zoom"))
        })
        .menu("&Help", move |b| b.item(help("&About", "About")))
        .mnemonics()
    }
}

/// The bar's open menu, its highlighted row, and its open submenu's.
type Opened = Option<(usize, Option<usize>, Option<Option<usize>>)>;

/// What `bar` holds open.
fn opened(cx: &mut VisualTestContext, bar: &Entity<MenuBar>) -> Opened {
    bar.read_with(cx, |b, cx| {
        b.open_menu().map(|(ix, menu)| {
            let menu = menu.read(cx);
            let sub = menu.submenu().map(|sub| sub.read(cx).highlighted());
            (ix, menu.highlighted(), sub)
        })
    })
}

/// A key pressed and the window drawn again.
fn key(cx: &mut VisualTestContext, key: &str) {
    activate_key(cx, key);
    redraw(cx);
}

/// K171, K590, K603, K605: on a closed bar read with mnemonics, under
/// `kde-breeze`, Alt and a title's letter opens its menu with its first row
/// highlighted, the focus on the window's element; the letter alone, Alt
/// with a letter no title marks and Alt and Shift with a title's letter open
/// nothing. Two titles sharing a letter open in turn, wrapping.
#[gpui::test]
fn alt_and_a_titles_letter_opens_its_menu(base: &mut TestAppContext) {
    let mut app = base.new_app();
    let (cx, bar, anchor) = bar_stage_of(&mut app, mnemonic_bar(&Chosen::default()));
    for (keys, want) in [
        ("alt-e", Some((1, Some(0), None))),
        ("alt-v", Some((2, Some(0), None))),
        ("e", None),
        ("alt-x", None),
        ("alt-shift-f", None),
    ] {
        key(cx, keys);
        assert_eq!(opened(cx, &bar), want, "{keys}");
        key(cx, "escape");
        assert_eq!(opened(cx, &bar), None, "{keys}: Escape");
        let focus = anchor.clone();
        cx.update(|window, _| assert!(focus.is_focused(window), "{keys}: the focus"));
    }
    let mut app = base.new_app();
    let (cx, bar, _) = bar_stage_of(&mut app, |bar| {
        bar.menu("&File", |b| b.item(MenuItem::new("&New")))
            .menu("F&ormat", |b| b.item(MenuItem::new("&Bold")))
            .menu("&Fill", |b| b.item(MenuItem::new("&Red")))
            .mnemonics()
    });
    for want in [0, 2, 0] {
        key(cx, "alt-f");
        assert_eq!(opened(cx, &bar).map(|(ix, ..)| ix), Some(want), "K605");
        key(cx, "escape");
    }
}

/// K605, core's `last` per letter: titles sharing a letter open in turn
/// though another letter's title opened between them, and the turn goes on
/// in a new window of the same process.
#[gpui::test]
fn the_titles_turn_is_kept_per_letter_and_in_a_new_window(cx: &mut TestAppContext) {
    let titles = |bar: MenuBar| {
        bar.menu("&File", |b| b.item(MenuItem::new("&New")))
            .menu("F&ormat", |b| b.item(MenuItem::new("&Bold")))
            .menu("&Fill", |b| b.item(MenuItem::new("&Red")))
            .menu("&Edit", |b| b.item(MenuItem::new("&Undo")))
            .mnemonics()
    };
    {
        let (cx, bar, _) = bar_stage_of(cx, titles);
        for (k, want) in [("alt-f", 0), ("alt-e", 3), ("alt-f", 2)] {
            key(cx, k);
            assert_eq!(opened(cx, &bar).map(|(ix, ..)| ix), Some(want), "{k}");
            key(cx, "escape");
        }
    }
    let (cx, bar, _) = bar_stage_of(cx, titles);
    key(cx, "alt-f");
    assert_eq!(
        opened(cx, &bar).map(|(ix, ..)| ix),
        Some(0),
        "K605: the new window's Alt+F after Fill"
    );
    key(cx, "escape");
    key(cx, "alt-f");
    assert_eq!(
        opened(cx, &bar).map(|(ix, ..)| ix),
        Some(2),
        "K605: the new window's second Alt+F"
    );
}

/// K643: a context menu read with mnemonics takes the window's bar titles
/// as a bar's menu does: Alt and a title's letter does nothing in it, opens
/// no bar menu under it (a popup has the focus) and reaches nothing round
/// it; the menu stays open and takes its own row's letter.
#[gpui::test]
fn a_context_menu_keeps_a_titles_letter(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let log = chosen.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown = held.clone();
    let page: Build = Box::new(move |_, _| {
        let (paste, bubbled) = (log.clone(), log.clone());
        div()
            .size_full()
            .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                if event.keystroke.key == "f" {
                    bubbled.borrow_mut().push("bubbled");
                }
            })
            .child(div().children(shown.borrow().clone()))
            .child(
                div()
                    .id("page")
                    .size(px(180.))
                    .native_context_menu(move |b| {
                        let paste = paste.clone();
                        b.item(MenuItem::new("&Paste").on_click(move |_, _| {
                            paste.borrow_mut().push("Paste");
                        }))
                        .mnemonics()
                    }),
            )
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &kde(), page);
    let bar = cx
        .update(|_, cx| cx.new(|cx| mnemonic_bar(&Chosen::default())(MenuBar::of(Vec::new(), cx))));
    *held.borrow_mut() = Some(bar.clone());
    repaint(cx);
    let at = gpui::point(px(60.), px(120.));
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    faded_in(cx);
    key(cx, "alt-f");
    assert_eq!(opened(cx, &bar), None, "Alt+F opened File");
    assert!(chosen.borrow().is_empty(), "Alt+F: {:?}", chosen.borrow());
    key(cx, "p");
    assert_eq!(*chosen.borrow(), vec!["Paste"], "the context menu closed");
}

/// K591, K606: a menu opened by a click, with no entry active, takes its
/// entries' letters as one opened by the keys: two entries sharing s
/// become active in turn from the first, nothing run, and o, which one
/// entry marks, runs it and closes the menu.
#[gpui::test]
fn a_clicked_menu_takes_its_entries_letters(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let log = chosen.clone();
    let (cx, bar, _) = bar_stage_of(cx, move |bar| {
        bar.menu("&File", move |b| {
            let row = |label: &'static str, name: &'static str| {
                let log = log.clone();
                MenuItem::new(label).on_click(move |_, _| log.borrow_mut().push(name))
            };
            b.item(row("&Save", "Save"))
                .item(row("&Settings", "Settings"))
                .item(row("&Open", "Open"))
        })
        .mnemonics()
    });
    let title = centre(bounds(cx, "native-menu-title-0"));
    cx.simulate_click(title, Modifiers::default());
    faded_in(cx);
    assert_eq!(opened(cx, &bar), Some((0, None, None)), "the click");
    key(cx, "s");
    assert_eq!(opened(cx, &bar), Some((0, Some(0), None)), "K606: s");
    key(cx, "s");
    assert_eq!(opened(cx, &bar), Some((0, Some(1), None)), "K606: s again");
    assert!(
        chosen.borrow().is_empty(),
        "K606: s ran {:?}",
        chosen.borrow()
    );
    key(cx, "o");
    assert_eq!(*chosen.borrow(), vec!["Open"], "K591: o");
    assert_eq!(opened(cx, &bar), None, "K591: the menu after o");
}

/// K604, K645: the character a key types is the one read, not the key's
/// name: on a Cyrillic layout gpui names the key of ф "a" and gives "ф" as
/// what it types (`keystroke_from_xkb`), and Alt with it opens `&Файл`,
/// not `&Archive`; in the open menu ф runs `&файл`, not `&Add`.
#[gpui::test]
fn the_typed_character_is_the_letter_read(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let log = chosen.clone();
    let (cx, bar, _) = bar_stage_of(cx, move |bar| {
        bar.menu("&Archive", |b| b.item(MenuItem::new("&Pack")))
            .menu("&Файл", move |b| {
                let (add, file) = (log.clone(), log.clone());
                b.item(MenuItem::new("&Add").on_click(move |_, _| add.borrow_mut().push("Add")))
                    .item(
                        MenuItem::new("&файл").on_click(move |_, _| file.borrow_mut().push("файл")),
                    )
            })
            .mnemonics()
    });
    key(cx, "alt-a->ф");
    assert_eq!(opened(cx, &bar), Some((1, Some(0), None)), "K604: Alt+ф");
    key(cx, "a->ф");
    assert_eq!(*chosen.borrow(), vec!["файл"], "K645: ф in the menu");
    assert_eq!(opened(cx, &bar), None, "the menu after ф");
}

/// K643, K682: a context menu takes the bar's titles' letters before the
/// application's bindings: gpui hands a key to a binding before any
/// element's listener, so Alt and a title's letter bound to an action does
/// not reach it while a context menu has the focus, nor with the menus
/// closed, where it opens the title's menu. A bar menu's submenu passes it
/// on as a plain press that fires no shortcut, nothing opening or closing
/// (K580, K605, K682, K694): no binding takes it. Alt with a letter
/// nothing marks, which core leaves unmeasured, goes on to the binding.
#[gpui::test]
fn an_open_menu_keeps_a_titles_letter_from_the_bindings(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let bindings = ["alt-f", "alt-e", "alt-q"]
            .map(|key| gpui::KeyBinding::load(key, Box::new(Ping), None, false, None, cx));
        let Ok(bindings) = bindings.into_iter().collect::<Result<Vec<_>, _>>() else {
            panic!("the keys do not parse");
        };
        cx.bind_keys(bindings);
    });
    let pinged = Rc::new(Cell::new(0_usize));
    let heard = pinged.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown = held.clone();
    let page: Build = Box::new(move |_, _| {
        let heard = heard.clone();
        div()
            .size_full()
            .on_action(move |_: &Ping, _, _| heard.set(heard.get() + 1))
            .child(div().children(shown.borrow().clone()))
            .child(
                div()
                    .id("page")
                    .size(px(180.))
                    .native_context_menu(|b| b.item(MenuItem::new("&Paste")).mnemonics()),
            )
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &kde(), page);
    let bar = cx
        .update(|_, cx| cx.new(|cx| mnemonic_bar(&Chosen::default())(MenuBar::of(Vec::new(), cx))));
    *held.borrow_mut() = Some(bar.clone());
    repaint(cx);
    let at = gpui::point(px(60.), px(120.));
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    faded_in(cx);
    for press in ["alt-f", "alt-e"] {
        key(cx, press);
        assert_eq!(pinged.get(), 0, "K643: {press} in the context menu");
        assert_eq!(opened(cx, &bar), None, "K643: {press} opened a bar menu");
    }
    key(cx, "escape");
    faded_in(cx);
    key(cx, "alt-f");
    assert_eq!(pinged.get(), 0, "Alt+F with the menus closed");
    assert_eq!(opened(cx, &bar), Some((0, Some(0), None)), "Alt+F");
    key(cx, "r");
    assert_eq!(opened(cx, &bar), Some((0, Some(3), Some(Some(0)))), "r");
    for press in ["alt-f", "alt-e"] {
        key(cx, press);
        assert_eq!(
            pinged.get(),
            0,
            "K694: {press} in the submenu fired a shortcut"
        );
        assert_eq!(
            opened(cx, &bar),
            Some((0, Some(3), Some(Some(0)))),
            "K642: the menus after {press}"
        );
    }
    // Alt with a letter nothing marks: core leaves it unmeasured (`None`),
    // and the key goes on as before.
    key(cx, "alt-q");
    assert_eq!(pinged.get(), 1, "Alt+Q, which nothing marks");
}

/// Review 25 S3, K699: two bindings of the window on Alt+F, no control
/// marking f (`&Other` beside them) and no bar, are two shortcuts on one
/// key, a tie of their own, each press ambiguous to one of them: neither
/// ever runs.
#[gpui::test]
fn two_bindings_on_one_letter_never_run(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let load = |action: Box<dyn gpui::Action>, cx: &mut App| {
            let Ok(binding) = gpui::KeyBinding::load("alt-f", action, None, false, None, cx) else {
                panic!("the key does not parse");
            };
            binding
        };
        let bindings = [load(Box::new(Ping), cx), load(Box::new(Pong), cx)];
        cx.bind_keys(bindings);
    });
    let ran: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let heard = ran.clone();
    let anchor = cx.update(|cx| cx.focus_handle());
    let focus = anchor.clone();
    let page: Build = Box::new(move |_, _| {
        let (ping, pong) = (heard.clone(), heard.clone());
        div()
            .size_full()
            .on_action(move |_: &Ping, _, _| ping.borrow_mut().push("Ping"))
            .on_action(move |_: &Pong, _, _| pong.borrow_mut().push("Pong"))
            .child(div().id("anchor").track_focus(&focus).size(px(10.)))
            .child(Button::new("other").label("&Other").mnemonics())
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &kde(), page);
    cx.update(|window, cx| anchor.focus(window, cx));
    redraw(cx);
    for _ in 0..4 {
        key(cx, "alt-f");
    }
    assert_eq!(*ran.borrow(), Vec::<&str>::new(), "K699: a shortcut ran");
    assert!(
        cx.update(|window, _| anchor.is_focused(window)),
        "K699: the focus moved"
    );
}

/// A bar the application keeps but no longer draws takes no Alt and
/// letter, which goes on to the window's binding, as a hidden `QMenuBar`'s
/// shortcuts do not fire (K688); drawn again, it takes it at once, the
/// letter's turns starting again: the binding, the window's own shortcut,
/// first, told the key is ambiguous, then File (K691, K692). Of two bars
/// kept, the one drawn takes the keys, whichever was drawn first. A
/// disabled bar takes none either, the letter going on (K690); enabled
/// again, the turns start again.
#[gpui::test]
fn a_bar_not_drawn_takes_no_letter(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let Ok(binding) = gpui::KeyBinding::load("alt-f", Box::new(Ping), None, false, None, cx)
        else {
            panic!("the key does not parse");
        };
        cx.bind_keys([binding]);
    });
    let pinged = Rc::new(Cell::new(0_usize));
    let heard = pinged.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown = held.clone();
    let anchor = cx.update(|cx| cx.focus_handle());
    let focus = anchor.clone();
    let page: Build = Box::new(move |_, _| {
        let heard = heard.clone();
        div()
            .size_full()
            .on_action(move |_: &Ping, _, _| heard.set(heard.get() + 1))
            .child(div().children(shown.borrow().clone()))
            .child(div().id("anchor").track_focus(&focus).size(px(10.)))
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &kde(), page);
    cx.update(|window, cx| anchor.focus(window, cx));
    let make = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            cx.new(|cx| mnemonic_bar(&Chosen::default())(MenuBar::of(Vec::new(), cx)))
        })
    };
    let (first, second) = (make(cx), make(cx));
    *held.borrow_mut() = Some(first.clone());
    repaint(cx);
    *held.borrow_mut() = None;
    repaint(cx);
    key(cx, "alt-f");
    assert_eq!(opened(cx, &first), None, "the bar not drawn opened File");
    assert_eq!(pinged.get(), 1, "K688: Alt+F did not go on to the window");
    // Drawn again, the turns start again: the shortcut's first, told the
    // key is ambiguous, then File's (K691, K692).
    let tie = |bar: &Entity<MenuBar>, pings: usize, what: &str, cx: &mut VisualTestContext| {
        key(cx, "alt-f");
        assert_eq!(
            opened(cx, bar),
            None,
            "K691: {what}: File before the shortcut"
        );
        assert_eq!(
            pinged.get(),
            pings,
            "K691: {what}: an ambiguous shortcut ran"
        );
        key(cx, "alt-f");
        assert_eq!(
            opened(cx, bar),
            Some((0, Some(0), None)),
            "{what}: File's turn"
        );
        key(cx, "escape");
        faded_in(cx);
    };
    *held.borrow_mut() = Some(first.clone());
    repaint(cx);
    tie(&first, 1, "K692: drawn again", cx);
    *held.borrow_mut() = Some(second.clone());
    repaint(cx);
    tie(&second, 1, "the second bar drawn", cx);
    assert_eq!(opened(cx, &first), None, "the first bar, no longer drawn");
    second.update_in(cx, |bar, window, cx| bar.set_disabled(true, window, cx));
    redraw(cx);
    key(cx, "alt-f");
    assert_eq!(
        opened(cx, &second),
        None,
        "K690: the disabled bar opened File"
    );
    assert_eq!(pinged.get(), 2, "K690: Alt+F did not go on past it");
    second.update_in(cx, |bar, window, cx| bar.set_disabled(false, window, cx));
    redraw(cx);
    tie(&second, 2, "K692: enabled again", cx);
}

/// K580, K682, K694: with a text field focused and a bar's menu opened
/// from it by Alt+F, a letter no entry marks and Alt with another title's
/// letter go on as plain presses: nothing is typed into the field, the
/// window's shortcut on Alt+E does not fire, and File's menu stays open;
/// once the menu is closed the field has the focus again and a letter
/// types into it.
#[gpui::test]
fn a_key_a_bars_menu_passes_on_reaches_no_shortcut_and_no_field(cx: &mut TestAppContext) {
    use gpui_component::input::{Input, InputState};
    cx.update(|cx| {
        let Ok(binding) = gpui::KeyBinding::load("alt-e", Box::new(Ping), None, false, None, cx)
        else {
            panic!("the key does not parse");
        };
        cx.bind_keys([binding]);
    });
    let pinged = Rc::new(Cell::new(0_usize));
    let heard = pinged.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let field: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
    let (shown, typed) = (held.clone(), field.clone());
    let page: Build = Box::new(move |_, _| {
        let heard = heard.clone();
        div()
            .size_full()
            .on_action(move |_: &Ping, _, _| heard.set(heard.get() + 1))
            .child(div().children(shown.borrow().clone()))
            .children(
                typed
                    .borrow()
                    .as_ref()
                    .map(|text| TextField::input(text, Input::new(text))),
            )
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &kde(), page);
    let bar = cx
        .update(|_, cx| cx.new(|cx| mnemonic_bar(&Chosen::default())(MenuBar::of(Vec::new(), cx))));
    let text = cx.update(|window, cx| cx.new(|cx| InputState::new(window, cx)));
    *held.borrow_mut() = Some(bar.clone());
    *field.borrow_mut() = Some(text.clone());
    redraw(cx);
    let into = text.clone();
    cx.update(|window, cx| into.read(cx).focus_handle(cx).focus(window, cx));
    redraw(cx);
    let value = |cx: &mut VisualTestContext| text.read_with(cx, |t, _| t.value().to_string());
    key(cx, "alt-f");
    faded_in(cx);
    assert_eq!(opened(cx, &bar), Some((0, Some(0), None)), "Alt+F");
    cx.simulate_keystrokes("x");
    redraw(cx);
    assert_eq!(value(cx), "", "K580: x typed into the field");
    assert_eq!(
        opened(cx, &bar),
        Some((0, Some(0), None)),
        "the menu after x"
    );
    cx.simulate_keystrokes("alt-e");
    redraw(cx);
    assert_eq!(pinged.get(), 0, "K694: Alt+E fired the window's shortcut");
    assert_eq!(value(cx), "", "K682: Alt+E typed into the field");
    assert_eq!(opened(cx, &bar), Some((0, Some(0), None)), "K682: the menu");
    key(cx, "escape");
    faded_in(cx);
    assert_eq!(opened(cx, &bar), None, "Escape");
    cx.simulate_keystrokes("x");
    redraw(cx);
    assert_eq!(value(cx), "x", "the field, focused again, takes a letter");
}

/// K653, K654: Alt and the letter of a title whose menu holds no entries
/// lights it as a click does, opens no menu and leaves the focus where it
/// was; Alt and the letter again leaves it lit. Sharing its letter with a
/// title that has entries, it takes its turn: Edit opens, then, after
/// Escape, Empty is lit, then Edit opens again.
#[gpui::test]
fn alt_and_an_empty_titles_letter_lights_it(base: &mut TestAppContext) {
    let r = kde();
    let open_fill = fill(&r.menu_bar.item(WidgetState::OPEN), "menu_bar.item(OPEN)");
    let mut app = base.new_app();
    let (cx, bar, anchor) = bar_stage_of(&mut app, |bar| {
        bar.menu("&File", |b| b.item(MenuItem::new("&New")))
            .menu("&Empty", |b| b)
            .menu("&Help", |b| b.item(MenuItem::new("&About")))
            .mnemonics()
    });
    let empty = bounds(cx, "native-menu-title-1");
    let lit = |cx: &mut VisualTestContext, what: &str| {
        assert_eq!(opened(cx, &bar), None, "{what}: a menu opened");
        assert!(filled(cx, empty, open_fill), "{what}: Empty is not lit");
        let focus = anchor.clone();
        cx.update(|window, _| assert!(focus.is_focused(window), "{what}: the focus moved"));
    };
    key(cx, "alt-e");
    lit(cx, "K653: Alt+E");
    key(cx, "alt-e");
    lit(cx, "K653: Alt+E again");
    key(cx, "alt-h");
    assert_eq!(opened(cx, &bar), Some((2, Some(0), None)), "K653: Alt+H");
    key(cx, "escape");
    cx.simulate_click(centre(empty), Modifiers::default());
    lit(cx, "K610 (6): the click");
    key(cx, "alt-h");
    assert_eq!(
        opened(cx, &bar),
        Some((2, Some(0), None)),
        "K610 (6): Alt+H from a clicked empty title"
    );

    let mut app = base.new_app();
    let (cx, bar, _) = bar_stage_of(&mut app, |bar| {
        bar.menu("&Edit", |b| b.item(MenuItem::new("&Undo")))
            .menu("&Empty", |b| b)
            .mnemonics()
    });
    let empty = bounds(cx, "native-menu-title-1");
    for press in 0..2 {
        key(cx, "alt-e");
        assert_eq!(opened(cx, &bar), Some((0, Some(0), None)), "K654: {press}");
        // Alt+E with Edit's menu open does nothing and moves no turn.
        key(cx, "alt-e");
        assert_eq!(
            opened(cx, &bar),
            Some((0, Some(0), None)),
            "K654: {press}: Alt+E in Edit's menu"
        );
        key(cx, "escape");
        key(cx, "alt-e");
        assert_eq!(opened(cx, &bar), None, "K654: {press}: a menu opened");
        assert!(
            filled(cx, empty, open_fill),
            "K654: {press}: Empty is not lit"
        );
    }
}

/// K642, K685, K687: a letter in an open submenu is the submenu's alone.
/// One it marks nowhere goes on past the menus (K580, K608), and the parent
/// menu's row marking it is not triggered: nothing is chosen and both menus
/// stay open. Two of its rows sharing a letter, the highlighted one not
/// among them, the first of them from the top becomes active, then the
/// next, nothing chosen.
#[gpui::test]
fn a_letter_the_submenu_leaves_does_not_reach_its_parent(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let log = chosen.clone();
    let (cx, bar, _) = bar_stage_of(cx, move |bar| {
        bar.menu("&File", move |b| {
            let (one, two, three) = (log.clone(), log.clone(), log.clone());
            b.item(MenuItem::new("&Settings").on_click(move |_, _| {
                one.borrow_mut().push("Settings");
            }))
            .item(MenuItem::new("&Export").on_click(move |_, _| {
                three.borrow_mut().push("Export");
            }))
            .submenu("&Recent", move |b| {
                let (save, send) = (two.clone(), two.clone());
                b.item(MenuItem::new("&Save").on_click(move |_, _| {
                    save.borrow_mut().push("Save");
                }))
                .item(MenuItem::new("&Send").on_click(move |_, _| {
                    send.borrow_mut().push("Send");
                }))
                .item(MenuItem::new("&Other"))
            })
        })
        .mnemonics()
    });
    key(cx, "alt-f");
    key(cx, "r");
    assert_eq!(opened(cx, &bar), Some((0, Some(2), Some(Some(0)))), "r");
    key(cx, "down");
    key(cx, "down");
    assert_eq!(opened(cx, &bar), Some((0, Some(2), Some(Some(2)))), "Other");
    key(cx, "e");
    assert_eq!(
        opened(cx, &bar),
        Some((0, Some(2), Some(Some(2)))),
        "the menus after e"
    );
    assert!(chosen.borrow().is_empty(), "e chose {:?}", chosen.borrow());
    key(cx, "s");
    assert_eq!(
        opened(cx, &bar),
        Some((0, Some(2), Some(Some(0)))),
        "K685: s from Other"
    );
    key(cx, "s");
    assert_eq!(
        opened(cx, &bar),
        Some((0, Some(2), Some(Some(1)))),
        "K687: s from Save"
    );
    assert!(chosen.borrow().is_empty(), "s chose {:?}", chosen.borrow());
}

/// Core's `MnemonicItem::has_submenu`: an entry whose submenu holds no rows
/// is triggered by its letter as one without a submenu, and every menu
/// closes; no empty submenu opens.
#[gpui::test]
fn an_entry_with_an_empty_submenu_is_triggered_by_its_letter(cx: &mut TestAppContext) {
    let (cx, bar, _) = bar_stage_of(cx, |bar| {
        bar.menu("&File", |b| {
            b.item(MenuItem::new("&New")).submenu("&Recent", |b| b)
        })
        .mnemonics()
    });
    key(cx, "alt-f");
    assert_eq!(opened(cx, &bar), Some((0, Some(0), None)), "Alt+F");
    key(cx, "r");
    assert_eq!(opened(cx, &bar), None, "r");
}

/// AltGr is no mnemonic key with the letter on its key: under X11 and
/// Wayland it holds no Alt (xkb's Mod1 stays off, gpui_platform_linux
/// 0.3.0 `modifiers_from_xkb`) and its key types its own character, which
/// is the one read; under Windows it arrives as Control with Alt, which no
/// probe measured as a mnemonic key. Neither opens the title marking the
/// key's letter, nor triggers, in an open menu, the row marking it.
#[gpui::test]
fn altgr_and_a_marked_letters_key_is_no_mnemonic(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let (cx, bar, _) = bar_stage_of(cx, mnemonic_bar(&chosen));
    let altgr = |cx: &mut VisualTestContext, letter: &str, typed: &str, windows: bool| {
        let modifiers = if windows {
            Modifiers {
                control: true,
                alt: true,
                ..Modifiers::default()
            }
        } else {
            Modifiers::default()
        };
        let keystroke = gpui::Keystroke {
            modifiers,
            key: letter.into(),
            key_char: Some(typed.into()),
        };
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: windows,
        });
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        redraw(cx);
    };
    for windows in [false, true] {
        altgr(cx, "e", "€", windows);
        assert_eq!(opened(cx, &bar), None, "windows {windows}: Edit opened");
        key(cx, "alt-f");
        altgr(cx, "n", "}", windows);
        assert_eq!(
            opened(cx, &bar),
            Some((0, Some(0), None)),
            "windows {windows}: the menu"
        );
        assert!(chosen.borrow().is_empty(), "windows {windows}: New chosen");
        key(cx, "escape");
    }
}

/// K580, K591, K603, K606, K607, K608: in a menu Alt+letter opened, a
/// letter triggers the row that marks it and closes every menu, whichever
/// row is highlighted, Shift and Alt with it too; a submenu's row opens its
/// submenu with the first row highlighted, nothing triggered, and its
/// letters are then the submenu's; a letter no row marks, another title's,
/// and Alt with another title's do nothing, the menu open; a disabled row's
/// letter does not count; rows sharing a letter are highlighted in turn
/// from the highlighted one among them, wrapping, nothing triggered (from
/// a row that does not share it, core answers not measured).
#[gpui::test]
fn a_letter_in_an_open_menu_triggers_its_row(cx: &mut TestAppContext) {
    let chosen = Chosen::default();
    let (cx, bar, _) = bar_stage_of(cx, mnemonic_bar(&chosen));
    let log = |cx: &mut VisualTestContext| {
        redraw(cx);
        std::mem::take(&mut *chosen.borrow_mut())
    };
    key(cx, "alt-f");
    for k in ["x", "h", "alt-h", "e"] {
        key(cx, k);
        assert_eq!(opened(cx, &bar), Some((0, Some(0), None)), "{k}");
        assert!(log(cx).is_empty(), "{k}");
    }
    key(cx, "down");
    key(cx, "n");
    assert_eq!(
        (opened(cx, &bar), log(cx)),
        (None, vec!["New"]),
        "n from Open"
    );
    for (k, row) in [("shift-o", "Open"), ("alt-c", "Close")] {
        key(cx, "alt-f");
        key(cx, k);
        assert_eq!((opened(cx, &bar), log(cx)), (None, vec![row]), "{k}");
    }
    key(cx, "alt-f");
    key(cx, "r");
    assert_eq!(opened(cx, &bar), Some((0, Some(3), Some(Some(0)))), "r");
    assert!(log(cx).is_empty(), "r triggered");
    key(cx, "n");
    assert_eq!(
        opened(cx, &bar),
        Some((0, Some(3), Some(Some(0)))),
        "n in Recent"
    );
    key(cx, "t");
    assert_eq!(
        (opened(cx, &bar), log(cx)),
        (None, vec!["Two"]),
        "t in Recent"
    );
    key(cx, "alt-e");
    key(cx, "d");
    assert_eq!(
        (opened(cx, &bar), log(cx)),
        (None, vec!["Duplicate"]),
        "K608"
    );
    key(cx, "alt-v");
    for want in [1, 0, 1] {
        key(cx, "s");
        assert_eq!(opened(cx, &bar), Some((2, Some(want), None)), "K606");
    }
    assert!(log(cx).is_empty(), "K606 triggered");
}

/// K593 to K595, K643 and ruling 2: the keys work under each of Breeze's
/// modes, `never` too; under a theme that states none (`adwaita`, its own
/// taken out) no key opens a menu; a context menu read with mnemonics takes
/// its rows' letters as the bar's menus do.
#[gpui::test]
fn the_keys_follow_the_themes_mnemonic_mode(base: &mut TestAppContext) {
    use native_theme::MnemonicUnderline;

    let mut adwaita = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    adwaita.typography.mnemonic_underline = None;
    let modes = [
        MnemonicUnderline::WhileAltHeld,
        MnemonicUnderline::Always,
        MnemonicUnderline::Never,
    ];
    let themes = modes
        .map(|mode| {
            let mut r = kde();
            r.typography.mnemonic_underline = Some(mode);
            (format!("{mode:?}"), r, Some((0, Some(0), None)))
        })
        .into_iter()
        .chain([("adwaita".to_string(), adwaita, None)]);
    for (what, r, want) in themes {
        let mut app = base.new_app();
        let chosen = Chosen::default();
        let (cx, bar, _) = bar_stage_under(&mut app, &r, mnemonic_bar(&chosen));
        key(cx, "alt-f");
        assert_eq!(opened(cx, &bar), want, "{what}");
        key(cx, "escape");
        let mut app = base.new_app();
        let log = chosen.clone();
        let page: Build = Box::new(move |_, _| {
            let log = log.clone();
            div()
                .id("page")
                .size(px(400.))
                .native_context_menu(move |b| {
                    let log = log.clone();
                    b.item(MenuItem::new("&Cut"))
                        .item(MenuItem::new("&Paste").on_click(move |_, _| {
                            log.borrow_mut().push("Paste");
                        }))
                        .mnemonics()
                })
                .into_any_element()
        });
        let cx = window_with_preset_resolved(&mut app, &r, page);
        let at = gpui::point(px(60.), px(60.));
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        faded_in(cx);
        key(cx, "p");
        let pasted = want.is_some().then_some("Paste");
        assert_eq!(chosen.borrow().first().copied(), pasted, "{what}: K643");
    }
}

/// Ruling 2: a label read with mnemonics shows with its marks stripped, as
/// wide as the label written without them, under a theme that states no
/// mnemonic mode too; one not read with them shows its `&`.
#[gpui::test]
fn a_title_read_with_mnemonics_shows_without_its_marks(base: &mut TestAppContext) {
    let adwaita = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    for (what, r) in [("kde", kde()), ("adwaita", adwaita)] {
        let width = |title: &'static str, read: bool| {
            let mut app = base.new_app();
            let (cx, _, _) = bar_stage_under(&mut app, &r, move |bar| {
                let bar = bar.menu(title, |b| b.item(MenuItem::new("New")));
                if read { bar.mnemonics() } else { bar }
            });
            bounds(cx, "native-menu-title-label").size.width
        };
        let plain = width("File & Co", false);
        assert_eq!(width("&File && Co", true), plain, "{what}: stripped");
        assert!(width("&File && Co", false) > plain, "{what}: as written");
    }
}

/// A page under gpui-component's `Root` holding a menu bar and an element
/// that takes the focus.
struct BarPage {
    bar: Entity<MenuBar>,
    anchor: FocusHandle,
}

impl Render for BarPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(self.bar.clone())
            .child(div().id("anchor").track_focus(&self.anchor).size(px(10.)))
    }
}

/// A page of one push button, `&Open`, read with mnemonics.
struct OpenPage {
    log: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for OpenPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        div().size_full().child(
            Button::new("open")
                .label("&Open")
                .mnemonics()
                .on_click(move |_, _, _| log.borrow_mut().push("Open")),
        )
    }
}

/// Iced review 42 M1, checked in gpui: under an open dialog the window's
/// controls join no letter's tie, as Qt's dialog is a window of its own
/// (K625, K644): `&OK` in the dialog alone takes Alt+O and is clicked, the
/// page's `&Open` under it untouched.
#[gpui::test]
fn a_dialogs_control_alone_takes_a_letter_the_page_under_it_shares(cx: &mut TestAppContext) {
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&kde(), cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let log: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let shared = log.clone();
    let handle = cx.add_window(|window, cx| {
        let page = cx.new(|_| OpenPage { log: shared });
        gpui_component::Root::new(page, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    let cx = &mut cx;
    redraw(cx);
    let ok = log.clone();
    let shown = cx.update(|window, cx| {
        crate::widgets::open_dialog(window, cx, move |dialog, _, _| {
            let ok = ok.clone();
            dialog.title("Dialog").child(
                Button::new("ok")
                    .label("&OK")
                    .mnemonics()
                    .on_click(move |_, _, _| ok.borrow_mut().push("OK")),
            )
        })
    });
    assert_eq!(shown, crate::widgets::Shown::Ours);
    cx.run_until_parked();
    redraw(cx);
    key(cx, "alt-o");
    assert_eq!(*log.borrow(), ["OK"], "K644: Alt+O");
}

/// Iced review 42 M2, checked in gpui (K692, K693): presses made while
/// the bar is disabled, `&Find` alone clicked twice, keep no turn: enabled
/// again, the next Alt+F goes to Find again, the tie's first turn, its
/// focus alone, and opens no menu; the one after opens File.
#[gpui::test]
fn presses_made_while_the_bar_is_disabled_keep_no_turn(cx: &mut TestAppContext) {
    let log: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let shared = log.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown = held.clone();
    let page: Build = Box::new(move |_, _| {
        let log = shared.clone();
        div()
            .size_full()
            .child(div().children(shown.borrow().clone()))
            .child(
                Button::new("find")
                    .label("&Find")
                    .mnemonics()
                    .on_click(move |_, _, _| log.borrow_mut().push("Find")),
            )
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &kde(), page);
    let bar = cx
        .update(|_, cx| cx.new(|cx| mnemonic_bar(&Chosen::default())(MenuBar::of(Vec::new(), cx))));
    *held.borrow_mut() = Some(bar.clone());
    redraw(cx);
    bar.update_in(cx, |bar, window, cx| bar.set_disabled(true, window, cx));
    redraw(cx);
    key(cx, "alt-f");
    key(cx, "alt-f");
    assert_eq!(*log.borrow(), ["Find", "Find"], "Find alone");
    bar.update_in(cx, |bar, window, cx| bar.set_disabled(false, window, cx));
    redraw(cx);
    key(cx, "alt-f");
    assert_eq!(opened(cx, &bar), None, "K693: Alt+F opened File");
    assert_eq!(
        *log.borrow(),
        ["Find", "Find"],
        "the tie's turn clicked Find"
    );
    key(cx, "alt-f");
    assert_eq!(
        opened(cx, &bar),
        Some((0, Some(0), None)),
        "the tie's second turn, File's"
    );
}

/// Alt and a title's letter opens nothing while a dialog is open over the
/// bar, as Qt's dialog is a window of its own that takes the keys; once it
/// is closed the letter opens the title's menu again.
#[gpui::test]
fn a_dialog_over_the_bar_keeps_its_letters(cx: &mut TestAppContext) {
    let r = kde();
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let anchor = cx.update(|cx| cx.focus_handle());
    let focus = anchor.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let keep = held.clone();
    let handle = cx.add_window(|window, cx| {
        let bar = cx.new(|cx| mnemonic_bar(&Chosen::default())(MenuBar::of(Vec::new(), cx)));
        *keep.borrow_mut() = Some(bar.clone());
        let page = cx.new(|_| BarPage { bar, anchor: focus });
        gpui_component::Root::new(page, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    let cx = &mut cx;
    cx.update(|window, cx| anchor.focus(window, cx));
    redraw(cx);
    let Some(bar) = held.borrow().clone() else {
        panic!("the page holds no bar");
    };
    let shown = cx.update(|window, cx| {
        crate::widgets::open_dialog(window, cx, |dialog, _, _| dialog.title("Dialog"))
    });
    assert_eq!(shown, crate::widgets::Shown::Ours);
    cx.run_until_parked();
    redraw(cx);
    key(cx, "alt-e");
    assert_eq!(opened(cx, &bar), None, "a menu opened under the dialog");
    key(cx, "escape");
    cx.run_until_parked();
    cx.update(|window, cx| anchor.focus(window, cx));
    key(cx, "alt-e");
    assert_eq!(
        opened(cx, &bar),
        Some((1, Some(0), None)),
        "the dialog closed"
    );
}

/// K1005: a scroller's step, from `scrollers::step` alone, on the probe's
/// geometry: 60 rows 29 high, scrollers 10 high, the panel's margin 4, so
/// a row's edge stops 6 inside the view's (`Laid::reach`); the menu 599
/// high at scale 1 (view 591) and 299 at 2 (view 291). Down, the first
/// step 24 at 1 and 5 at 2, then a row a step, the last row at the view's
/// end (Qt's End: item 0 at y -1145, scrolled 1149); up from item 0 at y
/// -1122 (scrolled 1126) a step of 1, then a row, and from item 0 at
/// -1103 at 2 (scrolled 1107) a step of 11; the first row at the view's
/// start.
#[test]
fn a_scroller_steps_a_row_the_first_step_to_its_edge() {
    use crate::widgets::menu::scrollers::{Laid, step};
    let spans: Vec<(f32, f32)> = (0..60u8)
        .map(|k| (f32::from(k) * 29.0, f32::from(k) * 29.0 + 29.0))
        .collect();
    let laid = Laid {
        height: 10.0,
        margins: [4.0, 4.0],
    };
    assert_eq!(laid.reach(true), 6.0);
    assert_eq!(laid.reach(false), 6.0);
    let at = |view: f32| {
        let end = 60.0 * 29.0 - view;
        let spans = spans.clone();
        move |from: f32, down: bool| step(&spans, from, view, end, laid.reach(!down), down)
    };
    let one = at(591.0);
    let end = 60.0 * 29.0 - 591.0;
    assert_eq!(end, 1149.0);
    assert_eq!(one(0.0, true), 24.0, "the first step down at 1");
    assert_eq!(one(24.0, true), 53.0, "then a row");
    assert_eq!(one(1126.0, true), end, "the last row at the view's end");
    assert_eq!(one(end, true), end, "at the end");
    assert_eq!(one(1126.0, false), 1125.0, "the first step up at 1");
    assert_eq!(one(1125.0, false), 1096.0, "then a row");
    assert_eq!(one(19.0, false), 0.0, "the first row at the view's start");
    assert_eq!(one(0.0, false), 0.0, "at the start");
    let two = at(291.0);
    assert_eq!(two(0.0, true), 5.0, "the first step down at 2");
    assert_eq!(two(5.0, true), 34.0, "then a row");
    assert_eq!(two(1107.0, false), 1096.0, "the first step up at 2");
}

/// `ms` milliseconds on, the tasks they wake run and the window drawn.
fn after_ms(cx: &mut VisualTestContext, ms: u64) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    cx.run_until_parked();
    redraw(cx);
}

/// The bounds of the element `name` selects, where it is laid out.
fn laid(cx: &mut VisualTestContext, name: String) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(Box::leak(name.into_boxed_str()))
}

/// A window 800 by 600 under `r` with a menu of `count` rows popped up at
/// the pointer at (100, 40), as probe Q45 popped up its menu on a screen
/// 800 by 600 (kde-more.md K1005), faded in.
fn popped<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    count: usize,
) -> (&'a mut VisualTestContext, Entity<Menu>) {
    use crate::widgets::menu::popup_at;
    let slot: Slot = Rc::default();
    let held = slot.clone();
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, cx| {
            let menu = held.borrow().clone();
            div()
                .size_full()
                .children(menu.map(|menu| popup_at(menu, point(px(100.), px(40.)), true, cx)))
                .into_any_element()
        }),
    );
    cx.simulate_resize(gpui::size(px(800.), px(600.)));
    let menu = cx.update(|window, cx| {
        Menu::build(window, cx, |b| {
            (0..count).fold(b, |b, n| b.item(MenuItem::new(format!("Row {n}"))))
        })
    });
    *slot.borrow_mut() = Some(menu.clone());
    renew(cx);
    faded_in(cx);
    (cx, menu)
}

/// K1005: under kde-breeze's `menu.interaction` (`QMenu`) a menu higher
/// than the window, popped up at (100, 40), is cut to the window: it stands
/// from the window's top and is the window's height less 1 high (599 on
/// 600), as KDE's Qt cuts it to the screen.
#[gpui::test]
fn a_menu_higher_than_the_window_is_cut_to_it(cx: &mut TestAppContext) {
    let (cx, _) = popped(cx, &kde(), 60);
    let view = cx.update(|window, _| window.viewport_size());
    let Some(b) = panel(cx, 0) else {
        panic!("the menu is not open");
    };
    assert!(near(b.top(), 0.0), "the menu {b:?} not at the window's top");
    assert!(
        near(b.size.height, f32::from(view.height) - 1.0),
        "the menu {b:?} not 1 less high than the window {view:?}"
    );
    assert!(near(b.left(), 100.0), "the menu {b:?} moved across");
}

/// Where the theme states no `menu.interaction` (adwaita), a menu higher
/// than the window is not cut to it: it keeps gpui-base's `Positioner`'s
/// margin from the window's edges, gpui-component's own.
#[gpui::test]
fn without_qmenu_a_menu_keeps_the_positioners_margin(cx: &mut TestAppContext) {
    use crate::widgets::menu::VIEWPORT_MARGIN;
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let (cx, _) = popped(cx, &r, 60);
    let view = cx.update(|window, _| window.viewport_size());
    let Some(b) = panel(cx, 0) else {
        panic!("the menu is not open");
    };
    assert!(
        f32::from(b.top()) >= VIEWPORT_MARGIN - 0.01,
        "the menu {b:?} at the window's top"
    );
    assert!(
        f32::from(b.size.height) <= f32::from(view.height) - 2.0 * VIEWPORT_MARGIN + 0.01,
        "the menu {b:?} higher than the window {view:?} less the margins"
    );
}

/// K823, K1005: under kde-breeze a menu higher than the window shows a
/// scroller `menu.scroller`'s height high at the bottom of its rows and
/// none at the top; a wheel notch down scrolls until the row the bottom
/// scroller hid ends the scroller's height from the menu's bottom edge,
/// and the top scroller shows; the pointer
/// resting on the bottom one highlights no row and scrolls a row every
/// 50 ms, and stops when it leaves.
#[gpui::test]
fn a_menu_higher_than_the_window_scrolls_by_its_scrollers(cx: &mut TestAppContext) {
    use crate::widgets::menu::scrollers::{down_selector, up_selector};
    let r = kde();
    let height = r.menu.scroller(WidgetState::NONE).min_size[1];
    assert!(height.is_some(), "kde-breeze states the scroller's height");
    let Some(height) = height else {
        return;
    };
    let (cx, menu) = popped(cx, &r, 200);
    redraw(cx);
    assert!(laid(cx, up_selector(0)).is_none(), "a top scroller at rest");
    let Some(bottom) = laid(cx, down_selector(0)) else {
        panic!("no bottom scroller");
    };
    assert!(near(bottom.size.height, height), "{bottom:?}");
    let Some(panel) = panel(cx, 0) else {
        panic!("the panel was not laid out");
    };
    assert!(bottom.bottom() <= panel.bottom() && bottom.top() > panel.top());

    let first = row(cx, 0, 0);
    cx.simulate_event(gpui::ScrollEvent {
        position: centre(first),
        delta: gpui::ScrollDelta::Lines(point(0., -crate::widgets::number_field::NOTCH_LINES)),
        ..Default::default()
    });
    redraw(cx);
    redraw(cx);
    assert!(row(cx, 0, 0).top() < first.top(), "the notch scrolled");
    let Some(top) = laid(cx, up_selector(0)) else {
        panic!("no top scroller once scrolled");
    };
    assert!(near(top.size.height, height), "{top:?}");
    let Some(bottom) = laid(cx, down_selector(0)) else {
        panic!("no bottom scroller before the end");
    };
    // K1005: the row ends the scroller's height from the menu's outer
    // edge, its last px under the scroller as far as the panel's margin.
    let line = f32::from(panel.bottom()) - height;
    assert!(
        line > f32::from(bottom.top()),
        "the line {line} not under the scroller {bottom:?}"
    );
    assert!(
        (0..200).any(|ix| near(row(cx, 0, ix).bottom(), line)),
        "no row ends the scroller's height from the menu's bottom edge"
    );

    let pitch = row(cx, 0, 1).top() - row(cx, 0, 0).top();
    let before = row(cx, 0, 0).top();
    cx.simulate_mouse_move(bottom.center(), None, Modifiers::default());
    redraw(cx);
    assert_eq!(
        menu.read_with(cx, |m, _| m.highlighted()),
        None,
        "a row under the scroller highlighted"
    );
    after_ms(cx, 49);
    assert_eq!(row(cx, 0, 0).top(), before, "a step before 50 ms");
    after_ms(cx, 1);
    let moved = before - row(cx, 0, 0).top();
    assert!(
        near(moved, f32::from(pitch)),
        "a step of {moved:?}, not a row"
    );
    let middle = row(cx, 0, 100);
    cx.simulate_mouse_move(centre(middle), None, Modifiers::default());
    redraw(cx);
    let left = row(cx, 0, 0).top();
    after_ms(cx, 200);
    assert_eq!(row(cx, 0, 0).top(), left, "steps after the pointer left");
}

/// The pointer resting on a scroller scrolls a step each
/// `menu.scroll_step_ms`: at 120 none has gone at 119. Where the theme states
/// none the menu has no scrollers. At a pace of its own it went at 50.
#[gpui::test]
fn a_scroller_steps_at_the_stated_pace(base: &mut TestAppContext) {
    use crate::widgets::menu::scrollers::down_selector;
    let mut r = kde();
    r.menu.scroll_step_ms = Some(120);
    let mut app = base.clone();
    let (cx, _) = popped(&mut app, &r, 200);
    redraw(cx);
    let bottom = laid(cx, down_selector(0)).expect("a bottom scroller");
    let before = row(cx, 0, 0).top();
    cx.simulate_mouse_move(bottom.center(), None, Modifiers::default());
    redraw(cx);
    after_ms(cx, 119);
    assert_eq!(row(cx, 0, 0).top(), before, "a step before its time");
    after_ms(cx, 1);
    assert!(row(cx, 0, 0).top() < before, "a step at 120");

    r.menu.scroll_step_ms = None;
    let mut app = base.clone();
    let (cx, _) = popped(&mut app, &r, 200);
    redraw(cx);
    assert!(laid(cx, down_selector(0)).is_none(), "no pace, no scroller");
}

/// Where the theme states no `menu.interaction` (adwaita), a menu higher
/// than the window has no scrollers.
#[gpui::test]
fn without_qmenu_a_menu_has_no_scrollers(cx: &mut TestAppContext) {
    use crate::widgets::menu::scrollers::{down_selector, up_selector};
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let (cx, stage) = stage(cx, &r, Rc::new(Cell::new(40.)));
    open(cx, &stage, |b| {
        (0..200).fold(b, |b, n| b.item(MenuItem::new(format!("Row {n}"))))
    });
    redraw(cx);
    assert!(laid(cx, up_selector(0)).is_none() && laid(cx, down_selector(0)).is_none());
}

/// K809, K810: the bar's titles stand inside `menu_bar.bar`'s padding, and a
/// title's menu opens `menu_bar.menu_offset` from it. Under kde-breeze,
/// which pads the bar 0 and opens a menu at [0, 0], the first title is at
/// the bar's corner and the bar as high as its titles (K809); the same bar
/// padded 2, 3, 4 and 5 (top, right, bottom, left) has its first title 5
/// right of the corner and 2 below it and is 6 higher; with an offset of
/// [3, 5] Help's menu opens 3 right of and 5 lower than at [0, 0], the
/// titles where they were.
#[gpui::test]
fn the_bar_reads_its_padding_and_its_menus_offset(base: &mut TestAppContext) {
    use native_theme::{Edges, MenuBarRule, PartPatch, ThemePatch};
    let laid_out = |base: &mut TestAppContext, r: &ResolvedTheme| {
        let (cx, _, _) = bar_stage_under(base, r, |bar| {
            bar.menu("File", |b| b.item(MenuItem::new("Quit")))
                .menu("Help", |b| b.item(MenuItem::new("About")))
        });
        let bar = bounds(cx, "native-menu-bar");
        let file = bounds(cx, "native-menu-title-0");
        // Help's menu, clear of the window's edge, where the viewport's
        // margin would hold a menu at File's.
        let help = bounds(cx, "native-menu-title-1");
        cx.simulate_click(centre(help), Modifiers::default());
        faded_in(cx);
        let Some(menu) = panel(cx, 0) else {
            panic!("a click on Help opened no menu");
        };
        (bar, file, menu)
    };
    let r = kde();
    assert_eq!(
        crate::padding_of(&r.menu_bar.bar(WidgetState::NONE)),
        [Some(0.0); 4],
        "kde-breeze pads its menu bar 0"
    );
    assert_eq!(r.menu_bar.menu_offset, Some([0.0, 0.0]), "K810");
    let (bar, file, menu) = laid_out(base, &r);
    assert_eq!(
        file.origin, bar.origin,
        "K809: the first title at the bar's corner"
    );
    assert_eq!(
        file.size.height, bar.size.height,
        "K809: the bar as high as its titles"
    );

    let mut padded = r.clone();
    padded.apply_patch(&ThemePatch::new().menu_bar(
        MenuBarRule::new().bar(PartPatch::new().padding(Edges::new(2.0, 3.0, 4.0, 5.0))),
    ));
    let (padded_bar, padded_file, _) = laid_out(base, &padded);
    assert_eq!(
        (
            padded_file.left() - padded_bar.left(),
            padded_file.top() - padded_bar.top()
        ),
        (px(5.0), px(2.0)),
        "the first title inside the bar's padding"
    );
    assert_eq!(
        padded_bar.size.height - padded_file.size.height,
        px(6.0),
        "the bar's padding above and below"
    );

    let mut offset = r.clone();
    offset.menu_bar.menu_offset = Some([3.0, 5.0]);
    let (_, moved_file, moved) = laid_out(base, &offset);
    assert_eq!(moved_file.origin, file.origin, "the title stays");
    assert_eq!(
        (moved.left() - menu.left(), moved.top() - menu.top()),
        (px(3.0), px(5.0)),
        "the menu opened at the stated offset"
    );
}
