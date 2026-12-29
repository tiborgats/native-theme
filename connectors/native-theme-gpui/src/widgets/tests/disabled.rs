//! Disabled controls and views under kde-breeze, each part at the theme's
//! answer with `DISABLED`, an icon of its own colours in its greys (S §2.6,
//! kde-more.md K224), against the pixels measured of Breeze.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::HeadlessAppContext;
use gpui_component::Selectable as _;
use gpui_component::table::{Column, DataTable, TableDelegate, TableState};
use native_theme::icons::IconData;

use super::*;
use crate::widgets::{
    Button, Expander, ExpanderItem, ListRow, Sidebar, SidebarItem, Tab, TabBar, TabLook,
    TableLayer, TableParts, ViewFrame, scroll_area,
};

/// Whether the tests are told that the machine has no GPU adapter.
pub(super) fn no_gpu() -> bool {
    let none = std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1");
    if none {
        eprintln!("skipped: NT_NO_GPU=1, this machine has no GPU adapter");
    }
    none
}

/// The pixels of a window 160 by 120 that draws `build` under `r` at scale 1,
/// from `rtl` right to left, the pointer at `pointer`, in the far corner
/// without one.
pub(super) fn pixels(
    r: &native_theme::ResolvedTheme,
    rtl: bool,
    pointer: Option<[f32; 2]>,
    build: Build,
) -> impl Fn(u32, u32) -> [u8; 3] + use<> {
    pixels_held(r, rtl, pointer, false, build)
}

/// [`pixels`], the pointer's left button held down from the first frame
/// where `held`.
pub(super) fn pixels_held(
    r: &native_theme::ResolvedTheme,
    rtl: bool,
    pointer: Option<[f32; 2]>,
    held: bool,
    build: Build,
) -> impl Fn(u32, u32) -> [u8; 3] + use<> {
    pixels_by(r, rtl, (pointer, held, false), build)
}

/// [`pixels`] after a key press, the last input the window had, and no
/// pointer: what `build` lays focused while `window.last_input_was_keyboard()`
/// is focused by key.
pub(super) fn pixels_keyed(
    r: &native_theme::ResolvedTheme,
    rtl: bool,
    build: Build,
) -> impl Fn(u32, u32) -> [u8; 3] + use<> {
    pixels_by(r, rtl, (None, false, true), build)
}

/// [`pixels_held`], or where `keyed` [`pixels_keyed`].
fn pixels_by(
    r: &native_theme::ResolvedTheme,
    rtl: bool,
    (pointer, held, keyed): (Option<[f32; 2]>, bool, bool),
    build: Build,
) -> impl Fn(u32, u32) -> [u8; 3] + use<> {
    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(gpui::NoopTextSystem),
        Arc::new(()),
        gpui::platform::current_headless_renderer,
    );
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        if rtl {
            gpui_base::LayoutDirection::Rtl.set_global(cx);
        }
        crate::apply(r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let handle = cx
        .open_window(gpui::size(px(160.), px(120.)), move |_, cx| {
            cx.new(|_| Harness { build })
        })
        .expect("a headless window");
    cx.simulate_window_scale_factor_change(handle.into(), 1.0);
    for frame in 0..4 {
        // Past every fade kde-breeze states.
        cx.advance_clock(std::time::Duration::from_millis(200));
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            let [x, y] = pointer.unwrap_or([159., 119.]);
            let position = point(px(x), px(y));
            if keyed {
                if frame == 0 {
                    let down = gpui::KeyDownEvent {
                        keystroke: gpui::Keystroke::parse("f13").expect("a keystroke"),
                        is_held: false,
                        prefer_character_input: false,
                    };
                    window.dispatch_event(gpui::PlatformInput::KeyDown(down), cx);
                }
            } else {
                let moved = gpui::MouseMoveEvent {
                    position,
                    pressed_button: (held && frame > 0).then_some(gpui::MouseButton::Left),
                    modifiers: gpui::Modifiers::default(),
                };
                window.dispatch_event(gpui::PlatformInput::MouseMove(moved), cx);
            }
            if held && frame == 0 {
                let down = gpui::MouseDownEvent {
                    button: gpui::MouseButton::Left,
                    position,
                    modifiers: gpui::Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                };
                window.dispatch_event(gpui::PlatformInput::MouseDown(down), cx);
            }
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .expect("a drawn frame");
    }
    let image = cx
        .capture_screenshot(handle.into())
        .expect("the headless renderer needs a GPU adapter; NT_NO_GPU=1 skips this test");
    move |x, y| {
        let p = image.get_pixel(x, y).0;
        [p[0], p[1], p[2]]
    }
}

/// `0xrrggbb` as its channels.
pub(super) fn rgb(hex: u32) -> [u8; 3] {
    [16, 8, 0].map(|shift| (hex >> shift & 0xff) as u8)
}

/// Whether the two colours are one within a step of each channel.
#[track_caller]
pub(super) fn assert_close(drawn: [u8; 3], want: u32, what: &str) {
    let close = drawn.iter().zip(rgb(want)).all(|(a, b)| a.abs_diff(b) <= 1);
    assert!(close, "{what}: {drawn:02x?} for #{want:06x}");
}

/// A picture filled with `colour`, `more` inside its root.
fn square(colour: &str, more: &str) -> IconData {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">{more}<rect width="16" height="16" fill="{colour}"/></svg>"#
    );
    IconData::Svg(svg.into_bytes().into())
}

/// The middle of a picture on a disabled button, `toolbar` or a push button.
fn on_a_button(scheme: &ThemeContext, icon: IconData, toolbar: bool) -> [u8; 3] {
    let r = preset_resolved(Preset::KdeBreeze, scheme);
    let build: Build = Box::new(move |_, _| {
        let button = Button::new("b").icon(icon.clone()).disabled(true);
        let button = if toolbar { button.toolbar() } else { button };
        div().w(px(40.)).h(px(40.)).child(button).into_any_element()
    });
    let at = pixels(&r, false, None, build);
    at(14, 16)
}

/// K224: an icon in its own colours on a disabled button is drawn in Qt's
/// grey of each, at half its alpha over the button's disabled fill, also
/// where the file is one `gray_icon` refuses (a style sheet that could
/// select the group it adds).
#[test]
fn a_pictures_colours_turn_grey_on_a_disabled_button() {
    if no_gpu() {
        return;
    }
    let (light, dark) = (ThemeContext::light(), ThemeContext::dark());
    let refused = "<style>*{stroke:none}</style>";
    assert!(native_theme::icons::gray_icon(&square("#d42235", refused)).is_err());
    for (context, colour, want) in [
        (&light, "#232629", 0x8a8a8a),
        (&dark, "#fcfcfc", 0x929395),
        (&light, "#d42235", 0xa9a9a9),
        (&dark, "#d42235", 0x454648),
    ] {
        for more in ["", refused] {
            let drawn = on_a_button(context, square(colour, more), false);
            assert_close(drawn, want, &format!("{colour} {more}"));
        }
    }
}

/// An icon of one colour takes `button.icon(DISABLED)`'s colour in its grey
/// at its opacity, and one whose colour the theme leaves to the label the
/// label's in its grey.
#[test]
fn a_one_colour_icon_turns_grey_with_its_button() {
    use native_theme::{ButtonQuery, WidgetState};
    let query = ButtonQuery::default().state(WidgetState::DISABLED);
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let look = crate::widgets::ButtonLook::of(&r, query, false).expect("a look");
        let grey = look.icon.rest.to_rgb();
        assert_eq!((grey.r, grey.g), (grey.g, grey.b), "{grey:?}");
        assert_eq!(grey.a, 0.5);
    }
    let mut icon = native_theme::IconStyle::default();
    icon.rendering_mode = native_theme::IconRenderingMode::Grayscale;
    icon.opacity = 0.5;
    icon.stated |= native_theme::IconStated::RENDERING_MODE | native_theme::IconStated::OPACITY;
    let label = native_theme::Color::from_srgb8(0xd4, 0x22, 0x35, 0xff);
    let drawn = crate::at_icon_opacity(&icon, crate::hsla(label)).to_rgb();
    assert_eq!(
        [drawn.r, drawn.g, drawn.b].map(|c| (c * 255.0).round() as u8),
        [98; 3]
    );
    assert_eq!(drawn.a, 0.5);
}

/// Whether the pixel at (`x`, `y`) is `want`, each channel within a step.
fn at_is(at: &impl Fn(u32, u32) -> [u8; 3], x: u32, y: u32, want: u32) -> bool {
    let mut drawn = at(x, y).into_iter().zip(rgb(want));
    drawn.all(|(a, b)| a.abs_diff(b) <= 1)
}

/// How many pixels of a window 160 by 120 are `want`, each channel within a
/// step.
fn seen(at: &impl Fn(u32, u32) -> [u8; 3], want: u32) -> usize {
    (0..160)
        .flat_map(|x| (0..120).map(move |y| (x, y)))
        .filter(|&(x, y)| at_is(at, x, y, want))
        .count()
}

/// K222's and K224's colours of a disabled view, light or dark.
struct Measured {
    ground: u32,
    frame: u32,
    selected: u32,
    selected_hover: u32,
    /// The grey of the icon `#232629` or `#fcfcfc`, half over the selected
    /// row.
    icon: u32,
    groove: u32,
    handle: u32,
    handle_hover: u32,
}

const LIGHT: Measured = Measured {
    ground: 0xf3f3f3,
    frame: 0xd6d7d9,
    selected: 0xe3e5e7,
    selected_hover: 0xfafcfe,
    icon: 0x848586,
    groove: 0xe4e4e4,
    handle: 0xd7d9db,
    handle_hover: 0xd2d4d6,
};

const DARK: Measured = Measured {
    ground: 0x131517,
    frame: 0x2d3033,
    selected: 0x1f2124,
    selected_hover: 0x222528,
    icon: 0x8e8f90,
    groove: 0x222526,
    handle: 0x2c2e31,
    handle_hover: 0x313336,
};

/// Both schemes with their pixels and the icon colour of each.
fn schemes() -> [(ThemeContext, &'static Measured, &'static str); 2] {
    [
        (ThemeContext::light(), &LIGHT, "#232629"),
        (ThemeContext::dark(), &DARK, "#fcfcfc"),
    ]
}

/// K222, K224: a disabled sidebar is the Disabled group's: its ground, its
/// line towards the content, the chosen item, lighter under the pointer, its
/// icon, and the scroll bar of items that pass its height.
#[test]
fn a_disabled_sidebar_is_drawn_in_the_disabled_colours() {
    if no_gpu() {
        return;
    }
    for (context, want, ink) in schemes() {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let drawn = |pointer| {
            pixels(
                &r,
                false,
                pointer,
                Box::new(move |_, _| {
                    let items = (0..8).map(|ix| {
                        SidebarItem::new("x")
                            .icon(square(ink, ""))
                            .selected(ix == 0)
                    });
                    let side = items.fold(Sidebar::new("side").disabled(true), Sidebar::item);
                    div().h(px(100.)).child(side.w(px(120.))).into_any_element()
                }),
            )
        };
        let rest = drawn(None);
        for (what, colour, least) in [
            ("ground", want.ground, 3000),
            ("line", want.frame, 90),
            ("chosen item", want.selected, 1000),
            ("icon", want.icon, 150),
            ("groove's line", want.groove, 60),
            ("handle", want.handle, 60),
        ] {
            let count = seen(&rest, colour);
            assert!(count >= least, "{what} #{colour:06x}: {count} pixels");
        }
        let hovered = drawn(Some([60., 15.]));
        let count = seen(&hovered, want.selected_hover);
        assert!(count >= 1000, "under the pointer: {count} pixels");
    }
}

/// `rows` rows of two columns 50 wide drawn through [`TableParts`], the
/// first row selected, the header's cells counting their presses.
struct OffTable {
    parts: TableParts,
    sorts: Rc<Cell<usize>>,
    rows: usize,
}

impl TableDelegate for OffTable {
    fn columns_count(&self, _: &App) -> usize {
        2
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        Column::new(format!("c{col_ix}"), "").width(px(50.))
    }

    fn render_header(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> gpui::Stateful<gpui::Div> {
        self.parts.header(div().id("header"))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut gpui::Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        let sorts = self.sorts.clone();
        self.parts
            .head_cell(col_ix, "")
            .last(col_ix == 1)
            .on_sort(move |_, _, _| sorts.set(sorts.get() + 1))
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut gpui::Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> gpui::Stateful<gpui::Div> {
        self.parts
            .row(row_ix, div().id(("row", row_ix)), row_ix == 0)
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        _: usize,
        _: &mut gpui::Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        self.parts.cell("", row_ix == 0)
    }
}

/// A table of [`OffTable`] of three rows 150 by 115 in its frame, disabled
/// or not.
fn off_table(parts: TableParts, striped: bool, disabled: bool, sorts: Rc<Cell<usize>>) -> Build {
    off_table_of(parts, striped, disabled, sorts, 3)
}

/// [`off_table`] of `rows` rows.
fn off_table_of(
    parts: TableParts,
    striped: bool,
    disabled: bool,
    sorts: Rc<Cell<usize>>,
    rows: usize,
) -> Build {
    let parts = parts.disabled(disabled).striped(striped);
    Box::new(move |window, cx| {
        let (parts, sorts) = (parts.clone(), sorts.clone());
        let state = window.use_keyed_state("off", cx, |window, cx| {
            TableState::new(OffTable { parts, sorts, rows }, window, cx)
        });
        let focus = gpui::Focusable::focus_handle(state.read(cx), cx);
        let table = DataTable::new(&state).bordered(false).stripe(striped);
        ViewFrame::new("view")
            .of_view(&focus)
            .disabled(disabled)
            .w(px(150.))
            .h(px(115.))
            .child(TableLayer::new(table))
            .into_any_element()
    })
}

/// K222, K226, K227: a disabled table's ground, rows, grid, header and the
/// header's empty part, whose line is the header's own in an enabled table
/// too.
#[test]
fn a_disabled_table_is_drawn_in_the_disabled_colours() {
    if no_gpu() {
        return;
    }
    // Ground, alternate row, selected row and it under the pointer, a
    // hovered row's line, grid, header, the line between its sections, the
    // line of its empty part, disabled and enabled.
    let light = [
        0xf3f3f3, 0xebebeb, 0xe3e5e7, 0xfafcfe, 0xe6e7e9, 0xbbc0c5, 0xf0f0f0, 0xe0e0e1, 0xe9e9e9,
        0xe6e6e6,
    ];
    let dark = [
        0x131517, 0x1c1e20, 0x1f2124, 0x222528, 0x1d1f21, 0x1b1d20, 0x272a2e, 0x34373b, 0x2e3134,
        0x3e4144,
    ];
    for (context, want) in [(ThemeContext::light(), light), (ThemeContext::dark(), dark)] {
        let [
            ground,
            alternate,
            selected,
            selected_hover,
            _,
            grid,
            header,
            section,
            rest,
            rest_on,
        ] = want;
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let parts =
            TableParts::new(&r, gpui_component::Size::default()).expect("the table's parts map");
        let drawn = |striped, disabled, pointer| {
            let build = off_table(parts.clone(), striped, disabled, Rc::default());
            pixels(&r, false, pointer, build)
        };
        let plain = drawn(false, true, None);
        for (what, colour, least) in [
            ("ground", ground, 6500),
            ("selected row", selected, 2000),
            ("grid", grid, 300),
            ("header", header, 2000),
            ("sections' line", section, 100),
            ("empty header's line", rest, 30),
        ] {
            let count = seen(&plain, colour);
            assert!(count >= least, "{what} #{colour:06x}: {count} pixels");
        }
        let striped = drawn(true, true, None);
        let count = seen(&striped, alternate);
        assert!(count >= 2000, "alternate row: {count} pixels");
        // The hovered cell alone (probe Q2, K479): the selected row's
        // other cell keeps the row's fill.
        let hovered = drawn(false, true, Some([30., 50.]));
        let count = seen(&hovered, selected_hover);
        assert!(
            (1000..1900).contains(&count),
            "selected, pointed at: {count} pixels"
        );
        assert_close(hovered(75, 50), selected, "the selected cell beside it");
        // An unselected cell under the pointer, the next row's: the
        // disabled Highlight at 0.3 over the ground (K479: #eeefef light,
        // #16191b dark), the cell beside it the ground.
        let rows: Vec<u32> = (0..120)
            .filter(|&y| at_is(&plain, 30, y, selected))
            .collect();
        let (top, bottom) = (rows[0], rows[rows.len() - 1]);
        let below = bottom + 1 + (bottom + 1 - top) / 2;
        let pointed = drawn(false, true, Some([30., below as f32]));
        let lit = if want == light { 0xeeefef } else { 0x16191b };
        assert_close(pointed(25, below), lit, "the hovered cell");
        assert_close(pointed(75, below), ground, "the cell beside it");
        let enabled = drawn(false, false, None);
        let count = seen(&enabled, rest_on);
        assert!(count >= 30, "enabled empty header's line: {count} pixels");
        // One line below the whole header: the sections' up to their end.
        let y = (10..120)
            .find(|&y| at_is(&plain, 130, y, rest))
            .expect("the empty header's line");
        assert_close(plain(20, y), section, "below the sections");
        assert_close(plain(20, y - 1), header, "above the line");
        assert_close(plain(130, y - 1), header, "above the empty part's");
    }
}

/// Since GPUI Kit 1.1.0 a striped table fills the room below its data with
/// a decoration in the enabled stripe and line (gpui-component
/// `table/stripe_fill.rs`); in a disabled view [`TableParts::header`]
/// paints over it in the view's colours (K222): below the one row, a row's
/// height that is the alternate row's, then one of the ground, the grid's
/// line between them.
#[test]
fn a_disabled_striped_tables_room_below_its_rows_is_the_disabled_one() {
    if no_gpu() {
        return;
    }
    // Ground, alternate row, selected row, grid: as in
    // `a_disabled_table_is_drawn_in_the_disabled_colours`.
    let light = [0xf3f3f3, 0xebebeb, 0xe3e5e7, 0xbbc0c5];
    let dark = [0x131517, 0x1c1e20, 0x1f2124, 0x1b1d20];
    for (context, [ground, alternate, selected, grid]) in
        [(ThemeContext::light(), light), (ThemeContext::dark(), dark)]
    {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let parts =
            TableParts::new(&r, gpui_component::Size::default()).expect("the table's parts map");
        let drawn = |disabled| {
            let build = off_table_of(parts.clone(), true, disabled, Rc::default(), 1);
            pixels(&r, false, None, build)
        };
        let off = drawn(true);
        let on = drawn(false);
        let x = 30;
        let row = (0..120)
            .filter(|&y| at_is(&off, x, y, selected))
            .max()
            .expect("the selected row");
        // Past the row's line, the middle of the first row below it, a row
        // being component's height for the size.
        let step = f32::from(gpui_component::Size::default().table_row_height()) as u32;
        let first = row + 2 + step / 2;
        assert!(first < 112, "no room below the row: {row}");
        assert_close(off(x, first), alternate, "the first row below the data");
        assert!(
            !at_is(&on, x, first, alternate),
            "the enabled stripe is the disabled one: the test shows nothing"
        );
        let second = first + step;
        if second < 113 {
            assert_close(off(x, second), ground, "the second row below the data");
            let apart = |a: u32, b: u32| rgb(a).iter().zip(rgb(b)).any(|(p, q)| p.abs_diff(q) > 1);
            if apart(grid, alternate) && apart(grid, ground) {
                assert!(
                    (first..second).any(|y| at_is(&off, x, y, grid)),
                    "the grid's line between them"
                );
            }
        }
    }
}

/// K222: the text and the arrow of a disabled table's parts.
#[test]
fn a_disabled_tables_text_is_the_disabled_one() {
    use crate::widgets::table_parts::TableLook;
    for (context, item, chosen, header) in [
        (ThemeContext::light(), 0xaaabac, 0xa0a1a3, 0xa8a9aa),
        (ThemeContext::dark(), 0x606263, 0x686a6c, 0x6d6f72),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let look = TableLook::of(&r, true).expect("a look");
        let bytes = |colour: Option<gpui::Hsla>| {
            let c = colour.expect("stated").to_rgb();
            [c.r, c.g, c.b].map(|c| (c * 255.0).round() as u8)
        };
        let rows = look.disabled.expect("a disabled view's rows");
        assert_close(bytes(rows.text), item, "a row's text");
        assert_close(bytes(look.selected[1].text), chosen, "the selected row's");
        assert_close(bytes(look.header_text), header, "the header's");
    }
}

/// A disabled table's header cells sort nothing.
#[gpui::test]
fn a_disabled_table_sorts_nothing(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for disabled in [false, true] {
        let parts =
            TableParts::new(&r, gpui_component::Size::default()).expect("the table's parts map");
        let sorts: Rc<Cell<usize>> = Rc::default();
        let build = off_table(parts, false, disabled, sorts.clone());
        let cx = window_with_preset_resolved(cx, &r, build);
        redraw(cx);
        redraw(cx);
        let at = centre(bounds(cx, "native-head-cell-0"));
        cx.simulate_click(at, gpui::Modifiers::default());
        assert_eq!(sorts.get(), usize::from(!disabled));
    }
}

/// A table of one column and 20 rows, more than its view shows, each row
/// found by its index.
struct LongTable;

impl TableDelegate for LongTable {
    fn columns_count(&self, _: &App) -> usize {
        1
    }

    fn rows_count(&self, _: &App) -> usize {
        20
    }

    fn column(&self, _: usize, _: &App) -> Column {
        Column::new("c", "").width(px(100.))
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut gpui::Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(("row", row_ix))
            .debug_selector(move || format!("long-row-{row_ix}"))
    }

    fn render_td(
        &mut self,
        _: usize,
        _: usize,
        _: &mut gpui::Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        div()
    }
}

/// A wheel over a `DataTable` in a disabled `ViewFrame` leaves the table where
/// it is, as a disabled Qt view keeps its place (K470), where it scrolls an
/// enabled one; the area round it stays still under both, where Qt's
/// scrolls round a disabled view: gpui-component's `ScrollableMask` takes the
/// wheel over an enabled table in the capture phase and stops it, and the
/// frame of a disabled one stops it before, the area's step with it (limits
/// L238, class U). The wheel beside the table scrolls the area.
#[gpui::test]
fn a_wheel_over_a_disabled_table_scrolls_nothing(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for disabled in [false, true] {
        let handle = gpui::ScrollHandle::new();
        let parent = handle.clone();
        let cx = window_with_preset_resolved(
            base,
            &r,
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("long", cx, |window, cx| {
                    TableState::new(LongTable, window, cx)
                });
                let focus = gpui::Focusable::focus_handle(state.read(cx), cx);
                let view = ViewFrame::new("view")
                    .of_view(&focus)
                    .disabled(disabled)
                    .w(px(150.))
                    .h(px(100.))
                    .child(DataTable::new(&state).bordered(false));
                let content = div().w_full().h(px(400.)).child(view);
                scroll_area("area", &handle, content)
                    .w(px(200.))
                    .h(px(200.))
                    .into_any_element()
            }),
        );
        redraw(cx);
        redraw(cx);
        let wheel = |cx: &mut VisualTestContext, at| {
            cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
            cx.simulate_event(gpui::ScrollEvent {
                position: at,
                delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-20.))),
                ..Default::default()
            });
            redraw(cx);
        };
        let frame = bounds(cx, "view-frame");
        let top = bounds(cx, "long-row-0").origin.y;
        wheel(cx, centre(frame));
        let moved = top - bounds(cx, "long-row-0").origin.y;
        assert_eq!(
            moved == px(0.),
            disabled,
            "disabled {disabled}: the table by {moved}"
        );
        assert_eq!(parent.offset().y, px(0.), "disabled {disabled}: the area");
        wheel(cx, frame.bottom_left() + point(px(10.), px(40.)));
        assert!(parent.offset().y < px(0.), "disabled {disabled}: beside it");
    }
}

/// K776: a disabled `ViewFrame` given the area round it
/// (`ViewFrame::wheel_to`) passes the wheel turned over its table on to that
/// area, which moves by the wheel's step, 20 px here, while the table keeps
/// its place, as Qt's scroll area round a disabled view scrolls; without it
/// the area stays still (`a_wheel_over_a_disabled_table_scrolls_nothing`).
#[gpui::test]
fn a_wheel_over_a_disabled_table_scrolls_the_area_given(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let handle = gpui::ScrollHandle::new();
    let parent = handle.clone();
    let cx = window_with_preset_resolved(
        base,
        &r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("long", cx, |window, cx| {
                TableState::new(LongTable, window, cx)
            });
            let focus = gpui::Focusable::focus_handle(state.read(cx), cx);
            let view = ViewFrame::new("view")
                .of_view(&focus)
                .disabled(true)
                .wheel_to(&handle, gpui_base::ScrollbarAxis::Vertical, false)
                .w(px(150.))
                .h(px(100.))
                .child(DataTable::new(&state).bordered(false));
            let content = div().w_full().h(px(400.)).child(view);
            scroll_area("area", &handle, content)
                .w(px(200.))
                .h(px(200.))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let frame = bounds(cx, "view-frame");
    let top = bounds(cx, "long-row-0").origin.y;
    let at = centre(frame);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-20.))),
        ..Default::default()
    });
    redraw(cx);
    assert_eq!(parent.offset().y, px(-20.), "the area by the wheel's step");
    let row = bounds(cx, "long-row-0").origin.y;
    assert_eq!(
        top - row,
        px(20.),
        "the table moves with the area, not inside its frame"
    );
}

/// Review 37a B MINOR 3: the area given to a disabled `ViewFrame`
/// (`ViewFrame::wheel_to`) takes the wheel by gpui 0.3.0's `div.rs` axis
/// rules: a vertical-only area not restricted to its axis moves down by a
/// wheel turned only across, a restricted one does not; an area scrolling
/// both ways moves along the axis a diagonal wheel turned farther alone.
#[gpui::test]
fn the_area_given_takes_the_wheel_by_gpuis_axis_rules(base: &mut TestAppContext) {
    use gpui_base::ScrollbarAxis;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for (axis, restricted, delta, want) in [
        (ScrollbarAxis::Vertical, false, (-20., 0.), (0., -20.)),
        (ScrollbarAxis::Vertical, true, (-20., 0.), (0., 0.)),
        (ScrollbarAxis::Both, false, (-30., -5.), (-30., 0.)),
        (ScrollbarAxis::Both, false, (-5., -30.), (0., -30.)),
    ] {
        let handle = gpui::ScrollHandle::new();
        let (area, parent) = (handle.clone(), handle.clone());
        let cx = window_with_preset_resolved(
            base,
            &r,
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("long", cx, |window, cx| {
                    TableState::new(LongTable, window, cx)
                });
                let focus = gpui::Focusable::focus_handle(state.read(cx), cx);
                let view = ViewFrame::new("view")
                    .of_view(&focus)
                    .disabled(true)
                    .wheel_to(&area, axis, restricted)
                    .w(px(150.))
                    .h(px(100.))
                    .child(DataTable::new(&state).bordered(false));
                let content = div().w(px(400.)).h(px(400.)).child(view);
                scroll_area("area", &area, content)
                    .axis(axis)
                    .w(px(200.))
                    .h(px(200.))
                    .into_any_element()
            }),
        );
        redraw(cx);
        redraw(cx);
        let at = centre(bounds(cx, "view-frame"));
        cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(delta.0), px(delta.1))),
            ..Default::default()
        });
        redraw(cx);
        assert_eq!(
            parent.offset(),
            point(px(want.0), px(want.1)),
            "{axis:?}, restricted {restricted}, the wheel {delta:?}"
        );
    }
}

/// The gate of K470's stop (the gpui audit's row 13): where the theme states
/// no Qt item view (`list.interaction` `None`), a disabled `ViewFrame` leaves
/// the wheel to the kit's table, which scrolls as an enabled one does. The
/// frame's press under `None` is `view_frames.rs`'s
/// `without_qt_views_a_press_on_the_line_gives_no_focus`.
#[gpui::test]
fn without_qt_views_a_disabled_table_takes_the_wheel(base: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.list.interaction = None;
    let handle = gpui::ScrollHandle::new();
    let cx = window_with_preset_resolved(
        base,
        &r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("long", cx, |window, cx| {
                TableState::new(LongTable, window, cx)
            });
            let focus = gpui::Focusable::focus_handle(state.read(cx), cx);
            let view = ViewFrame::new("view")
                .of_view(&focus)
                .disabled(true)
                .w(px(150.))
                .h(px(100.))
                .child(DataTable::new(&state).bordered(false));
            let content = div().w_full().h(px(400.)).child(view);
            scroll_area("area", &handle, content)
                .w(px(200.))
                .h(px(200.))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let frame = bounds(cx, "view-frame");
    let top = bounds(cx, "long-row-0").origin.y;
    cx.simulate_mouse_move(centre(frame), None, gpui::Modifiers::default());
    cx.simulate_event(gpui::ScrollEvent {
        position: centre(frame),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-20.))),
        ..Default::default()
    });
    redraw(cx);
    assert!(
        bounds(cx, "long-row-0").origin.y < top,
        "the disabled table did not scroll"
    );
}

/// Rows of their own icons in kde-breeze: a disabled view's, one chosen,
/// and an enabled view's one disabled row; the icon lies
/// `list.icon_inset` from the row's side, mirrored right to left.
#[test]
fn rows_draw_their_icons_and_disabled_colours() {
    if no_gpu() {
        return;
    }
    for (context, want, ink) in schemes() {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let drawn = |rtl, pointer, view: bool| {
            pixels(
                &r,
                rtl,
                pointer,
                Box::new(move |_, _| {
                    let row = |id: &'static str, chosen| {
                        ListRow::new(id)
                            .icon(square(ink, ""))
                            .child("")
                            .selected(chosen)
                            .view_disabled(view)
                            .disabled(!view)
                    };
                    div()
                        .w(px(120.))
                        .h(px(100.))
                        .bg(gpui::rgb(want.ground))
                        .child(row("a", true))
                        .child(row("b", false))
                        .into_any_element()
                }),
            )
        };
        let view = drawn(false, None, true);
        assert!(seen(&view, want.selected) >= 1000, "the chosen row");
        assert!(seen(&view, want.icon) >= 150, "its icon");
        let count = seen(&drawn(false, Some([60., 10.]), true), want.selected_hover);
        assert!(count >= 1000, "pointed at: {count}");
        let alone = drawn(false, None, false);
        assert_eq!(seen(&alone, want.selected), 0, "a disabled row is chosen");
        // The icon's columns, from the row's side.
        let inset = r.list.icon_inset.expect("stated") as u32;
        let size = r.list.icon_size.expect("stated") as u32;
        for (rtl, first) in [(false, inset), (true, 120 - inset - size)] {
            let at = drawn(rtl, None, true);
            let columns: Vec<u32> = (0..120)
                .filter(|&x| (0..20).filter(|&y| at_is(&at, x, y, want.icon)).count() >= 10)
                .collect();
            let ends = (columns.first().copied(), columns.last().copied());
            assert_eq!(ends, (Some(first), Some(first + size - 1)), "rtl {rtl}");
        }
    }
}

/// K304 (M27): a disabled row of an enabled view draws its icon in Qt's
/// Disabled mode, K224's grey of each colour at half its alpha, over the
/// row's own ground, the view's Base (K275): the square in #232629 on
/// #ffffff is #929292, in #fcfcfc on #141618 #88898a, K304's farthest
/// colours of the disabled icon; the enabled row beside it keeps its ink.
#[test]
fn a_disabled_rows_icon_is_the_disabled_mode_over_its_ground() {
    if no_gpu() {
        return;
    }
    for (context, (ink, ink_hex), base, grey) in [
        (
            ThemeContext::light(),
            ("#232629", 0x232629),
            0xffffff,
            0x929292,
        ),
        (
            ThemeContext::dark(),
            ("#fcfcfc", 0xfcfcfc),
            0x141618,
            0x88898a,
        ),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let build: Build = Box::new(move |_, _| {
            let row = |id: &'static str, disabled| {
                ListRow::new(id)
                    .icon(square(ink, ""))
                    .child("")
                    .disabled(disabled)
            };
            div()
                .w(px(120.))
                .h(px(100.))
                .bg(gpui::rgb(base))
                .child(row("a", true))
                .child(row("b", false))
                .into_any_element()
        });
        let at = pixels(&r, false, None, build);
        let count = seen(&at, grey);
        assert!(
            count >= 150,
            "the disabled row's icon #{grey:06x}: {count} pixels"
        );
        let count = seen(&at, ink_hex);
        assert!(
            count >= 150,
            "the enabled row's icon #{ink_hex:06x}: {count} pixels"
        );
    }
}

/// K222: a disabled tab bar's tabs, the same under the pointer, the selected
/// one in the frame's line with its indicator, and every label.
#[test]
fn a_disabled_tab_bar_is_drawn_in_the_disabled_colours() {
    for (context, tab, selected, line, text) in [
        (
            ThemeContext::light(),
            0xbdbfc0,
            0xe3e5e7,
            0xd6d7d9,
            0xa0a1a3,
        ),
        (ThemeContext::dark(), 0x191c1e, 0x1f2124, 0x2d3033, 0x686a6c),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let look = TabLook::at(&r, native_theme::WidgetState::DISABLED).expect("a look");
        let indicator = look.indicator.expect("kde-breeze states the indicator");
        for (what, drawn, want) in [
            ("selected tab", look.active, selected),
            ("outline", look.border, line),
            ("indicator", indicator.color, selected),
            ("selected label", look.active_text, text),
            ("label", look.idle_text, text),
            ("label under the pointer", look.hover_text, text),
        ] {
            let c = drawn.to_rgb();
            let bytes = [c.r, c.g, c.b].map(|c| (c * 255.0).round() as u8);
            assert_close(bytes, want, what);
        }
        if no_gpu() {
            continue;
        }
        for pointer in [None, Some([110., 15.])] {
            let bar: Build = Box::new(|_, _| {
                TabBar::new("t")
                    .disabled(true)
                    .children([Tab::new(""), Tab::new("")])
                    .into_any_element()
            });
            let at = pixels(&r, false, pointer, bar);
            for (what, colour) in [("tab", tab), ("selected tab", selected)] {
                let count = seen(&at, colour);
                assert!(count >= 1000, "{what}, {pointer:?}: {count} pixels");
            }
        }
    }
}

/// A disabled tab bar selects no tab, scrolls by no wheel, is no Tab stop
/// and hands on a focus it has.
#[gpui::test]
fn a_disabled_tab_bar_is_inert(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let off = Rc::new(Cell::new(false));
    let hits: Rc<Cell<usize>> = Rc::default();
    let (told, count) = (off.clone(), hits.clone());
    let scroll = gpui::ScrollHandle::new();
    let (held, after) = (scroll.clone(), cx.update(|cx| cx.focus_handle()));
    let stop = after.clone().tab_stop(true);
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let count = count.clone();
            let bar = TabBar::new("t")
                .disabled(told.get())
                .track_scroll(&held)
                .children((0..8).map(|ix| Tab::new("x").debug_selector(move || format!("t{ix}"))))
                .on_click(move |_, _, _| count.set(count.get() + 1));
            div()
                .w(px(200.))
                .child(bar)
                .child(div().size(px(10.)).track_focus(&stop))
                .into_any_element()
        }),
    );
    redraw(cx);
    for disabled in [false, true] {
        hits.set(0);
        scroll.set_offset(point(px(0.), px(0.)));
        off.set(false);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        cx.update(|window, cx| {
            window.blur(cx);
            window.focus_next(cx);
        });
        redraw(cx);
        assert!(
            !cx.update(|window, _| after.is_focused(window)),
            "a tab has it"
        );
        off.set(disabled);
        cx.update(|window, _| window.refresh());
        for _ in 0..4 {
            redraw(cx);
            cx.run_until_parked();
        }
        let handed_on = cx.update(|window, _| after.is_focused(window));
        assert_eq!(handed_on, disabled, "the focus");
        let at = centre(bounds(cx, "t1"));
        cx.simulate_click(at, gpui::Modifiers::default());
        redraw(cx);
        assert_eq!(hits.get(), usize::from(!disabled), "a click");
        // Sideways: under `tab.interaction` `QTabBar` a touchpad's precise
        // scroll up or down does nothing, sideways it scrolls the strip
        // (kde-more.md K937).
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(-20.), px(0.))),
            ..Default::default()
        });
        redraw(cx);
        assert_eq!(scroll.offset().x == px(0.), disabled, "the wheel");
        cx.update(|window, cx| {
            window.blur(cx);
            window.focus_next(cx);
        });
        let first = cx.update(|window, _| after.is_focused(window));
        assert_eq!(first, disabled, "the first Tab stop");
    }
}

/// K222: the handle of a disabled view's scroll bar, lighter with the
/// pointer on the bar.
#[test]
fn a_disabled_scroll_bar_still_lightens_under_the_pointer() {
    if no_gpu() {
        return;
    }
    for (context, want, _) in schemes() {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let drawn = |pointer| {
            let handle = gpui::ScrollHandle::new();
            pixels(
                &r,
                false,
                pointer,
                Box::new(move |_, _| {
                    let content = div().w_full().h(px(400.));
                    let area = scroll_area("area", &handle, content).disabled(true);
                    div()
                        .w(px(120.))
                        .h(px(100.))
                        .bg(gpui::rgb(want.ground))
                        .child(area)
                        .into_any_element()
                }),
            )
        };
        let count = seen(&drawn(None), want.handle);
        assert!(count >= 60, "at rest: {count} pixels");
        let count = seen(&drawn(Some([109., 80.])), want.handle_hover);
        assert!(count >= 60, "under the pointer: {count} pixels");
    }
}

/// K223: a disabled expander's title and arrow.
#[test]
fn a_disabled_expander_asks_its_parts_with_disabled() {
    use crate::widgets::ExpanderLook;
    for (context, ground, text, arrow) in [
        (ThemeContext::light(), 0xffffff, 0xa0a1a3, 0xaaacad),
        (ThemeContext::dark(), 0x000000, 0x686a6c, 0x5d5f61),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let look = ExpanderLook::at(&r, native_theme::WidgetState::DISABLED).expect("a look");
        let bytes = |colour: Option<gpui::Hsla>| {
            let c = colour.expect("stated").to_rgb();
            [c.r, c.g, c.b].map(|c| (c * 255.0).round() as u8)
        };
        assert_close(bytes(look.text), text, "title");
        assert_close(bytes(look.arrow), arrow, "arrow");
        assert_close(
            bytes(look.arrow_hovered.or(look.arrow)),
            arrow,
            "arrow under the pointer",
        );
        if no_gpu() {
            continue;
        }
        // The arrow is the one thing drawn where no text is: on a disabled
        // one nothing is stronger than its colour.
        let far = |disabled| {
            let at = pixels(
                &r,
                false,
                None,
                Box::new(move |_, _| {
                    let expander = Expander::new("e")
                        .disabled(disabled)
                        .item(ExpanderItem::new(""));
                    div()
                        .h(px(120.))
                        .bg(gpui::rgb(ground))
                        .child(expander)
                        .into_any_element()
                }),
            );
            (0..160)
                .flat_map(|x| (0..100).map(move |y| (x, y)))
                .map(|(x, y)| at(x, y)[0].abs_diff(rgb(ground)[0]))
                .max()
                .expect("pixels")
        };
        let most = rgb(arrow)[0].abs_diff(rgb(ground)[0]);
        let (off, on) = (far(true), far(false));
        assert!(off > 10 && off <= most + 1, "disabled {off} of {most}");
        assert!(on > most + 10, "enabled {on}");
    }
}

/// A disabled sidebar, expander and scroll area take no press, no key and no
/// wheel, and Tab passes them by.
#[gpui::test]
fn disabled_views_are_inert(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let off = Rc::new(Cell::new(false));
    let told = off.clone();
    let hits: Rc<Cell<usize>> = Rc::default();
    let count = hits.clone();
    let handle = gpui::ScrollHandle::new();
    let scrolled = handle.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let off = told.get();
            let (clicked, toggled) = (count.clone(), count.clone());
            let content = div()
                .id("content")
                .w_full()
                .h(px(400.))
                .debug_selector(|| "content".into());
            div()
                .flex()
                .flex_col()
                .child(Sidebar::new("side").disabled(off).h(px(60.)).item(
                    SidebarItem::new("a").on_click(move |_, _, _| {
                        clicked.set(clicked.get() + 1);
                    }),
                ))
                .child(
                    Expander::new("e")
                        .disabled(off)
                        .item(ExpanderItem::new("t"))
                        .on_toggle(move |_, _, _, _| toggled.set(toggled.get() + 1)),
                )
                .child(
                    scroll_area("area", &handle, content)
                        .disabled(off)
                        .w(px(100.))
                        .h(px(100.)),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let wheel = |cx: &mut VisualTestContext, at| {
        cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-20.))),
            ..Default::default()
        });
        redraw(cx);
    };
    for disabled in [false, true, false] {
        off.set(disabled);
        hits.set(0);
        scrolled.set_offset(point(px(0.), px(-40.)));
        cx.update(|window, _| window.refresh());
        redraw(cx);
        redraw(cx);
        for part in ["native-sidebar-item-0", "e-header-0"] {
            let at = centre(bounds(cx, part));
            cx.simulate_click(at, gpui::Modifiers::default());
            redraw(cx);
        }
        assert_eq!(hits.get(), if disabled { 0 } else { 2 }, "{disabled}");
        let area = Bounds::new(
            bounds(cx, "content").origin + point(px(0.), px(40.)),
            gpui::size(px(100.), px(100.)),
        );
        let content = area.origin + point(px(30.), px(30.));
        let bar = centre(bounds(cx, "native-scroll-bar-vertical-track"));
        wheel(cx, content);
        wheel(cx, bar);
        let moved = scrolled.offset().y;
        assert_eq!(moved == px(-40.), disabled, "the wheel: {moved}");
        let end = bounds(cx, "native-scroll-bar-vertical-track").bottom_right();
        cx.simulate_click(end - point(px(3.), px(3.)), gpui::Modifiers::default());
        redraw(cx);
        assert_eq!(scrolled.offset().y == moved, disabled, "a press on the bar");
        cx.update(|window, cx| window.blur(cx));
        cx.update(|window, cx| window.focus_next(cx));
        let focused = cx.update(|window, cx| window.focused(cx).is_some());
        assert_eq!(focused, !disabled, "a Tab stop");
        redraw(cx);
    }
}

/// A press on a disabled sidebar, expander or framed view leaves the keyboard
/// focus where it is, in a field typed into before, and a popup open
/// elsewhere still sees the press outside it, which closes a menu.
#[gpui::test]
fn a_press_on_a_disabled_view_keeps_the_focus_and_reaches_a_popup(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let field = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let held = field.clone();
    // The view's own handle, which a press would focus.
    let view = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let outside: Rc<Cell<usize>> = Rc::default();
    let seen = outside.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let seen = seen.clone();
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("field")
                        .debug_selector(|| "field".into())
                        .track_focus(&held)
                        .size(px(40.)),
                )
                .child(
                    Sidebar::new("side")
                        .disabled(true)
                        .h(px(60.))
                        .item(SidebarItem::new("a")),
                )
                .child(
                    Expander::new("e")
                        .disabled(true)
                        .item(ExpanderItem::new("t")),
                )
                .child(
                    ViewFrame::new("v").disabled(true).size(px(60.)).child(
                        div()
                            .id("inside")
                            .debug_selector(|| "inside".into())
                            .size_full()
                            .track_focus(&view),
                    ),
                )
                .child(gpui::deferred(
                    div()
                        .id("popup")
                        .absolute()
                        .top(px(300.))
                        .size(px(20.))
                        .on_mouse_down_out(move |_, _, _| seen.set(seen.get() + 1)),
                ))
                .into_any_element()
        }),
    );
    redraw(cx);
    for part in ["native-sidebar-item-0", "e-header-0", "inside"] {
        cx.update(|window, cx| window.focus(&field, cx));
        redraw(cx);
        let before = outside.get();
        let at = centre(bounds(cx, part));
        cx.simulate_click(at, gpui::Modifiers::default());
        redraw(cx);
        let kept = cx.update(|window, _| field.is_focused(window));
        assert!(kept, "{part}: the field keeps the focus");
        assert_eq!(outside.get(), before + 1, "{part}: the popup saw the press");
    }
}

/// A view disabled while it has the focus hands it to the next Tab stop, or
/// with Shift held to the one before, past other disabled views whose
/// handles stay Tab stops; with no stop left it has none.
#[gpui::test]
fn a_disabled_view_hands_on_the_focus(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let handles: Vec<gpui::FocusHandle> =
        cx.update(|cx| (0..4).map(|_| cx.focus_handle().tab_stop(true)).collect());
    let off: Rc<Cell<[bool; 4]>> = Rc::default();
    let (told, held) = (off.clone(), handles.clone());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let views = held.iter().enumerate().map(|(ix, handle)| {
                ViewFrame::new(("v", ix))
                    .of_view(handle)
                    .disabled(told.get()[ix])
                    .size(px(40.))
                    .child(div().size_full().track_focus(handle))
            });
            div().flex().flex_col().children(views).into_any_element()
        }),
    );
    let focus = |cx: &mut VisualTestContext, ix: usize| {
        cx.update(|window, cx| window.focus(&handles[ix], cx));
        redraw(cx);
    };
    let set = |cx: &mut VisualTestContext, to: [bool; 4]| {
        off.set(to);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        cx.run_until_parked();
        redraw(cx);
        cx.update(|window, _| handles.iter().position(|handle| handle.is_focused(window)))
    };
    focus(cx, 1);
    assert_eq!(set(cx, [false, true, true, false]), Some(3));
    // Tab from the first view passes both.
    focus(cx, 0);
    cx.update(|window, cx| window.focus_next(cx));
    assert_eq!(set(cx, [false, true, true, false]), Some(3));
    // Shift and Tab from the last one too.
    cx.simulate_modifiers_change(gpui::Modifiers::shift());
    cx.update(|window, cx| window.focus_prev(cx));
    assert_eq!(set(cx, [false, true, true, false]), Some(0));
    cx.simulate_modifiers_change(gpui::Modifiers::default());
    assert_eq!(set(cx, [true; 4]), None);
    // Enabled again, a view keeps the focus it is given.
    assert_eq!(set(cx, [false; 4]), None);
    focus(cx, 2);
    assert_eq!(set(cx, [false; 4]), Some(2));
}

/// Without `list.interaction` (adwaita) a disabled view is the kit's, which
/// has no disabled state: it keeps the focus it has and stays a Tab stop.
#[gpui::test]
fn without_qtitemview_a_disabled_view_keeps_its_tab_stop(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert!(r.list.interaction.is_none(), "precondition");
    let handles: Vec<gpui::FocusHandle> =
        cx.update(|cx| (0..2).map(|_| cx.focus_handle().tab_stop(true)).collect());
    let held = handles.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let views = held.iter().enumerate().map(|(ix, handle)| {
                ViewFrame::new(("v", ix))
                    .of_view(handle)
                    .disabled(ix == 1)
                    .size(px(40.))
                    .child(div().size_full().track_focus(handle))
            });
            div().flex().flex_col().children(views).into_any_element()
        }),
    );
    redraw(cx);
    let at = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        redraw(cx);
        cx.update(|window, _| handles.iter().position(|handle| handle.is_focused(window)))
    };
    cx.update(|window, cx| window.focus(&handles[1], cx));
    assert_eq!(at(cx), Some(1), "the disabled view keeps the focus");
    cx.update(|window, cx| window.focus(&handles[0], cx));
    cx.update(|window, cx| window.focus_next(cx));
    assert_eq!(at(cx), Some(1), "Tab reaches it");
}

/// An icon's box is as large as [`Button::icon_sized`] says: under
/// material-3, which states no `button.icon` size, a button is wider by what
/// that passes gpui-component's 1 rem by, which it is laid at without it.
#[gpui::test]
fn an_icons_box_is_the_size_the_application_gives(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    let query = native_theme::ButtonQuery::default();
    let stated = r.button.icon(query).stated;
    assert!(
        !stated.contains(native_theme::IconStated::SIZE),
        "precondition"
    );
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            let button = |id: &'static str| Button::new(id).icon(square("#232629", ""));
            div()
                .flex()
                .items_start()
                .child(button("rem"))
                .child(button("same").icon_sized(px(16.)))
                .child(button("large").icon_sized(px(24.)))
                .into_any_element()
        }),
    );
    let rem = cx.update(|window, _| window.rem_size());
    assert_eq!(rem, px(16.), "precondition");
    let [rem, same, large] = ["rem", "same", "large"].map(|name| bounds(cx, name).size.width);
    assert_eq!(same, rem);
    assert_eq!(large, rem + px(8.));
}

/// An icon alone takes no least width, a label does: the frame's, and the
/// margin round it (kde-more.md K262: a box 84, its frame 82).
#[gpui::test]
fn an_icon_alone_takes_no_least_width(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let least = r.button.body(native_theme::ButtonQuery::default()).min_size[0]
        .expect("kde-breeze states a least width");
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            div()
                .flex()
                .items_start()
                .child(Button::new("icon").icon(square("#232629", "")))
                .child(Button::new("label").label("x"))
                .into_any_element()
        }),
    );
    let [icon, label] = ["icon", "label"].map(|name| bounds(cx, name).size);
    let margin = r.button.body(native_theme::ButtonQuery::default()).margin;
    assert_eq!(label.width, px(least + margin.left + margin.right));
    assert_eq!(label.width, px(84.), "K262");
    assert!(icon.width < px(least), "{icon:?}");
}
