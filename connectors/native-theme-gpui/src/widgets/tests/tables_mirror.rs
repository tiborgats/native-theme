//! A table laid in the layout direction (kde-more.md K246, K248):
//! [`TableMirror`] over a [`TableSource`] of three columns of different
//! widths, under kde-breeze light, read from the laid boxes.

use gpui::{Entity, Modifiers, MouseButton, Point, prelude::FluentBuilder as _};
use gpui_component::table::{Column, TableEvent, TableState};

use super::*;

/// The columns' widths, by the application's index.
const WIDTHS: [f32; 3] = [120., 90., 60.];

/// The debug selectors of the columns' header contents.
const HEADS: [&str; 3] = ["mirror-head-0", "mirror-head-1", "mirror-head-2"];

/// The debug selectors of the contents of the first row's cells.
const CELLS: [&str; 3] = ["mirror-cell-0", "mirror-cell-1", "mirror-cell-2"];

/// The debug selector of the room the table is laid in.
const ROOM: &str = "mirror-room";

/// The paddings a column with its own lays on each side, less than
/// component's at the default size, which then ends the column's content
/// short of them for its sort icon (`TableState::render_th`, `offset_pr`).
const OWN_PADDING: f32 = 2.;

/// The width of every column's content a fit asks: one that no whole
/// device pixel holds.
const FIT: f32 = 57.3;

/// The debug selector of the first row.
const ROW: &str = "mirror-row-0";

/// What a [`Three`] was asked, by the application's indices.
#[derive(Default)]
struct Asked {
    sorts: Vec<usize>,
    moves: Vec<(usize, usize)>,
    visible: Vec<std::ops::Range<usize>>,
}

/// A table of three rows of three columns, [`WIDTHS`] wide, sortable,
/// pinning the first at the start and grouping the columns as its
/// [`Room`] says, recording what it is asked.
struct Three {
    room: Room,
    asked: Rc<RefCell<Asked>>,
}

impl TableSource for Three {
    fn columns_count(&self, _: &App) -> usize {
        WIDTHS.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        3
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        let width = self.room.widths.get(col_ix).copied().unwrap_or_default();
        let column = Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(width));
        let column = if self.room.sortable || (self.room.last_sorts && col_ix + 1 == WIDTHS.len()) {
            column.sortable()
        } else {
            column
        };
        let column = if self.room.padded && col_ix == 1 {
            column.paddings(gpui::Edges::all(px(OWN_PADDING)))
        } else {
            column
        };
        if self.room.fixed && col_ix == 0 {
            column.fixed_left()
        } else {
            column
        }
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        _: gpui_component::table::ColumnSort,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) {
        self.asked.borrow_mut().sorts.push(col_ix);
    }

    fn fit_column(
        &mut self,
        _: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> Option<Pixels> {
        Some(px(self.room.fit))
    }

    fn move_column(
        &mut self,
        col_ix: usize,
        to_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) {
        self.asked.borrow_mut().moves.push((col_ix, to_ix));
    }

    fn visible_columns_changed(
        &mut self,
        visible_range: std::ops::Range<usize>,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) {
        self.asked.borrow_mut().visible.push(visible_range);
    }

    fn row_headers(&self, _: &App) -> bool {
        self.room.strip
    }

    fn group_headers(&self, _: &App) -> Option<Vec<Vec<gpui_component::table::ColumnGroup>>> {
        use gpui_component::table::ColumnGroup;
        self.room.grouped.then(|| {
            let mut row = vec![ColumnGroup::new("A", 2)];
            if !self.room.partly {
                row.push(ColumnGroup::new("B", 1));
            }
            vec![row]
        })
    }

    fn render_group_th(
        &mut self,
        label: &gpui::SharedString,
        _: usize,
        width: Pixels,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        let selector = match label.as_ref() {
            "A" => "mirror-group-a",
            "B" => "mirror-group-b",
            _ => "mirror-group-none",
        };
        div()
            .debug_selector(move || selector.into())
            .w(width)
            .h_full()
            .flex_shrink_0()
            .child(label.clone())
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(("row", row_ix))
            .when(row_ix == 0, |row| row.debug_selector(|| ROW.into()))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        div()
            .debug_selector(move || HEADS[col_ix].into())
            .size_full()
            .child(format!("Column {col_ix}"))
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        div()
            .when(row_ix == 0, |cell| {
                cell.debug_selector(move || CELLS[col_ix].into())
            })
            .size_full()
            .child(format!("Cell {row_ix} {col_ix}"))
    }
}

/// The table's state, held for the test.
type Held = Rc<RefCell<Option<Entity<TableState<TableMirror<Three>>>>>>;

/// The room a test lays the table in, and the table's options.
#[derive(Clone, Copy)]
struct Room {
    /// Its width.
    width: f32,
    /// Whether the table is in a [`TablePlace`]; else it fills the room
    /// without a border.
    placed: bool,
    /// [`TablePlace::bordered`], where given.
    bordered: Option<bool>,
    /// `TableState::cell_selectable`.
    cells: bool,
    /// `TableState::col_resizable`.
    resizable: bool,
    /// Whether the columns sort.
    sortable: bool,
    /// Whether the first column is pinned at the start.
    fixed: bool,
    /// Whether the columns are grouped, the first two under "A" and the
    /// third under "B".
    grouped: bool,
    /// Whether the grouped columns are the first two alone, under "A".
    partly: bool,
    /// Whether column 1 lays its own paddings, [`OWN_PADDING`] a side.
    padded: bool,
    /// Whether the application turns component's pinning off
    /// (`TableState::col_fixed`) once the state is made.
    unpinned: bool,
    /// The application's column the application scrolls to itself once the
    /// state is made, before the first frame (`TableState::scroll_to_col`).
    scrolled_to: Option<usize>,
    /// Whether that scroll goes through [`TableMirror::scroll_to_column`],
    /// not `TableState::scroll_to_col`.
    by_mirror: bool,
    /// Whether the window starts right to left.
    rtl: bool,
    /// The theme's preset, in its light scheme.
    preset: Preset,
    /// Whether no 0.8.0 theme is installed, the preset unused.
    unthemed: bool,
    /// [`TableSource::row_headers`].
    strip: bool,
    /// The columns' widths, [`WIDTHS`] unless a test says otherwise.
    widths: [f32; 3],
    /// The width of every column's content a fit asks, [`FIT`] unless a
    /// test says otherwise.
    fit: f32,
    /// Whether the last column alone sorts, where `sortable` is not set.
    last_sorts: bool,
    /// `list.header_min_section_size` patched into the preset, where given.
    least_section: Option<f32>,
}

impl Room {
    /// A [`TablePlace`] `width` wide, right to left, under kde-breeze.
    fn placed(width: f32) -> Self {
        Self {
            preset: Preset::KdeBreeze,
            width,
            placed: true,
            bordered: None,
            cells: false,
            resizable: true,
            sortable: false,
            fixed: false,
            grouped: false,
            partly: false,
            padded: false,
            unpinned: false,
            scrolled_to: None,
            by_mirror: false,
            rtl: true,
            unthemed: false,
            strip: true,
            widths: WIDTHS,
            fit: FIT,
            last_sorts: false,
            least_section: None,
        }
    }
}

/// A window under `room`'s preset, light, right to left where `room` says,
/// drawing [`Three`] through a [`TableMirror`] in `room`, after its first
/// frame; what the table was asked is told in `asked`.
fn mirror_window_asked(
    cx: &mut TestAppContext,
    room: Room,
    held: Held,
    asked: Rc<RefCell<Asked>>,
) -> &mut VisualTestContext {
    let direction = if room.rtl {
        gpui_base::LayoutDirection::Rtl
    } else {
        gpui_base::LayoutDirection::Ltr
    };
    cx.update(|cx| direction.set_global(cx));
    room_window(
        cx,
        room,
        Box::new(move |window, cx| {
            let asked = asked.clone();
            let state = window.use_keyed_state("mirror", cx, |window, cx| {
                let mut state = TableMirror::state(Three { room, asked }, window, cx);
                state.col_fixed = !room.unpinned;
                let mut state = state
                    .cell_selectable(room.cells)
                    .col_resizable(room.resizable);
                match room.scrolled_to {
                    Some(col) if room.by_mirror => {
                        TableMirror::scroll_to_column(&mut state, col, cx);
                    }
                    Some(col) => {
                        let laid = state.delegate().column_at(col, cx);
                        state.scroll_to_col(laid, cx);
                    }
                    None => {}
                }
                state
            });
            *held.borrow_mut() = Some(state.clone());
            let table = TableMirror::data_table(&state, cx);
            let table = if room.placed {
                let parts = TableParts::of(cx, gpui_component::Size::default());
                // The place gives the table its border where asked, the
                // table's own `true` taken back where not.
                let place = TablePlace::new(&state, &parts, table.bordered(true), cx);
                match room.bordered {
                    Some(bordered) => place.bordered(bordered).into_any_element(),
                    None => place.into_any_element(),
                }
            } else {
                table.bordered(false).into_any_element()
            };
            div()
                .debug_selector(|| ROOM.into())
                .w(px(room.width))
                .h(px(200.))
                .child(table)
                .into_any_element()
        }),
    )
}

/// A window drawing `build` under `room`'s preset, light, its
/// `least_section` patched in where given; with no theme where `room` is
/// unthemed.
fn room_window(cx: &mut TestAppContext, room: Room, build: Build) -> &mut VisualTestContext {
    match room.least_section {
        Some(least) if !room.unthemed => window_with_resolved(
            cx,
            room.preset,
            ThemeContext::light(),
            |r| r.list.header_min_section_size = Some(least),
            build,
        ),
        _ => window_with(
            cx,
            (!room.unthemed).then_some((room.preset, ThemeContext::light())),
            build,
        ),
    }
}

/// [`mirror_window_asked`], what the table is asked not told.
fn mirror_window(cx: &mut TestAppContext, room: Room, held: Held) -> &mut VisualTestContext {
    mirror_window_asked(cx, room, held, Rc::default())
}

/// The column index each column's header tells assistive technology, by
/// the application's column, from the window's accessibility tree.
fn told_column_indices(cx: &mut VisualTestContext) -> Vec<Option<u64>> {
    cx.simulate_accessibility_activation();
    redraw(cx);
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("the tree is built");
    let tree: serde_json::Value = serde_json::from_str(&json).expect("the tree is json");
    let heads: Vec<_> = tree["nodes"]
        .as_object()
        .expect("the tree has nodes")
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["role"] == "ColumnHeader")
        .collect();
    (0..WIDTHS.len())
        .map(|col| {
            let name = format!("Column {col}");
            heads
                .iter()
                .find(|aria| aria["label"].as_str() == Some(name.as_str()))
                .and_then(|aria| aria["column_index"].as_u64())
        })
        .collect()
}

/// The trial of the limits row "gpui's tables right to left, a screen
/// reader": gpui-component tells each column the index it lays it at,
/// counted from the left (`TableState::render_th` and `a11y_cell`,
/// `aria_column_index(col_ix)`, on its own element round the delegate's
/// content), so right to left the application's first column, laid at the
/// right, is told as the last. The mirror maps the label it is asked for
/// ([`TableMirror`]'s `cell_label`) but is never asked the index.
#[gpui::test]
fn right_to_left_a_columns_told_index_is_its_laid_one(cx: &mut TestAppContext) {
    let rtl = mirror_window(cx, Room::placed(400.), Held::default());
    assert_eq!(
        told_column_indices(rtl),
        [Some(2), Some(1), Some(0)],
        "right to left"
    );
}

/// Left to right the told index is the application's column.
#[gpui::test]
fn left_to_right_a_columns_told_index_is_its_own(cx: &mut TestAppContext) {
    let ltr = mirror_window(
        cx,
        Room {
            rtl: false,
            ..Room::placed(400.)
        },
        Held::default(),
    );
    assert_eq!(told_column_indices(ltr), [Some(0), Some(1), Some(2)]);
}

/// The header's separators in a [`TablePlace`] as `QHeaderView` draws them
/// under Breeze (probe H, K458; probe G10, K454; K163): every section
/// but the last draws one, the empty area beside the columns one at its
/// edge against them, unclipped. Left to right a section's on its last
/// column, the empty area's on its first (x 101 and 199 in the probe's
/// header: no double line after the last section). Right to left the
/// empty area's on the column past its edge against the sections, as
/// `QHeaderView` lays its rect one pixel wider, and a section's on its rect
/// one pixel
/// right of its place, below 1 on the section's first device column at
/// every scale, where KDE's clip leaves it out at some (limits, 'gpui's
/// tables right to left below 1, a section's separator'). Below 1 each at
/// the scale's share of its colour, the empty area's too (review 15, M3:
/// it was drawn whole).
#[gpui::test]
fn the_header_separators_lie_as_breezes_in_both_directions(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let query = native_theme::ListQuery::new(native_theme::WidgetState::NONE).variant(
        native_theme::ListKind {
            variant: native_theme::ListVariant::Table,
            alternate: false,
        },
    );
    let Ok(Some(separator)) =
        crate::fill_of(&r.list.header_separator(query), "list.header_separator")
    else {
        panic!("kde-breeze states the header's separator");
    };
    for rtl in [true, false] {
        for scale in [1.0_f32, 0.75, 0.5, 0.4, 0.3] {
            let mut app = base.clone();
            let (cx, _) = parted_three_window(&mut app, rtl, false, Rc::default());
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let heads = [column_box(cx, 0), column_box(cx, 1), column_box(cx, 2)];
            let area = bounds(cx, "native-table-place-rest");
            let device = |x: Pixels| (f32::from(x) * scale).round();
            let share = if scale < 1.0 { scale } else { 1.0 };
            // The box is as wide as gpui lays the columns, halves toward
            // zero; right to left the empty area's line stays where the
            // columns' unrounded sum, rounded up, puts the box's edge.
            let rounded = WIDTHS.map(|w| ((w * scale).abs() - 0.5).ceil());
            let laid: f32 = rounded.iter().sum();
            let shift = (WIDTHS.iter().sum::<f32>() * scale).ceil() - laid;
            let mut want = vec![if rtl {
                device(area.right()) - shift
            } else {
                device(area.left())
            }];
            for (col, head) in heads[..2].iter().enumerate() {
                if !rtl {
                    want.push(device(head.right()) - 1.0);
                } else if scale >= 1.0 {
                    want.push(device(head.left()) + scale);
                } else {
                    // The section's first device column: the box's edge
                    // and the sections after it in the application's
                    // order, which stand left of it, as gpui lays them.
                    let after: f32 = rounded.iter().skip(col + 1).sum();
                    want.push(device(area.right()) + after);
                }
            }
            want.sort_by(f32::total_cmp);
            let middle = bounds(cx, TITLES[0]).center().y.scale(scale);
            let mut lines: Vec<_> = cx.update(|window, _| {
                scene_quads(window)
                    .into_iter()
                    .filter(|q| q.bounds.top() <= middle && q.bounds.bottom() >= middle)
                    .filter(|q| q.bounds.size.height > q.bounds.size.width)
                    .filter_map(|q| {
                        let c = q.background.as_solid()?;
                        ((c.h, c.s, c.l) == (separator.h, separator.s, separator.l)).then_some((
                            q.bounds.left().0.round(),
                            q.bounds.size.width.0.round(),
                            c.a,
                        ))
                    })
                    .collect()
            });
            lines.sort_by(|a, b| a.0.total_cmp(&b.0));
            let got: Vec<_> = lines.iter().map(|(left, ..)| *left).collect();
            assert_eq!(
                got, want,
                "right to left {rtl} at {scale}: the lines' columns, {lines:?}"
            );
            for (left, wide, alpha) in lines {
                assert_eq!(
                    (wide, alpha),
                    (scale.max(1.0).round(), separator.a * share),
                    "right to left {rtl} at {scale}: the line at {left}"
                );
            }
        }
    }
}

/// Qt's item view's keys are kde-breeze's alone (`list.interaction`
/// `QtItemView`, K267): with it unstated the table claims no key and keeps
/// no current cell, and component's `DataTable` takes Up and Down itself,
/// Down selecting the first row and then each next, Up the one before.
#[gpui::test]
fn without_qts_item_view_the_tables_own_keys_move_its_selection(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert!(r.list.interaction.is_some(), "precondition");
    r.list.interaction = None;
    let mut app = base.clone();
    let (cx, state) = rows_window_under(&mut app, &r, (Some(12), px(200.)));
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    redraw(cx);
    let mut selected = Vec::new();
    for key in ["down", "down", "down", "up"] {
        cx.simulate_keystrokes(key);
        redraw(cx);
        selected.push(cx.update(|_, cx| state.read(cx).selection()));
    }
    assert_eq!(selected, [Row(0), Row(1), Row(2), Row(1)]);
    let current = cx.update(|_, cx| state.read(cx).delegate().current().get());
    assert_eq!(current, None, "no current cell of Qt's");
}

/// With `list.interaction` unstated the presses are `DataTable`'s own, none
/// of Qt's item view's: Control with a press on the selected row keeps it
/// selected (component selects on a modified click), not turned over; a
/// right press marks its row for the context menu and a middle press does
/// nothing, neither selecting; and two presses pair only as the platform
/// counts them (`click_count`), a press outside the table included, the
/// connector pairing none itself.
#[gpui::test]
fn without_qts_item_view_the_presses_are_the_tables_own(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.list.interaction = None;
    let mut app = base.clone();
    let (cx, state) = rows_window_under(&mut app, &r, (Some(12), px(200.)));
    let doubles: Rc<RefCell<Vec<usize>>> = Rc::default();
    let told = doubles.clone();
    cx.update(|_, cx| {
        cx.subscribe(&state, move |_, event: &TableEvent, _| {
            if let TableEvent::DoubleClickedRow(row) = event {
                told.borrow_mut().push(*row);
            }
        })
        .detach();
    });
    let selection = |cx: &mut VisualTestContext| {
        redraw(cx);
        cx.update(|_, cx| state.read(cx).selection())
    };
    let press = |cx: &mut VisualTestContext, at, button, modifiers, count| {
        cx.simulate_event(gpui::MouseDownEvent {
            button,
            position: at,
            modifiers,
            click_count: count,
            first_mouse: false,
        });
        cx.simulate_event(gpui::MouseUpEvent {
            button,
            position: at,
            modifiers,
            click_count: count,
        });
    };
    let two = centre(bounds(cx, parted_cell(2, 1)));
    press(cx, two, MouseButton::Left, Modifiers::none(), 1);
    assert_eq!(selection(cx), Row(2), "a press");
    press(cx, two, MouseButton::Left, Modifiers::control(), 1);
    assert_eq!(
        selection(cx),
        Row(2),
        "Control with a press on the selected row"
    );

    let one = centre(bounds(cx, parted_cell(1, 1)));
    for button in [MouseButton::Right, MouseButton::Middle] {
        press(cx, one, button, Modifiers::none(), 1);
        assert_eq!(selection(cx), Row(2), "{button:?}");
    }
    assert_eq!(
        cx.update(|_, cx| state.read(cx).right_clicked_row()),
        Some(1),
        "the row the context menu is for"
    );

    press(cx, two, MouseButton::Left, Modifiers::none(), 1);
    wait_ms(cx, 100);
    press(cx, two, MouseButton::Left, Modifiers::none(), 1);
    redraw(cx);
    assert!(doubles.borrow().is_empty(), "two single presses");
    let outside = gpui::point(two.x, px(260.));
    press(cx, outside, MouseButton::Left, Modifiers::none(), 1);
    press(cx, two, MouseButton::Left, Modifiers::none(), 2);
    redraw(cx);
    assert_eq!(*doubles.borrow(), [2], "the platform's second press");
    assert_eq!(selection(cx), Row(2));
    let current = cx.update(|_, cx| state.read(cx).delegate().current().get());
    assert_eq!(current, None, "no current cell of Qt's");
}

/// Under every preset that states no `list.interaction`, whose table's keys
/// and presses are `DataTable`'s own, a disabled row is never selected, as
/// gpui-component's `List` selects no disabled item: a press on it gives
/// the table the focus alone, and the keys that would go to it go on to the
/// next enabled row, round the table's end where it loops, and from the
/// table's end back; in a table that selects cells too.
#[gpui::test]
fn without_qts_item_view_a_disabled_row_is_never_selected(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{self, Cell as One, None as Nothing, Row};
    fn told(cx: &mut VisualTestContext, state: &PartedState) -> TableSelection {
        redraw(cx);
        cx.update(|_, cx| state.read(cx).selection())
    }
    let mut seen = 0;
    for &preset in Preset::ALL {
        let r = preset_resolved(preset, &ThemeContext::light());
        if r.list.interaction.is_some() {
            continue;
        }
        seen += 1;
        for (disabled, loops, keys) in [
            (
                1,
                false,
                vec![
                    ("down", Row(0)),
                    ("down", Row(2)),
                    ("up", Row(0)),
                    ("up", Row(0)),
                ],
            ),
            (
                0,
                false,
                vec![
                    ("down", Row(1)),
                    ("up", Row(1)),
                    ("end", Row(11)),
                    ("home", Row(1)),
                    ("down", Row(2)),
                    ("pageup", Row(1)),
                ],
            ),
            (0, true, vec![("up", Row(11)), ("down", Row(1))]),
            (
                11,
                false,
                vec![
                    ("end", Row(10)),
                    ("down", Row(10)),
                    ("up", Row(9)),
                    ("pagedown", Row(10)),
                ],
            ),
            (11, true, vec![("up", Row(10)), ("down", Row(0))]),
        ] {
            let mut app = base.clone();
            app.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
            let held: Rc<RefCell<Option<PartedState>>> = Rc::default();
            let size = (Some(12), px(200.));
            let build = rows_build(Some(disabled), size, px(400.), held.clone());
            let cx = window_with_preset_resolved(&mut app, &r, build);
            let state = held.borrow().clone().expect("the table was drawn");
            cx.update(|window, cx| {
                window.activate_window();
                state.update(cx, |table, _| table.loop_selection = loops);
            });
            cx.run_until_parked();
            redraw(cx);
            if disabled < 3 {
                let at = centre(bounds(cx, parted_cell(disabled, 1)));
                cx.simulate_click(at, Modifiers::none());
                assert_eq!(told(cx, &state), Nothing, "{preset:?}, a press on it");
            }
            let focus = cx.update(|_, cx| gpui::Focusable::focus_handle(state.read(cx), cx));
            if disabled < 3 {
                assert!(
                    cx.update(|window, _| focus.is_focused(window)),
                    "{preset:?}, the press gives the focus"
                );
            }
            cx.update(|window, cx| focus.focus(window, cx));
            for (key, want) in keys {
                cx.simulate_keystrokes(key);
                assert_eq!(told(cx, &state), want, "{preset:?}, {key} by {disabled}");
            }
            if disabled != 1 {
                continue;
            }
            cx.update(|_, cx| {
                state.update(cx, |table, cx| {
                    table.cell_selectable = true;
                    table.set_selected_cell(0, 1, cx);
                });
            });
            redraw(cx);
            cx.simulate_keystrokes("down");
            assert_eq!(told(cx, &state), One(2, 1), "{preset:?}, Down, cells");
            let at = centre(bounds(cx, parted_cell(1, 1)));
            cx.simulate_click(at, Modifiers::none());
            assert_eq!(told(cx, &state), One(2, 1), "{preset:?}, a press, cells");
            cx.simulate_keystrokes("up");
            assert_eq!(told(cx, &state), One(0, 1), "{preset:?}, Up, cells");
        }
    }
    assert!(seen > 0, "precondition: a preset states none");
}

/// `QHeaderView`'s line rules are kde-breeze's alone
/// (`list.header_line_placement` `AliasedClipped`, K721): with the
/// placement and `layout.raster_rule` unstated every section, the last one
/// too, draws its line at its end edge (its right, its left right to
/// left), as gpui-component's header cells do, the empty area none, and
/// below 1 each line keeps its whole colour.
#[gpui::test]
fn without_the_stated_placement_every_section_draws_its_line_at_its_end(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let query = native_theme::ListQuery::new(native_theme::WidgetState::NONE).variant(
        native_theme::ListKind {
            variant: native_theme::ListVariant::Table,
            alternate: false,
        },
    );
    let Ok(Some(separator)) =
        crate::fill_of(&r.list.header_separator(query), "list.header_separator")
    else {
        panic!("kde-breeze states the header's separator");
    };
    for rtl in [false, true] {
        for scale in [1.0_f32, 0.5] {
            let mut app = base.clone();
            let (cx, _) =
                parted_window_edited(&mut app, rtl, false, (false, 400.), Rc::default(), |r| {
                    r.list.header_line_placement = None;
                    r.layout.raster_rule = None;
                });
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let heads = [column_box(cx, 0), column_box(cx, 1), column_box(cx, 2)];
            let device = |x: Pixels| (f32::from(x) * scale).round();
            let line = (f32::from(px(1.)) * scale).max(1.0).round();
            let mut want: Vec<f32> = heads
                .iter()
                .map(|head| {
                    if rtl {
                        device(head.left())
                    } else {
                        device(head.right()) - line
                    }
                })
                .collect();
            want.sort_by(f32::total_cmp);
            let middle = bounds(cx, TITLES[0]).center().y.scale(scale);
            let mut lines: Vec<_> = cx.update(|window, _| {
                scene_quads(window)
                    .into_iter()
                    .filter(|q| q.bounds.top() <= middle && q.bounds.bottom() >= middle)
                    .filter(|q| q.bounds.size.height > q.bounds.size.width)
                    .filter_map(|q| {
                        let c = q.background.as_solid()?;
                        ((c.h, c.s, c.l) == (separator.h, separator.s, separator.l))
                            .then_some((q.bounds.left().0.round(), c.a))
                    })
                    .collect()
            });
            lines.sort_by(|a, b| a.0.total_cmp(&b.0));
            let got: Vec<_> = lines.iter().map(|(left, _)| *left).collect();
            assert_eq!(
                got, want,
                "right to left {rtl} at {scale}: the lines' columns, {lines:?}"
            );
            assert!(
                lines.iter().all(|(_, alpha)| *alpha == separator.a),
                "right to left {rtl} at {scale}: a line at a share, {lines:?}"
            );
        }
    }
}

/// Probe G10's header (K454): two sections, 102 and 97 wide, in a header
/// 260 wide at window x 10.
struct GTen {
    parts: TableParts,
}

impl TableSource for GTen {
    fn columns_count(&self, _: &App) -> usize {
        2
    }

    fn rows_count(&self, _: &App) -> usize {
        1
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        let width = if col_ix == 0 { 102. } else { 97. };
        Column::new(format!("g{col_ix}"), format!("Section {col_ix}")).width(px(width))
    }

    fn render_header(
        &mut self,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> gpui::Stateful<gpui::Div> {
        self.parts.header(div().id("header"))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        self.parts
            .head_cell(col_ix, div().child(format!("Section {col_ix}")))
            .last(col_ix == 1)
    }

    fn render_td(
        &mut self,
        _: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        self.parts
            .cell(div().size_full().child(format!("{col_ix}")), false)
    }
}

/// Probe G10, K454, by the probe's own figures: right to left, sections
/// 102 and 97 wide in a header 260 wide at window x 10, at scale 1 the
/// empty area's line on column 71 and the line between the sections on
/// column 169, and none other (at 13, 74 and 172); at 2 the empty area's
/// line on device columns 141 and 142 and the sections' cut to 338 alone.
/// Below 1, the probe's twelve readings (0.5 to 0.9, at 10 and 13): both
/// lines at every scale, where KDE leaves the sections' out at 0.5 and
/// 0.75 at 10 and at 0.8 and 0.9 at 13 (limits, 'gpui's tables right to
/// left below 1, a section's separator'), recorded here as gpui draws
/// them, the box as wide as gpui lays the sections: the empty area's on
/// KDE's column in 9 of 12, one left of it at 0.5 and 0.8 at 13 and 0.75
/// at 10; the sections' on KDE's column in 5 of the 8 readings where KDE
/// draws it, one device column left of it at 0.5 at 13, 0.8 at 10 and 0.9
/// at 10.
#[gpui::test]
fn right_to_left_the_header_lines_are_k454s(base: &mut TestAppContext) {
    // (scale, header at x, KDE's columns as read, gpui's columns).
    let readings: [(f32, f32, &[f32], [f32; 2]); 14] = [
        (1.0, 10.0, &[71., 169.], [71., 169.]),
        (1.0, 13.0, &[74., 172.], [74., 172.]),
        (0.5, 10.0, &[35.], [35., 84.]),
        (0.5, 13.0, &[37., 86.], [36., 85.]),
        (0.6, 10.0, &[42., 101.], [42., 101.]),
        (0.6, 13.0, &[44., 103.], [44., 103.]),
        (0.75, 10.0, &[53.], [52., 126.]),
        (0.75, 13.0, &[55., 129.], [55., 129.]),
        (0.7, 10.0, &[49., 118.], [49., 118.]),
        (0.7, 13.0, &[51., 120.], [51., 120.]),
        (0.8, 10.0, &[56., 135.], [56., 134.]),
        (0.8, 13.0, &[59.], [58., 136.]),
        (0.9, 10.0, &[63., 152.], [63., 151.]),
        (0.9, 13.0, &[66.], [66., 154.]),
    ];
    let mut off = Vec::new();
    for (scale, at, kde, gpui) in readings {
        let mut app = base.clone();
        let got = g_ten_columns(&mut app, at, scale);
        if got != gpui {
            off.push(format!(
                "{scale} at {at}: {got:?}, recorded {gpui:?}, KDE {kde:?}"
            ));
        }
        if scale >= 1.0 {
            assert_eq!(got, kde, "{scale} at {at}: as KDE");
        }
    }
    assert_eq!(off, Vec::<String>::new(), "gpui's columns");
    let mut app = base.clone();
    assert_eq!(
        g_ten_columns(&mut app, 10.0, 2.0),
        [141., 142., 338.],
        "at 2: the empty area's line 2 device columns, the sections' cut to 1"
    );
}

/// The device columns of the header's lines in probe G10's header, right
/// to left, at window x `at` and `scale`, each column of a line wider than
/// one device pixel listed.
fn g_ten_columns(cx: &mut TestAppContext, at: f32, scale: f32) -> Vec<f32> {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let parts = TableParts::of(cx, gpui_component::Size::default());
            let source_parts = parts.clone();
            let state = window.use_keyed_state("g-ten", cx, |window, cx| {
                TableMirror::state(
                    GTen {
                        parts: source_parts,
                    },
                    window,
                    cx,
                )
            });
            let table = TableMirror::data_table(&state, cx);
            let place = TablePlace::new(&state, &parts, table, cx).bordered(false);
            div()
                .pl(px(at))
                .child(
                    div()
                        .debug_selector(|| ROOM.into())
                        .w(px(260.))
                        .h(px(200.))
                        .child(TableLayer::new(place)),
                )
                .into_any_element()
        }),
    );
    cx.simulate_scale_factor_change(scale);
    redraw(cx);
    redraw(cx);
    let room = bounds(cx, ROOM);
    if scale >= 1.0 {
        assert_eq!(
            (room.left(), room.size.width),
            (px(at), px(260.)),
            "the header's place"
        );
    }
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Ok(Some(separator)) = crate::fill_of(
        &r.list.header_separator(table_at(WidgetState::NONE)),
        "list.header_separator",
    ) else {
        panic!("kde-breeze states the header's separator");
    };
    let middle = (room.top() + px(5.)).scale(scale);
    let mut got: Vec<f32> = cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .filter(|q| q.bounds.top() <= middle && q.bounds.bottom() >= middle)
            .filter(|q| q.bounds.size.height > q.bounds.size.width)
            .filter_map(|q| {
                let c = q.background.as_solid()?;
                ((c.h, c.s, c.l) == (separator.h, separator.s, separator.l)).then(|| {
                    let left = q.bounds.left().0.round();
                    let wide = q.bounds.size.width.0.round().max(1.0);
                    (0..wide as usize).map(move |i| left + i as f32)
                })
            })
            .flatten()
            .collect()
    });
    got.sort_by(f32::total_cmp);
    // Nothing is painted over the empty area's line, which lies on the
    // first column of the box beside it.
    if let Some(first) = got.first().copied() {
        let last = cx.update(|window, _| {
            let at = gpui::point(gpui::ScaledPixels(first + 0.5), middle);
            scene_quads(window)
                .into_iter()
                .filter(|q| q.bounds.contains(&at))
                .filter_map(|q| q.background.as_solid())
                .rfind(|c| c.a > 0.0)
        });
        let on_top =
            last.is_some_and(|c| (c.h, c.s, c.l) == (separator.h, separator.s, separator.l));
        assert!(on_top, "the line on top at {scale}: {last:?}");
    }
    got
}

/// The ruling's test 1 (K246): right to left in a room wider than the
/// columns the application's first column stands at the room's right
/// edge, the second at its left and the third left of that, header and
/// cells alike; the room before them is the header's empty area, drawn
/// with `list.header_rest`'s fill.
#[gpui::test]
fn right_to_left_the_first_column_stands_at_the_right(cx: &mut TestAppContext) {
    let cx = mirror_window(cx, Room::placed(400.), Held::default());
    redraw(cx);
    let room = bounds(cx, ROOM);
    let heads = [head(cx, 0), head(cx, 1), head(cx, 2)];
    assert_eq!(
        heads[0].right(),
        room.right(),
        "column 0 at the room's right"
    );
    assert_eq!(
        heads[1].right(),
        heads[0].left(),
        "column 1 left of column 0"
    );
    assert_eq!(
        heads[2].right(),
        heads[1].left(),
        "column 2 left of column 1"
    );
    for (col, cell) in CELLS.into_iter().enumerate() {
        let cell = bounds(cx, cell);
        assert_eq!(
            cell.right(),
            bounds(cx, HEADS[col]).right(),
            "column {col}'s cell under its header"
        );
    }
    // K256: a row ends at the columns.
    let row = bounds(cx, ROW);
    assert_eq!(
        (row.left(), row.right()),
        (heads[2].left(), room.right()),
        "the first row beyond the columns"
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let query = native_theme::ListQuery::new(native_theme::WidgetState::NONE).variant(
        native_theme::ListKind {
            variant: native_theme::ListVariant::Table,
            alternate: false,
        },
    );
    let rest = crate::fill_of(&r.list.header_rest(query), "list.header_rest")
        .ok()
        .flatten()
        .or_else(|| {
            crate::fill_of(&r.list.header(query), "list.header")
                .ok()
                .flatten()
        })
        .expect("kde-breeze fills the header");
    let area = bounds(cx, "native-table-place-rest");
    assert_eq!(
        (area.left(), area.right()),
        (room.left(), heads[2].left()),
        "the empty area from the room's left to column 2"
    );
    let filled = cx.update(|window, _| {
        let area = area.scale(window.scale_factor());
        scene_quads(window).into_iter().any(|q| {
            q.background.as_solid() == Some(rest)
                && q.bounds.left() == area.left()
                && q.bounds.right() == area.right()
        })
    });
    assert!(filled, "the empty area is not filled as list.header_rest");
}

/// The ruling's test 11: a placed table whose columns are narrower than
/// its room has nothing to scroll, and right to left its first column,
/// left to right its last, ends at its box's right edge, with no border
/// and selecting cells, whose strip of row headers the box makes room for
/// (with a border: [`a_bordered_place_keeps_the_tables_rounded_line`]).
#[gpui::test]
fn a_placed_table_has_nothing_to_scroll(base: &mut TestAppContext) {
    let rooms = [
        Room::placed(400.),
        Room {
            cells: true,
            ..Room::placed(400.)
        },
        Room {
            rtl: false,
            ..Room::placed(400.)
        },
        Room {
            rtl: false,
            cells: true,
            ..Room::placed(400.)
        },
    ];
    for (ix, room) in rooms.into_iter().enumerate() {
        let held = Held::default();
        let mut app = base.clone();
        let cx = mirror_window(&mut app, room, held.clone());
        redraw(cx);
        let state = held.borrow().clone().expect("the table was drawn");
        let most = cx.update(|_, cx| state.read(cx).horizontal_scroll_handle.max_offset());
        assert_eq!(most.x, px(0.), "room {ix}: the columns scroll");
        let place = bounds(cx, "native-table-place-box");
        // The column at the box's right edge: the first right to left,
        // then against the strip of row headers where it is shown.
        let right = if room.rtl { 0 } else { 2 };
        let edge = if room.rtl && room.cells {
            bounds(cx, "native-row-header-0").left()
        } else {
            place.right()
        };
        assert_eq!(
            head(cx, right).right(),
            edge,
            "room {ix}: column {right} not at the box's right edge"
        );
    }
}

/// A bordered place, in both directions and at scales 1, 1.5 and 2: the
/// table keeps component's rounded line round its own box, so no quad
/// within the box fills a corner square past the arc, and none at the
/// header's top corners inside the line (the header rounds them only in a
/// bordered table, `TableState::header_corner_radius`;
/// [`assert_round_corners`]), and the box fits the columns and
/// the line on each side, one device pixel at 1 and 1.5 and two at 2 (gpui
/// `round_stroke_to_device_pixel`), with nothing to scroll.
#[gpui::test]
fn a_bordered_place_keeps_the_tables_rounded_line(base: &mut TestAppContext) {
    for rtl in [false, true] {
        for (scale, line) in [(1.0_f32, 1.0_f32), (1.5, 1.0), (2.0, 2.0)] {
            let room = Room {
                bordered: Some(true),
                rtl,
                ..Room::placed(400.)
            };
            let held = Held::default();
            let mut app = base.clone();
            let cx = mirror_window(&mut app, room, held.clone());
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            redraw(cx);
            let what = format!("rtl {rtl}, scale {scale}");
            let s = cx.update(|window, _| window.scale_factor());
            assert_eq!(s, scale, "{what}: the window took the scale");
            let place = bounds(cx, "native-table-place-box");
            assert_round_corners(cx, place, line, &what);
            let state = held.borrow().clone().expect("the table was drawn");
            let most = cx.update(|_, cx| state.read(cx).horizontal_scroll_handle.max_offset());
            assert_eq!(most.x, px(0.), "{what}: the columns scroll");
            let (first, last) = if rtl { (2, 0) } else { (0, 2) };
            let device = |at: Pixels| f32::from(at) * s;
            assert!(
                (device(head(cx, first).left() - place.left()) - line).abs() < 1e-3
                    && (device(place.right() - head(cx, last).right()) - line).abs() < 1e-3,
                "{what}: the box {place:?} does not fit the columns and a {line} device px \
                 line: {:?} to {:?}",
                head(cx, first),
                head(cx, last),
            );
        }
    }
}

/// Review 19 of the gpui lane, M1: the box is as wide as gpui lays the
/// columns, each on whole device pixels: three columns 104 wide at 0.9 lay
/// 94 device pixels each, so the box is 282, where the sum rounded up,
/// ceil(280.8), left the table one device pixel to scroll; in both
/// directions.
#[gpui::test]
fn the_box_holds_the_columns_as_gpui_lays_them(base: &mut TestAppContext) {
    for rtl in [false, true] {
        let room = Room {
            rtl,
            widths: [104.; 3],
            ..Room::placed(400.)
        };
        let held = Held::default();
        let mut app = base.clone();
        let cx = mirror_window(&mut app, room, held.clone());
        cx.simulate_scale_factor_change(0.9);
        redraw(cx);
        redraw(cx);
        let state = held.borrow().clone().expect("the table was drawn");
        let most = cx.update(|_, cx| state.read(cx).horizontal_scroll_handle.max_offset());
        assert_eq!(most.x, px(0.), "rtl {rtl}: the columns scroll");
        let place = bounds(cx, "native-table-place-box");
        assert_eq!(
            (f32::from(place.size.width) * 0.9).round(),
            282.0,
            "rtl {rtl}: the box {place:?}"
        );
    }
}

/// Asserts that a point half a device pixel in from one of the corners of
/// `place`, a bordered table's box whose line is `line` device pixels wide,
/// or from one of the header's top corners inside that line, lies past the
/// arc of every quad painted within the box that holds it, so none fills it
/// square: the box at its four corners, the header at its two top ones,
/// the table's own quad, whose line lies there, left out of the header's.
/// A line at most two device pixels across is left out too, as no radius
/// rounds it, so a section separator scrolled across a corner is not
/// checked.
#[track_caller]
fn assert_round_corners(cx: &mut VisualTestContext, place: Bounds<Pixels>, line: f32, what: &str) {
    let corners = cx.update(|window, _| {
        let b = place.scale(window.scale_factor());
        let (l, t, r, btm) = (b.left().0, b.top().0, b.right().0, b.bottom().0);
        // What the quad shows, within its content mask.
        let shown = |q: &gpui::Quad| q.bounds.intersect(&q.content_mask.bounds);
        let within = |q: &gpui::Quad| {
            let s = shown(q);
            s.left().0 >= l - 1e-3
                && s.top().0 >= t - 1e-3
                && s.right().0 <= r + 1e-3
                && s.bottom().0 <= btm + 1e-3
        };
        let holds = |q: &gpui::Quad, x: f32, y: f32| {
            let s = shown(q);
            s.left().0 <= x && x <= s.right().0 && s.top().0 <= y && y <= s.bottom().0
        };
        let painted = |q: &gpui::Quad| {
            q.background.as_solid().is_some_and(|fill| fill.a > 0.)
                || (q.border_widths.top.0 > 0. && q.border_color.a > 0.)
        };
        // A line at most two device pixels across, which no radius rounds:
        // component's at a resizable column's edge.
        let line_across = |q: &gpui::Quad| q.bounds.size.width.0.min(q.bounds.size.height.0) <= 2.0;
        let quads: Vec<_> = scene_quads(window)
            .into_iter()
            .filter(|q| !line_across(q))
            .collect();
        // Whether `q`'s rounded shape covers (x, y), near its `corner`.
        let covers = |q: &gpui::Quad, corner: &str, x: f32, y: f32| {
            let (ql, qt, qr, qb) = (
                q.bounds.left().0,
                q.bounds.top().0,
                q.bounds.right().0,
                q.bounds.bottom().0,
            );
            let half = (q.bounds.size.width.0 / 2.).min(q.bounds.size.height.0 / 2.);
            let radius = match corner {
                "top left" => q.corner_radii.top_left.0,
                "top right" => q.corner_radii.top_right.0,
                "bottom right" => q.corner_radii.bottom_right.0,
                _ => q.corner_radii.bottom_left.0,
            }
            .min(half);
            let (cx, cy) = match corner {
                "top left" => (ql + radius, qt + radius),
                "top right" => (qr - radius, qt + radius),
                "bottom right" => (qr - radius, qb - radius),
                _ => (ql + radius, qb - radius),
            };
            let beyond_x = if corner.ends_with("left") {
                x < cx
            } else {
                x > cx
            };
            let beyond_y = if corner.starts_with("top") {
                y < cy
            } else {
                y > cy
            };
            !(beyond_x && beyond_y && (x - cx).powi(2) + (y - cy).powi(2) > radius.powi(2))
        };
        // The table's own quad, its ground and its line, round the box.
        let own = |q: &gpui::Quad| {
            (q.bounds.left().0 - l).abs() < 1e-3
                && (q.bounds.top().0 - t).abs() < 1e-3
                && (q.bounds.right().0 - r).abs() < 1e-3
        };
        let inner = line + 0.5;
        [
            ("the box's top left", "top left", l + 0.5, t + 0.5, false),
            ("the box's top right", "top right", r - 0.5, t + 0.5, false),
            (
                "the box's bottom right",
                "bottom right",
                r - 0.5,
                btm - 0.5,
                false,
            ),
            (
                "the box's bottom left",
                "bottom left",
                l + 0.5,
                btm - 0.5,
                false,
            ),
            (
                "the header's top left",
                "top left",
                l + inner,
                t + inner,
                true,
            ),
            (
                "the header's top right",
                "top right",
                r - inner,
                t + inner,
                true,
            ),
        ]
        .map(|(probe, corner, x, y, inside)| {
            let held: Vec<&gpui::Quad> = quads
                .iter()
                .filter(|q| within(q) && painted(q) && holds(q, x, y))
                .filter(|q| !(inside && own(q)))
                .collect();
            let square: Vec<_> = held
                .iter()
                .filter(|q| covers(q, corner, x, y))
                .map(|q| (q.bounds, q.corner_radii))
                .collect();
            (probe, held.len(), square)
        })
    });
    for (probe, held, square) in corners {
        assert!(held > 0, "{what}: nothing painted round {probe}");
        assert!(
            square.is_empty(),
            "{what}: a fill past the arc at {probe} corner: {square:?}"
        );
    }
}

/// K256's `list.rows_end_at_last_column`: left to right the place ends the
/// rows at the last column under kde-breeze and adwaita (gnome.md E58),
/// which state it `true`, and under macos-tahoe, which states nothing, the
/// table takes the room, the columns ending before its right edge; right to
/// left the box ends at the last column under each (limits.md).
#[gpui::test]
fn the_rows_end_at_the_last_column_where_the_theme_says(base: &mut TestAppContext) {
    for (preset, rtl, ends) in [
        (Preset::KdeBreeze, false, true),
        (Preset::Adwaita, false, true),
        (Preset::MacosTahoe, false, false),
        (Preset::KdeBreeze, true, true),
        (Preset::Adwaita, true, true),
        (Preset::MacosTahoe, true, true),
    ] {
        let room = Room {
            preset,
            rtl,
            ..Room::placed(400.)
        };
        let mut app = base.clone();
        let cx = mirror_window(&mut app, room, Held::default());
        redraw(cx);
        let place = bounds(cx, "native-table-place-box");
        let last = head(cx, 2);
        let what = format!("{preset:?}, rtl {rtl}");
        let end = if rtl {
            last.left() - place.left()
        } else {
            place.right() - last.right()
        };
        if ends {
            assert_eq!(
                end,
                px(0.),
                "{what}: the box does not end at the last column"
            );
        } else {
            assert_eq!(
                place.size.width,
                px(400.),
                "{what}: the table does not take the room"
            );
            assert!(end > px(0.), "{what}: the columns fill the room");
        }
    }
}

/// A shown grid stated without a line after the last column is not drawn:
/// each cell draws the line on its own far edge (limits.md).
#[test]
fn a_grid_without_a_line_after_the_last_column_is_unmapped() {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert!(crate::widgets::table_parts::TableLook::of(&r, false).is_ok());
    r.list.grid_line_after_last_column = Some(false);
    assert!(matches!(
        crate::widgets::table_parts::TableLook::of(&r, false),
        Err(crate::Unmapped("list.grid_line_after_last_column"))
    ));
}

/// The whole header cell of the application's column `col`: grown by
/// component's cell padding at the default size, its content's height and
/// as wide as the column's first cell, whose content no sort icon shares.
fn head(cx: &mut VisualTestContext, col: usize) -> Bounds<Pixels> {
    let (title, cell) = (bounds(cx, HEADS[col]), bounds(cx, CELLS[col]));
    let pad = gpui_component::Size::default().table_cell_padding();
    Bounds::from_corners(
        point(cell.left() - pad.left, title.top() - pad.top),
        point(cell.right() + pad.right, title.bottom() + pad.bottom),
    )
}

/// A press at `from`, a drag to `to_x` and a release there.
fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to_x: Pixels) {
    let to = point(to_x, from.y);
    cx.simulate_mouse_move(from, None, Modifiers::default());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    let half = point((from.x + to_x) / 2., from.y);
    cx.simulate_mouse_move(half, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    redraw(cx);
    redraw(cx);
}

/// The widths of every `TableEvent::ColumnWidthsChanged` the table emits,
/// as [`TableMirror::follow`] gives them.
fn widths_changed(cx: &mut VisualTestContext, held: &Held) -> Rc<RefCell<Vec<Vec<Pixels>>>> {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let state = held.borrow().clone().expect("the table was drawn");
    let kept = seen.clone();
    cx.update(|_, cx| {
        cx.subscribe(&state, move |state, event: &TableEvent, cx| {
            if !matches!(event, TableEvent::ColumnWidthsChanged(_)) {
                return;
            }
            let followed = state.update(cx, |table, cx| table.delegate_mut().follow(event, cx));
            if let TableEvent::ColumnWidthsChanged(widths) = followed {
                kept.borrow_mut().push(widths);
            }
        })
        .detach();
    });
    seen
}

/// The ruling's test 3 (K246): right to left a column's own handle lies at
/// its left edge, and a drag of it to the left widens the column by as
/// much, its right edge kept; the column at its left keeps its width and
/// moves with the edge. Dragged right past its least width it stops there. The
/// table tells the new widths once, at the release, which
/// [`TableMirror::follow`] gives in the application's order. The first
/// column has no handle at its right edge; the last has one at its left.
#[gpui::test]
fn right_to_left_a_boundary_resizes_the_column_at_its_right(cx: &mut TestAppContext) {
    let held = Held::default();
    let cx = mirror_window(cx, Room::placed(400.), held.clone());
    redraw(cx);
    let seen = widths_changed(cx, &held);
    let [zero, one] = [head(cx, 0), head(cx, 1)];
    assert_eq!(zero.size.width, px(WIDTHS[0]), "column 0 as given");
    assert!(
        cx.debug_bounds("native-table-resize-next-0").is_none(),
        "a handle at the first column's right edge"
    );
    assert!(
        cx.debug_bounds("native-table-resize-2").is_some(),
        "no handle at the last column's left edge"
    );

    let grip = point(zero.left() + px(2.), zero.center().y);
    drag(cx, grip, grip.x - px(30.));
    let [zero_after, one_after] = [head(cx, 0), head(cx, 1)];
    assert_eq!(
        zero_after.size.width,
        px(WIDTHS[0] + 30.),
        "column 0 widened"
    );
    assert_eq!(
        zero_after.right(),
        zero.right(),
        "column 0's right edge moved"
    );
    assert_eq!(one_after.size.width, one.size.width, "column 1's width");
    assert_eq!(
        one_after.right(),
        zero_after.left(),
        "column 1 left of column 0"
    );
    assert_eq!(
        *seen.borrow(),
        vec![vec![px(WIDTHS[0] + 30.), px(WIDTHS[1]), px(WIDTHS[2])]],
        "the widths told once, in the application's order"
    );
    let grip = point(zero_after.left() + px(2.), zero_after.center().y);
    cx.simulate_click(grip, Modifiers::default());
    redraw(cx);
    let state = held.borrow().clone().expect("the table was drawn");
    let selected = cx.update(|_, cx| state.read(cx).selected_col());
    assert_eq!(selected, None, "a click on the handle selected a column");
    assert_eq!(seen.borrow().len(), 1, "a click told new widths");

    let grip = point(zero_after.left() + px(2.), zero_after.center().y);
    drag(cx, grip, grip.x + px(400.));
    let least = Column::default().min_width;
    let zero_least = head(cx, 0);
    assert_eq!(
        zero_least.size.width, least,
        "column 0 below its least width"
    );
    assert_eq!(
        zero_least.right(),
        zero.right(),
        "column 0's right edge moved"
    );
    assert_eq!(seen.borrow().len(), 2, "the second release told");
}

/// The widths column 0 is told after drags of its handle in a table of
/// `room`, right to left, each from a press at a half pixel of the header's
/// view (the columns' scroll area), `by` pixels to the right, a negative
/// `by` to the left, by way of a place 5 to the left of the press, each
/// drag after the one before.
fn half_pixel_drags(cx: &mut TestAppContext, room: Room, by: &[f32]) -> Vec<Pixels> {
    let held = Held::default();
    let cx = mirror_window(cx, room, held.clone());
    redraw(cx);
    let seen = widths_changed(cx, &held);
    let state = state_of(&held);
    for step in by {
        let zero = head(cx, 0);
        let left = cx.update(|_, cx| state.read(cx).horizontal_scroll_handle.bounds().left());
        let inside = (f32::from(zero.left()) + 2.0 - f32::from(left)).floor();
        let from = point(left + px(inside + 0.5), zero.center().y);
        let to = point(from.x + px(*step), from.y);
        // gpui starts a drag only past its threshold (gpui
        // `elements/div.rs`, `DRAG_THRESHOLD`, 2 px): first 5 to the left.
        let started = point(from.x - px(5.), from.y);
        cx.simulate_mouse_move(from, None, Modifiers::default());
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(started, Some(MouseButton::Left), Modifiers::default());
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        redraw(cx);
        redraw(cx);
    }
    seen.borrow()
        .iter()
        .filter_map(|widths| widths.first().copied())
        .collect()
}

/// K1118: under kde-breeze, whose header is laid as `QHeaderView`'s
/// (`list.header_line_placement` `AliasedClipped`), right to left a dragged
/// edge changes the column by `r(x₀) − r(x)`, `x₀` and `x` the pointer's x
/// in the header's view at the press and now, not mirrored, `r(v)` =
/// `floor(v + 0.5)`: from a half pixel, 10.2 to the left widens the column
/// by 11, 0.4 to the right by none, 0.4 to the left by 1. Under a theme that
/// states no such header (adwaita) the column follows the pointer itself.
#[gpui::test]
fn right_to_left_a_qt_headers_edge_moves_by_rounded_pointer_places(base: &mut TestAppContext) {
    let moves = [-10.2, 0.4, -0.4];
    let mut app = base.clone();
    let rounded = half_pixel_drags(&mut app, Room::placed(400.), &moves);
    assert_eq!(
        rounded,
        vec![
            px(WIDTHS[0] + 11.),
            px(WIDTHS[0] + 11.),
            px(WIDTHS[0] + 12.)
        ],
        "kde-breeze: the widths told after each drag"
    );
    let mut app = base.clone();
    let room = Room {
        preset: Preset::Adwaita,
        ..Room::placed(400.)
    };
    let followed = half_pixel_drags(&mut app, room, &[-10.2]);
    assert_eq!(followed.len(), 1, "adwaita: one drag told: {followed:?}");
    assert!(
        followed
            .first()
            .is_some_and(|width| (f32::from(*width) - (WIDTHS[0] + 10.2)).abs() < 1e-3),
        "adwaita: the column follows the pointer: {followed:?}"
    );
}

/// Test 3's handles in a table whose columns sort and in one whose columns
/// do not resize: right to left a boundary keeps no handle at its left
/// beside a sort icon, which ends the cell there, and its own handle at
/// its right still resizes the column; a table made with component's
/// `TableState::col_resizable(false)` lays no handle and resizes nothing.
/// A column with paddings of its own, less than component's, whose content
/// component ends short of them for its sort icon, keeps the handle at its
/// right edge on the boundary with the column at its right, and a drag of
/// it widens that column.
#[gpui::test]
fn right_to_left_the_handles_follow_the_sort_icons_and_the_table(base: &mut TestAppContext) {
    let mut app = base.clone();
    let sorting = Room {
        sortable: true,
        ..Room::placed(400.)
    };
    let cx = mirror_window(&mut app, sorting, Held::default());
    redraw(cx);
    assert!(
        cx.debug_bounds("native-table-resize-next-1").is_none(),
        "a handle left of column 1's sort icon"
    );
    let zero = head(cx, 0);
    let grip = point(zero.left() + px(2.), zero.center().y);
    drag(cx, grip, grip.x - px(30.));
    assert_eq!(
        head(cx, 0).size.width,
        px(WIDTHS[0] + 30.),
        "sorting, column 0 widened by its own handle"
    );

    let mut app = base.clone();
    let fixed = Room {
        resizable: false,
        ..Room::placed(400.)
    };
    let cx = mirror_window(&mut app, fixed, Held::default());
    redraw(cx);
    for name in [
        "native-table-resize-0",
        "native-table-resize-1",
        "native-table-resize-2",
        "native-table-resize-next-1",
        "native-table-resize-next-2",
    ] {
        assert!(cx.debug_bounds(name).is_none(), "{name} laid");
    }
    let zero = head(cx, 0);
    let grip = point(zero.left() + px(2.), zero.center().y);
    drag(cx, grip, grip.x - px(30.));
    assert_eq!(
        head(cx, 0).size.width,
        px(WIDTHS[0]),
        "a column of a table whose columns do not resize resized"
    );

    let mut app = base.clone();
    let padded = Room {
        padded: true,
        ..Room::placed(400.)
    };
    let cx = mirror_window(&mut app, padded, Held::default());
    redraw(cx);
    let boundary = head(cx, 0).left();
    let band = bounds(cx, "native-table-resize-next-1");
    assert_eq!(
        band.right(),
        boundary,
        "own paddings, the band at column 1's right edge"
    );
    let grip = point(band.right() - px(2.), band.center().y);
    drag(cx, grip, grip.x - px(30.));
    assert_eq!(
        head(cx, 0).size.width,
        px(WIDTHS[0] + 30.),
        "own paddings, column 0 widened by the band at column 1's right edge"
    );
}

/// The ruling's test 4 (K246): right to left a table wider than its room
/// opens at the application's first column, which ends at the room's right
/// edge in the first frame; a resize of the column at its left keeps the
/// first column and the resized one's right edge where they were.
#[gpui::test]
fn right_to_left_a_wider_table_opens_at_its_first_column_and_resizes_in_place(
    cx: &mut TestAppContext,
) {
    let held = Held::default();
    let cx = mirror_window(cx, Room::placed(250.), held);
    let room = bounds(cx, ROOM);
    let zero = head(cx, 0);
    assert_eq!(
        zero.right(),
        room.right(),
        "column 0 at the room's right edge"
    );

    redraw(cx);
    let [zero, one] = [head(cx, 0), head(cx, 1)];
    let grip = point(one.left() + px(2.), one.center().y);
    drag(cx, grip, grip.x - px(30.));
    let [zero_after, one_after] = [head(cx, 0), head(cx, 1)];
    assert_eq!(
        one_after.size.width,
        px(WIDTHS[1] + 30.),
        "column 1 widened"
    );
    assert_eq!(zero_after, zero, "column 0 moved");
    assert_eq!(
        one_after.right(),
        one.right(),
        "column 1's right edge moved"
    );
}

/// The table's state.
fn state_of(held: &Held) -> Entity<TableState<TableMirror<Three>>> {
    held.borrow().clone().expect("the table was drawn")
}

/// The current cell, by the application's column.
fn current_cell(cx: &mut VisualTestContext, held: &Held) -> Option<(usize, usize)> {
    let state = state_of(held);
    cx.update(|_, cx| {
        let table = state.read(cx);
        let (row, laid) = table.selected_cell()?;
        Some((row, table.delegate().column_at(laid, cx)))
    })
}

/// The selected column, by the application's index.
fn current_column(cx: &mut VisualTestContext, held: &Held) -> Option<usize> {
    let state = state_of(held);
    cx.update(|_, cx| {
        let table = state.read(cx);
        let laid = table.selected_col()?;
        Some(table.delegate().column_at(laid, cx))
    })
}

/// Gives the table the keyboard focus, its window active.
fn focus_table(cx: &mut VisualTestContext, held: &Held) {
    let state = state_of(held);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    redraw(cx);
}

/// K256: right to left Left moves the current cell to the column at its
/// left on the screen, the application's next, and Right to its previous,
/// each stopping at the row's end; Home to the application's first
/// column, at the right, and End to its last, at the left; from a selected
/// column's first cell, the cell alone (K273).
#[gpui::test]
fn right_to_left_the_keys_move_the_current_cell_as_qt_does(cx: &mut TestAppContext) {
    let held = Held::default();
    let room = Room {
        cells: true,
        ..Room::placed(400.)
    };
    let cx = mirror_window(cx, room, held.clone());
    let state = state_of(&held);
    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            let laid = table.delegate().column_at(1, cx);
            table.set_selected_cell(0, laid, cx);
        });
    });
    focus_table(cx, &held);
    for (key, col) in [
        ("left", 2),
        ("left", 2),
        ("right", 1),
        ("right", 0),
        ("right", 0),
        ("end", 2),
        ("home", 0),
    ] {
        cx.simulate_keystrokes(key);
        redraw(cx);
        assert_eq!(
            current_cell(cx, &held),
            Some((0, col)),
            "{key}: the current cell's column"
        );
    }

    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            let laid = table.delegate().column_at(1, cx);
            table.set_selected_col(laid, cx);
        });
    });
    redraw(cx);
    // The chosen column's first cell is current (K273 (1)), and the keys
    // move from it, selecting the cell alone.
    for (key, col) in [("home", 0), ("end", 2)] {
        cx.simulate_keystrokes(key);
        redraw(cx);
        assert_eq!(current_column(cx, &held), None, "{key}: no column");
        assert_eq!(current_cell(cx, &held), Some((0, col)), "{key}: the cell");
    }
}

/// K256 left to right: Left and Right stop at the row's ends.
#[gpui::test]
fn left_to_right_left_and_right_stop_at_the_rows_ends(cx: &mut TestAppContext) {
    let held = Held::default();
    let room = Room {
        cells: true,
        rtl: false,
        ..Room::placed(400.)
    };
    let cx = mirror_window(cx, room, held.clone());
    let state = state_of(&held);
    cx.update(|_, cx| state.update(cx, |table, cx| table.set_selected_cell(0, 1, cx)));
    focus_table(cx, &held);
    for (key, col) in [
        ("left", 0),
        ("left", 0),
        ("right", 1),
        ("right", 2),
        ("right", 2),
    ] {
        cx.simulate_keystrokes(key);
        redraw(cx);
        assert_eq!(
            current_cell(cx, &held),
            Some((0, col)),
            "left to right {key}: the current cell's column"
        );
    }
}

/// K256 ("The same with `SelectRows`"): with a row selected, Left, Right,
/// Home and End keep it, right to left where `rtl`. One window a test: the
/// harness inits gpui-component for each window, which binds `DataTable`'s
/// keys again after the crate's.
fn a_selected_row_stays(cx: &mut TestAppContext, rtl: bool) {
    let held = Held::default();
    let room = Room {
        rtl,
        ..Room::placed(400.)
    };
    let cx = mirror_window(cx, room, held.clone());
    let state = state_of(&held);
    cx.update(|_, cx| state.update(cx, |table, cx| table.set_selected_row(1, cx)));
    focus_table(cx, &held);
    for key in ["left", "right", "home", "end"] {
        cx.simulate_keystrokes(key);
        redraw(cx);
        let selection = cx.update(|_, cx| state.read(cx).selection());
        assert_eq!(
            selection,
            gpui_component::table::TableSelection::Row(1),
            "right to left {rtl}, {key}: the selected row"
        );
    }
}

/// [`a_selected_row_stays`] left to right.
#[gpui::test]
fn left_to_right_a_selected_row_stays_under_the_keys(cx: &mut TestAppContext) {
    a_selected_row_stays(cx, false);
}

/// [`a_selected_row_stays`] right to left.
#[gpui::test]
fn right_to_left_a_selected_row_stays_under_the_keys(cx: &mut TestAppContext) {
    a_selected_row_stays(cx, true);
}

/// K256, K1182: right to left in a table that selects columns and not rows,
/// with nothing selected, the focus makes the application's first column,
/// at the right, current and selects nothing (K271 (1)); Home stays there,
/// End selects the last column, at the left, and Home from it the first.
#[gpui::test]
fn right_to_left_home_and_end_select_the_columns_at_the_ends(cx: &mut TestAppContext) {
    let held = Held::default();
    let cx = mirror_window(cx, Room::placed(400.), held.clone());
    let state = state_of(&held);
    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            table.row_selectable = false;
            table.clear_selection(cx);
        })
    });
    focus_table(cx, &held);
    for (key, current, selected) in [("home", 0, None), ("end", 2, Some(2)), ("home", 0, Some(0))] {
        cx.simulate_keystrokes(key);
        redraw(cx);
        assert_eq!(
            mirrors_current(cx, &held),
            Some((0, current)),
            "{key}: the current cell"
        );
        assert_eq!(
            current_column(cx, &held),
            selected,
            "{key}: the selected column"
        );
    }
}

/// The mirror's current cell, by the application's column.
fn mirrors_current(cx: &mut VisualTestContext, held: &Held) -> Option<(usize, usize)> {
    let state = state_of(held);
    cx.update(|_, cx| state.read(cx).delegate().current().get())
}

/// The table's selection, by the application's column.
fn selection_of(cx: &mut VisualTestContext, held: &Held) -> gpui_component::table::TableSelection {
    use gpui_component::table::TableSelection;
    let state = state_of(held);
    cx.update(|_, cx| {
        let table = state.read(cx);
        match table.selection() {
            TableSelection::Cell(row, laid) => {
                TableSelection::Cell(row, table.delegate().column_at(laid, cx))
            }
            other => other,
        }
    })
}

/// K271 (1), (2), (4), (5) and K273 (4) in a table that selects cells, left
/// to right and right to left: the focus with no current cell makes (0, 0)
/// current and unselected; the keys move the current cell and select it,
/// or do nothing where it would not move; Tab and Shift+Tab move along the
/// row and wrap, with Control selecting too, as the table selects one cell
/// (K294; K271 (5)'s Control and Tab, which leaves the selection, was
/// measured in a table that selects several); Control and Space toggle
/// the current cell's selection, which stays current; Space selects it.
/// Right to left Left goes to the next column and Right to the one before.
#[gpui::test]
fn a_tables_current_cell_moves_as_qts(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{Cell, None as Nothing};
    for rtl in [false, true] {
        let mut app = base.clone();
        let held = Held::default();
        let room = Room {
            cells: true,
            rtl,
            ..Room::placed(400.)
        };
        let cx = mirror_window(&mut app, room, held.clone());
        assert_eq!(
            mirrors_current(cx, &held),
            None,
            "rtl {rtl}: before the focus"
        );
        focus_table(cx, &held);
        redraw(cx);
        assert_eq!(
            mirrors_current(cx, &held),
            Some((0, 0)),
            "rtl {rtl}: the focus"
        );
        assert_eq!(selection_of(cx, &held), Nothing, "rtl {rtl}: unselected");
        let (next, before) = if rtl {
            ("left", "right")
        } else {
            ("right", "left")
        };
        let steps = [
            (next, (0, 1), Cell(0, 1)),
            (before, (0, 0), Cell(0, 0)),
            (before, (0, 0), Cell(0, 0)),
            ("end", (0, 2), Cell(0, 2)),
            ("home", (0, 0), Cell(0, 0)),
            ("down", (1, 0), Cell(1, 0)),
            ("pagedown", (2, 0), Cell(2, 0)),
            ("up", (1, 0), Cell(1, 0)),
            ("tab", (1, 1), Cell(1, 1)),
            ("tab", (1, 2), Cell(1, 2)),
            ("tab", (2, 0), Cell(2, 0)),
            ("shift-tab", (1, 2), Cell(1, 2)),
            ("ctrl-tab", (2, 0), Cell(2, 0)),
            ("ctrl-space", (2, 0), Nothing),
            ("ctrl-space", (2, 0), Cell(2, 0)),
            ("space", (2, 0), Cell(2, 0)),
            ("space", (2, 0), Cell(2, 0)),
            ("tab", (2, 1), Cell(2, 1)),
            ("tab", (2, 2), Cell(2, 2)),
            ("tab", (0, 0), Cell(0, 0)),
        ];
        for (key, at, selection) in steps {
            cx.simulate_keystrokes(key);
            redraw(cx);
            let what = format!("rtl {rtl}, {key}");
            assert_eq!(
                mirrors_current(cx, &held),
                Some(at),
                "{what}: the current cell"
            );
            assert_eq!(selection_of(cx, &held), selection, "{what}: the selection");
        }
    }
}

/// K271 (3), (6) and K273 (2), (5): a press with no current cell leaves none
/// current while the table keeps the focus; then every moving key selects
/// the first cell, and Space does nothing; replaced rows leave no current
/// cell, and Down then selects the first.
#[gpui::test]
fn a_press_on_no_cell_and_replaced_rows(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{Cell, None as Nothing, Row};
    for key in [
        "down", "up", "home", "end", "pagedown", "right", "left", "space",
    ] {
        let mut app = base.clone();
        let held = Held::default();
        let room = Room {
            cells: true,
            rtl: false,
            ..Room::placed(400.)
        };
        let cx = mirror_window(&mut app, room, held.clone());
        let state = state_of(&held);
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        let room = bounds(cx, ROOM);
        let below = gpui::point(room.left() + px(40.), room.bottom() - px(10.));
        cx.simulate_click(below, Modifiers::none());
        redraw(cx);
        assert!(
            cx.update(|window, cx| {
                gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window)
            }),
            "{key}: the press below the rows gives the table the focus"
        );
        assert_eq!(mirrors_current(cx, &held), None, "{key}: after the press");
        cx.simulate_keystrokes(key);
        redraw(cx);
        let (at, selection) = if key == "space" {
            (None, Nothing)
        } else {
            (Some((0, 0)), Cell(0, 0))
        };
        assert_eq!(mirrors_current(cx, &held), at, "{key}: the current cell");
        assert_eq!(selection_of(cx, &held), selection, "{key}: the selection");
    }

    let mut app = base.clone();
    let held = Held::default();
    let room = Room {
        rtl: false,
        ..Room::placed(400.)
    };
    let cx = mirror_window(&mut app, room, held.clone());
    let state = state_of(&held);
    focus_table(cx, &held);
    cx.simulate_keystrokes("down");
    redraw(cx);
    assert_eq!(mirrors_current(cx, &held), Some((1, 0)));
    state.update(cx, TableMirror::rows_replaced);
    redraw(cx);
    assert_eq!(mirrors_current(cx, &held), None, "replaced rows");
    assert_eq!(selection_of(cx, &held), Nothing, "replaced rows");
    cx.simulate_keystrokes("down");
    redraw(cx);
    assert_eq!(mirrors_current(cx, &held), Some((0, 0)), "Down after");
    assert_eq!(selection_of(cx, &held), Row(0), "Down after");
}

/// K293: with no current cell, after a press below the rows, Tab,
/// Shift+Tab, Control with Tab and with Shift and Tab, and Control with
/// Left, Right, Up, Down, Home and End make (0, 0) current and select it,
/// or its row, in a table that selects cells and in one that selects rows.
#[gpui::test]
fn with_no_current_cell_tab_and_control_keys_select_the_first(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{Cell, Row};
    let keys = [
        "tab",
        "shift-tab",
        "ctrl-tab",
        "ctrl-shift-tab",
        "ctrl-left",
        "ctrl-right",
        "ctrl-up",
        "ctrl-down",
        "ctrl-home",
        "ctrl-end",
    ];
    for cells in [true, false] {
        for key in keys {
            let mut app = base.clone();
            let held = Held::default();
            let room = Room {
                cells,
                rtl: false,
                ..Room::placed(400.)
            };
            let cx = mirror_window(&mut app, room, held.clone());
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
            let room = bounds(cx, ROOM);
            let below = gpui::point(room.left() + px(40.), room.bottom() - px(10.));
            cx.simulate_click(below, Modifiers::none());
            redraw(cx);
            let what = format!("cells {cells}, {key}");
            assert_eq!(mirrors_current(cx, &held), None, "{what}: after the press");
            cx.simulate_keystrokes(key);
            redraw(cx);
            assert_eq!(
                mirrors_current(cx, &held),
                Some((0, 0)),
                "{what}: the current cell"
            );
            let selection = if cells { Cell(0, 0) } else { Row(0) };
            assert_eq!(selection_of(cx, &held), selection, "{what}: the selection");
        }
    }
}

/// K293, K300: a right or a middle press on an enabled row acts as a
/// left one: in a table that selects rows it makes the cell pressed
/// current and selects its row, a right press still telling component's
/// table its row for the context menu; on a disabled row it changes
/// nothing; in a table that selects cells it makes the cell current and
/// selects it. Below the rows it gives the focus and makes nothing current,
/// and Down then selects the first cell or row (K293).
#[gpui::test]
fn a_right_or_middle_press_chooses_as_a_left_one(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{Cell, Row};
    for button in [MouseButton::Right, MouseButton::Middle] {
        let mut app = base.clone();
        let (cx, state) = rows_window(&mut app, Some(1));
        let press = |cx: &mut VisualTestContext, cell| {
            let at = centre(bounds(cx, cell));
            cx.simulate_mouse_down(at, button, Modifiers::none());
            cx.simulate_mouse_up(at, button, Modifiers::none());
        };
        press(cx, parted_cell(2, 1));
        assert_eq!(
            shown_rows(cx, &state),
            (Some((2, 1)), Row(2), false),
            "{button:?}"
        );
        assert!(
            cx.update(|window, cx| {
                gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window)
            }),
            "{button:?}: the focus"
        );
        if button == MouseButton::Right {
            assert_eq!(
                cx.update(|_, cx| state.read(cx).right_clicked_row()),
                Some(2),
                "the row the context menu is for"
            );
        }
        press(cx, parted_cell(1, 1));
        assert_eq!(
            shown_rows(cx, &state),
            (Some((2, 1)), Row(2), false),
            "{button:?} on the disabled row"
        );

        let mut app = base.clone();
        let (cx, state) = cells_window(&mut app, false);
        press(cx, parted_cell(2, 1));
        assert_eq!(
            shown_rows(cx, &state),
            (Some((2, 1)), Cell(2, 1), false),
            "{button:?} in a table that selects cells"
        );

        // K293: a right or a middle press below the rows gives the
        // focus and makes nothing current; Down then selects the first.
        for cells in [true, false] {
            let mut app = base.clone();
            let held = Held::default();
            let room = Room {
                cells,
                rtl: false,
                ..Room::placed(400.)
            };
            let cx = mirror_window(&mut app, room, held.clone());
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
            let room = bounds(cx, ROOM);
            let below = gpui::point(room.left() + px(40.), room.bottom() - px(10.));
            cx.simulate_mouse_down(below, button, Modifiers::none());
            cx.simulate_mouse_up(below, button, Modifiers::none());
            redraw(cx);
            let what = format!("{button:?} below the rows, cells {cells}");
            assert_eq!(mirrors_current(cx, &held), None, "{what}");
            let state = state_of(&held);
            assert!(
                cx.update(|window, cx| {
                    gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window)
                }),
                "{what}: the focus"
            );
            cx.simulate_keystrokes("down");
            redraw(cx);
            assert_eq!(mirrors_current(cx, &held), Some((0, 0)), "{what}: Down");
            let selection = if cells { Cell(0, 0) } else { Row(0) };
            assert_eq!(selection_of(cx, &held), selection, "{what}: Down");
        }
    }
}

/// The ruling's test 2 (K246): right to left the source is asked by its
/// own columns: a sorting click on the rightmost title sorts column 0, the
/// cell at the right of a row is column 0's, the rightmost title dragged
/// to the left end moves column 0 to 2, which [`TableMirror::follow`]
/// tells as `MoveColumn(0, 2)`, and a group's label stands over its own
/// columns.
#[gpui::test]
fn right_to_left_the_source_is_asked_by_its_own_columns(cx: &mut TestAppContext) {
    let held = Held::default();
    let asked: Rc<RefCell<Asked>> = Rc::default();
    let room = Room {
        sortable: true,
        grouped: true,
        ..Room::placed(400.)
    };
    let cx = mirror_window_asked(cx, room, held.clone(), asked.clone());
    redraw(cx);
    let state = state_of(&held);
    let moved = Rc::new(RefCell::new(Vec::new()));
    let kept = moved.clone();
    cx.update(|_, cx| {
        cx.subscribe(&state, move |state, event: &TableEvent, cx| {
            if !matches!(event, TableEvent::MoveColumn(..)) {
                return;
            }
            let followed = state.update(cx, |table, cx| table.delegate_mut().follow(event, cx));
            if let TableEvent::MoveColumn(from, to) = followed {
                kept.borrow_mut().push((from, to));
            }
        })
        .detach();
    });

    let room_bounds = bounds(cx, ROOM);
    let cell = bounds(cx, CELLS[0]);
    let pad = gpui_component::Size::default().table_cell_padding();
    assert_eq!(
        cell.right() + pad.right,
        room_bounds.right(),
        "column 0's cell at the right"
    );
    let [zero, one, two] = [head(cx, 0), head(cx, 1), head(cx, 2)];
    let [a, b] = [bounds(cx, "mirror-group-a"), bounds(cx, "mirror-group-b")];
    assert_eq!(
        (a.left(), a.right()),
        (one.left(), zero.right()),
        "group A over columns 0 and 1"
    );
    assert_eq!(
        (b.left(), b.right()),
        (two.left(), two.right()),
        "group B over column 2"
    );
    assert_eq!(zero.right(), room_bounds.right(), "column 0 at the right");

    // component's sort icon ends the header cell's content.
    let title = bounds(cx, HEADS[0]);
    cx.simulate_click(
        point(title.right() + px(8.), title.center().y),
        Modifiers::default(),
    );
    redraw(cx);
    assert_eq!(asked.borrow().sorts, vec![0], "the sort asked");

    let from = bounds(cx, HEADS[0]).center();
    drag(cx, from, two.left() + px(4.));
    assert_eq!(asked.borrow().moves, vec![(0, 2)], "the move asked");
    assert_eq!(*moved.borrow(), vec![(0, 2)], "the move told");
}

/// The ruling's test 5 (K246): right to left a double click on a column's
/// handle fits it as component fits a column left to right, its right edge
/// kept.
#[gpui::test]
fn right_to_left_a_double_click_fits_as_left_to_right(base: &mut TestAppContext) {
    let double = |cx: &mut VisualTestContext, at: Point<Pixels>| {
        cx.simulate_mouse_move(at, None, Modifiers::default());
        for click_count in [1, 2] {
            cx.simulate_event(gpui::MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count,
                first_mouse: false,
            });
            cx.simulate_event(gpui::MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count,
            });
        }
        redraw(cx);
        redraw(cx);
    };
    let mut app = base.clone();
    let left_to_right = Room {
        rtl: false,
        ..Room::placed(400.)
    };
    let cx = mirror_window(&mut app, left_to_right, Held::default());
    redraw(cx);
    let zero = head(cx, 0);
    double(cx, point(zero.right() - px(2.), zero.center().y));
    let fitted = head(cx, 0).size.width;
    assert_ne!(
        fitted,
        px(WIDTHS[0]),
        "left to right the column kept its width"
    );

    let mut app = base.clone();
    let cx = mirror_window(&mut app, Room::placed(400.), Held::default());
    redraw(cx);
    let zero = head(cx, 0);
    double(cx, point(zero.left() + px(2.), zero.center().y));
    let after = head(cx, 0);
    assert_eq!(after.size.width, fitted, "the fitted width");
    assert_eq!(after.right(), zero.right(), "the right edge moved");

    // In a room narrower than the columns, scrolled to the last column,
    // which the fit widens: its right edge stays by the scroll offset.
    let mut app = base.clone();
    let held = Held::default();
    let cx = mirror_window(&mut app, Room::placed(250.), held.clone());
    let state = state_of(&held);
    cx.update(|_, cx| {
        state
            .read(cx)
            .horizontal_scroll_handle
            .set_offset(point(px(0.), px(0.)))
    });
    redraw(cx);
    redraw(cx);
    let [one, two] = [head(cx, 1), head(cx, 2)];
    assert_eq!(two.left(), bounds(cx, ROOM).left(), "scrolled to column 2");
    double(cx, point(two.left() + px(2.), two.center().y));
    let [one_after, two_after] = [head(cx, 1), head(cx, 2)];
    assert!(
        two_after.size.width > two.size.width,
        "column 2 not widened"
    );
    assert_eq!(
        two_after.right(),
        two.right(),
        "column 2's right edge moved"
    );
    assert_eq!(one_after, one, "column 1 moved");
}

/// K1117: under kde-breeze, whose header is laid as `QHeaderView`'s, a fit
/// lays a column whose contents are narrower than its header section's at
/// that section's width, left to right and right to left, and one whose
/// contents are wider at the contents and the cell's padding. Skipped
/// where the header's label cannot be measured, its reason printed after
/// "K1117 gpui check skipped:".
#[gpui::test]
fn a_fit_under_a_qt_header_keeps_the_sections_room(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let hint = TableParts::new(&r, gpui_component::Size::default())
        .ok()
        .and_then(|parts| parts.section_hint("Column 0", false, false));
    let Some(hint) = hint else {
        println!("K1117 gpui check skipped: the header's label is not measured here");
        return;
    };
    let pad = gpui_component::Size::default().table_cell_padding();
    let padding = f32::from(pad.left) + f32::from(pad.right);
    for rtl in [false, true] {
        for (fit, want) in [
            (1.0, f32::from(hint)),
            (f32::from(hint), f32::from(hint) + padding),
        ] {
            let mut app = base.clone();
            let held = Held::default();
            let room = Room {
                rtl,
                fit,
                ..Room::placed(400.)
            };
            let cx = mirror_window(&mut app, room, held.clone());
            redraw(cx);
            let state = state_of(&held);
            let fitted = cx.update(|window, cx| {
                state.update(cx, |table, cx| TableMirror::fit_col(table, 0, window, cx))
            });
            redraw(cx);
            redraw(cx);
            assert!(fitted, "rtl {rtl}, content {fit}: fitted");
            let width = f32::from(head(cx, 0).size.width);
            assert!(
                (width - want).abs() < 1e-3,
                "rtl {rtl}, content {fit}: {width}, want {want}"
            );
        }
    }
}

/// K1146: a fit under kde-breeze's `QHeaderView` header lays a column of
/// narrow contents at the section's size hint, the header's least section
/// size (`list.header_min_section_size`) included: patched to 150, wider
/// than "Column 0"'s label, the column is 150. K1145: where one column of
/// the table sorts, every section counts the sort indicator's 14, so column
/// 0, which does not sort, fits at its hint with the indicator's room. Left
/// to right and right to left; skipped where the header's label cannot be
/// measured, its reason printed after "K1146 gpui check skipped:".
#[gpui::test]
fn a_fit_counts_the_least_section_and_a_sortable_tables_indicator(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let sorted_hint = TableParts::new(&r, gpui_component::Size::default())
        .ok()
        .and_then(|parts| parts.contents_width("Column 0", true, false));
    let Some(sorted_hint) = sorted_hint else {
        println!("K1146 gpui check skipped: the header's label is not measured here");
        return;
    };
    assert!(sorted_hint < px(150.), "precondition: {sorted_hint:?}");
    let least = Room {
        least_section: Some(150.),
        fit: 1.,
        ..Room::placed(400.)
    };
    let sorting = Room {
        last_sorts: true,
        fit: 1.,
        ..Room::placed(400.)
    };
    for rtl in [false, true] {
        for (what, room, want) in [
            ("the least section", least, 150.),
            ("a sortable table", sorting, f32::from(sorted_hint)),
        ] {
            let mut app = base.clone();
            let held = Held::default();
            let cx = mirror_window(&mut app, Room { rtl, ..room }, held.clone());
            redraw(cx);
            let state = state_of(&held);
            let fitted = cx.update(|window, cx| {
                state.update(cx, |table, cx| TableMirror::fit_col(table, 0, window, cx))
            });
            redraw(cx);
            redraw(cx);
            assert!(fitted, "{what}, rtl {rtl}: fitted");
            let width = f32::from(head(cx, 0).size.width);
            assert!(
                (width - want).abs() < 1e-3,
                "{what}, rtl {rtl}: {width}, want {want}"
            );
        }
    }
}

/// The ruling's test 6 (K246): left to right column 0 resized by
/// component's handle, selected and sorted; after a change to right to
/// left it stands at the right with that width, still selected, its sort
/// kept.
#[gpui::test]
fn a_change_of_direction_keeps_widths_selection_and_sort(cx: &mut TestAppContext) {
    let held = Held::default();
    let room = Room {
        rtl: false,
        sortable: true,
        ..Room::placed(400.)
    };
    let cx = mirror_window(cx, room, held.clone());
    redraw(cx);
    let zero = head(cx, 0);
    let grip = point(zero.right() - px(2.), zero.center().y);
    drag(cx, grip, grip.x + px(30.));
    let width = head(cx, 0).size.width;
    assert_eq!(width, px(WIDTHS[0] + 30.), "left to right the resize");
    let title = bounds(cx, HEADS[0]);
    cx.simulate_click(
        point(title.right() + px(8.), title.center().y),
        Modifiers::default(),
    );
    let state = state_of(&held);
    cx.update(|_, cx| state.update(cx, |table, cx| table.set_selected_col(0, cx)));
    redraw(cx);
    let sort = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let table = state.read(cx);
            let laid = table.delegate().column_at(0, cx);
            gpui_component::table::TableDelegate::column(table.delegate(), laid, cx).sort
        })
    };
    let sorted = sort(cx);
    assert!(
        matches!(sorted, Some(s) if s != gpui_component::table::ColumnSort::Default),
        "left to right the sort: {sorted:?}"
    );

    cx.update(|window, cx| {
        gpui_base::LayoutDirection::Rtl.set_global(cx);
        window.refresh();
    });
    redraw(cx);
    redraw(cx);
    redraw(cx);
    let room_bounds = bounds(cx, ROOM);
    let zero = head(cx, 0);
    assert_eq!(zero.right(), room_bounds.right(), "column 0 at the right");
    assert_eq!(zero.size.width, width, "column 0's width");
    assert_eq!(current_column(cx, &held), Some(0), "the selected column");
    assert_eq!(sort(cx), sorted, "the sort");
    cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// The ruling's test 10 (K246): right to left a column the application
/// pins at the start stands at the right, before and after scrolling; the
/// table opens at the first column that scrolls, which stands against it.
#[gpui::test]
fn right_to_left_a_column_pinned_at_the_start_stays_at_the_right(cx: &mut TestAppContext) {
    let held = Held::default();
    let room = Room {
        fixed: true,
        ..Room::placed(250.)
    };
    let cx = mirror_window(cx, room, held.clone());
    redraw(cx);
    let room_bounds = bounds(cx, ROOM);
    assert_eq!(head(cx, 0).right(), room_bounds.right(), "before scrolling");
    assert_eq!(
        head(cx, 1).right(),
        head(cx, 0).left(),
        "at opening column 1 against column 0"
    );
    let state = state_of(&held);
    let opened = cx.update(|_, cx| state.read(cx).horizontal_scroll_handle.offset().x);
    assert!(opened < px(0.), "the table opened unscrolled");
    cx.update(|_, cx| {
        state
            .read(cx)
            .horizontal_scroll_handle
            .set_offset(point(px(0.), px(0.)))
    });
    redraw(cx);
    redraw(cx);
    assert_eq!(head(cx, 0).right(), room_bounds.right(), "after scrolling");
    assert_eq!(
        head(cx, 2).left(),
        room_bounds.left(),
        "scrolled to the last column"
    );
}

/// K1218 at a cell of a pinned column: the Menu key's point is the centre of
/// the cell where it stands, however far the other columns are scrolled, in
/// both directions; the point reckoned as if the column scrolled with them
/// lies off it at one end at least.
#[gpui::test]
fn the_menu_key_opens_on_a_pinned_column_where_it_stands(cx: &mut TestAppContext) {
    for rtl in [false, true] {
        let held = Held::default();
        let room = Room {
            fixed: true,
            rtl,
            ..Room::placed(250.)
        };
        let mut app = cx.clone();
        let cx = mirror_window(&mut app, room, held.clone());
        redraw(cx);
        focus_table(cx, &held);
        let state = state_of(&held);
        for start in [true, false] {
            cx.update(|_, cx| {
                let scroll = &state.read(cx).horizontal_scroll_handle;
                let x = if start {
                    px(0.)
                } else {
                    -scroll.max_offset().x
                };
                scroll.set_offset(point(x, px(0.)));
            });
            redraw(cx);
            redraw(cx);
            let cell = head(cx, 0);
            let menu = cx
                .update(|window, cx| TableMirror::key_menu(state.read(cx), window, cx))
                .expect("a place");
            assert_eq!(menu.item, Some((0, 0)), "precondition");
            let off = f32::from(menu.at.x - cell.center().x).abs();
            assert!(off <= 1.5, "rtl {rtl}, at the start {start}: {off} off");
        }
    }
}

/// Right to left, a column the source pins at the start in a table whose
/// pinning the application turns off once the state is made
/// (`TableState::col_fixed`) scrolls with the others, and the table opens
/// at it: the application's column 0 ends at the room's right edge.
#[gpui::test]
fn right_to_left_a_table_unpinned_after_it_is_made_opens_at_its_first_column(
    cx: &mut TestAppContext,
) {
    let room = Room {
        fixed: true,
        unpinned: true,
        ..Room::placed(250.)
    };
    let cx = mirror_window(cx, room, Held::default());
    redraw(cx);
    redraw(cx);
    let room_bounds = bounds(cx, ROOM);
    assert_eq!(head(cx, 0).right(), room_bounds.right(), "column 0 in view");
    assert_eq!(
        head(cx, 1).right(),
        head(cx, 0).left(),
        "column 1 against it"
    );
}

/// A scroll the application sets itself once the state is made, before the
/// first frame (`TableState::scroll_to_col`), is kept: the mirror takes its
/// first column again after the first frame only where the pinning changed
/// since [`TableMirror::state`] chose it, so right to left a table scrolled
/// to the application's column 2 opens there, that column at the room's
/// left edge.
#[gpui::test]
fn right_to_left_a_table_the_application_scrolls_opens_where_it_says(cx: &mut TestAppContext) {
    let room = Room {
        scrolled_to: Some(2),
        ..Room::placed(250.)
    };
    let cx = mirror_window(cx, room, Held::default());
    redraw(cx);
    redraw(cx);
    let room_bounds = bounds(cx, ROOM);
    assert_eq!(head(cx, 2).left(), room_bounds.left(), "column 2 in view");
    assert!(
        head(cx, 0).right() > room_bounds.right(),
        "column 0 not scrolled out at the right: {:?}",
        head(cx, 0)
    );
}

/// A scroll the application sets before the first frame in a table whose
/// pinning it turned off is kept: through [`TableMirror::scroll_to_column`]
/// where the source pins a column, and through `TableState::scroll_to_col`
/// itself where it pins none, the mirror then having nothing to choose
/// again. Right to left the table opens at the application's column 2, at
/// the room's left edge.
#[gpui::test]
fn right_to_left_an_unpinned_table_the_application_scrolls_opens_where_it_says(
    base: &mut TestAppContext,
) {
    for (fixed, by_mirror) in [(true, true), (false, false)] {
        let room = Room {
            fixed,
            unpinned: true,
            scrolled_to: Some(2),
            by_mirror,
            ..Room::placed(250.)
        };
        let mut app = base.clone();
        let cx = mirror_window(&mut app, room, Held::default());
        redraw(cx);
        redraw(cx);
        let room_bounds = bounds(cx, ROOM);
        assert_eq!(
            head(cx, 2).left(),
            room_bounds.left(),
            "pinned {fixed}: column 2 in view"
        );
        assert!(
            head(cx, 0).right() > room_bounds.right(),
            "pinned {fixed}: column 0 not scrolled out at the right: {:?}",
            head(cx, 0)
        );
    }
}

/// The columns in view are told as component tells them left to right,
/// among the columns that scroll and by the application's order: with
/// column 0 pinned at the start and columns 1 and 2 in view, `0..2` in
/// both directions (`TableState::prepare_visible_body_cols`).
#[gpui::test]
fn the_columns_in_view_are_told_among_those_that_scroll(base: &mut TestAppContext) {
    for rtl in [false, true] {
        let mut app = base.clone();
        let asked: Rc<RefCell<Asked>> = Rc::default();
        let room = Room {
            fixed: true,
            rtl,
            ..Room::placed(250.)
        };
        let cx = mirror_window_asked(&mut app, room, Held::default(), asked.clone());
        redraw(cx);
        redraw(cx);
        assert_eq!(
            asked.borrow().visible.last(),
            Some(&(0..2)),
            "right to left {rtl}: the columns told in view"
        );
    }
    base.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// The widths and the sort the mirror keeps stand over the source's after
/// a refresh, until [`TableMirror::forget`]: then the source's own show.
#[gpui::test]
fn forgotten_widths_and_sort_give_the_sources_back(cx: &mut TestAppContext) {
    let held = Held::default();
    let room = Room {
        sortable: true,
        ..Room::placed(400.)
    };
    let cx = mirror_window(cx, room, held.clone());
    redraw(cx);
    let zero = head(cx, 0);
    let grip = point(zero.left() + px(2.), zero.center().y);
    drag(cx, grip, grip.x - px(30.));
    let title = bounds(cx, HEADS[0]);
    cx.simulate_click(
        point(title.right() + px(8.), title.center().y),
        Modifiers::default(),
    );
    redraw(cx);
    let state = state_of(&held);
    let sort = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let table = state.read(cx);
            let laid = table.delegate().column_at(0, cx);
            gpui_component::table::TableDelegate::column(table.delegate(), laid, cx).sort
        })
    };
    let refresh = |cx: &mut VisualTestContext, forget: bool| {
        cx.update(|_, cx| {
            state.update(cx, |table, cx| {
                if forget {
                    table.delegate_mut().forget();
                }
                table.refresh(cx);
                cx.notify();
            })
        });
        redraw(cx);
        redraw(cx);
    };
    refresh(cx, false);
    assert_eq!(head(cx, 0).size.width, px(WIDTHS[0] + 30.), "kept width");
    assert_ne!(
        sort(cx),
        Some(gpui_component::table::ColumnSort::Default),
        "kept sort"
    );
    refresh(cx, true);
    assert_eq!(head(cx, 0).size.width, px(WIDTHS[0]), "the source's width");
    assert_eq!(
        sort(cx),
        Some(gpui_component::table::ColumnSort::Default),
        "the source's sort"
    );
}

/// Right to left a group over the first columns alone stands over them,
/// at the right; the column it leaves, at the left, is under a group with
/// no label.
#[gpui::test]
fn right_to_left_a_group_of_the_first_columns_stands_over_them(cx: &mut TestAppContext) {
    let room = Room {
        grouped: true,
        partly: true,
        ..Room::placed(400.)
    };
    let cx = mirror_window(cx, room, Held::default());
    redraw(cx);
    let [zero, one, two] = [head(cx, 0), head(cx, 1), head(cx, 2)];
    let a = bounds(cx, "mirror-group-a");
    assert_eq!(
        (a.left(), a.right()),
        (one.left(), zero.right()),
        "group A over columns 0 and 1"
    );
    let none = bounds(cx, "mirror-group-none");
    assert_eq!(
        (none.left(), none.right()),
        (two.left(), two.right()),
        "the group with no label over column 2"
    );
}

/// K256 left to right, the mirror image of the ruling's test 1: in a room
/// wider than the columns the box is as wide as the columns at the room's
/// left, the application's first column at its left edge; a row ends at
/// the last column's right edge; the room after it is the header's empty
/// area, drawn with `list.header_rest`'s fill and `list.header_separator`
/// at its left edge, as Breeze draws a header's empty area left to right
/// (`drawHeaderEmptyAreaControl`, `rect.topLeft()`).
#[gpui::test]
fn left_to_right_a_placed_table_ends_at_its_last_column(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    let room = Room {
        rtl: false,
        ..Room::placed(400.)
    };
    let cx = mirror_window(cx, room, Held::default());
    redraw(cx);
    let room = bounds(cx, ROOM);
    let heads = [head(cx, 0), head(cx, 1), head(cx, 2)];
    assert_eq!(heads[0].left(), room.left(), "column 0 at the room's left");
    assert_eq!(heads[1].left(), heads[0].right(), "column 1 right of 0");
    assert_eq!(heads[2].left(), heads[1].right(), "column 2 right of 1");
    let place = bounds(cx, "native-table-place-box");
    assert_eq!(
        (place.left(), place.right()),
        (room.left(), heads[2].right()),
        "the box beyond the columns"
    );
    let row = bounds(cx, ROW);
    assert_eq!(
        (row.left(), row.right()),
        (room.left(), heads[2].right()),
        "the first row beyond the columns"
    );
    let area = bounds(cx, "native-table-place-rest");
    assert_eq!(
        (area.left(), area.right()),
        (heads[2].right(), room.right()),
        "the empty area from column 2 to the room's right"
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let rest = fill_stated(
        &r.list.header_rest(table_at(WidgetState::NONE)),
        "list.header_rest",
    );
    let filled = cx.update(|window, _| {
        let area = area.scale(window.scale_factor());
        scene_quads(window).into_iter().any(|q| {
            q.background.as_solid() == Some(rest)
                && q.bounds.left() == area.left()
                && q.bounds.right() == area.right()
        })
    });
    assert!(filled, "the empty area is not filled as list.header_rest");
    let separator = fill_stated(
        &r.list.header_separator(table_at(WidgetState::NONE)),
        "list.header_separator",
    );
    assert_eq!(
        lines_in(cx, area, heads[0].center().y, separator),
        vec![area.left()],
        "the empty area's separator"
    );
}

/// K256 left to right under a resize: component's own handle changes a
/// column's width on every move and tells it only at the release
/// (`TableEvent::ColumnWidthsChanged`), and the application here never
/// follows it ([`TableMirror::follow`]); the box still ends at the last
/// column's right edge while the column is dragged narrower and after the
/// release.
#[gpui::test]
fn left_to_right_a_placed_table_ends_at_its_last_column_under_a_resize(cx: &mut TestAppContext) {
    let room = Room {
        rtl: false,
        ..Room::placed(400.)
    };
    let cx = mirror_window(cx, room, Held::default());
    redraw(cx);
    let two = head(cx, 2);
    let grip = point(two.right() - px(2.), two.center().y);
    let to = point(grip.x - px(20.), grip.y);
    cx.simulate_mouse_move(grip, None, Modifiers::default());
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::default());
    let half = point(grip.x - px(10.), grip.y);
    cx.simulate_mouse_move(half, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    redraw(cx);
    let during = head(cx, 2);
    assert_eq!(during.size.width, px(WIDTHS[2] - 20.), "the drag");
    let place = bounds(cx, "native-table-place-box");
    assert_eq!(place.right(), during.right(), "the box during the drag");
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    redraw(cx);
    redraw(cx);
    let after = head(cx, 2);
    assert_eq!(after.size.width, px(WIDTHS[2] - 20.), "the release");
    let place = bounds(cx, "native-table-place-box");
    assert_eq!(place.right(), after.right(), "the box after the release");
}

/// The debug selectors of the titles [`PartedThree`] lays.
const TITLES: [&str; 3] = ["mirror-title-0", "mirror-title-1", "mirror-title-2"];

/// [`Three`]'s columns drawn through [`TableParts`]: column 0 sorted
/// ascending where `sorted`, the column `selected` selected, as the
/// table's `TableEvent::SelectColumn`, followed, tells it
/// ([`parted_three_window`]), each title telling the weight it is laid in;
/// its row `disabled` disabled; three rows, or `rows` where the test set it.
struct PartedThree {
    parts: TableParts,
    sorted: bool,
    selected: Option<usize>,
    weights: Rc<RefCell<[Option<gpui::FontWeight>; 3]>>,
    disabled: Option<usize>,
    rows: Option<usize>,
}

/// The debug selectors of [`PartedThree`]'s cells of rows 1 and 2, by
/// the application's column; row 0's are [`CELLS`].
const LOWER_CELLS: [[&str; 3]; 2] = [
    ["parted-cell-1-0", "parted-cell-1-1", "parted-cell-1-2"],
    ["parted-cell-2-0", "parted-cell-2-1", "parted-cell-2-2"],
];

/// The debug selector of [`PartedThree`]'s cell at `row` and `col`.
fn parted_cell(row: usize, col: usize) -> &'static str {
    match row.checked_sub(1) {
        None => CELLS[col],
        Some(lower) => LOWER_CELLS[lower][col],
    }
}

impl TableSource for PartedThree {
    fn row_disabled(&self, row_ix: usize, _: &App) -> bool {
        self.disabled == Some(row_ix)
    }

    fn columns_count(&self, _: &App) -> usize {
        WIDTHS.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.unwrap_or(3)
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(WIDTHS[col_ix]))
    }

    fn render_header(
        &mut self,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> gpui::Stateful<gpui::Div> {
        self.parts.header(div().id("header"))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        let weights = self.weights.clone();
        let title = div()
            .debug_selector(move || TITLES[col_ix].into())
            .child(gpui::canvas(
                move |_, window, _| {
                    weights.borrow_mut()[col_ix] = Some(window.text_style().font_weight);
                },
                |_, _, _, _| {},
            ))
            .child(format!("Column {col_ix}"));
        self.parts
            .head_cell(col_ix, title)
            .sorted(
                (self.sorted && col_ix == 0)
                    .then_some(gpui_component::table::ColumnSort::Ascending),
            )
            .last(col_ix + 1 == WIDTHS.len())
            .selected(self.selected == Some(col_ix))
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> gpui::Stateful<gpui::Div> {
        self.parts.row(row_ix, div().id(("row", row_ix)), false)
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        self.parts.cell(
            div()
                .when(row_ix < 3, |cell| {
                    cell.debug_selector(move || parted_cell(row_ix, col_ix).into())
                })
                .size_full()
                .child(format!("Cell {row_ix} {col_ix}")),
            false,
        )
    }
}

/// The table of a [`parted_three_window`].
type PartedState = Entity<TableState<TableMirror<PartedThree>>>;

/// A window under kde-breeze light, right to left where `rtl`, drawing
/// [`PartedThree`] in a [`TablePlace`] 400 wide inside a [`TableLayer`],
/// and its table, whose `TableEvent::SelectColumn` the source follows
/// ([`TableMirror::follow`]) into the column it marks selected; the
/// titles' weights are told in `weights`.
fn parted_three_window(
    cx: &mut TestAppContext,
    rtl: bool,
    sorted: bool,
    weights: Rc<RefCell<[Option<gpui::FontWeight>; 3]>>,
) -> (&mut VisualTestContext, PartedState) {
    parted_window(cx, rtl, sorted, (false, 400.), weights)
}

/// [`parted_three_window`], the place bordered (`TablePlace::bordered`)
/// where `bordered` says so, in a room `width` wide.
fn parted_window(
    cx: &mut TestAppContext,
    rtl: bool,
    sorted: bool,
    (bordered, width): (bool, f32),
    weights: Rc<RefCell<[Option<gpui::FontWeight>; 3]>>,
) -> (&mut VisualTestContext, PartedState) {
    parted_window_edited(cx, rtl, sorted, (bordered, width), weights, |_| {})
}

/// [`parted_window`] under kde-breeze's theme with `edit` applied to it.
fn parted_window_edited(
    cx: &mut TestAppContext,
    rtl: bool,
    sorted: bool,
    (bordered, width): (bool, f32),
    weights: Rc<RefCell<[Option<gpui::FontWeight>; 3]>>,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> (&mut VisualTestContext, PartedState) {
    let held: Rc<RefCell<Option<PartedState>>> = Rc::default();
    let kept = held.clone();
    let direction = if rtl {
        gpui_base::LayoutDirection::Rtl
    } else {
        gpui_base::LayoutDirection::Ltr
    };
    cx.update(|cx| direction.set_global(cx));
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |window, cx| {
            let parts = TableParts::of(cx, gpui_component::Size::default());
            let weights = weights.clone();
            let source_parts = parts.clone();
            let state = window.use_keyed_state("parted-three", cx, |window, cx| {
                let source = PartedThree {
                    parts: source_parts,
                    sorted,
                    selected: None,
                    weights,
                    disabled: None,
                    rows: None,
                };
                TableMirror::state(source, window, cx)
            });
            *kept.borrow_mut() = Some(state.clone());
            let table = TableMirror::data_table(&state, cx);
            let place = TablePlace::new(&state, &parts, table, cx).bordered(bordered);
            div()
                .debug_selector(|| ROOM.into())
                .w(px(width))
                .h(px(200.))
                .child(TableLayer::new(place))
                .into_any_element()
        }),
    );
    let state = held.borrow().clone().expect("the table was drawn");
    cx.update(|_, cx| {
        cx.subscribe(&state, |state, event: &TableEvent, cx| {
            state.update(cx, |table, cx| {
                let followed = table.delegate_mut().follow(event, cx);
                if let TableEvent::SelectColumn(col) = followed {
                    table.delegate_mut().source_mut().selected = Some(col);
                    cx.notify();
                }
            });
        })
        .detach();
    });
    redraw(cx);
    redraw(cx);
    (cx, state)
}

/// kde-breeze's list query of a table at `state`.
fn table_at(state: native_theme::WidgetState) -> native_theme::ListQuery {
    native_theme::ListQuery::new(state).variant(native_theme::ListKind {
        variant: native_theme::ListVariant::Table,
        alternate: false,
    })
}

/// `part`'s fill, which kde-breeze states for `what`.
fn fill_stated(part: &native_theme::PartStyle, what: &'static str) -> gpui::Hsla {
    crate::fill_of(part, what)
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("kde-breeze states {what}'s fill"))
}

/// The left edges of the quads filled `colour` at most two device pixels
/// wide that cross the height `y` within `within`.
fn lines_in(
    cx: &mut VisualTestContext,
    within: Bounds<Pixels>,
    y: Pixels,
    colour: gpui::Hsla,
) -> Vec<Pixels> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let (within, y) = (within.scale(scale), y.scale(scale));
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                q.background.as_solid() == Some(colour)
                    && q.bounds.size.width.0 <= 2.0
                    && q.bounds.top() <= y
                    && q.bounds.bottom() >= y
                    && q.bounds.left() >= within.left()
                    && q.bounds.right() <= within.right()
            })
            .map(|q| px(q.bounds.left().0 / scale))
            .collect()
    })
}

/// The whole cell of the application's column `col` across the header
/// and the first row, as wide as its first cell grown by component's
/// padding.
fn column_box(cx: &mut VisualTestContext, col: usize) -> Bounds<Pixels> {
    let cell = bounds(cx, CELLS[col]);
    let title = bounds(cx, TITLES[col]);
    let pad = gpui_component::Size::default().table_cell_padding();
    Bounds::from_corners(
        point(cell.left() - pad.left, title.top() - pad.top),
        point(cell.right() + pad.right, cell.bottom() + pad.bottom),
    )
}

/// The ruling's test 7 (K246): right to left a header section is drawn one
/// pixel right of its column, as a reversed `QHeaderView` draws it,
/// against the same table left to right: the separator at the section's
/// left edge plus one, none on the last column, one at the empty area's
/// right end; the arrow's gap from the left edge one more than left to
/// right from the right edge; the title's gap from the right edge one less
/// than left to right from the left edge; a body cell's grid line at the
/// cell's left edge.
#[gpui::test]
fn right_to_left_a_header_section_is_mirrored_one_pixel_in(base: &mut TestAppContext) {
    use native_theme::WidgetState;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let separator = fill_stated(
        &r.list.header_separator(table_at(WidgetState::NONE)),
        "list.header_separator",
    );
    let grid = crate::hsla(r.list.grid_color);
    assert_eq!(
        r.list.grid_shown,
        Some(true),
        "precondition: kde-breeze's grid"
    );
    let width = cx_width(&r);

    let mut app = base.clone();
    let (cx, _) = parted_three_window(&mut app, false, true, Rc::default());
    let zero = column_box(cx, 0);
    let title = bounds(cx, TITLES[0]);
    let arrow = bounds(cx, "native-sort-arrow");
    let cell = bounds(cx, CELLS[0]);
    let ltr_separators = lines_in(cx, zero, title.center().y, separator);
    let ltr_grid = lines_in(cx, zero, cell.center().y, grid);
    let (ltr_arrow, ltr_title) = (zero.right() - arrow.right(), title.left() - zero.left());
    assert_eq!(
        ltr_separators,
        vec![zero.right() - width],
        "left to right the separator"
    );
    assert_eq!(
        ltr_grid,
        vec![zero.right() - px(1.)],
        "left to right the grid line"
    );

    let mut app = base.clone();
    let (cx, _) = parted_three_window(&mut app, true, true, Rc::default());
    let [zero, two] = [column_box(cx, 0), column_box(cx, 2)];
    let title = bounds(cx, TITLES[0]);
    let arrow = bounds(cx, "native-sort-arrow");
    let cell = bounds(cx, CELLS[0]);
    assert_eq!(
        lines_in(cx, zero, title.center().y, separator),
        vec![zero.left() + px(1.)],
        "the separator one pixel in from the left edge"
    );
    assert_eq!(
        lines_in(cx, two, title.center().y, separator),
        Vec::<Pixels>::new(),
        "a separator on the last column"
    );
    // Centred on the area's edge against the sections (K454), so half
    // past it at the window's scale 2.
    let area = bounds(cx, "native-table-place-rest");
    let reach = Bounds::from_corners(area.origin, point(area.right() + width, area.bottom()));
    assert_eq!(
        lines_in(cx, reach, title.center().y, separator),
        vec![area.right() - width / 2.],
        "the empty area's separator"
    );
    assert_eq!(
        arrow.left() - zero.left(),
        ltr_arrow + px(1.),
        "the arrow's gap"
    );
    assert_eq!(
        zero.right() - title.right(),
        ltr_title - px(1.),
        "the title's gap"
    );
    assert_eq!(
        lines_in(cx, zero, cell.center().y, grid),
        vec![zero.left()],
        "the grid line at the left edge"
    );
    cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// A reversed `QHeaderView`'s pixel is kde-breeze's alone
/// (`list.header_line_placement` `AliasedClipped`, K246, K454): with the
/// placement unstated, right to left a section's title and its sort arrow
/// stand at their mirrored place, as gpui-component's header cells do, their
/// gaps from the edges the same as left to right.
#[gpui::test]
fn without_the_stated_placement_a_reversed_section_is_mirrored_whole(base: &mut TestAppContext) {
    let gaps = |rtl: bool| {
        let mut app = base.clone();
        let (cx, _) =
            parted_window_edited(&mut app, rtl, true, (false, 400.), Rc::default(), |r| {
                r.list.header_line_placement = None;
            });
        let zero = column_box(cx, 0);
        let title = bounds(cx, TITLES[0]);
        let arrow = bounds(cx, "native-sort-arrow");
        let gaps = if rtl {
            (arrow.left() - zero.left(), zero.right() - title.right())
        } else {
            (zero.right() - arrow.right(), title.left() - zero.left())
        };
        cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
        gaps
    };
    let (ltr, rtl) = (gaps(false), gaps(true));
    assert_eq!(rtl, ltr, "the arrow's and the title's gaps");
}

/// A bordered place round a table drawn through [`TableParts`] under
/// kde-breeze, whose header's parts and sections have square corners of
/// their own, in both directions and at scales 1, 1.5 and 2: the parts
/// round the header's outer top corners as component rounds its header
/// (`TableState::header_corner_radius`), in a room wider than the columns,
/// and in one narrower, the columns scrolled so that a section lies across
/// each top corner ([`assert_round_corners`]).
#[gpui::test]
fn a_bordered_places_header_parts_round_its_top_corners(base: &mut TestAppContext) {
    for rtl in [false, true] {
        for (scale, line) in [(1.0_f32, 1.0_f32), (1.5, 1.0), (2.0, 2.0)] {
            for (width, scrolled) in [(400., false), (200., true)] {
                let mut app = base.clone();
                let (cx, state) = parted_window(&mut app, rtl, false, (true, width), Rc::default());
                cx.simulate_scale_factor_change(scale);
                redraw(cx);
                redraw(cx);
                if scrolled {
                    cx.update(|_, cx| {
                        state
                            .read(cx)
                            .horizontal_scroll_handle
                            .set_offset(point(px(-30.), px(0.)))
                    });
                    redraw(cx);
                    redraw(cx);
                }
                let what = format!("rtl {rtl}, scale {scale}, room {width}");
                let place = bounds(cx, "native-table-place-box");
                if scrolled {
                    let heads = [
                        "native-head-cell-0",
                        "native-head-cell-1",
                        "native-head-cell-2",
                    ]
                    .map(|head| bounds(cx, head));
                    for edge in [place.left(), place.right()] {
                        assert!(
                            heads.iter().any(|h| h.left() < edge && edge < h.right()),
                            "{what}: no section across the box's edge at {edge:?}: {heads:?}"
                        );
                    }
                }
                assert_round_corners(cx, place, line, &what);
            }
        }
    }
    base.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// The separator's width kde-breeze states, `separator.thickness`.
fn cx_width(r: &native_theme::ResolvedTheme) -> Pixels {
    match crate::widgets::length(r.separator.thickness) {
        Some(width) => width,
        None => panic!("kde-breeze states separator.thickness"),
    }
}

/// The ruling's test 8 (K248): right to left the application's column 0
/// selected in the table (`TableState::set_selected_col` at its laid place,
/// [`TableMirror::column_at`]) and its event followed, its title, at the
/// right, is laid in `list.header_label(SELECTED)`'s weight on
/// `list.header(SELECTED)`'s fill, the others in the weight at rest.
#[gpui::test]
fn right_to_left_a_selected_columns_title_is_bold_at_its_place(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let weight = |state: WidgetState| {
        gpui::FontWeight(f32::from(r.list.header_label(table_at(state)).weight))
    };
    let (bold, rest) = (weight(WidgetState::SELECTED), weight(WidgetState::NONE));
    assert!(
        bold.0 >= 700.0 && rest.0 < 700.0,
        "precondition: K248's bold title"
    );
    let fill = fill_stated(
        &r.list.header(table_at(WidgetState::SELECTED)),
        "list.header(SELECTED)",
    );
    let weights: Rc<RefCell<[Option<gpui::FontWeight>; 3]>> = Rc::default();
    let (cx, state) = parted_three_window(cx, true, false, weights.clone());
    assert_eq!(
        *weights.borrow(),
        [Some(rest); 3],
        "nothing selected, the titles' weights"
    );
    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            let laid = table.delegate().column_at(0, cx);
            table.set_selected_col(laid, cx);
        })
    });
    redraw(cx);
    redraw(cx);
    let room = bounds(cx, ROOM);
    let zero = column_box(cx, 0);
    assert_eq!(zero.right(), room.right(), "column 0 at the right");
    assert_eq!(
        *weights.borrow(),
        [Some(bold), Some(rest), Some(rest)],
        "the titles' weights"
    );
    let centre = bounds(cx, TITLES[0]).center();
    let filled = cx.update(|window, _| {
        let centre = centre.scale(window.scale_factor());
        scene_quads(window)
            .iter()
            .any(|q| q.background.as_solid() == Some(fill) && q.bounds.contains(&centre))
    });
    assert!(
        filled,
        "column 0's section not on list.header(SELECTED)'s fill"
    );
    cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// K267, K271: in a focused table the current, unselected cell is ringed by
/// `list.item_focus` with `FOCUSED` over the cell's box, inset by its
/// margin, 2 from the box's left and right and 1 from its top and bottom
/// under kde-breeze dark; the box is the section less its grid line, at
/// its right left to right and at its left right to left, an exact mirror
/// with no offset of its own; it moves with the current cell (Tab, then
/// Control and Space unselecting it), none on the selected current cell,
/// and none before the focus or without it.
#[gpui::test]
fn the_current_cell_is_ringed_while_the_table_has_the_focus(base: &mut TestAppContext) {
    use native_theme::WidgetState;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    let part = r.list.item_focus(table_at(WidgetState::FOCUSED));
    assert_eq!(
        super::super::list_row::margin_of(&part),
        [1.0, 2.0, 1.0, 2.0],
        "kde-breeze's ring 1 inside the top and bottom, 2 inside the sides"
    );
    assert_eq!(r.list.grid_shown, Some(true), "kde-breeze shows the grid");
    for rtl in [false, true] {
        let mut app = base.clone();
        ringed_in(&mut app, rtl);
    }
    base.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// [`the_current_cell_is_ringed_while_the_table_has_the_focus`], right to
/// left where `rtl`.
fn ringed_in(cx: &mut TestAppContext, rtl: bool) {
    const RING: &str = "native-table-current";
    let (cx, state) = cells_window(cx, rtl);
    assert!(!shown_selector(cx, RING), "before the focus");
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    redraw(cx);
    let pad = gpui_component::Size::default().table_cell_padding();
    // The section's grid line, 1 wide, is not the cell's box.
    let (line_left, line_right) = if rtl { (1.0, 0.0) } else { (0.0, 1.0) };
    let ringed = |cx: &mut VisualTestContext, cell: &'static str| {
        let (ring, cell) = (bounds(cx, RING), bounds(cx, cell));
        let sides = [
            f32::from(ring.left() - cell.left() + pad.left) - line_left,
            f32::from(cell.right() + pad.right - ring.right()) - line_right,
            f32::from(ring.top() - cell.top() + pad.top),
            f32::from(cell.bottom() + pad.bottom - ring.bottom()),
        ];
        assert_eq!(sides, [2.0, 2.0, 1.0, 1.0], "rtl {rtl}, {cell:?}: {ring:?}");
    };
    ringed(cx, CELLS[0]);
    cx.simulate_keystrokes("tab");
    redraw(cx);
    assert!(!shown_selector(cx, RING), "on the selected current cell");
    cx.simulate_keystrokes("ctrl-space");
    redraw(cx);
    ringed(cx, CELLS[1]);
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
    assert!(!shown_selector(cx, RING), "without the focus");
}

/// A window under kde-breeze dark, right to left where `rtl`, drawing
/// [`PartedThree`] in a [`TablePlace`] 400 wide and 200 high, a table that
/// selects cells, after its first frames, its window active.
fn cells_window(cx: &mut TestAppContext, rtl: bool) -> (&mut VisualTestContext, PartedState) {
    cells_window_under(cx, rtl, |_| {})
}

/// [`cells_window`] with `edit` applied to kde-breeze dark's resolved theme
/// before it is installed.
fn cells_window_under(
    cx: &mut TestAppContext,
    rtl: bool,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> (&mut VisualTestContext, PartedState) {
    cells_window_placed(cx, rtl, edit, Rc::new(std::cell::Cell::new(true)))
}

/// [`cells_window_under`], the table in its [`TablePlace`] while `placed`
/// says so, else with no place round it.
fn cells_window_placed(
    cx: &mut TestAppContext,
    rtl: bool,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
    placed: Rc<std::cell::Cell<bool>>,
) -> (&mut VisualTestContext, PartedState) {
    let direction = if rtl {
        gpui_base::LayoutDirection::Rtl
    } else {
        gpui_base::LayoutDirection::Ltr
    };
    cx.update(|cx| direction.set_global(cx));
    let held: Rc<RefCell<Option<PartedState>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::dark(),
        edit,
        Box::new(move |window, cx| {
            let parts = TableParts::of(cx, gpui_component::Size::default());
            let source_parts = parts.clone();
            let state = window.use_keyed_state("ringed", cx, |window, cx| {
                let source = PartedThree {
                    parts: source_parts,
                    sorted: false,
                    selected: None,
                    weights: Rc::default(),
                    disabled: None,
                    rows: None,
                };
                TableMirror::state(source, window, cx).cell_selectable(true)
            });
            *kept.borrow_mut() = Some(state.clone());
            let table = TableMirror::data_table(&state, cx);
            let table = if placed.get() {
                TablePlace::new(&state, &parts, table, cx).into_any_element()
            } else {
                table.into_any_element()
            };
            div()
                .w(px(400.))
                .h(px(200.))
                .child(table)
                .into_any_element()
        }),
    );
    let state = held.borrow().clone().expect("the table was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    (cx, state)
}

/// A table taken out of its [`TablePlace`] while it is drawn is component's
/// own again: no cell is ringed as the current one, and its strip of row
/// headers is the application's. Put back into one, its current cell is
/// ringed again.
#[gpui::test]
fn a_table_taken_out_of_its_place_has_no_current_cell(cx: &mut TestAppContext) {
    const RING: &str = "native-table-current";
    let placed = Rc::new(std::cell::Cell::new(true));
    let (cx, state) = cells_window_placed(cx, false, |_| {}, placed.clone());
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    redraw(cx);
    assert!(shown_selector(cx, RING), "in its place");
    assert!(
        !cx.update(|_, cx| state.read(cx).row_header),
        "in its place"
    );
    placed.set(false);
    // The window lets go of the place at the end of the first frame without
    // it.
    repaint(cx);
    cx.run_until_parked();
    repaint(cx);
    assert!(!shown_selector(cx, RING), "out of it");
    assert!(
        cx.update(|_, cx| state.read(cx).row_header),
        "component's strip as the application left it"
    );
    placed.set(true);
    repaint(cx);
    cx.run_until_parked();
    repaint(cx);
    assert!(shown_selector(cx, RING), "in a place again");
}

/// Whether an element tagged `selector` was laid out.
fn shown_selector(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

/// A window under kde-breeze light, left to right, drawing [`PartedThree`]
/// in a [`TablePlace`] 400 wide, a table with component's defaults, which
/// selects rows and columns, not cells, its row `disabled` disabled, and a
/// Tab stop after it, after its first frames, its window active.
fn rows_window(
    cx: &mut TestAppContext,
    disabled: Option<usize>,
) -> (&mut VisualTestContext, PartedState) {
    rows_window_in(cx, disabled, ThemeContext::light(), (None, px(200.)))
}

/// [`rows_window`] under kde-breeze in `context`, with `rows` rows where
/// given and the place `height` high.
fn rows_window_in(
    cx: &mut TestAppContext,
    disabled: Option<usize>,
    context: ThemeContext,
    (rows, height): (Option<usize>, Pixels),
) -> (&mut VisualTestContext, PartedState) {
    cx.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
    let held: Rc<RefCell<Option<PartedState>>> = Rc::default();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, context)),
        rows_build(disabled, (rows, height), px(400.), held.clone()),
    );
    let state = held.borrow().clone().expect("the table was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    (cx, state)
}

/// [`rows_window_in`] under `r`, its row `disabled` none.
fn rows_window_under<'a>(
    cx: &'a mut TestAppContext,
    r: &native_theme::ResolvedTheme,
    (rows, height): (Option<usize>, Pixels),
) -> (&'a mut VisualTestContext, PartedState) {
    cx.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
    let held: Rc<RefCell<Option<PartedState>>> = Rc::default();
    let build = rows_build(None, (rows, height), px(400.), held.clone());
    let cx = window_with_preset_resolved(cx, r, build);
    let state = held.borrow().clone().expect("the table was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    (cx, state)
}

/// What [`rows_window_in`] draws, its table's state told in `kept`, in a
/// room `width` wide.
fn rows_build(
    disabled: Option<usize>,
    (rows, height): (Option<usize>, Pixels),
    width: Pixels,
    kept: Rc<RefCell<Option<PartedState>>>,
) -> Build {
    Box::new(move |window, cx| rows_element(disabled, (rows, height), width, &kept, window, cx))
}

/// What [`rows_build`] draws, in any element's window.
fn rows_element(
    disabled: Option<usize>,
    (rows, height): (Option<usize>, Pixels),
    width: Pixels,
    kept: &Rc<RefCell<Option<PartedState>>>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let parts = TableParts::of(cx, gpui_component::Size::default());
    let source_parts = parts.clone();
    let state = window.use_keyed_state("rows", cx, |window, cx| {
        let source = PartedThree {
            parts: source_parts,
            sorted: false,
            selected: None,
            weights: Rc::default(),
            disabled,
            rows,
        };
        TableMirror::state(source, window, cx)
    });
    *kept.borrow_mut() = Some(state.clone());
    let table = TableMirror::data_table(&state, cx);
    let after = window
        .use_keyed_state("after", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    div()
        .w(width)
        .h(height)
        .child(TablePlace::new(&state, &parts, table, cx))
        .child(
            div()
                .absolute()
                .size(px(1.))
                .track_focus(&after.tab_stop(true)),
        )
        .into_any_element()
}

/// What a row table shows: its current cell, its selection and whether
/// the current cell is ringed.
type Shown = (
    Option<(usize, usize)>,
    gpui_component::table::TableSelection,
    bool,
);

/// [`Shown`] of `state`.
fn shown_rows(cx: &mut VisualTestContext, state: &PartedState) -> Shown {
    redraw(cx);
    let (at, selection) = cx.update(|_, cx| {
        let table = state.read(cx);
        (table.delegate().current().get(), table.selection())
    });
    (at, selection, shown_selector(cx, "native-table-current"))
}

/// K274 (1), (2), K277 (M1): a table that selects rows keeps a current
/// cell: the focus makes (0, 0) current, unselected and ringed; Control
/// with a key makes the cell it reaches current and turns its row over,
/// unselected where it was selected, else selected, Tab, Right, Left, Up,
/// Home and End alike; Shift+Tab from the first cell wraps to the last; a
/// click makes its cell current and its row selected, on another cell of
/// the selected row too, Right moving along the selected row; Control and
/// a press on the current cell, or on another cell of the selected row,
/// unselect the row and make that cell current, ringed; the ring never
/// stands on a selected row; a press 2 inside a cell's edge, in its
/// padding, is the cell's.
#[gpui::test]
fn a_row_tables_current_cell_moves_as_qts(cx: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{None as Nothing, Row};
    let (cx, state) = rows_window(cx, None);
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    assert_eq!(
        shown_rows(cx, &state),
        (Some((0, 0)), Nothing, true),
        "the focus"
    );
    for (key, want) in [
        ("ctrl-tab", (Some((0, 1)), Row(0), false)),
        ("ctrl-right", (Some((0, 2)), Nothing, true)),
        ("ctrl-space", (Some((0, 2)), Row(0), false)),
        ("ctrl-left", (Some((0, 1)), Nothing, true)),
        ("ctrl-left", (Some((0, 0)), Row(0), false)),
        ("ctrl-left", (Some((0, 0)), Row(0), false)),
        ("ctrl-end", (Some((2, 2)), Row(2), false)),
        ("ctrl-up", (Some((1, 2)), Row(1), false)),
        ("ctrl-home", (Some((0, 0)), Row(0), false)),
        ("end", (Some((0, 2)), Row(0), false)),
        ("home", (Some((0, 0)), Row(0), false)),
        ("shift-tab", (Some((2, 2)), Row(2), false)),
    ] {
        cx.simulate_keystrokes(key);
        assert_eq!(shown_rows(cx, &state), want, "{key}");
    }
    let click = |cx: &mut VisualTestContext, (row, col), modifiers| {
        let at = centre(bounds(cx, parted_cell(row, col)));
        cx.simulate_click(at, modifiers);
    };
    click(cx, (1, 1), Modifiers::none());
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 1)), Row(1), false),
        "the click"
    );
    cx.simulate_keystrokes("right");
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 2)), Row(1), false),
        "Right"
    );
    click(cx, (1, 2), Modifiers::control());
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 2)), Nothing, true),
        "Control and a press on the current cell"
    );
    click(cx, (1, 0), Modifiers::none());
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 0)), Row(1), false),
        "a click"
    );
    click(cx, (1, 1), Modifiers::none());
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 1)), Row(1), false),
        "a click on another cell of the selected row"
    );
    click(cx, (1, 2), Modifiers::control());
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 2)), Nothing, true),
        "Control and a press on another cell of the selected row"
    );
    let at = padded(cx, parted_cell(2, 1));
    cx.simulate_click(at, Modifiers::none());
    assert_eq!(
        shown_rows(cx, &state),
        (Some((2, 1)), Row(2), false),
        "a click in a cell's padding"
    );
}

/// K282: in a table that selects rows a press with Shift acts as one
/// without: it makes the cell pressed current and selects its row, with no
/// current cell too, and with Control it turns the row over.
#[gpui::test]
fn a_row_tables_press_with_shift_is_a_plain_press(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{None as Nothing, Row};
    let shift = Modifiers::shift();
    let control_shift = Modifiers {
        shift: true,
        ..Modifiers::control()
    };
    let mut app = base.clone();
    let (cx, state) = rows_window(&mut app, None);
    let click = |cx: &mut VisualTestContext, (row, col), modifiers| {
        let at = centre(bounds(cx, parted_cell(row, col)));
        cx.simulate_click(at, modifiers);
    };
    click(cx, (2, 1), shift);
    assert_eq!(
        shown_rows(cx, &state),
        (Some((2, 1)), Row(2), false),
        "with no current cell"
    );
    click(cx, (1, 2), shift);
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 2)), Row(1), false),
        "from a selected row"
    );
    click(cx, (1, 1), control_shift);
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 1)), Nothing, true),
        "with Control on the selected row"
    );
}

/// Probe Q11 (K554): a table that selects one row, as KDE's views in
/// SingleSelection, unselects the chosen row at the release of a Control
/// press on it, not at the press, the pressed cell current at the press;
/// a release over another row unselects nothing (the release elsewhere not
/// measured); a Control double click on the chosen row leaves it
/// unselected, the double click's release turning nothing over.
#[gpui::test]
fn a_control_press_unselects_the_chosen_row_at_its_release(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{None as Nothing, Row};
    let mut app = base.clone();
    let (cx, state) = rows_window(&mut app, None);
    let control = Modifiers::control();
    let first = centre(bounds(cx, parted_cell(1, 1)));
    cx.simulate_click(first, Modifiers::none());
    wait_ms(cx, 1000);
    assert_eq!(shown_rows(cx, &state).1, Row(1), "row 1 chosen");
    let at = centre(bounds(cx, parted_cell(1, 2)));
    cx.simulate_mouse_down(at, MouseButton::Left, control);
    redraw(cx);
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 2)), Row(1), false),
        "at the press: current, still chosen"
    );
    cx.simulate_mouse_up(at, MouseButton::Left, control);
    redraw(cx);
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 2)), Nothing, true),
        "at the release: unselected"
    );
    wait_ms(cx, 1000);
    cx.simulate_click(at, Modifiers::none());
    wait_ms(cx, 1000);
    let other = centre(bounds(cx, parted_cell(2, 2)));
    cx.simulate_mouse_down(at, MouseButton::Left, control);
    cx.simulate_mouse_up(other, MouseButton::Left, control);
    redraw(cx);
    assert_eq!(
        shown_rows(cx, &state).1,
        Row(1),
        "released over row 2: still chosen"
    );
    wait_ms(cx, 1000);
    cx.simulate_click(at, control);
    wait_ms(cx, 200);
    cx.simulate_click(at, control);
    redraw(cx);
    assert_eq!(
        shown_rows(cx, &state).1,
        Nothing,
        "a Control double click: unselected once"
    );
}

/// A point 2 inside the left edge of the whole cell whose content is
/// tagged `cell`, in its padding, half way down.
fn padded(cx: &mut VisualTestContext, cell: &'static str) -> gpui::Point<Pixels> {
    let pad = gpui_component::Size::default().table_cell_padding();
    let content = bounds(cx, cell);
    gpui::point(content.left() - pad.left + px(2.), centre(content).y)
}

/// K274 (3), (6), K276 (1), (3): a click on a column's header gives a
/// table that selects rows, with component's defaults, the focus and
/// nothing else, with no current cell, with one whose row is selected and
/// with one unselected; with Control or Shift too it changes nothing
/// (K300); with row 1 disabled
/// Down and Up step over it, and a press on it, in a cell's padding too,
/// gives the focus and changes neither the current cell nor the
/// selection, none current where none was; so does a press on the header
/// or on the disabled row of a table that has not the focus, which then
/// takes it (K299).
#[gpui::test]
fn a_row_tables_header_and_disabled_row(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{None as Nothing, Row};
    let mut app = base.clone();
    let (cx, state) = rows_window(&mut app, None);
    let title = centre(bounds(cx, TITLES[1]));
    cx.simulate_click(title, Modifiers::none());
    let focused = |cx: &mut VisualTestContext, state: &PartedState| {
        cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window))
    };
    assert!(focused(cx, &state), "the header's click gives the focus");
    assert_eq!(shown_rows(cx, &state), (None, Nothing, false), "the header");
    cx.simulate_keystrokes("down");
    assert_eq!(
        shown_rows(cx, &state),
        (Some((0, 0)), Row(0), false),
        "Down"
    );
    cx.simulate_click(title, Modifiers::none());
    assert_eq!(
        shown_rows(cx, &state),
        (Some((0, 0)), Row(0), false),
        "the header with a row selected"
    );
    cx.simulate_keystrokes("ctrl-right");
    cx.simulate_click(title, Modifiers::none());
    assert_eq!(
        shown_rows(cx, &state),
        (Some((0, 1)), Nothing, true),
        "the header with a cell current"
    );
    cx.simulate_keystrokes("down");
    for (what, modifiers) in [
        ("Control", Modifiers::control()),
        ("Shift", Modifiers::shift()),
    ] {
        cx.simulate_click(title, modifiers);
        assert_eq!(
            shown_rows(cx, &state),
            (Some((1, 1)), Row(1), false),
            "{what} and a click on the header"
        );
    }

    let mut app = base.clone();
    let (cx, state) = rows_window(&mut app, Some(1));
    let disabled = centre(bounds(cx, parted_cell(1, 1)));
    cx.simulate_click(disabled, Modifiers::none());
    assert!(
        focused(cx, &state),
        "a press on the disabled row, none current"
    );
    assert_eq!(
        shown_rows(cx, &state),
        (None, Nothing, false),
        "a press on the disabled row, none current"
    );

    let mut app = base.clone();
    let (cx, state) = rows_window(&mut app, Some(1));
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    assert_eq!(
        shown_rows(cx, &state),
        (Some((0, 0)), Nothing, true),
        "the focus"
    );
    for (key, want) in [
        ("down", (Some((2, 0)), Row(2), false)),
        ("up", (Some((0, 0)), Row(0), false)),
        ("up", (Some((0, 0)), Row(0), false)),
    ] {
        cx.simulate_keystrokes(key);
        assert_eq!(shown_rows(cx, &state), want, "{key} over the disabled row");
    }
    for at in [
        centre(bounds(cx, parted_cell(1, 1))),
        padded(cx, parted_cell(1, 1)),
    ] {
        cx.update(|window, cx| window.blur(cx));
        redraw(cx);
        cx.simulate_click(at, Modifiers::none());
        assert!(
            focused(cx, &state),
            "a press on the disabled row gives the focus"
        );
        assert_eq!(
            shown_rows(cx, &state),
            (Some((0, 0)), Row(0), false),
            "a press on the disabled row at {at:?}"
        );
    }
}

/// K275 (2), K277 (M2), the ruling's T1 with D2: with row 1 disabled Tab
/// and Shift+Tab step over it; with row 0 disabled the focus makes (1, 0)
/// current, Shift+Tab from it wraps to the last cell, and Tab from the
/// last cell, whose wrap lands on the disabled (0, 0), is not taken: the
/// focus goes on to the Tab stop after the table, the current cell and
/// the selection stay.
#[gpui::test]
fn a_row_tables_tab_steps_over_a_disabled_row(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{None as Nothing, Row};
    let mut app = base.clone();
    let (cx, state) = rows_window(&mut app, Some(1));
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    for (key, want) in [
        ("end", (Some((0, 2)), Row(0), false)),
        ("tab", (Some((2, 0)), Row(2), false)),
        ("shift-tab", (Some((0, 2)), Row(0), false)),
    ] {
        cx.simulate_keystrokes(key);
        assert_eq!(shown_rows(cx, &state), want, "{key} over row 1");
    }

    let mut app = base.clone();
    let (cx, state) = rows_window(&mut app, Some(0));
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 0)), Nothing, true),
        "the focus with row 0 disabled"
    );
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(
        shown_rows(cx, &state),
        (Some((2, 2)), Row(2), false),
        "shift-tab with row 0 disabled"
    );
    cx.simulate_keystrokes("tab");
    assert_eq!(
        shown_rows(cx, &state),
        (Some((2, 2)), Row(2), false),
        "tab with row 0 disabled"
    );
    let gone = cx.update(|window, cx| {
        let table = gpui::Focusable::focus_handle(state.read(cx), cx);
        !table.contains_focused(window, cx) && window.focused(cx).is_some()
    });
    assert!(gone, "Tab took the focus on to the stop after the table");
}

/// K275 (1), (5), K277 (M3), the ruling's F4 and B8: a current row
/// disabled later stays current, unselected, and is ringed by
/// `list.item_focus` with `FOCUSED` and `DISABLED`, #222528 in dark and
/// #fafcfe in light; its Left, Right, Home, End and Space change nothing,
/// and Tab goes on to the next row's first cell.
#[gpui::test]
fn a_disabled_current_row_is_ringed_and_kept(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{None as Nothing, Row};
    for (context, colour) in [
        (ThemeContext::dark(), 0x0022_2528),
        (ThemeContext::light(), 0x00fa_fcfe),
    ] {
        let mut app = base.clone();
        let (cx, state) = rows_window_in(&mut app, None, context, (None, px(200.)));
        cx.update(|window, cx| {
            gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx);
        });
        let at = centre(bounds(cx, parted_cell(1, 1)));
        cx.simulate_click(at, Modifiers::none());
        cx.simulate_keystrokes("ctrl-space");
        state.update(cx, |table, cx| {
            table.delegate_mut().source_mut().disabled = Some(1);
            cx.notify();
        });
        let kept = (Some((1, 1)), Nothing, true);
        assert_eq!(shown_rows(cx, &state), kept, "disabled later");
        let want: Hsla = gpui::rgb(colour).into();
        let ring = bounds(cx, "native-table-current");
        let quads = super::button::quads_within(cx, ring);
        assert!(
            quads
                .iter()
                .any(|q| super::button::same(q.border_color, want)),
            "{colour:06x} in {quads:?}"
        );
        for key in ["left", "right", "home", "end", "space", "ctrl-space"] {
            cx.simulate_keystrokes(key);
            assert_eq!(shown_rows(cx, &state), kept, "{key}");
        }
        cx.simulate_keystrokes("tab");
        assert_eq!(shown_rows(cx, &state), (Some((2, 0)), Row(2), false), "tab");
    }
}

/// The height of the rows of `state`, which has 12, its body's viewport
/// (gpui `uniform_list.rs`, `ItemSize`), and how far its body is scrolled
/// down.
fn body_of(cx: &mut VisualTestContext, state: &PartedState) -> (f32, f32, f32) {
    redraw(cx);
    cx.update(|_, cx| {
        let scroll = state.read(cx).vertical_scroll_handle.0.borrow();
        let (high, view) = scroll.last_item_size.map_or((0.0, 0.0), |size| {
            (
                f32::from(size.contents.height) / 12.0,
                f32::from(size.item.height),
            )
        });
        (high, view, -f32::from(scroll.base_handle.offset().y))
    })
}

/// A window of [`rows_window_under`] `r`: 12 rows in a viewport of 5.72
/// rows' height, row 5 partly shown at its bottom, and the rows' height.
fn waiting_window<'a>(
    base: &TestAppContext,
    app: &'a mut TestAppContext,
    r: &native_theme::ResolvedTheme,
) -> (&'a mut VisualTestContext, PartedState, f32) {
    let mut first = base.clone();
    let (cx, state) = rows_window_under(&mut first, r, (Some(12), px(200.)));
    let (high, view, _) = body_of(cx, &state);
    assert!(high > 0.0, "the rows were laid");
    let height = px(200.0 - view + 5.72 * high);
    let (cx, state) = rows_window_under(app, r, (Some(12), height));
    (cx, state, high)
}

/// A press of `button` on row 5's middle cell, with `modifiers`, released,
/// the rows `high` high and the view at its top.
fn press_row_five(
    cx: &mut VisualTestContext,
    high: f32,
    button: MouseButton,
    modifiers: Modifiers,
) {
    let first = centre(bounds(cx, parted_cell(0, 1)));
    let at = gpui::point(first.x, first.y + px(5.0 * high));
    cx.simulate_mouse_down(at, button, modifiers);
    cx.simulate_mouse_up(at, button, modifiers);
    redraw(cx);
}

/// `ms` milliseconds on the test clock, and the frame after them.
fn wait_ms(cx: &mut VisualTestContext, ms: u64) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    cx.run_until_parked();
    redraw(cx);
}

/// K348, K303, K362, K363: a press on the partly shown row 5 makes it
/// current and selected and scrolls nothing; kde-breeze's double-click
/// interval (400 ms, K83) and 100 ms after the press, 500 ms (probe Q6,
/// K503: 475 to 527 ms at 400), the least whole rows show it, one row;
/// nothing just before. A right press and one with Shift or Control start
/// the wait too, and a second press starts it anew.
#[gpui::test]
fn a_pressed_row_is_shown_whole_the_interval_and_100_ms_later(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.timings.double_click_ms, Some(400), "precondition");
    for (button, modifiers) in [
        (MouseButton::Left, Modifiers::none()),
        (MouseButton::Right, Modifiers::none()),
        (MouseButton::Middle, Modifiers::none()),
        (MouseButton::Left, Modifiers::shift()),
    ] {
        let what = format!("{button:?}, {modifiers:?}");
        let mut app = base.clone();
        let (cx, state, high) = waiting_window(base, &mut app, &r);
        press_row_five(cx, high, button, modifiers);
        let (at, selection, _) = shown_rows(cx, &state);
        assert_eq!((at, selection), (Some((5, 1)), Row(5)), "{what}");
        assert_eq!(
            body_of(cx, &state).2,
            0.0,
            "{what}: the press scrolls nothing"
        );
        wait_ms(cx, 499);
        assert_eq!(
            body_of(cx, &state).2,
            0.0,
            "{what}: just before the wait's end"
        );
        wait_ms(cx, 1);
        let down = body_of(cx, &state).2;
        assert!(
            (down - high).abs() < 0.5,
            "{what}: at 500 ms {down}, rows {high} high"
        );
    }
    // A second press the interval after the first makes no double click
    // (probe Q6, K500) and starts the wait anew.
    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    press_row_five(cx, high, MouseButton::Left, Modifiers::none());
    wait_ms(cx, 400);
    press_row_five(cx, high, MouseButton::Left, Modifiers::none());
    wait_ms(cx, 300);
    assert_eq!(
        body_of(cx, &state).2,
        0.0,
        "a second press starts the wait anew"
    );
    wait_ms(cx, 199);
    assert_eq!(body_of(cx, &state).2, 0.0, "499 ms after the second press");
    wait_ms(cx, 1);
    let down = body_of(cx, &state).2;
    assert!(
        (down - high).abs() < 0.5,
        "500 ms after the second press: {down}"
    );
}

/// The wait's 100 ms are kde-breeze's `timings.row_reveal_extra_ms` (K503):
/// with it unstated, Qt's item view kept, a press on the part-shown row
/// makes it current and selected and nothing scrolls it, not at 500 ms nor
/// 2 s later: the connector adds no time of its own.
#[gpui::test]
fn without_the_stated_extra_a_pressed_row_waits_for_no_reveal(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.timings.row_reveal_extra_ms, Some(100), "precondition");
    r.timings.row_reveal_extra_ms = None;
    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    press_row_five(cx, high, MouseButton::Left, Modifiers::none());
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!((at, selection), (Some((5, 1)), Row(5)));
    wait_ms(cx, 500);
    assert_eq!(body_of(cx, &state).2, 0.0, "at 500 ms");
    wait_ms(cx, 1500);
    assert_eq!(body_of(cx, &state).2, 0.0, "2 s after the press");
}

/// Probe Q6 (K500 to K502, K504, K505) and probe Q1 (K465), at
/// kde-breeze's 400 ms: a second press on the part-shown row 5, 399 ms
/// after the first at the same point or 5 px to its right, is a double
/// click: the row stays part-shown 2 s later, current and selected, and
/// `TableEvent::DoubleClickedRow(5)` is told; 6 px to its right it is a
/// press, whose wait shows the row whole 500 ms after it and not 499. A
/// second press 3 px from the first across the boundary of rows 4 and 5,
/// 200 ms later, is a press on row 5, the wait from it.
#[gpui::test]
fn a_double_click_ends_the_wait_with_nothing_shown(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.timings.double_click_ms, Some(400), "precondition");
    let press = |cx: &mut VisualTestContext, at: gpui::Point<Pixels>| {
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        redraw(cx);
    };
    for (dx, double) in [(0.0, true), (5.0, true), (6.0, false)] {
        let mut app = base.clone();
        let (cx, state, high) = waiting_window(base, &mut app, &r);
        let doubles: Rc<RefCell<Vec<usize>>> = Rc::default();
        let told = doubles.clone();
        cx.update(|_, cx| {
            cx.subscribe(&state, move |_, event: &TableEvent, _| {
                if let TableEvent::DoubleClickedRow(row) = event {
                    told.borrow_mut().push(*row);
                }
            })
            .detach();
        });
        let first = centre(bounds(cx, parted_cell(0, 1)));
        let at = gpui::point(first.x, first.y + px(5.0 * high));
        press(cx, at);
        wait_ms(cx, 399);
        press(cx, gpui::point(at.x + px(dx), at.y));
        let (current, selection, _) = shown_rows(cx, &state);
        assert_eq!((current, selection), (Some((5, 1)), Row(5)), "{dx} px");
        if double {
            wait_ms(cx, 2000);
            assert_eq!(body_of(cx, &state).2, 0.0, "{dx} px: a double click");
            assert_eq!(*doubles.borrow(), [5], "{dx} px: told");
        } else {
            wait_ms(cx, 499);
            assert_eq!(body_of(cx, &state).2, 0.0, "{dx} px: 499 ms after");
            wait_ms(cx, 1);
            let down = body_of(cx, &state).2;
            assert!((down - high).abs() < 0.5, "{dx} px: 500 ms after: {down}");
            assert!(doubles.borrow().is_empty(), "{dx} px: none told");
        }
    }
    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    let first = centre(bounds(cx, parted_cell(0, 1)));
    let edge = first.y - px(high / 2.0) + px(5.0 * high);
    press(cx, gpui::point(first.x, edge - px(2.0)));
    assert_eq!(shown_rows(cx, &state).0, Some((4, 1)), "row 4 pressed");
    wait_ms(cx, 200);
    press(cx, gpui::point(first.x, edge + px(1.0)));
    let (current, selection, _) = shown_rows(cx, &state);
    assert_eq!(
        (current, selection),
        (Some((5, 1)), Row(5)),
        "row 5 pressed"
    );
    wait_ms(cx, 499);
    assert_eq!(body_of(cx, &state).2, 0.0, "499 ms after the second press");
    wait_ms(cx, 1);
    let down = body_of(cx, &state).2;
    assert!((down - high).abs() < 0.5, "500 ms after it: {down}");
}

/// Probe Q13 (K560) and probe Q14 (K564), at kde-breeze's 400 ms, of
/// the left, the middle and the right button: after Down moved the current
/// row from 2 to 3, a second press on row 2 within the
/// interval is a double click that names row 2
/// (`TableEvent::DoubleClickedRow(2)`) while row 3 stays current and
/// selected; with Down before both presses, the first press makes row 5
/// current and selected and the second, a double click naming row 5,
/// changes nothing.
#[gpui::test]
fn a_key_between_two_presses_keeps_the_current_row(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.timings.double_click_ms, Some(400), "precondition");
    for button in [MouseButton::Left, MouseButton::Middle, MouseButton::Right] {
        for key_first in [false, true] {
            let what = format!("{button:?}, Down first {key_first}");
            let mut app = base.clone();
            let (cx, state, high) = waiting_window(base, &mut app, &r);
            let doubles: Rc<RefCell<Vec<usize>>> = Rc::default();
            let told = doubles.clone();
            cx.update(|_, cx| {
                cx.subscribe(&state, move |_, event: &TableEvent, _| {
                    if let TableEvent::DoubleClickedRow(row) = event {
                        told.borrow_mut().push(*row);
                    }
                })
                .detach();
            });
            let first = centre(bounds(cx, parted_cell(0, 1)));
            let on_row = |row: f32| gpui::point(first.x, first.y + px(row * high));
            let press = |cx: &mut VisualTestContext, at: gpui::Point<Pixels>| {
                cx.simulate_mouse_down(at, button, Modifiers::none());
                cx.simulate_mouse_up(at, button, Modifiers::none());
                redraw(cx);
            };
            press(cx, on_row(2.0));
            if key_first {
                wait_ms(cx, 1100);
            }
            cx.simulate_keystrokes("down");
            assert_eq!(shown_rows(cx, &state).0, Some((3, 1)), "{what}: Down");
            if key_first {
                wait_ms(cx, 100);
                press(cx, on_row(5.0));
                let (current, selection, _) = shown_rows(cx, &state);
                assert_eq!(
                    (current, selection),
                    (Some((5, 1)), Row(5)),
                    "{what}: the first press"
                );
                wait_ms(cx, 100);
                press(cx, on_row(5.0));
                let (current, selection, _) = shown_rows(cx, &state);
                assert_eq!(
                    (current, selection),
                    (Some((5, 1)), Row(5)),
                    "{what}: the double click"
                );
                assert_eq!(*doubles.borrow(), [5], "{what}: the pressed row told");
            } else {
                wait_ms(cx, 200);
                press(cx, on_row(2.0));
                let (current, selection, _) = shown_rows(cx, &state);
                assert_eq!(
                    (current, selection),
                    (Some((3, 1)), Row(3)),
                    "{what}: a double click after a key"
                );
                assert_eq!(*doubles.borrow(), [2], "{what}: the pressed row told");
            }
        }
    }
}

/// Probe Q10 (K537, K541), at kde-breeze's 400 ms: left, right, left
/// and left, middle, left on the part-shown row 5, 100 ms apart, are three
/// presses and no double click, each starting the wait anew, the row shown
/// whole 500 ms after the third and not 499; a press on the header between
/// two left presses makes them none either. A second press 4 px right and
/// 4 px down of the first, or 5 px down, is a double click (the distance is
/// a limit on each axis, not along a straight line); 6 px down none.
#[gpui::test]
fn presses_pair_only_with_the_press_just_before(base: &mut TestAppContext) {
    use gpui::MouseButton::{Left, Middle, Right};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.timings.double_click_ms, Some(400), "precondition");
    let press = |cx: &mut VisualTestContext, at: gpui::Point<Pixels>, button| {
        cx.simulate_mouse_down(at, button, Modifiers::none());
        cx.simulate_mouse_up(at, button, Modifiers::none());
        redraw(cx);
    };
    let told = |cx: &mut VisualTestContext, state: &PartedState| {
        let doubles: Rc<RefCell<Vec<usize>>> = Rc::default();
        let heard = doubles.clone();
        cx.update(|_, cx| {
            cx.subscribe(state, move |_, event: &TableEvent, _| {
                if let TableEvent::DoubleClickedRow(row) = event {
                    heard.borrow_mut().push(*row);
                }
            })
            .detach();
        });
        doubles
    };
    for between in [Right, Middle] {
        let mut app = base.clone();
        let (cx, state, high) = waiting_window(base, &mut app, &r);
        let doubles = told(cx, &state);
        let first = centre(bounds(cx, parted_cell(0, 1)));
        let at = gpui::point(first.x, first.y + px(5.0 * high));
        for button in [Left, between, Left] {
            press(cx, at, button);
            wait_ms(cx, 100);
        }
        assert!(doubles.borrow().is_empty(), "{between:?}: none told");
        wait_ms(cx, 499 - 100);
        assert_eq!(
            body_of(cx, &state).2,
            0.0,
            "{between:?}: 499 ms after the third"
        );
        wait_ms(cx, 1);
        let down = body_of(cx, &state).2;
        assert!(
            (down - high).abs() < 0.5,
            "{between:?}: 500 ms after the third: {down}"
        );
    }
    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    let doubles = told(cx, &state);
    let first = centre(bounds(cx, parted_cell(0, 1)));
    let at = gpui::point(first.x, first.y + px(5.0 * high));
    press(cx, at, Left);
    wait_ms(cx, 100);
    let title = centre(bounds(cx, TITLES[1]));
    press(cx, title, Left);
    wait_ms(cx, 100);
    press(cx, at, Left);
    assert!(doubles.borrow().is_empty(), "a press on the header between");
    for ((dx, dy), double) in [((4.0, 4.0), true), ((0.0, 5.0), true), ((0.0, 6.0), false)] {
        let mut app = base.clone();
        let (cx, state, high) = waiting_window(base, &mut app, &r);
        let doubles = told(cx, &state);
        let first = centre(bounds(cx, parted_cell(0, 1)));
        let at = gpui::point(first.x, first.y + px(4.0 * high));
        press(cx, at, Left);
        wait_ms(cx, 200);
        press(cx, gpui::point(at.x + px(dx), at.y + px(dy)), Left);
        let want: &[usize] = if double { &[4] } else { &[] };
        assert_eq!(*doubles.borrow(), want, "({dx}, {dy})");
    }
}

/// Probe Q11 at kde-breeze's 400 ms, in [`waiting_window`]'s table, presses
/// 100 ms apart: a left press on row 4 2 px above row 5, one on row 5 1 px
/// below its top and one more there are no double click, the third a first
/// press whose wait shows row 5 whole 500 ms after it (K549); with row
/// 5 disabled, a press on row 4, one on row 5 and one on row 4 again are
/// none either (K550); two right presses and two middle presses on row
/// 5 are a double click, told, that leaves the wait the first press
/// started, row 5 shown whole 500 ms after the first (K552); a right
/// press on row 3, then two left presses on row 5, the second a double
/// click, told, which ends the wait (K553); after the first three of
/// K549's presses a fourth on row 5, the one double click, told
/// (K728); a left press on row 3, then a right one on row 5, none,
/// row 5 shown whole 500 ms after the right press, its own wait
/// (K729).
#[gpui::test]
fn presses_pair_by_qts_two_levels_in_a_table(base: &mut TestAppContext) {
    use gpui::MouseButton::{Left, Middle, Right};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.timings.double_click_ms, Some(400), "precondition");
    let mut first = base.clone();
    let (cx, state) = rows_window_under(&mut first, &r, (Some(12), px(200.)));
    let (high, view, _) = body_of(cx, &state);
    let height = px(200.0 - view + 5.72 * high);
    fn open(
        app: &mut TestAppContext,
        disabled: Option<usize>,
        height: Pixels,
    ) -> (
        &mut VisualTestContext,
        PartedState,
        Rc<RefCell<Vec<usize>>>,
        gpui::Point<Pixels>,
    ) {
        let (cx, state) = rows_window_in(app, disabled, ThemeContext::light(), (Some(12), height));
        let doubles: Rc<RefCell<Vec<usize>>> = Rc::default();
        let heard = doubles.clone();
        cx.update(|_, cx| {
            cx.subscribe(&state, move |_, event: &TableEvent, _| {
                if let TableEvent::DoubleClickedRow(row) = event {
                    heard.borrow_mut().push(*row);
                }
            })
            .detach();
        });
        let centre_row = centre(bounds(cx, parted_cell(0, 1)));
        (cx, state, doubles, centre_row)
    }
    let presses = |cx: &mut VisualTestContext, list: &[(gpui::Point<Pixels>, MouseButton)]| {
        for (ix, &(at, button)) in list.iter().enumerate() {
            if ix > 0 {
                wait_ms(cx, 100);
            }
            cx.simulate_mouse_down(at, button, Modifiers::none());
            cx.simulate_mouse_up(at, button, Modifiers::none());
            redraw(cx);
        }
    };
    let shown_at = |cx: &mut VisualTestContext, state: &PartedState, ms: u64, case: &str| {
        wait_ms(cx, ms - 1);
        assert_eq!(body_of(cx, state).2, 0.0, "{case}: {} ms after", ms - 1);
        wait_ms(cx, 1);
        let down = body_of(cx, state).2;
        assert!((down - high).abs() < 0.5, "{case}: {ms} ms after: {down}");
    };
    let mut app = base.clone();
    let (cx, state, doubles, c) = open(&mut app, None, height);
    let top = c.y + px(4.5 * high);
    let (four, five) = (
        gpui::point(c.x, top - px(2.)),
        gpui::point(c.x, top + px(1.)),
    );
    presses(cx, &[(four, Left), (five, Left), (five, Left)]);
    assert!(doubles.borrow().is_empty(), "K549: none told");
    let (at, _, _) = shown_rows(cx, &state);
    assert_eq!(at, Some((5, 1)), "K549: row 5 current");
    shown_at(cx, &state, 500, "K549");
    let mut app = base.clone();
    let (cx, state, doubles, _) = open(&mut app, Some(5), height);
    presses(cx, &[(four, Left), (five, Left), (four, Left)]);
    assert!(doubles.borrow().is_empty(), "K550: none told");
    let (at, _, _) = shown_rows(cx, &state);
    assert_eq!(at, Some((4, 1)), "K550: row 4 current");
    let mid = gpui::point(c.x, c.y + px(5.0 * high));
    for button in [Right, Middle] {
        let mut app = base.clone();
        let (cx, state, doubles, _) = open(&mut app, None, height);
        presses(cx, &[(mid, button), (mid, button)]);
        assert_eq!(*doubles.borrow(), [5], "K552, {button:?}: told");
        shown_at(cx, &state, 400, &format!("K552, {button:?}"));
    }
    let mut app = base.clone();
    let (cx, state, doubles, _) = open(&mut app, None, height);
    let three = gpui::point(c.x, c.y + px(3.0 * high));
    presses(cx, &[(three, Right), (mid, Left), (mid, Left)]);
    assert_eq!(*doubles.borrow(), [5], "K553: the third told");
    wait_ms(cx, 2000);
    assert_eq!(body_of(cx, &state).2, 0.0, "K553: the wait ended");
    let mut app = base.clone();
    let (cx, _, doubles, _) = open(&mut app, None, height);
    presses(
        cx,
        &[(four, Left), (five, Left), (five, Left), (five, Left)],
    );
    assert_eq!(*doubles.borrow(), [5], "K728: the fourth told");
    let mut app = base.clone();
    let (cx, state, doubles, _) = open(&mut app, None, height);
    presses(cx, &[(three, Left), (mid, Right)]);
    assert!(doubles.borrow().is_empty(), "K729: none told");
    shown_at(cx, &state, 500, "K729: the right press's own wait");
}

/// K362, K363: during the wait any key the table receives with the focus
/// ends it, Control and Space, which scrolls nothing, and F5, which the
/// table does nothing with, alike; a wheel's scroll ends it too; the focus
/// leaving the table does not; neither do rows inserted above the current
/// row, which take it out of view: at the end it is shown whole, by four
/// rows, and rows inserted after the end scroll nothing. A theme that
/// states no interval: no wait, nothing scrolled.
#[gpui::test]
fn the_wait_after_a_press_ends_at_a_key_or_a_scroll(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for key in ["ctrl-space", "f5"] {
        let mut app = base.clone();
        let (cx, state, high) = waiting_window(base, &mut app, &r);
        press_row_five(cx, high, MouseButton::Left, Modifiers::none());
        cx.simulate_keystrokes(key);
        wait_ms(cx, 500);
        assert_eq!(body_of(cx, &state).2, 0.0, "{key} ended the wait");
    }
    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    press_row_five(cx, high, MouseButton::Left, Modifiers::none());
    let over = centre(bounds(cx, parted_cell(2, 1)));
    cx.simulate_event(gpui::ScrollEvent {
        position: over,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-10.))),
        modifiers: Modifiers::default(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    redraw(cx);
    let wheeled = body_of(cx, &state).2;
    assert!(
        wheeled > 0.0 && (wheeled - high).abs() > 0.5,
        "the wheel scrolled {wheeled}"
    );
    wait_ms(cx, 500);
    assert_eq!(body_of(cx, &state).2, wheeled, "the wheel ended the wait");

    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    press_row_five(cx, high, MouseButton::Left, Modifiers::none());
    focus_next(cx);
    wait_ms(cx, 500);
    let down = body_of(cx, &state).2;
    assert!(
        (down - high).abs() < 0.5,
        "the focus gone, the wait ran: {down}"
    );

    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    press_row_five(cx, high, MouseButton::Left, Modifiers::none());
    state.update(cx, |table, cx| {
        table.delegate_mut().source_mut().rows = Some(15);
        TableMirror::rows_inserted(table, 0, 3, cx);
    });
    redraw(cx);
    assert_eq!(body_of(cx, &state).2, 0.0, "the insert scrolls nothing");
    wait_ms(cx, 500);
    let (at, _, _) = shown_rows(cx, &state);
    assert_eq!(at, Some((8, 1)), "the current row moved with its item");
    let down = body_of(cx, &state).2;
    assert!(
        (down - 4.0 * high).abs() < 0.5,
        "row 8 shown whole at the end: {down}"
    );
    state.update(cx, |table, cx| {
        table.delegate_mut().source_mut().rows = Some(18);
        TableMirror::rows_inserted(table, 0, 3, cx);
    });
    wait_ms(cx, 500);
    let after = body_of(cx, &state).2;
    assert!(
        (after - 4.0 * high).abs() < 0.5,
        "after the end nothing follows: {after}"
    );

    let mut none = r.clone();
    none.timings.double_click_ms = None;
    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &none);
    press_row_five(cx, high, MouseButton::Left, Modifiers::none());
    wait_ms(cx, 1000);
    assert_eq!(body_of(cx, &state).2, 0.0, "no interval, no wait");
}

/// K362, K363: a Control press starts the wait as a plain one, and
/// Control let go of after it ends nothing (a key's release is not
/// measured, and ends nothing until it is); Shift pressed alone during the
/// wait ends it as a key does. Row 0 removed during the wait, with the view
/// at the rows' end, pulls the offset back a row to the rows' new end, and
/// that ends nothing: at the end the current row, cut at the view's top, is
/// shown whole.
#[gpui::test]
fn a_modifier_pressed_ends_the_wait_and_one_let_go_of_or_a_removal_does_not(
    base: &mut TestAppContext,
) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    cx.simulate_modifiers_change(Modifiers::control());
    press_row_five(cx, high, MouseButton::Left, Modifiers::control());
    assert_eq!(shown_rows(cx, &state).0, Some((5, 1)), "Control's press");
    cx.simulate_modifiers_change(Modifiers::none());
    redraw(cx);
    wait_ms(cx, 500);
    let down = body_of(cx, &state).2;
    assert!(
        (down - high).abs() < 0.5,
        "Control let go of ended nothing: {down}"
    );

    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    press_row_five(cx, high, MouseButton::Left, Modifiers::none());
    cx.simulate_modifiers_change(Modifiers::shift());
    cx.simulate_modifiers_change(Modifiers::none());
    redraw(cx);
    wait_ms(cx, 500);
    assert_eq!(body_of(cx, &state).2, 0.0, "Shift alone ended the wait");

    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    let first = centre(bounds(cx, parted_cell(0, 1)));
    wheel_down(cx, 20.0 * high);
    let end = body_of(cx, &state).2;
    assert!(
        (end - (12.0 - 5.72) * high).abs() < 0.5,
        "the view at the rows' end: {end}"
    );
    let at = gpui::point(first.x, first.y + px(6.0 * high - end));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    redraw(cx);
    assert_eq!(shown_rows(cx, &state).0, Some((6, 1)), "the cut row 6");
    state.update(cx, |table, cx| {
        table.delegate_mut().source_mut().rows = Some(11);
        TableMirror::rows_removed(table, 0, 1, cx);
    });
    redraw(cx);
    redraw(cx);
    let pulled = body_of(cx, &state).2;
    assert!(
        (pulled - 5.28 * high).abs() < 0.5,
        "the removal pulled the view to the new end: {pulled}"
    );
    assert_eq!(shown_rows(cx, &state).0, Some((5, 1)), "row 6 moved up");
    wait_ms(cx, 500);
    let down = body_of(cx, &state).2;
    assert!(
        (down - 5.0 * high).abs() < 0.5,
        "row 5 shown whole at the end: {down}"
    );
}

/// K381: Escape on a focused table, once and twice, changes neither
/// the current cell nor the selection, and the table keeps the focus, in a
/// table that selects rows and in one that selects cells, where component's
/// table clears its selection (`TableState::action_cancel`).
#[gpui::test]
fn escape_changes_nothing_in_a_focused_table(base: &mut TestAppContext) {
    use gpui::Focusable as _;
    use gpui_component::table::TableSelection::{Cell, Row};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for (cells, selected) in [(false, Row(2)), (true, Cell(2, 1))] {
        let mut app = base.clone();
        let (cx, state, _) = waiting_window(base, &mut app, &r);
        state.update(cx, |table, _| table.cell_selectable = cells);
        redraw(cx);
        let at = centre(bounds(cx, parted_cell(2, 1)));
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        redraw(cx);
        let before = shown_rows(cx, &state);
        assert_eq!(
            (before.0, before.1),
            (Some((2, 1)), selected),
            "cells {cells}"
        );
        for time in [1, 2] {
            cx.simulate_keystrokes("escape");
            redraw(cx);
            let after = shown_rows(cx, &state);
            assert_eq!(after, before, "cells {cells}: Escape {time}");
            let focused =
                cx.update(|window, cx| state.read(cx).focus_handle(cx).is_focused(window));
            assert!(focused, "cells {cells}: Escape {time} kept the focus");
        }
    }
}

/// Probe G5 (K445, 27 of 27): Escape on a focused table inside a dialog,
/// a row or a cell selected, closes the dialog, its current cell and its
/// selection as they were (K381), where the mirror kept Escape from
/// component's table, which clears the selection, and so from the dialog.
#[gpui::test]
fn escape_on_a_table_in_a_dialog_closes_the_dialog(base: &mut TestAppContext) {
    use crate::widgets::{Shown, open_dialog};
    use gpui_component::table::TableSelection::{Cell as Chosen, Row};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for (cells, selected) in [(false, Row(2)), (true, Chosen(2, 1))] {
        let mut app = base.clone();
        let applied = app.update(|cx| {
            gpui_component::init(cx);
            gpui_base::LayoutDirection::Ltr.set_global(cx);
            crate::apply(&r, cx)
        });
        assert_eq!(applied, Ok(()), "the theme maps");
        let handle = app.add_window(|window, cx| {
            let page = cx.new(|_| Harness {
                build: Box::new(|_, _| div().into_any_element()),
            });
            gpui_component::Root::new(page, window, cx)
        });
        let cx = &mut VisualTestContext::from_window(handle.into(), &app);
        cx.simulate_resize(gpui::size(px(1000.), px(800.)));
        redraw(cx);
        let held: Rc<RefCell<Option<PartedState>>> = Rc::default();
        let closed = Rc::new(Cell::new(false));
        let shown = cx.update(|window, cx| {
            let (held, closed) = (held.clone(), closed.clone());
            open_dialog(window, cx, move |dialog, window, cx| {
                let closed = closed.clone();
                let rows = (Some(12), px(200.));
                dialog
                    .title("Title")
                    .child(rows_element(None, rows, px(400.), &held, window, cx))
                    .on_close(move |_, _| closed.set(true))
            })
        });
        assert!(matches!(shown, Shown::Ours), "the crate's dialog");
        cx.run_until_parked();
        redraw(cx);
        let state = held.borrow().clone().expect("the table was drawn");
        state.update(cx, |table, _| table.cell_selectable = cells);
        redraw(cx);
        let at = centre(bounds(cx, parted_cell(2, 1)));
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        redraw(cx);
        let before = shown_rows(cx, &state);
        assert_eq!(
            (before.0, before.1),
            (Some((2, 1)), selected),
            "cells {cells}"
        );
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        redraw(cx);
        assert!(closed.get(), "cells {cells}: Escape closed the dialog");
        let after = cx.update(|_, cx| {
            let table = state.read(cx);
            (table.delegate().current().get(), table.selection())
        });
        assert_eq!(
            after,
            (Some((2, 1)), selected),
            "cells {cells}: the current cell and the selection kept"
        );
    }
}

/// A wheel's scroll of `down` pixels over row 2's middle cell.
fn wheel_down(cx: &mut VisualTestContext, down: f32) {
    let over = centre(bounds(cx, parted_cell(2, 1)));
    cx.simulate_event(gpui::ScrollEvent {
        position: over,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-down))),
        modifiers: Modifiers::default(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    redraw(cx);
}

/// K363 (3) with the view scrolled first, by a wheel's 3 or 3.3 px: a
/// left press on the scroll bar's handle, released where it was pressed,
/// sets the body's offset again from the handle's place (gpui-base
/// `scrollbar.rs`, the bar's mouse-down and mouse-up handlers) and moves
/// it less than half a device pixel, and the wait goes on: at its end row 5
/// is shown whole, one row down. At scales 1, 1.25 and 2.
#[gpui::test]
fn a_press_on_the_scroll_bars_handle_ends_no_wait(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for (scale, wheel) in [1.0_f32, 1.25, 2.0]
        .into_iter()
        .flat_map(|scale| [(scale, 3.0_f32), (scale, 3.3)])
    {
        let at = format!("{wheel} px at {scale}");
        let mut app = base.clone();
        let (cx, state, high) = waiting_window(base, &mut app, &r);
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        wheel_down(cx, wheel);
        let wheeled = body_of(cx, &state).2;
        assert!(wheeled > 0.0, "{at}: the wheel scrolled {wheeled}");
        press_row_five(cx, high, MouseButton::Left, Modifiers::none());
        assert_eq!(body_of(cx, &state).2, wheeled, "{at}: the press");
        let handle = scroll_handle_at(cx, &state, high);
        cx.simulate_mouse_down(handle, MouseButton::Left, Modifiers::none());
        redraw(cx);
        cx.simulate_mouse_up(handle, MouseButton::Left, Modifiers::none());
        redraw(cx);
        let pressed = body_of(cx, &state).2;
        if pressed != wheeled {
            println!("{at}: the press on the handle set {wheeled} to {pressed}");
        }
        assert!(
            (pressed - wheeled).abs() * scale < 0.5,
            "{at}: the press on the handle at {handle:?} moved it, {wheeled} to {pressed}"
        );
        assert_eq!(
            shown_rows(cx, &state).0,
            Some((5, 1)),
            "{at}: the press was the bar's"
        );
        wait_ms(cx, 500);
        let down = body_of(cx, &state).2;
        assert!(
            (down - high).abs() < 0.5,
            "{at}: the wait went on: {down}, rows {high} high"
        );
    }
}

/// K363 (3): a drag of the scroll bar's handle, the view scrolled first
/// by a wheel's 3 px, ends the wait: nothing scrolls at its end.
#[gpui::test]
fn a_drag_of_the_scroll_bars_handle_ends_the_wait(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    wheel_down(cx, 3.0);
    press_row_five(cx, high, MouseButton::Left, Modifiers::none());
    let before = body_of(cx, &state).2;
    let handle = scroll_handle_at(cx, &state, high);
    let dragged = gpui::point(handle.x, handle.y + px(10.));
    cx.simulate_mouse_down(handle, MouseButton::Left, Modifiers::none());
    redraw(cx);
    cx.simulate_mouse_move(dragged, Some(MouseButton::Left), Modifiers::none());
    redraw(cx);
    cx.simulate_mouse_up(dragged, MouseButton::Left, Modifiers::none());
    redraw(cx);
    let after = body_of(cx, &state).2;
    assert!(
        after - before >= 0.5,
        "the handle dragged down: {before} to {after}"
    );
    wait_ms(cx, 500);
    assert_eq!(body_of(cx, &state).2, after, "the drag ended the wait");
}

/// component lays a table's vertical scroll bar over the rows' far end
/// (`TableState::render_vertical_scrollbar`); Qt's stands beside the
/// viewport. A press on the bar's groove over row 4, in a table that
/// selects rows and in one that selects cells, is the bar's: the body
/// scrolls as the bar's click asks, and the row is neither made current
/// nor selected; a press on the last cell 30 px inside the body's right,
/// off the bar, is the row's.
#[gpui::test]
fn a_press_on_the_scroll_bar_over_a_row_is_the_bars(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for cells in [false, true] {
        let mut app = base.clone();
        let (cx, state, high) = waiting_window(base, &mut app, &r);
        state.update(cx, |table, _| table.cell_selectable = cells);
        redraw(cx);
        let right = cx.update(|_, cx| {
            let scroll = state.read(cx).vertical_scroll_handle.0.borrow();
            scroll.base_handle.bounds().right()
        });
        let first = bounds(cx, parted_cell(0, 1));
        let y = first.bottom() + px(3.5 * high);
        let bar = gpui::point(right - gpui_base::Scrollbar::width() / 2., y);
        cx.simulate_mouse_down(bar, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(bar, MouseButton::Left, Modifiers::none());
        redraw(cx);
        let (at, selection, _) = shown_rows(cx, &state);
        assert_eq!(
            (at, selection),
            (None, gpui_component::table::TableSelection::None),
            "cells {cells}: the bar's press chose no row"
        );
        assert!(
            body_of(cx, &state).2 > 0.0,
            "cells {cells}: the bar's press scrolled"
        );
        let mut app = base.clone();
        let (cx, state, _) = waiting_window(base, &mut app, &r);
        state.update(cx, |table, _| table.cell_selectable = cells);
        redraw(cx);
        let before = gpui::point(right - px(30.), y);
        cx.simulate_mouse_down(before, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(before, MouseButton::Left, Modifiers::none());
        redraw(cx);
        assert_eq!(
            shown_rows(cx, &state).0,
            Some((4, 2)),
            "cells {cells}: before the bar"
        );
        assert_eq!(body_of(cx, &state).2, 0.0, "cells {cells}: before the bar");
    }
}

/// K274 (6), K276 (3): a left press on a disabled row's header strip, in a
/// table that selects cells, and on its bottom line, which is its row's and
/// no cell's, in one that selects rows and one that selects cells, changes
/// neither the current cell, the selection nor the scroll, then or the
/// wait's length later; a press on the scroll bar over the disabled
/// row is the bar's and scrolls.
#[gpui::test]
fn a_press_on_a_disabled_rows_header_or_line_changes_nothing(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for cells in [false, true] {
        let mut app = base.clone();
        let (cx, state, high) = waiting_window(base, &mut app, &r);
        state.update(cx, |table, cx| {
            table.cell_selectable = cells;
            table.delegate_mut().source_mut().disabled = Some(4);
            cx.notify();
        });
        redraw(cx);
        let first = centre(bounds(cx, parted_cell(0, 1)));
        cx.simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(first, MouseButton::Left, Modifiers::none());
        redraw(cx);
        let before = (shown_rows(cx, &state), body_of(cx, &state).2);
        let cell = bounds(cx, parted_cell(0, 0));
        let cell = Bounds::new(
            gpui::point(cell.left(), cell.top() + px(4.0 * high)),
            cell.size,
        );
        // The selectors are the cells' contents, centred down in the cell's
        // padding; the row's line lies under its cells.
        let pad = (high - 1.0 - f32::from(cell.size.height)) / 2.0;
        let next = bounds(cx, parted_cell(1, 0)).top() - bounds(cx, parted_cell(0, 0)).top();
        assert_eq!(f32::from(next), high, "the rows' pitch");
        let line = gpui::point(centre(cell).x, cell.bottom() + px(pad + 0.5));
        let body = cx.update(|_, cx| {
            let scroll = state.read(cx).vertical_scroll_handle.0.borrow();
            scroll.base_handle.bounds()
        });
        let header = gpui::point(body.left() + px(2.), centre(cell).y);
        let presses = if cells {
            vec![("its bottom line", line), ("its header", header)]
        } else {
            vec![("its bottom line", line)]
        };
        for (what, at) in presses {
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            redraw(cx);
            assert_eq!(
                (shown_rows(cx, &state), body_of(cx, &state).2),
                before,
                "cells {cells}: a press on {what} at {at:?}"
            );
            wait_ms(cx, 500);
            assert_eq!(
                (shown_rows(cx, &state), body_of(cx, &state).2),
                before,
                "cells {cells}: {what}, an interval later"
            );
        }
        let right = cx.update(|_, cx| {
            let scroll = state.read(cx).vertical_scroll_handle.0.borrow();
            scroll.base_handle.bounds().right()
        });
        let bar = gpui::point(right - gpui_base::Scrollbar::width() / 2., centre(cell).y);
        cx.simulate_mouse_down(bar, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(bar, MouseButton::Left, Modifiers::none());
        redraw(cx);
        assert!(
            body_of(cx, &state).2 > before.1,
            "cells {cells}: the bar's press over the disabled row scrolled"
        );
    }
}

/// Review 15, S2: in a table whose columns are wider than it, a press on
/// the sideways scroll bar, which component lays over the table's bottom
/// (`TableState::render_horizontal_scrollbar`), over a disabled row is the
/// bar's: the columns scroll, as one over an enabled row.
#[gpui::test]
fn a_press_on_the_sideways_bar_over_a_disabled_row_is_the_bars(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for disabled in [false, true] {
        let mut app = base.clone();
        app.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
        let held: Rc<RefCell<Option<PartedState>>> = Rc::default();
        let build = rows_build(None, (Some(12), px(200.)), px(150.), held.clone());
        let cx = window_with_preset_resolved(&mut app, &r, build);
        let state = held.borrow().clone().expect("the table was drawn");
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        redraw(cx);
        let (high, _, _) = body_of(cx, &state);
        let (wide, body, scrolls) = cx.update(|_, cx| {
            let table = state.read(cx);
            let side = &table.horizontal_scroll_handle;
            let body = table.vertical_scroll_handle.0.borrow().base_handle.bounds();
            (side.bounds(), body, side.max_offset().x > px(0.))
        });
        assert!(scrolls, "the columns are wider than the table");
        let y = body.bottom() - gpui_base::Scrollbar::width() / 2.;
        let row = (f32::from(y - body.top()) / high).floor() as usize;
        if disabled {
            state.update(cx, |table, cx| {
                table.delegate_mut().source_mut().disabled = Some(row);
                cx.notify();
            });
            redraw(cx);
        }
        let before = cx.update(|_, cx| state.read(cx).horizontal_scroll_handle.offset().x);
        // Past the handle, a little over half the track long, and off the
        // vertical bar at the right.
        let along = gpui::point(wide.left() + wide.size.width * 0.66, y);
        cx.simulate_mouse_down(along, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(along, MouseButton::Left, Modifiers::none());
        redraw(cx);
        let after = cx.update(|_, cx| state.read(cx).horizontal_scroll_handle.offset().x);
        assert_ne!(
            after, before,
            "disabled {disabled}: the press on the bar over row {row} scrolled sideways"
        );
    }
}

/// A point on the vertical scroll bar's handle of a [`waiting_window`]
/// scrolled a few pixels: in the middle of the bar, laid
/// `Scrollbar::width()` across at the body's right, one row below row 0's
/// bottom, where the handle, half the track long, lies.
fn scroll_handle_at(
    cx: &mut VisualTestContext,
    state: &PartedState,
    high: f32,
) -> gpui::Point<Pixels> {
    let right = cx.update(|_, cx| {
        let scroll = state.read(cx).vertical_scroll_handle.0.borrow();
        scroll.base_handle.bounds().right()
    });
    let first = bounds(cx, parted_cell(0, 1));
    gpui::point(
        right - gpui_base::Scrollbar::width() / 2.,
        first.bottom() + px(high),
    )
}

/// K363 (1): with the focus on another widget, a key there ends no wait,
/// F5 alike; a Tab or Shift+Tab that takes the focus out of the table, onto
/// the next widget from before a disabled row (K275 (2)), is the window's
/// and ends none; a Tab the table keeps, Ctrl+Tab too, ends it.
#[gpui::test]
fn the_wait_goes_on_past_a_key_the_table_does_not_keep(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let mut app = base.clone();
    let (cx, state, high) = waiting_window(base, &mut app, &r);
    press_row_five(cx, high, MouseButton::Left, Modifiers::none());
    focus_next(cx);
    cx.simulate_keystrokes("f5");
    wait_ms(cx, 500);
    let down = body_of(cx, &state).2;
    assert!(
        (down - high).abs() < 0.5,
        "F5 with the focus elsewhere: {down}"
    );

    let mut app = base.clone();
    let (cx, state, _) = waiting_window(base, &mut app, &r);
    wheel_down(cx, 3.0);
    let at = centre(bounds(cx, parted_cell(0, 0)));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    redraw(cx);
    assert_eq!(shown_rows(cx, &state).0, Some((0, 0)), "precondition");
    state.update(cx, |table, _| {
        table.delegate_mut().source_mut().disabled = Some(11)
    });
    cx.simulate_keystrokes("shift-tab");
    redraw(cx);
    assert!(
        !cx.update(|window, cx| {
            use gpui::Focusable as _;
            state.read(cx).focus_handle(cx).is_focused(window)
        }),
        "the Shift+Tab took the focus out"
    );
    assert_eq!(
        shown_rows(cx, &state).0,
        Some((0, 0)),
        "the Shift+Tab moved no cell"
    );
    assert!(
        (body_of(cx, &state).2 - 3.0).abs() < 0.01,
        "nothing scrolled yet"
    );
    wait_ms(cx, 500);
    let down = body_of(cx, &state).2;
    assert_eq!(down, 0.0, "a Shift+Tab out: row 0 shown whole");

    for key in ["tab", "ctrl-tab"] {
        let mut app = base.clone();
        let (cx, state, high) = waiting_window(base, &mut app, &r);
        press_row_five(cx, high, MouseButton::Left, Modifiers::none());
        cx.simulate_keystrokes(key);
        redraw(cx);
        assert_eq!(
            shown_rows(cx, &state).0,
            Some((5, 2)),
            "{key} kept in the table"
        );
        let moved = body_of(cx, &state).2;
        state.update(cx, |table, cx| {
            table.delegate_mut().source_mut().rows = Some(15);
            TableMirror::rows_inserted(table, 0, 3, cx);
        });
        wait_ms(cx, 500);
        assert_eq!(shown_rows(cx, &state).0, Some((8, 2)), "{key}: moved down");
        assert_eq!(body_of(cx, &state).2, moved, "{key} ended the wait");
    }
}

/// Probe Q1 (K472: a per-pixel `QTableView` of 12 rows, its viewport
/// 166 for rows 30 high, 5.53 rows, scrolled 7 px): a page from a view
/// scrolled part of a row is floor(5.53) = 5 rows as from a whole-row
/// scroll: from the cut top row 0 Page Down reaches 5, then 10; from row 1,
/// 6; from row 3, 8; Page Up from rows 1 and 3, 0; Page Up on the cut top
/// row 0 moves nothing and leaves it cut, 7 px scrolled.
#[gpui::test]
fn a_page_from_a_view_scrolled_part_of_a_row_is_k472s(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), px(200.)));
    let (high, view, _) = body_of(cx, &state);
    assert!(high > 0.0, "the rows were laid");
    let height = px(200.0 - view + 5.53 * high);
    for (downs, keys) in [
        (0, &[("pagedown", 5), ("pagedown", 10)][..]),
        (0, &[("pageup", 0)][..]),
        (1, &[("pagedown", 6)][..]),
        (1, &[("pageup", 0)][..]),
        (3, &[("pagedown", 8)][..]),
        (3, &[("pageup", 0)][..]),
    ] {
        let mut app = base.clone();
        let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), height));
        cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
        for _ in 0..downs {
            cx.simulate_keystrokes("down");
        }
        cx.update(|_, cx| {
            let scroll = state.read(cx).vertical_scroll_handle.0.borrow();
            scroll.base_handle.set_offset(gpui::point(px(0.), px(-7.)));
        });
        assert_eq!(
            body_of(cx, &state).2,
            7.0,
            "from row {downs}: scrolled 7 px"
        );
        for &(key, row) in keys {
            cx.simulate_keystrokes(key);
            let (at, selection, _) = shown_rows(cx, &state);
            let want = if row == downs && downs == 0 {
                (Some((0, 0)), gpui_component::table::TableSelection::None)
            } else {
                (Some((row, 0)), Row(row))
            };
            assert_eq!((at, selection), want, "{key} from row {downs}");
            if row == downs {
                assert_eq!(body_of(cx, &state).2, 7.0, "{key}: the cut row left cut");
            }
        }
    }
}

/// K274 (1): 12 rows in a viewport of 5.72 rows' height, row 5 partly in
/// view: Page Down from (0, 0) goes to (5, 0), the rows wholly in view,
/// and scrolls by one row, the least that shows it whole; Down onto the
/// partly shown row scrolls it whole too; Page Up goes back five rows and
/// scrolls the row to the top.
#[gpui::test]
fn a_row_tables_page_is_the_rows_wholly_in_view(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), px(200.)));
    let (high, view, _) = body_of(cx, &state);
    assert!(high > 0.0, "the rows were laid");
    let height = px(200.0 - view + 5.72 * high);
    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), height));
    let (_, view, _) = body_of(cx, &state);
    assert!(
        (view / high - 5.72).abs() < 0.01,
        "{view} for rows {high} high"
    );
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    for (key, want, rows_down) in [
        ("pagedown", (Some((5, 0)), Row(5)), 1.0),
        ("down", (Some((6, 0)), Row(6)), 2.0),
        ("pageup", (Some((1, 0)), Row(1)), 1.0),
        ("pageup", (Some((0, 0)), Row(0)), 0.0),
    ] {
        cx.simulate_keystrokes(key);
        let (at, selection, _) = shown_rows(cx, &state);
        assert_eq!((at, selection), want, "{key}");
        let (_, _, down) = body_of(cx, &state);
        assert!(
            (down - rows_down * high).abs() < 0.5,
            "{key}: scrolled {down}, rows {high} high"
        );
    }
}

/// K275 (7), K277 (M5), the ruling's E1 to E4: rows inserted or removed
/// above the current row move it and the selection with their item; the
/// current row removed, the next enabled row is current, in the same
/// column, and selected, past a disabled one, and where no row follows the
/// new last row.
#[gpui::test]
fn a_removed_current_row_passes_to_the_next_enabled(cx: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let (cx, state) = rows_window_in(cx, None, ThemeContext::light(), (Some(6), px(300.)));
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    let at = centre(bounds(cx, parted_cell(1, 1)));
    cx.simulate_click(at, Modifiers::none());
    state.update(cx, |table, cx| {
        table.delegate_mut().source_mut().rows = Some(7);
        TableMirror::rows_inserted(table, 0, 1, cx);
    });
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!(
        (at, selection),
        (Some((2, 1)), Row(2)),
        "a row inserted above"
    );
    state.update(cx, |table, cx| {
        table.delegate_mut().source_mut().rows = Some(6);
        TableMirror::rows_removed(table, 0, 1, cx);
    });
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!(
        (at, selection),
        (Some((1, 1)), Row(1)),
        "a row removed above"
    );
    state.update(cx, |table, cx| {
        table.delegate_mut().source_mut().rows = Some(7);
        TableMirror::rows_inserted(table, 1, 1, cx);
    });
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!(
        (at, selection),
        (Some((2, 1)), Row(2)),
        "a row inserted at the current row"
    );
    state.update(cx, |table, cx| {
        let source = table.delegate_mut().source_mut();
        source.rows = Some(6);
        source.disabled = Some(2);
        TableMirror::rows_removed(table, 2, 1, cx);
    });
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!(
        (at, selection),
        (Some((3, 1)), Row(3)),
        "past a disabled row"
    );
    cx.simulate_keystrokes("ctrl-end");
    state.update(cx, |table, cx| {
        table.delegate_mut().source_mut().rows = Some(5);
        TableMirror::rows_removed(table, 5, 1, cx);
    });
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!(
        (at, selection),
        (Some((4, 2)), Row(4)),
        "the last row removed"
    );
}

/// K275 (7), K277 (M5) in a table that selects cells: rows inserted or
/// removed above the current cell move it and its selected cell with their
/// item, the column kept; the current cell's row removed, the next row's
/// cell in the same column is current and selected. In a table that
/// selects rows, a selected row the application removes while the current
/// row stays clears the selection and leaves the current row.
#[gpui::test]
fn rows_inserted_or_removed_move_a_selected_cell(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{Cell, None as Nothing};
    let mut app = base.clone();
    let (cx, state) = cells_window(&mut app, false);
    let at = centre(bounds(cx, parted_cell(1, 1)));
    cx.simulate_click(at, Modifiers::none());
    assert_eq!(
        shown_rows(cx, &state),
        (Some((1, 1)), Cell(1, 1), false),
        "the click"
    );
    // The rows left, whether removed, and at which row.
    let changed = |cx: &mut VisualTestContext, rows, removed: bool, at: usize| {
        state.update(cx, |table, cx| {
            table.delegate_mut().source_mut().rows = Some(rows);
            if removed {
                TableMirror::rows_removed(table, at, 1, cx);
            } else {
                TableMirror::rows_inserted(table, at, 1, cx);
            }
        });
        let (at, selection, _) = shown_rows(cx, &state);
        (at, selection)
    };
    assert_eq!(
        changed(cx, 4, false, 0),
        (Some((2, 1)), Cell(2, 1)),
        "a row inserted above"
    );
    assert_eq!(
        changed(cx, 3, true, 0),
        (Some((1, 1)), Cell(1, 1)),
        "a row removed above"
    );
    assert_eq!(
        changed(cx, 2, true, 1),
        (Some((1, 1)), Cell(1, 1)),
        "the current cell's row removed"
    );

    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(6), px(300.)));
    let at = centre(bounds(cx, parted_cell(1, 1)));
    cx.simulate_click(at, Modifiers::none());
    state.update(cx, |table, cx| {
        table.set_selected_row(3, cx);
        table.delegate_mut().source_mut().rows = Some(5);
        TableMirror::rows_removed(table, 3, 1, cx);
    });
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!(
        (at, selection),
        (Some((1, 1)), Nothing),
        "a selected row removed apart from the current row"
    );
}

/// K286 (M11), K355: replaced rows leave no current cell and no selection,
/// and keep the body's scroll: 12 rows in a viewport of 5.72 rows' height,
/// Page Down to (5, 0) scrolled one row, the rows replaced: nothing
/// current or selected, the body still one row down; the focus gone and
/// back makes (0, 0) current, unselected, and scrolls nothing; Down then
/// selects row 1, which is in view, with no scroll.
#[gpui::test]
fn replaced_rows_clear_the_selection_and_keep_the_scroll(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{None as Nothing, Row};
    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), px(200.)));
    let (high, view, _) = body_of(cx, &state);
    let height = px(200.0 - view + 5.72 * high);
    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), height));
    let focus = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    };
    focus(cx);
    cx.simulate_keystrokes("pagedown");
    assert_eq!(shown_rows(cx, &state).1, Row(5), "Page Down");
    let scrolled = |cx: &mut VisualTestContext| {
        let (_, _, down) = body_of(cx, &state);
        (down / high).round()
    };
    assert_eq!(scrolled(cx), 1.0, "Page Down");
    state.update(cx, TableMirror::rows_replaced);
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!((at, selection), (None, Nothing), "replaced");
    assert_eq!(scrolled(cx), 1.0, "replaced");
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
    focus(cx);
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!((at, selection), (Some((0, 0)), Nothing), "the focus back");
    assert_eq!(scrolled(cx), 1.0, "the focus back");
    cx.simulate_keystrokes("down");
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!((at, selection), (Some((1, 0)), Row(1)), "Down");
    assert_eq!(scrolled(cx), 1.0, "Down");
}

/// K289: a sort or a move the application tells the mirror of
/// moves the current cell and its selection state with their item, and
/// scrolls nothing: 12 rows reversed with (1, 1) current and selected, the
/// current cell at (10, 1), row 10 selected, the body where it was; Control
/// and Space then unselect it, and the rows reversed back leave (1, 1)
/// current and unselected. In a table that selects cells the selected cell
/// moves with its row.
#[gpui::test]
fn a_reorder_moves_the_current_cell_and_its_selection(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::{Cell, None as Nothing, Row};
    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), px(200.)));
    let at = centre(bounds(cx, parted_cell(1, 1)));
    cx.simulate_click(at, Modifiers::none());
    let (_, _, before) = body_of(cx, &state);
    let reversed: Vec<usize> = (0..12).rev().collect();
    let reorder = |cx: &mut VisualTestContext, to: &[usize]| {
        state.update(cx, |table, cx| TableMirror::rows_reordered(table, to, cx));
        let (at, selection, _) = shown_rows(cx, &state);
        (at, selection)
    };
    assert_eq!(reorder(cx, &reversed), (Some((10, 1)), Row(10)), "reversed");
    let (_, _, after) = body_of(cx, &state);
    assert!(
        (after - before).abs() < 0.5,
        "scrolled from {before} to {after}"
    );
    cx.simulate_keystrokes("ctrl-space");
    assert_eq!(
        reorder(cx, &reversed),
        (Some((1, 1)), Nothing),
        "unselected, reversed back"
    );

    let mut app = base.clone();
    let (cx, state) = cells_window(&mut app, false);
    let at = centre(bounds(cx, parted_cell(1, 1)));
    cx.simulate_click(at, Modifiers::none());
    state.update(cx, |table, cx| {
        TableMirror::rows_reordered(table, &[2, 0, 1], cx)
    });
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!((at, selection), (Some((0, 1)), Cell(0, 1)), "a cell table");
}

/// K277 (M5), K275 (7), the ruling's E4 with its second addendum: 12 rows
/// in a viewport of 5.72 rows' height; the current row removed, the row
/// made current is shown whole at the place it held before, by the least
/// whole rows: from row 1 on top (where Page Down to row 5 scrolled, as
/// K277's press on it scrolls), the current row 5 removed, the old row
/// 6 by a scroll to 2, and past the disabled old row 6 the old row 7 by
/// one to 3; row 1 removed at the top, no scroll; the last row removed,
/// the new last row at the bottom of the view, where the old one was.
#[gpui::test]
fn a_removed_current_rows_successor_is_shown_where_it_was(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), px(200.)));
    let (high, view, _) = body_of(cx, &state);
    assert!(high > 0.0, "the rows were laid");
    let height = px(200.0 - view + 5.72 * high);
    for (disabled, (key, start), want, down) in [
        (None, ("pagedown", 5), (Some((5, 0)), Row(5)), 2.0),
        (Some(6), ("pagedown", 5), (Some((6, 0)), Row(6)), 3.0),
        (None, ("down", 1), (Some((1, 0)), Row(1)), 0.0),
    ] {
        let mut app = base.clone();
        let (cx, state) = rows_window_in(
            &mut app,
            disabled,
            ThemeContext::light(),
            (Some(12), height),
        );
        cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
        cx.simulate_keystrokes(key);
        let (at, _, _) = shown_rows(cx, &state);
        assert_eq!(at, Some((start, 0)), "{key}");
        let (_, _, before) = body_of(cx, &state);
        let was = if start == 5 { 1.0 } else { 0.0 };
        assert!(
            (before - was * high).abs() < 0.5,
            "{key}: scrolled {before}, rows {high} high"
        );
        state.update(cx, |table, cx| {
            let source = table.delegate_mut().source_mut();
            source.rows = Some(11);
            source.disabled = disabled.map(|row| row - 1);
            TableMirror::rows_removed(table, start, 1, cx);
        });
        let (at, selection, _) = shown_rows(cx, &state);
        assert_eq!((at, selection), want, "row {start} removed");
        let (_, _, after) = body_of(cx, &state);
        assert!(
            (after - down * high).abs() < 0.5,
            "row {start} removed, row {disabled:?} disabled: scrolled {after}, rows {high} high"
        );
    }
    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), height));
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    cx.simulate_keystrokes("ctrl-end");
    state.update(cx, |table, cx| {
        table.delegate_mut().source_mut().rows = Some(11);
        TableMirror::rows_removed(table, 11, 1, cx);
    });
    let (at, selection, _) = shown_rows(cx, &state);
    assert_eq!(
        (at, selection),
        (Some((10, 2)), Row(10)),
        "the last row removed"
    );
    let (_, view, after) = body_of(cx, &state);
    assert!(
        (after + view - 11.0 * high).abs() < 0.5,
        "the last row removed: scrolled {after}, the view {view}, rows {high} high"
    );
}

/// K298, K297: where the removed current row lay outside the view, the
/// scroll goes to the place its successor held before the removal, clamped
/// to the rows left: 12 rows in a viewport of 5.72 rows' height, row 2
/// current and selected with row 6 on top, row 2 removed: the old row 3 at
/// the top, a scroll to 3, the new current row 2 one row above the view;
/// row 9 current with the view at its top (scrolled to 0) and row 10
/// disabled, row 9 removed: the old row 11 shown whole at the bottom would
/// be a scroll to 7, clamped to the 11 rows left, the new current row 10 in
/// view. That clamp stands the last row at the view's bottom, 11 − 5.72
/// rows down, where KDE's view stops at 6, the rows left less the whole
/// rows it shows (K298; limits.md, gpui's tables, the end of the rows).
/// A view scrolled part of a row, 1.5 rows with row 1 current and removed:
/// its successor's old place in view whole, so no scroll, the new current
/// row 1 half above the view, as K354's per-pixel view keeps 202 with row
/// 8 cut 10 px at the top.
#[gpui::test]
fn a_removed_current_rows_successor_out_of_view_is_scrolled_to_its_old_place(
    base: &mut TestAppContext,
) {
    use gpui_component::table::TableSelection::Row;
    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), px(200.)));
    let (high, view, _) = body_of(cx, &state);
    assert!(high > 0.0, "the rows were laid");
    let height = px(200.0 - view + 5.72 * high);
    for (disabled, (downs, start), top, want, after) in [
        (None, (2, 2), 6.0, (Some((2, 0)), Row(2)), Some(3.0)),
        (Some(10), (9, 9), 0.0, (Some((10, 0)), Row(10)), None),
        (None, (1, 1), 1.5, (Some((1, 0)), Row(1)), Some(1.5)),
    ] {
        let mut app = base.clone();
        let (cx, state) = rows_window_in(
            &mut app,
            disabled,
            ThemeContext::light(),
            (Some(12), height),
        );
        cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
        for _ in 0..downs {
            cx.simulate_keystrokes("down");
        }
        cx.update(|_, cx| {
            state
                .read(cx)
                .vertical_scroll_handle
                .0
                .borrow()
                .base_handle
                .set_offset(point(px(0.), px(-top * high)))
        });
        let (at, selection, _) = shown_rows(cx, &state);
        assert_eq!((at, selection), (Some((start, 0)), Row(start)), "before");
        let (_, _, before) = body_of(cx, &state);
        assert!(
            (before - top * high).abs() < 0.5,
            "row {start}: scrolled {before}, rows {high} high"
        );
        state.update(cx, |table, cx| {
            let source = table.delegate_mut().source_mut();
            source.rows = Some(11);
            source.disabled = disabled.map(|row| row - 1);
            TableMirror::rows_removed(table, start, 1, cx);
        });
        let (at, selection, _) = shown_rows(cx, &state);
        assert_eq!((at, selection), want, "row {start} removed");
        let (_, view, scrolled) = body_of(cx, &state);
        let want = after.map_or(11.0 * high - view, |rows| rows * high);
        assert!(
            (scrolled - want).abs() < 0.5,
            "row {start} removed, row {disabled:?} disabled: scrolled {scrolled}, not {want}, rows {high} high"
        );
    }
}

/// A window under kde-breeze light drawing [`PartedThree`]'s 12 rows in a
/// [`TablePlace`] inside a [`ViewFrame`] of its table, `height` high, after
/// its first frames, its window active; the frame and the table's parts
/// disabled while the flag it gives holds.
fn framed_rows_window(
    cx: &mut TestAppContext,
    height: Pixels,
) -> (&mut VisualTestContext, PartedState, Rc<Cell<bool>>) {
    cx.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
    let held: Rc<RefCell<Option<PartedState>>> = Rc::default();
    let disabled: Rc<Cell<bool>> = Rc::default();
    let (kept, off) = (held.clone(), disabled.clone());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| framed_rows_element(off.get(), height, &kept, window, cx)),
    );
    let state = held.borrow().clone().expect("the table was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    (cx, state, disabled)
}

/// What [`framed_rows_window`] draws, disabled where `disabled`.
fn framed_rows_element(
    disabled: bool,
    height: Pixels,
    kept: &Rc<RefCell<Option<PartedState>>>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let parts = TableParts::of(cx, gpui_component::Size::default()).disabled(disabled);
    let source_parts = parts.clone();
    let state = window.use_keyed_state("rows", cx, |window, cx| {
        let source = PartedThree {
            parts: source_parts,
            sorted: false,
            selected: None,
            weights: Rc::default(),
            disabled: None,
            rows: Some(12),
        };
        TableMirror::state(source, window, cx)
    });
    *kept.borrow_mut() = Some(state.clone());
    let table = TableMirror::data_table(&state, cx);
    let view = gpui::Focusable::focus_handle(state.read(cx), cx);
    ViewFrame::new("view")
        .of_view(&view)
        .disabled(disabled)
        .w(px(400.))
        .h(height)
        .child(TablePlace::new(&state, &parts, table, cx))
        .into_any_element()
}

/// K288 (M13): in a disabled view the current row removed passes on as in
/// an enabled one (K275 (7), K277 (M5)): 12 rows in a [`ViewFrame`], row 5
/// current, selected, or unselected by Control and Space, the frame and
/// the table's parts then disabled; row 5 removed: the old row 6 current
/// and selected, from either start. In a viewport of 5.72 rows' height with
/// row 1 on top (Page Down to row 5 scrolled one row) the body scrolls to
/// two, the old row 6 having lain below the view, as K288's table scrolls
/// from 1 to 2; in one of 8.5 rows' height with row 0 on top, the old row 6
/// in view, nothing scrolls.
#[gpui::test]
fn a_removed_current_row_in_a_disabled_view_passes_on_as_in_an_enabled_one(
    base: &mut TestAppContext,
) {
    use gpui_component::table::TableSelection::{None as Nothing, Row};
    let mut first = base.clone();
    let (cx, state, _) = framed_rows_window(&mut first, px(200.));
    let (high, view, _) = body_of(cx, &state);
    assert!(high > 0.0, "the rows were laid");
    // (the rows in view, the keys that reach row 5, the rows scrolled
    // before and after the removal).
    let downs = ["down"; 5];
    for (rows_in_view, keys, (before, after)) in [
        (5.72, &["pagedown"][..], (1.0, 2.0)),
        (8.5, &downs[..], (0.0, 0.0)),
    ] {
        for unselected in [false, true] {
            let mut app = base.clone();
            let height = px(200.0 - view + rows_in_view * high);
            let (cx, state, disabled) = framed_rows_window(&mut app, height);
            cx.update(|window, cx| {
                gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx)
            });
            for key in keys {
                cx.simulate_keystrokes(key);
            }
            if unselected {
                cx.simulate_keystrokes("ctrl-space");
            }
            let selection = if unselected { Nothing } else { Row(5) };
            let (at, chosen, _) = shown_rows(cx, &state);
            assert_eq!(
                (at, chosen),
                (Some((5, 0)), selection),
                "{rows_in_view} rows in view, unselected {unselected}: before"
            );
            let (_, _, down) = body_of(cx, &state);
            assert!(
                (down - before * high).abs() < 0.5,
                "{rows_in_view} rows in view: scrolled {down} before, rows {high} high"
            );
            disabled.set(true);
            repaint(cx);
            state.update(cx, |table, cx| {
                table.delegate_mut().source_mut().rows = Some(11);
                TableMirror::rows_removed(table, 5, 1, cx);
            });
            let (at, chosen, _) = shown_rows(cx, &state);
            assert_eq!(
                (at, chosen),
                (Some((5, 0)), Row(5)),
                "{rows_in_view} rows in view, unselected {unselected}: row 5 removed"
            );
            let (_, _, down) = body_of(cx, &state);
            assert!(
                (down - after * high).abs() < 0.5,
                "{rows_in_view} rows in view, unselected {unselected}: scrolled {down} after, rows {high} high"
            );
        }
    }
}

/// Probe Q10 (K540): rows taller than the view, 0.6 of a row in view: a
/// key that reaches a row below shows it with its top at the view's top,
/// its bottom cut; so does one that reaches a row whose top lies above the
/// view and whose bottom is in it, and one whose row covers the view with
/// both edges cut, as Qt reveals a row taller than its view.
#[gpui::test]
fn a_row_taller_than_the_view_is_shown_from_its_top(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let mut first = base.clone();
    let (cx, state) = rows_window_under(&mut first, &r, (Some(12), px(200.)));
    let (high, view, _) = body_of(cx, &state);
    assert!(high > 0.0, "the rows were laid");
    let height = px(200.0 - view + 0.6 * high);
    let mut app = base.clone();
    let (cx, state) = rows_window_under(&mut app, &r, (Some(12), height));
    let (_, view, _) = body_of(cx, &state);
    assert!(
        view < high,
        "precondition: {view} in view, rows {high} high"
    );
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    let scroll_to = |cx: &mut VisualTestContext, rows: f32| {
        cx.update(|_, cx| {
            state
                .read(cx)
                .vertical_scroll_handle
                .0
                .borrow()
                .base_handle
                .set_offset(point(px(0.), px(-rows * high)))
        });
        redraw(cx);
    };
    // (where the view stands, in rows, the key, the row it reaches).
    for (at, key, row) in [
        (0.0, "down", 1),
        (1.0, "down", 2),
        (3.5, "down", 3),
        (2.2, "up", 2),
    ] {
        scroll_to(cx, at);
        cx.simulate_keystrokes(key);
        let (current, selection, _) = shown_rows(cx, &state);
        assert_eq!(
            (current, selection),
            (Some((row, 0)), Row(row)),
            "{key} from {at}"
        );
        let (_, _, scrolled) = body_of(cx, &state);
        assert!(
            (scrolled - row as f32 * high).abs() < 0.5,
            "{key} from {at}: scrolled {scrolled}, row {row}'s top {}",
            row as f32 * high
        );
    }
}

/// K354's blocks: 40 rows in a viewport of 5.53 rows' height (K354's table),
/// a block of rows removed with the current row in it: the body scrolls the
/// least whole rows that show the new current row's own old row (the first
/// after the block) whole, kept where it is, then as far as the rows left
/// allow. Row 5 current with row 20 on top: rows 5 to 14 removed, a scroll
/// to 15, the new current row 5 ten rows above the view; rows 3 to 12, 13;
/// rows 5 to 22, the old row 23 in view, kept, then the end of the 22 rows
/// left. Row 5 current with row 34 on top, rows 5 to 14: 15. Row 25 current
/// with row 0 on top: rows 25 to 34, a scroll to 31, then the end of the
/// 30 rows left, the new current row 25 in view; rows 20 to 29, a scroll to
/// 26, then the end, the new current row 20 above the view. At the end
/// gpui's list stands the last row at the view's bottom, 16.47 and 24.47
/// rows down, where KDE's view stops at the rows left less the whole rows
/// it shows, 17 and 25 (K354; limits.md, gpui's tables, the end of the
/// rows).
#[gpui::test]
fn a_removed_block_scrolls_to_the_new_current_rows_old_place(base: &mut TestAppContext) {
    use gpui_component::table::TableSelection::Row;
    let mut app = base.clone();
    let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(12), px(200.)));
    let (high, view, _) = body_of(cx, &state);
    assert!(high > 0.0, "the rows were laid");
    let height = px(200.0 - view + 5.53 * high);
    // The rows left; at the end gpui's list stands the last row at the
    // view's bottom.
    let end = |rows: f32| rows - 5.53;
    for (current, top, (start, count), now, scrolled) in [
        (5, 20.0, (5, 10), 5, 15.0),
        (5, 20.0, (3, 10), 3, 13.0),
        (5, 20.0, (5, 18), 5, end(22.0)),
        (5, 34.0, (5, 10), 5, 15.0),
        (25, 0.0, (25, 10), 25, end(30.0)),
        (25, 0.0, (20, 10), 20, end(30.0)),
    ] {
        let mut app = base.clone();
        let (cx, state) = rows_window_in(&mut app, None, ThemeContext::light(), (Some(40), height));
        cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
        state.update(cx, |table, cx| table.set_selected_row(current, cx));
        redraw(cx);
        cx.update(|_, cx| {
            state
                .read(cx)
                .vertical_scroll_handle
                .0
                .borrow()
                .base_handle
                .set_offset(point(px(0.), px(-top * high)))
        });
        let (at, _, _) = shown_rows(cx, &state);
        assert_eq!(at, Some((current, 0)), "row {current} current");
        state.update(cx, |table, cx| {
            table.delegate_mut().source_mut().rows = Some(40 - count);
            TableMirror::rows_removed(table, start, count, cx);
        });
        let what = format!(
            "rows {start} to {} removed, row {current} current",
            start + count - 1
        );
        let (at, selection, _) = shown_rows(cx, &state);
        assert_eq!((at, selection), (Some((now, 0)), Row(now)), "{what}");
        redraw(cx);
        let down = cx.update(|_, cx| {
            -f32::from(
                state
                    .read(cx)
                    .vertical_scroll_handle
                    .0
                    .borrow()
                    .base_handle
                    .offset()
                    .y,
            )
        });
        assert!(
            (down - scrolled * high).abs() < 0.5,
            "{what}: scrolled {down}, not {}, rows {high} high",
            scrolled * high
        );
    }
}

/// The whole box of the cell whose content is tagged `cell`, component's
/// padding round it.
fn whole_cell(cx: &mut VisualTestContext, cell: &'static str) -> Bounds<Pixels> {
    let pad = gpui_component::Size::default().table_cell_padding();
    let content = bounds(cx, cell);
    Bounds::from_corners(
        gpui::point(content.left() - pad.left, content.top() - pad.top),
        gpui::point(content.right() + pad.right, content.bottom() + pad.bottom),
    )
}

/// Probe Q2 (K478): in a table that selects rows, focused, the pointer on
/// a cell of the selected row lights that cell alone, opaque #44bfff in
/// light and dark, the row's other cells keeping its fill, where the mirror,
/// which draws the row selected itself, drew no hover there.
#[gpui::test]
fn the_hovered_cell_of_a_selected_row_is_lit_alone(cx: &mut TestAppContext) {
    let lit = crate::hsla(native_theme::Color::from_srgb8(0x44, 0xbf, 0xff, 0xff));
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let mut app = cx.clone();
        let (cx, state) = rows_window_under(&mut app, &r, (None, px(200.)));
        let at = centre(bounds(cx, parted_cell(1, 1)));
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(at, None, Modifiers::none());
        redraw(cx);
        let selection = cx.update(|_, cx| state.read(cx).selection());
        assert_eq!(
            selection,
            gpui_component::table::TableSelection::Row(1),
            "{context:?}: the row selected"
        );
        let fills = |cx: &mut VisualTestContext, cell| {
            let whole = whole_cell(cx, cell);
            super::button::quads_within(cx, whole).iter().any(|q| {
                q.background
                    .as_solid()
                    .is_some_and(|c| super::button::same(c, lit))
            })
        };
        assert!(
            fills(cx, parted_cell(1, 1)),
            "{context:?}: the hovered cell"
        );
        for beside in [parted_cell(1, 0), parted_cell(1, 2)] {
            assert!(!fills(cx, beside), "{context:?}: {beside}");
        }
    }
}

/// A press of any button in the room beside a table's columns, level with
/// its header and its rows, gives the table the focus and keeps it there,
/// as one below its rows, in every preset where the table's box ends at
/// its last column: kde-breeze's left to right, all right to left.
#[gpui::test]
fn a_press_beside_the_columns_gives_the_table_the_focus(base: &mut TestAppContext) {
    let mut beside = 0;
    for &preset in Preset::ALL {
        for rtl in [false, true] {
            let r = preset_resolved(preset, &ThemeContext::light());
            let mut app = TestAppContext::build(base.dispatcher.clone(), None);
            app.update(|cx| {
                if rtl {
                    gpui_base::LayoutDirection::Rtl.set_global(cx);
                }
            });
            let held: Rc<RefCell<Option<PartedState>>> = Rc::default();
            let build = rows_build(None, (None, px(200.)), px(400.), held.clone());
            let cx = window_with_preset_resolved(&mut app, &r, build);
            let state = held.borrow().clone().expect("the table was drawn");
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
            redraw(cx);
            let (room, table) = (
                bounds(cx, "native-table-place"),
                bounds(cx, "native-table-place-box"),
            );
            if room.size.width - table.size.width < px(10.) {
                continue;
            }
            beside += 1;
            let x = if rtl {
                room.left() + px(5.)
            } else {
                room.right() - px(5.)
            };
            let row = whole_cell(cx, parted_cell(1, 1)).center().y;
            let header = room.top() + px(5.);
            for (y, button) in [
                (row, gpui::MouseButton::Left),
                (header, gpui::MouseButton::Left),
                (row, gpui::MouseButton::Middle),
                (row, gpui::MouseButton::Right),
            ] {
                let what = format!("{preset:?}, right to left {rtl}, {button:?} at {y}");
                cx.update(|window, cx| window.blur(cx));
                for time in ["taken", "kept"] {
                    cx.simulate_mouse_down(point(x, y), button, Modifiers::none());
                    cx.simulate_mouse_up(point(x, y), button, Modifiers::none());
                    redraw(cx);
                    let focused = cx.update(|window, cx| {
                        gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window)
                    });
                    assert!(focused, "{what}: not {time}");
                }
            }
        }
    }
    assert!(beside > Preset::ALL.len(), "precondition: rooms beside");
}

/// Where the theme states no Qt item view the pointer lights what a click
/// selects: over a cell and past the last column the whole row, to the
/// table's end, or the last column's where the theme ends the rows there
/// (adwaita), at rest and selected, in both directions, and in a table
/// that selects cells the cell; a disabled row never. Under Qt's item view
/// (`list.interaction`, kde-more.md K217) the cell in either table, and
/// nothing past the last.
#[gpui::test]
fn the_pointer_lights_what_a_click_selects_or_the_qt_views_cell(cx: &mut TestAppContext) {
    use native_theme::{ListKind, ListQuery, ListVariant, WidgetState};
    const WIDTH: f32 = 400.;
    let mut lit_rows = 0;
    for &preset in Preset::ALL {
        for (context, rtl) in [
            (ThemeContext::light(), false),
            (ThemeContext::light(), true),
            (ThemeContext::dark(), false),
        ] {
            let r = preset_resolved(preset, &context);
            let what = format!("{preset:?} {:?}, right to left {rtl}", context.scheme);
            let qt = r.list.interaction == Some(native_theme::ListInteraction::QtItemView);
            let fill = |state| {
                let query = ListQuery::new(state).variant(ListKind {
                    variant: ListVariant::Table,
                    alternate: false,
                });
                crate::fill_of(&r.list.highlight(query), "list.highlight")
                    .ok()
                    .flatten()
            };
            let mut app = cx.clone();
            app.update(|cx| {
                if rtl {
                    gpui_base::LayoutDirection::Rtl.set_global(cx);
                } else {
                    gpui_base::LayoutDirection::Ltr.set_global(cx);
                }
            });
            let held: Rc<RefCell<Option<PartedState>>> = Rc::default();
            let build = rows_build(Some(2), (None, px(200.)), px(WIDTH), held.clone());
            let cx = window_with_preset_resolved(&mut app, &r, build);
            let state = held.borrow().clone().expect("the table was drawn");
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
            let columns: f32 = WIDTHS.iter().sum();
            // Right to left, and where the theme has the rows end there, the
            // table's own box ends with its columns, the room past them no
            // part of its rows.
            let ended = rtl || r.list.rows_end_at_last_column == Some(true);
            let whole = if ended { columns } else { WIDTH };
            // The widest box of `colour` over the row of `cell`, the pointer
            // at `x` in it, but for what an opaque ground over the whole row
            // covers, component's own hover under a disabled one.
            let widest = |cx: &mut VisualTestContext, cell, x: Pixels, colour: Hsla| {
                redraw(cx);
                // With the strip of row headers in a table that selects
                // cells.
                let whole = f32::from(bounds(cx, "native-table-place-box").size.width);
                let row = whole_cell(cx, cell);
                cx.simulate_mouse_move(point(x, row.center().y), None, Modifiers::none());
                redraw(cx);
                let scale = cx.update(|window, _| window.scale_factor());
                let row = Bounds::new(
                    point(px(0.), row.top()),
                    gpui::size(px(2. * WIDTH), row.size.height),
                );
                let mut widest = 0_f32;
                for q in super::button::quads_within(cx, row) {
                    let wide = q.bounds.size.width.0 / scale;
                    match q.background.as_solid() {
                        Some(c) if super::button::same(c, colour) => widest = widest.max(wide),
                        Some(c) if c.a >= 1. && (wide - whole).abs() <= 1.5 => {
                            let high = q.bounds.size.height.0 / scale;
                            if (high - f32::from(row.size.height)).abs() <= 1.5 {
                                widest = 0.;
                            }
                        }
                        _ => {}
                    }
                }
                widest
            };
            let place = bounds(cx, "native-table-place-box");
            let past = if rtl {
                place.left() - px((WIDTH - columns) / 2.)
            } else if ended {
                place.right() + px((WIDTH - columns) / 2.)
            } else {
                place.right() - px((WIDTH - columns) / 2.)
            };
            for cells in [false, true] {
                state.update(cx, |table, cx| {
                    table.cell_selectable = cells;
                    cx.notify();
                });
                redraw(cx);
                // macOS lights nothing under the pointer.
                let Some(lit) = fill(WidgetState::HOVER).filter(|fill| fill.a > 0.) else {
                    continue;
                };
                let over = centre(bounds(cx, parted_cell(1, 1))).x;
                let row = !(qt || cells);
                lit_rows += usize::from(row);
                let cell = WIDTHS[1];
                let near = |got: f32, want: f32| (got - want).abs() <= 1.5;
                let got = widest(cx, parted_cell(1, 1), over, lit);
                let want = if row { whole } else { cell };
                assert!(near(got, want), "{what}, cells {cells}: {got} for {want}");
                if !qt {
                    let got = widest(cx, parted_cell(1, 1), past, lit);
                    let want = if row && !ended { whole } else { 0. };
                    assert!(near(got, want), "{what}, cells {cells}, past: {got}");
                    let off = fill(WidgetState::DISABLED | WidgetState::HOVER);
                    for colour in [Some(lit), off].into_iter().flatten() {
                        let got = widest(cx, parted_cell(2, 1), over, colour);
                        assert!(near(got, 0.), "{what}, cells {cells}, disabled: {got}");
                    }
                }
            }
            // A click past the last column selects the row it lit.
            state.update(cx, |table, cx| {
                table.cell_selectable = false;
                cx.notify();
            });
            redraw(cx);
            if qt {
                continue;
            }
            let row = whole_cell(cx, parted_cell(1, 1));
            let at = if ended { row.center().x } else { past };
            cx.simulate_click(point(at, row.center().y), Modifiers::none());
            redraw(cx);
            let selection = cx.update(|_, cx| state.read(cx).selection());
            assert_eq!(
                selection,
                gpui_component::table::TableSelection::Row(1),
                "{what}"
            );
            if let Some(lit) = fill(WidgetState::SELECTED | WidgetState::HOVER) {
                let over = row.center().x;
                let got = widest(cx, parted_cell(1, 1), over, lit);
                assert!((got - whole).abs() <= 1.5, "{what}, selected: {got}");
            }
        }
    }
    assert!(lit_rows > 0, "precondition: a theme lights its rows");
}

/// K275 (1), the ruling's F1 and F2: a disabled row of an enabled view
/// draws `list.row(DISABLED)`'s ground, else the view's, over its whole
/// width, where component selects it too, and under the pointer the
/// hovered cell alone takes the grey hover box, `list.highlight` with
/// `DISABLED` and `HOVER`, which over the white ground is K275's #f6f7f7
/// in light.
#[gpui::test]
fn a_disabled_rows_ground_and_cell_hover(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let table = |state| {
        native_theme::ListQuery::new(state).variant(native_theme::ListKind {
            variant: native_theme::ListVariant::Table,
            alternate: false,
        })
    };
    let ground = crate::fill_of(&r.list.row(table(WidgetState::DISABLED)), "list.row")
        .ok()
        .flatten()
        .or(
            crate::fill_of(&r.list.container(WidgetState::NONE), "list.container")
                .ok()
                .flatten(),
        )
        .expect("kde-breeze states the view's ground");
    let (cx, state) = rows_window(cx, Some(1));
    state.update(cx, |table, cx| table.set_selected_row(1, cx));
    let row = Bounds::from_corners(
        whole_cell(cx, parted_cell(1, 0)).origin,
        whole_cell(cx, parted_cell(1, 2)).bottom_right(),
    );
    redraw(cx);
    let quads = super::button::quads_within(cx, row);
    assert!(
        quads.iter().any(|q| {
            q.background
                .as_solid()
                .is_some_and(|c| super::button::same(c, ground))
                && q.bounds.size.width.0 >= f32::from(row.size.width) - 1.0
        }),
        "the ground over the row: {quads:?}"
    );
    let stated = r
        .list
        .highlight(table(WidgetState::DISABLED | WidgetState::HOVER));
    let hover = crate::fill_of(&stated, "list.highlight")
        .ok()
        .flatten()
        .expect("kde-breeze states the hover box");
    // Over the row's white ground, the composite K275 measured.
    let white = gpui::rgb(0x00ff_ffff);
    let over = |base: f32, top: f32| (top * hover.a + base * (1.0 - hover.a)) * 255.0;
    let top = hover.to_rgb();
    let shown = [(white.r, top.r), (white.g, top.g), (white.b, top.b)].map(|(b, t)| over(b, t));
    let measured = [0xf6_u8, 0xf7, 0xf7].map(f32::from);
    assert!(
        shown
            .iter()
            .zip(measured)
            .all(|(s, m)| (s - m).abs() <= 1.0),
        "{shown:?} over white"
    );
    let hovered = whole_cell(cx, parted_cell(1, 1));
    cx.simulate_mouse_move(hovered.center(), None, Modifiers::default());
    redraw(cx);
    let fills = |cx: &mut VisualTestContext, cell| {
        let whole = whole_cell(cx, cell);
        super::button::quads_within(cx, whole).iter().any(|q| {
            q.background
                .as_solid()
                .is_some_and(|c| super::button::same(c, hover))
        })
    };
    assert!(fills(cx, parted_cell(1, 1)), "the hovered cell");
    assert!(!fills(cx, parted_cell(1, 0)), "the cell beside it");
}

/// The ruling on the strip of row headers (design D, Question 2; K246): a
/// [`TablePlace`]'s table that selects cells has the strip at the side its
/// first column stands, right to left at the box's inner right edge, its
/// first frame too, the application's first column against it and its last
/// at the box's left edge; the header's corner as high as the header; the
/// box as wide in both directions, the columns and the strip.
#[gpui::test]
fn the_strip_of_row_headers_stands_beside_the_first_column(base: &mut TestAppContext) {
    let mut widths = Vec::new();
    for rtl in [true, false] {
        let mut app = base.clone();
        let room = Room {
            rtl,
            cells: true,
            ..Room::placed(400.)
        };
        let cx = mirror_window(&mut app, room, Held::default());
        // The first frame, the window's own.
        let what = if rtl {
            "right to left"
        } else {
            "left to right"
        };
        let place = bounds(cx, "native-table-place-box");
        let strip = bounds(cx, "native-row-header-0");
        let corner = bounds(cx, "native-row-header-corner");
        let heads = [head(cx, 0), head(cx, 1), head(cx, 2)];
        if rtl {
            assert_eq!(strip.right(), place.right(), "{what}: the strip");
            assert_eq!(heads[0].right(), strip.left(), "{what}: column 0");
            assert_eq!(heads[2].left(), place.left(), "{what}: column 2");
        } else {
            assert_eq!(strip.left(), place.left(), "{what}: the strip");
            assert_eq!(heads[0].left(), strip.right(), "{what}: column 0");
            assert_eq!(heads[2].right(), place.right(), "{what}: column 2");
        }
        assert_eq!(
            (corner.left(), corner.right()),
            (strip.left(), strip.right()),
            "{what}: the corner over the strip"
        );
        assert_eq!(corner.top(), place.top(), "{what}: the corner's top");
        assert_eq!(
            corner.bottom(),
            bounds(cx, ROW).top(),
            "{what}: the corner as high as the header"
        );
        assert_eq!(
            place.size.width,
            px(WIDTHS.iter().sum::<f32>()) + strip.size.width,
            "{what}: the box"
        );
        widths.push(place.size.width);
    }
    assert_eq!(widths[0], widths[1], "the box in both directions");
}

/// The ruling's test with a column pinned at the start, right to left: the
/// strip stands right of the pinned column, Left from it reaches the
/// application's next column, and a scroll sideways leaves the strip where
/// it is.
#[gpui::test]
fn right_to_left_the_strip_stands_beside_a_pinned_column_and_does_not_scroll(
    cx: &mut TestAppContext,
) {
    let held = Held::default();
    let room = Room {
        cells: true,
        fixed: true,
        ..Room::placed(250.)
    };
    let cx = mirror_window(cx, room, held.clone());
    redraw(cx);
    let place = bounds(cx, "native-table-place-box");
    let strip = bounds(cx, "native-row-header-0");
    assert_eq!(strip.right(), place.right(), "the strip");
    assert_eq!(head(cx, 0).right(), strip.left(), "the pinned column");
    let state = state_of(&held);
    focus_table(cx, &held);
    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            let laid = table.delegate().column_at(0, cx);
            table.set_selected_cell(0, laid, cx);
        });
    });
    redraw(cx);
    assert_eq!(current_cell(cx, &held), Some((0, 0)), "precondition");
    cx.simulate_keystrokes("left");
    redraw(cx);
    assert_eq!(current_cell(cx, &held), Some((0, 1)), "Left");
    let opened = cx.update(|_, cx| state.read(cx).horizontal_scroll_handle.offset().x);
    assert!(opened < px(0.), "the table opened unscrolled");
    cx.update(|_, cx| {
        state
            .read(cx)
            .horizontal_scroll_handle
            .set_offset(point(px(0.), px(0.)))
    });
    redraw(cx);
    redraw(cx);
    assert_eq!(head(cx, 2).left(), place.left(), "scrolled to column 2");
    assert_eq!(
        bounds(cx, "native-row-header-0"),
        strip,
        "the strip after the scroll"
    );
}

/// The strip's fill and its line at its inner edge and on each section's
/// last row, over the row's lower line, each section as high as its row:
/// under kde-breeze `list.header`'s fill and `list.header_separator`'s
/// colour (K152), not the grid's; without a 0.8.0 theme component's
/// `table_row_border`.
#[gpui::test]
fn the_strip_is_filled_and_lined_as_the_header(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let fill = fill_stated(
        &r.list.header(table_at(native_theme::WidgetState::NONE)),
        "list.header",
    );
    let line = fill_stated(
        &r.list
            .header_separator(table_at(native_theme::WidgetState::NONE)),
        "list.header_separator",
    );
    // The clones share one app, whose theme stays installed: the window
    // with none first.
    for unthemed in [true, false] {
        let mut app = base.clone();
        let room = Room {
            rtl: false,
            cells: true,
            unthemed,
            ..Room::placed(400.)
        };
        let cx = mirror_window(&mut app, room, Held::default());
        redraw(cx);
        let strip = bounds(cx, "native-row-header-0");
        let (quad, border) = cx.update(|window, cx| {
            let strip = strip.scale(window.scale_factor());
            // gpui paints a box's fill and its border as two quads.
            let quads: Vec<_> = scene_quads(window)
                .into_iter()
                .filter(|q| q.bounds == strip)
                .collect();
            (
                quads,
                gpui_component::ActiveTheme::theme(cx).table_row_border,
            )
        });
        let Some(edged) = quad.iter().find(|q| q.border_widths.right.0 > 0.0) else {
            panic!("unthemed {unthemed}: the strip's line was not painted");
        };
        assert!(
            edged.border_widths.bottom.0 > 0.0,
            "unthemed {unthemed}: the line on the section's last row"
        );
        assert_eq!(
            strip.bottom(),
            bounds(cx, "native-row-header-1").top(),
            "unthemed {unthemed}: the section over its row's lower line"
        );
        if unthemed {
            assert_eq!(edged.border_color, border, "without a theme: the line");
        } else {
            assert_eq!(edged.border_color, line, "kde-breeze: the line");
            assert!(
                quad.iter().any(|q| q.background.as_solid() == Some(fill)),
                "kde-breeze: the fill"
            );
        }
    }
}

/// A press on an enabled row's strip gives the table the focus and selects
/// the row, as a press on component's strip; on a disabled row's, the
/// focus alone; a second press on the selected cell, the double-click
/// interval later, keeps the cell selected while the strip is shown.
#[gpui::test]
fn a_press_on_the_strip_selects_its_row(cx: &mut TestAppContext) {
    use gpui_component::table::TableSelection;
    let (cx, state) = cells_window(cx, false);
    redraw(cx);
    let focused = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window))
    };
    assert!(!focused(cx), "precondition: the table has no focus");
    let strip = bounds(cx, "native-row-header-0");
    cx.simulate_click(strip.center(), Modifiers::none());
    redraw(cx);
    assert!(focused(cx), "the focus");
    let selection = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).selection());
    assert_eq!(selection(cx), TableSelection::Row(0), "row 0's strip");
    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            table.delegate_mut().source_mut().disabled = Some(1);
            cx.notify();
        });
    });
    wait_ms(cx, 1000);
    let strip = bounds(cx, "native-row-header-1");
    cx.simulate_click(strip.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(
        selection(cx),
        TableSelection::Row(0),
        "a disabled row's strip"
    );
    wait_ms(cx, 1000);
    let cell = bounds(cx, CELLS[0]).center();
    cx.simulate_click(cell, Modifiers::none());
    redraw(cx);
    let chosen = selection(cx);
    assert!(
        matches!(chosen, TableSelection::Cell(0, _)),
        "the cell: {chosen:?}"
    );
    wait_ms(cx, 1000);
    cx.simulate_click(cell, Modifiers::none());
    redraw(cx);
    assert_eq!(selection(cx), chosen, "the cell pressed again");
}

/// Under kde-breeze a section of the strip whose row holds a selected cell
/// is filled at `list.header(SELECTED)`, the others at rest, as KDE's
/// vertical header (K152): a selected cell's row, a selected row, every
/// row where a column is selected. A press on row 1's section makes its
/// first cell current, the row selected, and Down then the cell below
/// current and selected alone (K273 (1)).
#[gpui::test]
fn a_selected_rows_section_and_a_press_then_down(cx: &mut TestAppContext) {
    use gpui_component::table::TableSelection;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    let rest = fill_stated(
        &r.list.header(table_at(native_theme::WidgetState::NONE)),
        "list.header",
    );
    let chosen = fill_stated(
        &r.list.header(table_at(native_theme::WidgetState::SELECTED)),
        "list.header",
    );
    assert_ne!(rest, chosen, "precondition: two fills");
    let (cx, state) = cells_window(cx, false);
    let fill_of = |cx: &mut VisualTestContext, row: usize| {
        let section = bounds(
            cx,
            [
                "native-row-header-0",
                "native-row-header-1",
                "native-row-header-2",
            ][row],
        );
        cx.update(|window, _| {
            let section = section.scale(window.scale_factor());
            scene_quads(window)
                .into_iter()
                .filter(|q| q.bounds == section)
                .find_map(|q| q.background.as_solid())
        })
    };
    let select = |cx: &mut VisualTestContext, selection: TableSelection| {
        cx.update(|_, cx| {
            state.update(cx, |table, cx| match selection {
                TableSelection::Cell(r, c) => table.set_selected_cell(r, c, cx),
                TableSelection::Row(r) => table.set_selected_row(r, cx),
                TableSelection::Column(c) => table.set_selected_col(c, cx),
                TableSelection::None => table.clear_selection(cx),
            });
        });
        redraw(cx);
    };
    for (selection, selected) in [
        (TableSelection::None, [false, false, false]),
        (TableSelection::Cell(1, 2), [false, true, false]),
        (TableSelection::Row(2), [false, false, true]),
        (TableSelection::Column(0), [true, true, true]),
    ] {
        select(cx, selection);
        for (row, selected) in selected.into_iter().enumerate() {
            assert_eq!(
                fill_of(cx, row),
                Some(if selected { chosen } else { rest }),
                "{selection:?}: row {row}'s section"
            );
        }
    }
    select(cx, TableSelection::None);
    wait_ms(cx, 1000);
    let section = bounds(cx, "native-row-header-1");
    cx.simulate_click(section.center(), Modifiers::none());
    redraw(cx);
    let selection = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).selection());
    assert_eq!(selection(cx), TableSelection::Row(1), "the press");
    assert_eq!(fill_of(cx, 1), Some(chosen), "the pressed row's section");
    cx.simulate_keystrokes("down");
    redraw(cx);
    let first = cx.update(|_, cx| {
        let table = state.read(cx);
        (0..3).find(|&laid| table.delegate().column_at(laid, cx) == 0)
    });
    assert_eq!(
        Some(selection(cx)),
        first.map(|laid| TableSelection::Cell(2, laid)),
        "Down after the press: row 2's first cell"
    );
    assert_eq!(fill_of(cx, 1), Some(rest), "row 1's section after Down");
    assert_eq!(fill_of(cx, 2), Some(chosen), "row 2's section after Down");
}

/// Right to left a press on row 1's section selects the row as left to
/// right: KDE's table there leaves nothing current and nothing selected
/// (kde-more.md K1272), a Qt defect the connector does not copy (the
/// README's Limits).
#[gpui::test]
fn right_to_left_a_press_on_a_rows_section_selects_the_row(cx: &mut TestAppContext) {
    use gpui_component::table::TableSelection;
    let (cx, state) = cells_window(cx, true);
    wait_ms(cx, 1000);
    let section = bounds(cx, "native-row-header-1");
    cx.simulate_click(section.center(), Modifiers::none());
    redraw(cx);
    assert_eq!(
        cx.update(|_, cx| state.read(cx).selection()),
        TableSelection::Row(1),
        "the press"
    );
    assert_eq!(
        cx.update(|_, cx| state.read(cx).delegate().current().get()),
        Some((1, 0)),
        "the press: the row's first cell current"
    );
}

/// Review 20 of the gpui lane, M3: under kde-breeze dark with row 1
/// selected, its section of the strip shows its lines over the section's
/// own selected fill as KDE's #566a76 (kde-more.md K152). A pin of K152's
/// composite: kde-breeze's `list.header_separator` is one see-through
/// colour at every state but DISABLED, which the strip already laid over
/// its own fill before the section took its line by its state; that it
/// takes it so is `a_selected_rows_section_takes_its_states_separator`'s.
/// The column headers' line over a selected section is
/// `tables::a_sections_line_lies_over_its_own_fill`'s.
#[gpui::test]
fn a_selected_rows_section_lays_its_line_over_its_own_fill(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    let chosen = fill_stated(
        &r.list.header(table_at(native_theme::WidgetState::SELECTED)),
        "list.header",
    );
    let (cx, state) = cells_window(cx, false);
    cx.update(|_, cx| state.update(cx, |table, cx| table.set_selected_row(1, cx)));
    redraw(cx);
    let section = bounds(cx, "native-row-header-1");
    let drawn = cx.update(|window, _| {
        let section = section.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| q.bounds == section)
            .map(|q| (q.border_color, q.background.as_solid(), q.order))
            .collect::<Vec<_>>()
    });
    // gpui draws the cell's fill, then its border as a quad of its own.
    let lined = drawn.iter().position(|(line, ..)| line.a > 0.0);
    let filled = lined.and_then(|at| {
        drawn[..at]
            .iter()
            .rev()
            .find_map(|(_, fill, _)| fill.filter(|fill| fill.a > 0.0))
    });
    let (Some(at), Some(under)) = (lined, filled) else {
        panic!("row 1's section: no line over a fill: {drawn:?}");
    };
    let line = drawn[at].0;
    assert_eq!(under, chosen, "the section's fill");
    assert_eq!(
        format!("#{:06x}", super::laid_over(line, under)),
        "#566a76",
        "the line over the fill"
    );
}

/// The colour and the widths of the line row `row`'s section of the strip
/// draws, the quad laid at the section's bounds with a border seen, in the
/// window's device pixels; `None` where none is laid.
fn strip_line(
    cx: &mut VisualTestContext,
    row: usize,
) -> Option<(gpui::Hsla, gpui::Edges<gpui::ScaledPixels>)> {
    let selector = match row {
        0 => "native-row-header-0",
        1 => "native-row-header-1",
        _ => "native-row-header-2",
    };
    let section = bounds(cx, selector);
    cx.update(|window, _| {
        let section = section.scale(window.scale_factor());
        let near = |a: gpui::ScaledPixels, b: gpui::ScaledPixels| (a.0 - b.0).abs() < 0.01;
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                q.border_color.a > 0.0
                    && near(q.bounds.left(), section.left())
                    && near(q.bounds.top(), section.top())
                    && near(q.bounds.right(), section.right())
                    && near(q.bounds.bottom(), section.bottom())
            })
            .map(|q| (q.border_color, q.border_widths))
            .next_back()
    })
}

/// Review 21 of the gpui lane, M1 (review 20's S3): below scale 1 a
/// section of the strip draws its inner and its bottom line one device
/// pixel wide in `list.header_separator`'s colour at `separator.thickness` ×
/// s of its alpha, as KDE's header draws its lines there (kde-more.md K152,
/// one device pixel at about alpha s; the ruling on scales below 1, rule A),
/// at 0.5 and 0.3 under kde-breeze dark, not at the colour's whole alpha.
#[gpui::test]
fn below_scale_one_the_strips_lines_are_one_device_pixel_at_the_scales_share(
    cx: &mut TestAppContext,
) {
    use native_theme::WidgetState;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    let line = fill_stated(
        &r.list.header_separator(table_at(WidgetState::NONE)),
        "list.header_separator",
    );
    let thickness = r.separator.thickness;
    let (cx, _) = cells_window(cx, false);
    for scale in [0.5_f32, 0.3] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        redraw(cx);
        let drawn = strip_line(cx, 1);
        let Some((colour, widths)) = drawn else {
            panic!("{scale}: row 1's section lays no line");
        };
        assert_eq!(
            colour,
            gpui::Hsla {
                a: line.a * (thickness * scale),
                ..line
            },
            "{scale}: the line's colour at the scale's share"
        );
        assert_eq!(
            [widths.right, widths.bottom],
            [gpui::ScaledPixels(1.0); 2],
            "{scale}: the inner and the bottom line one device pixel"
        );
        assert_eq!(
            [widths.left, widths.top],
            [gpui::ScaledPixels(0.0); 2],
            "{scale}: no line at the outer side or the top"
        );
    }
}

/// Review 21 of the gpui lane, M1: a section of the strip takes
/// `list.header_separator` at its own state, `SELECTED` in a selected row's
/// section, at rest elsewhere. kde-breeze states one colour at both, so the
/// theme is patched to state an opaque blue at `SELECTED`.
#[gpui::test]
fn a_selected_rows_section_takes_its_states_separator(cx: &mut TestAppContext) {
    use native_theme::{Color, ListRule, Paint, PartPatch, ThemePatch, WidgetState};
    let blue = Color::rgb(0.0, 0.0, 1.0);
    let (cx, state) = cells_window_under(cx, false, |r| {
        r.apply_patch(
            &ThemePatch::new().list(
                ListRule::new()
                    .states(WidgetState::SELECTED)
                    .header_separator(PartPatch::new().fill(Paint::Solid(blue))),
            ),
        );
    });
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    let rest = fill_stated(
        &r.list.header_separator(table_at(WidgetState::NONE)),
        "list.header_separator",
    );
    cx.update(|_, cx| state.update(cx, |table, cx| table.set_selected_row(1, cx)));
    redraw(cx);
    assert_eq!(
        strip_line(cx, 1).map(|(colour, _)| colour),
        Some(crate::hsla(blue)),
        "the selected row's section"
    );
    assert_eq!(
        strip_line(cx, 0).map(|(colour, _)| colour),
        Some(rest),
        "a section at rest"
    );
}

/// A source that shows no strip ([`TableSource::row_headers`] `false`) has
/// none, the box narrower by it; component's strip, which the application
/// turns on (`TableState::row_header`), is off again at the next frame,
/// and no frame lays two strips.
#[gpui::test]
fn the_place_keeps_components_strip_off(base: &mut TestAppContext) {
    for strip in [true, false] {
        let mut app = base.clone();
        let held = Held::default();
        let room = Room {
            cells: true,
            strip,
            ..Room::placed(400.)
        };
        let cx = mirror_window(&mut app, room, held.clone());
        redraw(cx);
        let place = bounds(cx, "native-table-place-box");
        let shown = cx.debug_bounds("native-row-header-0");
        assert_eq!(shown.is_some(), strip, "strip {strip}: the mirror's strip");
        let own = shown.map_or(px(0.), |shown| shown.size.width);
        assert_eq!(
            place.size.width,
            px(WIDTHS.iter().sum::<f32>()) + own,
            "strip {strip}: the box"
        );
        let first = head(cx, 0);
        let state = state_of(&held);
        cx.update(|_, cx| {
            state.update(cx, |table, cx| {
                table.row_header = true;
                cx.notify();
            });
        });
        redraw(cx);
        assert!(
            !cx.update(|_, cx| state.read(cx).row_header),
            "strip {strip}: component's strip turned off"
        );
        assert_eq!(
            head(cx, 0),
            first,
            "strip {strip}: column 0 after the frame"
        );
    }
}

/// K508 (probe Q6), grid on: below 1 a row's line along its lower edge is
/// a pen narrower than a device pixel, its colour at the scale's share, as
/// Qt draws it: over the view's ground #d3d6d9 at 0.75 for kde-breeze
/// light's #c4c8cc, and within a step of the #dcdee1 K508 reads at 0.6; at
/// 1 the whole colour.
#[gpui::test]
fn below_scale_one_a_rows_line_is_the_scales_share_of_the_grid(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.list.grid_shown, Some(true), "precondition: the grid");
    let grid = crate::hsla(r.list.grid_color);
    let Ok(Some(ground)) = crate::fill_of(
        &r.list.container(native_theme::WidgetState::NONE),
        "list.container",
    ) else {
        panic!("kde-breeze states the view's ground");
    };
    for (scale, read) in [
        (1.0_f32, None),
        (0.75, Some(0xd3d6d9)),
        (0.6, Some(0xdcdee1)),
    ] {
        let mut app = base.clone();
        let (cx, _) = rows_window(&mut app, None);
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let middle = whole_cell(cx, parted_cell(0, 0)).center().scale(scale);
        let lines: Vec<Hsla> = cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter(|q| q.border_widths.bottom.0 > 0.0 && q.bounds.contains(&middle))
                .map(|q| q.border_color)
                .collect()
        });
        let share = if scale < 1.0 { scale } else { 1.0 };
        assert_eq!(
            lines,
            [Hsla {
                a: grid.a * share,
                ..grid
            }],
            "at {scale}: the row's line"
        );
        if let Some(read) = read {
            let (line, under) = (grid.to_rgb(), ground.to_rgb());
            let mix = |l: f32, g: f32| ((l * share + g * (1.0 - share)) * 255.0).round() as u8;
            let drawn = [
                mix(line.r, under.r),
                mix(line.g, under.g),
                mix(line.b, under.b),
            ];
            super::disabled::assert_close(drawn, read, &format!("at {scale}: K508"));
        }
    }
}

/// A table of four rows of two columns, in column 1 content that keeps
/// its press (row 0), a field taking the focus (row 1), a check box
/// (row 2) and a button (row 3), telling how often each was acted on.
struct Boxed {
    parts: TableParts,
    field: gpui::FocusHandle,
    checked: Rc<Cell<bool>>,
    clicks: Rc<Cell<usize>>,
}

/// A [`Boxed`] table's state.
type BoxedState = Entity<TableState<TableMirror<Boxed>>>;

impl TableSource for Boxed {
    fn columns_count(&self, _: &App) -> usize {
        2
    }

    fn rows_count(&self, _: &App) -> usize {
        4
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(120.))
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        let content = match (row_ix, col_ix) {
            (0, 1) => div()
                .debug_selector(|| "boxed-keeps".into())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child("Keep")
                .into_any_element(),
            (1, 1) => div()
                .id("boxed-field")
                .debug_selector(|| "boxed-field".into())
                .track_focus(&self.field)
                .child("Field")
                .into_any_element(),
            (2, 1) => {
                let checked = self.checked.clone();
                div()
                    .debug_selector(|| "boxed-check".into())
                    .child(
                        Checkbox::new("boxed-check")
                            .label("Box")
                            .checked(checked.get())
                            .on_change(move |value, _, _| checked.set(*value)),
                    )
                    .into_any_element()
            }
            (3, 1) => {
                let clicks = self.clicks.clone();
                div()
                    .debug_selector(|| "boxed-button".into())
                    .child(
                        Button::new("boxed-button")
                            .label("Push")
                            .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
                    )
                    .into_any_element()
            }
            _ => format!("Cell {row_ix} {col_ix}").into_any_element(),
        };
        self.parts.cell(content, false)
    }
}

/// K731: a click on a widget in a cell of KDE's view
/// (`setIndexWidget`) makes its cell current, selects its row and gives the
/// widget the focus, which acts on it; the view itself sees no press. So a
/// press on a cell's content chooses its cell as a press on the cell does,
/// also where the content keeps the press; a field taking the focus keeps
/// it; and the check box and the button act.
#[gpui::test]
fn a_click_on_a_cells_content_makes_its_cell_current(cx: &mut TestAppContext) {
    use gpui_component::table::TableSelection;
    let checked = Rc::new(Cell::new(false));
    let clicks = Rc::new(Cell::new(0));
    let field: Rc<RefCell<Option<gpui::FocusHandle>>> = Rc::default();
    let held: Rc<RefCell<Option<BoxedState>>> = Rc::default();
    let (source_checked, source_clicks, keep) = (checked.clone(), clicks.clone(), held.clone());
    let kept_field = field.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let (checked, clicks) = (source_checked.clone(), source_clicks.clone());
            let parts = TableParts::of(cx, gpui_component::Size::default());
            let own = parts.clone();
            let field = kept_field.clone();
            let state = window.use_keyed_state("boxed", cx, |window, cx| {
                let handle = cx.focus_handle();
                *field.borrow_mut() = Some(handle.clone());
                let source = Boxed {
                    parts: own,
                    field: handle,
                    checked,
                    clicks,
                };
                TableMirror::state(source, window, cx)
            });
            *keep.borrow_mut() = Some(state.clone());
            let table = TableMirror::data_table(&state, cx);
            div()
                .w(px(300.))
                .h(px(220.))
                .child(TablePlace::new(&state, &parts, table.bordered(true), cx))
                .into_any_element()
        }),
    );
    cx.update(|window, _| window.activate_window());
    redraw(cx);
    let state = held.borrow().clone().expect("the table was drawn");
    let doubles = Rc::new(Cell::new(0));
    let told = doubles.clone();
    cx.update(|_, cx| {
        cx.subscribe(&state, move |_, event: &TableEvent, _| {
            if matches!(
                event,
                TableEvent::DoubleClickedRow(_) | TableEvent::DoubleClickedCell(..)
            ) {
                told.set(told.get() + 1);
            }
        })
        .detach();
    });
    let field = field.borrow().clone().expect("the field's handle");
    let table = cx.update(|_, cx| gpui::Focusable::focus_handle(state.read(cx), cx));
    // The check box is clicked on its text: past it, inside its row as wide
    // as the cell, it does not act (kde-more.md K1072).
    let mut before: Option<gpui::FocusHandle> = None;
    for (name, row, on) in [
        ("boxed-keeps", 0, "boxed-keeps"),
        ("boxed-field", 1, "boxed-field"),
        ("boxed-check", 2, "native-checkbox-label"),
        ("boxed-button", 3, "boxed-button"),
    ] {
        let at = bounds(cx, on).center();
        cx.simulate_click(at, Modifiers::default());
        redraw(cx);
        let current = cx.update(|_, cx| state.read(cx).delegate().current().get());
        let selection = cx.update(|_, cx| state.read(cx).selection());
        assert_eq!(
            (current, selection),
            (Some((row, 1)), TableSelection::Row(row)),
            "{name}: its cell current, its row selected"
        );
        let focused = cx.update(|window, cx| window.focused(cx));
        assert!(
            focused.as_ref() != Some(&table),
            "{name}: the table took the content's focus"
        );
        // The check box and the button take the focus from the field
        // (K731).
        match row {
            1 => assert_eq!(focused, Some(field.clone()), "{name}: the field's focus"),
            2 | 3 => assert!(
                focused.is_some() && focused != Some(field.clone()) && focused != before,
                "{name}: its own focus"
            ),
            _ => {}
        }
        before = focused;
    }
    assert!(checked.get(), "the box was toggled");
    assert_eq!(clicks.get(), 1, "the button was clicked");
    assert_eq!(doubles.get(), 0, "no double click told");
}

/// A page under a dialog: nothing.
struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full()
    }
}

/// Q51 (kde-more.md K1099, K1102): under kde-breeze, which states
/// `dialog.interaction` `KirigamiDialog` and `list.interaction`
/// `QtItemView`, a table in a dialog's content keeps Tab and Shift+Tab, the
/// focus never leaving it as its current cell moves along the rows and
/// wraps (K271 (5)); Return and Enter there neither accept nor close the
/// dialog.
#[gpui::test]
fn in_a_kirigami_dialog_a_table_keeps_tab_and_return_accepts_nothing(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        (r.dialog.interaction, r.list.interaction),
        (
            Some(native_theme::DialogInteraction::KirigamiDialog),
            Some(native_theme::ListInteraction::QtItemView)
        ),
        "precondition: kde-breeze's dialog and view rules"
    );
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let handle = cx.add_window(|window, cx| {
        let page = cx.new(|_| Blank);
        gpui_component::Root::new(page, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    let cx = &mut cx;
    cx.simulate_resize(gpui::size(px(1000.), px(800.)));
    let room = Room {
        cells: true,
        rtl: false,
        ..Room::placed(400.)
    };
    let state = cx.update(|window, cx| {
        let source = Three {
            room,
            asked: Rc::default(),
        };
        cx.new(|cx| TableMirror::state(source, window, cx).cell_selectable(true))
    });
    let held: Held = Rc::new(RefCell::new(Some(state.clone())));
    let log: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let (said, table) = (log.clone(), state.clone());
    let shown = cx.update(|window, cx| {
        open_dialog(window, cx, move |dialog, _, cx| {
            let (ok, no) = (said.clone(), said.clone());
            let parts = TableParts::of(cx, gpui_component::Size::default());
            let data = TableMirror::data_table(&table, cx).bordered(true);
            dialog
                .title("Title")
                .child(
                    div()
                        .w(px(300.))
                        .h(px(150.))
                        .child(TablePlace::new(&table, &parts, data, cx)),
                )
                .buttons(
                    DialogButton::new("OK").on_click(move |_, _| {
                        ok.borrow_mut().push("ok");
                        true
                    }),
                    DialogButton::new("Cancel").on_click(move |_, _| {
                        no.borrow_mut().push("cancel");
                        true
                    }),
                )
        })
    });
    assert_ne!(
        shown,
        crate::widgets::overlay::Shown::Nowhere,
        "the dialog opens"
    );
    super::overlay::settle(cx);
    let in_table = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            gpui::Focusable::focus_handle(state.read(cx), cx).contains_focused(window, cx)
        })
    };
    // K1100: a click on a cell gives the view the focus and makes the cell
    // current.
    let cell = bounds(cx, CELLS[0]);
    cx.simulate_click(cell.center(), Modifiers::none());
    super::overlay::settle(cx);
    let entered = in_table(cx);
    assert_eq!(
        (entered, mirrors_current(cx, &held)),
        (true, Some((0, 0))),
        "the focus in the table, its first cell current"
    );
    let steps = [
        ("tab", (0, 1)),
        ("tab", (0, 2)),
        ("tab", (1, 0)),
        ("tab", (1, 1)),
        ("shift-tab", (1, 0)),
        ("shift-tab", (0, 2)),
        ("shift-tab", (0, 1)),
        ("shift-tab", (0, 0)),
        ("shift-tab", (2, 2)),
        ("tab", (0, 0)),
    ];
    for (key, at) in steps {
        super::overlay::press(cx, key);
        assert!(in_table(cx), "{key} to {at:?}: the focus left the table");
        assert_eq!(mirrors_current(cx, &held), Some(at), "{key}");
        assert!(
            super::overlay::shown(cx, "native-dialog-0"),
            "{key}: the dialog open"
        );
    }
    for key in ["enter", "shift-enter", "alt-enter"] {
        super::overlay::press(cx, key);
        assert!(log.borrow().is_empty(), "{key}: {:?}", log.borrow());
        assert!(
            super::overlay::shown(cx, "native-dialog-0"),
            "{key}: the dialog open"
        );
        assert!(in_table(cx), "{key}: the focus kept in the table");
    }
}
