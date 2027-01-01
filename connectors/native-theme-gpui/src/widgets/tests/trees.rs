//! A tree's rows as the theme's `tree` has them: where their content
//! begins, the arrow's box and the presses on it, the highlight beside it
//! and the sliding, in the presets that state them and both directions
//! (kde-more.md K1303 to K1310, gnome-rows.md GN-95.1 to GN-95.7, windows.md
//! E150 to E155, macos-rows.md MAC-60.70, MAC-60.71).

use gpui::{Entity, Modifiers, MouseButton};
use gpui_base::{LayoutDirection, Selectable as _};
use gpui_component::tree::{TreeEntry, TreeEvent, TreeItem, TreeState};
use native_theme::{Contrast, Direction, ListQuery, ResolvedTheme, WidgetState};

use super::super::tree_place::{bar_in_tree, highlight_in_tree};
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
/// The sliding rows' selectors: `a1`'s own and the first below it.
const OWN_SLID: &str = "native-tree-slide-a11";
const BELOW_SLID: &str = "native-tree-slide-a2";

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

/// The row drawn at an index for an entry.
type RowOf = fn(usize, &TreeEntry, &Entity<TreeSelection>) -> ListRow;

/// An entry's label in its row, found by [`text_of`].
fn labelled(ix: usize, entry: &TreeEntry, _: &Entity<TreeSelection>) -> ListRow {
    let name = text_of(&entry.item().id);
    ListRow::new(("tree-row", ix)).child(
        div()
            .debug_selector(move || name.into())
            .child(entry.item().label.clone()),
    )
}

/// `a` holding `a1`, which holds `a11`, and `a2`, both open, then `b`.
fn outline_items() -> Vec<TreeItem> {
    vec![
        TreeItem::new("a", "a").expanded(true).children([
            TreeItem::new("a1", "a1")
                .expanded(true)
                .child(TreeItem::new("a11", "a11")),
            TreeItem::new("a2", "a2"),
        ]),
        TreeItem::new("b", "b"),
    ]
}

/// An active window under `preset`'s light theme in `direction` drawing
/// [`outline_items`] through a [`SelectingTree`].
fn tree_window(
    base: &mut TestAppContext,
    preset: Preset,
    direction: Direction,
) -> (&mut VisualTestContext, Outline) {
    tree_window_of(base, (preset, direction), outline_items, labelled, false)
}

/// [`tree_window`] of the tree `items`, its rows drawn by `row`, which lays
/// its own lead where `own_lead`.
fn tree_window_of(
    base: &mut TestAppContext,
    (preset, direction): (Preset, Direction),
    items: fn() -> Vec<TreeItem>,
    row: RowOf,
    own_lead: bool,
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
            let state =
                window.use_keyed_state("tree", cx, |_, cx| TreeState::new(cx).items(items()));
            let selection = window.use_keyed_state("tree-rows", cx, |_, _| {
                TreeSelection::new(SelectionMode::Single)
            });
            *kept.borrow_mut() = Some((state.clone(), selection.clone()));
            let of_rows = selection.clone();
            let tree = SelectingTree::new(&state, &selection, move |ix, entry, _, _| {
                row(ix, entry, &of_rows)
            });
            let tree = if own_lead {
                tree.own_lead(|_| px(0.))
            } else {
                tree
            };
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

/// The left button's press and release at `at` at once after another there.
fn press_again(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    up(cx, at, MouseButton::Left);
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
                    (at - want).abs() < 0.5,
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
/// it, at its second press, and a single one only selects; a press in the
/// column before its arrow's selects the row and turns nothing, and so does
/// one where a leaf of its level would have an arrow (K1311). Under
/// windows-11 a double click on the text turns nothing either (E153).
#[gpui::test]
fn kdes_double_click_turns_a_folder(base: &mut TestAppContext) {
    for (preset, double) in [(Preset::KdeBreeze, CLOSED), (Preset::Windows11, OPEN)] {
        let mut app = base.new_app();
        let (cx, outline) = tree_window(&mut app, preset, Direction::Ltr);
        let text = centre(bounds(cx, text_of("a1")));
        down(cx, text, MouseButton::Left);
        up(cx, text, MouseButton::Left);
        assert_eq!(rows_of(cx, &outline), (OPEN, vec![FOLDER]), "{preset:?}");
        press_again(cx, text);
        assert_eq!(rows_of(cx, &outline), (double, vec![FOLDER]), "{preset:?}");
    }
    let mut app = base.new_app();
    let (cx, outline) = tree_window(&mut app, Preset::KdeBreeze, Direction::Ltr);
    let arrow = centre(bounds(cx, ARROW));
    let before = point(bounds(cx, VIEW).left() + px(10.), arrow.y);
    down(cx, before, MouseButton::Left);
    up(cx, before, MouseButton::Left);
    assert_eq!(rows_of(cx, &outline), (OPEN, vec![FOLDER]), "left of it");
    // `a2`, the leaf of `a1`'s level.
    let leaf = point(arrow.x, centre(bounds(cx, text_of("a2"))).y);
    down(cx, leaf, MouseButton::Left);
    assert_eq!(rows_of(cx, &outline), (OPEN, vec![3]), "a leaf's");
}

/// A double click on a folder's arrow: under kde-breeze it turns the folder
/// once, at its first press, and the next press turns it again (K1311);
/// under windows-11 each press turns it (E153), and under adwaita each
/// release (GN-95.6).
#[gpui::test]
fn a_double_click_on_the_arrow_turns_once_under_kde_alone(base: &mut TestAppContext) {
    for (preset, double, next) in [
        (Preset::KdeBreeze, CLOSED, OPEN),
        (Preset::Windows11, OPEN, CLOSED),
        (Preset::Adwaita, OPEN, CLOSED),
    ] {
        let mut app = base.new_app();
        let (cx, outline) = tree_window(&mut app, preset, Direction::Ltr);
        let arrow = centre(bounds(cx, ARROW));
        down(cx, arrow, MouseButton::Left);
        up(cx, arrow, MouseButton::Left);
        assert_eq!(rows_of(cx, &outline).0, CLOSED, "{preset:?}: the first");
        press_again(cx, arrow);
        assert_eq!(rows_of(cx, &outline).0, double, "{preset:?}: the second");
        down(cx, arrow, MouseButton::Left);
        up(cx, arrow, MouseButton::Left);
        assert_eq!(rows_of(cx, &outline).0, next, "{preset:?}: one by itself");
    }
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
    let places = |cx: &mut VisualTestContext| {
        let under = bounds(cx, ARROW).bottom();
        [OWN_SLID, BELOW_SLID].map(|row| {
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
    // The right button's, which makes no double click with the left one's.
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    redraw(cx);
    assert_eq!(places(cx), [Some(-12.), Some(12.)], "turned round");
    wait(cx, 125);
    assert_eq!(places(cx), [Some(-6.), Some(18.)], "half of the way back");
    up(cx, at, MouseButton::Right);

    let mut app = base.new_app();
    let (cx, outline) = tree_window(&mut app, Preset::Adwaita, Direction::Ltr);
    let at = centre(bounds(cx, ARROW));
    down(cx, at, MouseButton::Left);
    up(cx, at, MouseButton::Left);
    assert_eq!(rows_of(cx, &outline).0, CLOSED, "precondition");
    assert_eq!(places(cx), [None, None], "adwaita's rows jump");
}

/// Which of a folder's own row and the one below it slide.
fn slid(cx: &mut VisualTestContext) -> [bool; 2] {
    [OWN_SLID, BELOW_SLID].map(|row| cx.debug_bounds(row).is_some())
}

/// A tree changed otherwise while rows slide jumps to its new rows: a closed
/// folder's are no longer on their way where a row was added. Without the
/// stop the sheet would go on over rows that are no more.
#[gpui::test]
fn a_change_of_the_tree_ends_the_slide(base: &mut TestAppContext) {
    let (cx, outline) = tree_window(base, Preset::KdeBreeze, Direction::Ltr);
    let at = centre(bounds(cx, ARROW));
    down(cx, at, MouseButton::Left);
    redraw(cx);
    up(cx, at, MouseButton::Left);
    wait(cx, 125);
    assert_eq!(slid(cx), [true, true], "precondition: half-way");
    cx.update(|_, cx| {
        outline.0.update(cx, |tree, cx| {
            let mut items = outline_items();
            items.push(TreeItem::new("c", "c"));
            tree.set_items(items, cx);
        });
    });
    redraw(cx);
    assert_eq!(slid(cx), [false, false], "changed");
    assert_eq!(rows_of(cx, &outline).0, OPEN + 1, "the new rows");
}

/// With reduced motion kde-breeze's rows jump too, and without it they slide
/// again from the next turn on. Without the code they would slide for 250 ms
/// against the user's setting.
#[gpui::test]
fn reduced_motion_slides_no_rows(base: &mut TestAppContext) {
    let (cx, outline) = tree_window(base, Preset::KdeBreeze, Direction::Ltr);
    let at = centre(bounds(cx, ARROW));
    for (reduced, rows) in [(true, CLOSED), (false, OPEN)] {
        cx.update(|_, cx| cx.set_reduce_motion(reduced));
        redraw(cx);
        down(cx, at, MouseButton::Left);
        redraw(cx);
        wait(cx, 125);
        assert_eq!(slid(cx), [!reduced; 2], "reduced: {reduced}");
        up(cx, at, MouseButton::Left);
        assert_eq!(rows_of(cx, &outline).0, rows, "reduced: {reduced}");
    }
}

/// The sliding asks for frames while it runs and for none before and after:
/// a tree at rest costs no drawing.
#[gpui::test]
fn a_slide_asks_for_frames_while_it_runs(base: &mut TestAppContext) {
    let (cx, _) = tree_window(base, Preset::KdeBreeze, Direction::Ltr);
    let at = centre(bounds(cx, ARROW));
    cx.simulate_mouse_move(at, None, Modifiers::none());
    redraw(cx);
    next_frame(cx);
    redraw(cx);
    assert_eq!(next_frame(cx), 0, "at rest");
    down(cx, at, MouseButton::Left);
    redraw(cx);
    assert!(next_frame(cx) > 0, "at the press");
    up(cx, at, MouseButton::Left);
    wait(cx, 125);
    assert!(next_frame(cx) > 0, "half-way");
    wait(cx, 125);
    next_frame(cx);
    redraw(cx);
    assert_eq!(next_frame(cx), 0, "done");
}

/// A folder's turn by its arrow is told once, as the turn it was, at the
/// press or the release. Told twice, an application that loads a folder's
/// rows would load them twice.
#[gpui::test]
fn a_turn_is_told_once(base: &mut TestAppContext) {
    for preset in [Preset::KdeBreeze, Preset::Windows11, Preset::Adwaita] {
        let mut app = base.new_app();
        let (cx, outline) = tree_window(&mut app, preset, Direction::Ltr);
        let told: Rc<RefCell<Vec<TreeEvent>>> = Rc::default();
        let log = told.clone();
        cx.update(|_, cx| {
            cx.subscribe(&outline.0, move |_, event: &TreeEvent, _| {
                log.borrow_mut().push(event.clone());
            })
            .detach();
        });
        let at = centre(bounds(cx, ARROW));
        for _ in 0..2 {
            down(cx, at, MouseButton::Left);
            up(cx, at, MouseButton::Left);
            redraw(cx);
        }
        assert_eq!(
            *told.borrow(),
            [
                TreeEvent::Collapsed("a1".into()),
                TreeEvent::Expanded("a1".into())
            ],
            "{preset:?}"
        );
    }
}

/// `p` holding the closed folder `q`, then `s`, both open.
fn folders() -> Vec<TreeItem> {
    vec![
        TreeItem::new("p", "p")
            .expanded(true)
            .child(TreeItem::new("q", "q").child(TreeItem::new("q1", "q1"))),
        TreeItem::new("s", "s")
            .expanded(true)
            .child(TreeItem::new("s1", "s1")),
    ]
}

/// A row of [`folders`] with an arrow of its own, whose text tells the index
/// it was asked for with.
fn with_own_arrow(ix: usize, entry: &TreeEntry, selection: &Entity<TreeSelection>) -> ListRow {
    let id = entry.item().id.clone();
    let asked = format!("asked-{id}-{ix}");
    let arrow = entry.is_folder().then(|| {
        let arrow = div()
            .size(px(10.))
            .debug_selector(move || format!("own-arrow-{id}"));
        TreeArrow::new(selection, ix, arrow)
    });
    ListRow::new(("tree-row", ix)).child(
        div().flex().items_center().children(arrow).child(
            div()
                .debug_selector(move || asked)
                .child(entry.item().label.clone()),
        ),
    )
}

/// A press during the slide on the arrow an application lays in a row that
/// slides away turns no folder: that row's index is another folder's by
/// then. Heard by the sheet it would close `s`, which stands there.
#[gpui::test]
fn a_press_on_a_sliding_arrow_turns_nothing(base: &mut TestAppContext) {
    let theme = (Preset::KdeBreeze, Direction::Ltr);
    let (cx, outline) = tree_window_of(base, theme, folders, with_own_arrow, true);
    let of_p = bounds(cx, "own-arrow-p");
    let row = bounds(cx, "own-arrow-q").top() - of_p.top();
    down(cx, centre(of_p), MouseButton::Left);
    redraw(cx);
    up(cx, centre(of_p), MouseButton::Left);
    assert_eq!(rows_of(cx, &outline).0, 3, "precondition: p is closed");
    // Three quarters of `q`'s row still show.
    wait(cx, 88);
    let sliding = bounds(cx, "own-arrow-q");
    let at = point(sliding.center().x, sliding.top() + px(2.));
    assert!(
        at.y > bounds(cx, VIEW).top() + row && at.y < of_p.top() + row,
        "precondition: {at:?} is below p's row and above its next one's arrow"
    );
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    up(cx, at, MouseButton::Left);
    assert_eq!(rows_of(cx, &outline).0, 3, "s stays open");
}

/// A closing folder's rows are asked for with the index each had and their
/// own entry, as [`SelectingTree::new`] says: here `s1` with the index 3 of
/// a tree that has three rows by then.
#[gpui::test]
fn a_closing_folders_rows_keep_their_entries(base: &mut TestAppContext) {
    let theme = (Preset::KdeBreeze, Direction::Ltr);
    let (cx, outline) = tree_window_of(base, theme, folders, with_own_arrow, true);
    let of_s = centre(bounds(cx, "own-arrow-s"));
    down(cx, of_s, MouseButton::Left);
    redraw(cx);
    up(cx, of_s, MouseButton::Left);
    wait(cx, 125);
    assert_eq!(rows_of(cx, &outline).0, 3, "s is closed");
    assert!(cx.debug_bounds("asked-s1-3").is_some(), "s1 slides away");
    wait(cx, 125);
    assert!(cx.debug_bounds("asked-s1-3").is_none(), "s1 is gone");
}

/// E153: under windows-11 a row that is no folder has the arrow's box too,
/// unseen, 40 by 20 from 4, and a press on it does nothing, where one on the
/// row's text chooses the row. Without the box the press would choose it.
/// kde-breeze's has none.
#[gpui::test]
fn windowss_leaf_takes_a_press_for_nothing(base: &mut TestAppContext) {
    use MouseButton::{Left, Middle, Right};
    const LEAF: &str = "native-tree-leaf-box";
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut app = base.new_app();
        let (cx, outline) = tree_window(&mut app, Preset::Windows11, direction);
        let first = centre(bounds(cx, text_of("a")));
        down(cx, first, Left);
        up(cx, first, Left);
        // The last leaf's, `b`'s.
        let room = bounds(cx, LEAF);
        let start = leading(cx, LEAF, direction);
        let drawn = [start, room.size.width.into(), room.size.height.into()];
        for (is, want) in drawn.into_iter().zip([4., 40., 20.]) {
            assert!((is - want).abs() < 0.5, "{direction:?}: {drawn:?}");
        }
        for button in [Left, Middle, Right] {
            let what = format!("{direction:?}, {button:?}");
            down(cx, centre(room), button);
            assert_eq!(rows_of(cx, &outline), (OPEN, vec![0]), "{what}: held");
            up(cx, centre(room), button);
            assert_eq!(rows_of(cx, &outline), (OPEN, vec![0]), "{what}: let go");
        }
        let text = centre(bounds(cx, text_of("b")));
        down(cx, text, Left);
        up(cx, text, Left);
        assert_eq!(rows_of(cx, &outline), (OPEN, vec![4]), "{direction:?}");
    }
    let mut app = base.new_app();
    let (cx, _) = tree_window(&mut app, Preset::KdeBreeze, Direction::Ltr);
    assert!(cx.debug_bounds(LEAF).is_none(), "kde-breeze's leaf");
}

/// Where a folder's row, or a leaf's, of the first level stands.
fn first_level(folder: bool) -> TreePlace {
    let item = TreeItem::new("x", "x");
    let item = if folder {
        item.child(TreeItem::new("y", "y"))
    } else {
        item
    };
    let entry = TreeEntry::new(item, 0);
    let places = TreePlace::of([&entry].into_iter());
    places.first().copied().expect("one entry has one place")
}

/// K1305: under kde-breeze a row's icon of 16 begins 5 after the arrow's
/// column and its text at 48, a leaf's as a folder's, mirrored right to
/// left. By the text's own gap of 6 both would stand one further.
#[gpui::test]
fn kdes_icon_stands_nearer_the_arrow(base: &mut TestAppContext) {
    use native_theme::icons::IconData;
    const ICON: &str = "native-list-row-icon";
    for (direction, layout) in [
        (Direction::Ltr, LayoutDirection::Ltr),
        (Direction::Rtl, LayoutDirection::Rtl),
    ] {
        for folder in [true, false] {
            let mut app = base.new_app();
            app.update(|cx| layout.set_global(cx));
            let theme = ThemeContext::light().with_direction(direction);
            let cx = window_with(
                &mut app,
                Some((Preset::KdeBreeze, theme)),
                Box::new(move |_, _| {
                    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16"/></svg>"#;
                    let row = ListRow::new("row")
                        .tree(first_level(folder))
                        .icon(IconData::Svg(svg.as_bytes().to_vec().into()))
                        .child(div().debug_selector(|| "label".into()).child("Name"));
                    div()
                        .debug_selector(|| VIEW.into())
                        .w(px(WIDE))
                        .child(row)
                        .into_any_element()
                }),
            );
            redraw(cx);
            let drawn = [
                leading(cx, ICON, direction),
                bounds(cx, ICON).size.width.into(),
                leading(cx, "label", direction),
            ];
            for (is, want) in drawn.into_iter().zip([25., 16., 48.]) {
                assert!(
                    (is - want).abs() < 0.5,
                    "{direction:?}, folder {folder}: {drawn:?}"
                );
            }
        }
    }
}

/// windows-11 under a contrast theme whose colours all differ.
fn contrast_windows() -> ResolvedTheme {
    use native_theme::{
        Color, OsColors, OsSelectionColors, OsSurfaceOverrides, Scheme, SurfaceColors,
        SystemOverrides, Theme,
    };
    let [window, text, face, button, highlight, marked, grey] = [
        [0.0, 0.0, 0.2],
        [1.0, 1.0, 0.8],
        [0.2, 0.0, 0.0],
        [0.8, 1.0, 1.0],
        [0.0, 0.8, 0.0],
        [0.2, 0.2, 0.0],
        [0.5, 0.5, 0.5],
    ]
    .map(|[r, g, b]| Some(Color::new(r, g, b, 1.0)));
    let surface = |background, foreground| {
        let mut surface = SurfaceColors::default();
        (surface.background, surface.foreground) = (background, foreground);
        Some(surface)
    };
    let mut surfaces = OsSurfaceOverrides::default();
    surfaces.window = surface(window, text);
    surfaces.button = surface(face, button);
    let mut colours = OsColors::default();
    colours.surfaces = Some(surfaces);
    colours.selection = Some(OsSelectionColors::new(highlight, marked, None, None));
    colours.disabled_text = grey;
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Dark, Contrast::High), colours)];
    Theme::preset(Preset::Windows11)
        .with_system_overrides(system)
        .resolve(&ThemeContext::dark().with_contrast(Contrast::High))
}

/// What `tree.highlight` and `tree.selection_indicator` state stands in a
/// tree's row in the list's place, in every state, and the rest is the
/// list's: under windows-11's contrast theme the fill and the outline, and
/// in light the fill of a disabled tree's selected row (E150, E152).
#[test]
fn a_trees_own_highlight_lies_over_the_lists() {
    use native_theme::PartStated;
    let light = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let [hover, pressed, selected, disabled] = [
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::SELECTED,
        WidgetState::DISABLED,
    ];
    let mut fills = [0; 2];
    for (theme, r) in [contrast_windows(), light].into_iter().enumerate() {
        for state in [
            WidgetState::NONE,
            hover,
            pressed,
            disabled,
            selected,
            selected | hover,
            selected | pressed,
            selected | disabled,
        ] {
            let query = ListQuery::new(state);
            for (drawn, own, list) in [
                (
                    highlight_in_tree(&r, query),
                    r.tree.highlight(state),
                    r.list.highlight(query),
                ),
                (
                    bar_in_tree(&r, query),
                    r.tree.selection_indicator(state),
                    r.list.selection_indicator(query),
                ),
            ] {
                let what = format!("{theme}, {state:?}");
                let of = |property| {
                    if own.stated.contains(property) {
                        &own
                    } else {
                        &list
                    }
                };
                assert_eq!(drawn.fill, of(PartStated::FILL).fill, "{what}");
                assert_eq!(drawn.stroke, of(PartStated::STROKE).stroke, "{what}");
                assert_eq!(drawn.corners, of(PartStated::CORNERS).corners, "{what}");
                let margin = of(PartStated::MARGIN_LEFT).margin.left;
                assert_eq!(drawn.margin.left, margin, "{what}");
                assert!(drawn.stated.contains(list.stated | own.stated), "{what}");
            }
            let changed = highlight_in_tree(&r, query).fill != r.list.highlight(query).fill;
            if let Some(count) = fills.get_mut(theme) {
                *count += usize::from(changed);
            }
        }
    }
    let [contrast, light] = fills;
    assert!(contrast > 0, "the contrast theme's rows are the list's");
    assert_eq!(light, 1, "a disabled tree's selected row alone");
}

/// E152 as it is drawn: under windows-11's contrast theme a selected row of
/// a tree is outlined on the window's ground, where a list's is filled; and
/// in light a disabled tree's selected row has no fill where a disabled
/// list's has one. By the list's look the two would be drawn alike.
#[gpui::test]
fn windowss_tree_rows_are_drawn_by_their_own_highlight(base: &mut TestAppContext) {
    let light = preset_resolved(Preset::Windows11, &ThemeContext::light());
    // The fills and the lines drawn across the row.
    let across = |r: &ResolvedTheme, tree: bool, disabled: bool| {
        let mut app = base.new_app();
        let cx = window_with_preset_resolved(
            &mut app,
            r,
            Box::new(move |_, _| {
                let row = ListRow::new("row").selected(true).view_disabled(disabled);
                let row = if tree {
                    row.tree(first_level(false))
                } else {
                    row
                };
                div()
                    .w(px(WIDE))
                    .child(row.child("Name"))
                    .into_any_element()
            }),
        );
        let away = point(px(390.), px(390.));
        cx.simulate_mouse_move(away, None, Modifiers::none());
        redraw(cx);
        repaint(cx);
        cx.update(|window, _| {
            let wide = WIDE * 0.5 * window.scale_factor();
            let quads = part_quads(window).into_iter();
            let quads = quads.filter(|quad| quad.bounds.size.width.0 > wide);
            let (mut fills, mut lines) = (Vec::new(), Vec::new());
            for quad in quads {
                fills.extend(quad.background.as_solid().filter(|fill| fill.a > 0.));
                let line = Some(quad.border_color).filter(|line| line.a > 0.);
                lines.extend(line.filter(|_| quad.border_widths.top.0 > 0.));
            }
            (fills, lines)
        })
    };
    let has = |found: &[Hsla], want: Hsla| found.iter().any(|is| super::button::same(*is, want));

    let contrast = contrast_windows();
    let chosen = ListQuery::new(WidgetState::SELECTED);
    let fill = crate::fill_of(&contrast.list.highlight(chosen), "list.highlight");
    let fill = fill.ok().flatten().expect("a list's chosen row is filled");
    let (fills, _) = across(&contrast, false, false);
    assert!(has(&fills, fill), "precondition: a list's row, {fills:?}");
    let (fills, lines) = across(&contrast, true, false);
    assert!(!has(&fills, fill), "a tree's row is filled: {fills:?}");
    assert!(has(&lines, fill), "a tree's row is outlined: {lines:?}");

    let (of_list, _) = across(&light, false, true);
    let (of_tree, _) = across(&light, true, true);
    assert_eq!(of_tree.len() + 1, of_list.len(), "{of_tree:?}, {of_list:?}");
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
