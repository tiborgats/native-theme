use std::sync::Arc;

use iced_core::layout::Layout;
use iced_core::time::{Duration, Instant};
use iced_core::widget::operation::focusable;
use iced_core::{Color, Size, mouse};
use native_theme::{
    Edges, FocusIndicator, FocusKind, FocusTrigger, ListInteraction, ListRule, PartPatch, Preset,
    SidebarInteraction, SidebarRule, SliderRule, Stroke, ThemeContext, ThemePatch, Timing,
    Transition,
};

use super::*;
use crate::widgets::drop_down::tests::{framed, key_event, near};
use crate::widgets::list::list_look;
use crate::widgets::rows::content;
use crate::widgets::side_bar::side_bar_look;
use crate::widgets::table::body;
use crate::widgets::text_field::tests::{El, TestResult, Window};
use crate::widgets::{Column, List, ListRow, SideBar, Slider, Table};

const SIZE: Size = Size::new(400.0, 300.0);
const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);
const BLUE: Color = Color::from_rgb(0.0, 0.0, 1.0);
/// The width of every ring here.
const WIDE: f32 = 2.0;
const GTK: ListInteraction = ListInteraction::GtkListBox;
const WINUI: ListInteraction = ListInteraction::WinUiListView;

/// A ring in `color`, `offset` out from its part and `sides` at its left
/// and right, for a focus by a key.
fn ring(color: native_theme::Color, offset: f32, sides: Option<f32>) -> FocusIndicator {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(WIDE, color),
        Stroke::None,
        offset,
        None,
        Some(FocusTrigger::KeyboardOnly),
    );
    ring.offset_sides = sides;
    ring
}

/// A red ring, `offset` out at every side.
fn red_ring(offset: f32) -> FocusIndicator {
    ring(native_theme::Color::rgb(1.0, 0.0, 0.0), offset, None)
}

/// A part's red ring, `offset` out, `sides` at its sides.
fn red(offset: f32, sides: Option<f32>) -> PartPatch {
    let mut ring = red_ring(offset);
    ring.offset_sides = sides;
    PartPatch::new().focus(Some(Arc::new(ring)))
}

/// A part that states it shows no focus.
fn none() -> PartPatch {
    PartPatch::new().focus(None)
}

/// `preset`, light, with `patch` over it, the theme's own ring blue and 3
/// out.
fn theme(preset: Preset, patch: ThemePatch) -> ResolvedTheme {
    let mut r = native_theme::Theme::preset(preset)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    r.focus_ring = ring(native_theme::Color::rgb(0.0, 0.0, 1.0), 3.0, None);
    r
}

fn label(text: &str) -> El<'_> {
    iced_widget::text(text).size(14.0).into()
}

fn key(named: keyboard::key::Named) -> Event {
    key_event(keyboard::Key::Named(named), None, false)
}

/// The box round every pixel of `color` in the window drawn now.
fn painted(window: &mut Window<'_>, color: Color) -> Option<Rectangle> {
    let _ = window.redraw_at(Instant::now());
    drawn(window, color)
}

/// The box round every pixel of `color` in the window as its last frame
/// has it.
fn drawn(window: &mut Window<'_>, color: Color) -> Option<Rectangle> {
    let shot = window.shot(1.0);
    box_of(|x, y| near(window.pixel(&shot, 1.0, x, y), color, 1.0))
}

/// The box round every pixel of the window, its column and its row, that
/// `is` one.
fn box_of(is: impl Fn(u32, u32) -> bool) -> Option<Rectangle> {
    let mut found: Option<Rectangle> = None;
    for y in 0..SIZE.height as u32 {
        for x in 0..SIZE.width as u32 {
            if is(x, y) {
                let pixel = Rectangle {
                    x: x as f32,
                    y: y as f32,
                    width: 1.0,
                    height: 1.0,
                };
                found = Some(found.map_or(pixel, |all| all.union(&pixel)));
            }
        }
    }
    found
}

/// The window's one ring, a part's red one, lies round `part`: its outer
/// edge `out` and its width beyond it, `out` being above and below, then at
/// the sides.
fn assert_ringed(window: &mut Window<'_>, part: Rectangle, out: [f32; 2], what: &str) {
    let [above, beside] = out.map(|out| out + WIDE);
    let want = part.expand(Padding {
        top: above,
        right: beside,
        bottom: above,
        left: beside,
    });
    assert_box(painted(window, RED), want, what);
    let other = painted(window, BLUE);
    assert!(other.is_none(), "{what}: the theme's own too: {other:?}");
}

/// `got` is `want` to a pixel at each edge.
#[track_caller]
fn assert_box(got: Option<Rectangle>, want: Rectangle, what: &str) {
    let close = got.is_some_and(|got| {
        let edges = |r: Rectangle| [r.x, r.y, r.x + r.width, r.y + r.height];
        (edges(got).into_iter().zip(edges(want))).all(|(got, want)| (got - want).abs() <= 1.0)
    });
    assert!(close, "{what}: {got:?}, not {want:?}");
}

/// The window shows no ring.
fn assert_bare(window: &mut Window<'_>, what: &str) {
    for color in [RED, BLUE] {
        let found = painted(window, color);
        assert!(found.is_none(), "{what}: {color:?} {found:?}");
    }
}

/// Tab gives the window's one widget the focus.
fn tab_in(window: &mut Window<'_>) {
    let _ = window.event(key(keyboard::key::Named::Tab), mouse::Cursor::Unavailable);
    window.operate_chained(focusable::focus_next());
}

/// A click of the left button in the middle of `bounds`.
fn click(window: &mut Window<'_>, bounds: Rectangle) {
    let at = mouse::Cursor::Available(bounds.center());
    for event in [
        mouse::Event::ButtonPressed(mouse::Button::Left),
        mouse::Event::ButtonReleased(mouse::Button::Left),
    ] {
        let _ = window.event(Event::Mouse(event), at);
    }
}

/// The widget [`framed`] holds.
fn inside<'w>(window: &'w Window<'_>) -> Option<Layout<'w>> {
    Layout::new(&window.node).children().next()
}

/// The box of row `i` of `rows`, no row scrolled.
fn row_at(rows: Option<Layout<'_>>, i: usize) -> Result<Rectangle, String> {
    let row = rows.and_then(|rows| rows.children().nth(i));
    Ok(row.ok_or_else(|| format!("no row {i}"))?.bounds())
}

/// The box of row `i` of the list or the side bar in `window`.
fn list_row(window: &Window<'_>, i: usize) -> Result<Rectangle, String> {
    row_at(inside(window).and_then(content), i)
}

/// The box of row `i` of the table in `window`, to the view's side past its
/// last column.
fn whole_row(window: &Window<'_>, i: usize) -> Result<Rectangle, String> {
    let view = inside(window)
        .and_then(|table| table.children().last()?.children().next())
        .ok_or("no view")?
        .bounds();
    let cells = row_at(inside(window).and_then(body), i)?;
    Ok(Rectangle {
        x: view.x,
        width: view.width.max(cells.width),
        ..cells
    })
}

/// Where row `i` of a view lies in its window.
type RowOf = fn(&Window<'_>, usize) -> Result<Rectangle, String>;

/// A list, a table and a side bar of `r` with three rows each, the second
/// chosen, by their names.
fn views(r: &ResolvedTheme) -> Mapped<[(&'static str, El<'static>, RowOf); 3]> {
    let rows = || ["One", "Two", "Three"].map(|text| ListRow::new(label(text)));
    let list = List::new(r, rows(), Some(1), |_| ())?;
    let columns = vec![Column::new(label("Name")), Column::new(label("Size"))];
    let cells = (0..3).map(|_| vec![label("One"), label("Two")]).collect();
    let table = Table::new(r, columns, cells, Some(1), |_| ())?;
    let bar = SideBar::new(r, rows(), 1, |_| ())?;
    Ok([
        ("list", framed(list, None), list_row),
        ("table", framed(table, None), whole_row),
        ("side bar", framed(bar, None), list_row),
    ])
}

/// `preset` with `ring` round the current row of a list, a table and a side
/// bar, whose items have no margin, and none round their frames.
fn rung(preset: Preset, ring: &FocusIndicator) -> ResolvedTheme {
    let own = || PartPatch::new().focus(Some(Arc::new(ring.clone())));
    let patch = ThemePatch::new()
        .list(ListRule::new().row(own()).container(none()))
        .sidebar(
            SidebarRule::new()
                .item(own().margin(Edges::ZERO))
                .container(none()),
        );
    let mut r = theme(preset, patch);
    r.list.rows_end_at_last_column = None;
    r
}

/// The start of the row at `row`, a first cell's in a table: where a click
/// falls on it.
fn start_of(row: Rectangle) -> Rectangle {
    Rectangle { width: 20.0, ..row }
}

/// A press of `named`, the pointer nowhere.
fn press(window: &mut Window<'_>, named: keyboard::key::Named) {
    let _ = window.event(key(named), mouse::Cursor::Unavailable);
}

/// A slider's ring lies round the whole slider where `slider.container`
/// states it, by its own offset, another at its sides, and round the handle
/// where `slider.thumb` does; where each states none there is none. Without
/// the whole's own read the first and the third draw none round it.
#[test]
fn a_whole_sliders_ring_goes_round_it() -> TestResult {
    let at = WidgetState::FOCUSED;
    let of = |whole: PartPatch, thumb: PartPatch| {
        let rule = SliderRule::new().states(at).container(whole).thumb(thumb);
        theme(Preset::KdeBreeze, ThemePatch::new().slider(rule))
    };
    let window = |r: &ResolvedTheme| -> Result<Window<'static>, Box<dyn std::error::Error>> {
        let slider = Slider::new(r, 0.0..=10.0_f32, 5.0, |_| ())?;
        let mut window = Window::new(framed(slider, None), SIZE)?;
        assert_bare(&mut window, "without the focus");
        tab_in(&mut window);
        Ok(window)
    };
    for (out, sides) in [(-2.0, Some(5.0)), (1.0, None)] {
        let mut window = window(&of(red(out, sides), none()))?;
        let whole = inside(&window).ok_or("no slider")?.bounds();
        let out = [out, sides.unwrap_or(out)];
        assert_ringed(&mut window, whole, out, "the whole's");
    }

    let mut bare = window(&of(none(), none()))?;
    assert_bare(&mut bare, "both state none");

    // Both state one: the whole's the larger box round both.
    let mut both = window(&of(red(0.0, None), red(0.0, None)))?;
    let whole = inside(&both).ok_or("no slider")?.bounds();
    assert_ringed(&mut both, whole, [0.0; 2], "both");

    let mut own = window(&of(PartPatch::new(), red(0.0, None)))?;
    let drawn = painted(&mut own, RED).ok_or("no ring round the handle")?;
    assert!(
        drawn.width < whole.width / 2.0,
        "the handle's alone: {drawn:?}"
    );
    assert!(painted(&mut own, BLUE).is_none(), "the theme's own too");
    Ok(())
}

/// A list's ring where `list.row` states it lies round the row the focus
/// came to by Tab, 3 in, goes on with Down and is gone after a click, of
/// GNOME's and of Windows' list alike; the frame, which states none, has
/// none. Without the row's own read no list shows one.
#[test]
fn a_lists_current_row_has_its_ring() -> TestResult {
    for (preset, interaction) in [(Preset::Adwaita, GTK), (Preset::Windows11, WINUI)] {
        let rule = ListRule::new().row(red(-3.0, None)).container(none());
        let mut r = theme(preset, ThemePatch::new().list(rule));
        r.list.interaction = Some(interaction);
        let rows = ["One", "Two", "Three"].map(|text| ListRow::new(label(text)));
        let list = List::new(&r, rows, Some(1), |_| ())?;
        let mut window = Window::new(framed(list, None), SIZE)?;
        assert_bare(&mut window, "without the focus");
        tab_in(&mut window);
        let row = row_at(inside(&window).and_then(content), 1)?;
        assert_ringed(&mut window, row, [-3.0; 2], &format!("{preset:?}, Tab"));
        let _ = window.event(
            key(keyboard::key::Named::ArrowDown),
            mouse::Cursor::Unavailable,
        );
        let next = row_at(inside(&window).and_then(content), 2)?;
        assert_ringed(&mut window, next, [-3.0; 2], &format!("{preset:?}, Down"));
        let first = row_at(inside(&window).and_then(content), 0)?;
        click(&mut window, first);
        assert!(window.holds_focus(), "{preset:?}: the focus stays");
        assert_bare(&mut window, &format!("{preset:?}, a click"));
        let _ = window.event(
            key(keyboard::key::Named::ArrowDown),
            mouse::Cursor::Unavailable,
        );
        let second = row_at(inside(&window).and_then(content), 1)?;
        assert_ringed(
            &mut window,
            second,
            [-3.0; 2],
            &format!("{preset:?}, again"),
        );
    }
    Ok(())
}

/// A table's current cell's whole row has the same ring, to the view's side
/// past its last column, at Tab and at Down and not after a click; without
/// the row's own read none.
#[test]
fn a_tables_current_row_has_its_ring() -> TestResult {
    for (preset, interaction) in [(Preset::Adwaita, GTK), (Preset::Windows11, WINUI)] {
        let rule = ListRule::new().row(red(-3.0, None)).container(none());
        let mut r = theme(preset, ThemePatch::new().list(rule));
        r.list.interaction = Some(interaction);
        r.list.rows_end_at_last_column = None;
        let columns = vec![Column::new(label("Name")), Column::new(label("Size"))];
        let rows = (0..3).map(|_| vec![label("One"), label("Two")]).collect();
        let table = Table::new(&r, columns, rows, Some(1), |_| ())?;
        let mut window = Window::new(framed(table, None), SIZE)?;
        assert_bare(&mut window, "without the focus");
        tab_in(&mut window);
        let row = whole_row(&window, 1)?;
        assert_ringed(&mut window, row, [-3.0; 2], &format!("{preset:?}, Tab"));
        let _ = window.event(
            key(keyboard::key::Named::ArrowDown),
            mouse::Cursor::Unavailable,
        );
        let row = whole_row(&window, 2)?;
        assert_ringed(&mut window, row, [-3.0; 2], &format!("{preset:?}, Down"));
        let first = row_at(inside(&window).and_then(body), 0)?;
        click(&mut window, first);
        assert_bare(&mut window, &format!("{preset:?}, a click"));
    }
    Ok(())
}

/// A side bar's ring where `sidebar.item` states it lies round the current
/// item's box inside its margin, of GNOME's and of Windows' side bar alike,
/// and is gone after a click; without the item's own read neither shows one.
#[test]
fn a_side_bars_current_item_has_its_ring() -> TestResult {
    let gtk = SidebarInteraction::GtkListBox;
    let winui = SidebarInteraction::WinUiNavigationView;
    let margin = Edges::symmetric(3.0, 6.0);
    for (preset, interaction) in [(Preset::Adwaita, gtk), (Preset::Windows11, winui)] {
        let rule = SidebarRule::new()
            .item(red(0.0, None).margin(margin))
            .container(none());
        let mut r = theme(preset, ThemePatch::new().sidebar(rule));
        r.sidebar.interaction = Some(interaction);
        let rows = ["One", "Two", "Three"].map(|text| ListRow::new(label(text)));
        let bar = SideBar::new(&r, rows, 1, |_| ())?;
        let mut window = Window::new(framed(bar, None), SIZE)?;
        assert_bare(&mut window, "without the focus");
        tab_in(&mut window);
        for (i, by) in [(1, "Tab"), (2, "Down")] {
            if i == 2 {
                let _ = window.event(
                    key(keyboard::key::Named::ArrowDown),
                    mouse::Cursor::Unavailable,
                );
            }
            let row = row_at(inside(&window).and_then(content), i)?;
            let item = row.shrink(Padding {
                top: 3.0,
                right: 6.0,
                bottom: 3.0,
                left: 6.0,
            });
            assert_ringed(&mut window, item, [0.0; 2], &format!("{preset:?}, {by}"));
        }
        let first = row_at(inside(&window).and_then(content), 0)?;
        click(&mut window, first);
        assert_bare(&mut window, &format!("{preset:?}, a click"));
    }
    Ok(())
}

/// A click on the row that has the ring takes the ring away, as one on
/// another row does, the focus staying.
#[test]
fn a_click_on_the_ringed_row_takes_its_ring_away() -> TestResult {
    for preset in [Preset::Adwaita, Preset::Windows11] {
        for (name, element, row_of) in views(&rung(preset, &red_ring(-3.0)))? {
            let what = format!("{preset:?}, {name}");
            let mut window = Window::new(element, SIZE)?;
            tab_in(&mut window);
            press(&mut window, keyboard::key::Named::ArrowDown);
            let row = row_of(&window, 2)?;
            assert_ringed(&mut window, row, [-3.0; 2], &format!("{what}, Down"));
            click(&mut window, start_of(row));
            assert!(window.holds_focus(), "{what}: the focus stays");
            assert_bare(&mut window, &format!("{what}, a click"));
        }
    }
    Ok(())
}

/// Under Qt's model the second press of a double click takes the ring a key
/// brought back to its row away too, which chooses no row anew; without the
/// double click read the ring stays. Every frame is at one time, so that
/// the presses pair whatever the test takes.
#[test]
fn a_double_click_takes_the_ring_away() -> TestResult {
    let r = rung(Preset::KdeBreeze, &red_ring(-3.0));
    let rows = ["One", "Two", "Three"].map(|text| ListRow::new(label(text)));
    let list = List::new(&r, rows, None, |_| ())?;
    let columns = vec![Column::new(label("Name")), Column::new(label("Size"))];
    let cells = (0..3).map(|_| vec![label("One"), label("Two")]).collect();
    let table = Table::new(&r, columns, cells, None, |_| ())?;
    let views: [(&str, El<'_>, RowOf); 2] = [
        ("list", framed(list, None), list_row),
        ("table", framed(table, None), whole_row),
    ];
    for (name, element, row_of) in views {
        let start = Instant::now();
        let mut window = Window::new(element, SIZE)?;
        let row = row_of(&window, 1)?;
        click(&mut window, start_of(row));
        press(&mut window, keyboard::key::Named::ArrowDown);
        press(&mut window, keyboard::key::Named::ArrowUp);
        let _ = window.redraw_at(start);
        assert_box(drawn(&mut window, RED), row.expand(WIDE - 3.0), name);
        click(&mut window, start_of(row));
        let _ = window.redraw_at(start);
        let left = drawn(&mut window, RED);
        assert!(left.is_none(), "{name}, the second press: {left:?}");
    }
    Ok(())
}

/// A press on a title of a table that selects nothing, which makes the
/// first row's cell current, takes the ring away as one on that cell does;
/// without the title's press read the ring stays round the first row.
#[test]
fn a_press_on_a_title_takes_the_ring_away() -> TestResult {
    let r = rung(Preset::KdeBreeze, &red_ring(-3.0));
    let columns = vec![Column::new(label("Name")), Column::new(label("Size"))];
    let cells = (0..3).map(|_| vec![label("One"), label("Two")]).collect();
    let table = Table::new(&r, columns, cells, None, |_| ())?.no_selection();
    let mut window = Window::new(framed(table, None), SIZE)?;
    tab_in(&mut window);
    let first = whole_row(&window, 0)?;
    assert_ringed(&mut window, first, [-3.0; 2], "Tab");
    let title = row_at(inside(&window), 0)?;
    click(&mut window, title);
    assert!(window.holds_focus(), "the focus stays");
    assert_bare(&mut window, "a press on a title");
    Ok(())
}

/// A ring that goes after its time without a key, shown for a click's focus
/// too, stays round the row clicked, as that had no key; with the time of
/// the key before the click kept it would go with that.
#[test]
fn a_clicked_rows_ring_has_no_key_to_go_by() -> TestResult {
    let mut always = red_ring(-3.0);
    always.trigger = Some(FocusTrigger::Always);
    always.timeout_ms = Some(3000);
    for preset in [Preset::Adwaita, Preset::Windows11] {
        for (name, element, row_of) in views(&rung(preset, &always))? {
            let what = format!("{preset:?}, {name}");
            let mut window = Window::new(element, SIZE)?;
            tab_in(&mut window);
            press(&mut window, keyboard::key::Named::ArrowDown);
            let first = row_of(&window, 0)?;
            click(&mut window, start_of(first));
            let _ = window.redraw_at(Instant::now() + Duration::from_secs(60));
            assert_box(drawn(&mut window, RED), first.expand(WIDE - 3.0), &what);
        }
    }
    Ok(())
}

/// A ring on its way out stays round the row it was last shown on until it
/// is gone: after a click on another row, and where the focus leaves the
/// view, whose current row may then be the chosen one again (WinUI's
/// list). Without the row kept it lies round the row now current.
#[test]
fn a_ring_on_its_way_out_stays_on_its_row() -> TestResult {
    let mut fading = red_ring(-3.0);
    fading.transition = Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    fading.exit_transition = fading.transition;
    for preset in [Preset::Adwaita, Preset::Windows11] {
        let r = rung(preset, &fading);
        for clicked in [true, false] {
            for (name, element, row_of) in views(&r)? {
                let what = format!("{preset:?}, {name}, clicked {clicked}");
                let start = Instant::now();
                let at = |ms| start + Duration::from_millis(ms);
                let mut window = Window::new(element, SIZE)?;
                let _ = window.redraw_at(at(0));
                tab_in(&mut window);
                press(&mut window, keyboard::key::Named::ArrowDown);
                for ms in [0, 300] {
                    let _ = window.redraw_at(at(ms));
                }
                let round = row_of(&window, 2)?.expand(WIDE - 3.0);
                assert_box(drawn(&mut window, RED), round, &format!("{what}, Down"));

                if clicked {
                    let first = row_of(&window, 0)?;
                    click(&mut window, start_of(first));
                } else {
                    window.operate_chained(focusable::unfocus());
                }
                // The first frame of its way out, still whole.
                let _ = window.redraw_at(at(400));
                assert_box(drawn(&mut window, RED), round, &format!("{what}, leaving"));
                let _ = window.redraw_at(at(700));
                let left = drawn(&mut window, RED);
                assert!(left.is_none(), "{what}, gone: {left:?}");
            }
        }
    }
    Ok(())
}

/// The box round what the focus ring of `preset`, unpatched, changes in the
/// view `view` makes, the focus given by Tab, and the box of its chosen row:
/// two windows compared, one of the preset and one of it with no ring on any
/// part of a list or a side bar.
fn real_ring(
    preset: Preset,
    view: impl Fn(&ResolvedTheme) -> Mapped<El<'static>>,
) -> Result<(Option<Rectangle>, Rectangle), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let shown =
        |patch: ThemePatch| -> Result<(Window<'static>, Vec<u8>), Box<dyn std::error::Error>> {
            let r = native_theme::Theme::preset(preset)
                .with_patch(patch)
                .resolve(&ThemeContext::light());
            let mut window = Window::new(view(&r)?, SIZE)?;
            let _ = window.redraw_at(start);
            tab_in(&mut window);
            // The second once every change of look has ended, before a ring goes
            // without a key.
            for ms in [0, 1000] {
                let _ = window.redraw_at(start + Duration::from_millis(ms));
            }
            let shot = window.shot(1.0);
            Ok((window, shot))
        };
    let bare = ThemePatch::new()
        .list(ListRule::new().row(none()).container(none()))
        .sidebar(SidebarRule::new().item(none()).container(none()));
    let ((window, with), (_, without)) = (shown(ThemePatch::new())?, shown(bare)?);
    let differs = |x: u32, y: u32| {
        let pixels = window
            .pixel(&with, 1.0, x, y)
            .zip(window.pixel(&without, 1.0, x, y));
        pixels.is_some_and(|(with, without)| {
            (with.into_iter().zip(without)).any(|(with, without)| with.abs_diff(without) > 8)
        })
    };
    Ok((box_of(differs), list_row(&window, 1)?))
}

/// A list of three rows, the second chosen.
fn real_list(r: &ResolvedTheme) -> Mapped<El<'static>> {
    let rows = ["One", "Two", "Three"].map(|text| ListRow::new(label(text)));
    Ok(framed(List::new(r, rows, Some(1), |_| ())?, None))
}

/// A side bar of three rows, the second chosen.
fn real_side_bar(r: &ResolvedTheme) -> Mapped<El<'static>> {
    let rows = ["One", "Two", "Three"].map(|text| ListRow::new(label(text)));
    Ok(framed(SideBar::new(r, rows, 1, |_| ())?, None))
}

/// windows-11's own ring in a list, no value patched, lies round the current
/// row, its outer edge 1 inside it (`list.row`, -3 and 2 wide). Without the
/// row's own read it is none or goes round the frame.
#[test]
fn windows_s_own_ring_lies_round_the_lists_row() -> TestResult {
    let (ring, row) = real_ring(Preset::Windows11, real_list)?;
    assert_box(ring, row.expand(-1.0), "the list");
    Ok(())
}

/// adwaita's own rings, no value patched, lie round the current row of a
/// list and the current item of a side bar, whose outer edge is theirs
/// (`list.row` and `sidebar.item`, -2 and 2 wide), and not round the frame.
#[test]
fn adwaitas_own_rings_lie_round_the_rows() -> TestResult {
    let (ring, row) = real_ring(Preset::Adwaita, real_list)?;
    assert_box(ring, row, "the list");
    let (ring, item) = real_ring(Preset::Adwaita, real_side_bar)?;
    assert_box(ring, item, "the side bar");
    Ok(())
}

/// Which rings a list and a side bar have, by what their parts state: each
/// its own, a part that states none none, and the theme's own round the
/// frame where neither says anything or, no keys stated, no row is ever
/// current for one. Without the rows' own read the second and the third
/// have the theme's round the frame.
#[test]
fn a_views_rings_are_its_parts() -> TestResult {
    let unsaid = PartPatch::new;
    // The row's, the frame's, the keys stated; the ring round the frame, by
    // its offset, and the one round the row.
    let (own, global) = (Some(1.0), Some(3.0));
    for (row, frame, keys, around, on_row) in [
        (unsaid(), unsaid(), true, global, None),
        (red(-3.0, None), unsaid(), true, None, Some(-3.0)),
        (none(), unsaid(), true, None, None),
        (red(-3.0, None), none(), true, None, Some(-3.0)),
        (red(-3.0, None), red(1.0, None), true, own, Some(-3.0)),
        (unsaid(), red(1.0, None), true, own, None),
        (red(-3.0, None), unsaid(), false, global, None),
    ] {
        let what = format!("{row:?}, {frame:?}, keys {keys}");
        let patch = ThemePatch::new()
            .list(ListRule::new().row(row.clone()).container(frame.clone()))
            .sidebar(SidebarRule::new().item(row).container(frame));
        let mut r = theme(Preset::Material3, patch);
        r.list.interaction = keys.then_some(WINUI);
        r.sidebar.interaction = keys.then_some(SidebarInteraction::WinUiNavigationView);
        for look in [list_look(&r, true)?, side_bar_look(&r, true)?.view] {
            let keyed = |rings: Rings| rings.1.map(|ring| ring.offset);
            assert_eq!(keyed(look.ring), around, "{what}: the frame's");
            let drawn = look.row_ring.and_then(|row| keyed(row.rings));
            assert_eq!(drawn, on_row, "{what}: the row's");
        }
    }
    Ok(())
}

/// A side bar's row is as high as `sidebar.item` states it at least, its
/// margin round that, and a section's heading keeps its own height; without
/// the least height read the row is as high as its text asks.
#[test]
fn a_side_bars_row_has_its_least_height() -> TestResult {
    let high = |least: Option<f32>| -> Result<[f32; 2], Box<dyn std::error::Error>> {
        let item = PartPatch::new()
            .margin(Edges::symmetric(3.0, 6.0))
            .min_size([None, least]);
        let patch = ThemePatch::new().sidebar(SidebarRule::new().item(item));
        let r = theme(Preset::KdeBreeze, patch);
        let rows = ["One", "Two"].map(|text| ListRow::new(label(text)));
        let bar = SideBar::new(&r, rows, 0, |_| ())?.section(0, label("Heading"));
        let window = Window::new(framed(bar, None), SIZE)?;
        let rows = || inside(&window).and_then(content);
        Ok([row_at(rows(), 0)?.height, row_at(rows(), 2)?.height])
    };
    let [row, heading] = high(None)?;
    assert!(row < 76.0, "precondition: {row}");
    assert_eq!(high(Some(70.0))?, [76.0, heading]);
    Ok(())
}
