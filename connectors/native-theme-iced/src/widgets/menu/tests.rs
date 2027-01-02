use iced::advanced::renderer::Headless as _;
use iced_core::Renderer as _;
use native_theme::{Preset, TextStyle, ThemeContext};

use super::*;
use crate::scale::with_scale;
use crate::toolkit::styles::composite_over;
use crate::widgets::baseline::line_top;
use crate::widgets::baseline::tests::{FIRA, Metrics, baseline_row, theme};
use crate::widgets::drop_down::tests::{framed, send, send_told};
use crate::widgets::text_field::tests::{self as shared, El, Swatch, TestResult, Window};

mod fades;
mod fading;
mod gtk;
mod keys;
mod linger;
mod lit;
mod margin;
mod over_list;
mod press;
mod shapes;
mod unroll;
mod winui;

const SIZE: Size = Size::new(500.0, 400.0);

/// kde-breeze, its menus there and gone at once ([`still`]).
pub(in crate::widgets::menu) fn kde() -> ResolvedTheme {
    still(shared::kde())
}

/// `r` whose menus come whole in the first frame and are gone with the one
/// that closes them, for the tests that ask for no frame.
fn still(mut r: ResolvedTheme) -> ResolvedTheme {
    let panel = native_theme::PartPatch::new().transition(None);
    let menu = native_theme::MenuRule::new().panel(panel);
    r.apply_patch(&native_theme::ThemePatch::new().menu(menu));
    r.menu.exit_transition = None;
    r
}

/// Every preset maps its menu, in light and dark (C10).
#[test]
fn every_preset_maps_its_menu() -> TestResult {
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&ctx);
            if let Err(error) = menu_look(&r) {
                return Err(format!("{preset:?}: {error:?}").into());
            }
            if let Err(error) = style(&r) {
                return Err(format!("{preset:?}: {error:?}").into());
            }
        }
    }
    Ok(())
}

/// A title's label, on a line of whole pixels, as the theme's stated
/// lines are, so the menus below it stand on whole pixels.
fn title(text: &str) -> El<'_> {
    iced_widget::text(text)
        .line_height(text::LineHeight::Absolute(Pixels(20.0)))
        .into()
}

/// A bar of a File menu of `entries` and a View menu of one row.
fn bar_of<'a>(
    r: &ResolvedTheme,
    entries: Vec<Entry<'a, (), iced::Renderer>>,
) -> Result<Window<'a>, Box<dyn std::error::Error>> {
    let view = vec![Entry::new(r, "Zoom").on_press_maybe(Some(()))];
    let element = bar(r, vec![(title("File"), entries), (title("View"), view)])?;
    Ok(Window::new(framed(element, None), SIZE)?)
}

/// The bar's titles.
fn titles(window: &Window<'_>) -> Vec<Rectangle> {
    Layout::new(&window.node)
        .children()
        .next()
        .and_then(|row| row.children().next())
        .and_then(|bar| bar.children().next())
        .map(|slice| slice.children().map(|title| title.bounds()).collect())
        .unwrap_or_default()
}

/// An open menu: its rows' box and each row.
struct Open {
    items: Rectangle,
    rows: Vec<Rectangle>,
}

/// The open menus, outermost first.
fn open(window: &mut Window<'_>) -> Vec<Open> {
    let viewport = Rectangle::with_size(window.size);
    let Some(mut overlay) = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    ) else {
        return Vec::new();
    };
    let node = overlay
        .as_overlay_mut()
        .layout(&window.renderer, window.size);
    let Some(menus) = Layout::new(&node).children().nth(2) else {
        return Vec::new();
    };
    menus
        .children()
        .filter_map(|menu| {
            let mut parts = menu.children();
            let slice = parts.next()?;
            let items = parts.next()?.bounds();
            Some(Open {
                items,
                rows: slice.children().map(|row| row.bounds()).collect(),
            })
        })
        .collect()
}

fn at(point: Point) -> mouse::Cursor {
    mouse::Cursor::Available(point)
}

/// The pointer moved to `point` and the window redrawn.
fn hover(window: &mut Window<'_>, point: Point) {
    let _ = send(
        window,
        Event::Mouse(mouse::Event::CursorMoved { position: point }),
        at(point),
    );
    let _ = send(
        window,
        Event::Window(window::Event::RedrawRequested(
            iced_core::time::Instant::now(),
        )),
        at(point),
    );
}

/// A click at `point`; how many messages it published.
fn click(window: &mut Window<'_>, point: Point) -> usize {
    hover(window, point);
    let (_, pressed) = send_told(
        window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(point),
    );
    let (_, released) = send_told(
        window,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        at(point),
    );
    pressed + released
}

/// The window drawn with its menus over it, the pointer at `cursor`, at
/// scale 1 over white.
fn shot(window: &mut Window<'_>, cursor: mouse::Cursor) -> Vec<u8> {
    let viewport = Rectangle::with_size(window.size);
    window.renderer.reset(viewport);
    let style = renderer::Style {
        text_color: Color::BLACK,
    };
    window.element.as_widget().draw(
        &window.tree,
        &mut window.renderer,
        &Theme::Light,
        &style,
        Layout::new(&window.node),
        cursor,
        &viewport,
    );
    if let Some(mut overlay) = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    ) {
        let node = overlay
            .as_overlay_mut()
            .layout(&window.renderer, window.size);
        window.renderer.with_layer(viewport, |renderer| {
            overlay
                .as_overlay()
                .draw(renderer, &Theme::Light, &style, Layout::new(&node), cursor);
        });
    }
    let physical = Size::new(window.size.width as u32, window.size.height as u32);
    window.renderer.screenshot(physical, 1.0, Color::WHITE)
}

fn rgb(color: Color) -> [u8; 3] {
    let [r, g, b, _] = color.into_rgba8();
    [r, g, b]
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 2)
}

fn file_rows(r: &ResolvedTheme) -> Vec<Entry<'static, (), iced::Renderer>> {
    vec![
        Entry::new(r, "Open").on_press_maybe(Some(())),
        Entry::new(r, "A much longer label").on_press_maybe(Some(())),
        separator(r),
        Entry::new(r, "Quit")
            .shortcut("Ctrl+Q")
            .on_press_maybe(Some(())),
        Entry::new(r, "Gone"),
    ]
}

/// File opened by a click on its title.
fn opened(r: &ResolvedTheme) -> Result<(Window<'static>, Vec<Rectangle>, Open), String> {
    let mut window = bar_of(r, file_rows(r)).map_err(|error| error.to_string())?;
    let titles = titles(&window);
    let file = *titles.first().ok_or("no title")?;
    let _ = click(&mut window, file.center());
    let mut menus = open(&mut window);
    if menus.len() != 1 {
        return Err(format!(
            "{} menus open; titles {titles:?}, node {:?}",
            menus.len(),
            window.node.bounds()
        ));
    }
    let menu = menus.remove(0);
    Ok((window, titles, menu))
}

/// A disabled row's icon is drawn in its grey at half its alpha: in dark,
/// one in the text's colour as measured of Breeze 6.8.4 (#8c8e8f on
/// #1c1f22, kde-more.md K224), a red one in its own colours in the red's
/// grey, 98, at half over the same panel; in light, the text's grey there,
/// 37, and the red's at half over the panel; an enabled row's stays red.
#[test]
fn a_disabled_rows_icon_is_its_grey_at_half() -> TestResult {
    let square = svg::Handle::from_memory(
        br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#d42235" d="M0 0h16v16H0z"/></svg>"##
            .as_slice(),
    );
    for (context, measured) in [
        (
            ThemeContext::dark(),
            Some([[0x8c, 0x8e, 0x8f], [0x3f, 0x41, 0x42]]),
        ),
        (ThemeContext::light(), None),
    ] {
        let r = still(native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context));
        let entries = vec![
            Entry::new(&r, "On")
                .icon(Icon::in_own_colors(square.clone()))
                .on_press_maybe(Some(())),
            Entry::new(&r, "Text").icon(Icon::in_text_color(square.clone())),
            Entry::new(&r, "Own").icon(Icon::in_own_colors(square.clone())),
        ];
        let mut window = bar_of(&r, entries)?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let menu = open(&mut window).into_iter().next().ok_or("not open")?;
        let shot = shot(&mut window, mouse::Cursor::Unavailable);
        let [on, text, own] = menu.rows.as_slice() else {
            return Err("not three rows".into());
        };
        // kde-breeze's icon starts 12 in from the row (K41): 20 is inside,
        // 8 the panel beside it.
        let pixel = |row: &Rectangle, x: u32| {
            window.pixel(&shot, 1.0, row.x as u32 + x, row.center_y() as u32)
        };
        let panel = pixel(text, 8).ok_or("no panel")?;
        let half = |grey: u8| panel.map(|under| u8::midpoint(under, grey));
        let [text_grey, own_grey] = measured.unwrap_or([half(37), half(98)]);
        for (row, want) in [(on, [0xd4, 0x22, 0x35]), (text, text_grey), (own, own_grey)] {
            let got = pixel(row, 20).ok_or("no pixel")?;
            assert!(near(got, want), "{got:02x?}, not {want:02x?}");
        }
    }
    Ok(())
}

/// A disabled row is dimmed once: under adwaita its label, its shortcut, its
/// check box and its icon, in the label's colour or in its own, are each an
/// enabled row's at `colors.disabled_opacity` over the panel, pixel for
/// pixel; under kde-breeze and material-3, whose disabled label has a colour
/// of its own, no opacity stands on top of it.
#[test]
fn a_disabled_row_is_dimmed_once() -> TestResult {
    let square = svg::Handle::from_memory(
        br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#d42235" d="M0 0h16v16H0z"/></svg>"##
            .as_slice(),
    );
    for (what, r, dim) in crate::widgets::list::tests::dimming() {
        let look = menu_look(&r)?;
        let Some(dim) = dim else {
            assert_eq!(look.dim.label, None, "{what}: the label");
            assert_eq!(look.shortcut_dim.label, None, "{what}: the shortcut");
            continue;
        };
        for icon in [
            Icon::in_own_colors(square.clone()),
            Icon::in_text_color(square.clone()),
        ] {
            let row = |on: bool| {
                Entry::new(&r, "Gone")
                    .shortcut("Ctrl+G")
                    .check(Some(CheckKind::Check(true)))
                    .icon(icon.clone())
                    .on_press_maybe(on.then_some(()))
            };
            // The first is lit as GTK's menu opens (GN-27).
            let mut window = bar_of(&r, vec![row(true), row(true), row(false)])?;
            let file = *titles(&window).first().ok_or("no title")?;
            let _ = click(&mut window, file.center());
            let menu = open(&mut window).into_iter().next().ok_or("not open")?;
            let shot = shot(&mut window, mouse::Cursor::Unavailable);
            let [_, on, off] = menu.rows.as_slice() else {
                return Err("not three rows".into());
            };
            let (width, height) = (on.width as u32, on.height as u32);
            let pixel = |row: &Rectangle, x: u32, y: u32| {
                window.pixel(&shot, 1.0, row.x as u32 + x, row.y as u32 + y)
            };
            let ground = pixel(on, 1, height / 2).ok_or("no ground")?;
            // Inside the row's padding: the panel's line and rounded corners
            // lie over the first row's own.
            let padding = r.menu.item(WidgetState::NONE).padding;
            let columns = padding.left as u32..width - padding.right as u32;
            let mut inked = 0;
            for (x, y) in (0..height).flat_map(|y| columns.clone().map(move |x| (x, y))) {
                let (on, off) = pixel(on, x, y).zip(pixel(off, x, y)).ok_or("no pixel")?;
                inked += usize::from(!near(on, ground));
                let [red, green, blue] = on;
                let want = shown(Color::from_rgb8(red, green, blue).scale_alpha(dim), ground);
                assert!(
                    near(off, want),
                    "{what}: {off:?} at {x}, {y}, not {on:?} at {dim} over {ground:?}"
                );
            }
            assert!(inked > 256, "{what}: {inked} pixels drawn");
        }
    }
    Ok(())
}

/// The panel starts at its title's foot and its left edge (spec I9): its
/// top padding and line lie between the title and the first row.
#[test]
fn panel_starts_under_its_title() -> TestResult {
    let r = kde();
    let look = menu_look(&r)?;
    let (_, titles, menu) = opened(&r)?;
    let file = titles.first().ok_or("no title")?;
    assert_eq!(menu.items.x, file.x, "the panel's left edge");
    assert_eq!(
        menu.items.y - look.vertical[0],
        file.y + file.height,
        "the panel's top"
    );
    Ok(())
}

/// Every row is as wide as the widest, which holds its label at
/// kde-breeze's 16 (`label_inset`), its trailing padding 27 and the
/// panel's padding and line, 4, at each side; the highlight of each lies
/// 4 in from the panel's edges (K88).
#[test]
fn panel_as_wide_as_its_widest_row_and_every_highlight_too() -> TestResult {
    let r = kde();
    let look = menu_look(&r)?;
    let (mut window, _, menu) = opened(&r)?;
    assert_eq!(look.inset, [4.0, 4.0], "kde-breeze's panel inset");
    let natural = |text: &str| {
        natural_width(&look.label.paragraph(&window.renderer, text), 1.0).ok_or("no width")
    };
    let long = natural("A much longer label")? + 30.0;
    let shortcut = natural("Quit")? + 46.0;
    let keys = advance(&look.shortcut.paragraph(&window.renderer, "Ctrl+Q")).ok_or("no advance")?;
    assert_eq!(
        menu.items.width,
        8.0 + long.max(shortcut) + (keys as f32 / 64.0).round(),
        "the menu's width (K897)"
    );
    for row in &menu.rows {
        assert_eq!(row.width, menu.items.width, "{row:?}");
    }
    let hover_fill =
        crate::state_fill_of(&r.menu.item(WidgetState::HOVER), "fill")?.ok_or("no hover fill")?;
    let panel = crate::fill_of(&r.menu.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?;
    let lit = rgb(composite_over(hover_fill, panel));
    for row in [0, 1] {
        let bounds = *menu.rows.get(row).ok_or("no row")?;
        let point = Point::new(bounds.x + 20.0, bounds.center_y());
        hover(&mut window, point);
        let shot = shot(&mut window, at(point));
        let y = bounds.center_y() as u32;
        let inside = window
            .pixel(&shot, 1.0, (bounds.x + 4.0 + 3.0) as u32, y)
            .ok_or("no pixel")?;
        let right = window
            .pixel(&shot, 1.0, (bounds.x + bounds.width - 4.0 - 3.0) as u32, y)
            .ok_or("no pixel")?;
        let outside = window
            .pixel(&shot, 1.0, (bounds.x + 2.0) as u32, y)
            .ok_or("no pixel")?;
        assert!(near(inside, lit), "row {row}: {inside:?} not {lit:?}");
        assert!(near(right, lit), "row {row}: {right:?} not {lit:?}");
        assert!(near(outside, rgb(panel)), "row {row}: {outside:?} at 2");
    }
    Ok(())
}

/// A menu is as wide as `menu.width_columns`' rule makes it (kde-more.md
/// K897 to K903, probe Q40's menus in Noto Sans at 10 pt): the widest row by
/// its own sum, the widest shortcut beside every row, 22 where any row has
/// an icon and 22 where any is checkable, nothing for a separator or a
/// submenu. Skipped where the face is not static Noto Sans Regular.
#[test]
fn a_menu_is_as_wide_as_width_columns_rule_makes_it() -> TestResult {
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let r = kde();
    let row = |label: &str| Entry::new(&r, label).on_press_maybe(Some(()));
    let saved = || {
        vec![
            row("Save as"),
            row("Open").shortcut("Ctrl+O"),
            separator(&r),
        ]
    };
    let square = svg::Handle::from_memory(
        br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#d42235" d="M0 0h16v16H0z"/></svg>"##
            .as_slice(),
    );
    let iconed = || row("i").icon(Icon::in_text_color(square.clone()));
    let width = |rows| -> Result<f32, Box<dyn std::error::Error>> {
        let mut window = bar_of(&r, rows)?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        Ok(open(&mut window).first().ok_or("no menu")?.items.width)
    };
    // K901: one row "i", the narrowest read; K902: B("Save as") 46,
    // B("Open") 34, K 39.
    assert_eq!(width(vec![row("i")])?, 42.0);
    assert_eq!(width(vec![row("Save as")])?, 84.0);
    assert_eq!(width(saved())?, 127.0);
    // K903, s02: 8 + (100 + 46) + 39.
    assert_eq!(width(vec![row("Open document").shortcut("Ctrl+O")])?, 193.0);
    // K900: the rooms of an icon, of a check, of both, and a submenu's none.
    let mut with_icon = saved();
    with_icon.push(iconed());
    assert_eq!(width(with_icon)?, 149.0);
    let mut checkable = saved();
    checkable.push(row("i").check(Some(CheckKind::Check(false))));
    assert_eq!(width(checkable)?, 149.0);
    let mut both = saved();
    both.push(iconed());
    both.push(row("i").check(Some(CheckKind::Radio(true))));
    assert_eq!(width(both)?, 171.0);
    let mut more = saved();
    more.push(Entry::new(&r, "i").submenu(vec![row("i")]));
    assert_eq!(width(more)?, 127.0);
    Ok(())
}

/// kde-breeze's separator takes five pixels, its 1 px line in
/// `menu.separator`'s fill 2 below its top, from 8 in from the panel's edge
/// (4 inset and the margin's 4) to 8 in from the other (K86, K87).
#[test]
fn separator_takes_five_with_the_line_inset_eight() -> TestResult {
    let r = kde();
    let (mut window, _, menu) = opened(&r)?;
    let row = *menu.rows.get(2).ok_or("no separator")?;
    assert_eq!(row.height, 5.0, "the separator's room");
    let fill = crate::fill_of(&r.menu.separator(WidgetState::NONE), "fill")?.ok_or("no fill")?;
    let panel = crate::fill_of(&r.menu.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?;
    let shot = shot(&mut window, mouse::Cursor::Unavailable);
    // One row of the line's colour, 2 below the separator's top.
    let line = rgb(composite_over(fill, panel));
    let column = (row.x + 8.0) as u32;
    let lined: Vec<u32> = (row.y.floor() as u32..(row.y + row.height).ceil() as u32)
        .filter(|&y| {
            window
                .pixel(&shot, 1.0, column, y)
                .is_some_and(|pixel| near(pixel, line))
        })
        .collect();
    let [y] = lined[..] else {
        return Err(format!("the line's rows: {lined:?} in {row:?}").into());
    };
    assert_eq!(y as f32, row.y + 2.0, "the line's row");
    let pixel = |x: f32| window.pixel(&shot, 1.0, x as u32, y).ok_or("no pixel");
    assert!(near(pixel(row.x + 7.0)?, rgb(panel)));
    assert!(near(
        pixel(row.x + row.width - 9.0)?,
        rgb(composite_over(fill, panel))
    ));
    assert!(near(pixel(row.x + row.width - 8.0)?, rgb(panel)));
    Ok(())
}

/// kde-breeze's columns: the label at 16 in a menu with no icon or check
/// (`label_inset`), the box at 6 and every label 19 further, 35, in a menu
/// with one (K40, K41); the submenu arrow centred in the column 4 to 24
/// from the trailing edge (K43).
#[test]
fn indicator_column_moves_every_row() -> TestResult {
    let r = kde();
    let look = menu_look(&r)?;
    let renderer = crate::widgets::text_field::tests::renderer()?;
    let plain = look.columns(&renderer, false, false);
    assert_eq!(plain.text, 16.0);
    let checked = look.columns(&renderer, false, true);
    assert_eq!((checked.indicator, checked.text), (6.0, 35.0));
    assert_eq!(look.arrow_column, Some([4.0, 20.0]));
    assert_eq!(look.arrow_room(&renderer, true), 0.0, "over the padding");
    Ok(())
}

/// The rows round one `iced_aw` cut to a slice begin where it ends: the
/// pointer on the next row is on no part of the cut one, which is at rest.
#[test]
fn a_cut_row_gives_way_to_the_next() -> TestResult {
    let shared = Shared {
        texts: Vec::new(),
        icons: false,
        checks: false,
        submenus: true,
        width: None,
        heights: vec![20.0; 3],
        last: None,
        shift: None,
        depth: 0,
        opener: None,
        pad: [0.0; 2],
        lead: 0.0,
        spots: None,
    };
    let entry: EntryWidget<()> = EntryWidget {
        index: 1,
        lead: 0.0,
        id: None,
        drawn: Drawn::Separator,
        look: Rc::new(menu_look(&kde())?),
        shared: Rc::new(RefCell::new(shared)),
    };
    let cut = Rectangle::new(Point::ORIGIN, Size::new(80.0, 8.0));
    let elsewhere = |y| entry.elsewhere(cut, at(Point::new(40.0, y)));
    assert_eq!([4.0, 10.0, 27.0].map(elsewhere), [false, true, true]);
    Ok(())
}

/// A submenu opens where kde-breeze places it in the session the reader
/// read (`submenu_offset`, K84, K85; probe Q3): under KWin Wayland, and
/// where no session was read, over its parent by 4 with its panel's top
/// level with the row that opened it (K481, K482); on X11 over its parent
/// by 5 with its panel's top 4 above that row, its first row level with it
/// (K483).
#[test]
fn submenu_opens_where_the_session_places_it() -> TestResult {
    for (x11, over, up) in [
        (None, 4.0, 0.0),
        (Some(false), 4.0, 0.0),
        (Some(true), 5.0, 4.0),
    ] {
        let mut system = native_theme::SystemOverrides::default();
        system.kde_x11_session = x11;
        let r = still(
            native_theme::Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(system)
                .resolve(&ThemeContext::light()),
        );
        let look = menu_look(&r)?;
        let entries = vec![
            Entry::new(&r, "Open").on_press_maybe(Some(())),
            Entry::new(&r, "Recent").submenu(vec![
                Entry::new(&r, "one").on_press_maybe(Some(())),
                Entry::new(&r, "two").on_press_maybe(Some(())),
            ]),
        ];
        let mut window = bar_of(&r, entries)?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let parent = open(&mut window).into_iter().next().ok_or("not open")?;
        let recent = *parent.rows.get(1).ok_or("no row")?;
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
        let _ = click(&mut window, recent.center());
        let menus = open(&mut window);
        let sub = menus.get(1).ok_or("the submenu is not open")?;
        let what = format!("{x11:?}");
        assert_eq!(
            sub.items.x,
            parent.items.x + parent.items.width - over,
            "{what}"
        );
        // The first row ends below the panel's top by the panel's padding
        // and line, 4, and its text's row (K181: its line 18 high).
        let first = *sub.rows.first().ok_or("no row")?;
        let lead = look.vertical[0];
        assert_eq!(
            first.y + first.height,
            recent.y - up + lead + look.row_height(18.0),
            "{what}: the first row {first:?}"
        );
    }
    Ok(())
}

/// The pointer resting on a submenu row: the submenu opens at the first
/// redraw `timings.menu_hover_open_ms` after the redraw that found it
/// there, kde-breeze's 150 (K83), not at 100; meanwhile the row is drawn
/// hovered. A theme stating no wait opens it at once.
#[test]
fn submenu_waits_the_stated_delay() -> TestResult {
    use std::time::Duration;
    for (preset, wait) in [(Preset::KdeBreeze, Some(150)), (Preset::Adwaita, None)] {
        let mut r = still(native_theme::Theme::preset(preset).resolve(&ThemeContext::light()));
        r.timings.menu_hover_open_ms = r.timings.menu_hover_open_ms.and(wait);
        assert_eq!(r.timings.menu_hover_open_ms, wait, "{preset:?}");
        if wait.is_none() {
            // GTK's own opens at a press (GN-27).
            r.menu.interaction = None;
        }
        let entries = vec![
            Entry::new(&r, "Open").on_press_maybe(Some(())),
            Entry::new(&r, "Recent").submenu(vec![Entry::new(&r, "one").on_press_maybe(Some(()))]),
        ];
        let mut window = bar_of(&r, entries)?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
        let parent = open(&mut window).into_iter().next().ok_or("not open")?;
        let recent = *parent.rows.get(1).ok_or("no row")?;
        let point = recent.center();
        let _ = send(
            &mut window,
            Event::Mouse(mouse::Event::CursorMoved { position: point }),
            at(point),
        );
        let start = iced_core::time::Instant::now();
        let redraw = |window: &mut Window<'_>, after: u64| {
            let _ = send(
                window,
                Event::Window(window::Event::RedrawRequested(
                    start + Duration::from_millis(after),
                )),
                at(point),
            );
            open(window).len()
        };
        match wait {
            Some(wait) => {
                assert_eq!(redraw(&mut window, 0), 1, "{preset:?} at once");
                assert_eq!(redraw(&mut window, 100), 1, "{preset:?} after 100 ms");
                let hovered = crate::state_fill_of(&r.menu.item(WidgetState::HOVER), "fill")?
                    .ok_or("no hover fill")?;
                let panel =
                    crate::fill_of(&r.menu.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?;
                let shot = shot(&mut window, at(point));
                let pixel = window
                    .pixel(
                        &shot,
                        1.0,
                        (recent.x + 8.0) as u32,
                        recent.center_y() as u32,
                    )
                    .ok_or("no pixel")?;
                assert!(
                    near(pixel, rgb(composite_over(hovered, panel))),
                    "{pixel:?}"
                );
                assert_eq!(
                    redraw(&mut window, u64::from(wait)),
                    2,
                    "{preset:?} at {wait}"
                );
            }
            None => assert_eq!(redraw(&mut window, 0), 2, "{preset:?} at once"),
        }
    }
    Ok(())
}

/// A File menu of `r` with Recent's submenu of six rows open: Recent, the
/// rows Quit and Old below it, Old with a submenu of two.
struct Branch {
    window: Window<'static>,
    start: iced_core::time::Instant,
    recent: Rectangle,
    quit: Rectangle,
    old: Rectangle,
    submenu: Rectangle,
}

impl Branch {
    fn new(r: &ResolvedTheme) -> Result<Self, Box<dyn std::error::Error>> {
        let sub = |count: usize| {
            (0..count)
                .map(|i| Entry::new(r, &format!("Entry {i}")).on_press_maybe(Some(())))
                .collect()
        };
        let mut window = bar_of(
            r,
            vec![
                Entry::new(r, "Recent").submenu(sub(6)),
                Entry::new(r, "Quit").on_press_maybe(Some(())),
                Entry::new(r, "Old").submenu(sub(2)),
            ],
        )?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
        let parent = open(&mut window).into_iter().next().ok_or("not open")?;
        let &[recent, quit, old] = parent.rows.as_slice() else {
            return Err("no rows".into());
        };
        let _ = click(&mut window, recent.center());
        hover(&mut window, recent.center());
        let _ = shot(&mut window, at(recent.center()));
        let submenu = open(&mut window).get(1).ok_or("no submenu")?.items;
        Ok(Self {
            window,
            start: iced_core::time::Instant::now(),
            recent,
            quit,
            old,
            submenu,
        })
    }

    /// The pointer moved to `point` with no redraw.
    fn go(&mut self, point: Point) {
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: point });
        let _ = send(&mut self.window, moved, at(point));
    }

    /// The window redrawn and drawn `after` ms with the pointer at `point`:
    /// how many rows each open menu has, and whether Recent, Quit and Old
    /// are highlighted.
    fn frame(
        &mut self,
        r: &ResolvedTheme,
        after: u64,
        point: Point,
    ) -> Result<(Vec<usize>, [bool; 3]), Box<dyn std::error::Error>> {
        self.frame_at(r, after, at(point))
    }

    /// [`Self::frame`] with the pointer at `cursor`.
    fn frame_at(
        &mut self,
        r: &ResolvedTheme,
        after: u64,
        cursor: mouse::Cursor,
    ) -> Result<(Vec<usize>, [bool; 3]), Box<dyn std::error::Error>> {
        let now = self.start + std::time::Duration::from_millis(after);
        let redraw = Event::Window(window::Event::RedrawRequested(now));
        let _ = send(&mut self.window, redraw, cursor);
        let hover = crate::state_fill_of(&r.menu.item(WidgetState::HOVER), "fill")?
            .ok_or("no hover fill")?;
        let panel = crate::fill_of(&r.menu.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?;
        let pixels = shot(&mut self.window, cursor);
        let lit = [self.recent, self.quit, self.old].map(|row| {
            let (x, y) = ((row.x + 8.0) as u32, row.center_y() as u32);
            self.window
                .pixel(&pixels, 1.0, x, y)
                .is_some_and(|pixel| near(pixel, rgb(composite_over(hover, panel))))
        });
        let rows = open(&mut self.window)
            .iter()
            .map(|m| m.rows.len())
            .collect();
        Ok((rows, lit))
    }
}

/// An open submenu whose row the pointer left for another row of the menu
/// stays for `timings.menu_hover_close_ms`, kde-breeze's 300, counted from
/// the first redraw without it, through the rows between and in the
/// triangle towards the submenu that `iced_aw` would keep it open in; its
/// row is at rest meanwhile, the row under the pointer the one highlighted.
/// The pointer back on the row, or in the submenu, whose row is then
/// highlighted again, keeps it. Unstated, it closes at the first redraw.
#[test]
fn a_left_submenu_stays_the_stated_time() -> TestResult {
    let mut r = kde();
    assert_eq!(r.timings.menu_hover_close_ms, Some(300));
    let trailing = |row: Rectangle| Point::new(row.x + row.width - 10.0, row.center_y());
    let mut menu = Branch::new(&r)?;
    let (recent, quit) = (menu.recent, trailing(menu.quit));
    assert_eq!(
        menu.frame(&r, 0, recent.center())?,
        (vec![3, 6], [true, false, false])
    );
    menu.go(quit);
    for after in [1_000, 1_290] {
        assert_eq!(
            menu.frame(&r, after, quit)?,
            (vec![3, 6], [false, true, false]),
            "{after}"
        );
    }
    let _ = menu.frame(&r, 1_310, quit)?;
    assert_eq!(
        menu.frame(&r, 1_311, quit)?,
        (vec![3], [false, true, false])
    );

    let mut menu = Branch::new(&r)?;
    menu.go(quit);
    let _ = menu.frame(&r, 0, quit)?;
    let inside = menu.submenu.center();
    menu.go(inside);
    for after in [200, 600] {
        assert_eq!(
            menu.frame(&r, after, inside)?,
            (vec![3, 6], [true, false, false]),
            "in the submenu at {after}"
        );
    }
    menu.go(quit);
    let _ = menu.frame(&r, 1_000, quit)?;
    menu.go(recent.center());
    for after in [1_200, 1_600] {
        assert_eq!(
            menu.frame(&r, after, recent.center())?,
            (vec![3, 6], [true, false, false]),
            "back at {after}"
        );
    }

    r.timings.menu_hover_close_ms = None;
    let mut menu = Branch::new(&r)?;
    let quit = Point::new(menu.quit.x + 8.0, menu.quit.center_y());
    menu.go(quit);
    let _ = menu.frame(&r, 0, quit)?;
    assert_eq!(menu.frame(&r, 1, quit)?, (vec![3], [false, true, false]));
    Ok(())
}

/// When the overlay asks to be drawn again after `event` with the pointer at
/// `cursor`.
fn wakes(window: &mut Window<'_>, event: &Event, cursor: mouse::Cursor) -> window::RedrawRequest {
    let viewport = Rectangle::with_size(window.size);
    let mut messages: Vec<()> = Vec::new();
    let mut shell = Shell::new(&mut messages);
    if let Some(mut overlay) = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    ) {
        let node = overlay
            .as_overlay_mut()
            .layout(&window.renderer, window.size);
        overlay.as_overlay_mut().update(
            event,
            Layout::new(&node),
            cursor,
            &window.renderer,
            &mut iced_core::clipboard::Null,
            &mut shell,
        );
    }
    shell.redraw_request()
}

/// The time of a left submenu runs out wherever the pointer went (all
/// lanes): out of the window, into the triangle and the 50 pixels round the
/// submenu in which `iced_aw` keeps it, further off than both, on the
/// panel's margin and on a separator; from another row of the menu, from
/// the submenu's own row and from the submenu itself. Its row is at rest
/// meanwhile, and no other is highlighted. The menu itself stays, as Qt's
/// does.
#[test]
fn a_left_submenu_s_time_runs_out_everywhere() -> TestResult {
    let r = kde();
    let none = [false; 3];
    let probe = Branch::new(&r)?;
    let (recent, submenu) = (probe.recent, probe.submenu);
    let trailing = Point::new(recent.x + recent.width - 10.0, probe.quit.center_y());
    let near = Point::new(submenu.x + submenu.width + 20.0, submenu.center_y());
    let triangle = Point::new(submenu.x - 3.0, submenu.y + submenu.height - 20.0);
    assert!(triangle.y > probe.old.y + probe.old.height + 10.0);
    let far = Point::new(SIZE.width - 2.0, SIZE.height - 2.0);
    let gone = Event::Mouse(mouse::Event::CursorLeft);
    let moved = |position| Event::Mouse(mouse::Event::CursorMoved { position });
    let away = mouse::Cursor::Unavailable;
    let places = [
        ("out of the window", gone, away),
        ("near the submenu", moved(near), at(near)),
        ("in the triangle", moved(triangle), at(triangle)),
        ("further off", moved(far), at(far)),
    ];
    for (what, event, cursor) in places {
        for from in [trailing, recent.center(), submenu.center()] {
            let what = format!("{what} from {from:?}");
            let mut menu = Branch::new(&r)?;
            menu.go(from);
            let _ = menu.frame(&r, 0, from)?;
            let _ = send(&mut menu.window, event.clone(), cursor);
            for after in [10, 290] {
                assert_eq!(
                    menu.frame_at(&r, after, cursor)?,
                    (vec![3, 6], none),
                    "{what} at {after}"
                );
            }
            let _ = menu.frame_at(&r, 311, cursor)?;
            assert_eq!(menu.frame_at(&r, 312, cursor)?, (vec![3], none), "{what}");
        }
    }
    Ok(())
}

/// On the panel's margin above the first row and on a separator, the pointer
/// standing still there, the submenu's row is at rest, none is highlighted,
/// and the submenu closes when its time is due, for which the menu asks to
/// be drawn again.
#[test]
fn a_still_pointer_on_no_row_closes_the_submenu() -> TestResult {
    let r = kde();
    let entries = || {
        vec![
            Entry::new(&r, "Recent").submenu(vec![Entry::new(&r, "one").on_press_maybe(Some(()))]),
            separator(&r),
            Entry::new(&r, "Quit").on_press_maybe(Some(())),
        ]
    };
    for margin in [true, false] {
        let mut window = bar_of(&r, entries())?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
        let parent = open(&mut window).into_iter().next().ok_or("not open")?;
        let &[recent, line, quit] = parent.rows.as_slice() else {
            return Err("no rows".into());
        };
        let _ = click(&mut window, recent.center());
        hover(&mut window, recent.center());
        let _ = shot(&mut window, at(recent.center()));
        assert_eq!(open(&mut window).len(), 2);
        let point = if margin {
            Point::new(recent.x + 10.0, parent.items.y - 2.0)
        } else {
            line.center()
        };
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: point });
        let _ = send(&mut window, moved, at(point));
        let start = iced_core::time::Instant::now();
        let redraw = |ms| {
            let now = start + Duration::from_millis(ms);
            Event::Window(window::Event::RedrawRequested(now))
        };
        let due = start + Duration::from_millis(300);
        for ms in [0, 200] {
            assert_eq!(
                wakes(&mut window, &redraw(ms), at(point)),
                window::RedrawRequest::At(due),
                "margin: {margin}"
            );
        }
        let pixels = shot(&mut window, at(point));
        let rest = window.pixel(&pixels, 1.0, (quit.x + 8.0) as u32, quit.center_y() as u32);
        let own = window.pixel(
            &pixels,
            1.0,
            (recent.x + 8.0) as u32,
            recent.center_y() as u32,
        );
        assert!(own.is_some() && own == rest, "{own:?}, at rest {rest:?}");
        let _ = wakes(&mut window, &redraw(300), at(point));
        assert_eq!(open(&mut window).len(), 1, "margin: {margin}");
    }
    Ok(())
}

/// Another title of the bar opens its menu at once, also while a submenu
/// waits to close.
#[test]
fn another_title_opens_while_a_submenu_waits() -> TestResult {
    let r = kde();
    let mut menu = Branch::new(&r)?;
    let quit = menu.quit.center();
    menu.go(quit);
    let _ = menu.frame(&r, 0, quit)?;
    let view = *titles(&menu.window).get(1).ok_or("no title")?;
    menu.go(view.center());
    assert_eq!(menu.frame(&r, 20, view.center())?.0, [1]);
    Ok(())
}

/// Another row with a submenu, the pointer on it, opens that one in place
/// of the open one `timings.menu_hover_open_ms` later, before the close
/// time has passed; a click on a row without one acts at once.
#[test]
fn a_row_acts_while_another_submenu_stays() -> TestResult {
    let r = kde();
    let trailing = |row: Rectangle| Point::new(row.x + row.width - 10.0, row.center_y());
    let mut menu = Branch::new(&r)?;
    let old = trailing(menu.old);
    menu.go(old);
    for after in [0, 140] {
        assert_eq!(
            menu.frame(&r, after, old)?,
            (vec![3, 6], [false, false, true]),
            "{after}"
        );
    }
    let _ = menu.frame(&r, 150, old)?;
    assert_eq!(
        menu.frame(&r, 151, old)?,
        (vec![3, 2], [false, false, true])
    );

    let mut menu = Branch::new(&r)?;
    let quit = trailing(menu.quit);
    menu.go(quit);
    let _ = menu.frame(&r, 0, quit)?;
    let _ = menu.frame(&r, 100, quit)?;
    let button = mouse::Button::Left;
    let mut published = 0;
    for event in [
        mouse::Event::ButtonPressed(button),
        mouse::Event::ButtonReleased(button),
    ] {
        published += send_told(&mut menu.window, Event::Mouse(event), at(quit)).1;
    }
    assert_eq!(published, 1);
    assert_eq!(open(&mut menu.window).len(), 0, "closed by the click");

    // Pressed on Recent, dragged to Quit and released there: Quit acts.
    let mut menu = Branch::new(&r)?;
    let recent = menu.recent.center();
    let _ = send(
        &mut menu.window,
        Event::Mouse(mouse::Event::ButtonPressed(button)),
        at(recent),
    );
    menu.go(quit);
    let _ = menu.frame(&r, 0, quit)?;
    let released = Event::Mouse(mouse::Event::ButtonReleased(button));
    assert_eq!(send_told(&mut menu.window, released, at(quit)).1, 1);
    Ok(())
}

/// The row under the pointer is drawn pressed while the button is down
/// (as `QMenu` was read to draw its current row, whichever the press went
/// down on; not measured: the `(KDE K243)` entry of claims read in
/// Qt's code), from the press on and no longer than to the release:
/// a row pressed while another's submenu waits to close, a row the pointer
/// was dragged to and a row that opens a submenu, whose arrow kde-breeze
/// states a colour for (K43).
#[test]
fn the_row_under_a_held_button_is_drawn_pressed() -> TestResult {
    let r = kde();
    let panel = rgb(crate::fill_of(&r.menu.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?);
    let ink = |window: &mut Window<'_>, row: Rectangle, point: Point, state: WidgetState| {
        let fill = crate::state_fill_of(&r.menu.item(state), "fill")?.ok_or("no fill")?;
        let fill = shown(fill, panel);
        let shot = shot(window, at(point));
        let label = Rectangle {
            x: row.x + 20.0,
            y: row.center_y() - 6.0,
            width: 24.0,
            height: 12.0,
        };
        let got = farthest(window, &shot, label, fill).ok_or("no label")?;
        let want = text_color_of(&r.menu.item_label(state)).ok_or("no colour")?;
        Ok::<_, Box<dyn std::error::Error>>(inked(got, fill, shown(want, fill)))
    };
    let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));

    let mut menu = Branch::new(&r)?;
    let (recent, quit, old) = (menu.recent, menu.quit, menu.old);
    menu.go(quit.center());
    assert_eq!(menu.frame(&r, 0, quit.center())?.0, vec![3, 6]);
    assert!(
        ink(&mut menu.window, quit, quit.center(), WidgetState::HOVER)?,
        "hovered"
    );
    assert_eq!(
        wakes(&mut menu.window, &down, at(quit.center())),
        window::RedrawRequest::NextFrame,
        "drawn anew at the press"
    );
    assert_eq!(open(&mut menu.window).len(), 2, "the submenu still waits");
    assert!(
        ink(&mut menu.window, quit, quit.center(), WidgetState::PRESSED)?,
        "pressed while the submenu waits"
    );

    for (from, to, what) in [
        (quit, quit, "the row itself"),
        (quit, old, "dragged to a submenu's row"),
        (recent, recent, "an open submenu's row"),
        (recent, quit, "dragged off an open submenu's row"),
    ] {
        let mut menu = Branch::new(&r)?;
        menu.go(from.center());
        let _ = menu.frame(&r, 0, from.center())?;
        let _ = send(&mut menu.window, down.clone(), at(from.center()));
        menu.go(to.center());
        assert!(
            ink(&mut menu.window, to, to.center(), WidgetState::PRESSED)?,
            "{what}"
        );
    }

    let mut menu = Branch::new(&r)?;
    let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = send(&mut menu.window, down, at(recent.center()));
    assert_eq!(
        wakes(&mut menu.window, &up, at(recent.center())),
        window::RedrawRequest::NextFrame,
        "drawn anew at the release"
    );
    assert!(
        ink(
            &mut menu.window,
            recent,
            recent.center(),
            WidgetState::HOVER
        )?,
        "hovered after the release"
    );
    Ok(())
}

/// Each title of a disabled bar is the theme's answer with `DISABLED`
/// (kde-breeze, K222), under the pointer too, its bar `menu_bar.bar`'s; a
/// click opens nothing, and its menus lie where the enabled bar's do.
#[test]
fn a_disabled_bar_asks_every_title_so() -> TestResult {
    use crate::widgets::drop_down::tests::{near as close, over};
    use crate::widgets::text_field::tests::Swatch;
    let mut r = kde();
    let b = &r.menu_bar;
    let disabled = WidgetState::DISABLED;
    let bar_fill = crate::fill_of(&b.bar(disabled), "fill")?.ok_or("no bar fill")?;
    let label = text_color_of(&b.item_label(disabled)).ok_or("no label colour")?;
    let swatch = || El::new(Swatch(16.0));
    let mut window = Window::new(
        framed(bar_disabled(&r, vec![swatch(), swatch()])?, None),
        SIZE,
    )?;
    let boxes = titles(&window);
    let first = *boxes.first().ok_or("no title")?;
    for cursor in [mouse::Cursor::Unavailable, at(first.center())] {
        let pixels = shot(&mut window, cursor);
        for title in &boxes {
            let (x, y) = ((title.x + 2.0) as u32, title.center_y() as u32);
            let got = window.pixel(&pixels, 1.0, x, y);
            let under = over(Color::WHITE, bar_fill);
            assert!(close(got, under, 1.0), "the title: {got:?}");
            let got = window.pixel(&pixels, 1.0, title.center_x() as u32, y);
            assert!(close(got, over(under, label), 1.0), "its label: {got:?}");
        }
    }
    let _ = click(&mut window, first.center());
    assert_eq!(open(&mut window).len(), 0);
    let enabled = bar(&r, vec![(swatch(), Vec::new()), (swatch(), Vec::new())])?;
    let enabled = Window::new(framed(enabled, None), SIZE)?;
    assert_eq!(boxes, titles(&enabled), "laid as the enabled bar");

    // A theme with a look for the disabled title under the pointer.
    let red = native_theme::Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0));
    let rule = native_theme::MenuBarRule::new()
        .states(disabled | WidgetState::HOVER)
        .item(native_theme::PartPatch::new().fill(red));
    r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(native_theme::ThemePatch::new().menu_bar(rule))
        .resolve(&ThemeContext::light());
    let mut window = Window::new(
        framed(bar_disabled(&r, vec![swatch(), swatch()])?, None),
        SIZE,
    )?;
    let pixels = shot(&mut window, at(first.center()));
    let reds: Vec<bool> = boxes
        .iter()
        .map(|title| {
            let (x, y) = ((title.x + 4.0) as u32, title.center_y() as u32);
            let red = Color::from_rgb(1.0, 0.0, 0.0);
            close(window.pixel(&pixels, 1.0, x, y), red, 1.0)
        })
        .collect();
    assert_eq!(reds, [true, false]);
    Ok(())
}

/// K690 (core round 42): a disabled bar takes no letter, Alt and a title's
/// letter going on past it, uncaptured, and opening nothing; its titles'
/// marked characters are underlined while Alt is held, in the disabled
/// title's colour, as an enabled bar's (K609), through a view too.
#[test]
fn a_disabled_bar_s_letters_go_on_its_lines_shown_while_alt_is_held() -> TestResult {
    use crate::widgets::drop_down::tests::over;
    use iced_core::keyboard::Modifiers;
    let r = kde();
    let disabled = WidgetState::DISABLED;
    let fill = crate::fill_of(&r.menu_bar.bar(disabled), "fill")?.ok_or("no bar fill")?;
    let label = text_color_of(&r.menu_bar.item_label(disabled)).ok_or("no label colour")?;
    let under = rgb(over(Color::WHITE, fill));
    let ink = rgb(over(over(Color::WHITE, fill), label));
    let made = || mnemonic_bar_disabled(&r, vec!["&File", "&Edit"]);
    let mut window = Window::new(framed(made()?, None), SIZE)?;
    let file = *titles(&window).first().ok_or("no title")?;
    let off = Point::new(300.0, 300.0);
    for key in ["f", "e"] {
        assert!(
            !send(&mut window, letter(key, Modifiers::ALT), at(off)),
            "Alt+{key} goes on"
        );
        assert_eq!(open(&mut window).len(), 0, "Alt+{key} opens nothing");
    }
    let rest = shot(&mut window, mouse::Cursor::Unavailable);
    let alt = Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::ALT));
    assert!(!send(&mut window, alt, at(off)), "Alt goes on");
    let held = shot(&mut window, mouse::Cursor::Unavailable);
    window.rebuild(framed(made()?, None));
    assert_eq!(
        shot(&mut window, mouse::Cursor::Unavailable),
        held,
        "Alt held through a view"
    );
    let mut changed = 0;
    for y in file.y as u32..(file.y + file.height) as u32 {
        for x in file.x as u32..(file.x + file.width) as u32 {
            let (was, now) = (
                window.pixel(&rest, 1.0, x, y),
                window.pixel(&held, 1.0, x, y),
            );
            let (Some(was), Some(now)) = (was, now) else {
                return Err(format!("no pixel at {x}, {y}").into());
            };
            if was == now {
                continue;
            }
            changed += 1;
            let between = (0..3).all(|c| {
                let (lo, hi) = (under[c].min(ink[c]), under[c].max(ink[c]));
                (lo.saturating_sub(2)..=hi.saturating_add(2)).contains(&now[c])
            });
            assert!(
                between,
                "{now:?} at {x}, {y} is not the disabled label {ink:?} over the bar {under:?}"
            );
        }
    }
    assert!(changed > 0, "no line under File with Alt held");
    Ok(())
}

/// What an operation over the open menu records: each entry's id with its
/// box, and the texts the operation is handed in it.
#[derive(Default)]
struct Found {
    boxes: Vec<(Option<widget::Id>, Rectangle)>,
    texts: Vec<(Rectangle, String)>,
}

impl widget::Operation for Found {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn widget::Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&widget::Id>, bounds: Rectangle) {
        self.boxes.push((id.cloned(), bounds));
    }

    fn text(&mut self, _id: Option<&widget::Id>, bounds: Rectangle, text: &str) {
        self.texts.push((bounds, text.to_owned()));
    }
}

/// An operation finds a row by its id at its highlight's box, a
/// separator's at its line, and the row's label and shortcut where they
/// are drawn: the label at kde-breeze's 16 from the box's left edge, the
/// shortcut ending at its trailing padding, 27 in.
#[test]
fn an_operation_finds_entries_by_id() -> TestResult {
    let r = kde();
    let entries = vec![
        Entry::new(&r, "Open")
            .on_press_maybe(Some(()))
            .id(widget::Id::new("open")),
        separator(&r).id(widget::Id::new("line")),
        Entry::new(&r, "Quit")
            .shortcut("Ctrl+Q")
            .on_press_maybe(Some(()))
            .id(widget::Id::new("quit")),
    ];
    let mut window = bar_of(&r, entries)?;
    let file = *titles(&window).first().ok_or("no title")?;
    let _ = click(&mut window, file.center());
    let menu = open(&mut window).into_iter().next().ok_or("not open")?;
    let viewport = Rectangle::with_size(window.size);
    let mut found = Found::default();
    {
        let mut overlay = window
            .element
            .as_widget_mut()
            .overlay(
                &mut window.tree,
                Layout::new(&window.node),
                &window.renderer,
                &viewport,
                Vector::ZERO,
            )
            .ok_or("no overlay")?;
        let node = overlay
            .as_overlay_mut()
            .layout(&window.renderer, window.size);
        overlay
            .as_overlay_mut()
            .operate(Layout::new(&node), &window.renderer, &mut found);
    }
    let named = |id: &'static str| {
        found
            .boxes
            .iter()
            .find(|(found, _)| found.as_ref() == Some(&widget::Id::new(id)))
            .map(|(_, bounds)| *bounds)
            .ok_or(format!("no {id}"))
    };
    let [open_row, line_row, quit_row] = [0, 1, 2].map(|i| menu.rows.get(i).copied());
    let (open_row, line_row, quit_row) = (
        open_row.ok_or("no row")?,
        line_row.ok_or("no row")?,
        quit_row.ok_or("no row")?,
    );
    let inset = |row: Rectangle| Rectangle {
        x: row.x + 4.0,
        width: row.width - 8.0,
        ..row
    };
    assert_eq!(named("open")?, inset(open_row));
    assert_eq!(
        named("line")?,
        Rectangle {
            x: line_row.x + 8.0,
            y: line_row.y + 2.0,
            width: line_row.width - 16.0,
            height: 1.0,
        }
    );
    let quit = named("quit")?;
    assert_eq!(quit, inset(quit_row));
    let text = |content: &str| {
        found
            .texts
            .iter()
            .find(|(_, text)| text == content)
            .map(|(bounds, _)| *bounds)
            .ok_or(format!("no text {content}"))
    };
    assert_eq!(text("Quit")?.x, quit.x + 16.0);
    let shortcut = text("Ctrl+Q")?;
    assert!((shortcut.x + shortcut.width - (quit.x + quit.width - 27.0)).abs() < 0.01);
    assert_eq!(shortcut.center_y(), text("Quit")?.center_y());
    // K181: the 18 high text line 5 below the 29 high row's top.
    assert_eq!(text("Quit")?.center_y(), quit_row.y + 5.0 + 18.0 / 2.0);
    Ok(())
}

/// K181's rows at 8, 9, 10 and 12 pt (the text line 15, 17, 18 and 22
/// high, its top 7, 6, 5 and 4 below the item's): a kde-breeze item's
/// label stands so (`menu.label_centring` `OddPixelBelow`), and under other
/// paddings by the datum's formula, the room the row less its top padding
/// at each end, the odd pixel below; with the datum
/// unstated, kde-breeze's other data kept, its line lies at the exact half
/// of the room the paddings leave, half a pixel higher where that room is
/// odd. Skipped where the face is not static Noto Sans Regular.
#[test]
fn a_menu_items_label_is_on_k181s_row_only_where_its_centring_is_stated() -> TestResult {
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let window = bar_of(&kde(), file_rows(&kde()))?;
    let renderer = &window.renderer;
    for (points, line, top) in [
        (8.0, 15.0_f32, 7.0_f32),
        (9.0, 17.0, 6.0),
        (10.0, 18.0, 5.0),
        (12.0, 22.0, 4.0),
    ] {
        let mut r = crate::widgets::drop_down::tests::kde_at_points(points);
        let item = Rectangle::new(Point::ORIGIN, Size::new(200.0, line.max(20.0) + 9.0));
        let look = menu_look(&r)?;
        assert_eq!(
            look.label.line(look.label.size(renderer)),
            line,
            "{points} pt"
        );
        let middle = look.text_middle(renderer, &look.label, item);
        assert!(
            (middle - (top + line / 2.0)).abs() < 1.0 / 64.0,
            "{points} pt: {middle}"
        );
        // Other paddings, 2 above and 8 below: the room is the row less the
        // top padding at each end (core round 60's formula, K181).
        let mut other = menu_look(&r)?;
        other.padding.top = 2.0;
        other.padding.bottom = 8.0;
        let tall = Rectangle::new(Point::ORIGIN, Size::new(200.0, line.max(20.0) + 10.0));
        let middle = other.text_middle(renderer, &other.label, tall);
        let top = 2.0 + ((tall.height - 4.0 - line) / 2.0).floor();
        assert!(
            (middle - (top + line / 2.0)).abs() < 1.0 / 64.0,
            "{points} pt, padding 2 and 8: {middle}"
        );
        r.menu.label_centring = None;
        let look = menu_look(&r)?;
        let middle = look.text_middle(renderer, &look.label, item);
        let half = 4.0 + (line.max(20.0) - line) / 2.0;
        assert!(
            (middle - (half + line / 2.0)).abs() < 1.0 / 64.0,
            "{points} pt, unstated: {middle}"
        );
    }
    Ok(())
}

/// A menu whose panel states no padding insets its items by the popover's
/// (the 0.8.0 spec's §5): these presets with material-3's menu state
/// `popover.panel` padding and no `menu.panel` padding; a side neither
/// states is `iced_aw`'s 5.
#[test]
fn a_menu_panel_of_no_padding_takes_the_popovers() -> TestResult {
    let silent = native_theme::Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
    for preset in [Preset::Adwaita, Preset::Windows11, Preset::Material3] {
        let mut r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        r.menu = silent.menu.clone();
        assert_eq!(
            padding_of(&r.menu.panel(WidgetState::NONE)),
            [None; 4],
            "{preset:?}: precondition"
        );
        let line = crate::mapping::styles::aw::menu_source(&r)?
            .frame_width
            .unwrap_or(aw_own().menu_border.width);
        let [top, right, bottom, left] = padding_of(&r.popover.panel);
        let side = |pad: Option<f32>| pad.map_or(AW_MENU_PADDING, |pad| pad + line);
        let look = menu_look(&r)?;
        assert_eq!(look.inset, [side(left), side(right)], "{preset:?}");
        assert_eq!(look.vertical, [side(top), side(bottom)], "{preset:?}");
        assert!(top.is_some(), "{preset:?}: the popover states its padding");
    }
    Ok(())
}

/// The menus run KDE's keys only where the theme states `menu.interaction`
/// `QMenu` (kde-breeze): not with it unstated, kde-breeze's other data
/// kept, nor under Adwaita.
#[test]
fn a_menu_takes_kdes_keys_only_where_its_interaction_is_stated() -> TestResult {
    let r = kde();
    assert!(menu_look(&r)?.qt_keys);
    let mut plain = kde();
    plain.menu.interaction = None;
    assert!(!menu_look(&plain)?.qt_keys);
    let adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert!(!menu_look(&adwaita)?.qt_keys);
    Ok(())
}

/// Review 46, S4: under a theme that states no menu model none of
/// Qt's bindings act. With File's menu open by a click, Down, Up, End, a
/// row's letter with Alt and without, Return and Escape make no row
/// current, trigger nothing and leave the menu open, as `iced_aw`'s
/// `MenuBar` takes no key (iced_aw 0.14.1 `src/widget/menu/`); a context
/// menu's letters, Down and Return do nothing either, the menu open, and
/// Escape closes it, as `iced_aw`'s context menu does (iced_aw 0.14.1
/// `src/widget/overlay/context_menu.rs`, `update`).
#[test]
fn with_no_interaction_stated_no_key_of_qts_acts_in_a_menu() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.menu.interaction = None;
    r.typography.mnemonic_underline = None;
    let (mut window, titles) = q15_bar(&r, false)?;
    let file = titles.first().ok_or("no File")?.center();
    let _ = click(&mut window, file);
    let _ = shot(&mut window, at(file));
    assert_eq!(open(&mut window).len(), 1, "File's menu open");
    for key in [Named::ArrowDown, Named::ArrowUp, Named::End, Named::Enter] {
        assert_eq!(key_at(&mut window, key, file), 0, "{key:?}");
        assert_eq!(current(&window)?, (Vec::new(), None), "{key:?}");
        assert_eq!(open(&mut window).len(), 1, "{key:?} leaves it open");
    }
    for modifiers in [Modifiers::empty(), Modifiers::ALT] {
        assert_eq!(typed_at(&mut window, letter("n", modifiers), file), 0);
        assert_eq!(current(&window)?, (Vec::new(), None), "{modifiers:?}+n");
        assert_eq!(open(&mut window).len(), 1, "{modifiers:?}+n");
    }
    assert_eq!(key_at(&mut window, Named::Escape, file), 0, "Escape");
    assert_eq!(open(&mut window).len(), 1, "Escape leaves the bar's menu");

    let mut window = context_window(&r)?;
    let place = Point::new(100.0, 80.0);
    right_click(&mut window, place);
    assert!(
        context_open(&mut window).is_some(),
        "a right click opens it"
    );
    for (key, modifiers) in [("p", Modifiers::empty()), ("a", Modifiers::ALT)] {
        let (_, told) = send_told(&mut window, letter(key, modifiers), at(place));
        assert_eq!(told, 0, "{modifiers:?}+{key}");
        assert!(context_open(&mut window).is_some(), "{modifiers:?}+{key}");
    }
    for key in [Named::ArrowDown, Named::Enter] {
        assert_eq!(key_at(&mut window, key, place), 0, "{key:?}");
        assert!(
            context_open(&mut window).is_some(),
            "{key:?} leaves it open"
        );
    }
    assert_eq!(key_at(&mut window, Named::Escape, place), 0, "Escape");
    assert!(context_open(&mut window).is_none(), "closed by Escape");
    Ok(())
}

/// The room before a row's shortcut is `menu.shortcut_gap` (kde-breeze 3,
/// K902): stated 10 more, the menu of a row with a shortcut is 10 wider.
#[test]
fn the_shortcut_stands_the_themes_gap_from_its_label() -> TestResult {
    let width = |r: &ResolvedTheme| -> Result<f32, String> {
        let rows = vec![
            Entry::new(r, "Quit")
                .shortcut("Ctrl+Q")
                .on_press_maybe(Some(())),
        ];
        let mut window = bar_of(r, rows).map_err(|error| error.to_string())?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let menus = open(&mut window);
        Ok(menus.first().ok_or("no menu")?.items.width)
    };
    let r = kde();
    assert_eq!(r.menu.shortcut_gap, Some(3.0));
    let mut wider = r.clone();
    wider.menu.shortcut_gap = Some(13.0);
    assert_eq!(width(&wider)? - width(&r)?, 10.0);
    Ok(())
}

/// A menu with no shortcut ends its rows `menu.trailing_padding_without_shortcuts`
/// after their labels (kde-breeze 14, K902) in place of the item's trailing
/// padding (27, K874); one with a shortcut keeps the item's; unstated, every
/// menu keeps the item's.
#[test]
fn a_menu_without_shortcuts_ends_in_the_themes_room() -> TestResult {
    let width = |r: &ResolvedTheme, shortcut: bool| -> Result<f32, String> {
        let row = Entry::new(r, "Quit").on_press_maybe(Some(()));
        let row = if shortcut {
            row.shortcut("Ctrl+Q")
        } else {
            row
        };
        let mut window = bar_of(r, vec![row]).map_err(|error| error.to_string())?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let menus = open(&mut window);
        Ok(menus.first().ok_or("no menu")?.items.width)
    };
    let r = kde();
    let item = r.menu.item(WidgetState::NONE).padding.right;
    assert_eq!(r.menu.trailing_padding_without_shortcuts, Some(14.0));
    assert_eq!(item, 27.0);
    let mut unstated = r.clone();
    unstated.menu.trailing_padding_without_shortcuts = None;
    assert_eq!(width(&unstated, false)? - width(&r, false)?, item - 14.0);
    assert_eq!(width(&unstated, true)?, width(&r, true)?);
    let mut broken = r.clone();
    broken.menu.trailing_padding_without_shortcuts = Some(-1.0);
    assert!(menu_look(&broken).is_err());
    Ok(())
}

/// The bar's padding, its titles' gap and where a title's menu opens are
/// the theme's (kde-breeze: 0, 0 and at the title's foot, K809, K810): a
/// patch of 3 round the bar, 10 between titles and a menu 5 lower moves
/// them so; a menu moved along the bar is not drawn.
#[test]
fn the_bars_padding_gap_and_menu_place_are_the_themes() -> TestResult {
    let r = kde();
    assert_eq!(r.menu_bar.item_gap, Some(0.0));
    assert_eq!(r.menu_bar.menu_offset, Some([0.0, 0.0]));
    let patched = |offset: [f32; 2]| {
        let rule = native_theme::MenuBarRule::new()
            .bar(native_theme::PartPatch::new().padding(native_theme::Edges::all(3.0)));
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(native_theme::ThemePatch::new().menu_bar(rule))
            .resolve(&ThemeContext::light());
        r.menu_bar.item_gap = Some(10.0);
        r.menu_bar.menu_offset = Some(offset);
        r
    };
    let (_, titles, menu) = opened(&r)?;
    let (_, moved, moved_menu) = opened(&patched([0.0, 5.0]))?;
    let [file, view] = [titles.first(), titles.get(1)].map(|t| t.copied());
    let [file, view] = [file.ok_or("no title")?, view.ok_or("no title")?];
    let [m_file, m_view] = [moved.first(), moved.get(1)].map(|t| t.copied());
    let [m_file, m_view] = [m_file.ok_or("no title")?, m_view.ok_or("no title")?];
    assert_eq!(m_file.x, file.x + 3.0, "the bar's padding");
    assert_eq!(m_file.y, file.y + 3.0, "the bar's padding");
    assert_eq!(view.x - (file.x + file.width), 0.0);
    assert_eq!(m_view.x - (m_file.x + m_file.width), 10.0, "the gap");
    assert_eq!(
        moved_menu.items.y - (m_file.y + m_file.height),
        menu.items.y - (file.y + file.height) + 5.0,
        "the menu 5 lower"
    );
    let along = bar::<(), iced::Renderer>(&patched([2.0, 0.0]), Vec::new());
    assert!(matches!(
        along,
        Err(crate::Unmapped("menu_bar.menu_offset"))
    ));
    Ok(())
}

/// A title's side `menu_bar.item(NONE).padding` leaves unstated is the
/// rows', `menu.item(NONE).padding`'s, as under material-3, which states a
/// menu's row and no bar's title; iced's
/// button padding where both are unstated.
#[test]
fn a_title_without_a_padding_takes_the_rows() -> TestResult {
    let own = iced_widget::button::DEFAULT_PADDING;
    let mut rows = Vec::new();
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        let title: El<'_> = Element::new(Swatch(16.0));
        let entries = vec![Entry::new(&r, "Zoom").on_press_maybe(Some(()))];
        let window = Window::new(framed(bar(&r, vec![(title, entries)])?, None), SIZE)?;
        let titles = titles(&window);
        let [bar_top, bar_right, bar_bottom, bar_left] =
            crate::padding_of(&r.menu_bar.item(WidgetState::NONE));
        let [top, right, bottom, left] = crate::padding_of(&r.menu.item(WidgetState::NONE));
        if bar_left.is_none() && left.is_some() {
            rows.push(*preset);
        }
        let side = |bar: Option<f32>, row: Option<f32>, own| bar.or(row).unwrap_or(own);
        let want = Size::new(
            16.0 + side(bar_left, left, own.left) + side(bar_right, right, own.right),
            16.0 + side(bar_top, top, own.top) + side(bar_bottom, bottom, own.bottom),
        );
        let drawn = titles.first().ok_or("no title")?.size();
        assert!(
            (drawn.width - want.width).abs() < 1e-3 && drawn.height >= want.height - 1e-3,
            "{preset:?}: {drawn:?}, not {want:?}"
        );
    }
    assert!(rows.contains(&Preset::Material3), "{rows:?}");
    Ok(())
}

/// Where the theme states no look of its titles (the macOS presets,
/// material-3, ios-13, and here adwaita and windows-11 with ios-13's menu
/// bar), a title is lettered, and under the pointer and open lit
/// and rounded, as a menu's row; where it states one, by their own parts
/// alone.
#[test]
fn a_title_the_theme_says_nothing_of_is_lit_as_a_row() -> TestResult {
    use iced_widget::button::Status;
    let lit = |r: &ResolvedTheme, open| -> Mapped<_> {
        let style = title_style(r, 0, Rc::new(Cell::new(open)))?;
        let style = style(
            &Theme::Light,
            if open.is_some() {
                Status::Active
            } else {
                Status::Hovered
            },
        );
        Ok((style.background, style.text_color, style.border.radius))
    };
    for preset in [
        Preset::Adwaita,
        Preset::Windows11,
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
        Preset::Material3,
        Preset::Ios13,
    ] {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = native_theme::Theme::preset(preset).resolve(&context);
            let silent = native_theme::Theme::preset(Preset::Ios13).resolve(&context);
            r.menu_bar = silent.menu_bar.clone();
            let what = format!("{preset:?} {:?}", r.context.scheme);
            assert!(!states_titles(&r), "{what}");
            let quiet = title_style(&r, 0, Rc::new(Cell::new(None)))?;
            for (status, label) in [
                (
                    Status::Active,
                    crate::text_color_of(&r.menu.item_label(WidgetState::NONE)),
                ),
                (
                    Status::Disabled,
                    state_text_color_of(&r.menu.item_label(WidgetState::DISABLED)),
                ),
            ] {
                if let Some(mut label) = label {
                    // Adwaita states one ink for both: the theme's opacity
                    // dims the disabled title.
                    if status == Status::Disabled && preset == Preset::Adwaita {
                        assert_eq!(r.colors.disabled_opacity, 0.5, "{what}");
                        label = label.scale_alpha(0.5);
                    }
                    let got = quiet(&Theme::Light, status).text_color;
                    assert_eq!(got, label, "{what} {status:?}");
                }
            }
            let row = r.menu.item(WidgetState::HOVER);
            let fill = crate::state_fill_of(&row, "fill")?.ok_or("no lit row")?;
            let radius = crate::radius_of(&r.menu.item(WidgetState::NONE))
                .or_else(|| crate::radius_of(&r.menu.panel(WidgetState::NONE)));
            for open in [None, Some(0)] {
                let (background, label, corners) = lit(&r, open)?;
                assert_eq!(background, Some(Background::Color(fill)), "{what} {open:?}");
                if let Some(radius) = radius {
                    assert_eq!(corners, iced_core::border::radius(radius), "{what}");
                }
                if let Some(text) = state_text_color_of(&r.menu.item_label(WidgetState::HOVER)) {
                    assert_eq!(label, text, "{what} {open:?}");
                }
            }
        }
    }
    let r = kde();
    let fill = crate::state_fill_of(&r.menu_bar.item(WidgetState::HOVER), "fill")?;
    assert_eq!(lit(&r, None)?.0, fill.map(Background::Color), "kde-breeze");
    Ok(())
}

/// Review 54, S2: the bar draws its stroke on each side the theme states,
/// inside it: adwaita's 1 px line of `menu_bar.bar(NONE)` on the bar's
/// bottom row, over its fill (GN-48), the row above it the fill alone, and
/// no line on its top row; the enabled bar and the disabled one alike.
#[test]
fn the_bar_draws_its_stated_line_along_the_bottom() -> TestResult {
    use crate::widgets::drop_down::tests::{near as close, over};
    use crate::widgets::text_field::tests::Swatch;
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    for state in [WidgetState::NONE, WidgetState::DISABLED] {
        let part = r.menu_bar.bar(state);
        let native_theme::Stroke::Complex(sides) = &part.stroke else {
            return Err(format!("{state:?}: no line on one side: {:?}", part.stroke).into());
        };
        let native_theme::Paint::Solid(line) = sides.bottom.paint else {
            return Err(format!("{state:?}: no line colour: {sides:?}").into());
        };
        assert_eq!(sides.bottom.width, 1.0, "{state:?}");
        assert_eq!(sides.top.width, 0.0, "{state:?}");
        let fill = crate::fill_of(&part, "fill")?.ok_or("no bar fill")?;
        let element = if state == WidgetState::DISABLED {
            bar_disabled(&r, vec![El::new(Swatch(16.0))])?
        } else {
            bar(&r, vec![(title("File"), file_rows(&r))])?
        };
        let mut window = Window::new(framed(element, None), SIZE)?;
        let shown = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no bar")?
            .bounds();
        let pixels = shot(&mut window, mouse::Cursor::Unavailable);
        let x = (shown.x + shown.width - 2.0) as u32;
        let foot = (shown.y + shown.height) as u32;
        let under = over(Color::WHITE, fill);
        // The disabled line is stated as at rest: the theme's opacity dims
        // it.
        let dim = if state == WidgetState::DISABLED {
            r.colors.disabled_opacity
        } else {
            1.0
        };
        let lined = over(under, crate::to_color(line).scale_alpha(dim));
        for (y, want, what) in [
            (foot - 1, lined, "the bottom row"),
            (foot - 2, under, "the row above it"),
            (shown.y as u32, under, "the top row"),
        ] {
            let got = window.pixel(&pixels, 1.0, x, y);
            assert!(close(got, want, 1.0), "{state:?}, {what}: {got:?}");
        }
    }
    Ok(())
}

/// GN-48: adwaita's line runs along the whole row the bar stands in, its
/// titles at the row's start, at the right end from right to left; a bar
/// with no line stated (kde-breeze's, K950) is as wide as its titles. The
/// enabled bar and the disabled one alike.
#[test]
fn a_bar_with_a_line_is_as_wide_as_its_row() -> TestResult {
    use crate::widgets::text_field::tests::Swatch;
    for (preset, wide) in [(Preset::Adwaita, true), (Preset::KdeBreeze, false)] {
        for direction in [native_theme::Direction::Ltr, native_theme::Direction::Rtl] {
            let context = ThemeContext::light().with_direction(direction);
            let r = native_theme::Theme::preset(preset).resolve(&context);
            for enabled in [true, false] {
                let case = format!("{preset:?}, {direction:?}, enabled: {enabled}");
                let element = if enabled {
                    bar(&r, vec![(title("File"), file_rows(&r))])?
                } else {
                    bar_disabled(&r, vec![El::new(Swatch(16.0))])?
                };
                let row = iced_widget::container(element).width(SIZE.width);
                let window = Window::new(row.into(), SIZE)?;
                let shown = Layout::new(&window.node)
                    .children()
                    .next()
                    .ok_or("no bar")?;
                assert_eq!(shown.bounds().width == SIZE.width, wide, "{case}");
                // The first title, however deep it lies: the innermost box
                // that is no wider than the row's half.
                let mut inner = shown;
                while inner.bounds().width > SIZE.width / 2.0 {
                    inner = inner.children().next().ok_or("no title")?;
                }
                let end = inner.bounds().x + inner.bounds().width;
                let right = wide && direction == native_theme::Direction::Rtl;
                assert_eq!((end - SIZE.width).abs() < 1.0, right, "{case}: ends {end}");
            }
        }
    }
    Ok(())
}

/// GN-48: adwaita's line has a row of its own under the titles: the bar is
/// as high as its titles and the line, each title at its top; the enabled
/// bar and the disabled one alike. The title's own height is the 4 px above
/// and under its text line, which iced leaves unrounded (17.75, where
/// GTK's is 18).
#[test]
fn the_bars_line_lies_under_its_titles() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let bars = [
        mnemonic_bar(&r, vec![("File", file_rows(&r))])?,
        mnemonic_bar_disabled(&r, vec!["File"])?,
    ];
    for bar in bars {
        let window = Window::new(framed(bar, None), SIZE)?;
        let shown = (Layout::new(&window.node).children().next()).ok_or("no bar")?;
        let bar = shown.bounds();
        let title = *titles(&window).first().ok_or("no title")?;
        assert_eq!(title.y, bar.y, "the title");
        assert!((title.height - 25.75).abs() < 0.01, "{title:?}");
        assert!(
            (bar.height - title.height - 1.0).abs() < 0.01,
            "{bar:?} round {title:?}"
        );
    }
    Ok(())
}

/// The empty part of the row adwaita's bar fills (GN-48) is no part of the
/// bar to the pointer: a press and a release on it are left to what lies
/// behind the bar, a window's drag area, and the pointer moved from there
/// onto a title opens no menu; and a menu open stays open while the pointer
/// crosses it.
#[test]
fn the_row_beside_the_titles_takes_no_press() -> TestResult {
    for direction in [native_theme::Direction::Ltr, native_theme::Direction::Rtl] {
        let context = ThemeContext::light().with_direction(direction);
        let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&context);
        let mut window = bar_of(&r, file_rows(&r))?;
        let titles = titles(&window);
        let file = *match direction {
            native_theme::Direction::Rtl => titles.last(),
            _ => titles.first(),
        }
        .ok_or("no title")?;
        let row = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no bar")?
            .bounds();
        let beside = Point::new(row.center_x(), file.center_y());
        assert!(
            row.contains(beside) && titles.iter().all(|title| !title.contains(beside)),
            "{direction:?}: {beside:?} in {row:?} beside {titles:?}"
        );
        hover(&mut window, beside);
        for event in [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ] {
            let (captured, _) = send_told(&mut window, Event::Mouse(event), at(beside));
            assert!(!captured, "{direction:?}: {event:?} is the bar's");
        }
        hover(&mut window, file.center());
        assert!(
            open(&mut window).is_empty(),
            "{direction:?}: a menu opened with no title pressed"
        );
        let _ = click(&mut window, file.center());
        assert_eq!(open(&mut window).len(), 1, "{direction:?}: File's menu");
        hover(&mut window, beside);
        assert_eq!(open(&mut window).len(), 1, "{direction:?}: File's menu");
    }
    Ok(())
}

/// Review 55b, S3: an outer shadow stated on `menu_bar.bar` is drawn round
/// the bar, under it (a black one 4 below with no blur shows under the
/// bar's foot, where nothing shows without it), and an inner one, which
/// would lie over the titles, is not mapped.
#[test]
fn the_bars_stated_outer_shadow_is_drawn_and_an_inner_one_unmapped() -> TestResult {
    use std::sync::Arc;
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let part = r.menu_bar.bar(WidgetState::NONE);
    let layer = native_theme::ShadowLayer {
        offset_y: 4.0,
        color: native_theme::Color::from_srgb8(0, 0, 0, 0xff),
        ..native_theme::ShadowLayer::default()
    };
    let foot_pixel = |part: PartStyle| -> Result<Option<[u8; 3]>, Box<dyn std::error::Error>> {
        let element = lined(part, "menu_bar.bar(NONE)", 1.0, El::new(Swatch(16.0)))?;
        let mut window = Window::new(framed(element, None), SIZE)?;
        let shown = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no bar")?
            .bounds();
        let pixels = shot(&mut window, mouse::Cursor::Unavailable);
        Ok(window.pixel(
            &pixels,
            1.0,
            shown.center_x() as u32,
            (shown.y + shown.height + 2.0) as u32,
        ))
    };
    assert_eq!(
        foot_pixel(part.clone())?,
        Some([255, 255, 255]),
        "no shadow"
    );
    let mut shadowed = part.clone();
    shadowed.shadows = Some(Arc::from([layer]));
    shadowed.stated |= PartStated::SHADOWS;
    assert_eq!(
        foot_pixel(shadowed)?,
        Some([0, 0, 0]),
        "the shadow under the foot"
    );
    let mut inner = part;
    inner.shadows = Some(Arc::from([native_theme::ShadowLayer {
        inset: true,
        ..layer
    }]));
    inner.stated |= PartStated::SHADOWS;
    assert!(matches!(
        lined::<(), iced::Renderer>(inner, "menu_bar.bar(NONE)", 1.0, El::new(Swatch(16.0))),
        Err(crate::Unmapped("menu_bar.bar(NONE)"))
    ));
    Ok(())
}

/// No title is a Tab stop, and a title with no message looks enabled: it
/// is drawn at rest in the title's own label colour (kde-breeze's
/// `menu_bar.item_label` at rest, #232629, K809), and where a theme states
/// no look of its titles in a menu row's, iced's own flat button's where
/// that is unstated too.
#[test]
fn tab_stops_at_no_title() -> TestResult {
    use iced_widget::button::Status;
    let r = kde();
    let mut window = bar_of(&r, file_rows(&r))?;
    window.operate_chained(iced_core::widget::operation::focusable::focus_next());
    assert_eq!(window.focused(), None);
    let style = title_style(&r, 0, Rc::new(Cell::new(None)))?;
    assert_eq!(
        style(&Theme::Light, Status::Active).text_color,
        crate::to_color(native_theme::Color::from_srgb8(0x23, 0x26, 0x29, 0xff))
    );
    let own = iced_widget::button::text(&Theme::Light, Status::Active).text_color;
    let mut unstated = 0;
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        if crate::text_color_of(&r.menu_bar.item_label(WidgetState::NONE)).is_none() {
            unstated += 1;
            let style = title_style(&r, 0, Rc::new(Cell::new(None)))?;
            let row = crate::text_color_of(&r.menu.item_label(WidgetState::NONE));
            assert_eq!(
                Some(style(&Theme::Light, Status::Active).text_color),
                row.or(Some(own)),
                "{preset:?}"
            );
        }
    }
    assert!(unstated > 0, "a preset that states no title label");
    let stated = native_theme::Color::rgb(0.25, 0.5, 0.75);
    let rule =
        native_theme::MenuBarRule::new().item_label(native_theme::TextPatch::new().color(stated));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(native_theme::ThemePatch::new().menu_bar(rule))
        .resolve(&ThemeContext::light());
    let style = title_style(&r, 0, Rc::new(Cell::new(None)))?;
    assert_eq!(
        style(&Theme::Light, Status::Active).text_color,
        crate::to_color(stated)
    );
    Ok(())
}

/// A title whose theme states its label at rest and none for the pointer,
/// the open menu and the press (adwaita's) is lettered in it in each of
/// them; iced's own flat button would dim it to 80 % under the pointer.
#[test]
fn a_hovered_title_keeps_a_label_stated_at_rest_alone() -> TestResult {
    use iced_widget::button::Status;
    use native_theme::TextStated;
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&context);
        let hovered = r.menu_bar.item_label(WidgetState::HOVER);
        assert!(!hovered.from_state.contains(TextStated::COLOR));
        let label = text_color_of(&r.menu_bar.item_label(WidgetState::NONE));
        let theme = crate::to_theme(&r)?;
        for open in [None, Some(0)] {
            let style = title_style(&r, 0, Rc::new(Cell::new(open)))?;
            for status in [Status::Active, Status::Hovered, Status::Pressed] {
                let drawn = style(&theme, status).text_color;
                assert_eq!(Some(drawn), label, "{open:?} {status:?}");
            }
        }
    }
    Ok(())
}

/// The titles' unstated colours are reported at their homes: where the
/// Header set's text is unknown (`OsColors::kde_header_unread`) kde-breeze
/// states neither the rest nor the disabled title colour, and bundled
/// kde-breeze states both.
#[test]
fn an_unknown_header_text_reports_both_title_colours() -> TestResult {
    use native_theme::{Contrast, OsColors, Scheme, SystemOverrides};
    let homes = |r: &ResolvedTheme| {
        crate::widgets::menu_bar_title_unmapped(r)
            .iter()
            .map(crate::Unmapped::home)
            .collect::<Vec<_>>()
    };
    assert!(homes(&kde()).is_empty(), "bundled kde-breeze");
    let mut colors = OsColors::default();
    colors.kde_header_unread = [false, true];
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colors)];
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light());
    assert_eq!(
        homes(&r),
        [
            "menu_bar.item_label(NONE).color",
            "menu_bar.item_label(DISABLED).color"
        ]
    );
    Ok(())
}

/// Core rounds 89 to 92: where the Header set's text is unknown
/// (`OsColors::kde_header_unread`), kde-breeze states no title label at
/// rest, and where either of the set's colours is, none disabled, with the
/// pointer on the title or not; the title is then lettered in iced's own
/// flat button's colour for that status, no other value standing in.
#[test]
fn an_unknown_header_set_letters_the_titles_as_iceds_own() -> TestResult {
    use iced_widget::button::{self, Status};
    use native_theme::{Contrast, OsColors, Scheme, SystemOverrides, TextStated};
    let own = |status| button::text(&Theme::Light, status).text_color;
    for unread in [[false, true], [true, false], [true, true]] {
        let mut colors = OsColors::default();
        colors.kde_header_unread = unread;
        let mut system = SystemOverrides::default();
        system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colors)];
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .resolve(&ThemeContext::light());
        let stated = |state| (r.menu_bar.item_label(state).stated).contains(TextStated::COLOR);
        let [_, text_unread] = unread;
        assert_eq!(stated(WidgetState::NONE), !text_unread, "{unread:?}");
        let disabled = [
            WidgetState::DISABLED,
            WidgetState::DISABLED | WidgetState::HOVER,
        ];
        for state in disabled {
            assert!(!stated(state), "{unread:?} {state:?}");
        }
        let rest = title_style(&r, 0, Rc::new(Cell::new(None)))?;
        let rest = rest(&Theme::Light, Status::Active).text_color;
        if text_unread {
            assert_eq!(rest, own(Status::Active), "{unread:?}");
        } else {
            let label = text_color_of(&r.menu_bar.item_label(WidgetState::NONE));
            assert_eq!(Some(rest), label, "{unread:?}");
        }
        for open in [None, Some(0)] {
            let style = title_style(&r, 0, Rc::new(Cell::new(open)))?;
            assert_eq!(
                style(&Theme::Light, Status::Disabled).text_color,
                own(Status::Disabled),
                "{unread:?} {open:?}"
            );
        }
    }
    Ok(())
}

/// The open title is drawn in `menu_bar.item(OPEN).fill` with its menu
/// open, the pointer gone; a hovered one in `(HOVER).fill`.
#[test]
fn open_title_fill_beside_a_hovered_one() -> TestResult {
    let r = kde();
    let (mut window, titles, _) = opened(&r)?;
    let open_fill =
        crate::state_fill_of(&r.menu_bar.item(WidgetState::OPEN), "fill")?.ok_or("no open fill")?;
    let hover_fill = crate::state_fill_of(&r.menu_bar.item(WidgetState::HOVER), "fill")?
        .ok_or("no hover fill")?;
    let shot = shot(&mut window, mouse::Cursor::Unavailable);
    let file = titles.first().ok_or("no title")?;
    let pixel = window
        .pixel(&shot, 1.0, (file.x + 3.0) as u32, file.center_y() as u32)
        .ok_or("no pixel")?;
    let iced_core::Background::Color(under) =
        style(&r)?(&Theme::Light, iced_aw::style::Status::Active).bar_background
    else {
        return Err("a gradient bar".into());
    };
    assert!(
        near(pixel, rgb(composite_over(open_fill, under))),
        "{pixel:?}"
    );
    let style = title_style(&r, 1, Rc::new(Cell::new(Some(0))))?;
    assert_eq!(
        style(&Theme::Light, iced_widget::button::Status::Hovered).background,
        Some(iced_core::Background::Color(hover_fill))
    );
    Ok(())
}

/// A title pressed with its menu closed is lettered in
/// `menu_bar.item_label(PRESSED).color`, which windows-11 states fainter
/// than `(OPEN)`'s, and with its menu open in `(OPEN)`'s: read alone, the
/// open title's colour would stand in both.
#[test]
fn a_pressed_title_is_lettered_as_pressed() -> TestResult {
    use iced_widget::button::Status;
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = native_theme::Theme::preset(Preset::Windows11).resolve(&context);
        let label = |state| state_text_color_of(&r.menu_bar.item_label(state));
        let fill = |state| crate::state_fill_of(&r.menu_bar.item(state), "fill");
        assert_ne!(label(WidgetState::PRESSED), label(WidgetState::OPEN));
        for (open, state) in [(None, WidgetState::PRESSED), (Some(0), WidgetState::OPEN)] {
            let style = title_style(&r, 0, Rc::new(Cell::new(open)))?;
            let drawn = style(&Theme::Light, Status::Pressed);
            assert_eq!(Some(drawn.text_color), label(state), "{state:?}");
            assert_eq!(
                drawn.background,
                fill(state)?.map(Background::Color),
                "{state:?}"
            );
        }
    }
    Ok(())
}

/// The open title keeps its fill across a view built anew while its menu
/// is open, as iced builds one after every message, the pointer gone.
#[test]
fn the_open_title_keeps_its_fill_across_a_view() -> TestResult {
    let r = kde();
    let (mut window, titles, _) = opened(&r)?;
    let file = titles.first().ok_or("no title")?;
    let pixel = |window: &mut Window<'_>| {
        let shot = shot(window, mouse::Cursor::Unavailable);
        window.pixel(&shot, 1.0, (file.x + 3.0) as u32, file.center_y() as u32)
    };
    let before = pixel(&mut window);
    let view = vec![Entry::new(&r, "Zoom").on_press_maybe(Some(()))];
    let bar = bar(
        &r,
        vec![(title("File"), file_rows(&r)), (title("View"), view)],
    )?;
    window.rebuild(framed(bar, None));
    assert_eq!(open(&mut window).len(), 1, "the menu stays open");
    assert_eq!(pixel(&mut window), before);
    Ok(())
}

/// A row's text stands centred as Qt centres it (K188): Breeze's item, 29
/// high, at three sizes.
#[test]
fn a_row_s_text_stands_on_qt_s_row() -> TestResult {
    for size in [12.0_f32, 14.0, 18.0] {
        let r = theme(size);
        let label = TextLook {
            font: Some(FIRA),
            ..TextLook::of(&r, &r.combo_box.label(WidgetState::NONE))
        };
        let mut window = Window::new(Element::new(Swatch(1.0)), Size::new(60.0, 60.0))?;
        let around = Rectangle::with_size(window.size);
        window.renderer.reset(around);
        with_scale(Some(1.0), || {
            let at = Point::new(10.0, 10.0 + 29.0 / 2.0);
            label.draw(&mut window.renderer, "H", at, Color::BLACK, around);
        });
        let size_drawn = Size::new(60, 60);
        let shot = window.renderer.screenshot(size_drawn, 1.0, Color::WHITE);
        let row = 10.0 + 29.0 / 2.0 + Metrics::of(size).centre + 0.5;
        assert_eq!(
            baseline_row(&window, &shot, 1.0, around),
            Some(row.floor() as u32),
            "{size} px"
        );
    }
    Ok(())
}

/// The pixel in `area` of `shot` farthest from `under`: the most inked of
/// what is drawn there over it.
fn farthest(window: &Window<'_>, shot: &[u8], area: Rectangle, under: [u8; 3]) -> Option<[u8; 3]> {
    let distance = |p: [u8; 3]| -> u32 {
        p.iter()
            .zip(under)
            .map(|(a, b)| u32::from(a.abs_diff(b)).pow(2))
            .sum()
    };
    let xs = area.x.max(0.0) as u32..(area.x + area.width).max(0.0) as u32;
    let ys = area.y.max(0.0) as u32..(area.y + area.height).max(0.0) as u32;
    ys.flat_map(|y| xs.clone().map(move |x| (x, y)))
        .filter_map(|(x, y)| window.pixel(shot, 1.0, x, y))
        .max_by_key(|p| distance(*p))
}

/// Whether `pixel` is `ink` laid over `under` at a coverage of at least a
/// half, within a step of rounding in each channel: the colour a glyph or
/// a mark of `ink` leaves on `under`.
fn inked(pixel: [u8; 3], under: [u8; 3], ink: [u8; 3]) -> bool {
    let Some((channel, span)) = (0..3)
        .map(|i| (i, f32::from(ink[i]) - f32::from(under[i])))
        .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
    else {
        return false;
    };
    if span.abs() < 24.0 {
        return false;
    }
    let c = (f32::from(pixel[channel]) - f32::from(under[channel])) / span;
    c >= 0.5
        && (0..3).all(|i| {
            let want = f32::from(under[i]) + c * (f32::from(ink[i]) - f32::from(under[i]));
            (want - f32::from(pixel[i])).abs() <= 3.0
        })
}

/// The colour `color` shows over the opaque `under`.
fn shown(color: Color, under: [u8; 3]) -> [u8; 3] {
    let [r, g, b] = under.map(|c| f32::from(c) / 255.0);
    rgb(composite_over(color, Color::from_rgb(r, g, b)))
}

/// A row at rest, hovered, pressed and disabled, read off the pixels: its
/// fill and its outline, its label's, its shortcut's (pressed too, backlog
/// 2074) and a submenu row's arrow's colours as `menu.item`,
/// `menu.item_label`, `menu.shortcut` and `menu.submenu_arrow` state them
/// in that state (the arrow in the label's colour where it states none).
#[test]
fn row_states_and_shortcut() -> TestResult {
    let r = kde();
    let m = &r.menu;
    let entries = vec![
        Entry::new(&r, "Recent").submenu(vec![Entry::new(&r, "one").on_press_maybe(Some(()))]),
        Entry::new(&r, "Quit")
            .shortcut("Ctrl+Q")
            .on_press_maybe(Some(())),
        Entry::new(&r, "Gone").shortcut("Ctrl+G"),
    ];
    let mut window = bar_of(&r, entries)?;
    let file = *titles(&window).first().ok_or("no title")?;
    let _ = click(&mut window, file.center());
    let menu = open(&mut window).into_iter().next().ok_or("not open")?;
    let row = |i: usize| -> Result<Rectangle, String> {
        let row = *menu.rows.get(i).ok_or("no row")?;
        // kde-breeze's panel padding and line at each side (K88).
        Ok(Rectangle {
            x: row.x + 4.0,
            width: row.width - 8.0,
            ..row
        })
    };
    let (recent, quit, gone) = (row(0)?, row(1)?, row(2)?);
    let panel = rgb(crate::fill_of(&m.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?);
    let colour = |text: &TextStyle| text_color_of(text).ok_or("no colour");
    // kde-breeze's label from 16 in, its shortcut ending 27 in (K41, U61),
    // the arrow's column 4 to 24 from the trailing edge (K41).
    let label_area = |item: Rectangle| Rectangle {
        x: item.x + 16.0,
        y: item.center_y() - 6.0,
        width: 24.0,
        height: 12.0,
    };
    let shortcut_area = |item: Rectangle| Rectangle {
        x: item.x + item.width - 27.0 - 30.0,
        y: item.center_y() - 6.0,
        width: 30.0,
        height: 12.0,
    };
    let arrow_area = |item: Rectangle| Rectangle {
        x: item.x + item.width - 24.0,
        y: item.center_y() - 8.0,
        width: 20.0,
        height: 16.0,
    };
    let check = |window: &mut Window<'_>,
                 cursor: mouse::Cursor,
                 item: Rectangle,
                 state: WidgetState,
                 what: &str|
     -> TestResult {
        let shot = shot(window, cursor);
        let part = m.item(state);
        let fill = match crate::state_fill_of(&part, "fill")? {
            Some(fill) => shown(fill, panel),
            None => panel,
        };
        let inside = window
            .pixel(&shot, 1.0, (item.x + 8.0) as u32, item.center_y() as u32)
            .ok_or("no pixel")?;
        assert!(
            near(inside, fill),
            "{what}: the fill {inside:?}, not {fill:?}"
        );
        if part.from_state.contains(native_theme::PartStated::STROKE)
            && let Some(line) = crate::stroke_color_of(&part)
        {
            let edge = window
                .pixel(&shot, 1.0, item.x as u32, item.center_y() as u32)
                .ok_or("no pixel")?;
            let want = shown(line, fill);
            assert!(
                near(edge, want),
                "{what}: the outline {edge:?}, not {want:?}"
            );
        }
        let label = colour(&m.item_label(state))?;
        let ink = farthest(window, &shot, label_area(item), fill).ok_or("no label")?;
        assert!(
            inked(ink, fill, shown(label, fill)),
            "{what}: the label's ink {ink:?}, not {label:?} over {fill:?}"
        );
        if item == recent {
            let arrow = MarkPaint::of(&m.submenu_arrow(state))
                .color
                .unwrap_or(label);
            let ink = farthest(window, &shot, arrow_area(item), fill).ok_or("no arrow")?;
            assert!(
                inked(ink, fill, shown(arrow, fill)),
                "{what}: the arrow's ink {ink:?}, not {arrow:?}"
            );
        } else {
            let shortcut = colour(&m.shortcut(state))?;
            let ink = farthest(window, &shot, shortcut_area(item), fill).ok_or("no shortcut")?;
            assert!(
                inked(ink, fill, shown(shortcut, fill)),
                "{what}: the shortcut's ink {ink:?}, not {shortcut:?}"
            );
        }
        Ok(())
    };
    check(
        &mut window,
        mouse::Cursor::Unavailable,
        quit,
        WidgetState::NONE,
        "at rest",
    )?;
    check(
        &mut window,
        mouse::Cursor::Unavailable,
        recent,
        WidgetState::NONE,
        "a submenu row at rest",
    )?;
    check(
        &mut window,
        mouse::Cursor::Unavailable,
        gone,
        WidgetState::DISABLED,
        "disabled",
    )?;
    let point = Point::new(recent.x + 8.0, recent.center_y());
    hover(&mut window, point);
    check(
        &mut window,
        at(point),
        recent,
        WidgetState::HOVER,
        "a hovered submenu row",
    )?;
    let point = Point::new(quit.x + 8.0, quit.center_y());
    hover(&mut window, point);
    check(&mut window, at(point), quit, WidgetState::HOVER, "hovered")?;
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(point),
    );
    check(
        &mut window,
        at(point),
        quit,
        WidgetState::HOVER | WidgetState::PRESSED,
        "pressed",
    )?;
    Ok(())
}

/// The theme's shadow is drawn outside the panel, and fades to nothing
/// within its reach.
#[test]
fn shadow_outside_the_panel() -> TestResult {
    let r = kde();
    let look = menu_look(&r)?;
    let (mut window, _, menu) = opened(&r)?;
    assert!(look.shadow.is_some(), "kde-breeze states the menu's shadow");
    let shot = shot(&mut window, mouse::Cursor::Unavailable);
    let bottom = menu.items.y + menu.items.height + look.vertical[1];
    let x = menu.items.center_x() as u32;
    let near_edge = window
        .pixel(&shot, 1.0, x, (bottom + 2.0) as u32)
        .ok_or("no pixel")?;
    let far = window
        .pixel(&shot, 1.0, x, (bottom + 60.0) as u32)
        .ok_or("no pixel")?;
    assert_ne!(near_edge, [255, 255, 255], "no shadow under the panel");
    assert_eq!(far, [255, 255, 255], "a shadow 60 px out");
    Ok(())
}

/// A panel's box: `items` grown by kde-breeze's padding and line, 4 above
/// and below (K85, K88).
fn kde_panel(items: Rectangle) -> Rectangle {
    Rectangle {
        y: items.y - 4.0,
        height: items.height + 8.0,
        ..items
    }
}

/// K1's shadow (`kde-more.md`: two layers, y 5 blur 20 alpha 0.22 and y 2
/// blur 10 alpha 0.12, spread -2, corners 5) round `panel`, as the
/// reference computes it at scale 1.
fn k1_round(panel: Rectangle) -> Result<native_theme_test_fixtures::shadow::Shadow, String> {
    use crate::shadow::tests::{kde_cases, physical, reference_of};
    let case = kde_cases()
        .into_iter()
        .find(|case| case.name.starts_with("K1 "))
        .ok_or("no K1 case")?;
    let (part, layers) = physical(
        &case,
        (f64::from(panel.x), f64::from(panel.y)),
        (f64::from(panel.width), f64::from(panel.height)),
        1.0,
    );
    Ok(reference_of(&part, &layers))
}

/// Whether `got` is within two steps of `want`, a colour in 0 to 1.
fn as_reference(got: [u8; 3], want: [f64; 3]) -> bool {
    got.iter()
        .zip(want)
        .all(|(g, w)| (f64::from(*g) - w * 255.0).abs() <= 2.0)
}

/// The faults of `pixels` round the bottom, the left and the right of
/// `panel`, the open menu's in `window` under `r`: each pixel there, the
/// corners' outermost ones too, is the one `iced_aw`'s own menu panel
/// leaves, one quad in `crate::styles::aw::menu`'s style, as 0.8.2 drew it.
fn beside_iced_aws_panel(
    r: &ResolvedTheme,
    window: &Window<'_>,
    pixels: &[u8],
    panel: Rectangle,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let own = crate::styles::aw::menu(r)?(&Theme::Light, iced_aw::style::Status::Active);
    let space = iced_widget::Space::new()
        .width(panel.width)
        .height(panel.height);
    let quad =
        iced_widget::container(space).style(move |_: &Theme| iced_widget::container::Style {
            background: Some(own.menu_background),
            border: own.menu_border,
            shadow: own.menu_shadow,
            ..iced_widget::container::Style::default()
        });
    let placed = iced_widget::container(quad).padding(Padding {
        top: panel.y,
        left: panel.x,
        ..Padding::ZERO
    });
    let mut reference = Window::new(placed.into(), SIZE)?;
    let want = reference.shot(1.0);
    let (left, right) = (panel.x as u32, (panel.x + panel.width).ceil() as u32 - 1);
    let (top, bottom) = (panel.y as u32, (panel.y + panel.height).ceil() as u32 - 1);
    let mut faults = Vec::new();
    let mut shaded = 0;
    // The bar's own line lies in the panel's first row.
    for (x, y) in (top + 1..SIZE.height as u32)
        .flat_map(|y| (0..SIZE.width as u32).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let outside = x < left || x > right || y > bottom;
            outside || ((x == left || x == right) && y == bottom)
        })
    {
        let got = window.pixel(pixels, 1.0, x, y).ok_or("no pixel")?;
        let want = reference.pixel(&want, 1.0, x, y).ok_or("no pixel")?;
        shaded += usize::from(want != [255, 255, 255]);
        if !near(got, want) {
            faults.push(format!("({x}, {y}): {got:?}, not {want:?}"));
        }
    }
    let corner = reference.pixel(&want, 1.0, right, bottom);
    if shaded == 0 || corner == Some([255, 255, 255]) {
        faults.push(format!("iced_aw's panel at {panel:?} casts no shadow"));
    }
    Ok(faults)
}

/// Where the theme states no shadow of a menu or a popover, the panel of a
/// bar's menu, of its submenu and of a context menu casts `iced_aw`'s own,
/// round its rounded corners, as in 0.8.2.
#[test]
fn a_menu_with_no_stated_shadow_casts_iced_aws_round_its_corners() -> TestResult {
    let mut faults = Vec::new();
    for preset in [Preset::Material3, Preset::Ios13] {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        let look = menu_look(&r)?;
        assert!(look.shadow.is_none(), "{preset:?} states no menu shadow");
        let radius = look.source.frame_radius.unwrap_or_default();
        assert!(radius >= 4.0, "{preset:?} rounds the panel");
        let mut check = |what: &str, window: &Window<'_>, pixels: &[u8], panel: Rectangle| {
            let found = beside_iced_aws_panel(&r, window, pixels, panel)?;
            if let Some(first) = found.first() {
                faults.push(format!(
                    "{preset:?}, {what}: {} pixels, {first}",
                    found.len()
                ));
            }
            Ok::<_, Box<dyn std::error::Error>>(())
        };

        let (mut window, _, menu) = opened(&r)?;
        let (panel, _) = panel_of(menu.items, look.vertical, look.popup_placement);
        let pixels = shot(&mut window, mouse::Cursor::Unavailable);
        check("the bar's menu", &window, &pixels, panel)?;

        let mut window = context_window(&r)?;
        right_click(&mut window, Point::new(100.0, 60.0));
        let (panel, _) = context_open(&mut window).ok_or("not open")?;
        let pixels = shot(&mut window, mouse::Cursor::Unavailable);
        check("the context menu", &window, &pixels, panel)?;

        let deeper = vec![Entry::new(&r, "One").on_press_maybe(Some(()))];
        let entries = vec![
            Entry::new(&r, "Recent").submenu(deeper),
            Entry::new(&r, "Close").on_press_maybe(Some(())),
        ];
        let mut window = bar_of(&r, entries)?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let parent = open(&mut window).into_iter().next().ok_or("not open")?;
        let recent = *parent.rows.first().ok_or("no row")?;
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
        let _ = click(&mut window, recent.center());
        let menus = open(&mut window);
        let items = menus.get(1).ok_or("the submenu is not open")?.items;
        let pixels = shot(&mut window, mouse::Cursor::Unavailable);
        let (x, y) = (items.x + items.width + 1.0, items.center_y());
        let beside = window.pixel(&pixels, 1.0, x as u32, y as u32);
        if beside == Some([255, 255, 255]) {
            faults.push(format!("{preset:?}: no shadow beside the submenu"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// kde-breeze's context menu casts K1's shadow alone, in a band 1 to 20 px
/// under its panel.
#[test]
fn a_context_menus_stated_shadow_is_drawn_alone() -> TestResult {
    let mut window = context_window(&kde())?;
    right_click(&mut window, Point::new(100.0, 60.0));
    let (panel, _) = context_open(&mut window).ok_or("not open")?;
    let shadow = k1_round(panel)?;
    let pixels = shot(&mut window, mouse::Cursor::Unavailable);
    let x = panel.center_x() as i32;
    let bottom = (panel.y + panel.height) as i32;
    for d in 0..20 {
        let y = bottom + d;
        let want = shadow.over([1.0; 3], x, y).ok_or("on the edge")?;
        let got = window
            .pixel(&pixels, 1.0, x as u32, y as u32)
            .ok_or("no pixel")?;
        assert!(
            as_reference(got, want),
            "{} px under: {got:?}, not {want:?}",
            d + 1
        );
    }
    Ok(())
}

/// With a submenu open, the submenu's shadow is K1's: in a band 1 to 20
/// px under it, over the window and the parent's shadow, and in a band 1
/// to 20 px left of it, over the parent's panel, drawn over the parent.
#[test]
fn a_submenus_shadow_is_k1s_over_its_parent_too() -> TestResult {
    let r = kde();
    let entries = vec![
        Entry::new(&r, "Open").on_press_maybe(Some(())),
        Entry::new(&r, "Recent").submenu(vec![
            Entry::new(&r, "A long first entry of the submenu").on_press_maybe(Some(())),
            Entry::new(&r, "two").on_press_maybe(Some(())),
        ]),
        Entry::new(&r, "Close").on_press_maybe(Some(())),
        Entry::new(&r, "Quit").on_press_maybe(Some(())),
    ];
    let mut window = Window::new(
        framed(
            bar(
                &r,
                vec![(title("File"), entries), (title("View"), Vec::new())],
            )?,
            None,
        ),
        Size::new(700.0, 400.0),
    )?;
    let file = *titles(&window).first().ok_or("no title")?;
    let _ = click(&mut window, file.center());
    let parent = open(&mut window).into_iter().next().ok_or("not open")?;
    let recent = *parent.rows.get(1).ok_or("no row")?;
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    let _ = click(&mut window, recent.center());
    let menus = open(&mut window);
    let sub = menus.get(1).ok_or("the submenu is not open")?;
    let (outer, inner) = (kde_panel(parent.items), kde_panel(sub.items));
    let (outer_shadow, inner_shadow) = (k1_round(outer)?, k1_round(inner)?);
    let pixels = shot(&mut window, mouse::Cursor::Unavailable);
    let panel = crate::fill_of(&r.menu.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?;
    let panel = [panel.r, panel.g, panel.b].map(f64::from);
    let x = (inner.x + inner.width - 40.0) as i32;
    let bottom = (inner.y + inner.height) as i32;
    for d in 0..20 {
        let y = bottom + d;
        let under = outer_shadow
            .over([1.0; 3], x, y)
            .ok_or("on the parent's edge")?;
        let want = inner_shadow.over(under, x, y).ok_or("on the edge")?;
        let got = window
            .pixel(&pixels, 1.0, x as u32, y as u32)
            .ok_or("no pixel")?;
        assert!(
            as_reference(got, want),
            "{} px under: {got:?}, not {want:?}",
            d + 1
        );
    }
    // Beside the submenu's foot, on the parent's rows at rest below Recent,
    // whose trailing 27 px hold no text.
    let y = bottom - 10;
    assert!(
        y as f32 > recent.y + recent.height && (y as f32) < outer.y + outer.height - 4.0,
        "the parent's rows at rest lie beside the submenu's foot"
    );
    for d in 1..=20 {
        let x = inner.x as i32 - d;
        let want = inner_shadow.over(panel, x, y).ok_or("on the edge")?;
        let got = window
            .pixel(&pixels, 1.0, x as u32, y as u32)
            .ok_or("no pixel")?;
        assert!(
            as_reference(got, want),
            "{d} px left, over the parent: {got:?}, not {want:?}"
        );
    }
    Ok(())
}

/// A menu taller than its window, which `iced_aw` cuts to a slice, has
/// the theme's shadow beside its panel, scrolled too.
#[test]
fn a_sliced_menu_draws_its_shadow() -> TestResult {
    let r = kde();
    let entries: Vec<_> = (0..30)
        .map(|i| Entry::new(&r, &format!("Row {i}")).on_press_maybe(Some(())))
        .collect();
    let mut window = bar_of(&r, entries)?;
    let file = *titles(&window).first().ok_or("no title")?;
    let _ = click(&mut window, file.center());
    let menu = open(&mut window).into_iter().next().ok_or("not open")?;
    assert!(
        menu.items.y + menu.items.height > SIZE.height,
        "the menu is taller than the window"
    );
    let side = |window: &mut Window<'_>| -> Result<[u8; 3], String> {
        let pixels = shot(window, mouse::Cursor::Unavailable);
        window
            .pixel(
                &pixels,
                1.0,
                (menu.items.x + menu.items.width + 2.0) as u32,
                300,
            )
            .ok_or("no pixel".to_owned())
    };
    assert_ne!(side(&mut window)?, [255, 255, 255], "no shadow beside it");
    let point = Point::new(menu.items.center_x(), 200.0);
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -3.0 },
        }),
        at(point),
    );
    assert_ne!(
        side(&mut window)?,
        [255, 255, 255],
        "no shadow beside it, scrolled"
    );
    Ok(())
}

/// A submenu's panel lies `submenu_offset`'s second number below the top
/// of the row that opened it, its first row the panel's top padding and
/// line, 4, below that: 6 and -2 as stated; -10, which would lift the
/// first row above the row, at -4, the first row level with it.
#[test]
fn a_submenu_lies_its_second_offset_below_its_row() -> TestResult {
    for (stated, drawn) in [(6.0, 6.0), (-2.0, -2.0), (-10.0, -4.0)] {
        let mut r = kde();
        r.menu.submenu_offset = Some([-4.0, stated]);
        let entries = vec![
            Entry::new(&r, "Open").on_press_maybe(Some(())),
            Entry::new(&r, "Recent").submenu(vec![
                Entry::new(&r, "one").on_press_maybe(Some(())),
                Entry::new(&r, "two").on_press_maybe(Some(())),
            ]),
        ];
        let mut window = Window::new(
            framed(
                bar(
                    &r,
                    vec![(title("File"), entries), (title("View"), Vec::new())],
                )?,
                None,
            ),
            Size::new(500.0, 400.0),
        )?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let parent = open(&mut window).into_iter().next().ok_or("not open")?;
        let recent = *parent.rows.get(1).ok_or("no row")?;
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
        let _ = click(&mut window, recent.center());
        let menus = open(&mut window);
        let sub = menus.get(1).ok_or("the submenu is not open")?;
        let first = *sub.rows.first().ok_or("no row")?;
        // The first row ends below the panel's top by the panel's padding
        // and line and its text's row (K181: its line 18 high).
        let top = recent.y + drawn;
        assert_eq!(
            first.y + first.height,
            top + 4.0 + menu_look(&r)?.row_height(18.0),
            "{stated}: the first row {first:?}"
        );
        let pixels = shot(&mut window, mouse::Cursor::Unavailable);
        let x = (sub.items.x + sub.items.width - 20.0) as u32;
        let line = window
            .pixel(&pixels, 1.0, x, top as u32)
            .ok_or("no pixel")?;
        let parent_line = window
            .pixel(
                &pixels,
                1.0,
                parent.items.center_x() as u32,
                (parent.items.y - 4.0) as u32,
            )
            .ok_or("no pixel")?;
        assert_eq!(line, parent_line, "{stated}: the panel's top line");
        let above = window
            .pixel(&pixels, 1.0, x, (top - 1.0) as u32)
            .ok_or("no pixel")?;
        assert_ne!(above, line, "{stated}: the line is the panel's top");
    }
    Ok(())
}

/// What an operation over the open menus finds.
fn operated(window: &mut Window<'_>) -> Result<Found, String> {
    let mut found = Found::default();
    let viewport = Rectangle::with_size(window.size);
    let mut overlay = window
        .element
        .as_widget_mut()
        .overlay(
            &mut window.tree,
            Layout::new(&window.node),
            &window.renderer,
            &viewport,
            Vector::ZERO,
        )
        .ok_or("no overlay")?;
    let node = overlay
        .as_overlay_mut()
        .layout(&window.renderer, window.size);
    overlay
        .as_overlay_mut()
        .operate(Layout::new(&node), &window.renderer, &mut found);
    Ok(found)
}

/// A shortcut is laid in `menu.shortcut`'s stated size, the label's where
/// it states none: kde-breeze's shortcut at 20 px is a third wider at
/// least than at the label's 13.
#[test]
fn the_shortcut_takes_its_stated_size() -> TestResult {
    let width = |r: &ResolvedTheme| -> Result<f32, String> {
        let mut window = bar_of(r, file_rows(r)).map_err(|error| error.to_string())?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        operated(&mut window)?
            .texts
            .iter()
            .find(|(_, text)| text == "Ctrl+Q")
            .map(|(bounds, _)| bounds.width)
            .ok_or("no shortcut".to_owned())
    };
    let plain = kde();
    assert!(
        !plain
            .menu
            .shortcut(WidgetState::NONE)
            .stated
            .contains(native_theme::TextStated::SIZE_PX)
            || plain.menu.shortcut(WidgetState::NONE).size_px
                == plain.menu.item_label(WidgetState::NONE).size_px,
        "kde-breeze's shortcut is the label's size"
    );
    let patch =
        native_theme::ThemePatch::from_toml("[[widgets.menu.rules]]\nshortcut.size_px = 20.0\n")?;
    let large = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    assert_eq!(large.menu.shortcut(WidgetState::NONE).size_px, 20.0);
    let (plain, large) = (width(&plain)?, width(&large)?);
    assert!(large > plain * 1.3, "{large} at 20 px, {plain} at 13");
    Ok(())
}

/// A bar of a theme stating no wait keeps its record of drawn
/// rows to the rows of one frame, however often an open menu is redrawn.
#[test]
fn an_open_menu_records_one_frame_of_rows() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.timings.menu_hover_open_ms = None;
    let spots = Spots::default();
    let element = bar_recording(
        &r,
        vec![(title("File"), file_rows(&r)), (title("View"), Vec::new())],
        Vec::new(),
        Rc::clone(&spots),
    )?;
    let mut window = Window::new(framed(element, None), SIZE)?;
    let file = *titles(&window).first().ok_or("no title")?;
    let _ = click(&mut window, file.center());
    for _ in 0..50 {
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
    }
    let rows = spots.borrow().rows.len();
    assert!(rows > 0 && rows <= file_rows(&r).len(), "{rows} rows");
    Ok(())
}

/// A menu closed and opened again waits again before it opens a submenu
/// under the pointer: File, Recent opened after the wait, the menus
/// closed by a click outside, File again, Recent hovered: still one menu
/// open at once.
#[test]
fn a_reopened_menu_waits_again() -> TestResult {
    use std::time::Duration;
    let r = kde();
    let entries = || {
        vec![
            Entry::new(&r, "Open").on_press_maybe(Some(())),
            Entry::new(&r, "Recent").submenu(vec![Entry::new(&r, "one").on_press_maybe(Some(()))]),
        ]
    };
    let mut window = bar_of(&r, entries())?;
    let file = *titles(&window).first().ok_or("no title")?;
    let rest = |window: &mut Window<'_>| -> Result<usize, String> {
        let _ = click(window, file.center());
        let _ = shot(window, mouse::Cursor::Unavailable);
        let parent = open(window).into_iter().next().ok_or("not open")?;
        let point = parent.rows.get(1).ok_or("no row")?.center();
        let _ = send(
            window,
            Event::Mouse(mouse::Event::CursorMoved { position: point }),
            at(point),
        );
        let start = iced_core::time::Instant::now();
        let mut counts = Vec::new();
        for after in [0, 160] {
            let _ = send(
                window,
                Event::Window(window::Event::RedrawRequested(
                    start + Duration::from_millis(after),
                )),
                at(point),
            );
            let _ = shot(window, at(point));
            counts.push(open(window).len());
        }
        match counts.as_slice() {
            [1, 2] => Ok(2),
            _ => Err(format!("menus open at 0 and 160 ms: {counts:?}")),
        }
    };
    rest(&mut window)?;
    let outside = Point::new(SIZE.width - 10.0, SIZE.height - 10.0);
    let _ = click(&mut window, outside);
    assert_eq!(open(&mut window).len(), 0, "closed by a click outside");
    rest(&mut window)?;
    Ok(())
}

/// The shadow lies outside the panel only: a bar a fraction of a pixel in
/// from the window's edge opens File with every pixel wholly inside its
/// panel, its line included, as without the shadow (`menu.panel` shadows
/// patched none), but in the rounded corners, which the shadow shows
/// through, and on the columns the line's inner edge crosses, which the
/// two ways of laying the line cover within 5 steps of each other.
#[test]
fn the_shadow_leaves_the_panel_alone_at_a_fractional_place() -> TestResult {
    let drawn = |r: &ResolvedTheme| -> Result<(Vec<u8>, Rectangle), String> {
        let element = bar(
            r,
            vec![(title("File"), file_rows(r)), (title("View"), Vec::new())],
        )
        .map_err(|error| error.to_string())?;
        let mut window = Window::new(
            iced_widget::container(element)
                .padding(Padding {
                    left: 20.37,
                    ..Padding::new(20.0)
                })
                .into(),
            SIZE,
        )?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let menu = open(&mut window).into_iter().next().ok_or("not open")?;
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
        Ok((shot(&mut window, mouse::Cursor::Unavailable), menu.items))
    };
    let r = kde();
    let patch =
        native_theme::ThemePatch::from_toml("[[widgets.menu.rules]]\npanel.shadows = \"none\"\n")?;
    let mut bare = r.clone();
    bare.apply_patch(&patch);
    assert!(
        menu_look(&r)?.shadow.is_some(),
        "kde-breeze's menu casts a shadow"
    );
    assert!(
        menu_look(&bare)?.shadow.is_none(),
        "the patched menu casts none"
    );
    let ((with, items), (without, _)) = (drawn(&r)?, drawn(&bare)?);
    assert!(items.x.fract() > 0.1, "the panel at {} is whole", items.x);
    let window = Window::new(title("x"), SIZE)?;
    let panel = kde_panel(items);
    let mut differ = Vec::new();
    // Each pixel wholly inside the panel and clear of its rounded corners
    // (kde-breeze's 5.0005: the path's 4.5 and its 0.5005 inset, K1).
    let native_theme::CornerRadius::Uniform(radius) =
        r.menu.panel(WidgetState::NONE).corners.radius
    else {
        return Err("kde-breeze's menu states one radius".into());
    };
    assert_eq!(radius, 5.0005);
    let corner =
        |at: f32, from: f32, length: f32| at < from + radius || at + 1.0 > from + length - radius;
    for y in (panel.y.ceil() as u32)..(panel.y + panel.height).floor() as u32 {
        for x in (panel.x.ceil() as u32)..(panel.x + panel.width).floor() as u32 {
            if corner(x as f32, panel.x, panel.width) && corner(y as f32, panel.y, panel.height) {
                continue;
            }
            let (a, b) = (
                window.pixel(&with, 1.0, x, y),
                window.pixel(&without, 1.0, x, y),
            );
            // The columns the line's inner edge crosses: with the shadow
            // the line is laid as one shape under the fill (the ruling on
            // the shadow under an inside line), without it as iced's
            // border, which tiny-skia covers in quarters each its own way.
            let inner_edge =
                x == (panel.x + 1.0) as u32 || x == (panel.x + panel.width - 1.0) as u32;
            let off = a
                .zip(b)
                .and_then(|(a, b)| a.iter().zip(b).map(|(a, b)| a.abs_diff(b)).max());
            if a != b && !(inner_edge && off <= Some(5)) {
                differ.push((x, y, a, b));
            }
        }
    }
    assert!(
        differ.is_empty(),
        "{} pixels of the panel {panel:?} differ under the shadow, first {:?}",
        differ.len(),
        differ.first()
    );
    Ok(())
}

/// A click on a row that publishes a message closes the menus, as
/// Breeze's do; a click on a disabled row or on a submenu's row does not.
#[test]
fn a_click_on_a_row_closes_the_menu() -> TestResult {
    let r = kde();
    let (mut window, titles, menu) = opened(&r)?;
    let gone = *menu.rows.get(4).ok_or("no row")?;
    assert_eq!(click(&mut window, gone.center()), 0, "the disabled row");
    assert_eq!(open(&mut window).len(), 1, "open after the disabled row");
    let quit = *menu.rows.get(3).ok_or("no row")?;
    assert_eq!(click(&mut window, quit.center()), 1, "Quit's message");
    assert_eq!(open(&mut window).len(), 0, "closed by Quit");
    let file = *titles.first().ok_or("no title")?;
    let entries = vec![
        Entry::new(&r, "Recent").submenu(vec![Entry::new(&r, "one").on_press_maybe(Some(()))]),
    ];
    let mut window = bar_of(&r, entries)?;
    let _ = click(&mut window, file.center());
    let menu = open(&mut window).into_iter().next().ok_or("not open")?;
    let recent = *menu.rows.first().ok_or("no row")?;
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    let _ = click(&mut window, recent.center());
    assert_eq!(open(&mut window).len(), 2, "the submenu's row opens it");
    Ok(())
}

/// A press of any button or of a finger outside every open menu and the bar
/// closes the menus at the press up to the bar, as `QMenu` was read to;
/// not measured for a bar's menus (K705 and K706 measured a context
/// menu's; the `(KDE K243)` entry of claims read in Qt's code).
#[test]
fn a_press_outside_the_menus_closes_them() -> TestResult {
    let r = kde();
    let presses: [fn(Point) -> Event; 3] = [
        |_| Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        |_| Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        |position| {
            let id = touch::Finger(0);
            Event::Touch(touch::Event::FingerPressed { id, position })
        },
    ];
    for press in presses {
        let (mut window, _, menu) = opened(&r)?;
        let outside = Point::new(
            menu.items.x + menu.items.width + 40.0,
            menu.items.y + menu.items.height / 2.0,
        );
        let press = press(outside);
        let what = format!("closed by {press:?}");
        let _ = send_told(&mut window, press, at(outside));
        assert_eq!(open(&mut window).len(), 0, "{what}");
    }
    Ok(())
}

/// Where the theme states no `menu.interaction`, a bar's menus take presses
/// and releases as `iced_aw`'s: presses outside them reach `iced_aw`, whose
/// menus stay open while the pointer is within 50 px of them, through a
/// right press and a left click there (iced_aw 0.14.1
/// `src/widget/menu/menu_tree.rs`, `Menu::update`, its
/// `safe_bounds_margin`), and close as the pointer moves past that margin
/// (`RecEvent::Close`); and a press released over another row acts on
/// neither row.
#[test]
fn without_the_menus_rule_presses_and_releases_are_iced_aws() -> TestResult {
    let mut r = kde();
    r.menu.interaction = None;
    let (mut window, _, menu) = opened(&r)?;
    let outside = Point::new(
        menu.items.x + menu.items.width + 40.0,
        menu.items.y + menu.items.height / 2.0,
    );
    let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
    let _ = send_told(&mut window, right, at(outside));
    assert_eq!(open(&mut window).len(), 1, "a right press outside");
    let _ = click(&mut window, outside);
    assert_eq!(open(&mut window).len(), 1, "a left click 40 outside");
    let far = Point::new(menu.items.x + menu.items.width + 160.0, outside.y);
    hover(&mut window, far);
    assert_eq!(open(&mut window).len(), 0, "the pointer 160 outside");
    let (mut window, _, menu) = opened(&r)?;
    let row = |at: usize| menu.rows.get(at).map(|row| row.center()).ok_or("no row");
    assert_eq!(drag(&mut window, row(0)?, row(3)?), 0, "Open to Quit");
    Ok(())
}

/// A click in an open menu on none of its items closes the menus without
/// acting, as `QMenu` was read to on a release over no action (not
/// measured: the `(KDE K243)` entry of claims read in Qt's code): in
/// the panel's side padding beside a disabled row, a
/// separator, a row that publishes and a submenu's row, in the panel's top
/// padding, and above a submenu's first row; a click on a separator or a
/// disabled row keeps them open, as Qt's over such an action.
#[test]
fn a_click_on_no_item_closes_the_menu() -> TestResult {
    let mut r = kde();
    r.menu.submenu_offset = Some([-4.0, 6.0]);
    let look = menu_look(&r)?;
    let [left, _] = look.inset;
    assert!(left >= 2.0, "kde-breeze's side inset {left}");
    let entries = || {
        let mut rows = file_rows(&r);
        rows.push(
            Entry::new(&r, "Recent").submenu(vec![Entry::new(&r, "one").on_press_maybe(Some(()))]),
        );
        rows
    };
    let opened = |entries| -> Result<(Window<'static>, Open), Box<dyn std::error::Error>> {
        let mut window = bar_of(&r, entries)?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let menu = open(&mut window).into_iter().next().ok_or("not open")?;
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
        Ok((window, menu))
    };
    let (mut window, menu) = opened(entries())?;
    for (row, what) in [(2, "the separator"), (4, "the disabled row")] {
        let bounds = *menu.rows.get(row).ok_or("no row")?;
        assert_eq!(click(&mut window, bounds.center()), 0, "{what}");
        assert_eq!(open(&mut window).len(), 1, "open after {what}");
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
    }
    for (row, what) in [
        (4, "beside the disabled row"),
        (2, "beside the separator"),
        (0, "beside Open"),
        (5, "beside the submenu's row"),
    ] {
        let (mut window, menu) = opened(entries())?;
        let bounds = *menu.rows.get(row).ok_or("no row")?;
        let point = Point::new(bounds.x + left / 2.0, bounds.center_y());
        assert_eq!(click(&mut window, point), 0, "{what}");
        assert_eq!(open(&mut window).len(), 0, "closed by a click {what}");
    }
    let (mut window, menu) = opened(entries())?;
    let point = Point::new(menu.items.center_x(), menu.items.y - look.vertical[0] / 2.0);
    assert_eq!(click(&mut window, point), 0, "the top padding");
    assert_eq!(
        open(&mut window).len(),
        0,
        "closed by a click in the top padding"
    );
    let (mut window, menu) = opened(entries())?;
    let recent = *menu.rows.get(5).ok_or("no row")?;
    let _ = click(&mut window, recent.center());
    let sub = open(&mut window)
        .get(1)
        .map(|sub| sub.items)
        .ok_or("no submenu")?;
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    // The submenu's panel 6 below the row's top, its first row 4 below that.
    let point = Point::new(sub.x + sub.width - 10.0, recent.y + 8.0);
    assert_eq!(
        click(&mut window, point),
        0,
        "above the submenu's first row"
    );
    assert_eq!(
        open(&mut window).len(),
        0,
        "closed above the submenu's first row"
    );
    Ok(())
}

/// The left button pressed at `down` and released at `up`, the pointer
/// moved between; how many messages the release published.
fn drag(window: &mut Window<'_>, down: Point, up: Point) -> usize {
    hover(window, down);
    let _ = send(
        window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(down),
    );
    let _ = send(
        window,
        Event::Mouse(mouse::Event::CursorMoved { position: up }),
        at(up),
    );
    send_told(
        window,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        at(up),
    )
    .1
}

/// A press released elsewhere does as `QMenu` was read to (not measured:
/// the `(KDE K243)` entry of claims read in Qt's code): in the press's
/// menu over another row that publishes, that row acts and the menus
/// close; over a separator or a disabled row nothing happens; from a
/// submenu to its parent menu the menus close without acting; from the
/// parent into its open submenu nothing happens, and the row pressed then
/// acts on no later release alone.
#[test]
fn a_press_released_elsewhere_acts_as_qt_does() -> TestResult {
    let r = kde();
    let entries = || {
        let mut rows = file_rows(&r);
        rows.push(
            Entry::new(&r, "Recent").submenu(vec![Entry::new(&r, "one").on_press_maybe(Some(()))]),
        );
        rows
    };
    let opened =
        |with_sub: bool| -> Result<(Window<'static>, Vec<Open>), Box<dyn std::error::Error>> {
            let mut window = bar_of(&r, entries())?;
            let file = *titles(&window).first().ok_or("no title")?;
            let _ = click(&mut window, file.center());
            if with_sub {
                let menu = open(&mut window).into_iter().next().ok_or("not open")?;
                let recent = *menu.rows.get(5).ok_or("no row")?;
                let _ = shot(&mut window, mouse::Cursor::Unavailable);
                let _ = click(&mut window, recent.center());
            }
            let _ = shot(&mut window, mouse::Cursor::Unavailable);
            let menus = open(&mut window);
            Ok((window, menus))
        };
    let row = |menus: &[Open], menu: usize, row: usize| -> Result<Point, String> {
        menus
            .get(menu)
            .and_then(|menu| menu.rows.get(row))
            .map(|row| row.center())
            .ok_or_else(|| format!("no row {row} in menu {menu}"))
    };

    let (mut window, menus) = opened(false)?;
    let (open_row, quit) = (row(&menus, 0, 0)?, row(&menus, 0, 3)?);
    assert_eq!(drag(&mut window, open_row, quit), 1, "Quit acts");
    assert_eq!(open(&mut window).len(), 0, "closed by Quit");

    for (to, what) in [(2, "the separator"), (4, "the disabled row")] {
        let (mut window, menus) = opened(false)?;
        let (from, to) = (row(&menus, 0, 0)?, row(&menus, 0, to)?);
        assert_eq!(drag(&mut window, from, to), 0, "{what}");
        assert_eq!(open(&mut window).len(), 1, "open after {what}");
    }

    let (mut window, menus) = opened(true)?;
    assert_eq!(menus.len(), 2, "the submenu open");
    let (one, open_row) = (row(&menus, 1, 0)?, row(&menus, 0, 0)?);
    assert_eq!(drag(&mut window, one, open_row), 0, "from the submenu");
    assert_eq!(open(&mut window).len(), 0, "closed from the submenu");

    let (mut window, menus) = opened(true)?;
    let (open_row, one) = (row(&menus, 0, 0)?, row(&menus, 1, 0)?);
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(open_row),
    );
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::CursorMoved { position: one }),
        at(one),
    );
    let (_, released) = send_told(
        &mut window,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        at(one),
    );
    assert_eq!(released, 0, "into the submenu");
    assert_eq!(
        open(&mut window).len(),
        2,
        "both open after the release in the submenu"
    );
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    let (_, alone) = send_told(
        &mut window,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        at(open_row),
    );
    assert_eq!(alone, 0, "a release alone over the row pressed before");
    Ok(())
}

/// From right to left a bar at the window's right, its open menu and a
/// submenu are the left-to-right ones at its left mirrored: the first title
/// the rightmost, each row's parts as far from the other edge, the
/// submenu's arrow pointing left and the submenu at the left (K246).
#[test]
fn menus_are_mirrored_from_right_to_left() -> TestResult {
    use crate::widgets::mirrored;
    use native_theme::Direction;
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let one = |direction| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
            let mut r = still(mirrored::theme(preset, direction));
            // kde-breeze states no submenu offset from right to left under
            // KWin Wayland, where no probe measured it (core round 61): the
            // mirror is compared at the offset it states from left to right.
            if r.menu.submenu_offset.is_none() {
                r.menu.submenu_offset = mirrored::theme(preset, Direction::Ltr).menu.submenu_offset;
            }
            let entry = |label| Entry::new(&r, label).on_press_maybe(Some(()));
            let entries = vec![
                entry("ooo").icon(mirrored::square()).shortcut("xo"),
                entry("oo").check(Some(CheckKind::Radio(true))),
                entry("o").check(Some(CheckKind::Check(false))),
                separator(&r),
                section(&r, "oo"),
                Entry::new(&r, "oooo").submenu(vec![entry("oooooo"), entry("o")]),
            ];
            let titled = vec![(title("ooo"), entries), (title("o"), vec![entry("o")])];
            let side = match direction {
                Direction::Rtl => alignment::Horizontal::Right,
                _ => alignment::Horizontal::Left,
            };
            let bar = iced_widget::container(bar(&r, titled)?)
                .width(Length::Fill)
                .align_x(side)
                .padding(20.0);
            let mut window = Window::new(bar.into(), SIZE)?;
            let first = titles(&window);
            let first = match direction {
                Direction::Rtl => first.last(),
                _ => first.first(),
            };
            let _ = click(&mut window, first.ok_or("no title")?.center());
            let menu = open(&mut window).into_iter().next().ok_or("not open")?;
            let _ = shot(&mut window, mouse::Cursor::Unavailable);
            let last = menu.rows.last().ok_or("no row")?;
            let _ = click(&mut window, last.center());
            // GTK's opens at the press, in the frame after it.
            hover(&mut window, last.center());
            assert_eq!(open(&mut window).len(), 2, "{preset:?} {direction:?}");
            Ok(shot(&mut window, mouse::Cursor::Unavailable))
        };
        let (ltr, rtl) = (one(Direction::Ltr)?, one(Direction::Rtl)?);
        let all = Rectangle::with_size(SIZE);
        let width = SIZE.width as usize;
        let turned = mirrored::differing((&ltr, &rtl), width, all, (true, 40));
        let same = mirrored::differing((&ltr, &rtl), width, all, (false, 40));
        // A letter's edges fall elsewhere on the pixels.
        assert!(
            turned * 20 < same,
            "{preset:?}: {turned} pixels off the mirror, {same} changed"
        );
    }
    Ok(())
}

/// [`shot`] of `window` drawn at `scale`, its overlay too; below 1 as
/// [`Window::shot`] takes it, a shot as many physical pixels as the window
/// has logical ones cut back to the window's.
fn shot_at(window: &mut Window<'_>, scale: f32) -> Vec<u8> {
    let viewport = Rectangle::with_size(window.size);
    let cursor = mouse::Cursor::Unavailable;
    window.renderer.reset(viewport);
    let style = renderer::Style {
        text_color: Color::BLACK,
    };
    with_scale(Some(scale), || {
        window.element.as_widget().draw(
            &window.tree,
            &mut window.renderer,
            &Theme::Light,
            &style,
            Layout::new(&window.node),
            cursor,
            &viewport,
        );
        if let Some(mut overlay) = window.element.as_widget_mut().overlay(
            &mut window.tree,
            Layout::new(&window.node),
            &window.renderer,
            &viewport,
            Vector::ZERO,
        ) {
            let node = overlay
                .as_overlay_mut()
                .layout(&window.renderer, window.size);
            window.renderer.with_layer(viewport, |renderer| {
                overlay.as_overlay().draw(
                    renderer,
                    &Theme::Light,
                    &style,
                    Layout::new(&node),
                    cursor,
                );
            });
        }
    });
    let physical = Size::new(
        (window.size.width * scale).round() as u32,
        (window.size.height * scale).round() as u32,
    );
    let full = Size::new(
        physical.width.max(window.size.width.ceil() as u32),
        physical.height.max(window.size.height.ceil() as u32),
    );
    let shot = window.renderer.screenshot(full, scale, Color::WHITE);
    let (stride, width) = (full.width as usize * 4, physical.width as usize * 4);
    shot.chunks(stride)
        .take(physical.height as usize)
        .flat_map(|row| row.iter().take(width).copied())
        .collect()
}

/// Below scale 1 a bar's open menu is a window of its own in KDE, laid by
/// rule WIN: its panel from the device pixel r(s × x), r(s × width) device
/// pixels wide (K132-cont), its line on the first and the last of them
/// alike; at 0.75 from x 20.8, s × x 15.6, the panel lies on 16 to 165
/// (200 wide is 150), where at its logical place the left line would lie
/// across 15 and 16 and the right one across 164 and 165.
#[test]
fn below_one_a_bars_menu_is_laid_as_a_window() -> TestResult {
    let r = kde();
    let element = bar(
        &r,
        vec![(title("File"), file_rows(&r)), (title("View"), Vec::new())],
    )?;
    laid_as_a_window(element)
}

/// Below scale 1 the menu of [`panel`] in an application's own `MenuBar`,
/// paired with [`style`], is laid as a window as a bar's is: `iced_aw`
/// paints no panel, and the first entry drawn paints it, its box from the
/// entries' heights, at 0.75 from x 20.8 on 16 to 165.
#[test]
fn below_one_an_own_bars_menu_is_laid_as_a_window() -> TestResult {
    let r = kde();
    let file = Item::with_menu(
        iced_widget::button(title("File")).on_press(()),
        panel(&r, file_rows(&r))?.ok_or("no menu")?,
    );
    let element: El<'_> = MenuBar::new(vec![file]).style(style(&r)?).into();
    laid_as_a_window(element)
}

/// Below scale 1 the rows of a bar's menu are where they are drawn, moved
/// with the panel laid as a window: the pointer between where `iced_aw`
/// laid Quit's foot and where it is drawn lights Quit, as drawn, and a
/// click there acts on Quit, not on the disabled row `iced_aw` laid there.
#[test]
fn below_one_the_pointer_meets_the_rows_as_drawn() -> TestResult {
    let r = kde();
    let look = menu_look(&r)?;
    let scale = 0.75_f32;
    let s = crate::scale::device_scale(scale);
    for top in [20.0_f32, 21.0, 22.0, 23.0] {
        let element = bar(&r, vec![(title("File"), file_rows(&r))])?;
        let mut window = Window::new(
            iced_widget::container(element)
                .padding(Padding {
                    top,
                    ..Padding::new(20.0)
                })
                .into(),
            SIZE,
        )?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let menu = open(&mut window).into_iter().next().ok_or("not open")?;
        let panel = menu.items.y - look.vertical[0];
        let moved = ((s * f64::from(panel) + 0.5).floor() / s) as f32 - panel;
        if moved < 0.3 {
            continue;
        }
        let quit = *menu.rows.get(3).ok_or("no row")?;
        let open_row = *menu.rows.first().ok_or("no row")?;
        let foot = quit.y + quit.height;
        let point = Point::new(quit.center_x(), foot + moved / 2.0);
        hover(&mut window, point);
        let _ = shot_at(&mut window, scale);
        hover(&mut window, point);
        let shot = shot_at(&mut window, scale);
        let device = |v: f32| (s * f64::from(v)) as u32;
        let x = device(quit.center_x() - 30.0);
        let lit = window
            .pixel(&shot, scale, x, device(quit.center_y() + moved))
            .ok_or("no pixel")?;
        let rest = window
            .pixel(&shot, scale, x, device(open_row.center_y() + moved))
            .ok_or("no pixel")?;
        let differ = lit.iter().zip(rest).map(|(a, b)| a.abs_diff(b)).max();
        assert!(
            differ > Some(10),
            "Quit {lit:?} not lit as Open at rest {rest:?}"
        );
        assert_eq!(click(&mut window, point), 1, "the click acts on Quit");
        return Ok(());
    }
    Err("no padding moves the panel down".into())
}

/// The title a bar draws open: `None` while the bar is closed; `Err` where
/// the window holds no enabled bar.
fn open_title(window: &Window<'_>) -> Result<Option<usize>, &'static str> {
    fn find(tree: &Tree) -> Option<Option<usize>> {
        if tree.tag == tree::Tag::of::<Wait>() {
            return Some(tree.state.downcast_ref::<Wait>().title);
        }
        tree.children.iter().find_map(find)
    }
    find(&window.tree).ok_or("no bar")
}

/// Whether the bar holds the keyboard focus ([`Wait`]).
fn bar_focus(window: &Window<'_>) -> Result<bool, &'static str> {
    fn find(tree: &Tree) -> Option<bool> {
        if tree.tag == tree::Tag::of::<Wait>() {
            return tree.state.downcast_ref::<Wait>().focus.into();
        }
        tree.children.iter().find_map(find)
    }
    find(&window.tree).ok_or("no bar")
}

/// The bar of File (one row) and View (no entries), and their titles.
fn file_and_view(r: &ResolvedTheme) -> Result<(Window<'static>, Rectangle, Rectangle), String> {
    let rows = vec![Entry::new(r, "Open").on_press_maybe(Some(()))];
    let element = bar(r, vec![(title("File"), rows), (title("View"), Vec::new())])
        .map_err(|e| format!("{e:?}"))?;
    let window = Window::new(framed(element, None), SIZE).map_err(|e| e.to_string())?;
    let [file, view] = titles(&window)[..] else {
        return Err("not two titles".into());
    };
    Ok((window, file, view))
}

/// A press of the left button at `point`, with no release.
fn press_at(window: &mut Window<'_>, point: Point) {
    let _ = send(
        window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(point),
    );
}

/// Escape pressed with the pointer at `point`.
fn escape(window: &mut Window<'_>, point: Point) {
    let _ = send(
        window,
        crate::widgets::drop_down::tests::key_event(
            iced_core::keyboard::Key::Named(iced_core::keyboard::key::Named::Escape),
            None,
            false,
        ),
        at(point),
    );
}

/// The colour of `title` drawn now, the pointer away.
fn title_pixel(window: &mut Window<'_>, title: Rectangle) -> Result<[u8; 3], String> {
    let shot = shot(window, mouse::Cursor::Unavailable);
    window
        .pixel(&shot, 1.0, (title.x + 3.0) as u32, title.center_y() as u32)
        .ok_or_else(|| "no pixel".to_owned())
}

/// A click on a title with no entries opens nothing and lights the title
/// as an open one, and it stays lit, as KDE's bar (K555, K556): `iced_aw`
/// cannot lay out a menu with no entries (`Menu::layout` indexes its first
/// entry), and [`panel`] gives none. A second click on it, a press off the
/// bar, the pointer leaving the bar and Escape (the bar has no keys yet)
/// leave it lit; the pointer onto File opens File's menu with no click,
/// File lit as View was, and Escape then closes it and clears the bar.
#[test]
fn an_empty_title_clicked_stays_lit_as_kdes() -> TestResult {
    let r = kde();
    assert!(panel::<(), iced::Renderer>(&r, Vec::new())?.is_none());
    let (mut window, file, view) = file_and_view(&r)?;
    let off = Point::new(SIZE.width - 10.0, SIZE.height - 10.0);
    let at_rest = title_pixel(&mut window, view)?;
    let _ = click(&mut window, view.center());
    assert_eq!(open(&mut window).len(), 0, "the empty title's menu");
    assert_eq!(open_title(&window)?, Some(1), "View drawn open");
    let lit = title_pixel(&mut window, view)?;
    assert_ne!(lit, at_rest, "View lit");
    let _ = click(&mut window, view.center());
    assert_eq!(open_title(&window)?, Some(1), "after a second click");
    press_at(&mut window, off);
    assert_eq!(open_title(&window)?, Some(1), "after a press off the bar");
    hover(&mut window, off);
    assert_eq!(open_title(&window)?, Some(1), "with the pointer gone");
    escape(&mut window, off);
    assert_eq!(open_title(&window)?, Some(1), "after Escape");
    assert_eq!(title_pixel(&mut window, view)?, lit, "View still lit");
    hover(&mut window, file.center());
    assert_eq!(open(&mut window).len(), 1, "File's menu at the hover");
    assert_eq!(open_title(&window)?, Some(0), "File drawn open");
    assert_eq!(title_pixel(&mut window, file)?, lit, "File lit as View");
    escape(&mut window, file.center());
    assert_eq!(open(&mut window).len(), 0, "File's menu after Escape");
    assert_eq!(open_title(&window)?, None, "the bar cleared");
    Ok(())
}

/// With File's menu open, the pointer onto View, which has no entries,
/// closes File's menu at once, lights View and opens nothing; a press off
/// the bar, on View, and the pointer leaving change nothing, and Escape
/// clears the bar, as KDE's (K557).
#[test]
fn an_empty_title_hovered_from_an_open_menu_closes_it() -> TestResult {
    let r = kde();
    let (mut window, file, view) = file_and_view(&r)?;
    let off = Point::new(SIZE.width - 10.0, SIZE.height - 10.0);
    let _ = click(&mut window, file.center());
    assert_eq!(open(&mut window).len(), 1, "File's menu");
    let lit = title_pixel(&mut window, file)?;
    hover(&mut window, view.center());
    assert_eq!(open(&mut window).len(), 0, "no menu after the hover");
    assert_eq!(open_title(&window)?, Some(1), "View drawn open");
    assert_eq!(title_pixel(&mut window, view)?, lit, "View lit as File was");
    for point in [off, view.center()] {
        press_at(&mut window, point);
        assert_eq!(open_title(&window)?, Some(1), "after a press at {point:?}");
    }
    hover(&mut window, off);
    assert_eq!(open_title(&window)?, Some(1), "with the pointer gone");
    escape(&mut window, off);
    assert_eq!(open_title(&window)?, None, "the bar cleared");
    Ok(())
}

/// Below scale 1 the submenu a pointer opens in a bar's menu is that of the
/// row drawn under it: on the strip between where `iced_aw` laid Old's
/// foot and where Old is drawn, moved with the panel laid as a window, a
/// click opens Old's submenu of two rows, not that of Recent, of one row,
/// which `iced_aw` laid there.
#[test]
fn below_one_a_pointer_opens_the_submenu_of_the_row_drawn_under_it() -> TestResult {
    let r = kde();
    let look = menu_look(&r)?;
    let scale = 0.75_f32;
    let s = crate::scale::device_scale(scale);
    let row = |label: &str| Entry::new(&r, label).on_press_maybe(Some(()));
    for top in [20.0_f32, 21.0, 22.0, 23.0] {
        let rows = vec![
            row("Open"),
            Entry::new(&r, "Old").submenu(vec![row("a"), row("b")]),
            Entry::new(&r, "Recent").submenu(vec![row("c")]),
            row("Quit"),
        ];
        let element = bar(&r, vec![(title("File"), rows)])?;
        let mut window = Window::new(
            iced_widget::container(element)
                .padding(Padding {
                    top,
                    ..Padding::new(20.0)
                })
                .into(),
            SIZE,
        )?;
        let file = *titles(&window).first().ok_or("no title")?;
        let _ = click(&mut window, file.center());
        let menu = open(&mut window).into_iter().next().ok_or("not open")?;
        let panel = menu.items.y - look.vertical[0];
        let moved = ((s * f64::from(panel) + 0.5).floor() / s) as f32 - panel;
        if moved < 0.3 {
            continue;
        }
        let old = *menu.rows.get(1).ok_or("no row")?;
        let point = Point::new(old.center_x(), old.y + old.height + moved / 2.0);
        let _ = shot_at(&mut window, scale);
        let _ = click(&mut window, point);
        let menus = open(&mut window);
        let sub = menus.get(1).ok_or("no submenu open")?;
        assert_eq!(sub.rows.len(), 2, "Old's submenu, not Recent's");
        return Ok(());
    }
    Err("no padding moves the panel down".into())
}

/// The menu of [`panel`] in an application's bar, taller than the window,
/// scrolled past all it drew in one step: its panel is painted in the next
/// frame too, its line on the column left of which the window's ground
/// lies.
#[test]
fn a_panel_scrolled_past_its_last_frame_is_painted() -> TestResult {
    let r = kde();
    let rows = (0..40)
        .map(|i| Entry::new(&r, &format!("Row {i}")).on_press_maybe(Some(())))
        .collect();
    let file = Item::with_menu(
        iced_widget::button(title("File")).on_press(()),
        panel(&r, rows)?.ok_or("no menu")?,
    );
    let element = MenuBar::new(vec![file]).style(style(&r)?);
    let padded = iced_widget::container(element).padding(20.0);
    let mut window = Window::new(padded.into(), SIZE)?;
    let file = *titles(&window).first().ok_or("no title")?;
    let _ = click(&mut window, file.center());
    let menu = open(&mut window).into_iter().next().ok_or("not open")?;
    assert!(menu.items.height > 2.0 * SIZE.height, "{:?}", menu.items);
    assert!(menu.items.x >= 1.0, "{:?}", menu.items);
    let _ = shot_at(&mut window, 1.0);
    let over = Point::new(menu.items.center_x(), SIZE.height / 2.0);
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -100.0 },
        }),
        at(over),
    );
    let shot = shot_at(&mut window, 1.0);
    let x = menu.items.x as u32;
    let y = (SIZE.height / 2.0) as u32;
    let line = window.pixel(&shot, 1.0, x, y).ok_or("no pixel")?;
    let ground = window.pixel(&shot, 1.0, x - 1, y).ok_or("no pixel")?;
    let differ = line.iter().zip(ground).map(|(a, b)| a.abs_diff(b)).max();
    assert!(
        differ > Some(10),
        "the line {line:?} as the ground {ground:?}: no panel"
    );
    Ok(())
}

/// The bar `element`, in a window 20.8 in from the left, its first title's
/// menu open, drawn at 0.75: the panel lies on the device columns 16 to
/// 165 (the 165 checked where the face is static Noto Sans Regular), its
/// line on the first and the last of them alike, neither beside
/// them (more than 2 steps from the line's pixel: the shadow beside it is
/// 10 lighter than Qt's pen on the panel's column under kde-breeze).
fn laid_as_a_window(element: El<'_>) -> TestResult {
    let mut window = Window::new(
        iced_widget::container(element)
            .padding(Padding {
                left: 20.8,
                ..Padding::new(20.0)
            })
            .into(),
        SIZE,
    )?;
    let file = *titles(&window).first().ok_or("no title")?;
    let _ = click(&mut window, file.center());
    let menu = open(&mut window).into_iter().next().ok_or("not open")?;
    let scale = 0.75_f32;
    let _ = shot_at(&mut window, scale);
    let shot = shot_at(&mut window, scale);
    let s = crate::scale::device_scale(scale);
    let first = (s * f64::from(menu.items.x) + 0.5).floor() as u32;
    let wide = (s * f64::from(menu.items.width) + 0.5).floor() as u32;
    assert_eq!(first, 16, "the panel {:?}", menu.items);
    // The panel is as wide as `menu.width_columns`' rule makes it of its
    // rows' texts: 200 in Noto Sans.
    match crate::widgets::drop_down::tests::not_static_noto_sans()? {
        Some(reason) => println!("skipped: the panel 150 wide: {reason}"),
        None => assert_eq!(wide, 150, "the panel {:?}", menu.items),
    }
    let row = (s * f64::from(menu.items.center_y())) as u32;
    let at = |x: u32| window.pixel(&shot, scale, x, row).ok_or("no pixel");
    let last = first + wide - 1;
    let (left, right) = (at(first)?, at(last)?);
    let fill = at(first + 3)?;
    let differ = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).map(|(a, b)| a.abs_diff(b)).max();
    assert!(
        differ(left, right) <= Some(1),
        "the line on {first} {left:?} and {last} {right:?}"
    );
    assert!(
        differ(left, fill) > Some(10),
        "the line {left:?}, the fill {fill:?}"
    );
    for beside in [first - 1, last + 1] {
        let beside_px = at(beside)?;
        assert!(
            differ(beside_px, left) > Some(2),
            "{beside} {beside_px:?} as the line {left:?}"
        );
    }
    Ok(())
}

/// Q15 and Q18's bar (K573 to K580, K629): File (New, Recent with a
/// submenu of One and Two, Close; where `sd`, a separator and a disabled
/// row before Close), Edit (Undo, Redo), View (no entries), Help
/// (Handbook, About); every row that opens no submenu publishes.
fn q15_bar(r: &ResolvedTheme, sd: bool) -> Result<(Window<'static>, Vec<Rectangle>), String> {
    let row = |label: &'static str| Entry::new(r, label).on_press_maybe(Some(()));
    let recent = Entry::new(r, "Recent").submenu(vec![row("One"), row("Two")]);
    let mut file = vec![row("New"), recent];
    if sd {
        file.push(separator(r));
        file.push(Entry::new(r, "Disabled"));
    }
    file.push(row("Close"));
    let element = bar(
        r,
        vec![
            (title("File"), file),
            (title("Edit"), vec![row("Undo"), row("Redo")]),
            (title("View"), Vec::new()),
            (title("Help"), vec![row("Handbook"), row("About")]),
        ],
    )
    .map_err(|e| format!("{e:?}"))?;
    let window = Window::new(framed(element, None), SIZE).map_err(|e| e.to_string())?;
    let titles = titles(&window);
    if titles.len() != 4 {
        return Err(format!("{} titles", titles.len()));
    }
    Ok((window, titles))
}

/// What the keys lead in the bar ([`Keyed`]).
fn keyed(window: &Window<'_>) -> Result<Option<Keyed>, &'static str> {
    fn find(tree: &Tree) -> Option<Option<Keyed>> {
        if tree.tag == tree::Tag::of::<Wait>() {
            return Some(tree.state.downcast_ref::<Wait>().keyed.clone());
        }
        tree.children.iter().find_map(find)
    }
    find(&window.tree).ok_or("no bar")
}

/// The current row of the deepest open menu, and the rows the open
/// submenus opened from.
fn current(window: &Window<'_>) -> Result<(Vec<usize>, Option<usize>), &'static str> {
    Ok(keyed(window)?.map_or((Vec::new(), None), |keyed| (keyed.chain, keyed.current)))
}

/// `key` pressed with the pointer at `point`, then a frame drawn, as the
/// runtime draws one after each: how many messages the key published.
fn key_at(window: &mut Window<'_>, key: iced_core::keyboard::key::Named, point: Point) -> usize {
    let event = crate::widgets::drop_down::tests::key_event(
        iced_core::keyboard::Key::Named(key),
        None,
        false,
    );
    typed_at(window, event, point)
}

/// `event`, a key's, with the pointer at `point`, then a frame drawn: how
/// many messages it published.
fn typed_at(window: &mut Window<'_>, event: Event, point: Point) -> usize {
    let (_, told) = send_told(window, event, at(point));
    let _ = send(
        window,
        Event::Window(window::Event::RedrawRequested(
            iced_core::time::Instant::now(),
        )),
        at(point),
    );
    let _ = shot(window, at(point));
    told
}

/// File's menu opened by a click on its title, drawn, the pointer left on
/// the title.
fn file_clicked(sd: bool) -> Result<(Window<'static>, Vec<Rectangle>, Point), String> {
    let (mut window, titles) = q15_bar(&kde(), sd)?;
    let file = titles.first().ok_or("no File")?.center();
    let _ = click(&mut window, file);
    let _ = shot(&mut window, at(file));
    Ok((window, titles, file))
}

/// K573: from a click-opened menu with no row current, Down goes to the
/// first row and on, round from the last to the first, Up to the last and
/// back, round from the first; a separator and a disabled row are never
/// current; Recent becomes current without its submenu opening. The
/// current row is the one drawn highlighted.
#[test]
fn down_and_up_walk_the_rows_round_as_kdes() -> TestResult {
    use iced_core::keyboard::key::Named;
    let cases: [(bool, Named, [usize; 5]); 4] = [
        (false, Named::ArrowDown, [0, 1, 2, 0, 1]),
        (false, Named::ArrowUp, [2, 1, 0, 2, 1]),
        (true, Named::ArrowDown, [0, 1, 4, 0, 1]),
        (true, Named::ArrowUp, [4, 1, 0, 4, 1]),
    ];
    for (sd, key, walk) in cases {
        let (mut window, _, file) = file_clicked(sd)?;
        assert_eq!(
            current(&window)?,
            (Vec::new(), None),
            "none current at first"
        );
        for want in walk {
            assert_eq!(key_at(&mut window, key, file), 0);
            assert_eq!(
                current(&window)?,
                (Vec::new(), Some(want)),
                "sd {sd}, {key:?}"
            );
            assert_eq!(open(&mut window).len(), 1, "no submenu opens");
        }
    }
    let (mut window, _, file) = file_clicked(false)?;
    let _ = key_at(&mut window, Named::ArrowDown, file);
    let menu = open(&mut window).into_iter().next().ok_or("no menu")?;
    let [new, recent, ..] = menu.rows[..] else {
        return Err("no rows".into());
    };
    let pixel = |window: &mut Window<'_>, row: Rectangle| {
        let shot = shot(window, at(file));
        window.pixel(&shot, 1.0, (row.x + 4.0) as u32, (row.y + 2.0) as u32)
    };
    let (lit, rest) = (pixel(&mut window, new), pixel(&mut window, recent));
    assert_ne!(lit, rest, "New drawn current");
    let _ = key_at(&mut window, Named::ArrowDown, file);
    assert_eq!(pixel(&mut window, recent), lit, "Recent drawn current");
    assert_eq!(pixel(&mut window, new), rest, "New at rest");
    Ok(())
}

/// K574: with no row current End goes to the last and Home to the first,
/// and Page Up and Page Down change nothing; from a current row Page Up
/// goes to the first and Page Down to the last; the separator and the
/// disabled row are not in the way.
#[test]
fn home_end_and_the_page_keys_as_kdes() -> TestResult {
    use iced_core::keyboard::key::Named;
    for sd in [false, true] {
        let last = if sd { 4 } else { 2 };
        let (mut window, _, file) = file_clicked(sd)?;
        for key in [Named::PageDown, Named::PageUp] {
            let _ = key_at(&mut window, key, file);
            assert_eq!(current(&window)?.1, None, "sd {sd}, {key:?} from none");
        }
        let _ = key_at(&mut window, Named::End, file);
        assert_eq!(current(&window)?.1, Some(last), "sd {sd}: End");
        let _ = key_at(&mut window, Named::Home, file);
        assert_eq!(current(&window)?.1, Some(0), "sd {sd}: Home");
        let _ = key_at(&mut window, Named::PageDown, file);
        assert_eq!(current(&window)?.1, Some(last), "sd {sd}: Page Down");
        let _ = key_at(&mut window, Named::PageUp, file);
        assert_eq!(current(&window)?.1, Some(0), "sd {sd}: Page Up");
    }
    Ok(())
}

/// K576 to K578: Right on Recent opens its submenu at once with One
/// current, Recent still current in File's menu; Down and Up walk the
/// submenu round; Left closes it alone, Recent current; Return on Recent
/// opens it with One current, triggering nothing, and Return on One
/// triggers it and closes every menu, the bar cleared. Escape with the
/// submenu open closes it alone, Recent current; a second closes File's
/// menu and clears the bar. Return with no row current makes New current;
/// Space does nothing, on New nor on One.
#[test]
fn the_submenu_keys_return_space_and_escape_as_kdes() -> TestResult {
    use iced_core::keyboard::key::Named;
    let (mut window, _, file) = file_clicked(false)?;
    assert_eq!(key_at(&mut window, Named::Enter, file), 0);
    assert_eq!(
        current(&window)?,
        (Vec::new(), Some(0)),
        "Return makes New current"
    );
    assert_eq!(open(&mut window).len(), 1);
    let space = crate::widgets::drop_down::tests::key_event(
        iced_core::keyboard::Key::Named(Named::Space),
        Some(" "),
        false,
    );
    assert_eq!(
        send_told(&mut window, space.clone(), at(file)).1,
        0,
        "Space on New"
    );
    assert_eq!(open(&mut window).len(), 1);
    let _ = key_at(&mut window, Named::ArrowDown, file);
    assert_eq!(key_at(&mut window, Named::ArrowRight, file), 0);
    assert_eq!(open(&mut window).len(), 2, "Right opens Recent's submenu");
    assert_eq!(current(&window)?, (vec![1], Some(0)), "One current");
    for (key, want) in [
        (Named::ArrowDown, 1),
        (Named::ArrowDown, 0),
        (Named::ArrowUp, 1),
    ] {
        let _ = key_at(&mut window, key, file);
        assert_eq!(current(&window)?, (vec![1], Some(want)), "{key:?}");
    }
    assert_eq!(send_told(&mut window, space, at(file)).1, 0, "Space on Two");
    let _ = key_at(&mut window, Named::ArrowLeft, file);
    assert_eq!(open(&mut window).len(), 1, "Left closes the submenu");
    assert_eq!(current(&window)?, (Vec::new(), Some(1)), "Recent current");
    let _ = key_at(&mut window, Named::Enter, file);
    assert_eq!(open(&mut window).len(), 2, "Return opens it");
    assert_eq!(current(&window)?, (vec![1], Some(0)));
    let _ = key_at(&mut window, Named::Escape, file);
    assert_eq!(
        open(&mut window).len(),
        1,
        "Escape closes the submenu alone"
    );
    assert_eq!(current(&window)?, (Vec::new(), Some(1)));
    let _ = key_at(&mut window, Named::ArrowRight, file);
    assert_eq!(
        key_at(&mut window, Named::Enter, file),
        1,
        "Return triggers One"
    );
    assert_eq!(open(&mut window).len(), 0, "every menu closed");
    assert_eq!(open_title(&window)?, None, "the bar cleared");

    let (mut window, _, file) = file_clicked(false)?;
    let _ = key_at(&mut window, Named::ArrowDown, file);
    assert_eq!(
        key_at(&mut window, Named::Enter, file),
        1,
        "Return triggers New"
    );
    assert_eq!(open_title(&window)?, None, "the bar cleared");

    let (mut window, _, file) = file_clicked(false)?;
    let _ = key_at(&mut window, Named::ArrowDown, file);
    let _ = key_at(&mut window, Named::Escape, file);
    assert_eq!(open(&mut window).len(), 0, "Escape closes File's menu");
    assert_eq!(open_title(&window)?, None, "the bar cleared");
    Ok(())
}

/// K575, K629: from a click-opened menu Right opens the next title's
/// menu with its first row current, the empty View lit with none open in
/// its turn, round from Help to File; Left the other way, round from File
/// to Help; Right on a plain row of the submenu goes to the next title.
#[test]
fn right_and_left_walk_the_titles_round_as_kdes() -> TestResult {
    use iced_core::keyboard::key::Named;
    let (mut window, _, file) = file_clicked(false)?;
    for (title, menus, first) in [
        (1, 1, Some(0)),
        (2, 0, None),
        (3, 1, Some(0)),
        (0, 1, Some(0)),
        (1, 1, Some(0)),
    ] {
        let _ = key_at(&mut window, Named::ArrowRight, file);
        assert_eq!(open_title(&window)?, Some(title), "Right to {title}");
        assert_eq!(open(&mut window).len(), menus, "Right to {title}");
        assert_eq!(current(&window)?, (Vec::new(), first), "Right to {title}");
    }
    let (mut window, _, file) = file_clicked(false)?;
    for (title, menus) in [(3, 1), (2, 0), (1, 1), (0, 1), (3, 1)] {
        let _ = key_at(&mut window, Named::ArrowLeft, file);
        assert_eq!(open_title(&window)?, Some(title), "Left to {title}");
        assert_eq!(open(&mut window).len(), menus, "Left to {title}");
    }
    let (mut window, _, file) = file_clicked(false)?;
    for key in [Named::ArrowDown, Named::ArrowDown, Named::ArrowRight] {
        let _ = key_at(&mut window, key, file);
    }
    assert_eq!(open(&mut window).len(), 2, "One current in the submenu");
    let _ = key_at(&mut window, Named::ArrowRight, file);
    assert_eq!(open_title(&window)?, Some(1), "Right on One goes to Edit");
    assert_eq!(open(&mut window).len(), 1);
    Ok(())
}

/// K630: right to left the titles stand File, Edit, View, Help from the
/// right edge, and Right goes to the title on the screen's right, Left to
/// the one on its left: from File, Right goes round to Help at the left
/// edge, Left to Edit.
#[test]
fn right_to_left_the_arrows_follow_the_screen() -> TestResult {
    use iced_core::keyboard::key::Named;
    let r = still(
        native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl)),
    );
    for (key, want) in [(Named::ArrowRight, 0), (Named::ArrowLeft, 2)] {
        let (mut window, titles) = q15_bar(&r, false)?;
        let [help, .., file] = titles[..] else {
            return Err("no titles".into());
        };
        assert!(help.x < file.x, "File at the right");
        let _ = click(&mut window, file.center());
        let _ = shot(&mut window, at(file.center()));
        assert_eq!(open_title(&window)?, Some(3), "File open");
        let _ = key_at(&mut window, key, file.center());
        assert_eq!(open_title(&window)?, Some(want), "{key:?}");
        assert_eq!(current(&window)?, (Vec::new(), Some(0)), "{key:?}");
    }
    Ok(())
}

/// K631 and K567: View lit by a click with the bar not holding the
/// keyboard focus takes no key: Right and Left leave it lit. K634 and
/// K635: after a key moved the bar from File's menu to Edit's and Escape
/// closed it, the bar holds the focus with nothing lit, and View lit by a
/// click then takes Right, to Help's menu with Handbook current.
#[test]
fn a_clicked_empty_title_takes_the_arrows_where_the_bar_holds_the_focus() -> TestResult {
    use iced_core::keyboard::key::Named;
    let (mut window, titles) = q15_bar(&kde(), false)?;
    let [file, _, view, _] = titles[..] else {
        return Err("no titles".into());
    };
    let _ = click(&mut window, view.center());
    for key in [Named::ArrowRight, Named::ArrowLeft] {
        let _ = key_at(&mut window, key, view.center());
        assert_eq!(open_title(&window)?, Some(2), "{key:?}: View still lit");
    }

    let (mut window, _) = q15_bar(&kde(), false)?;
    let _ = click(&mut window, file.center());
    let _ = shot(&mut window, at(file.center()));
    let _ = key_at(&mut window, Named::ArrowRight, file.center());
    assert_eq!(open_title(&window)?, Some(1), "Edit's menu");
    let _ = key_at(&mut window, Named::Escape, file.center());
    assert_eq!(open_title(&window)?, None, "nothing lit");
    let _ = key_at(&mut window, Named::ArrowRight, file.center());
    assert_eq!(open_title(&window)?, None, "an idle bar opens nothing");
    let _ = click(&mut window, view.center());
    assert_eq!(open_title(&window)?, Some(2), "View lit");
    let _ = key_at(&mut window, Named::ArrowDown, view.center());
    assert_eq!(open_title(&window)?, Some(2), "Down does nothing");
    let _ = key_at(&mut window, Named::ArrowRight, view.center());
    assert_eq!(open_title(&window)?, Some(3), "Right to Help");
    assert_eq!(current(&window)?, (Vec::new(), Some(0)), "Handbook current");
    Ok(())
}

/// KQ-W-1 to KQ-W-3, on K634's idle bar that holds the keyboard focus, a
/// key having moved it from File's menu to Edit's and Escape closed it: a
/// further Escape stops there, captured, nothing lit; then Left, Right,
/// Down and Return each go on, not captured, nothing opening or lit; Alt
/// alone lights nothing, and Right and Down after it go on likewise.
#[test]
fn an_idle_focused_bar_passes_its_keys_on() -> TestResult {
    use iced_core::keyboard::key::Named;
    let (mut window, titles) = q15_bar(&kde(), false)?;
    let file = titles.first().ok_or("no File")?.center();
    let _ = click(&mut window, file);
    let _ = shot(&mut window, at(file));
    let _ = key_at(&mut window, Named::ArrowRight, file);
    let _ = key_at(&mut window, Named::Escape, file);
    assert_eq!(open_title(&window)?, None, "K634: nothing lit");
    let named = |key: Named| {
        crate::widgets::drop_down::tests::key_event(
            iced_core::keyboard::Key::Named(key),
            None,
            false,
        )
    };
    let (captured, _) = send_told(&mut window, named(Named::Escape), at(file));
    assert!(captured, "KQ-W-1: the further Escape stops at the bar");
    assert_eq!(open_title(&window)?, None, "KQ-W-1: nothing lit");
    for key in [
        Named::ArrowLeft,
        Named::ArrowRight,
        Named::ArrowDown,
        Named::Enter,
    ] {
        let (captured, _) = send_told(&mut window, named(key), at(file));
        assert!(!captured, "KQ-W-2: {key:?} goes on");
        assert_eq!(open_title(&window)?, None, "KQ-W-2: {key:?} opens nothing");
        assert!(open(&mut window).is_empty(), "KQ-W-2: {key:?}: no menu");
    }
    let _ = key_at(&mut window, Named::Alt, file);
    assert_eq!(open_title(&window)?, None, "KQ-W-3: Alt lights nothing");
    for key in [Named::ArrowRight, Named::ArrowDown] {
        let (captured, _) = send_told(&mut window, named(key), at(file));
        assert!(!captured, "KQ-W-3: {key:?} after Alt goes on");
        assert_eq!(open_title(&window)?, None, "KQ-W-3: {key:?} opens nothing");
    }
    Ok(())
}

/// KQ-W-4, K634 (review 39 S2): in a window a [`crate::window_scale`]
/// wraps, a bar that a key moved from a focused text field takes no
/// focus: Alt+F, Right and Escape leave it without it, so a further Escape
/// is the field's and goes on; without the field the same keys leave the
/// bar with the focus and the further Escape stops there (KQ-W-1).
#[test]
fn a_bar_moved_from_a_focused_field_takes_no_focus() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    for with_field in [true, false] {
        let r = kde();
        let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
        let element = mnemonic_bar(
            &r,
            vec![("&File", vec![row("&New")]), ("&Edit", vec![row("&Undo")])],
        )
        .map_err(|e| format!("{e:?}"))?;
        let field = iced_widget::text_input("", "")
            .id(widget::Id::new("field"))
            .on_input(|_| ())
            .width(200.0);
        let column = iced_widget::column![element, field].spacing(40.0);
        let element = crate::window_scale(Some(1.0), framed(column, None));
        let mut window = Window::new(element, SIZE)?;
        let file = titles(&window).first().ok_or("no File")?.center();
        if with_field {
            let _ = click(&mut window, Point::new(file.x + 20.0, file.y + 55.0));
        }
        let _ = typed_at(&mut window, letter("f", Modifiers::ALT), file);
        assert_eq!(
            open_title(&window)?,
            Some(0),
            "{with_field}: Alt+F opens File"
        );
        let _ = key_at(&mut window, Named::ArrowRight, file);
        let _ = shot(&mut window, at(file));
        assert_eq!(
            open_title(&window)?,
            Some(1),
            "{with_field}: Right opens Edit"
        );
        let _ = key_at(&mut window, Named::Escape, file);
        assert_eq!(open_title(&window)?, None, "{with_field}: Escape closes");
        assert_eq!(
            bar_focus(&window)?,
            !with_field,
            "{with_field}: the bar's focus"
        );
        // Review 40, minor 3: the further Escape is the field's, which it
        // unfocuses (iced's text input captures it), or the bar's, kept.
        let focused = window.focused().is_some();
        assert_eq!(focused, with_field, "{with_field}: the field's focus kept");
        let escape = crate::widgets::drop_down::tests::key_event(
            iced_core::keyboard::Key::Named(Named::Escape),
            None,
            false,
        );
        let (captured, _) = send_told(&mut window, escape, at(file));
        assert!(captured, "{with_field}: the further Escape is taken");
        assert!(
            window.focused().is_none(),
            "{with_field}: the further Escape reaches the field"
        );
        assert_eq!(
            bar_focus(&window)?,
            !with_field,
            "{with_field}: the bar keeps its focus"
        );
    }
    Ok(())
}

/// K605, K682, K580, K608 (core's `PassOn`; probe Q25, K694): in a
/// window a [`crate::window_scale`] wraps, a key `File`'s open menu does
/// not take, Alt+H for the Help title, Alt+E for `&Edit`, a plain `h`, an
/// `x` no entry marks, reaches no shortcut of the application and no
/// focused widget: it is used up, captured, so the application sees no
/// key and the focused field types nothing; the menu stays open with its
/// current row. Once Escape has closed the menu the field, focused all
/// along, types `x`.
#[test]
fn a_key_a_bar_s_open_menu_does_not_take_reaches_nothing() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let r = kde();
    let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
    let element = mnemonic_bar(
        &r,
        vec![
            ("&File", vec![row("&New"), row("&Open")]),
            ("&Edit", vec![row("&Undo")]),
            ("&Help", vec![row("&About")]),
        ],
    )
    .map_err(|e| format!("{e:?}"))?;
    let field = iced_widget::text_input("", "")
        .on_input(|_| ())
        .width(200.0);
    let column = iced_widget::column![element, field].spacing(40.0);
    let element = crate::window_scale(Some(1.0), framed(column, None));
    let mut window = Window::new(element, SIZE)?;
    let file = titles(&window).first().ok_or("no File")?.center();
    let _ = click(&mut window, Point::new(file.x + 20.0, file.y + 55.0));
    let _ = typed_at(&mut window, letter("f", Modifiers::ALT), file);
    let _ = shot(&mut window, at(file));
    assert_eq!(open_title(&window)?, Some(0), "Alt+F opens File");
    let before = current(&window)?;
    for (key, modifiers) in [
        ("h", Modifiers::ALT),
        ("e", Modifiers::ALT),
        ("h", Modifiers::empty()),
        ("x", Modifiers::empty()),
    ] {
        let (captured, told) = send_told(&mut window, letter(key, modifiers), at(file));
        assert!(captured, "{key} {modifiers:?}: the application sees no key");
        assert_eq!(told, 0, "{key} {modifiers:?}: the field types nothing");
        assert_eq!(
            open_title(&window)?,
            Some(0),
            "{key} {modifiers:?}: File open"
        );
        assert_eq!(current(&window)?, before, "{key} {modifiers:?}");
    }
    let _ = key_at(&mut window, Named::Escape, file);
    assert_eq!(open_title(&window)?, None, "Escape closes");
    let (_, told) = send_told(&mut window, letter("x", Modifiers::empty()), at(file));
    assert_eq!(told, 1, "the focused field types x");
    Ok(())
}

/// K580: with no mnemonics a letter in an open menu does nothing: the
/// current row stays and nothing is triggered.
#[test]
fn a_letter_without_mnemonics_does_nothing() -> TestResult {
    use iced_core::keyboard::key::Named;
    let (mut window, _, file) = file_clicked(false)?;
    let _ = key_at(&mut window, Named::ArrowDown, file);
    for letter in ["c", "n", "r", "x"] {
        let event = crate::widgets::drop_down::tests::key_event(
            iced_core::keyboard::Key::Character(letter.into()),
            Some(letter),
            false,
        );
        let (captured, told) = send_told(&mut window, event, at(file));
        assert!(captured, "{letter}: the menu's");
        assert_eq!(told, 0, "{letter}");
        assert_eq!(current(&window)?, (Vec::new(), Some(0)), "{letter}");
        assert_eq!(open(&mut window).len(), 1, "{letter}");
    }
    Ok(())
}

/// Probe Q19's bar S1 (kde-more.md K642), every label read with
/// mnemonics: `&File` (`&New`, `&Recent` with a submenu of `&Alpha`,
/// `&Beta`, `&Bravo` and `&Gamma`, `&Open`, `Re&load`), `&Edit` (`&Undo`),
/// `&View` (no entries), `&Help` (`&About`); every row that opens no
/// submenu publishes.
fn s1_bar(r: &ResolvedTheme) -> Result<(Window<'static>, Vec<Rectangle>), String> {
    let row = |label: &'static str| Entry::mnemonic(r, label).on_press_maybe(Some(()));
    let recent = Entry::mnemonic(r, "&Recent").submenu(vec![
        row("&Alpha"),
        row("&Beta"),
        row("&Bravo"),
        row("&Gamma"),
    ]);
    let element = mnemonic_bar(
        r,
        vec![
            (
                "&File",
                vec![row("&New"), recent, row("&Open"), row("Re&load")],
            ),
            ("&Edit", vec![row("&Undo")]),
            ("&View", Vec::new()),
            ("&Help", vec![row("&About")]),
        ],
    )
    .map_err(|e| format!("{e:?}"))?;
    let window = Window::new(framed(element, None), SIZE).map_err(|e| e.to_string())?;
    let titles = titles(&window);
    if titles.len() != 4 {
        return Err(format!("{} titles", titles.len()));
    }
    Ok((window, titles))
}

/// `letter`'s press with `modifiers` held.
fn letter(letter: &str, modifiers: iced_core::keyboard::Modifiers) -> Event {
    crate::widgets::drop_down::tests::held_key(
        iced_core::keyboard::Key::Character(letter.into()),
        Some(letter),
        false,
        modifiers,
    )
}

/// Review 38, S1: a key's character is the one it types with Shift and
/// AltGr applied (`modified_key`), so AltGr+o on a Polish layout, `ó`, is
/// no `o` and opens no `&Open` in an open menu; Alt and Shift with the
/// letter keep it (K603, K607).
#[test]
fn altgr_types_its_own_character() -> TestResult {
    use iced_core::keyboard::{Key, Modifiers};
    let o = Key::Character("o".into());
    assert_eq!(
        mnemonic_key(&o, &Key::Character("ó".into()), Modifiers::empty()),
        Some(MnemonicKey::Char {
            ch: 'ó',
            alt: false,
            shift: false,
        })
    );
    assert_eq!(
        mnemonic_key(
            &o,
            &Key::Character("O".into()),
            Modifiers::SHIFT | Modifiers::ALT
        ),
        Some(MnemonicKey::Char {
            ch: 'O',
            alt: true,
            shift: true,
        })
    );
    let r = in_mode(kde(), Some(native_theme::MnemonicUnderline::Always));
    let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
    let element = mnemonic_bar(&r, vec![("&File", vec![row("&New"), row("&Open")])])
        .map_err(|e| format!("{e:?}"))?;
    let mut window = Window::new(framed(element, None), SIZE)?;
    let file = *titles(&window).first().ok_or("no File")?;
    let _ = click(&mut window, file.center());
    let altgr = Event::Keyboard(iced_core::keyboard::Event::KeyPressed {
        key: o.clone(),
        modified_key: Key::Character("ó".into()),
        physical_key: iced_core::keyboard::key::Physical::Unidentified(
            iced_core::keyboard::key::NativeCode::Unidentified,
        ),
        location: iced_core::keyboard::Location::Standard,
        modifiers: Modifiers::empty(),
        text: Some("ó".into()),
        repeat: false,
    });
    let (_, told) = send_told(&mut window, altgr, mouse::Cursor::Unavailable);
    assert_eq!(told, 0, "AltGr+o triggers nothing");
    let (_, told) = send_told(
        &mut window,
        letter("o", Modifiers::empty()),
        mouse::Cursor::Unavailable,
    );
    assert_eq!(told, 1, "o triggers &Open");
    Ok(())
}

/// K608 (review 38, S3): a disabled entry's letter is no sharer: in an
/// open menu `d` triggers `&Duplicate` at once beside a disabled `&Delete`
/// above it, as the only enabled entry marking the letter, and the menu
/// closes.
#[test]
fn a_disabled_sharer_leaves_the_letter_to_the_enabled_entry() -> TestResult {
    use iced_core::keyboard::Modifiers;
    let r = in_mode(kde(), Some(native_theme::MnemonicUnderline::Always));
    let element = mnemonic_bar(
        &r,
        vec![(
            "&Edit",
            vec![
                Entry::mnemonic(&r, "&Delete"),
                Entry::mnemonic(&r, "&Duplicate").on_press_maybe(Some(())),
            ],
        )],
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut window = Window::new(framed(element, None), SIZE)?;
    let edit = *titles(&window).first().ok_or("no Edit")?;
    let _ = click(&mut window, edit.center());
    assert_eq!(open(&mut window).len(), 1, "Edit's menu is open");
    let (_, told) = send_told(
        &mut window,
        letter("d", Modifiers::empty()),
        mouse::Cursor::Unavailable,
    );
    assert_eq!(told, 1, "d triggers &Duplicate");
    assert!(open(&mut window).is_empty(), "the menu closes");
    Ok(())
}

/// `theme` with the mnemonic mode `mode`.
fn in_mode(
    mut theme: ResolvedTheme,
    mode: Option<native_theme::MnemonicUnderline>,
) -> ResolvedTheme {
    theme.typography.mnemonic_underline = mode;
    theme
}

/// K171, K590, K599, K605: on a closed bar Alt and a title's letter opens
/// its menu with its first row current, in either case; a plain letter,
/// Alt alone and Alt and Shift with the letter open nothing (K603). The
/// keys work under every mode, `Never` too (K595), and under none where the
/// theme states no mode.
#[test]
fn alt_and_a_title_s_letter_opens_its_menu_its_first_row_current() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    use native_theme::MnemonicUnderline;
    let off = Point::new(300.0, 300.0);
    for mode in [
        MnemonicUnderline::WhileAltHeld,
        MnemonicUnderline::Always,
        MnemonicUnderline::Never,
    ] {
        let (mut window, _) = s1_bar(&in_mode(kde(), Some(mode)))?;
        for (key, title) in [("f", 0), ("E", 1), ("h", 3)] {
            assert_eq!(typed_at(&mut window, letter(key, Modifiers::ALT), off), 0);
            assert_eq!(open_title(&window)?, Some(title), "{mode:?}: Alt+{key}");
            assert_eq!(open(&mut window).len(), 1, "{mode:?}: Alt+{key}");
            assert_eq!(
                current(&window)?,
                (Vec::new(), Some(0)),
                "{mode:?}: Alt+{key}"
            );
            let _ = key_at(&mut window, Named::Escape, off);
            assert_eq!(
                open_title(&window)?,
                None,
                "{mode:?}: Escape after Alt+{key}"
            );
        }
        for (event, what) in [
            (letter("f", Modifiers::default()), "f"),
            (
                letter("f", Modifiers::ALT | Modifiers::SHIFT),
                "Alt+Shift+F",
            ),
            (
                crate::widgets::drop_down::tests::held_key(
                    iced_core::keyboard::Key::Named(Named::Alt),
                    None,
                    false,
                    Modifiers::ALT,
                ),
                "Alt",
            ),
        ] {
            let _ = typed_at(&mut window, event, off);
            assert_eq!(open_title(&window)?, None, "{mode:?}: {what}");
        }
    }
    let (mut window, _) = s1_bar(&in_mode(kde(), None))?;
    let _ = typed_at(&mut window, letter("f", Modifiers::ALT), off);
    assert_eq!(open_title(&window)?, None, "no mode, no key");
    Ok(())
}

/// K605 (review 38 must-fix 1): titles sharing a letter take its Alt+letter
/// in turn in the bar's order, round, with Escape closing each menu
/// between: File, Format, Favorites, File; Alt+F again while one is open
/// does nothing.
#[test]
fn titles_sharing_a_letter_open_in_turn_over_escape() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let off = Point::new(300.0, 300.0);
    let r = kde();
    let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
    let element = mnemonic_bar(
        &r,
        vec![
            ("&File", vec![row("&New")]),
            ("&Format", vec![row("&Bold")]),
            ("&Favorites", vec![row("&Add")]),
        ],
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut window = Window::new(framed(element, None), SIZE)?;
    for want in [0, 1, 2, 0] {
        let _ = typed_at(&mut window, letter("f", Modifiers::ALT), off);
        assert_eq!(open_title(&window)?, Some(want), "Alt+F");
        assert_eq!(open(&mut window).len(), 1, "Alt+F: {want}'s menu");
        let _ = typed_at(&mut window, letter("f", Modifiers::ALT), off);
        assert_eq!(open_title(&window)?, Some(want), "Alt+F with it open");
        let _ = key_at(&mut window, Named::Escape, off);
        assert_eq!(open_title(&window)?, None, "Escape");
    }
    Ok(())
}

/// K605: the turn is the letter's own, another letter's Alt+letter between
/// keeping it (`&File`, `&Edit`, `&Format`: Alt+F File, Alt+E Edit, Alt+F
/// Format, Alt+F File), and it goes on in a bar made anew in a new window
/// of the same process: there the first Alt+F opens Format, after File.
#[test]
fn a_letter_s_turn_is_its_own_and_outlives_the_window() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let off = Point::new(300.0, 300.0);
    let r = kde();
    let make = || -> Result<Window<'static>, String> {
        let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
        let element = mnemonic_bar(
            &r,
            vec![
                ("&File", vec![row("&New")]),
                ("&Edit", vec![row("&Undo")]),
                ("&Format", vec![row("&Bold")]),
            ],
        )
        .map_err(|e| format!("{e:?}"))?;
        Window::new(framed(element, None), SIZE)
    };
    let mut window = make()?;
    for (key, want) in [("f", 0), ("e", 1), ("f", 2), ("f", 0)] {
        let _ = typed_at(&mut window, letter(key, Modifiers::ALT), off);
        assert_eq!(open_title(&window)?, Some(want), "Alt+{key}");
        let _ = key_at(&mut window, Named::Escape, off);
    }
    let mut window = make()?;
    let _ = typed_at(&mut window, letter("f", Modifiers::ALT), off);
    assert_eq!(
        open_title(&window)?,
        Some(2),
        "a new window: Format after File"
    );
    let _ = key_at(&mut window, Named::Escape, off);
    let _ = typed_at(&mut window, letter("f", Modifiers::ALT), off);
    assert_eq!(open_title(&window)?, Some(0), "then File");
    Ok(())
}

/// K605, the egui review's cross-lane check 1: a letter's last title from
/// another bar that is no sharer of it in a bar made anew (`&Format`, the
/// third title, where the new bar's third is `&Help`) is dropped, not
/// handed to core, which would answer nothing and leave the letter dead:
/// the new bar's first Alt+F opens File, the next Find.
#[test]
fn a_stale_last_title_leaves_the_letter_alive() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let off = Point::new(300.0, 300.0);
    let r = kde();
    let make = |titles: [&'static str; 3]| -> Result<Window<'static>, String> {
        let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
        let menus = titles
            .iter()
            .map(|title| (*title, vec![row("&New")]))
            .collect();
        let element = mnemonic_bar(&r, menus).map_err(|e| format!("{e:?}"))?;
        Window::new(framed(element, None), SIZE)
    };
    let mut window = make(["&File", "&Edit", "&Format"])?;
    for want in [0, 2] {
        let _ = typed_at(&mut window, letter("f", Modifiers::ALT), off);
        assert_eq!(open_title(&window)?, Some(want), "Alt+F");
        let _ = key_at(&mut window, Named::Escape, off);
    }
    let mut window = make(["&File", "&Find", "&Help"])?;
    for want in [0, 1] {
        let _ = typed_at(&mut window, letter("f", Modifiers::ALT), off);
        assert_eq!(open_title(&window)?, Some(want), "Alt+F in the new bar");
        let _ = key_at(&mut window, Named::Escape, off);
    }
    Ok(())
}

/// K653: Alt and the letter of `&View`, whose menu holds no entries, lights
/// it with no menu open, drawn as a click lights it, and the bar does not
/// take the keyboard focus: Down, Left, Right and Escape twice leave it
/// lit, Alt+V again keeps it lit, and Alt+H opens Help with About current.
/// K654: a letter `&Edit` and the empty `&Empty` share takes them in turn,
/// the cycle's place kept over Escape: Edit's menu with Undo current (the
/// letter again doing nothing while it is open), Escape, Empty lit, then
/// Edit's menu again, Escape, Empty lit.
#[test]
fn alt_and_an_empty_title_s_letter_lights_it_the_focus_kept() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let off = Point::new(300.0, 300.0);
    let alt = |key: &str| letter(key, Modifiers::ALT);
    let (mut window, titles) = s1_bar(&kde())?;
    let view = *titles.get(2).ok_or("no View")?;
    let at_rest = title_pixel(&mut window, view)?;
    let _ = typed_at(&mut window, alt("v"), off);
    assert_eq!(open_title(&window)?, Some(2), "Alt+V lights View");
    assert_eq!(open(&mut window).len(), 0, "no menu");
    let lit = title_pixel(&mut window, view)?;
    assert_ne!(lit, at_rest, "View drawn lit");
    for key in [
        Named::ArrowDown,
        Named::ArrowLeft,
        Named::ArrowRight,
        Named::Escape,
        Named::Escape,
    ] {
        let _ = key_at(&mut window, key, off);
        assert_eq!(open_title(&window)?, Some(2), "{key:?}: still lit");
        assert_eq!(open(&mut window).len(), 0, "{key:?}: no menu");
    }
    let _ = typed_at(&mut window, alt("v"), off);
    assert_eq!(open_title(&window)?, Some(2), "Alt+V again: still lit");
    assert_eq!(open(&mut window).len(), 0, "Alt+V again: no menu");
    let _ = typed_at(&mut window, alt("h"), off);
    assert_eq!(open_title(&window)?, Some(3), "Alt+H opens Help");
    assert_eq!(current(&window)?, (Vec::new(), Some(0)), "About current");

    let (mut clicked, _) = s1_bar(&kde())?;
    let _ = click(&mut clicked, view.center());
    assert_eq!(
        title_pixel(&mut clicked, view)?,
        lit,
        "as a click lights it"
    );
    // K610 (6), review 38 must-fix 4: from View lit by a click, Alt+H opens
    // Help, About current, and the bar then holds the keyboard focus.
    assert!(
        !bar_focus(&clicked)?,
        "a click lights View, the focus not moved"
    );
    let _ = typed_at(&mut clicked, alt("h"), off);
    assert_eq!(open_title(&clicked)?, Some(3), "clicked: Alt+H opens Help");
    assert_eq!(current(&clicked)?, (Vec::new(), Some(0)), "clicked: About");
    assert!(bar_focus(&clicked)?, "clicked: the bar holds the focus");

    let r = kde();
    let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
    let element = mnemonic_bar(
        &r,
        vec![
            ("&Edit", vec![row("&Undo"), row("&Redo")]),
            ("&Empty", Vec::new()),
            ("&Help", vec![row("&About")]),
        ],
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut window = Window::new(framed(element, None), SIZE)?;
    let _ = typed_at(&mut window, alt("e"), off);
    assert_eq!(open_title(&window)?, Some(0), "Edit's menu");
    assert_eq!(current(&window)?, (Vec::new(), Some(0)), "Undo current");
    let _ = typed_at(&mut window, alt("e"), off);
    assert_eq!(
        open_title(&window)?,
        Some(0),
        "Alt+E in Edit's menu: nothing"
    );
    assert_eq!(open(&mut window).len(), 1, "Edit's menu stays");
    for (step, want, menus) in [
        ("Empty lit", 1, 0),
        ("Edit again", 0, 1),
        ("Empty again", 1, 0),
    ] {
        if menus == 0 {
            let _ = key_at(&mut window, Named::Escape, off);
        }
        let _ = typed_at(&mut window, alt("e"), off);
        assert_eq!(open_title(&window)?, Some(want), "{step}");
        assert_eq!(open(&mut window).len(), menus, "{step}");
    }
    Ok(())
}

/// K580, K591, K606 to K608, K642: in File's open menu a row's letter
/// triggers it and closes every menu, with Alt too (K607); `r` opens
/// Recent's submenu with Alpha current, nothing triggered; in it, Beta
/// made current by Down, `b` makes Bravo current, then Beta, round,
/// nothing triggered (K606); `h`, the
/// Help title's, and Alt+H do nothing (K580); `a` triggers Alpha. `l`
/// triggers `Re&load`. Where the theme states no mode, no letter does
/// anything.
#[test]
fn an_open_menu_s_letters_trigger_and_open_as_kdes() -> TestResult {
    use iced_core::keyboard::Modifiers;
    let plain = Modifiers::default();
    let opened = |r: &ResolvedTheme| -> Result<(Window<'static>, Point), String> {
        let (mut window, titles) = s1_bar(r)?;
        let file = titles.first().ok_or("no File")?.center();
        let _ = click(&mut window, file);
        let _ = shot(&mut window, at(file));
        Ok((window, file))
    };
    for (key, modifiers) in [
        ("o", plain),
        ("O", Modifiers::SHIFT),
        ("o", Modifiers::ALT),
        ("l", plain),
    ] {
        let (mut window, file) = opened(&kde())?;
        assert_eq!(
            typed_at(&mut window, letter(key, modifiers), file),
            1,
            "{key} {modifiers:?}"
        );
        assert_eq!(
            open_title(&window)?,
            None,
            "{key} {modifiers:?} closes every menu"
        );
    }
    let (mut window, file) = opened(&kde())?;
    assert_eq!(typed_at(&mut window, letter("r", plain), file), 0);
    assert_eq!(open(&mut window).len(), 2, "r opens Recent's submenu");
    assert_eq!(current(&window)?, (vec![1], Some(0)), "Alpha current");
    let _ = key_at(
        &mut window,
        iced_core::keyboard::key::Named::ArrowDown,
        file,
    );
    for want in [2, 1, 2, 1] {
        assert_eq!(typed_at(&mut window, letter("b", plain), file), 0);
        assert_eq!(current(&window)?, (vec![1], Some(want)), "b");
    }
    for (key, modifiers) in [("h", plain), ("h", Modifiers::ALT), ("z", plain)] {
        assert_eq!(typed_at(&mut window, letter(key, modifiers), file), 0);
        assert_eq!(current(&window)?, (vec![1], Some(1)), "{key} {modifiers:?}");
        assert_eq!(open(&mut window).len(), 2, "{key} {modifiers:?}");
    }
    assert_eq!(
        typed_at(&mut window, letter("a", plain), file),
        1,
        "a triggers Alpha"
    );
    assert_eq!(open_title(&window)?, None);

    let (mut window, file) = opened(&in_mode(kde(), None))?;
    assert_eq!(typed_at(&mut window, letter("o", plain), file), 0);
    assert_eq!(open(&mut window).len(), 1, "no mode: o does nothing");
    Ok(())
}

/// K638 (review 38 must-fix 3): a centred title drawn in pieces wider than
/// its unsplit text is centred on the drawn width: `&Tools` in its 52-wide
/// title starts at 10.2031 with Alt up (unsplit 31.5938) and at 9.75 with
/// Alt held (drawn 32.5); one aligned to its start keeps its start, one
/// aligned to its end its end.
#[test]
fn a_centred_title_in_pieces_is_centred_on_its_drawn_width() {
    let (x, unsplit, drawn) = (10.2031, 52.0 - 2.0 * 10.2031, 32.5);
    assert!((Place::Centre.start(x, unsplit, drawn) - 9.75).abs() < 1e-4);
    assert_eq!(Place::Start.start(x, unsplit, drawn), x);
    assert!((Place::End.start(x, unsplit, drawn) + drawn - (x + unsplit)).abs() < 1e-4);
}

/// K637, K638, K615 (review 38 should-fix 3): a mark that breaks a kerned
/// pair (`&AV`, `T&o`) redraws the glyphs beside it while the line shows,
/// the title's box as wide as at rest; `&New` (Ne not kerned) changes its
/// line's row alone.
#[test]
fn a_mark_in_a_kerned_pair_splits_the_title() -> TestResult {
    use iced_core::keyboard::Modifiers;
    let r = in_mode(kde(), Some(native_theme::MnemonicUnderline::WhileAltHeld));
    let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
    let element = mnemonic_bar(
        &r,
        vec![
            ("&AV", vec![row("&One")]),
            ("T&o", vec![row("&Two")]),
            ("&New", vec![row("&Six")]),
        ],
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut window = Window::new(framed(element, None), SIZE)?;
    let boxes = titles(&window);
    let rest = shot(&mut window, mouse::Cursor::Unavailable);
    let _ = send(
        &mut window,
        Event::Keyboard(iced_core::keyboard::Event::ModifiersChanged(Modifiers::ALT)),
        mouse::Cursor::Unavailable,
    );
    let held = shot(&mut window, mouse::Cursor::Unavailable);
    assert_eq!(titles(&window), boxes, "the titles' boxes stay");
    let look = menu_look(&r)?;
    let size = look.label.size(&window.renderer);
    let changed_rows = |title: Rectangle| -> Vec<u32> {
        ((title.y as u32)..((title.y + title.height) as u32))
            .filter(|y| {
                ((title.x as u32)..((title.x + title.width) as u32))
                    .any(|x| window.pixel(&rest, 1.0, x, *y) != window.pixel(&held, 1.0, x, *y))
            })
            .collect()
    };
    let [av, to, new] = boxes[..] else {
        return Err("three titles".into());
    };
    let new_rows = changed_rows(new);
    assert_eq!(
        new_rows.len(),
        1,
        "&New: its line's row alone: {new_rows:?}"
    );
    for (title, name) in [(av, "&AV"), (to, "T&o")] {
        let rows = changed_rows(title);
        let glyph_rows = rows.iter().filter(|y| !new_rows.contains(y)).count();
        assert!(
            glyph_rows as f32 > size / 2.0,
            "{name}: the glyphs redrawn, rows {rows:?}"
        );
    }
    Ok(())
}

/// Where the theme states no `typography.mnemonic_line`, a mark in a kerned
/// pair draws the title unsplit while the line shows: `&AV` changes the
/// rows `&New` changes, its line's, and no glyph.
#[test]
fn without_qts_band_a_marked_title_is_drawn_unsplit() -> TestResult {
    use iced_core::keyboard::Modifiers;
    let mut r = in_mode(kde(), Some(native_theme::MnemonicUnderline::WhileAltHeld));
    r.typography.mnemonic_line = None;
    let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
    let element = mnemonic_bar(
        &r,
        vec![("&AV", vec![row("&One")]), ("&New", vec![row("&Six")])],
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut window = Window::new(framed(element, None), SIZE)?;
    let boxes = titles(&window);
    let rest = shot(&mut window, mouse::Cursor::Unavailable);
    let _ = send(
        &mut window,
        Event::Keyboard(iced_core::keyboard::Event::ModifiersChanged(Modifiers::ALT)),
        mouse::Cursor::Unavailable,
    );
    let held = shot(&mut window, mouse::Cursor::Unavailable);
    let changed_rows = |title: Rectangle| -> Vec<u32> {
        ((title.y as u32)..((title.y + title.height) as u32))
            .filter(|y| {
                ((title.x as u32)..((title.x + title.width) as u32))
                    .any(|x| window.pixel(&rest, 1.0, x, *y) != window.pixel(&held, 1.0, x, *y))
            })
            .collect()
    };
    let [av, new] = boxes[..] else {
        return Err("two titles".into());
    };
    let new_rows = changed_rows(new);
    assert!(!new_rows.is_empty(), "&New's line shows");
    assert_eq!(changed_rows(av), new_rows, "&AV: its line alone");
    Ok(())
}

/// K593 (review 38 must-fix 2): under `WhileAltHeld` the line shows for as
/// long as Alt is held, a view between making the bar anew: the bar made
/// anew and diffed into the same tree draws the line as before it, and
/// Alt released then draws as at rest.
#[test]
fn the_line_outlives_a_view_while_alt_is_held() -> TestResult {
    use iced_core::keyboard::Modifiers;
    let r = in_mode(kde(), Some(native_theme::MnemonicUnderline::WhileAltHeld));
    let make = || -> Result<El<'static>, String> {
        let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
        let element =
            mnemonic_bar(&r, vec![("&File", vec![row("&New")])]).map_err(|e| format!("{e:?}"))?;
        Ok(framed(element, None))
    };
    let modifiers = |window: &mut Window<'_>, held: Modifiers| {
        let _ = send(
            window,
            Event::Keyboard(iced_core::keyboard::Event::ModifiersChanged(held)),
            mouse::Cursor::Unavailable,
        );
    };
    let mut window = Window::new(make()?, SIZE)?;
    let rest = shot(&mut window, mouse::Cursor::Unavailable);
    modifiers(&mut window, Modifiers::ALT);
    let held = shot(&mut window, mouse::Cursor::Unavailable);
    assert!(held != rest, "Alt held draws File's line");
    window.rebuild(make()?);
    let rebuilt = shot(&mut window, mouse::Cursor::Unavailable);
    assert!(rebuilt == held, "the bar made anew keeps the line");
    modifiers(&mut window, Modifiers::default());
    window.rebuild(make()?);
    let after = shot(&mut window, mouse::Cursor::Unavailable);
    assert!(after == rest, "Alt released: as at rest");
    Ok(())
}

/// K642: in Recent's open submenu the parent menu's letters (`n` New, `o`
/// Open, `l` Re&load) do nothing, both menus open, Alpha current, nothing
/// triggered; then `b`, `b` with Alpha current, above both sharers, step
/// Beta, then Bravo, in the submenu alone, nothing triggered.
#[test]
fn a_key_a_submenu_leaves_reaches_no_parent() -> TestResult {
    let plain = iced_core::keyboard::Modifiers::default();
    let (mut window, titles) = s1_bar(&kde())?;
    let file = titles.first().ok_or("no File")?.center();
    let _ = click(&mut window, file);
    let _ = shot(&mut window, at(file));
    let _ = typed_at(&mut window, letter("r", plain), file);
    assert_eq!(current(&window)?, (vec![1], Some(0)), "Alpha current");
    for (key, want) in [("n", 0), ("o", 0), ("l", 0), ("b", 1), ("b", 2)] {
        assert_eq!(typed_at(&mut window, letter(key, plain), file), 0, "{key}");
        assert_eq!(open(&mut window).len(), 2, "{key}: both menus open");
        assert_eq!(current(&window)?, (vec![1], Some(want)), "{key}");
    }
    Ok(())
}

/// K580, K642 (the egui review's cross-lane check 2): Alt and a bar
/// title's letter, Alt+H for Help, in File's open menu and in Recent's
/// open submenu, takes nothing there, nothing triggered, every menu kept
/// open; the key is used up, captured, as in a window a
/// [`crate::window_scale`] wraps
/// ([`a_key_a_bar_s_open_menu_does_not_take_reaches_nothing`]).
#[test]
fn a_title_s_alt_letter_in_an_open_menu_reaches_not_the_application() -> TestResult {
    use iced_core::keyboard::Modifiers;
    let (mut window, titles) = s1_bar(&kde())?;
    let file = titles.first().ok_or("no File")?.center();
    let _ = click(&mut window, file);
    let _ = shot(&mut window, at(file));
    for (menus, before) in [(1, None), (2, Some("r"))] {
        if let Some(key) = before {
            let _ = typed_at(&mut window, letter(key, Modifiers::empty()), file);
        }
        assert_eq!(open(&mut window).len(), menus, "{menus} menus open");
        let (captured, told) = send_told(&mut window, letter("h", Modifiers::ALT), at(file));
        assert!(captured, "{menus} menus: Alt+H captured");
        assert_eq!(told, 0, "{menus} menus: nothing triggered");
        assert_eq!(open(&mut window).len(), menus, "{menus} menus stay open");
    }
    Ok(())
}

/// Ruling 2 of the mnemonics design: a row [`Entry::new`] makes shows its
/// label as written, `&` included, and its letter does nothing; one
/// [`Entry::mnemonic`] makes shows the label with its marks stripped and
/// `&&` as `&` (K257, K602).
#[test]
fn only_the_opt_in_reads_a_label_s_marks() -> TestResult {
    let r = kde();
    let rows = vec![
        Entry::new(&r, "&Open").on_press_maybe(Some(())),
        Entry::mnemonic(&r, "&Save && Close").on_press_maybe(Some(())),
    ];
    let element = bar(&r, vec![(title("File"), rows)]).map_err(|e| format!("{e:?}"))?;
    let mut window = Window::new(framed(element, None), SIZE)?;
    let file = titles(&window).first().ok_or("no File")?.center();
    let _ = click(&mut window, file);
    let _ = shot(&mut window, at(file));
    let texts: Vec<String> = operated(&mut window)?
        .texts
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    assert!(texts.iter().any(|text| text == "&Open"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Save & Close"), "{texts:?}");
    let plain = iced_core::keyboard::Modifiers::default();
    assert_eq!(
        typed_at(&mut window, letter("o", plain), file),
        0,
        "&Open's o"
    );
    assert_eq!(open(&mut window).len(), 1);
    assert_eq!(
        typed_at(&mut window, letter("s", plain), file),
        1,
        "Save's s"
    );
    Ok(())
}

/// A theme that places no mnemonic line as Qt's band
/// (`typography.mnemonic_line` unstated, kde-breeze's other data kept)
/// draws the connector's own line under `&File`'s title at a stated scale
/// 1: a line, but not K671's two antialiased rows 22 and 23 of the title.
/// Skipped where the face is not static Noto Sans Regular.
#[test]
fn a_theme_that_states_no_qt_band_draws_its_own_line() -> TestResult {
    use native_theme::MnemonicUnderline;
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let scale = 1.0_f32;
    let mut shots = Vec::new();
    for mode in [MnemonicUnderline::Always, MnemonicUnderline::Never] {
        let mut r = in_mode(kde(), Some(mode));
        r.typography.mnemonic_line = None;
        let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
        let element =
            mnemonic_bar(&r, vec![("&File", vec![row("&New")])]).map_err(|e| format!("{e:?}"))?;
        let element = crate::window_scale(Some(scale), framed(element, None));
        let mut window = Window::new(element, SIZE)?;
        let file = *titles(&window).first().ok_or("no File")?;
        let shot = shot_at(&mut window, scale);
        shots.push((shot, file, window));
    }
    let [(lined, file, window), (bare, ..)] = &shots[..] else {
        return Err("two modes".into());
    };
    let (x0, y0) = (file.x as u32, file.y as u32);
    let mut rows: Vec<u32> = (20..file.height as u32)
        .filter(|y| {
            (0..file.width as u32).any(|x| {
                window.pixel(lined, scale, x0 + x, y0 + y)
                    != window.pixel(bare, scale, x0 + x, y0 + y)
            })
        })
        .collect();
    rows.dedup();
    assert!(!rows.is_empty(), "no line under File");
    assert_ne!(rows, vec![22, 23], "Qt's band where the theme states none");
    Ok(())
}

/// K612, K613, K667 to K671: under kde-breeze in a window whose scale
/// [`crate::window_scale`] states, a mnemonic's line lies where core's
/// `qt_mnemonic_line` lays KDE's under Noto Sans 10: `&File`'s title line
/// on the closed bar antialiased on rows 22 and 23 of the title at scale 1
/// (44 to 46 at 2), the text's colour over the bar's ground, the window's
/// tools area #dee0e2 (K950, K971), at K671's
/// 0.953 and 0.047, from column 10 to 15 of the title (20 to 31 at 2);
/// `&New`'s entry line one
/// solid row (two at 2) in the label's #232629, from column 16 to 24 of the
/// entry (32 to 49 at 2), on the entry's row 21 (42 and 43 at 2). The
/// letters' ink stands where KDE's does: the title's from row 11 of the
/// title (K612), the entry's from row 10 of the 29 high entry (K613), at
/// scale 1. Skipped where the face is not static Noto Sans Regular.
#[test]
fn the_line_lies_where_kdes_qt_lays_it() -> TestResult {
    use native_theme::MnemonicUnderline;
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let mut wrong = Vec::new();
    for (scale, title_rows, title_cols, entry_rows, entry_cols) in [
        (1.0_f32, 22..24_u32, 10..16_u32, 21..22_u32, 16..25_u32),
        (2.0, 44..47, 20..32, 42..44, 32..50),
    ] {
        let mut shots = Vec::new();
        for mode in [MnemonicUnderline::Always, MnemonicUnderline::Never] {
            let r = in_mode(kde(), Some(mode));
            let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
            let element = mnemonic_bar(&r, vec![("&File", vec![row("&New")])])
                .map_err(|e| format!("{e:?}"))?;
            // The bar paints no fill: the window's tools area under it is its
            // ground (K950, K971).
            let main = crate::widgets::MainWindow::new(&r, iced_widget::Space::new())
                .map_err(|e| format!("{e:?}"))?
                .menu_bar(framed(element, None));
            let element = crate::window_scale(Some(scale), main);
            let mut window = Window::new(element, SIZE)?;
            let file = *titles(&window).first().ok_or("no File")?;
            let closed = shot_at(&mut window, scale);
            let _ = click(&mut window, file.center());
            let found = operated(&mut window)?;
            let (label, _) = found
                .texts
                .iter()
                .find(|(_, text)| text == "New")
                .ok_or("no New")?;
            let entry = found
                .boxes
                .iter()
                .map(|(_, b)| *b)
                .find(|b| b.height == 29.0 && b.contains(label.center()))
                .ok_or("no 29 high entry round New")?;
            let picture = shot_at(&mut window, scale);
            shots.push(((closed, picture), file, entry, window));
        }
        let [
            ((closed, lined), file, entry, window),
            ((closed_bare, bare), ..),
        ] = &shots[..]
        else {
            return Err("two modes".into());
        };
        let pixel = |shot: &[u8], x: u32, y: u32| window.pixel(shot, scale, x, y);
        // The pixels that differ below the letters' ink, in device pixels
        // of `rect`, from its row `below`.
        let lines = |(lined, bare): (&[u8], &[u8]), rect: &Rectangle, below: u32| {
            let (x0, y0) = ((rect.x * scale) as u32, (rect.y * scale) as u32);
            let (w, h) = ((rect.width * scale) as u32, (rect.height * scale) as u32);
            let mut rows = Vec::new();
            let mut cols = Vec::new();
            for y in below..h {
                for x in 0..w {
                    if pixel(lined, x0 + x, y0 + y) != pixel(bare, x0 + x, y0 + y) {
                        rows.push(y);
                        cols.push(x);
                    }
                }
            }
            rows.dedup();
            cols.sort_unstable();
            cols.dedup();
            (rows, cols)
        };
        let below = (20.0 * scale) as u32;
        let (rows, cols) = lines((closed, closed_bare), file, below);
        if rows != title_rows.clone().collect::<Vec<_>>()
            || cols != title_cols.clone().collect::<Vec<_>>()
        {
            wrong.push(format!("{scale}: title rows {rows:?}, columns {cols:?}"));
        }
        if scale == 1.0 {
            let x = (file.x as u32) + title_cols.start + 1;
            let y = file.y as u32;
            // K671: the title's text over the bar at 0.953 and 0.047, the
            // text's colour its letters' darkest ink here.
            let ink = (y..y + 20)
                .flat_map(|row| {
                    (file.x as u32..(file.x + file.width) as u32).map(move |x| (x, row))
                })
                .filter_map(|(x, row)| pixel(closed, x, row))
                .min_by_key(|p| p.iter().map(|v| u32::from(*v)).sum::<u32>())
                .ok_or("no ink")?;
            let ground = pixel(closed_bare, x, y + 22).ok_or("no ground")?;
            assert!(near(ground, [0xde, 0xe0, 0xe2]), "the bar {ground:02x?}");
            let over = |cover: f32| {
                [0, 1, 2].map(|i| {
                    let (t, g) = (f32::from(ink[i]), f32::from(ground[i]));
                    (g + (t - g) * cover).round() as u8
                })
            };
            let got = [pixel(closed, x, y + 22), pixel(closed, x, y + 23)];
            let want = [over(0.953), over(0.047)];
            let off = got.iter().zip(&want).any(|(got, want)| match got {
                Some(got) => !near(*got, *want),
                None => true,
            });
            if off {
                wrong.push(format!(
                    "1: title rows {got:02x?}, the ink {ink:02x?} at K671's cover {want:02x?}"
                ));
            }
        }
        // The first device row of `rect` in `shot` with a pixel in the
        // marked letter's `columns` whose red lies within a quarter of the
        // way from the darkest ink's to the ground's, the rect's top left
        // pixel: K612 and K613 name a fainter row above the ink rows apart,
        // and the letters' (F, N) cap height is what they read.
        let first_ink = |shot: &[u8], rect: &Rectangle, columns: std::ops::Range<u32>| {
            let (x0, y0) = ((rect.x * scale) as u32, (rect.y * scale) as u32);
            let h = (rect.height * scale) as u32;
            let red = |x: u32, y: u32| pixel(shot, x0 + x, y0 + y).map(|p| i32::from(p[0]));
            let ground = red(0, 0)?;
            let darkest = (0..h)
                .flat_map(|y| columns.clone().filter_map(move |x| red(x, y)))
                .min()?;
            let near = darkest + (ground - darkest) / 4;
            (0..h).find(|y| {
                columns
                    .clone()
                    .any(|x| red(x, *y).is_some_and(|r| r <= near))
            })
        };
        let (x0, y0) = ((entry.x * scale) as u32, (entry.y * scale) as u32);
        let ink = first_ink(bare, entry, entry_cols.clone()).ok_or("no ink in the entry")?;
        let title_ink =
            first_ink(closed_bare, file, title_cols.clone()).ok_or("no ink in the title")?;
        if scale == 1.0 && (ink, title_ink) != (10, 11) {
            wrong.push(format!(
                "1: ink from entry row {ink} (K613 10), title row {title_ink} (K612 11)"
            ));
        }
        let (rows, cols) = lines((lined, bare), entry, (19.0 * scale) as u32);
        let first = rows.first().copied().unwrap_or_default();
        if rows != entry_rows.clone().collect::<Vec<_>>()
            || cols != entry_cols.clone().collect::<Vec<_>>()
        {
            wrong.push(format!(
                "{scale}: entry rows {rows:?} (ink from {ink}), columns {cols:?}"
            ));
        }
        let x = x0 + entry_cols.start + 1;
        let got = pixel(lined, x, y0 + first);
        if got.is_none_or(|got| !near(got, [0x23, 0x26, 0x29])) {
            wrong.push(format!("{scale}: entry line {got:02x?}, KDE #232629"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// K640, K667: a Hebrew entry, drawn in the face Qt falls back to, DejaVu
/// Sans (`underlinePosition` 0.2656 against Noto Sans' 1.2969), has its
/// line one row higher in its entry than a Latin entry's at scale 1 (rows
/// 20 and 21), two at scale 2 (40 and 41 against 42 and 43), each where
/// core's `qt_mnemonic_line` lays it in its piece's own face. Skipped where
/// the Latin face is not static Noto Sans Regular or the Hebrew one not
/// static DejaVu Sans Regular.
#[test]
fn a_fallback_faces_line_lies_by_its_own_figures() -> TestResult {
    use crate::widgets::drop_down::tests::{not_drawn_in, not_static_noto_sans};
    use native_theme::MnemonicUnderline;
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    if let Some(reason) = not_drawn_in("פתח", "Noto Sans", "DejaVu Sans")? {
        println!("skipped: {reason}");
        return Ok(());
    }
    for (scale, higher) in [(1.0_f32, 1_u32), (2.0, 2)] {
        let mut shots = Vec::new();
        for mode in [MnemonicUnderline::Always, MnemonicUnderline::Never] {
            let r = in_mode(kde(), Some(mode));
            let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
            let element = mnemonic_bar(&r, vec![("&File", vec![row("&New"), row("&פתח")])])
                .map_err(|e| format!("{e:?}"))?;
            let element = crate::window_scale(Some(scale), framed(element, None));
            let mut window = Window::new(element, SIZE)?;
            let file = *titles(&window).first().ok_or("no File")?;
            let _ = click(&mut window, file.center());
            let found = operated(&mut window)?;
            let entry = |text: &str| -> Result<Rectangle, String> {
                let (label, _) = found
                    .texts
                    .iter()
                    .find(|(_, shown)| shown == text)
                    .ok_or(format!("no {text}"))?;
                found
                    .boxes
                    .iter()
                    .map(|(_, b)| *b)
                    .find(|b| b.height == 29.0 && b.contains(label.center()))
                    .ok_or(format!("no entry round {text}"))
            };
            let entries = [entry("New")?, entry("פתח")?];
            let picture = shot_at(&mut window, scale);
            shots.push((picture, entries, window));
        }
        let [(lined, entries, window), (bare, ..)] = &shots[..] else {
            return Err("two modes".into());
        };
        // The device rows of `entry` below its letters that the line
        // changes, counted from its top.
        let rows = |entry: &Rectangle| {
            let (x0, y0) = ((entry.x * scale) as u32, (entry.y * scale) as u32);
            let (w, h) = ((entry.width * scale) as u32, (entry.height * scale) as u32);
            ((17.0 * scale) as u32..h)
                .filter(|y| {
                    (0..w).any(|x| {
                        window.pixel(lined, scale, x0 + x, y0 + y)
                            != window.pixel(bare, scale, x0 + x, y0 + y)
                    })
                })
                .collect::<Vec<u32>>()
        };
        let [latin, hebrew] = entries.map(|entry| rows(&entry));
        let lifted: Vec<u32> = latin.iter().map(|row| row - higher).collect();
        assert!(!latin.is_empty(), "{scale}: no line under New");
        assert_eq!(
            hebrew, lifted,
            "{scale}: פתח's rows against New's {latin:?}"
        );
    }
    Ok(())
}

/// The ruling of 2026-12-27 on core round 83's unread hinting: the line is
/// laid under the hinting the theme read, by the core's hinted rule (K783,
/// K1024: medium or full at a scale of 1 round the face's descent; slight
/// is the light rule's, Noto Sans 8 to 30 px), full hinting on the
/// baseline the hinted ascent lays, which moves it at some of those sizes,
/// and with none read by the
/// light functions, as before, the hinting reported unread under `QtBand`
/// alone.
#[test]
fn the_line_follows_the_hinting_read_and_an_unread_one_is_reported() -> TestResult {
    use crate::widgets::drop_down::bounding::{self, mnemonic_line};
    use crate::widgets::drop_down::tests::{not_static_noto_sans, shaped_at};
    use native_theme::FontHinting;
    let mut r = kde();
    assert_eq!(
        crate::widgets::mnemonic_line_unmapped(&r)
            .iter()
            .map(crate::Unmapped::home)
            .collect::<Vec<_>>(),
        ["typography.rendering.hinting"],
        "the bundled preset reads no hinting"
    );
    r.typography.rendering.hinting = Some(FontHinting::Slight);
    assert!(crate::widgets::mnemonic_line_unmapped(&r).is_empty());
    assert_eq!(
        TextLook::of(&r, &r.menu.item_label(WidgetState::NONE)).hinting,
        Some(FontHinting::Slight)
    );
    r.typography.rendering.hinting = None;
    r.typography.mnemonic_line = None;
    assert!(
        crate::widgets::mnemonic_line_unmapped(&r).is_empty(),
        "no band"
    );
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let (host, baseline, piece) = (MnemonicLineHost::MenuEntry, 20675.0 / 64.0, 720.0..729.0);
    let mut moved = 0;
    for size in 8..=30_u8 {
        let (paragraph, _) = shaped_at("N", "Noto Sans", f32::from(size))?;
        let line =
            |hinting| mnemonic_line(&paragraph, (1.0, hinting), host, baseline, piece.clone());
        let light = line(None);
        assert!(light.is_some(), "{size} px: a light line");
        assert_eq!(line(Some(FontHinting::Slight)), light, "{size} px: slight");
        // Under full hinting the line hangs from the baseline the hinted
        // ascent lays below the line box's top, the box where the light
        // ascent put it (`qt_line_ascent_hinted`).
        let full = Some(FontHinting::Full);
        let (shift, want) = bounding::with_first_face(&paragraph, |face, index, px| {
            use native_theme::fonts;
            let light = fonts::qt_line_ascent(face, index, px)?;
            let shift = fonts::qt_line_ascent_hinted(face, index, px, 1.0, full)? - light;
            let at = baseline + shift;
            let want =
                fonts::qt_mnemonic_line_hinted(face, index, px, 1.0, full, host, at, piece.clone());
            Some((shift, want))
        })
        .ok_or("no face")?;
        assert!(want.is_some(), "{size} px: a full line");
        assert_eq!(line(full), want, "{size} px: full");
        if shift != 0.0 {
            moved += 1;
        }
    }
    assert!(moved > 0, "no size whose hinted ascent moves the baseline");
    Ok(())
}

/// K640, K667, with the face passed explicitly where the window's fallback
/// is another than KDE's Qt's: the line the connector reads from the face
/// a piece is shaped in (`bounding::mnemonic_line`) under `פתח` shaped in
/// DejaVu Sans lies one row above `&New`'s in Noto Sans at scale 1 and two
/// at 2, on one entry baseline, QU's 20675/64 (its Noto Sans entry line on
/// row 325, 650 and 651 at 2). Skipped where Noto Sans is not installed as
/// static Regular or DejaVu Sans does not draw the `פ`.
#[test]
fn a_fallback_faces_line_lies_by_its_own_figures_in_the_face_passed() -> TestResult {
    use crate::widgets::drop_down::bounding::mnemonic_line;
    use crate::widgets::drop_down::tests::{not_static_noto_sans, shaped_in};
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let baseline = 20675.0 / 64.0;
    let (latin, _) = shaped_in("N", "Noto Sans")?;
    let (hebrew, families) = shaped_in("פ", "DejaVu Sans")?;
    // DejaVu Sans names its regular face "Book"; it has no variation axes.
    if families.iter().any(|family| family != "DejaVu Sans") || families.is_empty() {
        println!("skipped: פ drawn in {families:?}, not DejaVu Sans");
        return Ok(());
    }
    for (scale, noto, higher) in [(1.0_f32, 325..326_i64, 1_i64), (2.0, 650..652, 2)] {
        let rows = |paragraph: &<iced::Renderer as text::Renderer>::Paragraph| {
            mnemonic_line(
                paragraph,
                (scale, None),
                MnemonicLineHost::MenuEntry,
                baseline,
                720.0..729.0,
            )
            .and_then(|line| line.aliased_rows())
        };
        let (latin, hebrew) = (rows(&latin), rows(&hebrew));
        assert_eq!(latin, Some(noto.clone()), "{scale}: New's line, QU's rows");
        assert_eq!(
            hebrew,
            Some(noto.start - higher..noto.end - higher),
            "{scale}: פתח's line in DejaVu Sans"
        );
    }
    Ok(())
}

/// Review 39 minor 5, K669: where core leaves an aliased line's columns open
/// (its left edge on a half pixel), the line is drawn on core's rows over
/// the columns its rule gives with certainty, not on iced's own underline
/// row: from 137.5 to 150.25, columns 138 to 149, the halved column 137
/// left out; off the half pixel the same rule gives core's own columns.
#[test]
fn an_open_columns_line_is_drawn_on_the_certain_columns() -> TestResult {
    use crate::widgets::drop_down::bounding::mnemonic_line;
    use crate::widgets::drop_down::tests::{not_static_noto_sans, shaped_in};
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let (latin, _) = shaped_in("N", "Noto Sans")?;
    let mut line = mnemonic_line(
        &latin,
        (1.25, None),
        MnemonicLineHost::MenuEntry,
        20675.0 / 64.0,
        720.0..729.0,
    )
    .ok_or("no line")?;
    assert!(!line.antialiased, "an entry's line is aliased");
    (line.left, line.right) = (137.5, 150.25);
    assert_eq!(certain_columns(&line), Some(138..150), "137.5 to 150.25");
    // Review 40, minor 2: and it is drawn there, on core's rows.
    let rows = line.aliased_rows().ok_or("no rows")?;
    let mut recorder = crate::paint::tests::Recorder::default();
    let clip = Rectangle::with_size(Size::new(400.0, 800.0));
    draw_qt_line(&mut recorder, (line, 1.25), Color::BLACK, clip);
    let drawn: Vec<Rectangle> = recorder.0.iter().map(|(quad, _)| quad.bounds).collect();
    let want = Rectangle {
        x: 138.0 / 1.25,
        y: rows.start as f32 / 1.25,
        width: 12.0 / 1.25,
        height: (rows.end - rows.start) as f32 / 1.25,
    };
    assert_eq!(drawn, [want], "drawn on columns 138 to 149");
    (line.left, line.right) = (137.3, 150.25);
    assert_eq!(
        certain_columns(&line),
        line.aliased_columns(),
        "core's rule off the half"
    );
    assert_eq!(certain_columns(&line), Some(137..150));
    Ok(())
}

/// K670 (review 39 S3): under kde-breeze in DejaVu Sans 10 at scale 1, a
/// label whose mark kerns has its line cut at the label's rect: `&View`'s
/// title band from the title's content edge, column 10 (QU's DejaVu Sans
/// `&View`: from the label's start, 198, where the re-centred piece starts
/// left of it), and `T&o`'s entry line ending at the label's start plus its
/// laid-out width rounded up, 16 + 14 (QU: 720 + 14 = 734, the `o`'s pen
/// running to 735.9). Skipped where the font is not DejaVu Sans.
#[test]
fn a_kerned_marks_line_is_cut_at_the_label() -> TestResult {
    use native_theme::{FontSize, MnemonicUnderline, OsFont, SystemOverrides};
    let dejavu = || {
        let mut system = SystemOverrides::default();
        system.ui_font = Some(OsFont::new(
            Some("DejaVu Sans".into()),
            Some(FontSize::Pt(10.0)),
            None,
            None,
            None,
        ));
        native_theme::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .resolve(&ThemeContext::light())
    };
    let (_, families) = crate::widgets::drop_down::tests::shaped_in("View To", "DejaVu Sans")?;
    if families.is_empty() || families.iter().any(|family| family != "DejaVu Sans") {
        println!("skipped: drawn in {families:?}, not DejaVu Sans");
        return Ok(());
    }
    let scale = 1.0_f32;
    let mut shots = Vec::new();
    for mode in [MnemonicUnderline::Always, MnemonicUnderline::Never] {
        let r = still(in_mode(dejavu(), Some(mode)));
        if r.menu
            .item_label(WidgetState::NONE)
            .centre_baseline
            .is_none()
        {
            return Err("kde-breeze in DejaVu Sans states no centre_baseline".into());
        }
        let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
        let element =
            mnemonic_bar(&r, vec![("&View", vec![row("T&o")])]).map_err(|e| format!("{e:?}"))?;
        let element = crate::window_scale(Some(scale), framed(element, None));
        let mut window = Window::new(element, SIZE)?;
        let view = *titles(&window).first().ok_or("no View")?;
        let closed = shot_at(&mut window, scale);
        let _ = click(&mut window, view.center());
        let found = operated(&mut window)?;
        let (label, _) = found
            .texts
            .iter()
            .find(|(_, text)| text == "To")
            .ok_or("no To")?;
        let entry = found
            .boxes
            .iter()
            .map(|(_, b)| *b)
            .filter(|b| b.contains(label.center()) && b.height < 40.0)
            .min_by(|a, b| a.width.total_cmp(&b.width))
            .ok_or("no entry round To")?;
        let open = shot_at(&mut window, scale);
        shots.push(((closed, open), view, entry, window));
    }
    let [
        ((closed, lined), view, entry, window),
        ((closed_bare, bare), ..),
    ] = &shots[..]
    else {
        return Err("two modes".into());
    };
    let pixel = |shot: &[u8], x: u32, y: u32| window.pixel(shot, scale, x, y);
    // The columns of `rect` below its row `below` that differ.
    let columns = |(lined, bare): (&[u8], &[u8]), rect: &Rectangle, below: u32| {
        let (x0, y0) = (rect.x as u32, rect.y as u32);
        let mut cols: Vec<u32> = (0..rect.width as u32)
            .filter(|x| {
                (below..rect.height as u32)
                    .any(|y| pixel(lined, x0 + x, y0 + y) != pixel(bare, x0 + x, y0 + y))
            })
            .collect();
        cols.dedup();
        cols
    };
    // From row 20 on: above it the split moves the glyphs themselves.
    let title = columns((closed, closed_bare), view, 20);
    let under = columns((lined, bare), entry, 20);
    assert_eq!(
        title.first(),
        Some(&10),
        "&View's band from the content edge: {title:?}"
    );
    assert_eq!(under.last(), Some(&29), "T&o's line to 16 + 14: {under:?}");
    Ok(())
}

/// Review 40, minor 3 (K670): a title's line, its pieces centred, is cut at
/// the same rect as an entry's, from the label's start to its laid-out width
/// rounded up; a label aligned to its end is cut nowhere, not measured.
#[test]
fn a_kerned_mark_s_line_is_cut_at_the_rounded_label() -> TestResult {
    for place in [Place::Centre, Place::Start] {
        assert_eq!(place.label(10.0, 33.2), Some((10.0, 44.0)), "{place:?}");
    }
    assert_eq!(Place::End.label(10.0, 33.2), None);
    Ok(())
}

/// Review 39 S1, K670: whether a mark kerns is core's `qt_mark_kerns` on
/// the face the label is shaped in, not an exact comparison of two float
/// sums: Noto Sans `&File`'s pieces, `F` and `ile`, sum to the unsplit
/// width within half a unit, not kerned; DejaVu Sans `T&o`'s exceed it,
/// kerned. Skipped where a face is not installed.
#[test]
fn a_mark_kerns_by_core_s_rule() -> TestResult {
    use crate::widgets::drop_down::bounding::mark_kerns;
    use crate::widgets::drop_down::tests::{not_static_noto_sans, shaped_in};
    use iced_core::text::Paragraph as _;
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let kerns = |family: &'static str, pieces: &[&str], whole: &str| -> Result<_, String> {
        let width = |text: &str| -> Result<(f32, Vec<String>), String> {
            let (paragraph, families) = shaped_in(text, family).map_err(|e| e.to_string())?;
            Ok((paragraph.min_width(), families))
        };
        let mut drawn = 0.0;
        for piece in pieces {
            drawn += width(piece)?.0;
        }
        let (paragraph, families) = shaped_in(whole, family).map_err(|e| e.to_string())?;
        if families.iter().any(|drawn_in| drawn_in != family) {
            return Ok(None);
        }
        let unsplit = paragraph.min_width();
        Ok(Some((
            mark_kerns(&paragraph, drawn, unsplit),
            drawn != unsplit,
        )))
    };
    assert_eq!(
        kerns("Noto Sans", &["F", "ile"], "File")?.map(|(kerned, _)| kerned),
        Some(Some(false)),
        "&File"
    );
    // Review 40, minor 1: labels whose pieces' sum is not the unsplit
    // width, which an exact comparison would take as kerned, are not.
    let mut noisy = Vec::new();
    for pieces in [
        &["F", "ile"][..],
        &["E", "dit"],
        &["V", "iew"],
        &["H", "elp"],
        &["N", "ew"],
        &["O", "pen"],
        &["Q", "uit"],
        &["Re", "l", "oad"],
        &["Comm", "a", "nd Palette"],
        &["Toggle Side ", "P", "anel"],
    ] {
        let whole = pieces.concat();
        if let Some((kerned, true)) = kerns("Noto Sans", pieces, &whole)? {
            assert_eq!(kerned, Some(false), "{whole}: noise is no kerning");
            noisy.push(whole);
        }
    }
    assert!(
        !noisy.is_empty(),
        "no label's pieces sum other than its unsplit width"
    );
    // Review 41, minor 5: the rule `TextLook::draw_marked` asks, on the
    // widths it lays the pieces by, takes none of them as kerned.
    let r = kde();
    let text = TextLook {
        font: Some(iced_core::Font::with_name("Noto Sans")),
        ..TextLook::of(&r, &r.menu.item_label(WidgetState::NONE))
    };
    let renderer = crate::widgets::text_field::tests::renderer()?;
    let mut split = 0;
    for pieces in [
        &["F", "ile"][..],
        &["E", "dit"],
        &["V", "iew"],
        &["H", "elp"],
        &["N", "ew"],
        &["O", "pen"],
        &["Q", "uit"],
        &["Re", "l", "oad"],
        &["Comm", "a", "nd Palette"],
        &["Toggle Side ", "P", "anel"],
    ] {
        let whole = pieces.concat();
        let drawn: f32 = pieces
            .iter()
            .map(|piece| text.width(&renderer, piece))
            .sum();
        let unsplit = text.width(&renderer, &whole);
        if drawn != unsplit {
            split += 1;
            assert!(
                !text.mark_kerns(&renderer, &whole, drawn, unsplit),
                "{whole}: drawn {drawn} against {unsplit} is no kerning"
            );
        }
    }
    assert!(split > 0, "no label drawn in pieces other than unsplit");
    match kerns("DejaVu Sans", &["T", "o"], "To")? {
        Some((kerned, _)) => assert_eq!(kerned, Some(true), "T&o"),
        None => println!("skipped T&o: DejaVu Sans not installed"),
    }
    Ok(())
}

/// K593 to K595, K597, K613, K639: an entry's line shows while Alt is held
/// under `WhileAltHeld`, always under `Always` and never under `Never`; it
/// is one row in the label's colour under the marked letter alone, from
/// the whole pixel the label starts in to the one the letter's advance
/// ends in, and the line row is where the connector lays it
/// ([`TextLook::underline`]). A title's line shows and hides with it.
#[test]
fn the_line_follows_the_mode_and_alt() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use native_theme::MnemonicUnderline;
    let alt = |window: &mut Window<'_>, held: bool| {
        let modifiers = if held {
            Modifiers::ALT
        } else {
            Modifiers::default()
        };
        let _ = send(
            window,
            Event::Keyboard(iced_core::keyboard::Event::ModifiersChanged(modifiers)),
            mouse::Cursor::Unavailable,
        );
    };
    let mut shots = Vec::new();
    for mode in [
        MnemonicUnderline::WhileAltHeld,
        MnemonicUnderline::Always,
        MnemonicUnderline::Never,
    ] {
        let r = in_mode(kde(), Some(mode));
        let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
        let element = mnemonic_bar(&r, vec![("&File", vec![row("&New"), row("&Open")])])
            .map_err(|e| format!("{e:?}"))?;
        let mut window = Window::new(framed(element, None), SIZE)?;
        let file = *titles(&window).first().ok_or("no File")?;
        let _ = click(&mut window, file.center());
        let rest = shot(&mut window, mouse::Cursor::Unavailable);
        alt(&mut window, true);
        let held = shot(&mut window, mouse::Cursor::Unavailable);
        alt(&mut window, false);
        let after = shot(&mut window, mouse::Cursor::Unavailable);
        assert!(rest == after, "{mode:?}: Alt released draws as at rest");
        let found = operated(&mut window)?;
        let (label, _) = found
            .texts
            .iter()
            .find(|(_, text)| text == "New")
            .ok_or("no New")?;
        let look = menu_look(&r)?;
        let text = look.label;
        let size = text.size(&window.renderer);
        let line = text.line(size);
        let row = line_top(text.baseline, label.center_y(), line) + size + (line - size) / 2.0
            - size * 0.08;
        let y = row.round() as u32;
        let start = label.x.floor() as u32;
        let end = (label.x + text.width(&window.renderer, "N")).floor() as u32;
        shots.push((mode, rest, held, [y, start, end], file, window));
    }
    let [
        (_, bare, lined, [y, start, end], file, window),
        (_, always, always_held, ..),
        (_, never, never_held, ..),
    ] = &shots[..]
    else {
        return Err("three modes".into());
    };
    assert!(bare != lined, "WhileAltHeld: Alt held draws the line");
    assert!(
        always == lined,
        "Always: at rest as WhileAltHeld with Alt held (K614)"
    );
    assert!(always_held == lined, "Always: Alt changes nothing");
    assert!(never == bare, "Never: no line at rest");
    assert!(never_held == bare, "Never: no line with Alt held (K595)");
    let pixel = |shot: &[u8], x: u32, y: u32| window.pixel(shot, 1.0, x, y);
    let differing: Vec<u32> = (0..window.size.width as u32)
        .filter(|x| pixel(bare, *x, *y) != pixel(lined, *x, *y))
        .collect();
    assert_eq!(
        differing,
        (*start..*end).collect::<Vec<_>>(),
        "New's line on row {y}: from the label's pixel to the N's end"
    );
    let ink = pixel(lined, *start, *y).ok_or("no pixel")?;
    let ground = pixel(bare, *start, *y).ok_or("no pixel")?;
    let dark = |c: [u8; 3]| c.iter().map(|v| u32::from(*v)).sum::<u32>();
    assert!(
        dark(ink) + 300 < dark(ground),
        "the line {ink:?} on {ground:?}"
    );
    for row in [*y - 1, *y + 1] {
        assert_eq!(
            pixel(bare, *start, row),
            pixel(lined, *start, row),
            "one row: {row}"
        );
    }
    let title_rows = (file.y as u32)..((file.y + file.height) as u32);
    let title_cols = (file.x as u32)..((file.x + file.width) as u32);
    assert!(
        title_rows.into_iter().any(|y| title_cols
            .clone()
            .any(|x| pixel(bare, x, y) != pixel(lined, x, y))),
        "File's title draws its line"
    );
    Ok(())
}

/// A window of a [`context`] menu over the whole window, of `&Copy`,
/// `&Paste` and `Select &all`, a separator between the second and the
/// third, a bar titled `&File`, `&Edit` and `&Help` beside it, each with
/// entries.
fn context_window(r: &ResolvedTheme) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let entries = vec![
        Entry::mnemonic(r, "&Copy")
            .id(widget::Id::new("copy"))
            .on_press_maybe(Some(())),
        Entry::mnemonic(r, "&Paste").on_press_maybe(Some(())),
        separator(r),
        Entry::mnemonic(r, "Select &all").on_press_maybe(Some(())),
    ];
    context_window_of(r, entries)
}

/// A window of a context menu of `entries` over an empty underlay, the
/// window bar's titles `&File`, `&Edit` and `&Help`.
fn context_window_of(
    r: &ResolvedTheme,
    entries: Vec<Entry<'static, (), iced::Renderer>>,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    Ok(Window::new(context_element(r, entries)?, SIZE)?)
}

/// What [`context_window_of`] shows.
fn context_element(
    r: &ResolvedTheme,
    entries: Vec<Entry<'static, (), iced::Renderer>>,
) -> Mapped<El<'static>> {
    let titles = ['F', 'E', 'H'].map(|mark| MnemonicItem::new(Some(mark), true, true));
    let underlay = iced_widget::container(iced_widget::Space::new())
        .width(Length::Fill)
        .height(Length::Fill);
    let menu = context(r, underlay, entries, titles.to_vec())?.id(widget::Id::new("panel"));
    Ok(Element::from(menu))
}

/// The open context menu's rows' box and each entry, as laid out; `None`
/// where it is closed.
fn context_open(window: &mut Window<'_>) -> Option<(Rectangle, Vec<Rectangle>)> {
    context_menus(window).into_iter().next()
}

/// [`context_open`] of the context menu and of each submenu open from it.
fn context_menus(window: &mut Window<'_>) -> Vec<(Rectangle, Vec<Rectangle>)> {
    let viewport = Rectangle::with_size(window.size);
    let Some(mut overlay) = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    ) else {
        return Vec::new();
    };
    let node = overlay
        .as_overlay_mut()
        .layout(&window.renderer, window.size);
    Layout::new(&node)
        .children()
        .map(|menu| {
            (
                menu.bounds(),
                menu.children().map(|entry| entry.bounds()).collect(),
            )
        })
        .collect()
}

/// The context menu opened by a press of the right button at `point`.
fn right_click(window: &mut Window<'_>, point: Point) {
    hover(window, point);
    for event in [
        mouse::Event::ButtonPressed(mouse::Button::Right),
        mouse::Event::ButtonReleased(mouse::Button::Right),
    ] {
        let _ = send(window, Event::Mouse(event), at(point));
    }
}

/// A context menu takes its keys as KDE's (K643): a letter no row marks and
/// Alt with a bar title's letter, the title's menu holding entries, do
/// nothing and go no further, the menu open; a row's letter, with Alt or
/// not, triggers it and closes the menu; Down and Return trigger the current
/// row; Escape closes the menu, publishing nothing; Ctrl and a letter do
/// nothing and go no further (K1300). A press of the right button opens it
/// at the pointer.
#[test]
fn a_context_menu_takes_its_letters_and_keys_as_kdes() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let r = kde();
    let mut window = context_window(&r)?;
    let place = Point::new(100.0, 80.0);
    assert!(context_open(&mut window).is_none(), "closed at first");
    right_click(&mut window, place);
    let (panel, _) = context_open(&mut window).ok_or("a right click opens it")?;
    assert_eq!(panel.position(), place, "at the pointer");
    for (key, modifiers, what) in [
        ("x", Modifiers::empty(), "a letter no row marks"),
        ("f", Modifiers::ALT, "Alt and File's letter"),
        ("a", Modifiers::CTRL, "Ctrl and a row's letter"),
    ] {
        let (captured, told) = send_told(&mut window, letter(key, modifiers), at(place));
        assert!(captured, "{what} goes no further");
        assert_eq!(told, 0, "{what} publishes nothing");
        assert!(context_open(&mut window).is_some(), "{what} keeps it open");
    }
    for (key, modifiers) in [("p", Modifiers::empty()), ("a", Modifiers::ALT)] {
        let (captured, told) = send_told(&mut window, letter(key, modifiers), at(place));
        assert!(captured && told == 1, "{key} triggers its row");
        assert!(context_open(&mut window).is_none(), "{key} closes it");
        right_click(&mut window, place);
    }
    assert_eq!(key_at(&mut window, Named::ArrowDown, place), 0, "Down");
    assert_eq!(key_at(&mut window, Named::Enter, place), 1, "Return");
    assert!(context_open(&mut window).is_none(), "closed by Return");
    right_click(&mut window, place);
    assert_eq!(key_at(&mut window, Named::Escape, place), 0, "Escape");
    assert!(context_open(&mut window).is_none(), "closed by Escape");
    Ok(())
}

/// Review 41, M1: Escape with a modifier held closes the context menu as
/// `iced_aw` closes it, so the menu opened again is the connector's: its
/// panel painted, a letter no row marks taken, Down and Return triggering;
/// each modifier in a window of its own, the menu checked after each
/// (review 42, minor 3).
#[test]
fn escape_with_a_modifier_leaves_the_context_menu_whole() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let r = kde();
    let panel = rgb(crate::fill_of(&r.menu.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?);
    let place = Point::new(100.0, 80.0);
    for modifiers in [Modifiers::SHIFT, Modifiers::CTRL, Modifiers::ALT] {
        let mut window = context_window(&r)?;
        right_click(&mut window, place);
        assert!(context_open(&mut window).is_some(), "{modifiers:?}: open");
        let escape = crate::widgets::drop_down::tests::held_key(
            iced_core::keyboard::Key::Named(Named::Escape),
            None,
            false,
            modifiers,
        );
        let (captured, told) = send_told(&mut window, escape, at(place));
        assert!(captured && told == 0, "{modifiers:?}+Escape closes it");
        assert!(context_open(&mut window).is_none(), "{modifiers:?}: closed");
        let bare = shot(&mut window, mouse::Cursor::Unavailable);
        right_click(&mut window, place);
        let (_, entries) = context_open(&mut window).ok_or("a right click opens it again")?;
        let first = *entries.first().ok_or("no row")?;
        let (x, y) = ((first.x + 2.0) as u32, first.center_y() as u32);
        let painted = shot(&mut window, mouse::Cursor::Unavailable);
        let before = window.pixel(&bare, 1.0, x, y).ok_or("no pixel")?;
        assert!(
            !near(before, panel),
            "{modifiers:?}: the window under the panel is not its fill"
        );
        let now = window.pixel(&painted, 1.0, x, y).ok_or("no pixel")?;
        assert!(
            near(now, panel),
            "{modifiers:?}: {now:?}, the panel's fill {panel:?} is painted"
        );
        let (captured, told) = send_told(&mut window, letter("x", Modifiers::empty()), at(place));
        assert!(
            captured && told == 0,
            "{modifiers:?}: x is taken by the menu"
        );
        assert_eq!(key_at(&mut window, Named::ArrowDown, place), 0, "Down");
        assert_eq!(key_at(&mut window, Named::Enter, place), 1, "Return");
    }
    Ok(())
}

/// A context menu, open at (100, 80), of `&Recent` with a submenu of `&One`
/// and `&More`, More with one of `&Deep`, and of `&Copy`; each of them but
/// Recent and More publishes. With it, Recent's box and Copy's.
fn context_with_submenus(
    r: &ResolvedTheme,
) -> Result<(Window<'static>, [Rectangle; 2]), Box<dyn std::error::Error>> {
    let row = |label: &str| Entry::mnemonic(r, label).on_press_maybe(Some(()));
    let more = Entry::mnemonic(r, "&More").submenu(vec![row("&Deep")]);
    let recent = Entry::mnemonic(r, "&Recent").submenu(vec![row("&One"), more]);
    let mut window = context_window_of(r, vec![recent, row("&Copy")])?;
    right_click(&mut window, Point::new(100.0, 80.0));
    let (_, rows) = context_open(&mut window).ok_or("not open")?;
    let &[recent, copy] = rows.as_slice() else {
        return Err("not two rows".into());
    };
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    Ok((window, [recent, copy]))
}

/// A redraw `after` ms after `start` with the pointer at `point`, and a
/// frame drawn: how many menus of the context menu are open.
fn context_frame(
    window: &mut Window<'_>,
    start: iced_core::time::Instant,
    after: u64,
    point: Point,
) -> usize {
    let now = start + std::time::Duration::from_millis(after);
    let redraw = Event::Window(window::Event::RedrawRequested(now));
    let _ = send(window, redraw, at(point));
    let _ = shot(window, at(point));
    context_menus(window).len()
}

/// A context menu's submenu opens `timings.menu_hover_open_ms` after the
/// pointer came to rest on its row, kde-breeze's 150, where a bar's opens
/// (`menu.submenu_offset`: over the menu by 4, its panel's top level with
/// the row's), keeps its row highlighted while the pointer is in it, and
/// closes `timings.menu_hover_close_ms`, 300, after the pointer went to
/// another row.
#[test]
fn a_context_menus_submenu_opens_and_closes_under_the_pointer() -> TestResult {
    let r = kde();
    let (mut window, [recent, copy]) = context_with_submenus(&r)?;
    let start = iced_core::time::Instant::now();
    let go = |window: &mut Window<'_>, point: Point| {
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: point });
        let _ = send(window, moved, at(point));
    };
    go(&mut window, recent.center());
    for (after, menus) in [(0, 1), (100, 1), (150, 2)] {
        assert_eq!(
            context_frame(&mut window, start, after, recent.center()),
            menus,
            "at {after} ms"
        );
    }
    let menus = context_menus(&mut window);
    let [(menu, _), (submenu, rows)] = menus.as_slice() else {
        return Err("no submenu".into());
    };
    let look = menu_look(&r)?;
    let (_, lead) = look.pads(0);
    assert_eq!(submenu.x, menu.x + menu.width - 4.0);
    assert_eq!(submenu.y, recent.y + lead, "level with its row");
    let one = *rows.first().ok_or("no row")?;
    go(&mut window, one.center());
    for after in [200, 900] {
        let open = context_frame(&mut window, start, after, one.center());
        assert_eq!(open, 2, "the pointer in the submenu, {after} ms");
    }
    let hover =
        crate::state_fill_of(&r.menu.item(WidgetState::HOVER), "fill")?.ok_or("no hover fill")?;
    let panel = crate::fill_of(&r.menu.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?;
    let lit = rgb(composite_over(hover, panel));
    let pixels = shot(&mut window, at(one.center()));
    for (row, shown) in [(recent, true), (copy, false), (one, true)] {
        let (x, y) = ((row.x + 7.0) as u32, (row.y + row.height - 8.0) as u32);
        let pixel = window.pixel(&pixels, 1.0, x, y).ok_or("no pixel")?;
        assert_eq!(near(pixel, lit), shown, "{row:?}: {pixel:?}");
    }
    go(&mut window, copy.center());
    for (after, menus) in [(1000, 2), (1290, 2), (1300, 1)] {
        assert_eq!(
            context_frame(&mut window, start, after, copy.center()),
            menus,
            "left, at {after} ms"
        );
    }
    Ok(())
}

/// Under a theme that states no time a left submenu stays the
/// pointer on its way to a context menu's submenu crosses a row with a
/// submenu of its own and the one it left stays, as `iced_aw`'s
/// `SafeTriangle` keeps a bar's; straight down on that row it is not on its
/// way, and that row's submenu opens, and on a row with none it closes.
/// Without the triangle the row crossed opens its submenu in place of the
/// one the pointer goes to.
#[test]
fn a_pointer_on_its_way_to_a_context_menus_submenu_keeps_it() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    (r.timings.menu_hover_open_ms, r.timings.menu_hover_close_ms) = (None, None);
    // GTK's own submenus open at a press (GN-27).
    r.menu.interaction = None;
    let row = |label: &str| Entry::new(&r, label).on_press_maybe(Some(()));
    let four = ["1", "2", "3", "4"].map(row).into();
    let entries = vec![
        Entry::new(&r, "Recent documents").submenu(four),
        Entry::new(&r, "Old").submenu(vec![row("1")]),
        row("Copy"),
    ];
    let mut window = context_window_of(&r, entries)?;
    right_click(&mut window, Point::new(100.0, 80.0));
    let (_, rows) = context_open(&mut window).ok_or("not open")?;
    let &[recent, old, copy] = rows.as_slice() else {
        return Err("not three rows".into());
    };
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    let start = iced_core::time::Instant::now();
    // The pointer moved to `point`: how many rows the open submenu has.
    let go = |window: &mut Window<'_>, point: Point| {
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: point });
        let _ = send(window, moved, at(point));
        let _ = context_frame(window, start, 0, point);
        context_menus(window).get(1).map(|(_, rows)| rows.len())
    };
    let from = Point::new(recent.x + 10.0, recent.center_y());
    assert_eq!(go(&mut window, from), Some(4), "Recent's");
    let menus = context_menus(&mut window);
    let (_, rows) = menus.get(1).ok_or("no submenu")?;
    let to = rows.last().ok_or("no row")?.center();
    let part = (old.center_y() - from.y) / (to.y - from.y);
    let crossed = Point::new(from.x + (to.x - from.x) * part, old.center_y());
    assert!(old.contains(crossed), "{crossed:?} on {old:?}");
    assert_eq!(go(&mut window, crossed), Some(4), "on its way over Old");
    assert_eq!(go(&mut window, to), Some(4), "in Recent's submenu");
    assert_eq!(go(&mut window, from), Some(4), "back on Recent");
    let below = |row: Rectangle| Point::new(from.x, row.center_y());
    assert_eq!(go(&mut window, below(old)), Some(1), "straight down on Old");
    assert_eq!(go(&mut window, below(copy)), None, "on Copy");
    Ok(())
}

/// A finger's tap on a row that publishes closes the menus as a click does:
/// in a context menu, in a submenu a tap opened, and in a bar's menu.
/// Without it the row published and the menus stayed.
#[test]
fn a_tap_on_a_row_closes_the_menus() -> TestResult {
    let tap = |window: &mut Window<'_>, position: Point| -> usize {
        let id = touch::Finger(0);
        [
            touch::Event::FingerPressed { id, position },
            touch::Event::FingerLifted { id, position },
        ]
        .map(|event| send_told(window, Event::Touch(event), at(position)).1)
        .iter()
        .sum()
    };
    let r = kde();
    let (mut window, [_, copy]) = context_with_submenus(&r)?;
    assert_eq!(tap(&mut window, copy.center()), 1, "Copy's message");
    assert!(context_menus(&mut window).is_empty(), "closed by Copy");

    let (mut window, [recent, _]) = context_with_submenus(&r)?;
    assert_eq!(tap(&mut window, recent.center()), 0, "a tap on Recent");
    let _ = shot(&mut window, at(recent.center()));
    let menus = context_menus(&mut window);
    let (_, rows) = menus.get(1).ok_or("Recent's submenu is not open")?;
    let one = *rows.first().ok_or("no row")?;
    assert_eq!(tap(&mut window, one.center()), 1, "One's message");
    assert!(context_menus(&mut window).is_empty(), "closed by One");

    let (mut window, _, menu) = opened(&r)?;
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    let quit = *menu.rows.get(3).ok_or("no row")?;
    assert_eq!(tap(&mut window, quit.center()), 1, "Quit's message");
    assert!(open(&mut window).is_empty(), "the bar's closed by Quit");
    Ok(())
}

/// A key a context menu takes ends the pointer's waits: moved again long
/// after, the pointer off an open submenu's row waits the whole 300 ms
/// before the submenu closes, and on a submenu's row the whole 150 before
/// it opens. Kept over the key, both were over at the first redraw.
#[test]
fn a_key_ends_the_pointers_waits_in_a_context_menu() -> TestResult {
    let r = kde();
    let unmarked = || letter("x", iced_core::keyboard::Modifiers::empty());
    for leaving in [true, false] {
        let (mut window, [recent, copy]) = context_with_submenus(&r)?;
        let start = iced_core::time::Instant::now();
        let go = |window: &mut Window<'_>, point: Point| {
            let moved = Event::Mouse(mouse::Event::CursorMoved { position: point });
            let _ = send(window, moved, at(point));
        };
        let on = recent.center();
        go(&mut window, on);
        assert_eq!(context_frame(&mut window, start, 0, on), 1);
        let (point, frames) = if leaving {
            let off = copy.center();
            assert_eq!(context_frame(&mut window, start, 150, on), 2, "opened");
            go(&mut window, off);
            assert_eq!(context_frame(&mut window, start, 160, off), 2, "left");
            (off, [(5000, 2), (5290, 2), (5300, 1)])
        } else {
            (on, [(5000, 1), (5140, 1), (5150, 2)])
        };
        let (taken, told) = send_told(&mut window, unmarked(), at(point));
        assert!(taken && told == 0, "a letter no row marks");
        go(&mut window, point);
        for (after, menus) in frames {
            assert_eq!(
                context_frame(&mut window, start, after, point),
                menus,
                "leaving {leaving}, at {after} ms"
            );
        }
    }
    Ok(())
}

/// The context menu of `entries` opened at `place` and drawn, and the
/// middle of its second row.
fn context_drawn(
    r: &ResolvedTheme,
    entries: Vec<Entry<'static, (), iced::Renderer>>,
    place: Point,
) -> Result<(Window<'static>, Point), Box<dyn std::error::Error>> {
    let mut window = context_window_of(r, entries)?;
    right_click(&mut window, place);
    let (_, rows) = context_open(&mut window).ok_or("not open")?;
    let second = rows.get(1).ok_or("no second row")?.center();
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    Ok((window, second))
}

/// A view that takes the first row away while a context menu is open puts
/// another row in the place of each: the submenu open from the second closes
/// instead of showing the next one's, the keys' current row is none, so that
/// Return triggers nothing, and the wait of the row the pointer rested on
/// starts anew on the one under it now. A view of the same rows keeps the
/// submenu, and so does one that renames its row but not the row's id.
#[test]
fn another_row_in_its_place_closes_a_context_menus_submenu() -> TestResult {
    use iced_core::keyboard::key::Named;
    let r = kde();
    let publishes = |label: &str| Entry::new(&r, label).on_press_maybe(Some(()));
    let opens = |label: &str| Entry::new(&r, label).submenu(vec![publishes("one")]);
    let place = Point::new(100.0, 80.0);
    let named = |label: &str| opens(label).id(widget::Id::new("recent"));
    let changes = [
        (opens("Recent"), vec![opens("Recent"), opens("Share")], 1),
        (opens("Recent"), vec![publishes("Undo"), opens("Recent")], 2),
        (named("Recent"), vec![publishes("Undo"), named("Files")], 2),
        (named("Recent"), vec![publishes("Undo"), opens("Recent")], 1),
    ];
    for (index, (opener, rows, menus)) in changes.into_iter().enumerate() {
        let (mut window, row) = context_drawn(&r, vec![publishes("Undo"), opener], place)?;
        assert_eq!(click(&mut window, row), 0);
        assert_eq!(context_menus(&mut window).len(), 2, "change {index}: open");
        window.rebuild(context_element(&r, rows)?);
        assert_eq!(context_menus(&mut window).len(), menus, "change {index}");
    }

    let before = || vec![publishes("Undo"), publishes("Copy"), publishes("Paste")];
    for (taken, told) in [(true, 0), (false, 1)] {
        let (mut window, _) = context_drawn(&r, before(), place)?;
        for _ in 0..2 {
            assert_eq!(key_at(&mut window, Named::ArrowDown, place), 0, "Down");
        }
        let rows = before().split_off(usize::from(taken));
        window.rebuild(context_element(&r, rows)?);
        let _ = shot(&mut window, at(place));
        let published = key_at(&mut window, Named::Enter, place);
        assert_eq!(published, told, "the first row taken: {taken}");
    }

    let before = || vec![publishes("Undo"), opens("Recent"), opens("Share")];
    for (taken, menus) in [(true, 1), (false, 2)] {
        let (mut window, row) = context_drawn(&r, before(), place)?;
        let start = iced_core::time::Instant::now();
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: row });
        let _ = send(&mut window, moved, at(row));
        assert_eq!(context_frame(&mut window, start, 0, row), 1);
        let rows = before().split_off(usize::from(taken));
        window.rebuild(context_element(&r, rows)?);
        let _ = shot(&mut window, at(row));
        let open = context_frame(&mut window, start, 150, row);
        assert_eq!(open, menus, "resting, the first row taken: {taken}");
    }
    Ok(())
}

/// The wheel turned over an open context menu, on whichever of its entries,
/// reaches nothing under it, and off the menu it does. Without the menu's
/// own pointer the area below took it over a submenu's row, a separator and
/// a disabled row.
#[test]
fn a_context_menu_covers_what_lies_under_it() -> TestResult {
    let r = kde();
    let entries = vec![
        Entry::new(&r, "Recent").submenu(vec![Entry::new(&r, "one").on_press_maybe(Some(()))]),
        separator(&r),
        Entry::new(&r, "Gone"),
        Entry::new(&r, "Copy").on_press_maybe(Some(())),
    ];
    let space = iced_widget::Space::new()
        .width(Length::Fill)
        .height(Length::Fill);
    let underlay = iced_widget::mouse_area(space).on_scroll(|_| ());
    let menu = context(&r, underlay, entries, Vec::new())?;
    let mut window = Window::new(Element::from(menu), SIZE)?;
    right_click(&mut window, Point::new(100.0, 80.0));
    let (_, rows) = context_open(&mut window).ok_or("not open")?;
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
    });
    assert_eq!(rows.len(), 4);
    for (index, row) in rows.iter().enumerate() {
        let (_, told) = send_told(&mut window, wheel.clone(), at(row.center()));
        assert_eq!(told, 0, "over entry {index}");
    }
    let (_, told) = send_told(&mut window, wheel, at(Point::new(20.0, 20.0)));
    assert_eq!(told, 1, "off the menu");
    assert!(context_open(&mut window).is_some(), "open still");
    Ok(())
}

/// A press on a context menu's submenu row opens the submenu at once, the
/// release keeping it, and one on a row of a submenu, however deep,
/// publishes once and closes every menu; a press outside them closes them
/// all and publishes nothing.
#[test]
fn a_click_in_a_context_menus_submenu_triggers_its_row() -> TestResult {
    let r = kde();
    for outside in [false, true] {
        let (mut window, [recent, _]) = context_with_submenus(&r)?;
        assert_eq!(click(&mut window, recent.center()), 0, "a click on Recent");
        let _ = shot(&mut window, at(recent.center()));
        let menus = context_menus(&mut window);
        let (_, rows) = menus.get(1).ok_or("Recent's submenu is not open")?;
        let more = *rows.get(1).ok_or("no row")?;
        assert_eq!(click(&mut window, more.center()), 0, "a click on More");
        let _ = shot(&mut window, at(more.center()));
        let menus = context_menus(&mut window);
        let (_, rows) = menus.get(2).ok_or("More's submenu is not open")?;
        let deep = *rows.first().ok_or("no row")?;
        let (point, told) = if outside {
            (Point::new(5.0, 5.0), 0)
        } else {
            (deep.center(), 1)
        };
        assert_eq!(click(&mut window, point), told, "outside: {outside}");
        assert!(context_menus(&mut window).is_empty(), "outside: {outside}");
    }
    Ok(())
}

/// The keys in a context menu's submenus are a bar's menus' (K576, K578,
/// K642): Right opens the current row's with its first row current, Left
/// and Escape close the deepest alone, a letter is the deepest menu's, and
/// Return triggers its current row and closes them all.
#[test]
fn a_context_menus_submenus_take_a_bars_keys() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let r = kde();
    let (mut window, _) = context_with_submenus(&r)?;
    let away = Point::new(5.0, 5.0);
    for (key, menus) in [
        (Named::ArrowDown, 1),
        (Named::ArrowRight, 2),
        (Named::ArrowDown, 2),
        (Named::ArrowRight, 3),
        (Named::ArrowLeft, 2),
        (Named::Enter, 3),
        (Named::Escape, 2),
        (Named::Escape, 1),
        (Named::ArrowLeft, 1),
        (Named::ArrowRight, 2),
    ] {
        assert_eq!(key_at(&mut window, key, away), 0, "{key:?} publishes");
        assert_eq!(context_menus(&mut window).len(), menus, "{key:?}");
    }
    let plain = |key: &str| letter(key, Modifiers::empty());
    assert_eq!(
        typed_at(&mut window, plain("c"), away),
        0,
        "Copy's, the menu's"
    );
    assert_eq!(context_menus(&mut window).len(), 2, "c does nothing");
    assert_eq!(typed_at(&mut window, plain("m"), away), 0, "More's");
    assert_eq!(context_menus(&mut window).len(), 3, "m opens More's");
    assert_eq!(key_at(&mut window, Named::Enter, away), 1, "Return on Deep");
    assert!(context_menus(&mut window).is_empty(), "all closed");
    Ok(())
}

/// Where a submenu of a context menu opens: to the right of its row, left
/// of it from right to left, on the other side where there is no room, and
/// up into the window ([`branch_place`]).
#[test]
fn a_context_menus_submenu_is_kept_in_the_window() -> TestResult {
    let r = kde();
    let mut look = menu_look(&r)?;
    let (size, bounds) = (Size::new(60.0, 90.0), Size::new(300.0, 200.0));
    let row = |x: f32, y: f32| Rectangle {
        x,
        y,
        width: 100.0,
        height: 29.0,
    };
    let (at_left, at_right) = (row(20.0, 50.0), row(190.0, 50.0));
    let place = |look: &MenuLook, row| branch_place(look, row, 0.0, size, bounds);
    assert_eq!(place(&look, at_left), Point::new(116.0, 50.0));
    assert_eq!(place(&look, at_right), Point::new(134.0, 50.0));
    assert_eq!(place(&look, row(20.0, 150.0)), Point::new(116.0, 110.0));
    look.rtl = true;
    assert_eq!(place(&look, at_right), Point::new(134.0, 50.0));
    assert_eq!(place(&look, at_left), Point::new(116.0, 50.0));
    Ok(())
}

/// The open menu's submenu stands where [`branch_place`] puts it, over the
/// menu by kde-breeze's 4: right of the row left to right, left of it right
/// to left, on the other side at the window's edge, and moved up at its
/// foot; a click on its first row there triggers it. A submenu laid at one
/// place in every window misses three of the sides.
#[test]
fn a_context_menus_submenu_opens_on_the_side_with_room() -> TestResult {
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    let (right, foot) = (SIZE.width - 5.0, SIZE.height - 5.0);
    for (r, pointer, rightward) in [
        (kde(), (100.0, 80.0), true),
        (kde(), (right, 80.0), false),
        (kde(), (100.0, foot), true),
        (rtl.clone(), (300.0, 80.0), false),
        (rtl, (5.0, 80.0), true),
    ] {
        let row = |label: &str| Entry::new(&r, label).on_press_maybe(Some(()));
        let four = ["1", "2", "3", "4"].map(row).into();
        let entries = vec![row("Copy"), Entry::new(&r, "Recent").submenu(four)];
        let (mut window, recent) = context_drawn(&r, entries, Point::from(pointer))?;
        assert_eq!(click(&mut window, recent), 0, "{pointer:?}");
        let _ = shot(&mut window, at(recent));
        let menus = context_menus(&mut window);
        let [(menu, rows), (submenu, first)] = menus.as_slice() else {
            return Err(format!("{pointer:?}: no submenu").into());
        };
        let x = if rightward {
            menu.x + menu.width - 4.0
        } else {
            menu.x + 4.0 - submenu.width
        };
        let level = rows.get(1).ok_or("no second row")?.y;
        let y = level.min(SIZE.height - submenu.height);
        assert_eq!(y < level, pointer.1 == foot, "{pointer:?}: moved up");
        assert!(
            (submenu.x - x).abs() < 0.01 && (submenu.y - y).abs() < 0.01,
            "{pointer:?}: {submenu:?} of {menu:?}, not at ({x}, {y})"
        );
        let one = first.first().ok_or("no row")?.center();
        assert_eq!(click(&mut window, one), 1, "{pointer:?}: its first row");
    }
    Ok(())
}

/// Review 41, minor 2 (review 42, minor 2): a context menu's row holding
/// a submenu publishes nothing, though it was given a message: a click on
/// it, and its letter, which each open the submenu.
#[test]
fn a_context_row_with_a_submenu_publishes_nothing() -> TestResult {
    let r = kde();
    let entries = vec![
        Entry::mnemonic(&r, "&Recent")
            .on_press_maybe(Some(()))
            .submenu(vec![Entry::new(&r, "one").on_press_maybe(Some(()))]),
        Entry::mnemonic(&r, "&Copy").on_press_maybe(Some(())),
    ];
    let mut window = context_window_of(&r, entries)?;
    let place = Point::new(100.0, 80.0);
    right_click(&mut window, place);
    let (_, entries) = context_open(&mut window).ok_or("not open")?;
    let recent = *entries.first().ok_or("no row")?;
    let _ = shot(&mut window, at(place));
    assert_eq!(click(&mut window, recent.center()), 0, "a click on Recent");
    assert_eq!(context_menus(&mut window).len(), 2, "after the click");
    let escape = iced_core::keyboard::key::Named::Escape;
    for _ in 0..2 {
        assert_eq!(key_at(&mut window, escape, place), 0, "Escape");
    }
    assert!(context_open(&mut window).is_none(), "closed by Escape");
    right_click(&mut window, place);
    let (_, told) = send_told(
        &mut window,
        letter("r", iced_core::keyboard::Modifiers::empty()),
        at(place),
    );
    assert_eq!(told, 0, "Recent's letter");
    assert_eq!(context_menus(&mut window).len(), 2, "after its letter");
    Ok(())
}

/// The row of `entries` a shot of the open context menu draws current, in
/// `menu.item(HOVER).fill` over the panel, none where none is.
fn lit_context_row(
    window: &mut Window<'_>,
    r: &ResolvedTheme,
    entries: &[Rectangle],
) -> Result<Option<usize>, Box<dyn std::error::Error>> {
    let hover_fill =
        crate::state_fill_of(&r.menu.item(WidgetState::HOVER), "fill")?.ok_or("no hover fill")?;
    let panel = crate::fill_of(&r.menu.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?;
    let lit = rgb(composite_over(hover_fill, panel));
    let shot = shot(window, mouse::Cursor::Unavailable);
    let mut found = None;
    for (index, row) in entries.iter().enumerate() {
        let pixel = window
            .pixel(&shot, 1.0, (row.x + 7.0) as u32, row.center_y() as u32)
            .ok_or("no pixel")?;
        if near(pixel, lit) {
            if found.is_some() {
                return Err("two rows drawn current".into());
            }
            found = Some(index);
        }
    }
    Ok(found)
}

/// Review 41, S1 (K643, K573 to K578): in a context menu rows sharing a
/// letter become current in turn from none, wrapping, and Return triggers
/// the current one; End, Home, Down, Up, Page Down and Page Up move the
/// current row as in a bar's menu.
#[test]
fn a_context_menu_s_shared_letters_and_keys_move_its_current_row() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let r = kde();
    let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
    let made = || vec![row("&Delete"), row("&Duplicate"), row("&Copy")];
    let mut window = context_window_of(&r, made())?;
    let place = Point::new(100.0, 80.0);
    right_click(&mut window, place);
    let (_, entries) = context_open(&mut window).ok_or("not open")?;
    assert_eq!(
        lit_context_row(&mut window, &r, &entries)?,
        None,
        "none at first"
    );
    for want in [0, 1, 0] {
        let (captured, told) = send_told(&mut window, letter("d", Modifiers::empty()), at(place));
        assert!(captured && told == 0, "d triggers nothing");
        assert_eq!(lit_context_row(&mut window, &r, &entries)?, Some(want), "d");
    }
    assert_eq!(key_at(&mut window, Named::Enter, place), 1, "Return");
    assert!(context_open(&mut window).is_none(), "closed by Return");
    right_click(&mut window, place);
    for (key, want) in [
        (Named::End, 2),
        (Named::Home, 0),
        (Named::ArrowDown, 1),
        (Named::ArrowUp, 0),
        (Named::PageDown, 2),
        (Named::PageUp, 0),
    ] {
        assert_eq!(
            key_at(&mut window, key, place),
            0,
            "{key:?} publishes nothing"
        );
        assert_eq!(
            lit_context_row(&mut window, &r, &entries)?,
            Some(want),
            "{key:?}"
        );
    }
    Ok(())
}

/// Review 41, S1 (K643, K593): while Alt is held the context menu's marked
/// letters are underlined: a shot with Alt held differs from the one at rest
/// inside the marked row alone, under its label, and Alt let go draws it as
/// at rest again.
#[test]
fn a_context_menu_underlines_its_marks_while_alt_is_held() -> TestResult {
    use iced_core::keyboard::Modifiers;
    let r = kde();
    let mut window = context_window(&r)?;
    let place = Point::new(100.0, 80.0);
    right_click(&mut window, place);
    let (_, entries) = context_open(&mut window).ok_or("not open")?;
    let rest = shot(&mut window, mouse::Cursor::Unavailable);
    let alt = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
    let _ = send(&mut window, alt(Modifiers::ALT), at(place));
    let held = shot(&mut window, mouse::Cursor::Unavailable);
    let copy = *entries.first().ok_or("no row")?;
    let marked: Vec<Rectangle> = [0, 1, 3]
        .iter()
        .filter_map(|index| entries.get(*index).copied())
        .collect();
    let panel = rgb(crate::fill_of(&r.menu.panel(WidgetState::NONE), "fill")?.ok_or("no panel")?);
    let label = text_color_of(&r.menu.item_label(WidgetState::NONE)).ok_or("no label colour")?;
    let ink = rgb(composite_over(
        label,
        Color::from_rgb8(panel[0], panel[1], panel[2]),
    ));
    let (width, height) = (window.size.width as u32, window.size.height as u32);
    let mut lined = 0;
    for y in 0..height {
        for x in 0..width {
            let (Some(was), Some(now)) = (
                window.pixel(&rest, 1.0, x, y),
                window.pixel(&held, 1.0, x, y),
            ) else {
                return Err(format!("no pixel at {x}, {y}").into());
            };
            if was == now {
                continue;
            }
            let point = Point::new(x as f32 + 0.5, y as f32 + 0.5);
            assert!(
                marked.iter().any(|row| row.contains(point)),
                "{point:?} changed outside the marked rows"
            );
            if copy.contains(point) && near(was, panel) && near(now, ink) {
                lined += 1;
            }
        }
    }
    assert!(lined > 0, "no line in the label's colour under Copy's C");
    let _ = send(&mut window, alt(Modifiers::empty()), at(place));
    assert_eq!(
        shot(&mut window, mouse::Cursor::Unavailable),
        rest,
        "Alt let go"
    );
    Ok(())
}

/// A context menu acts on a release of the left button as a bar's menu
/// ([`Record::release`]): a click on the separator keeps it open, a click
/// on a row publishes its message and closes it; an operation finds its
/// panel as drawn by its id and its first row by its own.
#[test]
fn a_context_menu_s_click_and_ids_are_a_bar_menu_s() -> TestResult {
    let r = kde();
    let mut window = context_window(&r)?;
    let place = Point::new(100.0, 80.0);
    right_click(&mut window, place);
    let (_, entries) = context_open(&mut window).ok_or("not open")?;
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    let separator = *entries.get(2).ok_or("no separator")?;
    assert_eq!(click(&mut window, separator.center()), 0, "the separator");
    assert!(
        context_open(&mut window).is_some(),
        "open after the separator"
    );
    let found = operated(&mut window)?;
    let named = |id: &'static str| {
        (found.boxes.iter())
            .find(|(each, _)| each.as_ref() == Some(&widget::Id::new(id)))
            .map(|(_, bounds)| *bounds)
    };
    let panel = named("panel").ok_or("no panel")?;
    let copy = named("copy").ok_or("no Copy")?;
    let look = menu_look(&r)?;
    let [left, _] = look.inset;
    let ([top, _], _) = look.pads(0);
    assert_eq!(
        (copy.x - panel.x, copy.y - panel.y),
        (left, top),
        "Copy inside the panel's padding and line"
    );
    let first = *entries.first().ok_or("no row")?;
    assert_eq!(click(&mut window, first.center()), 1, "Copy's message");
    assert!(context_open(&mut window).is_none(), "closed by Copy");
    Ok(())
}

/// Probe Q27's placements of a context menu 76 x 153 on a screen 1600 x
/// 1000 at scale 1, and 1280 x 800 logical at 1.25, the pointer's device
/// point taken over 1.25 there (kde-more.md K701 to K703): the menu's logical
/// corner, from the panel's first device pixel at 1 and from the menu's
/// logical position the rows state at 1.25.
#[test]
fn a_context_menu_is_placed_as_kdes() {
    let menu = Size::new(76.0, 153.0);
    let one = Size::new(1600.0, 1000.0);
    let device = |x: f32, y: f32| Point::new(x / 1.25, y / 1.25);
    let scaled = Size::new(1280.0, 800.0);
    for (pointer, screen, rtl, want, row) in [
        (Point::new(400.0, 300.0), one, false, (400.0, 300.0), "K701"),
        (Point::new(401.0, 302.0), one, false, (401.0, 302.0), "K701"),
        (Point::new(400.0, 300.0), one, true, (324.0, 300.0), "K701"),
        (Point::new(401.0, 302.0), one, true, (325.0, 302.0), "K701"),
        (device(401.0, 302.0), scaled, false, (321.0, 242.0), "K701"),
        (device(400.0, 300.0), scaled, true, (244.0, 240.0), "K701"),
        (device(401.0, 302.0), scaled, true, (245.0, 242.0), "K701"),
        (
            Point::new(1560.0, 300.0),
            one,
            false,
            (1524.0, 300.0),
            "K702",
        ),
        (
            Point::new(1599.0, 300.0),
            one,
            false,
            (1524.0, 300.0),
            "K702",
        ),
        (
            device(1560.0, 300.0),
            scaled,
            false,
            (1204.0, 240.0),
            "K702",
        ),
        (Point::new(40.0, 300.0), one, true, (40.0, 300.0), "K702"),
        (
            Point::new(1599.0, 300.0),
            one,
            true,
            (1523.0, 300.0),
            "K702",
        ),
        (Point::new(400.0, 980.0), one, false, (400.0, 827.0), "K703"),
        (Point::new(400.0, 999.0), one, false, (400.0, 846.0), "K703"),
        (device(400.0, 998.0), scaled, false, (320.0, 645.0), "K703"),
        (
            Point::new(1560.0, 980.0),
            one,
            false,
            (1524.0, 827.0),
            "K703",
        ),
        (
            Point::new(1560.0, 980.0),
            one,
            true,
            (1484.0, 827.0),
            "K703",
        ),
        (Point::new(40.0, 980.0), one, true, (40.0, 827.0), "K703"),
    ] {
        assert_eq!(
            context_place(pointer, menu, screen, rtl),
            Point::new(want.0, want.1),
            "{row}: {pointer:?} on {screen:?}, right to left {rtl}"
        );
    }
}

/// The open context menu stands where [`context_place`] puts it: right
/// of the pointer left to right, left of it right to left, slid in at its
/// own side's edge, flipped at the opposite edge and at the bottom.
#[test]
fn a_context_menu_opens_at_the_pointer_by_the_direction() -> TestResult {
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    for (r, right_to_left) in [(kde(), false), (rtl, true)] {
        let mut window = context_window(&r)?;
        right_click(&mut window, Point::new(100.0, 80.0));
        let (panel, _) = context_open(&mut window).ok_or("not open")?;
        let size = panel.size();
        assert!(
            size.width < 200.0 && size.height < 200.0,
            "{size:?}: room on either side of the pointers below"
        );
        let edge = SIZE.width - 5.0;
        let bottom = SIZE.height - 5.0;
        let cases = if right_to_left {
            [
                ((250.0, 80.0), (250.0 - size.width, 80.0)),
                ((5.0, 80.0), (5.0, 80.0)),
                ((edge, 80.0), (edge - size.width, 80.0)),
                ((250.0, bottom), (250.0 - size.width, bottom - size.height)),
            ]
        } else {
            [
                ((100.0, 80.0), (100.0, 80.0)),
                ((5.0, 80.0), (5.0, 80.0)),
                ((edge, 80.0), (SIZE.width - size.width, 80.0)),
                ((100.0, bottom), (100.0, bottom - size.height)),
            ]
        };
        for ((x, y), (want_x, want_y)) in cases {
            let escape = crate::widgets::drop_down::tests::held_key(
                keyboard::Key::Named(keyboard::key::Named::Escape),
                None,
                false,
                keyboard::Modifiers::empty(),
            );
            let _ = send(&mut window, escape, mouse::Cursor::Unavailable);
            assert!(
                context_open(&mut window).is_none(),
                "closed before ({x}, {y})"
            );
            right_click(&mut window, Point::new(x, y));
            let (panel, _) = context_open(&mut window).ok_or("not open")?;
            assert_eq!(
                (panel.x, panel.y),
                (want_x, want_y),
                "right to left {right_to_left}: the pointer at ({x}, {y})"
            );
        }
    }
    Ok(())
}

/// Review 42, S2 (K701): the pointer's place is rounded on the screen.
/// At 1.25 in a window whose client area starts at device x 102, a press
/// at device x 503 on the screen (logical 320.8 in the window) is at the
/// screen's logical r(402.4) = 402, the window's 402 less r(81.6) = 82, so
/// the menu stands at 320, where rounded in the window it would stand at
/// 321; with no origin stated, the window's rounding, 321.
#[test]
fn a_context_menu_rounds_the_pointer_on_the_screen() -> TestResult {
    let r = kde();
    for (origin, want) in [(Some(Point::new(102.0, 0.0)), 320.0), (None, 321.0)] {
        let entries = vec![Entry::mnemonic(&r, "&Copy").on_press_maybe(Some(()))];
        let underlay = iced_widget::container(iced_widget::Space::new())
            .width(Length::Fill)
            .height(Length::Fill);
        let menu = context(&r, underlay, entries, Vec::new())?;
        let scaled = crate::widgets::window_scale_at(Some(1.25), origin, menu);
        let mut window = Window::new(scaled, SIZE)?;
        right_click(&mut window, Point::new(320.8, 80.0));
        let (panel, _) = context_open(&mut window).ok_or("not open")?;
        assert_eq!((panel.x, panel.y), (want, 80.0), "origin {origin:?}");
    }
    Ok(())
}

/// A press outside the open context menu closes it and goes no further
/// (K705, K706): a right press opens no menu at its point, a left
/// press over a button under it neither presses nor clicks the button.
#[test]
fn a_press_outside_a_context_menu_only_closes_it() -> TestResult {
    let r = kde();
    let entries = vec![Entry::mnemonic(&r, "&Copy").on_press_maybe(Some(()))];
    let underlay = iced_widget::button(iced_widget::Space::new())
        .on_press(())
        .width(Length::Fill)
        .height(Length::Fill);
    let menu = context(&r, underlay, entries, Vec::new())?;
    let mut window = Window::new(Element::from(menu), SIZE)?;
    let away = Point::new(400.0, 300.0);
    assert_eq!(
        click(&mut window, away),
        1,
        "the button under the menu acts"
    );
    for button in [mouse::Button::Right, mouse::Button::Left] {
        right_click(&mut window, Point::new(100.0, 80.0));
        assert!(context_open(&mut window).is_some(), "{button:?}: open");
        hover(&mut window, away);
        let (captured, told) = send_told(
            &mut window,
            Event::Mouse(mouse::Event::ButtonPressed(button)),
            at(away),
        );
        assert!(captured && told == 0, "{button:?}: the press is the menu's");
        assert!(context_open(&mut window).is_none(), "{button:?}: closed");
        let (_, told) = send_told(
            &mut window,
            Event::Mouse(mouse::Event::ButtonReleased(button)),
            at(away),
        );
        assert_eq!(told, 0, "{button:?}: the release clicks nothing");
        assert!(
            context_open(&mut window).is_none(),
            "{button:?}: no menu again"
        );
    }
    Ok(())
}

/// The press outside follows `layout.context_menu_dismissal`, not the
/// placement: kde-breeze with the dismissal unstated hands a left press
/// outside on to the button under the menu; adwaita stating
/// `OutsidePressConsumed` uses it up.
#[test]
fn the_outside_press_follows_the_dismissal_datum() -> TestResult {
    let mut kde_unstated = kde();
    kde_unstated.layout.context_menu_dismissal = None;
    let mut adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    adwaita.layout.context_menu_dismissal =
        Some(native_theme::ContextMenuDismissal::OutsidePressConsumed);
    for (r, told, what) in [
        (kde_unstated, 1, "kde unstated"),
        (adwaita, 0, "adwaita stating"),
    ] {
        let entries = vec![Entry::mnemonic(&r, "&Copy").on_press_maybe(Some(()))];
        let underlay = iced_widget::button(iced_widget::Space::new())
            .on_press(())
            .width(Length::Fill)
            .height(Length::Fill);
        let menu = context(&r, underlay, entries, Vec::new())?;
        let mut window = Window::new(Element::from(menu), SIZE)?;
        right_click(&mut window, Point::new(100.0, 80.0));
        assert!(context_open(&mut window).is_some(), "{what}: open");
        assert_eq!(
            click(&mut window, Point::new(400.0, 300.0)),
            told,
            "{what}: the button under the menu"
        );
        assert!(context_open(&mut window).is_none(), "{what}: closed");
    }
    Ok(())
}

/// Review 43, minor 1: the dismissal datum speaks of the mouse's buttons
/// alone and no reading measured a finger, so under kde-breeze's
/// `OutsidePressConsumed` a finger's press outside the open menu is
/// `iced_aw`'s: it closes the menu and goes on to the button under it,
/// which a tap there then clicks, where a left click is used up.
#[test]
fn a_fingers_press_outside_is_iced_aws() -> TestResult {
    let r = kde();
    assert_eq!(
        r.layout.context_menu_dismissal,
        Some(native_theme::ContextMenuDismissal::OutsidePressConsumed)
    );
    let entries = vec![Entry::mnemonic(&r, "&Copy").on_press_maybe(Some(()))];
    let underlay = iced_widget::button(iced_widget::Space::new())
        .on_press(())
        .width(Length::Fill)
        .height(Length::Fill);
    let menu = context(&r, underlay, entries, Vec::new())?;
    let mut window = Window::new(Element::from(menu), SIZE)?;
    right_click(&mut window, Point::new(100.0, 80.0));
    assert!(context_open(&mut window).is_some(), "open");
    let away = Point::new(400.0, 300.0);
    let finger = Event::Touch(touch::Event::FingerPressed {
        id: touch::Finger(0),
        position: away,
    });
    let (_, pressed) = send_told(&mut window, finger, at(away));
    let lifted = Event::Touch(touch::Event::FingerLifted {
        id: touch::Finger(0),
        position: away,
    });
    let (_, lifted) = send_told(&mut window, lifted, at(away));
    assert_eq!(pressed + lifted, 1, "the button under the menu");
    assert!(context_open(&mut window).is_none(), "closed");
    right_click(&mut window, Point::new(100.0, 80.0));
    assert!(context_open(&mut window).is_some(), "open again");
    assert_eq!(click(&mut window, away), 0, "a left click used up");
    Ok(())
}

/// Under a theme that does not place popups as KDE, its
/// `layout.popup_placement` and its dismissal unstated, `iced_aw` places the context menu, flipped to
/// the pointer's left at the right edge, and a left press outside it goes
/// on to the button under it.
#[test]
fn under_another_theme_iced_aw_places_the_context_menu() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.layout.popup_placement = None;
    r.layout.context_menu_dismissal = None;
    r.menu.interaction = None;
    let entries = vec![Entry::mnemonic(&r, "&Copy").on_press_maybe(Some(()))];
    let underlay = iced_widget::button(iced_widget::Space::new())
        .on_press(())
        .width(Length::Fill)
        .height(Length::Fill);
    let menu = context(&r, underlay, entries, Vec::new())?;
    let mut window = Window::new(Element::from(menu), SIZE)?;
    let edge = Point::new(SIZE.width - 5.0, 80.0);
    right_click(&mut window, edge);
    let (panel, _) = context_open(&mut window).ok_or("not open")?;
    assert_eq!(
        (panel.x, panel.y),
        (edge.x - panel.width, edge.y),
        "flipped to the pointer's left"
    );
    let away = Point::new(100.0, 300.0);
    assert_eq!(click(&mut window, away), 1, "the press reaches the button");
    assert!(context_open(&mut window).is_none(), "closed");
    Ok(())
}

/// Review 42, M2 (K692, K693): Alt+F pressed twice while the bar
/// is disabled clicks `&Find`, alone, each time; those presses are no tie's
/// turns, so with the bar enabled again the first Alt+F is Find's turn
/// again: it takes the focus and opens no menu.
#[test]
fn presses_while_the_bar_is_disabled_take_no_turn() -> TestResult {
    use iced_core::keyboard::Modifiers;
    let off = Point::new(380.0, 380.0);
    let r = kde();
    let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
    let find = || -> Result<El<'static>, crate::Unmapped> {
        let line =
            crate::widgets::MnemonicLine::new(&r, &r.button.label(WidgetState::NONE), "&Find");
        Ok(
            crate::widgets::Button::mnemonic(&r, crate::widgets::ButtonKind::Plain, line)?
                .id(widget::Id::new("find"))
                .on_press_maybe(Some(()))
                .into(),
        )
    };
    let page = |bar: El<'static>| -> Result<El<'static>, crate::Unmapped> {
        Ok(crate::widgets::window_scale(
            Some(1.0),
            iced_widget::column![bar, find()?],
        ))
    };
    let disabled = mnemonic_bar_disabled(&r, vec!["&File"])?;
    let mut window = Window::new(page(disabled)?, SIZE)?;
    let alt_f = || letter("f", Modifiers::ALT);
    for press in 1..=2 {
        assert_eq!(
            typed_at(&mut window, alt_f(), off),
            1,
            "press {press}: Find alone, clicked"
        );
    }
    window.rebuild(page(mnemonic_bar(&r, vec![("&File", vec![row("&New")])])?)?);
    assert_eq!(typed_at(&mut window, alt_f(), off), 0, "nothing clicked");
    assert_eq!(
        window.focused(),
        Some(widget::Id::new("find")),
        "Find's turn first"
    );
    assert_eq!(open_title(&window)?, None, "no menu");
    Ok(())
}

/// K622, K654, K661: a push button `&Find` and the bar's title `&File`
/// share F under a `window_scale`: the control takes its turn first (the
/// focus, nothing clicked), then the title (its menu opens), and after the
/// title's menu is closed by Escape the control's turn comes again.
#[test]
fn a_bar_s_titles_and_the_window_s_buttons_share_a_letter() -> TestResult {
    use iced_core::keyboard::Modifiers;
    use iced_core::keyboard::key::Named;
    let off = Point::new(380.0, 380.0);
    let r = kde();
    let row = |label: &'static str| Entry::mnemonic(&r, label).on_press_maybe(Some(()));
    let bar = mnemonic_bar(
        &r,
        vec![("&File", vec![row("&New")]), ("&Edit", vec![row("&Undo")])],
    )?;
    let line = crate::widgets::MnemonicLine::new(&r, &r.button.label(WidgetState::NONE), "&Find");
    let find = crate::widgets::Button::mnemonic(&r, crate::widgets::ButtonKind::Plain, line)?
        .id(widget::Id::new("find"))
        .on_press_maybe(Some(()));
    let page = iced_widget::column![bar, find];
    let mut window = Window::new(crate::widgets::window_scale(Some(1.0), page), SIZE)?;
    let alt_f = || letter("f", Modifiers::ALT);
    assert_eq!(
        typed_at(&mut window, alt_f(), off),
        0,
        "Find: nothing clicked"
    );
    assert_eq!(
        window.focused(),
        Some(widget::Id::new("find")),
        "Find focused"
    );
    assert_eq!(open_title(&window)?, None, "no menu yet");
    let _ = typed_at(&mut window, alt_f(), off);
    assert_eq!(open_title(&window)?, Some(0), "then File's menu");
    let _ = key_at(&mut window, Named::Escape, off);
    assert_eq!(open_title(&window)?, None, "closed by Escape");
    assert_eq!(typed_at(&mut window, alt_f(), off), 0, "Find's turn again");
    assert_eq!(open_title(&window)?, None, "no menu");
    assert_eq!(window.focused(), Some(widget::Id::new("find")));
    Ok(())
}

/// The choices a list or a table published, in order.
type Chosen = Rc<RefCell<Vec<usize>>>;

/// The id of [`context_over_list`]'s list.
const LIST: &str = "list";

/// A window of a context menu of `&Copy` over a kde-breeze list of `rows`
/// rows, named [`LIST`], filling the window, each choice pushed to the list
/// returned.
fn context_over_list(
    r: &ResolvedTheme,
    rows: usize,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let push = Rc::clone(&chosen);
    let rows: Vec<crate::widgets::ListRow<'static, (), iced::Renderer>> = (0..rows)
        .map(|_| crate::widgets::ListRow::new(iced_widget::text("Row")))
        .collect();
    let list = crate::widgets::List::new(r, rows, None, move |i| push.borrow_mut().push(i))?
        .id(widget::Id::new(LIST))
        .height(Length::Fill);
    let entries = vec![Entry::mnemonic(r, "&Copy").on_press_maybe(Some(()))];
    let menu = context(r, list, entries, Vec::new())?;
    Ok((Window::new(Element::from(menu), SIZE)?, chosen))
}

/// A window of a context menu of `&Copy` over a kde-breeze table of
/// `rows` rows and two columns 100 wide, named [`TABLE`], filling the
/// window, each choice pushed to the list returned.
fn context_over_table(
    r: &ResolvedTheme,
    rows: usize,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    let chosen: Chosen = Rc::default();
    let push = Rc::clone(&chosen);
    let table = table_of(r, rows, push)?.height(Length::Fill);
    let entries = vec![Entry::mnemonic(r, "&Copy").on_press_maybe(Some(()))];
    let menu = context(r, table, entries, Vec::new())?;
    Ok((Window::new(Element::from(menu), SIZE)?, chosen))
}

/// The id of [`table_of`]'s table.
const TABLE: &str = "table";

/// A kde-breeze table of `rows` rows and two columns 100 wide, named
/// [`TABLE`], each choice pushed to `chosen`.
fn table_of(
    r: &ResolvedTheme,
    rows: usize,
    chosen: Chosen,
) -> Result<crate::widgets::Table<'static, (), iced::Renderer>, Box<dyn std::error::Error>> {
    use crate::widgets::{Column, Table};
    let cell =
        || -> Element<'static, (), Theme, iced::Renderer> { iced_widget::text("Cell").into() };
    let columns = vec![
        Column::new(iced_widget::text("Name")).width(Length::Fixed(100.0)),
        Column::new(iced_widget::text("Size")).width(Length::Fixed(100.0)),
    ];
    let rows = (0..rows).map(|_| vec![cell(), cell()]).collect();
    Ok(
        Table::new(r, columns, rows, None, move |i| chosen.borrow_mut().push(i))?
            .id(widget::Id::new(TABLE)),
    )
}

/// The centre of `item` as Qt's `QRect::center()` takes it, x + (w − 1) / 2
/// and y + (h − 1) / 2 rounded down (probe Q72, K1218).
fn qt_centre(item: Rectangle) -> Point {
    Point::new(
        item.x + ((item.width - 1.0) / 2.0).floor(),
        item.y + ((item.height - 1.0) / 2.0).floor(),
    )
}

/// The centre, as [`qt_centre`] takes it, of the cell at `row` and `column`
/// of the table laid out at `table`, as laid, unscrolled.
fn cell_centre(table: Layout<'_>, row: usize, column: usize) -> Result<Point, &'static str> {
    crate::widgets::table::body(table)
        .and_then(|body| body.children().nth(row))
        .and_then(|row| row.children().nth(column))
        .map(|cell| qt_centre(cell.bounds()))
        .ok_or("no cell")
}

/// A point under the rows of a view filling the window, a few rows long:
/// a press there gives the view the focus and makes no row current
/// (K273 (2)).
fn under_the_rows() -> Point {
    Point::new(SIZE.width / 2.0, SIZE.height - 10.0)
}

/// The centre, as [`qt_centre`] takes it, of row `index` of the list laid
/// out at `list`, as laid, unscrolled.
fn row_centre(list: Layout<'_>, index: usize) -> Result<Point, &'static str> {
    crate::widgets::rows::content(list)
        .and_then(|rows| rows.children().nth(index))
        .map(|row| qt_centre(row.bounds()))
        .ok_or("no row")
}

/// Where the Menu key opens the menu round a view at `view` with no current
/// item: w / 2 and (h − 1) / 2 of it, rounded down (probe Q72, K1220).
fn view_middle(view: Rectangle) -> Point {
    Point::new(
        view.x + (view.width / 2.0).floor(),
        view.y + ((view.height - 1.0) / 2.0).floor(),
    )
}

/// A click of the left button at `point`.
fn left_click(window: &mut Window<'_>, point: Point) {
    hover(window, point);
    for event in [
        mouse::Event::ButtonPressed(mouse::Button::Left),
        mouse::Event::ButtonReleased(mouse::Button::Left),
    ] {
        let _ = send(window, Event::Mouse(event), at(point));
    }
}

/// kde-more.md K1185, K1186 (probe Q72, K1218, K1220, K1221,
/// K1223): in a table under Qt's item view model, the view focused with
/// no current cell (by a press under the rows), the Menu key opens the
/// context menu at the view's middle, w / 2 and (h − 1) / 2 rounded down,
/// and once that menu closes cell (0, 0) is current, nothing chosen, the
/// Menu key opening the next menu at its centre (K1220, K1185; review 63
/// S3); cell (3, 1) made current by a click, whose choice the
/// application does not take (the table built with none chosen), at the
/// cell's centre as Qt's `QRect::center()` takes
/// it, wherever the pointer is: left to right its corner
/// there; right to left too, to the right of it, with the pointer last
/// seen far from it, and to the left of the pointer's x where the pointer
/// was last seen within 3 px left and 2 px right of it (one px off it
/// here, over the cell). The opening press reaches no row: row 3 is not
/// chosen again, as a press of the right button on it would choose it.
/// Shift+F10 opens nothing.
#[test]
fn the_menu_key_opens_the_context_menu_at_the_current_cells_centre() -> TestResult {
    use crate::widgets::drop_down::tests::{held_key, key_event};
    use keyboard::key::Named;
    let menu_key = || key_event(keyboard::Key::Named(Named::ContextMenu), None, false);
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    let far = Point::new(SIZE.width - 10.0, SIZE.height - 10.0);
    let r = |v: f32| (v + 0.5).floor();
    let escape = || {
        held_key(
            keyboard::Key::Named(Named::Escape),
            None,
            false,
            keyboard::Modifiers::empty(),
        )
    };
    for (theme, right_to_left) in [(kde(), false), (rtl, true)] {
        let what = format!("right to left {right_to_left}");
        let (mut window, chosen) = context_over_table(&theme, 6)?;
        left_click(&mut window, under_the_rows());
        assert!(
            window.holds_focus(),
            "{what}: focused by a press under the rows"
        );
        hover(&mut window, far);
        let _ = send(&mut window, menu_key(), at(far));
        let (panel, _) = context_open(&mut window).ok_or("not open with no current cell")?;
        let middle = view_middle(window.node.bounds());
        assert_eq!(
            (panel.x, panel.y),
            (middle.x, middle.y),
            "{what}: no current cell"
        );
        let _ = send(&mut window, escape(), at(far));
        assert!(context_open(&mut window).is_none(), "{what}: Escape");
        hover(&mut window, far);
        let _ = send(&mut window, menu_key(), at(far));
        let (panel, _) = context_open(&mut window).ok_or("not open after the close")?;
        let first = cell_centre(Layout::new(&window.node), 0, 0)?;
        assert_eq!(
            (panel.x, panel.y),
            (r(first.x).min(SIZE.width - panel.width), r(first.y)),
            "{what}: (0, 0) current after the close"
        );
        assert!(chosen.borrow().is_empty(), "{what}: nothing chosen");
        let _ = send(&mut window, escape(), at(far));
        let three = cell_centre(Layout::new(&window.node), 3, 1)?;
        left_click(&mut window, three);
        assert_eq!(*chosen.borrow(), vec![3], "{what}: the click");
        let centre = three;
        hover(&mut window, far);
        let shift_f10 = held_key(
            keyboard::Key::Named(Named::F10),
            None,
            false,
            keyboard::Modifiers::SHIFT,
        );
        let _ = send(&mut window, shift_f10, at(far));
        assert!(context_open(&mut window).is_none(), "{what}: Shift+F10");
        let _ = send(&mut window, menu_key(), at(far));
        let (panel, _) = context_open(&mut window).ok_or("not open")?;
        assert_eq!(
            (panel.x, panel.y),
            (r(centre.x), r(centre.y)),
            "{what}: the pointer far"
        );
        let _ = send(&mut window, escape(), at(far));
        assert!(context_open(&mut window).is_none(), "{what}: Escape");
        let near = Point::new(centre.x + 1.0, centre.y);
        hover(&mut window, near);
        let _ = send(&mut window, menu_key(), at(near));
        let (panel, _) = context_open(&mut window).ok_or("not open")?;
        let want = if right_to_left {
            (r(near.x) - panel.width, r(centre.y))
        } else {
            (r(centre.x), r(centre.y))
        };
        assert_eq!((panel.x, panel.y), want, "{what}: the pointer near");
        assert_eq!(*chosen.borrow(), vec![3], "{what}: the opening press");
    }
    Ok(())
}

/// kde-more.md K1185: the Menu key opens the context menu at the current
/// cell's centre also where the cell is scrolled out of view: cell (2, 1)
/// of 30 rows made current by a click, then the table scrolled by the
/// wheel past it, the point above the view; iced keeps the menu inside the
/// window, so it opens at the window's top, at the cell's x, where KDE's
/// opens above the window on the screen. Before the scroll it opens at the
/// cell's centre. The opening press chooses no row. A row clicked at the
/// end and scrolled out below the view: the menu at the window's bottom
/// (review 63 M1), where KDE's opens below the window (K1219).
#[test]
fn the_menu_key_opens_the_context_menu_for_a_cell_scrolled_out_of_view() -> TestResult {
    use crate::widgets::drop_down::tests::{held_key, key_event};
    use keyboard::key::Named;
    let menu_key = || key_event(keyboard::Key::Named(Named::ContextMenu), None, false);
    let r = |v: f32| (v + 0.5).floor();
    let (mut window, chosen) = context_over_table(&kde(), 30)?;
    let two = cell_centre(Layout::new(&window.node), 2, 1)?;
    left_click(&mut window, two);
    assert_eq!(*chosen.borrow(), vec![2], "the click");
    let far = Point::new(SIZE.width - 10.0, SIZE.height - 10.0);
    hover(&mut window, far);
    let _ = send(&mut window, menu_key(), at(far));
    let (panel, _) = context_open(&mut window).ok_or("not open in view")?;
    assert_eq!((panel.x, panel.y), (r(two.x), r(two.y)), "in view");
    let escape = held_key(
        keyboard::Key::Named(Named::Escape),
        None,
        false,
        keyboard::Modifiers::empty(),
    );
    let _ = send(&mut window, escape.clone(), at(far));
    let middle = window.node.bounds().center();
    hover(&mut window, middle);
    let wheel = mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: -10.0 },
    };
    let _ = send(&mut window, Event::Mouse(wheel), at(middle));
    hover(&mut window, far);
    let _ = send(&mut window, menu_key(), at(far));
    let (panel, _) = context_open(&mut window).ok_or("not open out of view")?;
    assert_eq!((panel.x, panel.y), (r(two.x), 0.0), "out of view");
    assert_eq!(*chosen.borrow(), vec![2], "the opening press");
    let _ = send(&mut window, escape, at(far));
    let (low, cell) = scrolled_out_below(&mut window, &chosen, |node, row| {
        cell_centre(Layout::new(node), row, 1)
    })?;
    hover(&mut window, far);
    let _ = send(&mut window, menu_key(), at(far));
    let (panel, _) = context_open(&mut window).ok_or("not open out of view below")?;
    assert!(cell.y > SIZE.height + panel.height, "row {low} far below");
    assert_eq!(
        (panel.x, panel.y),
        (r(cell.x), SIZE.height - panel.height),
        "out of view below"
    );
    Ok(())
}

/// Scrolls the view filling `window` to its end by the wheel, clicks the
/// row at the window's middle, at the x of the centre `centre` gives row 0
/// (a table's cell), and scrolls back to the top by the
/// wheel: the row clicked, as `chosen` was told it, and its centre as laid,
/// unscrolled, by `centre`, below the view.
fn scrolled_out_below(
    window: &mut Window<'_>,
    chosen: &Chosen,
    centre: impl Fn(&layout::Node, usize) -> Result<Point, &'static str>,
) -> Result<(usize, Point), &'static str> {
    let middle = window.node.bounds().center();
    let wheel = |y: f32| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y },
        })
    };
    hover(window, middle);
    let _ = send(window, wheel(-100.0), at(middle));
    left_click(window, Point::new(centre(&window.node, 0)?.x, middle.y));
    let low = chosen.borrow().last().copied().ok_or("no row clicked")?;
    hover(window, middle);
    let _ = send(window, wheel(100.0), at(middle));
    Ok((low, centre(&window.node, low)?))
}

/// Probe Q72, K1218 to K1221, K1223: in a list under Qt's item view
/// model the Menu key opens the context menu as in a table: a list of 12
/// rows focused with no current row (by a press under the rows), at the
/// list's middle, w / 2 and (h − 1) / 2 rounded down, and once that menu
/// closes at row 0's centre, row 0 then current (K1220; review 63 S3); in
/// a list of 40
/// rows, row 3 made current by a click, at the row's
/// centre as Qt's `QRect::center()` takes it, the pointer far; right to
/// left with the pointer 1 px right of that centre, to the left of the
/// pointer's x; after the wheel scrolled the row out above the view, at
/// the row's x, the window's top (iced keeps the menu inside the window,
/// where KDE's opens above it on the screen), and after a row clicked at the
/// end is scrolled out below, at the window's bottom (review 63 M1).
/// Shift+F10 opens nothing. The opening press chooses no row.
#[test]
fn the_menu_key_opens_a_lists_context_menu_at_the_current_rows_centre() -> TestResult {
    use crate::widgets::drop_down::tests::{held_key, key_event};
    use keyboard::key::Named;
    let menu_key = || key_event(keyboard::Key::Named(Named::ContextMenu), None, false);
    let escape = || {
        held_key(
            keyboard::Key::Named(Named::Escape),
            None,
            false,
            keyboard::Modifiers::empty(),
        )
    };
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    let far = Point::new(SIZE.width - 10.0, SIZE.height - 10.0);
    let r = |v: f32| (v + 0.5).floor();
    for (theme, right_to_left) in [(kde(), false), (rtl, true)] {
        let what = format!("right to left {right_to_left}");
        let (mut window, _) = context_over_list(&theme, 12)?;
        left_click(&mut window, under_the_rows());
        assert!(
            window.holds_focus(),
            "{what}: focused by a press under the rows"
        );
        hover(&mut window, far);
        let _ = send(&mut window, menu_key(), at(far));
        let (panel, _) = context_open(&mut window).ok_or("not open with no current row")?;
        let middle = view_middle(window.node.bounds());
        assert_eq!(
            (panel.x, panel.y),
            (middle.x, middle.y),
            "{what}: no current row"
        );
        let _ = send(&mut window, escape(), at(far));
        hover(&mut window, far);
        let _ = send(&mut window, menu_key(), at(far));
        let (panel, _) = context_open(&mut window).ok_or("not open after the close")?;
        let first = row_centre(Layout::new(&window.node), 0)?;
        assert_eq!(
            (panel.x, panel.y),
            (r(first.x).min(SIZE.width - panel.width), r(first.y)),
            "{what}: row 0 current after the close"
        );
        let (mut window, chosen) = context_over_list(&theme, 40)?;
        let three = row_centre(Layout::new(&window.node), 3)?;
        left_click(&mut window, three);
        assert_eq!(*chosen.borrow(), vec![3], "{what}: the click");
        hover(&mut window, far);
        let shift_f10 = held_key(
            keyboard::Key::Named(Named::F10),
            None,
            false,
            keyboard::Modifiers::SHIFT,
        );
        let _ = send(&mut window, shift_f10, at(far));
        assert!(context_open(&mut window).is_none(), "{what}: Shift+F10");
        let _ = send(&mut window, menu_key(), at(far));
        let (panel, _) = context_open(&mut window).ok_or("not open")?;
        assert_eq!(
            (panel.x, panel.y),
            (r(three.x), r(three.y)),
            "{what}: the pointer far"
        );
        let _ = send(&mut window, escape(), at(far));
        let near = Point::new(three.x + 1.0, three.y);
        hover(&mut window, near);
        let _ = send(&mut window, menu_key(), at(near));
        let (panel, _) = context_open(&mut window).ok_or("not open")?;
        let want = if right_to_left {
            (r(near.x) - panel.width, r(three.y))
        } else {
            (r(three.x), r(three.y))
        };
        assert_eq!((panel.x, panel.y), want, "{what}: the pointer near");
        let _ = send(&mut window, escape(), at(near));
        let wheel = mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -10.0 },
        };
        let mid = window.node.bounds().center();
        hover(&mut window, mid);
        let _ = send(&mut window, Event::Mouse(wheel), at(mid));
        hover(&mut window, far);
        let _ = send(&mut window, menu_key(), at(far));
        let (panel, _) = context_open(&mut window).ok_or("not open out of view")?;
        assert_eq!((panel.x, panel.y), (r(three.x), 0.0), "{what}: out of view");
        assert_eq!(*chosen.borrow(), vec![3], "{what}: the opening presses");
        let _ = send(&mut window, escape(), at(far));
        let (low, row) = scrolled_out_below(&mut window, &chosen, |node, index| {
            row_centre(Layout::new(node), index)
        })?;
        hover(&mut window, far);
        let _ = send(&mut window, menu_key(), at(far));
        let (panel, _) = context_open(&mut window).ok_or("not open out of view below")?;
        assert!(
            row.y > SIZE.height + panel.height,
            "{what}: row {low} far below"
        );
        let x = r(row.x).min(SIZE.width - panel.width);
        assert_eq!(
            (panel.x, panel.y),
            (x, SIZE.height - panel.height),
            "{what}: out of view below"
        );
    }
    Ok(())
}

/// Review 62 S2, K1186: the pointer last seen near the point is judged in
/// the window, also inside a scrolled scrollable: a right-to-left table
/// under a context menu, below 300 px of room in a scrollable scrolled 200
/// px down, cell (2, 1) clicked, the pointer then 1 px right of its centre
/// as the window shows it: the Menu key opens the menu to the left of the
/// pointer's x.
#[test]
fn the_menu_keys_near_pointer_is_judged_in_the_window_inside_a_scrolled_scrollable() -> TestResult {
    use crate::widgets::drop_down::tests::key_event;
    use iced_core::widget::operation::scrollable::{AbsoluteOffset, scroll_to};
    use keyboard::key::Named;
    let theme = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    let chosen: Chosen = Rc::default();
    let table = table_of(&theme, 6, Rc::clone(&chosen))?.height(Length::Fixed(300.0));
    let entries = vec![Entry::mnemonic(&theme, "&Copy").on_press_maybe(Some(()))];
    let menu = context(&theme, table, entries, Vec::new())?;
    let body = iced_widget::column![
        iced_widget::Space::new().height(Length::Fixed(300.0)),
        Element::from(menu),
    ];
    let page = iced_widget::scrollable(body)
        .id(widget::Id::new("page"))
        .height(Length::Fill);
    let mut window = Window::new(Element::from(page), SIZE)?;
    let shift = 200.0;
    window.operate_chained(scroll_to(
        widget::Id::new("page"),
        AbsoluteOffset {
            x: None,
            y: Some(shift),
        },
    ));
    let table_layout = Layout::new(&window.node)
        .children()
        .next()
        .and_then(|content| content.children().nth(1))
        .ok_or("no table")?;
    let laid = cell_centre(table_layout, 2, 1)?;
    let shown = Point::new(laid.x, laid.y - shift);
    left_click(&mut window, shown);
    assert_eq!(
        *chosen.borrow(),
        vec![2],
        "the click where the window shows the cell"
    );
    let near = Point::new(shown.x + 1.0, shown.y);
    hover(&mut window, near);
    let menu_key = key_event(keyboard::Key::Named(Named::ContextMenu), None, false);
    let _ = send(&mut window, menu_key, at(near));
    let panel = nested_panel(&mut window).ok_or("not open")?;
    let r = |v: f32| (v + 0.5).floor();
    assert_eq!(
        (panel.x, panel.y),
        (r(near.x) - panel.width, r(shown.y)),
        "the pointer near"
    );
    Ok(())
}

/// The bounds of the open context menu's panel where the overlay is
/// nested in another's, as a scrollable's group holds it: the first node
/// under the overlay's that does not cover the whole window.
fn nested_panel(window: &mut Window<'_>) -> Option<Rectangle> {
    let whole = Rectangle::with_size(window.size);
    let mut overlay = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &whole,
        Vector::ZERO,
    )?;
    let node = overlay
        .as_overlay_mut()
        .layout(&window.renderer, window.size);
    let mut layout = Layout::new(&node);
    while layout.bounds() == whole {
        layout = layout.children().next()?;
    }
    Some(layout.bounds())
}

/// kde-more.md K300: under Qt's item view model (`list.interaction`
/// `QtItemView`) a press of the right button on a row of a list or a table
/// under a context menu chooses the row, as a left one, and opens the menu
/// at the pointer, as KDE's view chooses the row and then sends its
/// context menu event. A right press on another row while the menu is open
/// only closes it (K705, K706): no row is chosen by it.
#[test]
fn a_right_press_on_a_row_chooses_it_and_opens_the_context_menu() -> TestResult {
    let r = kde();
    let right = |pressed: bool| {
        Event::Mouse(if pressed {
            mouse::Event::ButtonPressed(mouse::Button::Right)
        } else {
            mouse::Event::ButtonReleased(mouse::Button::Right)
        })
    };
    let (mut window, chosen) = context_over_list(&r, 12)?;
    let row_at = |window: &Window<'_>, index: usize| {
        crate::widgets::rows::content(Layout::new(&window.node))
            .and_then(|rows| rows.children().nth(index))
            .map(|row| row.bounds().center())
            .ok_or("no row")
    };
    let (five, seven) = (row_at(&window, 5)?, row_at(&window, 7)?);
    hover(&mut window, five);
    let _ = send(&mut window, right(true), at(five));
    let _ = send(&mut window, right(false), at(five));
    assert_eq!(*chosen.borrow(), vec![5], "the list's row 5");
    let (panel, _) = context_open(&mut window).ok_or("the list's menu not open")?;
    let r_of = |v: f32| (v + 0.5).floor();
    assert_eq!((panel.x, panel.y), (r_of(five.x), r_of(five.y)));
    hover(&mut window, seven);
    let _ = send(&mut window, right(true), at(seven));
    let _ = send(&mut window, right(false), at(seven));
    assert!(context_open(&mut window).is_none(), "closed by the press");
    assert_eq!(*chosen.borrow(), vec![5], "the closing press chooses none");

    let (mut window, chosen) = context_over_table(&r, 6)?;
    let cell = cell_centre(Layout::new(&window.node), 4, 1)?;
    hover(&mut window, cell);
    let _ = send(&mut window, right(true), at(cell));
    let _ = send(&mut window, right(false), at(cell));
    assert_eq!(*chosen.borrow(), vec![4], "the table's row 4");
    let (panel, _) = context_open(&mut window).ok_or("the table's menu not open")?;
    assert_eq!((panel.x, panel.y), (r_of(cell.x), r_of(cell.y)));
    Ok(())
}

/// Under no raster rule a menu's panel, its fill and line, is iced's one quad
/// of its style, under every preset.
#[test]
fn a_panels_fill_and_line_are_iceds_one_quad() -> TestResult {
    use crate::paint::tests::Recorder;
    let edge = Rectangle::new(Point::new(3.0, 3.0), Size::new(90.0, 60.0));
    let mut seen = 0;
    for preset in Preset::ALL.iter().copied() {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            let look = menu_look(&r)?;
            let style = crate::toolkit::styles::aw::menu_from(&look.source)(
                &Theme::Light,
                iced_aw::style::Status::Active,
            );
            let (line, fill) = (style.menu_border, style.menu_background);
            if look.panel_inset.is_some() || line.width == 0.0 || fill == line.color.into() {
                continue;
            }
            seen += 1;
            let mut recorder = Recorder::default();
            paint_panel(&mut recorder, &Theme::Light, &look, edge, None);
            let one = (recorder.0.iter())
                .filter(|(quad, own)| quad.bounds == edge && quad.border == line && *own == fill)
                .count();
            assert_eq!(one, 1, "{preset:?} {:?}: {:?}", context.scheme, recorder.0);
        }
    }
    assert!(seen > 0, "a preset lines its menus");
    Ok(())
}

/// A menu's panel is filled in the gradient the theme states for it, at a
/// stated scale in the rows of its cells: darker at the top than at the
/// foot. It was the one colour halfway along.
#[test]
fn a_panels_gradient_is_drawn() -> TestResult {
    use crate::paint::tests::Recorder;
    use native_theme::{MenuRule, PaintLayer, PartPatch, ThemePatch};
    let stops = [(0.0, 0.2), (1.0, 0.8)].map(|(offset, grey)| native_theme::GradientStop {
        offset,
        color: native_theme::Color::new(grey, grey, grey, 1.0),
    });
    let down = native_theme::Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 180.0,
        stops: Arc::from(stops),
        blend: Default::default(),
    }]);
    let panel = PartPatch::new()
        .fill(down)
        .stroke(native_theme::Stroke::None);
    let r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(ThemePatch::new().menu(MenuRule::new().panel(panel)))
        .resolve(&ThemeContext::light());
    let look = menu_look(&r)?;
    let edge = Rectangle::new(Point::new(3.0, 3.0), Size::new(90.0, 60.0));
    let mut recorder = Recorder::default();
    with_scale(Some(1.0), || {
        paint_panel(&mut recorder, &Theme::Light, &look, edge, None);
    });
    // The red of the last quad over the panel's middle column in `row`.
    let red = |row: f32| {
        let at = Point::new(48.0, row);
        (recorder.0.iter().rev())
            .find(|(quad, _)| quad.bounds.contains(at))
            .and_then(|(_, own)| match own {
                Background::Color(color) => Some(color.r),
                Background::Gradient(_) => None,
            })
            .ok_or("no cell")
    };
    let (top, foot) = (red(3.5)?, red(62.5)?);
    assert!(
        top < 0.25 && foot > 0.75,
        "{top} at the top, {foot} at the foot"
    );
    Ok(())
}

/// K300 with K705: two right presses in one batch of events, as iced's
/// runtime hands a batch to the window's widgets alone where no menu was open
/// at its start (iced_runtime 0.14.0 `UserInterface::update`). The first
/// chooses its row and opens the menu; the second closes it and chooses no
/// row, as KDE's menu, open from the first press, takes the second.
#[test]
fn a_second_right_press_in_the_opening_batch_closes_the_menu_and_chooses_no_row() -> TestResult {
    let r = kde();
    let (mut window, chosen) = context_over_list(&r, 12)?;
    let row_at = |window: &Window<'_>, index: usize| {
        crate::widgets::rows::content(Layout::new(&window.node))
            .and_then(|rows| rows.children().nth(index))
            .map(|row| row.bounds().center())
            .ok_or("no row")
    };
    let (five, seven) = (row_at(&window, 5)?, row_at(&window, 7)?);
    hover(&mut window, five);
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right));
    let _ = window.event(press.clone(), at(five));
    let _ = window.event(release.clone(), at(five));
    let _ = window.event(press, at(seven));
    let _ = window.event(release, at(seven));
    assert_eq!(*chosen.borrow(), vec![5], "the second press chooses none");
    assert!(
        context_open(&mut window).is_none(),
        "closed by the second press"
    );
    Ok(())
}
