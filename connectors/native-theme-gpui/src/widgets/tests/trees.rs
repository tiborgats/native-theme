//! A tree's rows as the theme's `tree` has them: where their content
//! begins, the arrow's box and the presses on it, the highlight beside it
//! and the sliding, in the presets that state them and both directions
//! (kde-more.md K1303 to K1310, gnome-rows.md GN-95.1 to GN-95.7, windows.md
//! E150 to E155, macos-rows.md MAC-60.70, MAC-60.71).

use gpui::{Entity, Modifiers, MouseButton};
use gpui_base::LayoutDirection;
use gpui_component::tree::{TreeItem, TreeState};
use native_theme::Direction;

use super::*;

const VIEW: &str = "tree-view";
const ARROW: &str = "native-tree-arrow";
const HIGH: f32 = 240.;
const WIDE: f32 = 300.;
/// The rows with everything open, and with `a1` closed.
const OPEN: usize = 5;
const CLOSED: usize = 4;
/// `a1`'s row, the last folder's, whose arrow [`ARROW`] is.
const FOLDER: usize = 1;

/// The texts' debug selectors, by the entries' ids.
fn text_of(id: &str) -> &'static str {
    match id {
        "a" => "tree-text-a",
        "a1" => "tree-text-a1",
        "a11" => "tree-text-a11",
        "a2" => "tree-text-a2",
        _ => "tree-text-b",
    }
}

/// A tree and its selection.
type Outline = (Entity<TreeState>, Entity<TreeSelection>);

/// An active window under `preset`'s light theme in `direction` drawing a
/// tree through [`SelectingTree`]: `a` holding `a1`, which holds `a11`, and
/// `a2`, both open, then `b`.
fn tree_window(
    base: &mut TestAppContext,
    preset: Preset,
    direction: Direction,
) -> (&mut VisualTestContext, Outline) {
    let layout = match direction {
        Direction::Rtl => LayoutDirection::Rtl,
        _ => LayoutDirection::Ltr,
    };
    base.update(|cx| layout.set_global(cx));
    let held: Rc<RefCell<Option<Outline>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with(
        base,
        Some((preset, ThemeContext::light().with_direction(direction))),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("tree", cx, |_, cx| {
                TreeState::new(cx).items(vec![
                    TreeItem::new("a", "a").expanded(true).children([
                        TreeItem::new("a1", "a1")
                            .expanded(true)
                            .child(TreeItem::new("a11", "a11")),
                        TreeItem::new("a2", "a2"),
                    ]),
                    TreeItem::new("b", "b"),
                ])
            });
            let selection = window.use_keyed_state("tree-rows", cx, |_, _| {
                TreeSelection::new(SelectionMode::Single)
            });
            *kept.borrow_mut() = Some((state.clone(), selection.clone()));
            let tree = SelectingTree::new(&state, &selection, |ix, entry, _, _| {
                let name = text_of(&entry.item().id);
                ListRow::new(("tree-row", ix)).child(
                    div()
                        .debug_selector(move || name.into())
                        .child(entry.item().label.clone()),
                )
            });
            div()
                .debug_selector(|| VIEW.into())
                .w(px(WIDE))
                .h(px(HIGH))
                .child(tree)
                .into_any_element()
        }),
    );
    let outline = held.borrow().clone().expect("the tree was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    (cx, outline)
}

/// How many rows the tree has, and the selected ones.
fn rows_of(cx: &mut VisualTestContext, (state, selection): &Outline) -> (usize, Vec<usize>) {
    redraw(cx);
    cx.update(|_, cx| {
        let count = (0..).map_while(|ix| state.read(cx).entry(ix)).count();
        (count, selection.read(cx).rows().rows())
    })
}

/// How far `part` begins from the view's leading edge.
fn leading(cx: &mut VisualTestContext, part: &'static str, direction: Direction) -> f32 {
    let (view, part) = (bounds(cx, VIEW), bounds(cx, part));
    f32::from(match direction {
        Direction::Rtl => view.right() - part.right(),
        _ => part.left() - view.left(),
    })
}

/// A press of `button` at `at`, no second one of the press before.
fn down(cx: &mut VisualTestContext, at: gpui::Point<Pixels>, button: MouseButton) {
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(10));
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, button, Modifiers::none());
}

fn up(cx: &mut VisualTestContext, at: gpui::Point<Pixels>, button: MouseButton) {
    cx.simulate_mouse_up(at, button, Modifiers::none());
    cx.run_until_parked();
}

/// `ms` milliseconds on the test clock, and the frame after them.
fn wait(cx: &mut VisualTestContext, ms: u64) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    redraw(cx);
}

/// A row's text begins where its desktop has it, a leaf's where a folder's
/// of its level does, mirrored right to left: kde-breeze at 26 (K1305),
/// adwaita at 22 (GN-95.1), windows-11 at 44 (E150), macOS 5 after the
/// arrow's 8.15 at 14 (MAC-60.70, MAC-60.71), and 20, 20, 16 and 13 further
/// for each level. Without the theme's lead every row's text would begin at
/// the row's padding.
#[gpui::test]
fn a_trees_texts_begin_where_the_theme_says(base: &mut TestAppContext) {
    for (preset, first, indent) in [
        (Preset::KdeBreeze, 26., 20.),
        (Preset::Adwaita, 22., 20.),
        (Preset::Windows11, 44., 16.),
        (Preset::MacosTahoe, 27.15, 13.),
    ] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let mut app = base.new_app();
            let (cx, _) = tree_window(&mut app, preset, direction);
            for (id, depth) in [("a", 0.), ("a1", 1.), ("a11", 2.), ("a2", 1.), ("b", 0.)] {
                let at = leading(cx, text_of(id), direction);
                let want = first + depth * indent;
                assert!(
                    (at - want).abs() <= 1.,
                    "{preset:?}, {direction:?}: {id} begins at {at}, not {want}"
                );
            }
        }
    }
}

/// A second level's arrow's box: kde-breeze's the whole column, 20 by the
/// row's 24 (K1308); adwaita's 16 by the text's 18 (GN-95.5); windows-11's
/// 40 by 20 (E153). Taken from the arrow's own size each would be smaller.
#[gpui::test]
fn a_trees_arrow_has_its_box(base: &mut TestAppContext) {
    for (preset, start, size) in [
        (Preset::KdeBreeze, 20., [20., 24.]),
        (Preset::Adwaita, 22., [16., 18.]),
        (Preset::Windows11, 20., [40., 20.]),
    ] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let mut app = base.new_app();
            let (cx, _) = tree_window(&mut app, preset, direction);
            let at = leading(cx, ARROW, direction);
            let drawn = bounds(cx, ARROW).size;
            let drawn = [at, f32::from(drawn.width), f32::from(drawn.height)];
            let [wide, high] = size;
            for (is, want) in drawn.into_iter().zip([start, wide, high]) {
                assert!(
                    (is - want).abs() <= 1.,
                    "{preset:?}, {direction:?}: {drawn:?}, not {start} and {size:?}"
                );
            }
        }
    }
}

/// When a press on the arrow turns its folder, the selection staying: at the
/// press under kde-breeze, with the left button or the right (K1308), and
/// under windows-11, with any (E153); at the release under adwaita, with the
/// left alone (GN-95.6, GN-89.12). Without the code the press would select
/// the row, and the left button alone turn it, at the release.
#[gpui::test]
fn an_arrow_turns_its_folder_when_the_theme_says(base: &mut TestAppContext) {
    use MouseButton::{Left, Middle, Right};
    for (preset, button, held, released) in [
        (Preset::KdeBreeze, Left, CLOSED, CLOSED),
        (Preset::KdeBreeze, Right, CLOSED, CLOSED),
        (Preset::KdeBreeze, Middle, OPEN, OPEN),
        (Preset::Windows11, Left, CLOSED, CLOSED),
        (Preset::Windows11, Middle, CLOSED, CLOSED),
        (Preset::Adwaita, Left, OPEN, CLOSED),
        (Preset::Adwaita, Right, OPEN, OPEN),
    ] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let what = format!("{preset:?}, {button:?}, {direction:?}");
            let mut app = base.new_app();
            let (cx, outline) = tree_window(&mut app, preset, direction);
            let first = centre(bounds(cx, text_of("a")));
            down(cx, first, Left);
            up(cx, first, Left);
            assert_eq!(rows_of(cx, &outline), (OPEN, vec![0]), "{what}: before");
            let at = centre(bounds(cx, ARROW));
            down(cx, at, button);
            assert_eq!(rows_of(cx, &outline).0, held, "{what}: held");
            up(cx, at, button);
            let (rows, selected) = rows_of(cx, &outline);
            assert_eq!(rows, released, "{what}: let go");
            if (preset, button) != (Preset::KdeBreeze, Middle) {
                assert_eq!(selected, [0], "{what}: the selection");
            }
        }
    }
}

/// K1304, K1308 under kde-breeze: a double click on a folder's text turns
/// it, at its second press, and a single one only selects; of one on the
/// arrow each press turns it; a press in the column before its own selects
/// the row and turns nothing. Under windows-11 a double click on the text
/// turns nothing either (E153).
#[gpui::test]
fn kdes_double_click_turns_a_folder(base: &mut TestAppContext) {
    let press = |cx: &mut VisualTestContext, at: gpui::Point<Pixels>| {
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        up(cx, at, MouseButton::Left);
    };
    for (preset, double) in [(Preset::KdeBreeze, CLOSED), (Preset::Windows11, OPEN)] {
        let mut app = base.new_app();
        let (cx, outline) = tree_window(&mut app, preset, Direction::Ltr);
        let text = centre(bounds(cx, text_of("a1")));
        down(cx, text, MouseButton::Left);
        up(cx, text, MouseButton::Left);
        assert_eq!(rows_of(cx, &outline), (OPEN, vec![FOLDER]), "{preset:?}");
        press(cx, text);
        assert_eq!(rows_of(cx, &outline), (double, vec![FOLDER]), "{preset:?}");
    }
    let mut app = base.new_app();
    let (cx, outline) = tree_window(&mut app, Preset::KdeBreeze, Direction::Ltr);
    let arrow = centre(bounds(cx, ARROW));
    press(cx, arrow);
    assert_eq!(rows_of(cx, &outline).0, CLOSED, "the first press");
    press(cx, arrow);
    assert_eq!(rows_of(cx, &outline).0, OPEN, "the second");
    let before = point(bounds(cx, VIEW).left() + px(10.), arrow.y);
    down(cx, before, MouseButton::Left);
    up(cx, before, MouseButton::Left);
    assert_eq!(rows_of(cx, &outline), (OPEN, vec![FOLDER]), "left of it");
}

/// K1305, K1308: kde-breeze's hovered row is lit from 1.5 inside its cell,
/// which begins after the arrow's column, and with the pointer on the column
/// it is not, mirrored right to left. Without `highlight_after_arrow` the
/// fill would begin under the lines and answer the arrow too.
#[gpui::test]
fn kdes_highlight_leaves_the_arrow_out(base: &mut TestAppContext) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut app = base.new_app();
        let (cx, _) = tree_window(&mut app, Preset::KdeBreeze, direction);
        let (view, arrow) = (bounds(cx, VIEW), bounds(cx, ARROW));
        let text = centre(bounds(cx, text_of("a1")));
        // The fills across the row that do not reach its leading edge, by
        // how far they begin from it.
        let lit = |cx: &mut VisualTestContext| -> Vec<f32> {
            redraw(cx);
            redraw(cx);
            cx.update(|window, _| {
                let scale = window.scale_factor();
                let (view, line) = (view.scale(scale), arrow.scale(scale).center().y);
                let quads = part_quads(window).into_iter().map(|quad| quad.bounds);
                quads
                    .filter(|quad| quad.top() <= line && quad.bottom() >= line)
                    .filter(|quad| quad.size.width > view.size.width * 0.5)
                    .map(|quad| match direction {
                        Direction::Rtl => view.right() - quad.right(),
                        _ => quad.left() - view.left(),
                    })
                    .map(|start| start.0 / scale)
                    .filter(|start| *start > 5.)
                    .collect()
            })
        };
        cx.simulate_mouse_move(centre(arrow), None, Modifiers::none());
        assert_eq!(lit(cx), [0.; 0], "{direction:?}: on the arrow");
        cx.simulate_mouse_move(text, None, Modifiers::none());
        let starts = lit(cx);
        assert!(!starts.is_empty(), "{direction:?}: no row lit");
        for start in starts {
            assert!((start - 41.5).abs() <= 1., "{direction:?}: from {start}");
        }
    }
}

/// K1309: kde-breeze's rows slide 250 ms by a quadratic curve, in and out,
/// half-way at half the time, both ways: the folder's row comes out from
/// under the folder's and the one below moves with it. With a folder turned
/// half-way it goes back from there. Without the code the rows would jump,
/// as adwaita's do (GN-95.7).
#[gpui::test]
fn kdes_rows_slide(base: &mut TestAppContext) {
    const OWN: &str = "native-tree-slide-a11";
    const BELOW: &str = "native-tree-slide-a2";
    let places = |cx: &mut VisualTestContext| {
        let under = bounds(cx, ARROW).bottom();
        [OWN, BELOW].map(|row| {
            cx.debug_bounds(row)
                .map(|row| f32::from(row.top() - under).round())
        })
    };
    let (cx, _) = tree_window(base, Preset::KdeBreeze, Direction::Ltr);
    let at = centre(bounds(cx, ARROW));
    for (way, half, end) in [
        ("closing", [-12., 12.], [None, None]),
        ("opening", [-12., 12.], [None, None]),
    ] {
        down(cx, at, MouseButton::Left);
        redraw(cx);
        let start = if way == "closing" {
            [0., 24.]
        } else {
            [-24., 0.]
        };
        // A row wholly under the folder's is not drawn.
        let shown = start.map(|top| (top > -24.).then_some(top));
        assert_eq!(places(cx), shown, "{way}: at the press");
        wait(cx, 125);
        assert_eq!(places(cx), half.map(Some), "{way}: half-way");
        wait(cx, 125);
        assert_eq!(places(cx), end, "{way}: done");
        up(cx, at, MouseButton::Left);
    }
    down(cx, at, MouseButton::Left);
    redraw(cx);
    wait(cx, 125);
    up(cx, at, MouseButton::Left);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    redraw(cx);
    assert_eq!(places(cx), [Some(-12.), Some(12.)], "turned round");
    wait(cx, 125);
    assert_eq!(places(cx), [Some(-6.), Some(18.)], "half of the way back");
    up(cx, at, MouseButton::Left);

    let mut app = base.new_app();
    let (cx, outline) = tree_window(&mut app, Preset::Adwaita, Direction::Ltr);
    let at = centre(bounds(cx, ARROW));
    down(cx, at, MouseButton::Left);
    up(cx, at, MouseButton::Left);
    assert_eq!(rows_of(cx, &outline).0, CLOSED, "precondition");
    assert_eq!(places(cx), [None, None], "adwaita's rows jump");
}

/// E153, E155: under windows-11 the key that opens a folder goes from an
/// open one to its first child, Right or, right to left, Left. Without the
/// code it would do nothing there.
#[gpui::test]
fn windowss_opening_key_enters_a_folder(base: &mut TestAppContext) {
    for (direction, open) in [(Direction::Ltr, "right"), (Direction::Rtl, "left")] {
        let mut app = base.new_app();
        let (cx, outline) = tree_window(&mut app, Preset::Windows11, direction);
        let text = centre(bounds(cx, text_of("a")));
        down(cx, text, MouseButton::Left);
        up(cx, text, MouseButton::Left);
        for (step, row) in [FOLDER, 2, 2].into_iter().enumerate() {
            cx.simulate_keystrokes(open);
            cx.run_until_parked();
            let want = (OPEN, vec![row]);
            assert_eq!(rows_of(cx, &outline), want, "{direction:?}: {step}");
        }
    }
}

/// Under a preset that states no tree a row is a list's: its text begins
/// where a list row's does, and no arrow is drawn.
#[gpui::test]
fn a_tree_without_a_look_is_a_list(base: &mut TestAppContext) {
    let (cx, _) = tree_window(base, Preset::Material3, Direction::Ltr);
    assert!(cx.debug_bounds(ARROW).is_none(), "an arrow");
    let (first, third) = (
        leading(cx, text_of("a"), Direction::Ltr),
        leading(cx, text_of("a11"), Direction::Ltr),
    );
    assert_eq!(first, third, "no indentation");
}
