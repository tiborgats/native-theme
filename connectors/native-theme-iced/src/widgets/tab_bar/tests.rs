use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::renderer::Headless as _;
use iced_core::Renderer as _;
use iced_core::keyboard::key;
use iced_core::text::LineHeight;
use iced_core::widget::operation::focusable;
use iced_core::{Pixels, Point};
use native_theme::{MotionPreference, Preset, Stroke, ThemeContext};

use super::*;
use crate::widgets::drop_down::tests::{framed, held_key, key_event, near, over, send, send_told};
use crate::widgets::text_field::tests::{
    El, Swatch, TestResult, Timed, Window, assert_between, kde,
};

const SIZE: Size = Size::new(600.0, 120.0);
const ID: &str = "tabs";
const LABELS: [&str; 3] = ["First", "Second", "Third"];

type Chosen = Rc<RefCell<Vec<usize>>>;

/// A label of 14 px on a line of 18, as a 10 pt Noto Sans line is.
fn label(text: &str) -> El<'_> {
    iced_widget::text(text)
        .size(Pixels(14.0))
        .line_height(LineHeight::Absolute(Pixels(18.0)))
        .into()
}

/// A bar of `r` of `labels`, the one at `selected` open, `width` wide, 20
/// in from the window's corner, each choice pushed to the list returned.
fn bar_of(
    r: &ResolvedTheme,
    labels: Vec<El<'static>>,
    selected: usize,
    width: Length,
    trailing: Option<El<'static>>,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    let chosen: Chosen = Rc::default();
    let push = Rc::clone(&chosen);
    let mut bar = TabBar::new(r, labels, selected, move |i| {
        push.borrow_mut().push(i);
    })?
    .width(width)
    .id(widget::Id::new(ID));
    let [left, right] = arrows();
    bar = bar.scroll_arrows(left, right);
    if let Some(trailing) = trailing {
        bar = bar.trailing(trailing);
    }
    Ok((Window::new(framed(bar, None), SIZE)?, chosen))
}

/// Lucide's `IconRole::NavBack` and `IconRole::NavForward`, the chevrons
/// left and right, as the scroll buttons' arrows in the text colour.
fn arrows() -> [Option<crate::widgets::Icon>; 2] {
    #[cfg(feature = "lucide-icons")]
    {
        use native_theme::icons::{IconRole, LucideLoader};
        [IconRole::NavBack, IconRole::NavForward].map(|role| {
            LucideLoader::new(role)
                .load()
                .and_then(|icon| crate::icons::to_svg_handle(&icon, None))
                .map(crate::widgets::Icon::in_text_color)
        })
    }
    #[cfg(not(feature = "lucide-icons"))]
    {
        [None, None]
    }
}

/// [`bar_of`] of [`LABELS`], the bar 400 wide.
fn three(
    r: &ResolvedTheme,
    selected: usize,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    bar_of(
        r,
        LABELS.iter().map(|t| label(t)).collect(),
        selected,
        Length::Fixed(400.0),
        None,
    )
}

/// The bar's box, and each node in it: the tabs, then the trailing
/// element.
fn nodes(window: &Window<'_>) -> (Rectangle, Vec<Rectangle>) {
    let bar = Layout::new(&window.node).children().next();
    (
        bar.map(|bar| bar.bounds()).unwrap_or_default(),
        bar.map(|bar| bar.children().map(|n| n.bounds()).collect())
            .unwrap_or_default(),
    )
}

/// The pixel at logical `(x, y)` of a scale 1 shot.
fn px(window: &Window<'_>, shot: &[u8], x: f32, y: f32) -> Option<[u8; 3]> {
    window.pixel(shot, 1.0, x as u32, y as u32)
}

fn at(point: Point) -> mouse::Cursor {
    mouse::Cursor::Available(point)
}

/// The window drawn at scale 1 over white with the pointer at `cursor`.
fn shot_at(window: &mut Window<'_>, cursor: mouse::Cursor) -> Vec<u8> {
    let viewport = Rectangle::with_size(window.size);
    window.renderer.reset(viewport);
    window.element.as_widget().draw(
        &window.tree,
        &mut window.renderer,
        &Theme::Light,
        &renderer::Style {
            text_color: Color::BLACK,
        },
        Layout::new(&window.node),
        cursor,
        &viewport,
    );
    let physical = Size::new(window.size.width as u32, window.size.height as u32);
    window.renderer.screenshot(physical, 1.0, Color::WHITE)
}

/// The window focused on the bar by a key, as Tab gives it.
fn focus_by_key(window: &mut Window<'_>) {
    let _ = send(
        window,
        key_event(keyboard::Key::Named(key::Named::Tab), None, false),
        mouse::Cursor::Unavailable,
    );
    window.focus(ID);
}

fn arrow(named: key::Named, repeat: bool) -> Event {
    key_event(keyboard::Key::Named(named), None, repeat)
}

/// A selected tab under the pointer keeps its look: its inside and its top
/// line read the same with the pointer away and on it (KDE's `SELECTED`
/// rule follows its `HOVER` one; backlog 3622).
#[test]
fn a_selected_tab_under_the_pointer_keeps_its_look() -> TestResult {
    let r = kde();
    let (mut window, _) = three(&r, 1)?;
    let (_, tabs) = nodes(&window);
    let tab = *tabs.get(1).ok_or("no tab")?;
    let points = [
        (tab.x + 3.0, tab.center_y()),
        (tab.center_x(), tab.y + tab.height - 1.0),
        (tab.x + tab.width - 3.0, tab.y + 4.0),
    ];
    let away = window.shot(1.0);
    let on = shot_at(&mut window, at(tab.center()));
    for (x, y) in points {
        assert_eq!(
            px(&window, &away, x, y),
            px(&window, &on, x, y),
            "({x}, {y})"
        );
    }
    let unselected = *tabs.first().ok_or("no tab")?;
    let still = shot_at(
        &mut window,
        at(Point::new(unselected.x + 3.0, unselected.center_y())),
    );
    let hover = crate::fill_of(&r.tab.tab(WidgetState::HOVER), "fill")?.ok_or("no hover fill")?;
    let bar = crate::fill_of(&r.tab.bar(WidgetState::NONE), "fill")?.ok_or("no bar fill")?;
    let mix = |top: f32, under: f32| top * hover.a + under * (1.0 - hover.a);
    let want = Color::from_rgb(
        mix(hover.r, bar.r),
        mix(hover.g, bar.g),
        mix(hover.b, bar.b),
    );
    let got = px(&window, &still, unselected.x + 3.0, unselected.center_y());
    assert!(
        near(got, want, 2.0),
        "a hovered unselected tab takes tab.tab(HOVER)'s fill over the bar: {got:?} not {want:?}"
    );
    Ok(())
}

/// K813: the line under kde-breeze's tabs, #c6c8c9, runs under an
/// unselected tab and past the last, and is open under the selected one,
/// whose fill goes on down over it.
#[test]
fn the_bars_line_is_open_under_the_selected_tab() -> TestResult {
    let r = kde();
    let (mut window, _) = bar_of(
        &r,
        vec![label("A"), label("B")],
        1,
        Length::Fixed(240.0),
        None,
    )?;
    let (bar, tabs) = nodes(&window);
    let shot = window.shot(1.0);
    let row = bar.y + bar.height - 0.5;
    let at = |x: f32| px(&window, &shot, x, row);
    let line = Color::from_rgb8(0xc6, 0xc8, 0xc9);
    let fill = crate::fill_of(&r.tab.tab(WidgetState::SELECTED), "fill")?.ok_or("no fill")?;
    let (unselected, selected) = (
        *tabs.first().ok_or("no tab 0")?,
        *tabs.get(1).ok_or("no tab 1")?,
    );
    let under = at(unselected.center_x());
    assert!(near(under, line, 1.0), "under tab 0: {under:?}");
    let past = at(bar.x + bar.width - 5.0);
    assert!(near(past, line, 1.0), "past the tabs: {past:?}");
    let open = at(selected.center_x());
    assert!(near(open, fill, 1.0), "under the selected tab: {open:?}");
    Ok(())
}

/// A tab of a 10 pt label is kde-breeze's least height, 30 (U65), and one
/// of a short label its least width, 80 (U64); the bar is the tabs and
/// the line under them, 1 (K813), its first tab 1 in from its leading end
/// (K814), from either side.
#[test]
fn the_bar_is_as_tall_as_breeze_states() -> TestResult {
    let r = kde();
    let (window, _) = bar_of(
        &r,
        vec![label("A"), label("Second")],
        0,
        Length::Shrink,
        None,
    )?;
    let (bar, tabs) = nodes(&window);
    let first = *tabs.first().ok_or("no tab")?;
    assert_eq!(bar.height, 31.0);
    assert_eq!(first.y, bar.y);
    assert_eq!(first.height, 30.0);
    assert_eq!(first.width, 80.0);
    assert_eq!(first.x, bar.x + 1.0);
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    let (window, _) = bar_of(&rtl, vec![label("A")], 0, Length::Fixed(200.0), None)?;
    let (bar, tabs) = nodes(&window);
    let first = *tabs.first().ok_or("no tab")?;
    assert_eq!(first.x + first.width, bar.x + bar.width - 1.0);
    Ok(())
}

/// The colours of the row the bar's line lies in, from one before the bar's
/// box to one past it.
fn line_row(window: &mut Window<'_>) -> Vec<Option<[u8; 3]>> {
    let (bar, _) = nodes(window);
    let shot = window.shot(1.0);
    let y = bar.y + bar.height - 0.5;
    (0..=bar.width as u32 + 1)
        .map(|i| px(window, &shot, bar.x - 1.0 + i as f32, y))
        .collect()
}

/// K814: under kde-breeze the line under the tabs starts at x 1, as the
/// page's frame does, the bar's first pixel the ground, and runs to the
/// bar's end; from right to left the same from the right. Of a bar standing
/// alone, whose padding is not laid, it runs from edge to edge.
#[test]
fn the_bars_line_starts_where_the_pages_frame_does() -> TestResult {
    use native_theme::Direction::{Ltr, Rtl};
    let line = Color::from_rgb8(0xc6, 0xc8, 0xc9);
    for (direction, alone) in [(Ltr, false), (Rtl, false), (Ltr, true), (Rtl, true)] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let mut bar = TabBar::new(&r, vec![label("A")], 1, |_| ())?.width(Length::Fixed(200.0));
        if alone {
            bar = bar.alone();
        }
        let mut window = Window::new(framed(bar, None), SIZE)?;
        let row = line_row(&mut window);
        let lined = |i: usize| near(row.get(i).copied().flatten(), line, 1.0);
        // the bar's first pixel is 1, its last 200
        let ends = [
            lined(0),
            lined(1),
            lined(2),
            lined(199),
            lined(200),
            lined(201),
        ];
        let want = match (direction, alone) {
            (_, true) => [false, true, true, true, true, false],
            (Rtl, _) => [false, true, true, true, false, false],
            _ => [false, false, true, true, true, false],
        };
        // From right to left the lone tab covers the right end.
        let covered = if direction == Rtl { 3..5 } else { 1..3 };
        for (i, (got, want)) in ends.iter().zip(want).enumerate() {
            if alone && covered.contains(&i) {
                continue;
            }
            assert_eq!(*got, want, "{direction:?}, alone {alone}, {i}: {ends:?}");
        }
    }
    Ok(())
}

/// `TabLayout::QTabBar`, K249: a kde-breeze bar standing alone is as high as
/// its tabs, 30, its first tab at its leading edge, its line in the tabs'
/// last row, where it shows past them and a tab's fill covers it; under a
/// theme that states no such layout (adwaita, material-3) it is the bar it
/// is without.
#[test]
fn a_bar_alone_is_its_tabs() -> TestResult {
    let line = Color::from_rgb8(0xc6, 0xc8, 0xc9);
    let bar =
        |r: &ResolvedTheme, alone: bool| -> Result<Window<'static>, Box<dyn std::error::Error>> {
            let labels = vec![label("A"), label("B")];
            let mut bar = TabBar::new(r, labels, 0, |_| ())?.width(Length::Fixed(240.0));
            if alone {
                bar = bar.alone();
            }
            Ok(Window::new(framed(bar, None), SIZE)?)
        };
    let mut window = bar(&kde(), true)?;
    let (at, tabs) = nodes(&window);
    let first = *tabs.first().ok_or("no tab")?;
    assert_eq!((at.height, first.height), (30.0, 30.0));
    assert_eq!((first.x, first.y), (at.x, at.y));
    let row = line_row(&mut window);
    let past = row.get(200).copied().flatten();
    assert!(near(past, line, 1.0), "past the tabs: {past:?}");
    let fill = crate::fill_of(&kde().tab.tab(WidgetState::SELECTED), "fill")?.ok_or("no fill")?;
    let open = row.get(41).copied().flatten();
    assert!(near(open, fill, 1.0), "the open tab: {open:?}");
    for preset in [Preset::Adwaita, Preset::Material3] {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        assert_eq!(
            nodes(&bar(&r, true)?),
            nodes(&bar(&r, false)?),
            "{preset:?}"
        );
    }
    Ok(())
}

/// A trailing element 40 high, higher than the tabs: under `tab.layout`
/// `QTabBar` (kde-breeze) the bar stays 31 high, 30 alone (K249), its tabs
/// at its top, the element centred on them and reaching out of the bar; under
/// adwaita and material-3 the bar grows with it.
#[test]
fn a_high_trailing_element_leaves_a_qt_bar_as_high_as_its_tabs() -> TestResult {
    let bar =
        |r: &ResolvedTheme, alone: bool| -> Result<Window<'static>, Box<dyn std::error::Error>> {
            let labels = vec![label("A"), label("B")];
            let bar = TabBar::new(r, labels, 0, |_| ())?.trailing(El::new(Swatch(40.0)));
            let bar = if alone { bar.alone() } else { bar };
            Ok(Window::new(framed(bar, None), SIZE)?)
        };
    for (alone, high) in [(false, 31.0), (true, 30.0)] {
        let (at, placed) = nodes(&bar(&kde(), alone)?);
        let [first, _, trailing] = placed.as_slice() else {
            return Err(format!("not two tabs and an element: {placed:?}").into());
        };
        assert_eq!((at.height, first.height), (high, 30.0), "alone {alone}");
        assert_eq!(first.y, at.y, "alone {alone}");
        assert_eq!(trailing.height, 40.0, "alone {alone}");
        assert_eq!(trailing.center_y(), first.center_y(), "alone {alone}");
    }
    for preset in [Preset::Adwaita, Preset::Material3] {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        let (at, placed) = nodes(&bar(&r, false)?);
        let trailing = placed.last().ok_or("no element")?;
        assert!(
            at.y <= trailing.y && trailing.y + trailing.height <= at.y + at.height,
            "{preset:?}: {trailing:?} in {at:?}"
        );
    }
    Ok(())
}

/// `TabBar::alone_shrink_width` is the width a bar alone is laid at, and
/// `TabBar::shrink_width` the one a bar over its pages is, under every
/// preset.
#[test]
fn the_shrink_widths_are_the_widths_laid() -> TestResult {
    let sides = [16.0, 120.0];
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        for alone in [false, true] {
            let labels = sides.map(|side| El::new(Swatch(side))).into();
            let mut bar = TabBar::new(&r, labels, 0, |_| ())?.width(Length::Shrink);
            let want = if alone {
                bar = bar.alone();
                TabBar::<(), iced::Renderer>::alone_shrink_width(&r, sides)?
            } else {
                TabBar::<(), iced::Renderer>::shrink_width(&r, sides)?
            };
            let window = Window::new(framed(bar, None), Size::new(600.0, 200.0))?;
            let (laid, _) = nodes(&window);
            assert!(
                (laid.width - want).abs() < 0.01,
                "{preset:?}, alone {alone}: {} laid, {want} given",
                laid.width
            );
        }
    }
    Ok(())
}

/// Under every preset, light and dark, no tab's label and no focus of a bar
/// is cut by another layer's clip on wgpu, as a list's rows
/// (`list::tests::no_row_of_a_list_is_cut_by_anothers_layer`), a bar of one
/// open tab too.
#[test]
fn no_tab_is_cut_by_anothers_layer() -> TestResult {
    let mut faults = Vec::new();
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            for (count, open, scale) in [(1, 0, 1.0), (1, 1, 1.0), (3, 1, 1.25), (3, 3, 0.75)] {
                let labels = LABELS.iter().take(count).map(|t| label(t)).collect();
                let (mut window, _) =
                    bar_of(&r, labels, open, Length::Fixed(400.0), Some(label("Menu")))?;
                window.focus(ID);
                let moved = window.moved_clips(scale)?;
                if !moved.is_empty() {
                    faults.push(format!(
                        "{preset:?} {:?}, {count} tabs, {open} open at {scale}: {moved:?}",
                        r.context.scheme
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// A tab's label stands its padding in from the selected tab's line's inner
/// edge, under every preset (S §2), in every tab, so the selected tab's box
/// is the resting one's: under kde-breeze the padding 6.999 and the line
/// 1.001, the label 8 from the tab's edge (K252, K440); under windows-11 the padding 8 and
/// the line 1, 9 from it. The label's room is its width, rounded up to a
/// whole pixel where the theme lays text on whole pixels (kde-breeze), the
/// label centred in it.
#[test]
fn a_tabs_label_stands_its_padding_in_from_the_sides() -> TestResult {
    for (preset, stated, side) in [
        (Preset::KdeBreeze, 6.999, 8.0),
        (Preset::Windows11, 8.0, 9.0),
    ] {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        let padding = &r.tab.tab(WidgetState::NONE).padding;
        assert_eq!([padding.left, padding.right], [stated; 2], "{preset:?}");
        let (window, _) = bar_of(
            &r,
            vec![
                label("A label wider than the least"),
                label("Another long label"),
            ],
            0,
            Length::Shrink,
            None,
        )?;
        let bar = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no bar")?;
        for (i, tab) in bar.children().take(2).enumerate() {
            let label = tab.children().next().ok_or("no label")?.bounds();
            let tab = tab.bounds();
            // The label's room, whole pixels under kde-breeze, its label
            // centred in it.
            let room = tab.width - 2.0 * side;
            let what = format!("{preset:?} tab {i}: {tab:?}, the label {label:?}");
            assert!((0.0..1.0).contains(&(room - label.width)), "{what}");
            let before = label.x - tab.x - side;
            assert!((before - (room - label.width) / 2.0).abs() < 1e-3, "{what}");
        }
    }
    Ok(())
}

/// `shrink_width` is the width a `Shrink` bar lays itself out at.
#[test]
fn shrink_width_is_the_laid_out_width() -> TestResult {
    let r = kde();
    let (window, _) = bar_of(
        &r,
        vec![label("A"), label("A much longer label")],
        0,
        Length::Shrink,
        None,
    )?;
    let (bar, tabs) = nodes(&window);
    let labels: Vec<f32> = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no bar")?
        .children()
        .filter_map(|tab| tab.children().next().map(|l| l.bounds().width))
        .collect();
    assert_eq!(labels.len(), tabs.len());
    assert_eq!(
        TabBar::<(), iced::Renderer>::shrink_width(&r, labels)?,
        bar.width
    );
    Ok(())
}

/// The selected tab is rounded on its top corners alone, by
/// `tab.tab(SELECTED).corners`, also where the theme states them and a line
/// all round: the line reaches the bottom corners, not the top ones.
#[test]
fn the_selected_tab_is_rounded_on_top_only() -> TestResult {
    let blue = native_theme::Color::rgb(0.0, 0.0, 1.0);
    let part = native_theme::PartPatch::new()
        // the preset's own pen (K440), so the tab stays on whole pixels
        .stroke(Stroke::uniform(1.001, blue))
        .corners(native_theme::Corners::uniform(5.0));
    let rule = native_theme::TabRule::new()
        .states(WidgetState::SELECTED)
        .tab(part);
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(native_theme::ThemePatch::new().tab(rule))
        .resolve(&ThemeContext::light());
    let (mut window, _) = three(&r, 1)?;
    let (_, tabs) = nodes(&window);
    let tab = *tabs.get(1).ok_or("no tab")?;
    let frame = crate::to_color(blue);
    let shot = window.shot(1.0);
    let right = tab.x + tab.width - 1.0;
    let bottom = tab.y + tab.height - 1.0;
    for (x, y) in [
        (tab.x, bottom - 1.0),
        (tab.x + 1.0, bottom),
        (right, bottom - 1.0),
        (right - 1.0, bottom),
    ] {
        assert!(
            near(px(&window, &shot, x, y), frame, 2.0),
            "({x}, {y}) square: {:?} not {frame:?}",
            px(&window, &shot, x, y)
        );
    }
    for (x, y) in [
        (tab.x, tab.y + 1.0),
        (tab.x + 1.0, tab.y),
        (right, tab.y + 1.0),
        (right - 1.0, tab.y),
    ] {
        assert!(
            !near(px(&window, &shot, x, y), frame, 2.0),
            "({x}, {y}) rounded"
        );
    }
    Ok(())
}

/// The corner of kde-breeze's selected tab over its page's line at a scale:
/// rows of physical pixels from the tab's top, their columns from 2 before
/// the tab's first one, mirrored at its other end. As measured on Breeze
/// (kde-more.md K249, `kde-measure/rtl/img/`
/// `k249_qtabwidget_document_mode_1_light_*`): `.` the tab beside it, `A` the
/// accent line, `a` the row it ends in at 1.25, `l` the line, `f` the fill,
/// `~` an edge's mix, which two antialiasings give otherwise.
const CORNERS: [(f32, &[(u32, &str)]); 3] = [
    (
        1.0,
        &[
            (0, "....~~~AAA"),
            (1, "...~AAAAAA"),
            (2, "..~AAAAAAA"),
            (3, "..~~ffffff"),
            (4, "..~~ffffff"),
            (5, "..lfffffff"),
            (29, "..lfffffff"),
            (30, "lllfffffff"),
        ],
    ),
    (
        1.25,
        &[
            (0, ".....~~~AAAA"),
            (1, "...~~AAAAAAA"),
            (2, "...~AAAAAAAA"),
            (3, "..~~~aaaaaaa"),
            (4, "..~~ffffffff"),
            (8, "..l~ffffffff"),
            (36, "..l~ffffffff"),
        ],
    ),
    (
        2.0,
        &[
            (0, ".......~~~~~AAAAAA"),
            (1, "......~~AAAAAAAAAA"),
            (2, "....~~AAAAAAAAAAAA"),
            (3, "....~AAAAAAAAAAAAA"),
            (4, "...~AAAAAAAAAAAAAA"),
            (5, "..~~AAAAAAAAAAAAAA"),
            (6, "..~l~fffffffffffff"),
            (9, "..~l~fffffffffffff"),
            (10, "..llffffffffffffff"),
            (59, "..llffffffffffffff"),
            (60, "llllffffffffffffff"),
            (61, "llllffffffffffffff"),
        ],
    ),
];

/// K249: kde-breeze's selected tab has its line on three sides and its two
/// upper corners round, the accent line cut from the same outline, and it is
/// open to its page: the page's line stops at its side lines. The bar's
/// leading inset (K814) is patched away, so the tab stands on a whole
/// device pixel at 1.25 as in K249's pictures.
#[test]
fn the_selected_tab_is_open_to_its_page() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(
            native_theme::ThemePatch::new().tab(
                native_theme::TabRule::new()
                    .bar(native_theme::PartPatch::new().padding(native_theme::Edges::all(0.0))),
            ),
        )
        .resolve(&ThemeContext::light());
    let of = |part: &native_theme::PartStyle| -> Result<Color, Box<dyn std::error::Error>> {
        Ok(crate::fill_of(part, "fill")?.ok_or("no fill")?)
    };
    let selected = r.tab.tab(WidgetState::SELECTED);
    let Stroke::Complex(sides) = &selected.stroke else {
        return Err("not a line per side".into());
    };
    let native_theme::Paint::Solid(line) = sides.top.paint else {
        return Err("no line".into());
    };
    let line = crate::to_color(line);
    let (beside, fill) = (of(&r.tab.tab(WidgetState::NONE))?, of(&selected)?);
    let indicator = r.tab.indicator(WidgetState::SELECTED);
    let accent = of(&indicator)?;
    let [_, thick] = indicator.min_size;
    let thick = thick.ok_or("no thickness")?;
    let mut wrong = Vec::new();
    for (scale, rows) in CORNERS {
        let bar = TabBar::new(&r, LABELS.iter().map(|text| label(text)).collect(), 1, drop)?
            .width(Length::Fill)
            .page_line(1.0);
        let rule = iced_widget::container(iced_widget::Space::new().height(1.0))
            .width(Length::Fill)
            .style(move |_| iced_widget::container::background(line));
        let page = framed(iced_widget::column![bar, rule], None);
        let page = crate::widgets::window_scale(Some(scale), page);
        let mut window = Window::new(page, SIZE)?;
        let tab = Layout::new(&window.node)
            .children()
            .next()
            .and_then(|column| column.children().next())
            .and_then(|bar| bar.children().nth(1))
            .ok_or("no tab")?
            .bounds();
        let shot = window.shot(scale);
        let device = |at: f32| (at * scale).round() as u32;
        let (left, right) = (device(tab.x), device(tab.x + tab.width));
        let last = over(fill, accent.scale_alpha((thick * scale).fract()));
        for (row, columns) in rows {
            for (k, kind) in (0_u32..).zip(columns.chars()) {
                let expected = match kind {
                    '.' => beside,
                    'A' => accent,
                    'a' => last,
                    'l' => line,
                    'f' => fill,
                    _ => continue,
                };
                for x in [left + k - 2, right + 1 - k] {
                    let found = window.pixel(&shot, scale, x, device(tab.y) + row);
                    if !near(found, expected, 2.0) {
                        wrong.push(format!("{scale}: {x}, {row}: {found:?} for {kind}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// Where a tab's side or foot lies across a physical pixel, the ground does
/// not show between two resting tabs nor between one and its page's line, and
/// nothing of that line is left under the open tab, as Breeze draws its own
/// at 1.25 and 1.5 (measured).
#[test]
fn a_fractional_scale_leaves_no_gap_at_a_tabs_sides() -> TestResult {
    let mut wrong = Vec::new();
    for direction in [native_theme::Direction::Ltr, native_theme::Direction::Rtl] {
        for selected in [0, 3] {
            gaps_at_the_sides(direction, selected, &mut wrong)?;
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// [`a_fractional_scale_leaves_no_gap_at_a_tabs_sides`] in `direction`, the
/// tab at `selected` of four open, what differs pushed to `wrong`.
fn gaps_at_the_sides(
    direction: native_theme::Direction,
    selected: usize,
    wrong: &mut Vec<String>,
) -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(direction));
    let of = |part: &native_theme::PartStyle| -> Result<Color, Box<dyn std::error::Error>> {
        Ok(crate::fill_of(part, "fill")?.ok_or("no fill")?)
    };
    let beside = of(&r.tab.tab(WidgetState::NONE))?;
    let fill = of(&r.tab.tab(WidgetState::SELECTED))?;
    let case = format!("{direction:?}, tab {selected} open");
    for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
        for off in 0..4_u8 {
            let labels = ["First", "Second", "Third", "Fourth"];
            let bar = TabBar::new(
                &r,
                labels.iter().map(|text| label(text)).collect(),
                selected,
                drop,
            )?
            .width(Length::Fill)
            .page_line(1.0);
            let filled = |height: f32, color: Color| {
                iced_widget::container(iced_widget::Space::new().height(height))
                    .width(Length::Fill)
                    .style(move |_| iced_widget::container::background(color))
            };
            // A line of a colour of its own, unlike any of the bar's.
            let rule = filled(1.0, Color::BLACK);
            let page = iced_widget::column![bar, rule, filled(20.0, fill)];
            let page = iced_widget::container(page).padding(f32::from(off));
            let page = crate::widgets::window_scale_ruled(Some(scale), r.layout.raster_rule, page);
            let mut window = Window::new(page, SIZE)?;
            let tabs: Vec<Rectangle> = Layout::new(&window.node)
                .children()
                .next()
                .and_then(|column| column.children().next())
                .ok_or("no bar")?
                .children()
                .map(|tab| tab.bounds())
                .collect();
            let (Some(open), [_, _, third, _]) = (tabs.get(selected).copied(), tabs.as_slice())
            else {
                return Err("not four tabs".into());
            };
            let shot = window.shot(scale);
            let device = |at: f32| (at * scale) as u32;
            // Inside the tabs' padding at the top, no label in the way.
            let y = device(third.y + 5.0);
            // Each two resting tabs side by side, where the right one begins.
            for (i, pair) in tabs.windows(2).enumerate() {
                let [one, other] = pair else {
                    continue;
                };
                if i == selected || i + 1 == selected {
                    continue;
                }
                let seam = device(one.x.max(other.x));
                for x in seam - 2..=seam + 2 {
                    let found = window.pixel(&shot, scale, x, y);
                    if !near(found, beside, 1.0) {
                        wrong.push(format!(
                            "{case}, {scale}, {off}: {found:?} at the seam of {i} and {}",
                            i + 1
                        ));
                    }
                }
            }
            let foot = device(open.y + open.height);
            for y in foot - 3..=foot + 4 {
                let found = window.pixel(&shot, scale, device(open.center_x()), y);
                if !near(found, fill, 1.0) {
                    wrong.push(format!(
                        "{case}, {scale}, {off}: {found:?} under the open tab"
                    ));
                }
            }
            // Down from the resting tab: its fill up to the line's dark.
            for y in foot - 3..=foot + 1 {
                let found = window.pixel(&shot, scale, device(third.x + 5.0), y);
                let Some([red, ..]) = found else {
                    return Err("no pixel".into());
                };
                if f32::from(red) < beside.r * 255.0 - 1.0 {
                    break;
                }
                if !near(found, beside, 1.0) {
                    wrong.push(format!(
                        "{case}, {scale}, {off}: {found:?} over the page's line"
                    ));
                }
            }
        }
    }
    Ok(())
}

/// The page's line lies whole under the resting tabs where the bar's foot is
/// a fraction of a pixel into the line's: material-3's page tabs end at
/// 142.02 in the showcase, and their fill, the window's, reached over the
/// line's whole row.
#[test]
fn a_resting_tab_covers_nothing_of_its_pages_line() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
    for off in [0.0_f32, 0.02, 0.3] {
        let labels = LABELS.iter().map(|text| label(text)).collect();
        let bar = TabBar::new(&r, labels, 1, drop)?
            .width(Length::Fill)
            .page_line(1.0);
        let rule = iced_widget::container(iced_widget::Space::new().height(1.0))
            .width(Length::Fill)
            .style(|_| iced_widget::container::background(Color::BLACK));
        let page = iced_widget::container(iced_widget::column![bar, rule])
            .padding(iced_core::Padding::ZERO.top(off));
        let mut window = Window::new(crate::widgets::window_scale(Some(1.0), page), SIZE)?;
        let bar = Layout::new(&window.node)
            .children()
            .next()
            .and_then(|column| column.children().next())
            .ok_or("no bar")?;
        let foot = (bar.bounds().y + bar.bounds().height).floor() as u32;
        let resting = bar.children().next().ok_or("no tab")?.bounds();
        let shot = window.shot(1.0);
        let found = window.pixel(&shot, 1.0, resting.center_x() as u32, foot);
        let Some([red, ..]) = found else {
            return Err("no pixel".into());
        };
        assert!(red < 128, "{off}: {found:?} in the line's row");
    }
    Ok(())
}

/// kde-breeze's indicator: 3 px along the selected tab's top in its fill
/// (U67, U68), the tab's own fill below it.
#[test]
fn the_indicator_is_3_px_along_the_top() -> TestResult {
    let r = kde();
    let (mut window, _) = three(&r, 1)?;
    let (_, tabs) = nodes(&window);
    let tab = *tabs.get(1).ok_or("no tab")?;
    let line = crate::fill_of(&r.tab.indicator(WidgetState::SELECTED), "fill")?.ok_or("no line")?;
    let fill = crate::fill_of(&r.tab.tab(WidgetState::SELECTED), "fill")?.ok_or("no fill")?;
    let shot = window.shot(1.0);
    let x = tab.center_x();
    for row in 0..3 {
        assert!(
            near(px(&window, &shot, x, tab.y + row as f32), line, 2.0),
            "row {row}"
        );
    }
    assert!(near(px(&window, &shot, x, tab.y + 3.0), fill, 2.0), "row 3");
    Ok(())
}

/// A disabled bar's parts are the theme's answers for `DISABLED`, the
/// selected tab's and its indicator's with `SELECTED`, `HOVER` too under
/// the pointer; it answers no press, no wheel and no key and takes no
/// focus, nor does a label in it.
#[test]
fn a_disabled_bar_asks_every_part_so() -> TestResult {
    let r = kde();
    let disabled = WidgetState::DISABLED;
    let chosen: Chosen = Rc::default();
    let push = Rc::clone(&chosen);
    let labels = (0..3).map(|_| Element::new(Swatch(16.0))).collect();
    let bar = TabBar::new(&r, labels, 1, move |i| push.borrow_mut().push(i))?
        .width(400.0)
        .id(widget::Id::new(ID))
        .enabled(false);
    let mut window = Window::new(framed(bar, None), SIZE)?;
    let (frame, tabs) = nodes(&window);
    let first = *tabs.first().ok_or("no tab")?;
    let fill = |part: &native_theme::PartStyle| -> Result<Color, Box<dyn std::error::Error>> {
        Ok(crate::fill_of(part, "fill")?.ok_or("no fill")?)
    };
    let bar = over(Color::WHITE, fill(&r.tab.bar(disabled))?);
    for cursor in [mouse::Cursor::Unavailable, at(first.center())] {
        let shot = shot_at(&mut window, cursor);
        assert!(
            near(
                px(
                    &window,
                    &shot,
                    frame.x + frame.width - 3.0,
                    frame.center_y()
                ),
                bar,
                1.0
            ),
            "the bar"
        );
        for (i, tab) in tabs.iter().enumerate() {
            let mut state = disabled;
            if i == 1 {
                state |= WidgetState::SELECTED;
            }
            if cursor.is_over(*tab) {
                state |= WidgetState::HOVER;
            }
            let inside = over(bar, fill(&r.tab.tab(state))?);
            let got = px(&window, &shot, tab.x + 4.0, tab.center_y());
            assert!(near(got, inside, 1.0), "{state:?}: {got:?} not {inside:?}");
            let label = text_color_of(&r.tab.label(state)).ok_or("no label colour")?;
            let want = over(inside, label);
            let got = px(&window, &shot, tab.center_x(), tab.center_y());
            assert!(near(got, want, 1.0), "{state:?}: {got:?} not {want:?}");
        }
        let open = *tabs.get(1).ok_or("no tab")?;
        let line = fill(&r.tab.indicator(disabled | WidgetState::SELECTED))?;
        let got = px(&window, &shot, open.center_x(), open.y + 1.0);
        assert!(near(got, over(bar, line), 1.0), "{got:?} not {line:?}");
    }
    let on_first = at(first.center());
    for event in [
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
        }),
    ] {
        assert!(!window.event(event, on_first).captured);
    }
    focus_by_key(&mut window);
    assert_eq!(window.focused(), None);
    assert!(
        !window
            .event(arrow(key::Named::ArrowRight, false), on_first)
            .captured
    );
    assert!(chosen.borrow().is_empty());
    Ok(())
}

/// The arrow keys choose the selected tab's neighbour on every press,
/// repeats too, stopping at the ends, and from right to left Left and
/// Right change places (K231; a repeat taken as a press was read in Qt's
/// code, not measured: the `[measure 0.8.3]` entry of claims read in Qt's
/// code); Space
/// and Enter are not taken.
#[test]
fn arrows_move_the_selection() -> TestResult {
    let r = kde();
    for (selected, named, repeat, want) in [
        (1, key::Named::ArrowRight, false, Some(2)),
        (1, key::Named::ArrowLeft, true, Some(0)),
        (2, key::Named::ArrowRight, false, None),
        (0, key::Named::ArrowLeft, false, None),
    ] {
        let (mut window, chosen) = three(&r, selected)?;
        focus_by_key(&mut window);
        let handled = window.event(arrow(named, repeat), mouse::Cursor::Unavailable);
        assert!(handled.captured, "{named:?} from {selected}");
        assert_eq!(
            chosen.borrow().last().copied(),
            want,
            "{named:?} from {selected}"
        );
    }
    let (mut window, chosen) = three(&r, 1)?;
    for named in [key::Named::Space, key::Named::Enter] {
        let handled = window.event(arrow(named, false), mouse::Cursor::Unavailable);
        assert!(!handled.captured, "{named:?}");
    }
    assert!(chosen.borrow().is_empty());
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    let (mut window, chosen) = three(&rtl, 1)?;
    focus_by_key(&mut window);
    let _ = window.event(
        arrow(key::Named::ArrowRight, false),
        mouse::Cursor::Unavailable,
    );
    let _ = window.event(
        arrow(key::Named::ArrowLeft, false),
        mouse::Cursor::Unavailable,
    );
    assert_eq!(*chosen.borrow(), vec![0, 2], "swapped from right to left");
    let (_, tabs) = nodes(&window);
    let (Some(first), Some(second)) = (tabs.first(), tabs.get(1)) else {
        return Err("no tabs".into());
    };
    assert!(
        first.x > second.x,
        "the first tab right-most: {first:?} {second:?}"
    );
    Ok(())
}

/// Where the theme states no `tab.interaction` (Windows 11), the bar
/// answers as `iced_aw`'s `TabBar` (iced_aw 0.14.1 `src/widget/tab_bar.rs`,
/// `update`): a left press chooses a tab at the press, and the focused bar
/// takes no Left or Right and the wheel's lines choose no tab.
#[test]
fn without_an_interaction_the_bar_takes_no_arrow_and_no_wheel() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    assert_eq!(r.tab.interaction, None);
    let (mut window, chosen) = three(&r, 1)?;
    focus_by_key(&mut window);
    for named in [key::Named::ArrowRight, key::Named::ArrowLeft] {
        let handled = window.event(arrow(named, false), mouse::Cursor::Unavailable);
        assert!(!handled.captured, "{named:?}");
    }
    let (_, tabs) = nodes(&window);
    let over = at(tabs.first().ok_or("no tab")?.center());
    for y in [-1.0, 1.0] {
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y },
        });
        assert!(!window.event(wheel, over).captured, "the wheel {y}");
    }
    assert!(chosen.borrow().is_empty());
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    assert_eq!(send_told(&mut window, press, over).1, 1, "a press chooses");
    Ok(())
}

/// A press on a tab chooses it at the press and gives the bar no focus
/// (`QTabBar` takes it by Tab alone, K168); a press on the open tab sends
/// nothing.
#[test]
fn a_press_chooses_and_does_not_focus() -> TestResult {
    let r = kde();
    let (mut window, chosen) = three(&r, 1)?;
    let (_, tabs) = nodes(&window);
    let first = *tabs.first().ok_or("no tab")?;
    let (_, published) = send_told(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(first.center()),
    );
    assert_eq!(published, 1, "chosen at the press");
    assert_eq!(*chosen.borrow(), vec![0]);
    assert_eq!(window.focused(), None, "no focus by a press");
    let open = *tabs.get(1).ok_or("no tab")?;
    let (_, published) = send_told(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(open.center()),
    );
    assert_eq!(published, 0, "the open tab");
    Ok(())
}

/// kde-breeze's focus line (K164, K168): under the selected tab's label,
/// its box the label's bounds moved outward to whole pixels, 1 px high, 2
/// below the box, from its left edge to 1 past its right edge; for every
/// focus the bar takes, by Tab and by the application's call, and none
/// after a click, which gives the bar no focus (K1009). The vector of
/// `design-run-3`: a label of advance
/// 26.34 on a line of 18 in a tab (0, 0, 80, 30) draws x 26..=54 on row 26.
#[test]
fn the_focus_line_lies_under_the_label() -> TestResult {
    let r = kde();
    let first: El<'static> = iced_widget::Space::new()
        .width(Length::Fixed(26.34))
        .height(Length::Fixed(18.0))
        .into();
    let (mut window, _) = bar_of(
        &r,
        vec![first, label("Second")],
        0,
        Length::Fixed(400.0),
        None,
    )?;
    let (_, tabs) = nodes(&window);
    let tab = *tabs.first().ok_or("no tab")?;
    assert_eq!((tab.width, tab.height), (80.0, 30.0), "the vector's tab");
    let blue = match &r
        .tab
        .tab(WidgetState::SELECTED | WidgetState::FOCUSED)
        .focus
    {
        Some(f) => match &f.stroke {
            Stroke::Uniform { color, .. } => crate::to_color(*color),
            _ => return Err("no line colour".into()),
        },
        None => return Err("no focus indicator".into()),
    };
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(tab.center()),
    );
    assert_eq!(window.focused(), None, "no focus by a click");
    let clicked = window.shot(1.0);
    assert!(
        !near(px(&window, &clicked, tab.x + 40.0, tab.y + 26.0), blue, 2.0),
        "no line after a click"
    );
    window.focus(ID);
    let called = window.shot(1.0);
    assert!(
        near(px(&window, &called, tab.x + 40.0, tab.y + 26.0), blue, 2.0),
        "the line for the application's focus"
    );
    window.operate(&mut focusable::unfocus());
    focus_by_key(&mut window);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)), "focused");
    let shot = window.shot(1.0);
    for x in 26..=54 {
        assert!(
            near(
                px(&window, &shot, tab.x + x as f32, tab.y + 26.0),
                blue,
                2.0
            ),
            "column {x}"
        );
    }
    for (x, y) in [(25.0, 26.0), (55.0, 26.0), (40.0, 25.0), (40.0, 27.0)] {
        assert!(
            !near(px(&window, &shot, tab.x + x, tab.y + y), blue, 2.0),
            "({x}, {y})"
        );
    }
    Ok(())
}

/// K252, measured at 7 to 14 pt (kde-measure/tab-underline-field-8pt,
/// `table.txt`): a kde-breeze tab of "First" in the theme's tab label at
/// each size is H = max(30, F + 8) high (30 up to 12 pt, 32 at 13.5, 34 at
/// 14) and its focus line's row Y lies ceil((H + L) / 2) + 2 below its top
/// (24, 25, 26, 26, 28, 28, 31, 32 at 7, 8, 9, 10, 11, 12, 13.5, 14 pt; F
/// the font height, L the text line); its columns run from x0 =
/// floor(c - W / 2) to x1 = ceil(c + W / 2), c the tab's centre, W the
/// label's width. At scales 1, 1.25, 1.5 and 2 the line is the device pixels
/// whose centre lies in [x0 - 0.5, x1 + 0.5] x [Y - 0.5, Y + 0.5] times the
/// scale, the left and top edges out, the right and bottom ones in (at 1:
/// row Y, columns x0 to x1; at 2 rows 2Y - 1 and 2Y), and no pixel beside
/// them. W is the label's box, Qt's natural width rounded up where the
/// face is Noto Sans ([`a_tabs_label_is_qts_natural_width_from_7_to_14_pt`]):
/// in a tab whose centre stands on a whole pixel, x1 - x0 is W rounded up
/// to an even number, as Qt's rule gives with the fractional natural width
/// (K252's spans 21, 23, 27, 27 at 7 to 10 pt are a tab 255 wide, its
/// centre on a half pixel). That width is skipped, with a line "skipped:
/// ... not static Noto Sans Regular", where the face is not static Noto
/// Sans Regular; the rest is asserted in any face. Drawn under kde-breeze's
/// raster rule (`layout.raster_rule`, Qt's), as its
/// [`crate::widgets::window_scale_ruled`] states it.
#[test]
fn the_focus_line_follows_k252_from_7_to_14_pt() -> TestResult {
    use native_theme::{FontSize, OsFont, SystemOverrides};
    let at_points = |points: f32| {
        let mut system = SystemOverrides::default();
        system.ui_font = Some(OsFont::new(
            None,
            Some(FontSize::Pt(points)),
            None,
            None,
            None,
        ));
        native_theme::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .resolve(&ThemeContext::light())
    };
    let readings = [
        (7.0, 30.0, 24.0),
        (8.0, 30.0, 25.0),
        (9.0, 30.0, 26.0),
        (10.0, 30.0, 26.0),
        (11.0, 30.0, 28.0),
        (12.0, 30.0, 28.0),
        (13.5, 32.0, 31.0),
        (14.0, 34.0, 32.0),
    ];
    let not_noto = crate::widgets::drop_down::tests::not_static_noto_sans()?;
    if let Some(reason) = &not_noto {
        println!("skipped: the line's width against Qt's rule: {reason}");
    }
    let noto = not_noto.is_none();
    let mut wrong = Vec::new();
    for (points, high, row) in readings {
        let r = at_points(points);
        let style = r.tab.label(WidgetState::NONE);
        let labels: Vec<El<'static>> = LABELS
            .iter()
            .map(|text| crate::widgets::TextLine::new(&r, &style, *text).into())
            .collect();
        let (mut window, _) = bar_of(&r, labels, 0, Length::Fixed(400.0), None)?;
        let tab = Layout::new(&window.node)
            .children()
            .next()
            .and_then(|bar| bar.children().next())
            .ok_or("no tab")?;
        let label = tab.children().next().ok_or("no label")?.bounds();
        let tab = tab.bounds();
        if tab.height != high {
            wrong.push(format!(
                "{points} pt: the tab {} high, not {high}",
                tab.height
            ));
        }
        let blue = match &r
            .tab
            .tab(WidgetState::SELECTED | WidgetState::FOCUSED)
            .focus
        {
            Some(f) => match &f.stroke {
                Stroke::Uniform { color, .. } => crate::to_color(*color),
                _ => return Err("no line colour".into()),
            },
            None => return Err("no focus indicator".into()),
        };
        focus_by_key(&mut window);
        let y = tab.y + row;
        let x0 = (tab.center_x() - label.width / 2.0).floor();
        let x1 = (tab.center_x() + label.width / 2.0).ceil();
        let qt = K257
            .iter()
            .find(|(at, _)| *at == points)
            .map(|(_, [first, _, _])| 2.0 * (first / 2.0).ceil());
        if noto && (tab.center_x().fract() != 0.0 || Some(x1 - x0) != qt) {
            wrong.push(format!(
                "{points} pt: the tab {tab:?}, the line {x0}..{x1}; Qt's rule {qt:?} wide"
            ));
        }
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            let shot = crate::scale::with_raster(r.layout.raster_rule, || {
                crate::scale::with_scale(Some(scale), || window.shot(scale))
            });
            // The device pixels whose centre lies in (from, to] times the
            // scale.
            let inside = |from: f32, to: f32| {
                let first = (from * scale - 0.5).floor() as i64 + 1;
                let last = (to * scale - 0.5).floor() as i64;
                first..=last
            };
            let (xs, ys) = (inside(x0 - 0.5, x1 + 0.5), inside(y - 0.5, y + 0.5));
            let is_blue =
                |x: i64, y: i64| near(window.pixel(&shot, scale, x as u32, y as u32), blue, 2.0);
            let mut off = Vec::new();
            for x in xs.clone() {
                for y in ys.clone() {
                    if !is_blue(x, y) {
                        off.push((x, y));
                    }
                }
            }
            let (middle_x, middle_y) = ((xs.start() + xs.end()) / 2, *ys.start());
            for (x, y) in [
                (xs.start() - 1, middle_y),
                (xs.end() + 1, middle_y),
                (middle_x, ys.start() - 1),
                (middle_x, ys.end() + 1),
            ] {
                if is_blue(x, y) {
                    off.push((x, y));
                }
            }
            if !off.is_empty() {
                wrong.push(format!(
                    "{points} pt at {scale}: the tab {tab:?}, the label {label:?}, the line \
                     {xs:?} x {ys:?}: wrong at {off:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// K257's natural widths W, in px, of "First", "Second" and "Third" in
/// Noto Sans Regular at 7, 8, 9, 10, 10.5, 11, 12, 13.5 and 14 pt, the same
/// at scales 1, 1.25 and 2 (the core's `tests/fixtures/qt-natural-width.txt`, from
/// kde-measure/natural-width).
pub(crate) const K257: [(f32, [f32; 3]); 9] = [
    (7.0, [20.0, 31.0, 22.0]),
    (8.0, [23.0, 38.0, 27.0]),
    (9.0, [26.0, 42.0, 30.0]),
    (10.0, [27.0, 45.0, 32.0]),
    (10.5, [29.0, 48.0, 35.0]),
    (11.0, [32.0, 52.0, 37.0]),
    (12.0, [33.0, 55.0, 39.0]),
    (13.5, [37.0, 62.0, 44.0]),
    (14.0, [39.0, 66.0, 47.0]),
];

/// K257: a kde-breeze tab's label is as wide as Qt's natural width of its
/// text, W, and a text-only tab max(80, W + 16) wide (80 for "First",
/// "Second" and "Third" up to 13.5 pt, "Second" 82 at 14), at 7 to 14 pt
/// and scales 1, 1.25 and 2, the bar laid out under a
/// [`crate::widgets::window_scale`]; skipped where the face is not static
/// Noto Sans Regular. The same where the theme states
/// `typography.text_metrics` `QtFontMetrics` and no
/// `typography.font_whole_pixels` (review 45, S1): the width is the
/// metrics' rule, not the whole pixels'.
#[test]
fn a_tabs_label_is_qts_natural_width_from_7_to_14_pt() -> TestResult {
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let mut wrong = Vec::new();
    for ((points, widths), whole) in K257
        .into_iter()
        .flat_map(|reading| [(reading, Some(true)), (reading, None)])
    {
        let mut r = crate::widgets::drop_down::tests::kde_at_points(points);
        r.typography.font_whole_pixels = whole;
        let style = r.tab.label(WidgetState::NONE);
        for scale in [1.0_f32, 1.25, 2.0] {
            let labels: Vec<El<'static>> = LABELS
                .iter()
                .map(|text| crate::widgets::TextLine::new(&r, &style, *text).into())
                .collect();
            let bar = TabBar::new(&r, labels, 0, |_| ())?.width(Length::Fixed(400.0));
            let window = Window::new(
                crate::widgets::window_scale(Some(scale), framed(bar, None)),
                SIZE,
            )?;
            let (_, tabs) = nodes(&window);
            let found: Vec<(f32, f32)> = Layout::new(&window.node)
                .children()
                .next()
                .map(|bar| {
                    bar.children()
                        .map(|tab| {
                            let label = tab.children().next().map(|l| l.bounds().width);
                            (label.unwrap_or_default(), tab.bounds().width)
                        })
                        .collect()
                })
                .unwrap_or_default();
            let want: Vec<(f32, f32)> = widths
                .iter()
                .map(|w| (*w, 80.0_f32.max(w + 16.0)))
                .collect();
            if found != want {
                wrong.push(format!(
                    "{points} pt at {scale}, whole pixels {whole:?}: (label, tab) {found:?}, Qt \
                     {want:?} ({tabs:?})"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A theme that does not measure text as `QFontMetrics` does
/// (`typography.text_metrics` unstated, kde-breeze's other data kept, its
/// whole pixels among them) lays a tab's label as wide as the label laid
/// alone, not Qt's natural width (K257), at scales 1 and 1.25.
#[test]
fn a_tabs_label_is_its_own_width_where_the_theme_measures_not_as_qt() -> TestResult {
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let mut wrong = Vec::new();
    let mut unlike_qt = false;
    for (points, widths) in K257 {
        let mut r = crate::widgets::drop_down::tests::kde_at_points(points);
        r.typography.text_metrics = None;
        let style = r.tab.label(WidgetState::NONE);
        for scale in [1.0_f32, 1.25] {
            let labels: Vec<El<'static>> = LABELS
                .iter()
                .map(|text| crate::widgets::TextLine::new(&r, &style, *text).into())
                .collect();
            let bar = TabBar::new(&r, labels, 0, |_| ())?.width(Length::Fixed(400.0));
            let window = Window::new(
                crate::widgets::window_scale(Some(scale), framed(bar, None)),
                SIZE,
            )?;
            let found: Vec<f32> = Layout::new(&window.node)
                .children()
                .next()
                .map(|bar| {
                    bar.children()
                        .filter_map(|tab| tab.children().next().map(|l| l.bounds().width))
                        .collect()
                })
                .unwrap_or_default();
            let mut own = Vec::new();
            for text in LABELS {
                let alone: El<'static> = crate::widgets::TextLine::new(&r, &style, text).into();
                let alone = Window::new(crate::widgets::window_scale(Some(scale), alone), SIZE)?;
                own.push(Layout::new(&alone.node).bounds().width);
            }
            unlike_qt |= own.iter().zip(widths).any(|(own, qt)| *own != qt);
            if found != own {
                wrong.push(format!("{points} pt at {scale}: {found:?}, alone {own:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(
        unlike_qt,
        "no label's own width differs from Qt's: the test tells nothing"
    );
    Ok(())
}

/// K259's baseline rows, measured (kde-measure/tab-label-rows,
/// `out_light_x{1,1.25,1.5,2}.txt`, the same for each of the three tabs):
/// at 7, 8, 9, 10, 10.5, 11, 12, 13.5 and 14 pt, at scales 1, 1.25, 1.5
/// and 2, the device row of the label's baseline with the tab's top at y
/// 0, 37, 38, 39 and 40 of the window.
const K259: [(f32, [[u32; 5]; 4]); 9] = [
    (
        7.0,
        [
            [18, 55, 56, 57, 58],
            [23, 69, 71, 72, 73],
            [28, 83, 85, 86, 88],
            [37, 111, 113, 115, 117],
        ],
    ),
    (
        8.0,
        [
            [19, 56, 57, 58, 59],
            [24, 70, 72, 73, 74],
            [29, 84, 86, 87, 89],
            [39, 113, 115, 117, 119],
        ],
    ),
    (
        9.0,
        [
            [20, 57, 58, 59, 60],
            [25, 71, 72, 73, 75],
            [29, 85, 86, 88, 89],
            [39, 113, 115, 117, 119],
        ],
    ),
    (
        10.0,
        [
            [20, 57, 58, 59, 60],
            [25, 71, 73, 74, 75],
            [30, 86, 87, 89, 90],
            [40, 114, 116, 118, 120],
        ],
    ),
    (
        10.5,
        [
            [20, 57, 58, 59, 60],
            [26, 72, 73, 74, 76],
            [31, 86, 88, 89, 91],
            [41, 115, 117, 119, 121],
        ],
    ),
    (
        11.0,
        [
            [21, 58, 59, 60, 61],
            [26, 72, 74, 75, 76],
            [31, 87, 88, 90, 91],
            [42, 116, 118, 120, 122],
        ],
    ),
    (
        12.0,
        [
            [21, 58, 59, 60, 61],
            [27, 73, 74, 75, 77],
            [32, 87, 89, 90, 92],
            [42, 116, 118, 120, 122],
        ],
    ),
    (
        13.5,
        [
            [23, 60, 61, 62, 63],
            [29, 75, 76, 77, 79],
            [34, 90, 91, 93, 94],
            [46, 120, 122, 124, 126],
        ],
    ),
    (
        14.0,
        [
            [24, 61, 62, 63, 64],
            [30, 77, 78, 79, 80],
            [37, 92, 94, 95, 97],
            [49, 123, 125, 127, 129],
        ],
    ),
];

/// K259: a kde-breeze tab's label stands on the device row Qt puts it on,
/// floor(D x (y + H / 2 + centre_baseline) + 1/2), y the tab's top in the
/// window: the label's box centred in the tab and the tab label's
/// `centre_baseline` below its middle. At 7 to 14 pt, scales 1, 1.25, 1.5
/// and 2 and the tab's top at y 0, 37, 38, 39 and 40, the drawn baseline
/// of "Third" (the last row of its ink, and one) is the measured row, its
/// tab resting and selected; skipped where the face is not static Noto Sans
/// Regular, whose ink rows these are.
#[test]
fn a_tabs_label_stands_on_k259s_row() -> TestResult {
    const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];
    const TOPS: [f32; 5] = [0.0, 37.0, 38.0, 39.0, 40.0];
    if let Some(reason) = crate::widgets::drop_down::tests::not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let mut wrong = Vec::new();
    for (points, rows) in K259 {
        let r = crate::widgets::drop_down::tests::kde_at_points(points);
        let style = r.tab.label(WidgetState::NONE);
        for (scale, rows) in SCALES.into_iter().zip(rows) {
            for ((top, row), selected) in
                TOPS.into_iter().zip(rows).flat_map(|at| [(at, 0), (at, 2)])
            {
                let labels: Vec<El<'static>> = LABELS
                    .iter()
                    .map(|text| crate::widgets::TextLine::new(&r, &style, *text).into())
                    .collect();
                let bar = TabBar::new(&r, labels, selected, |_| ())?.width(Length::Fixed(400.0));
                let placed = iced_widget::container(bar).padding(Padding {
                    top,
                    left: 20.0,
                    ..Padding::ZERO
                });
                let mut window = Window::new(
                    crate::widgets::window_scale(Some(scale), placed),
                    Size::new(440.0, 100.0),
                )?;
                let tab = Layout::new(&window.node)
                    .children()
                    .next()
                    .and_then(|bar| bar.children().nth(2))
                    .ok_or("no third tab")?;
                let (bounds, label) = (
                    tab.bounds(),
                    tab.children().next().ok_or("no label")?.bounds(),
                );
                if bounds.y != top {
                    return Err(format!("the tab's top {}, not {top}", bounds.y).into());
                }
                let area = Rectangle {
                    x: label.x,
                    y: bounds.y + 2.0,
                    width: label.width,
                    height: bounds.height - 5.0,
                };
                let shot = window.shot(scale);
                let found =
                    crate::widgets::baseline::tests::baseline_row(&window, &shot, scale, area);
                if found != Some(row) {
                    wrong.push(format!(
                        "{points} pt at {scale}, top {top}, tab {selected} selected: \
                         {found:?}, Qt {row}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A theme whose tab states no focus of its own (adwaita) rings the
/// selected tab with the global ring, inside the tab: the focus changes
/// the tab's edge and nothing round it.
#[test]
fn the_ring_lies_inside_the_selected_tab() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert!(
        !r.tab
            .tab(WidgetState::SELECTED | WidgetState::FOCUSED)
            .stated
            .contains(native_theme::PartStated::FOCUS),
        "adwaita's tab states a focus"
    );
    let (mut window, _) = three(&r, 1)?;
    let (_, tabs) = nodes(&window);
    let tab = *tabs.get(1).ok_or("no tab")?;
    let before = window.shot(1.0);
    focus_by_key(&mut window);
    let after = window.shot(1.0);
    let y = tab.center_y();
    assert_ne!(
        px(&window, &before, tab.x.ceil(), y),
        px(&window, &after, tab.x.ceil(), y),
        "the ring on the tab's edge"
    );
    for (x, y) in [
        (tab.x.floor() - 1.0, y),
        ((tab.x + tab.width).ceil(), y),
        (tab.center_x(), (tab.y + tab.height).ceil()),
        (tab.center_x(), tab.y.floor() - 1.0),
    ] {
        assert_eq!(
            px(&window, &before, x, y),
            px(&window, &after, x, y),
            "({x}, {y}) outside the tab"
        );
    }
    Ok(())
}

/// More tabs than fit: the strip shows whole tabs alone, the selected one
/// among them, a press beyond the view chooses nothing, and the trailing
/// element stands at the bar's far end.
#[test]
fn more_tabs_than_fit_show_whole_tabs_and_the_selected_one() -> TestResult {
    let r = kde();
    let labels = (0..6).map(|_| label("A")).collect();
    let trailing: El<'static> = iced_widget::Space::new()
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(20.0))
        .into();
    let (mut window, chosen) = bar_of(&r, labels, 4, Length::Fixed(200.0), Some(trailing))?;
    let (bar, nodes) = nodes(&window);
    let lead = tab_bar_look(&r, true)?.inset.left;
    let tab = |i: usize| nodes.get(i).copied().ok_or(format!("no tab {i}"));
    assert_eq!(tab(3)?.x, bar.x + lead, "the strip starts at tab 3");
    assert_eq!(tab(4)?.x, bar.x + lead + 80.0, "the selected tab whole");
    let end = nodes.get(6).copied().ok_or("no trailing element")?;
    assert_eq!(end.x + end.width, bar.x + bar.width, "at the far end");
    let shot = window.shot(1.0);
    let hidden = tab(5)?;
    let blank = px(&window, &shot, hidden.x + 1.0, hidden.y + 1.0);
    for x in (hidden.x.ceil() as u32)..(end.x.floor() as u32) {
        for y in (hidden.y.ceil() as u32)..((hidden.y + hidden.height).floor() as u32) {
            assert_eq!(
                px(&window, &shot, x as f32, y as f32),
                blank,
                "({x}, {y}): the tab past the view is drawn in part"
            );
        }
    }
    let beyond = Point::new(tab(5)?.x + 5.0, tab(5)?.center_y());
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(beyond),
    );
    assert!(chosen.borrow().is_empty(), "past the view: {beyond:?}");
    let stroke = |x: f32, y: f32| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x, y },
        })
    };
    let handled = window.event(stroke(0.0, 200.0), at(tab(4)?.center()));
    assert!(!handled.captured, "a stroke up or down passes on");
    let handled = window.event(stroke(40.0, 0.0), at(tab(4)?.center()));
    assert!(handled.captured, "half a tab is kept");
    let handled = window.event(stroke(40.0, 0.0), at(tab(4)?.center()));
    assert!(handled.captured && handled.layout_invalid, "a whole tab");
    window.relayout();
    let (_, nodes) = self::nodes(&window);
    let back = nodes.get(2).copied().ok_or("no tab 2")?;
    assert_eq!(back.x, bar.x + lead, "the stroke scrolls a tab back");
    assert!(chosen.borrow().is_empty(), "a stroke chooses nothing");
    Ok(())
}

/// The wheel over the strip chooses tabs, as `TabBar`'s doc states (not
/// measured, the `[measure 0.8.3] (KDE K243)` entry, item 6): a whole
/// line, up or left the tab before, down or right
/// the one after, not swapped from right to left, stopping at the ends; a
/// turn up or down is kept at an end, one sideways passes on, and lines
/// add up to whole ones; a touchpad's stroke on a strip that cannot move
/// passes on.
#[test]
fn the_wheel_chooses_tabs_as_qtabbar_does() -> TestResult {
    let lines = |x: f32, y: f32| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x, y },
        })
    };
    let kde = kde();
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    for (r, selected, wheel, captured, want) in [
        (&kde, 1, (0.0, -1.0), true, Some(2)),
        (&kde, 1, (0.0, 1.0), true, Some(0)),
        (&kde, 1, (-1.0, 0.0), true, Some(2)),
        (&kde, 0, (0.0, 1.0), true, None),
        (&kde, 2, (0.0, -3.0), true, None),
        (&kde, 0, (1.0, 0.0), false, None),
        (&kde, 3, (0.0, -1.0), true, Some(0)),
        (&rtl, 1, (0.0, -1.0), true, Some(2)),
    ] {
        let (mut window, chosen) = three(r, selected)?;
        let (_, tabs) = nodes(&window);
        let over = tabs.first().ok_or("no tab")?.center();
        let handled = window.event(lines(wheel.0, wheel.1), at(over));
        assert_eq!(handled.captured, captured, "{wheel:?} from {selected}");
        assert_eq!(
            chosen.borrow().last().copied(),
            want,
            "{wheel:?} from {selected}"
        );
    }
    let (mut window, chosen) = three(&kde, 1)?;
    let (_, tabs) = nodes(&window);
    let over = at(tabs.first().ok_or("no tab")?.center());
    let handled = window.event(lines(0.0, -0.5), over);
    assert!(
        handled.captured && chosen.borrow().is_empty(),
        "half a line"
    );
    let _ = window.event(lines(0.0, -0.5), over);
    assert_eq!(*chosen.borrow(), vec![2], "two halves a line");
    let handled = window.event(
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 90.0, y: 0.0 },
        }),
        over,
    );
    assert!(!handled.captured, "a strip that shows every tab");
    Ok(())
}

/// A strip scrolled to its last tab scrolls back as it grows to hold every
/// tab: it starts from the first tab again.
#[test]
fn a_strip_that_grows_scrolls_back() -> TestResult {
    let r = kde();
    let six = || (0..6).map(|_| label("A")).collect::<Vec<_>>();
    let (mut window, _) = bar_of(&r, six(), 5, Length::Fixed(200.0), None)?;
    let (bar, nodes) = nodes(&window);
    let first = nodes.first().copied().ok_or("no tab 0")?;
    assert!(
        first.x < bar.x,
        "the narrow strip is not scrolled: {first:?}"
    );
    let wide = TabBar::new(&r, six(), 5, |_| ())?
        .width(Length::Fixed(500.0))
        .id(widget::Id::new(ID));
    window.rebuild(framed(wide, None));
    let (bar, nodes) = self::nodes(&window);
    let first = nodes.first().copied().ok_or("no tab 0")?;
    let lead = tab_bar_look(&r, true)?.inset.left;
    assert_eq!(first.x, bar.x + lead, "the wide strip stays scrolled");
    Ok(())
}

/// The bar's own state in `window`: iced's container hands its content's
/// tree on as its own.
fn bar_state<'w>(window: &'w Window<'_>) -> Option<&'w State> {
    state_of::<State>(&window.tree)
}

/// The strip's view in the window.
fn view_of(window: &Window<'_>) -> Option<Rectangle> {
    let (bar, _) = nodes(window);
    let view = bar_state(window)?.view;
    Some(Rectangle::new(
        Point::new(bar.x + view.x, bar.y + view.y),
        view.size(),
    ))
}

fn solid(color: native_theme::Color) -> native_theme::Paint {
    native_theme::Paint::solid(color)
}

/// A patch that changes kde-breeze's tab label's face leaves the tab's
/// padding above and below unstated (the core's `apply_patch`): the tab
/// takes iced's button padding there, keeps its sides' 8 and the selected
/// tab's line, and lays the label out inside that padding, the tab its
/// label and that padding high, or its least height where that is more,
/// resting and selected.
#[test]
fn a_patched_label_face_leaves_the_tab_iceds_padding_above_and_below() -> TestResult {
    use native_theme::{TabRule, TextPatch, ThemePatch};
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().tab(TabRule::new().label(TextPatch::new().size_px(20.0))))
        .resolve(&ThemeContext::light());
    let rest = r.tab.tab(WidgetState::NONE);
    assert!(
        !rest
            .stated
            .intersects(PartStated::PADDING_TOP | PartStated::PADDING_BOTTOM)
    );
    let d = button::DEFAULT_PADDING;
    let padding = tab_bar_look(&r, true)?.padding;
    assert_eq!(
        [padding.top, padding.right, padding.bottom, padding.left],
        [d.top, 8.0, d.bottom, 8.0]
    );
    let style = r.tab.label(WidgetState::NONE);
    let labels: Vec<El<'static>> = LABELS
        .iter()
        .map(|text| crate::widgets::TextLine::new(&r, &style, *text).into())
        .collect();
    let (window, _) = bar_of(&r, labels, 0, Length::Fixed(400.0), None)?;
    let bar = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no bar")?;
    for (i, tab) in bar.children().take(2).enumerate() {
        let label = tab.children().next().ok_or("no label")?.bounds();
        let tab = tab.bounds();
        let what = format!("tab {i}: {tab:?}, the label {label:?}");
        let content = label.height + padding.top + padding.bottom;
        let want = rest.min_size[1].map_or(content, |least| least.max(content));
        assert!((tab.height - want).abs() < 0.01, "{what}: want {want} high");
        assert!(label.y - tab.y >= d.top - 0.01, "{what}");
        assert!(
            tab.y + tab.height - label.y - label.height >= d.bottom - 0.01,
            "{what}"
        );
        assert!((label.x - tab.x - 8.0) >= -0.01, "{what}");
    }
    Ok(())
}

/// An unselected tab under the pointer takes `tab.tab(HOVER)`, one the
/// pointer holds pressed `tab.tab(PRESSED)`, under a theme whose rules for
/// the two differ (kde-breeze, both patched).
#[test]
fn a_hovered_and_a_pressed_tab_take_their_rules() -> TestResult {
    use native_theme::{PartPatch, TabRule, ThemePatch};
    let red = native_theme::Color::rgb(0.9, 0.1, 0.1);
    let blue = native_theme::Color::rgb(0.1, 0.1, 0.9);
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new()
                .tab(
                    TabRule::new()
                        .states(WidgetState::HOVER)
                        .tab(PartPatch::new().fill(solid(red))),
                )
                .tab(
                    TabRule::new()
                        .states(WidgetState::PRESSED)
                        .tab(PartPatch::new().fill(solid(blue))),
                ),
        )
        .resolve(&ThemeContext::light());
    let (mut window, _) = three(&r, 1)?;
    let (_, tabs) = nodes(&window);
    let tab = *tabs.first().ok_or("no tab")?;
    let inside = Point::new(tab.x + 4.0, tab.center_y());
    let hovered = shot_at(&mut window, at(inside));
    assert!(
        near(
            px(&window, &hovered, inside.x, inside.y),
            crate::to_color(red),
            2.0
        ),
        "hovered: {:?}",
        px(&window, &hovered, inside.x, inside.y)
    );
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(inside),
    );
    let pressed = shot_at(&mut window, at(inside));
    assert!(
        near(
            px(&window, &pressed, inside.x, inside.y),
            crate::to_color(blue),
            2.0
        ),
        "pressed: {:?}",
        px(&window, &pressed, inside.x, inside.y)
    );
    Ok(())
}

/// The indicator contract (GN-78): every tab whose `tab.indicator` states
/// a fill for its own state carries the line, not the selected one alone.
/// adwaita's hovered and pressed unselected tab: its 4 px line in the
/// window text at 15 % over its hover fill along its bottom; an unselected
/// tab at rest has none. Under `Contrast::High` the line is the text at
/// half (#00000666 light, #ffffff80 dark, GN-46's hc dumps).
#[test]
fn a_hovered_unselected_tab_carries_its_states_line() -> TestResult {
    for (ctx, high) in adwaita_contexts() {
        hovered_line_in(&ctx, high)?;
    }
    Ok(())
}

/// adwaita's contexts the notebook tests run in: light, and light and dark
/// under `Contrast::High` with the line colour that contrast states.
fn adwaita_contexts() -> [(ThemeContext, Option<u32>); 3] {
    let high = |ctx: ThemeContext| ctx.with_contrast(native_theme::Contrast::High);
    [
        (ThemeContext::light(), None),
        (high(ThemeContext::light()), Some(0x0000_0666)),
        (high(ThemeContext::dark()), Some(0xffff_ff80)),
    ]
}

/// The colour `0xRRGGBBAA` as iced draws it.
fn rgba8(value: u32) -> Color {
    let [r, g, b, a] = value.to_be_bytes();
    Color::from_rgba8(r, g, b, f32::from(a) / 255.0)
}

fn hovered_line_in(ctx: &ThemeContext, high: Option<u32>) -> TestResult {
    use crate::widgets::drop_down::tests::over;
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(ctx);
    let line = crate::fill_of(&r.tab.indicator(WidgetState::HOVER), "fill")?.ok_or("no line")?;
    if let Some(high) = high {
        assert_eq!(line, rgba8(high), "the text at half");
    }
    let [_, thick] = r.tab.indicator(WidgetState::HOVER).min_size;
    assert_eq!(thick, Some(4.0), "GN-78's 4 px");
    let (mut window, _) = three(&r, 1)?;
    let (_, tabs) = nodes(&window);
    let (first, last) = (
        *tabs.first().ok_or("no tab")?,
        *tabs.get(2).ok_or("no third tab")?,
    );
    let inside = Point::new(first.x + 3.0, first.y + 2.0);
    for pressed in [false, true] {
        if pressed {
            let _ = send(
                &mut window,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                at(inside),
            );
        }
        let shot = shot_at(&mut window, at(inside));
        let fill = px(&window, &shot, inside.x, inside.y).ok_or("no pixel")?;
        let foot = first.y + first.height - 3.0;
        let fill = Color::from_rgb8(fill[0], fill[1], fill[2]);
        assert!(
            near(px(&window, &shot, inside.x, foot), over(fill, line), 2.0),
            "pressed {pressed}: the line over the fill: {:?}",
            px(&window, &shot, inside.x, foot)
        );
        let rest = |y: f32| px(&window, &shot, last.x + 3.0, y);
        assert_eq!(
            rest(last.y + last.height - 3.0),
            rest(last.y + 2.0),
            "pressed {pressed}: no line on a tab at rest"
        );
    }
    Ok(())
}

/// `tab.layout` `GtkNotebook` (adwaita, GN-46, GN-78): the bar's bottom
/// line takes no room, the bar as high as its tabs, which stand over the
/// line's row; it is drawn before them, showing under an unselected tab at
/// rest, which states no fill, and covered by the selected tab's opaque
/// indicator; under `Contrast::High` the line the text at half. The
/// selected tab states no fill (GN-46's `notebook__rest`): above its
/// indicator it shows the bar's ground, as a tab at rest; hovered it takes
/// the hover fill (`notebook__tab1_hover`).
#[test]
fn the_notebooks_line_lies_under_its_tabs() -> TestResult {
    for (ctx, high) in adwaita_contexts() {
        notebook_line_in(&ctx, high)?;
    }
    Ok(())
}

fn notebook_line_in(ctx: &ThemeContext, high: Option<u32>) -> TestResult {
    use crate::widgets::drop_down::tests::over;
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(ctx);
    assert_eq!(r.tab.layout, Some(native_theme::TabLayout::GtkNotebook));
    let bar = r.tab.bar(WidgetState::NONE);
    let native_theme::Stroke::Complex(sides) = &bar.stroke else {
        return Err(format!("no line on one side: {:?}", bar.stroke).into());
    };
    let native_theme::Paint::Solid(line) = sides.bottom.paint else {
        return Err("no line colour".into());
    };
    if let Some(high) = high {
        assert_eq!(crate::to_color(line), rgba8(high), "the text at half");
    }
    let ground = crate::fill_of(&bar, "fill")?.ok_or("no bar fill")?;
    let accent =
        crate::fill_of(&r.tab.indicator(WidgetState::SELECTED), "fill")?.ok_or("no indicator")?;
    let (mut window, _) = three(&r, 1)?;
    let (shown, tabs) = nodes(&window);
    let (rest, selected) = (
        *tabs.get(2).ok_or("no third tab")?,
        *tabs.get(1).ok_or("no second tab")?,
    );
    assert_eq!(
        rest.y + rest.height,
        shown.y + shown.height,
        "over the line's row"
    );
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    let foot = shown.y + shown.height - 1.0;
    let lined = over(over(Color::WHITE, ground), crate::to_color(line));
    assert!(
        near(px(&window, &shot, rest.x + 3.0, foot), lined, 2.0),
        "under the tab at rest: {:?}",
        px(&window, &shot, rest.x + 3.0, foot)
    );
    assert!(
        near(px(&window, &shot, selected.x + 3.0, foot), accent, 2.0),
        "under the selected tab: {:?}",
        px(&window, &shot, selected.x + 3.0, foot)
    );
    assert_eq!(
        px(&window, &shot, selected.x + 3.0, selected.y + 2.0),
        px(&window, &shot, rest.x + 3.0, rest.y + 2.0),
        "the selected tab: no fill"
    );
    let hover = crate::fill_of(
        &r.tab.tab(WidgetState::SELECTED | WidgetState::HOVER),
        "fill",
    )?
    .ok_or("no hover fill")?;
    let inside = Point::new(selected.x + 3.0, selected.y + 2.0);
    let hovered = shot_at(&mut window, at(inside));
    assert!(
        near(
            px(&window, &hovered, inside.x, inside.y),
            over(over(Color::WHITE, ground), hover),
            2.0
        ),
        "the selected tab hovered: {:?}",
        px(&window, &hovered, inside.x, inside.y)
    );
    Ok(())
}

/// The bar [`three`] lays out under kde-breeze with `motion`, its frames
/// taken at set times, and each tab's box.
fn followed(
    motion: MotionPreference,
    selected: usize,
) -> Result<(Timed<'static>, Vec<Rectangle>), Box<dyn std::error::Error>> {
    let timed = Timed::new(followed_bar(motion, selected)?, SIZE)?;
    let (_, tabs) = nodes(&timed.window);
    Ok((timed, tabs))
}

fn followed_bar(motion: MotionPreference, selected: usize) -> Mapped<El<'static>> {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_motion(motion));
    let bar = TabBar::new(
        &r,
        LABELS.iter().map(|t| label(t)).collect(),
        selected,
        |_| (),
    )?
    .width(Length::Fixed(400.0))
    .id(widget::Id::new(ID));
    Ok(framed(bar, None))
}

/// K198: an unselected tab's hovered fill fades over 100 ms each way and
/// starts again where it turns, going off from whole, coming on from none;
/// of the tabs going off the last alone is drawn so.
#[test]
fn a_hovered_tabs_fill_fades_and_starts_again() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let (mut bar, tabs) = followed(MotionPreference::Full, 1)?;
    let inside = |i: usize| {
        tabs.get(i)
            .map(|tab: &Rectangle| Point::new(tab.x + 4.0, tab.center_y()))
            .ok_or("no tab")
    };
    let (first, last) = (inside(0)?, inside(2)?);
    let [a, b] = [first, last].map(|p| (p.x as u32, p.y as u32));
    let (first, last) = (at(first), at(last));
    let rest = bar.at(0, none).px(a);
    assert_eq!(bar.at(100, first).px(a), rest, "the fade's start");
    assert!(bar.redraw);
    let half = bar.at(150, first).px(a);
    let hovered = bar.at(200, first).px(a);
    assert_ne!(hovered, rest);
    assert!(!bar.redraw, "nothing to draw further");
    assert_between(half, rest, hovered, 0.5, "coming on");

    // From the first tab to the last: one off, one on.
    let _ = bar.at(300, last);
    let frame = bar.at(350, last);
    assert_between(frame.px(a), hovered, rest, 0.5, "the first going off");
    assert_between(frame.px(b), rest, hovered, 0.5, "the last coming on");
    // Off the last at once: it goes off from whole, the first is gone.
    let frame = bar.at(360, none);
    assert_eq!(frame.px(b), hovered, "off from whole");
    assert_eq!(frame.px(a), rest, "the earlier one gone");
    assert_between(bar.at(410, none).px(b), hovered, rest, 0.5, "going off");
    // Back on to it half-way: from none again.
    assert_eq!(bar.at(420, last).px(b), rest, "on from none");
    assert_between(bar.at(470, last).px(b), rest, hovered, 0.5, "coming on");

    for motion in [MotionPreference::None, MotionPreference::Reduced] {
        let (mut bar, _) = followed(motion, 1)?;
        assert_eq!(bar.at(0, none).px(a), rest);
        assert_eq!(bar.at(100, first).px(a), hovered, "{motion:?}");
        assert!(!bar.redraw);
        assert_eq!(bar.at(200, none).px(a), rest, "{motion:?}");
    }
    Ok(())
}

/// K203: the line under the selected tab's label fades over 100 ms both
/// ways as the bar takes a key's focus and loses it; another tab chosen,
/// the line leaves the old one at once and comes on under the new one.
#[test]
fn the_focus_line_fades() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let under = |timed: &Timed<'_>, i: usize| {
        Layout::new(&timed.window.node)
            .children()
            .next()
            .and_then(|bar| bar.children().nth(i))
            .and_then(|tab| tab.children().next())
            .map(|label| text_box(label.bounds()))
            .map(|b| (b.center_x() as u32, (b.y + b.height) as u32 + 2))
            .ok_or("no label")
    };
    let (mut bar, _) = followed(MotionPreference::Full, 0)?;
    let (first, second) = (under(&bar, 0)?, under(&bar, 1)?);
    let frame = bar.at(0, none);
    let (bare, unselected) = (frame.px(first), frame.px(second));
    focus_by_key(&mut bar.window);
    assert_eq!(bar.at(100, none).px(first), bare, "the fade's start");
    let half = bar.at(150, none).px(first);
    let line = bar.at(200, none).px(first);
    assert_ne!(line, bare);
    assert_between(half, bare, line, 0.5, "coming on");

    bar.window.rebuild(followed_bar(MotionPreference::Full, 1)?);
    let frame = bar.at(300, none);
    assert_eq!(frame.px(first), unselected, "gone from the old tab at once");
    assert_eq!(frame.px(second), bare, "not yet under the new one");
    assert_between(bar.at(350, none).px(second), bare, line, 0.5, "the new one");
    let _ = bar.at(400, none);
    bar.window.operate(&mut focusable::unfocus());
    assert_eq!(bar.at(500, none).px(second), line, "the fade's start");
    assert_between(bar.at(550, none).px(second), line, bare, 0.5, "going off");
    assert_eq!(bar.at(600, none).px(second), bare);
    assert!(!bar.redraw);
    Ok(())
}

/// Under kde-breeze, adwaita and windows-11 (whose tabs keep room for
/// their flares), tabs of different widths in a strip too narrow for them
/// show whole tabs alone, the selected one among them, from every
/// selected tab.
#[test]
fn whole_tabs_of_different_widths_on_three_presets() -> TestResult {
    let labels = ["A", "A much longer label", "Mid label", "B", "Another one"];
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Windows11] {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        for selected in 0..labels.len() {
            let (window, _) = bar_of(
                &r,
                labels.iter().map(|t| label(t)).collect(),
                selected,
                Length::Fixed(260.0),
                None,
            )?;
            let (_, tabs) = nodes(&window);
            let view = view_of(&window).ok_or("no view")?;
            for (i, tab) in tabs.iter().enumerate() {
                let whole =
                    tab.x >= view.x - 0.01 && tab.x + tab.width <= view.x + view.width + 0.01;
                let apart =
                    tab.x + tab.width <= view.x + 0.01 || tab.x >= view.x + view.width - 0.01;
                assert!(
                    whole || apart,
                    "{preset:?}, {selected} open: tab {i} {tab:?} cut by the view {view:?}"
                );
                if i == selected {
                    assert!(whole, "{preset:?}: the open tab {i} out of the view");
                }
            }
        }
    }
    Ok(())
}

/// A strip narrower than its open tab shows that tab, cut, not nothing.
#[test]
fn a_strip_narrower_than_its_tab_shows_it_cut() -> TestResult {
    let r = kde();
    let (window, _) = bar_of(
        &r,
        vec![label("A"), label("B")],
        1,
        Length::Fixed(50.0),
        None,
    )?;
    let view = view_of(&window).ok_or("no view")?;
    let (bar, tabs) = nodes(&window);
    let open = *tabs.get(1).ok_or("no tab")?;
    let inset = tab_bar_look(&r, true)?.inset;
    assert_eq!(view.width, bar.width - inset.x(), "the whole room");
    assert!(open.intersection(&view).is_some(), "{open:?} {view:?}");
    Ok(())
}

/// A theme whose tabs are wider moves the strip so the open tab stays
/// whole: the bar rebuilt under it keeps no first tab it showed for the
/// narrower ones.
#[test]
fn a_theme_with_wider_tabs_keeps_the_open_tab_whole() -> TestResult {
    use native_theme::{PartPatch, TabRule, ThemePatch};
    let r = kde();
    let six = || (0..6).map(|_| label("A")).collect::<Vec<_>>();
    let (mut window, _) = bar_of(&r, six(), 3, Length::Fixed(400.0), None)?;
    let wide = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new()
                .tab(TabRule::new().tab(PartPatch::new().min_size([Some(150.0), None]))),
        )
        .resolve(&ThemeContext::light());
    let bar = TabBar::new(&wide, six(), 3, |_| ())?
        .width(Length::Fixed(400.0))
        .id(widget::Id::new(ID));
    window.rebuild(framed(bar, None));
    let (_, tabs) = nodes(&window);
    let open = *tabs.get(3).ok_or("no tab 3")?;
    let view = view_of(&window).ok_or("no view")?;
    assert!(
        open.x >= view.x - 0.01 && open.x + open.width <= view.x + view.width + 0.01,
        "the open tab {open:?} in the view {view:?}"
    );
    Ok(())
}

/// From right to left the scrolled strip's view stands at the bar's right,
/// the trailing element at its left, the first tab right-most, and a
/// touchpad's stroke to the left scrolls back towards the first tab.
#[test]
fn a_scrolled_strip_from_right_to_left() -> TestResult {
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    let labels = (0..6).map(|_| label("A")).collect();
    let trailing: El<'static> = iced_widget::Space::new()
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(20.0))
        .into();
    let (mut window, _) = bar_of(&rtl, labels, 4, Length::Fixed(200.0), Some(trailing))?;
    let (bar, tabs) = nodes(&window);
    let view = view_of(&window).ok_or("no view")?;
    let end = *tabs.get(6).ok_or("no trailing element")?;
    let inset = tab_bar_look(&rtl, true)?.inset;
    assert_eq!(
        end.x,
        bar.x + inset.left,
        "the trailing element at the left"
    );
    assert_eq!(
        view.x + view.width,
        bar.x + bar.width - inset.right,
        "the view at the right"
    );
    let open = *tabs.get(4).ok_or("no tab 4")?;
    assert!(open.x >= view.x && open.x + open.width <= view.x + view.width);
    let start = bar_state(&window).ok_or("no state")?.start;
    let handled = window.event(
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: -200.0, y: 0.0 },
        }),
        at(open.center()),
    );
    assert!(handled.captured);
    let after = bar_state(&window).ok_or("no state")?.start;
    assert_eq!(after.checked_add(1), Some(start), "back a tab");
    Ok(())
}

/// From right to left kde-breeze's focus line still lies under the label,
/// from its left edge to 1 past its right edge.
#[test]
fn the_focus_line_from_right_to_left() -> TestResult {
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(native_theme::Direction::Rtl));
    let (mut window, _) = three(&rtl, 0)?;
    focus_by_key(&mut window);
    let (_, tabs) = nodes(&window);
    let tab = *tabs.first().ok_or("no tab")?;
    let label = Layout::new(&window.node)
        .children()
        .next()
        .and_then(|bar| bar.children().next())
        .and_then(|tab| tab.children().next())
        .map(|label| label.bounds())
        .ok_or("no label")?;
    let blue = match &rtl
        .tab
        .tab(WidgetState::SELECTED | WidgetState::FOCUSED)
        .focus
    {
        Some(f) => match &f.stroke {
            Stroke::Uniform { color, .. } => crate::to_color(*color),
            _ => return Err("no line colour".into()),
        },
        None => return Err("no focus indicator".into()),
    };
    let shot = window.shot(1.0);
    let row = (label.y + label.height).ceil() + 2.0;
    let left = label.x.floor();
    let right = (label.x + label.width).ceil();
    for x in [left, right] {
        assert!(
            near(px(&window, &shot, x, row), blue, 2.0),
            "column {x} of {tab:?}"
        );
    }
    assert!(!near(px(&window, &shot, left - 1.0, row), blue, 2.0));
    Ok(())
}

/// While a fade draws kde-breeze's selected tab, whose line runs round its
/// corners, in layers of its own, its label lies over them. With `T` the
/// label's colour, `F` the tab's fill and `U` what lies under the tab, the
/// label's darkest pixel stands `c (F - T)` from the fill at the whole
/// opacity; at half, laid over the half-faded fill, `c (F + U - 2T) / 4`
/// from it, about half as far for a dark label on a light tab; under the
/// fill, a quarter as far (`c (U - T) / 4`). The test takes 0.4.
#[test]
fn a_fading_selected_tab_keeps_its_label_over_it() -> TestResult {
    let r = kde();
    let (mut window, _) = three(&r, 1)?;
    let (_, tabs) = nodes(&window);
    let tab = *tabs.get(1).ok_or("no selected tab")?;
    // Clear of the neighbours, which lie under the tab's sides (and show
    // through it at half), and of the indicator along its top.
    let contrast = |window: &Window<'_>, shot: &[u8]| -> Result<u32, String> {
        let sum = |x: f32, y: f32| -> Result<u32, String> {
            let pixel = px(window, shot, x, y).ok_or("no pixel")?;
            Ok(pixel.iter().map(|c| u32::from(*c)).sum())
        };
        let fill = sum(tab.x + 8.0, tab.center_y())?;
        let mut most = 0;
        for x in (tab.x + 8.0) as u32..(tab.x + tab.width - 8.0) as u32 {
            for y in (tab.y + 4.0) as u32..(tab.y + tab.height - 4.0) as u32 {
                most = most.max(fill.saturating_sub(sum(x as f32, y as f32)?));
            }
        }
        Ok(most)
    };
    let whole = window.shot(1.0);
    let whole = contrast(&window, &whole)?;
    let half = crate::opacity::with_opacity(0.5, || window.shot(1.0));
    // The tab took the layered path: it draws its line (its left side
    // stands off its inside), and the band along its open side, its last
    // row, is the inside's fill within a step, where one quad with the open
    // band laid over in the fill would leave a quarter of the line under it.
    let at = |x: f32, y: f32| px(&window, &half, x, y).ok_or("no pixel");
    let inside = at(tab.x + 20.0, tab.y + tab.height - 2.0)?;
    let band = at(tab.x + 20.0, tab.y + tab.height - 1.0)?;
    let side = at(tab.x, tab.center_y())?;
    let middle = at(tab.x + 20.0, tab.center_y())?;
    assert!(
        side.iter().zip(middle).all(|(a, b)| a.abs_diff(b) > 5),
        "no line: the side {side:?}, the inside {middle:?}"
    );
    assert!(
        band.iter().zip(inside).all(|(a, b)| a.abs_diff(b) <= 1),
        "not in layers: the open band {band:?}, the inside {inside:?}"
    );
    let half = contrast(&window, &half)?;
    assert!(whole > 0, "no label");
    assert!(
        f64::from(half) >= 0.4 * f64::from(whole),
        "the label {half} from the fill at half, {whole} at the whole opacity"
    );
    Ok(())
}

/// While a dialog fades the whole bar, kde-breeze's tabs that are not open
/// draw no line, so none is drawn in layers of its own: no such layer can
/// lie over the open tab, whose sides lie over its neighbours'; the open
/// tab is drawn in layers in every state, light and dark, enabled and
/// disabled.
#[test]
fn only_the_open_tab_is_drawn_in_layers_while_kde_breeze_fades() -> TestResult {
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer>::new(
        iced_core::Font::DEFAULT,
        Pixels(16.0),
        Some("tiny-skia"),
    ))
    .ok_or("no renderer")?;
    let canvas = Rectangle::with_size(Size::new(80.0, 50.0));
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(60.0, 30.0));
    let mut checked = 0;
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let bar = TabBar::new(&r, LABELS.iter().map(|t| label(t)).collect(), 1, |_| ())?;
        for look in &bar.looks {
            for pointer in 0..POINTER.len() {
                for focus in 0..FOCUS.len() {
                    for open in [false, true] {
                        let Some(tab) =
                            index_of(open, pointer, focus).and_then(|at| look.tabs.get(at))
                        else {
                            continue;
                        };
                        renderer.reset(canvas);
                        let layered = crate::opacity::with_opacity(0.5, || {
                            paint_part_layered(&mut renderer, bounds, &tab.look, canvas)
                        });
                        assert_eq!(layered, open, "pointer {pointer}, focus {focus}");
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 0, "no tab look");
    Ok(())
}

/// A theme that fades a tab's fill and line as it is chosen and as it stops
/// being (kde-breeze states no such fade: a chosen tab changes at once,
/// K57), halfway through a change of the open tab from the first to the
/// second while a dialog fades the whole bar, at scales 1 and 1.25: the
/// first tab, going off, has an unselected tab's square corners, so its
/// half line is not drawn in layers; the second, coming on, is drawn in
/// layers, after the first as the bar draws the open tab, covers nothing
/// of the first outside its own box, and the band along its open side is
/// its half-way fill alone at half over the ground, within a step.
#[test]
fn a_tab_half_chosen_while_the_bar_fades_covers_nothing_beside_it() -> TestResult {
    let fade = "[[widgets.tab.rules]]\ntab.fades = [{ flags = [\"selected\"], unless = [], \
                properties = [\"fill\", \"stroke\"], drawn = \"both\", transition = { \
                duration_ms = 100, delay_ms = 0, timing = \"linear\" } }]";
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(native_theme::ThemePatch::from_toml(fade)?)
        .resolve(&ThemeContext::light().with_motion(MotionPreference::Full));
    let bar = TabBar::new(&r, LABELS.iter().map(|t| label(t)).collect(), 1, |_| ())?;
    let look = bar.look();
    let part = look.fades.as_ref().ok_or("no fades")?;
    let tab = |selected: bool| {
        index_of(selected, 0, 0)
            .and_then(|at| look.tabs.get(at))
            .ok_or("no tab look")
    };
    let (off, on) = (tab(false)?, tab(true)?);
    // The first tab chosen, then the second; the frame halfway.
    let (none, chosen) = (WidgetState::NONE, WidgetState::SELECTED);
    let start = iced_core::time::Instant::now();
    let ms = iced_core::time::Duration::from_millis;
    let mut fades = [Fades::default(), Fades::default()];
    let _ = frame_parts(&mut fades, &part.runs, &[chosen, none], start);
    let _ = frame_parts(&mut fades, &part.runs, &[none, chosen], start + ms(1000));
    let running = frame_parts(&mut fades, &part.runs, &[none, chosen], start + ms(1050));
    assert!(running, "no fade halfway");
    let [going, coming] = &fades;
    let going = part.look(going, none, &off.look);
    let coming = part.look(coming, chosen, &on.look);
    assert_ne!(
        going.line_sides(),
        [0.0; 4],
        "the tab going off has no line"
    );
    assert_ne!(coming, on.look, "the tab coming on is at its end");
    let fill = coming.fill().ok_or("no fill")?;
    let want = [fill.r, fill.g, fill.b].map(|c| 255.0 * c);
    // The first runs on under the second's round corner, as the bar lays it.
    let [corner, ..] = on.look.radii();
    let first = Rectangle::new(Point::new(10.0, 10.0), Size::new(40.0 + corner, 30.0));
    let second = Rectangle::new(Point::new(50.0, 10.0), Size::new(40.0, 30.0));
    let canvas = Rectangle::with_size(Size::new(100.0, 50.0));
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer>::new(
        iced_core::Font::DEFAULT,
        Pixels(16.0),
        Some("tiny-skia"),
    ))
    .ok_or("no renderer")?;
    for scale in [1.0, 1.25] {
        let (wide, high) = ((100.0 * scale) as usize, (50.0 * scale) as usize);
        let mut shot = |second_too: bool| {
            renderer.reset(canvas);
            let layered = crate::scale::with_scale(Some(scale), || {
                crate::opacity::with_opacity(0.5, || {
                    let first = paint_part_layered(&mut renderer, first, &going, canvas);
                    let second =
                        second_too && paint_part_layered(&mut renderer, second, &coming, canvas);
                    (first, second)
                })
            });
            let size = Size::new(wide as u32, high as u32);
            (layered, renderer.screenshot(size, scale, Color::WHITE))
        };
        let ((_, alone), ((first_layered, second_layered), both)) = (shot(false), shot(true));
        assert!(!first_layered, "{scale}: the tab going off drawn in layers");
        assert!(
            second_layered,
            "{scale}: the tab coming on not drawn in layers"
        );
        let pixel = |rgba: &[u8], x: usize, y: usize| {
            rgba.get((y * wide + x) * 4..(y * wide + x) * 4 + 3)
                .map(<[u8]>::to_vec)
        };
        let outside = |at: f32, scale: f32| (at * scale).floor() as usize;
        let past = |at: f32, scale: f32| (at * scale).ceil() as usize;
        let mut covered = Vec::new();
        for (x, y) in (0..wide).flat_map(|x| (0..high).map(move |y| (x, y))) {
            let beside = x < outside(50.0, scale)
                || x >= past(90.0, scale)
                || y < outside(10.0, scale)
                || y >= past(40.0, scale);
            if beside && pixel(&alone, x, y) != pixel(&both, x, y) {
                covered.push((x, y));
            }
        }
        assert!(
            covered.is_empty(),
            "{scale}: covered beside it: {covered:?}"
        );
        // The band along the open side, clear of the line on the sides,
        // over what lies under it: the first tab where it runs on under the
        // second, else the ground.
        let mut wrong = Vec::new();
        for x in past(51.0, scale)..outside(89.0, scale) {
            for y in outside(39.0, scale)..outside(40.0, scale) {
                let (under, got) = (pixel(&alone, x, y), pixel(&both, x, y));
                let off = under.as_ref().zip(got.as_ref()).is_none_or(|(under, got)| {
                    got.iter().zip(under).zip(want).any(|((got, under), want)| {
                        let under = f32::from(*under);
                        let want = under + (want - under) * 0.5;
                        (f32::from(*got) - want).abs() > 1.0
                    })
                });
                if off {
                    wrong.push(((x, y), under, got));
                }
            }
        }
        assert!(wrong.is_empty(), "{scale}: not {want:?} over: {wrong:?}");
    }
    Ok(())
}

/// adwaita's bar states `tab.layout` `GtkNotebook`, under which a bar of
/// `count` tabs labelled "Tab", `width` wide, the first open.
fn notebook(
    rtl: bool,
    count: usize,
    width: f32,
) -> Result<(ResolvedTheme, Window<'static>), Box<dyn std::error::Error>> {
    let context = if rtl {
        ThemeContext::light().with_direction(native_theme::Direction::Rtl)
    } else {
        ThemeContext::light()
    };
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&context);
    assert_eq!(r.tab.layout, Some(native_theme::TabLayout::GtkNotebook));
    let labels = (0..count).map(|_| label("Tab")).collect();
    let (window, _) = bar_of(&r, labels, 0, Length::Fixed(width), None)?;
    Ok((r, window))
}

/// GN-77: tabs that do not fit GTK's notebook take one scroll button at
/// each end, `tab.scroll_button(NONE).min_size[0]` wide and the bar's full
/// height, the bar's padding not laid at either; between them only whole
/// tabs, widened to fill the room, the first and the last running 1 under
/// the buttons. kde-breeze, whose bar is Qt's, lays none.
#[test]
fn the_notebook_lays_a_scroll_button_at_each_end() -> TestResult {
    let (r, window) = notebook(false, 12, 300.0)?;
    let button = r.tab.scroll_button(WidgetState::NONE).min_size[0].ok_or("no button width")?;
    let (bar, tabs) = nodes(&window);
    let [back, forward] = bar_state(&window)
        .and_then(|state| state.buttons)
        .ok_or("no scroll buttons")?;
    assert_eq!(
        (back.x, back.y, back.width, back.height),
        (0.0, 0.0, button, bar.height),
        "the button back"
    );
    assert_eq!(forward.x + forward.width, bar.width, "the button forward");
    assert_eq!(forward.width, button);
    let first = *tabs.first().ok_or("no tab")?;
    assert_eq!(
        first.x,
        bar.x + button - 1.0,
        "the first tab 1 under the button"
    );
    let end = bar.x + bar.width - button + 1.0;
    let shown: Vec<Rectangle> = tabs
        .iter()
        .take(12)
        .copied()
        .filter(|tab| tab.x + tab.width <= end + 0.01)
        .collect();
    let last = *shown.last().ok_or("no tab shown")?;
    assert!(
        (last.x + last.width - end).abs() < 0.01,
        "the last tab shown ends at {}, not 1 under the button at {end}",
        last.x + last.width
    );
    let natural = tabs.get(11).ok_or("no tab 11")?.width;
    assert!(shown.len() < 12, "every tab fits");
    assert!(
        shown.iter().all(|tab| tab.width >= natural),
        "a shown tab narrower than its own width: {shown:?}"
    );
    let hidden = *tabs.get(shown.len()).ok_or("no tab past the strip")?;
    assert!(hidden.x >= end, "a tab past the strip shows in part");
    assert!(tab_bar_look(&kde(), true)?.notebook.is_none());
    Ok(())
}

/// The notebook's two scroll buttons in window coordinates, back first.
fn notebook_buttons(window: &Window<'_>) -> Result<[Rectangle; 2], String> {
    let (bar, _) = nodes(window);
    let buttons = bar_state(window)
        .and_then(|state| state.buttons)
        .ok_or("no scroll buttons")?;
    Ok(buttons.map(|button| Rectangle {
        x: button.x + bar.x,
        y: button.y + bar.y,
        ..button
    }))
}

/// The darkest pixel of `shot` in the arrow's box, `tab.scroll_arrow`'s
/// size square at the middle of the button `button` (the tab that runs 1
/// under the button, and its indicator, left out).
fn darkest(window: &Window<'_>, shot: &[u8], button: Rectangle) -> Option<[u8; 3]> {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let size = r.tab.scroll_arrow(WidgetState::NONE).size;
    let middle = button.center();
    let bounds = Rectangle::new(
        Point::new(middle.x - size / 2.0, middle.y - size / 2.0),
        Size::new(size, size),
    );
    let mut found: Option<[u8; 3]> = None;
    for y in (bounds.y as u32)..((bounds.y + bounds.height) as u32) {
        for x in (bounds.x as u32)..((bounds.x + bounds.width) as u32) {
            let Some(pixel) = window.pixel(shot, 1.0, x, y) else {
                continue;
            };
            let sum = |p: [u8; 3]| p.iter().map(|&c| u32::from(c)).sum::<u32>();
            if found.is_none_or(|best| sum(pixel) < sum(best)) {
                found = Some(pixel);
            }
        }
    }
    found
}

/// GN-77's scroll buttons by state, adwaita's notebook at its first tab: the
/// button back, which chooses no tab there (GN-81a), is disabled, no fill
/// under the pointer, its arrow the window text at 0.3; the one forward
/// takes `tab.scroll_button(HOVER)`'s fill hovered and `PRESSED`'s held,
/// over its whole box to its square corner, its arrow the window text at
/// full opacity in every state.
#[test]
fn the_notebooks_buttons_take_their_states() -> TestResult {
    let (r, mut window) = notebook(false, 12, 300.0)?;
    let ground = over(
        Color::WHITE,
        crate::fill_of(&r.tab.bar(WidgetState::NONE), "fill")?.ok_or("no bar fill")?,
    );
    let fill_in = |state: WidgetState| -> Result<Color, String> {
        let fill = crate::fill_of(&r.tab.scroll_button(state), "fill")
            .map_err(|e| format!("{e:?}"))?
            .ok_or("no button fill")?;
        Ok(over(ground, fill))
    };
    let arrow = |state: WidgetState| {
        let style = r.tab.scroll_arrow(state);
        let color = crate::to_color(style.color);
        over(ground, color.scale_alpha(style.opacity))
    };
    let [back, forward] = notebook_buttons(&window)?;
    let corner = |button: Rectangle| Point::new(button.x, button.y);
    let at = |point: Point| mouse::Cursor::Available(Point::new(point.x + 0.5, point.y + 0.5));
    let shot = shot_at(&mut window, at(corner(back)));
    assert!(
        near(px(&window, &shot, back.x, back.y), ground, 2.0),
        "the button back at the strip's start takes no hover: {:?}",
        px(&window, &shot, back.x, back.y)
    );
    let ink = darkest(&window, &shot, back).ok_or("no arrow back")?;
    assert!(
        near(Some(ink), arrow(WidgetState::DISABLED), 4.0),
        "the arrow back at 0.3: {ink:?}"
    );
    let shot = shot_at(&mut window, at(corner(forward)));
    assert!(
        near(
            px(&window, &shot, forward.x, forward.y),
            fill_in(WidgetState::HOVER)?,
            2.0
        ),
        "the button forward hovered, to its corner: {:?}",
        px(&window, &shot, forward.x, forward.y)
    );
    let ink = darkest(&window, &shot, forward).ok_or("no arrow forward")?;
    let hovered = over(fill_in(WidgetState::HOVER)?, {
        let style = r.tab.scroll_arrow(WidgetState::HOVER);
        crate::to_color(style.color).scale_alpha(style.opacity)
    });
    assert!(near(Some(ink), hovered, 4.0), "the arrow forward: {ink:?}");
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(corner(forward)),
    );
    let shot = shot_at(&mut window, at(corner(forward)));
    assert!(
        near(
            px(&window, &shot, forward.x, forward.y),
            fill_in(WidgetState::PRESSED | WidgetState::HOVER)?,
            2.0
        ),
        "the button forward held: {:?}",
        px(&window, &shot, forward.x, forward.y)
    );
    // The release over it ends the press: hovered again, not held.
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        at(corner(forward)),
    );
    let shot = shot_at(&mut window, at(corner(forward)));
    assert!(
        near(
            px(&window, &shot, forward.x, forward.y),
            fill_in(WidgetState::HOVER)?,
            2.0
        ),
        "the button forward let go: {:?}",
        px(&window, &shot, forward.x, forward.y)
    );
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(
        near(px(&window, &shot, back.x + 1.0, back.y + 1.0), ground, 2.0),
        "no fill at rest"
    );
    Ok(())
}

/// A tab chosen past the notebook's strip is brought into view between the
/// scroll buttons, whole: the bar built again with its last tab open.
#[test]
fn a_tab_chosen_past_the_notebooks_strip_comes_into_view() -> TestResult {
    let (r, mut window) = notebook(false, 12, 300.0)?;
    let (_, tabs) = nodes(&window);
    let [_, forward] = notebook_buttons(&window)?;
    let last = *tabs.get(11).ok_or("no tab 11")?;
    assert!(last.x >= forward.x, "the last tab starts out of view");
    let labels = (0..12).map(|_| label("Tab")).collect();
    let [left, right] = arrows();
    let bar = TabBar::new(&r, labels, 11, |_| {})?
        .width(Length::Fixed(300.0))
        .id(widget::Id::new(ID))
        .scroll_arrows(left, right);
    window.rebuild(framed(bar, None));
    let _ = window.redraw_at(iced_core::time::Instant::now());
    window.relayout();
    let (_, tabs) = nodes(&window);
    let [back, forward] = notebook_buttons(&window)?;
    let last = *tabs.get(11).ok_or("no tab 11")?;
    assert!(
        last.x >= back.x + back.width - 1.0 - 0.01 && last.x + last.width <= forward.x + 1.0 + 0.01,
        "the chosen tab at {last:?}, between {back:?} and {forward:?}"
    );
    // At the last tab (GN-81a): the button forward disabled, no fill under
    // the pointer, its arrow at `scroll_arrow(DISABLED)`'s opacity.
    let ground = over(
        Color::WHITE,
        crate::fill_of(&r.tab.bar(WidgetState::NONE), "fill")?.ok_or("no bar fill")?,
    );
    let corner = mouse::Cursor::Available(Point::new(forward.x + 0.5, forward.y + 0.5));
    let shot = shot_at(&mut window, corner);
    assert!(
        near(px(&window, &shot, forward.x, forward.y), ground, 2.0),
        "the button forward at the strip's end takes no hover: {:?}",
        px(&window, &shot, forward.x, forward.y)
    );
    let style = r.tab.scroll_arrow(WidgetState::DISABLED);
    let faint = over(
        ground,
        crate::to_color(style.color).scale_alpha(style.opacity),
    );
    let ink = darkest(&window, &shot, forward).ok_or("no arrow forward")?;
    assert!(
        near(Some(ink), faint, 4.0),
        "the arrow forward at 0.3: {ink:?}"
    );
    Ok(())
}

/// GN-77: a notebook whose tabs fit lays no scroll button, and its tabs
/// keep their own widths.
#[test]
fn a_notebook_whose_tabs_fit_lays_no_scroll_button() -> TestResult {
    let (_, window) = notebook(false, 3, 400.0)?;
    let state = bar_state(&window).ok_or("no state")?;
    assert!(state.buttons.is_none(), "buttons: {:?}", state.buttons);
    let (_, tabs) = nodes(&window);
    let widths: Vec<f32> = tabs.iter().take(3).map(|tab| tab.width).collect();
    assert!(
        widths
            .windows(2)
            .all(|pair| matches!(pair, [a, b] if a == b)),
        "three like tabs, one width: {widths:?}"
    );
    Ok(())
}

/// Whether the arrow in `button` points left: of its ink (the pixels of
/// the arrow's square darker than halfway from the ground to the darkest),
/// the middle rows lie further left on average than the top and the bottom
/// row, a chevron's and a triangle's alike.
fn arrow_points_left(window: &Window<'_>, shot: &[u8], button: Rectangle) -> Result<bool, String> {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let size = r.tab.scroll_arrow(WidgetState::NONE).size;
    let middle = button.center();
    let (x0, y0) = (
        (middle.x - size / 2.0) as u32,
        (middle.y - size / 2.0) as u32,
    );
    let sum = |p: [u8; 3]| p.iter().map(|&c| u32::from(c)).sum::<u32>();
    let ground = window
        .pixel(shot, 1.0, button.x as u32 + 1, button.y as u32 + 1)
        .map(sum)
        .ok_or("no ground")?;
    let darkest = darkest(window, shot, button).map(sum).ok_or("no ink")?;
    let line = (ground + darkest) / 2;
    let mut ink = Vec::new();
    for y in y0..y0 + size as u32 {
        for x in x0..x0 + size as u32 {
            if window.pixel(shot, 1.0, x, y).is_some_and(|p| sum(p) < line) {
                ink.push((x, y));
            }
        }
    }
    let (Some(top), Some(bottom)) = (
        ink.iter().map(|&(_, y)| y).min(),
        ink.iter().map(|&(_, y)| y).max(),
    ) else {
        return Err("no ink".into());
    };
    let mean_x = |rows: &[u32]| {
        let xs: Vec<f32> = (ink.iter())
            .filter(|(_, y)| rows.contains(y))
            .map(|&(x, _)| x as f32)
            .collect();
        (!xs.is_empty()).then(|| xs.iter().sum::<f32>() / xs.len() as f32)
    };
    let middle = (top + bottom) / 2;
    let (Some(apex), Some(ends)) = (
        mean_x(&[middle, (top + bottom).div_ceil(2)]),
        mean_x(&[top, bottom]),
    ) else {
        return Err(format!("no ink at the middle or the ends: {ink:?}"));
    };
    if apex == ends {
        return Err(format!("no apex: {ink:?}"));
    }
    Ok(apex < ends)
}

/// The rulings of 2026-12-26, R-1: the scroll buttons' arrows are the icons
/// the caller gives (the chosen set's `NavBack` and `NavForward`), not
/// iced's glyphs; with none given, each button is its fill alone, no pixel
/// of the arrow's square off the ground.
#[test]
fn a_notebook_given_no_arrow_icons_draws_no_arrow() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let labels = (0..12).map(|_| label("Tab")).collect();
    let bar = TabBar::new(&r, labels, 3, |_| {})?
        .width(Length::Fixed(300.0))
        .id(widget::Id::new(ID));
    let mut window = Window::new(framed(bar, None), SIZE)?;
    let ground = over(
        Color::WHITE,
        crate::fill_of(&r.tab.bar(WidgetState::NONE), "fill")?.ok_or("no bar fill")?,
    );
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    for button in notebook_buttons(&window)? {
        let ink = darkest(&window, &shot, button).ok_or("no pixel")?;
        assert!(near(Some(ink), ground, 2.0), "{button:?}: {ink:?}");
    }
    Ok(())
}

/// GN-77: each scroll button's arrow points to its own end, from left to
/// right the one back left and the one forward right, from right to left
/// the other way round: the icon pointing left on the button at the left
/// end, the one pointing right on the button at the right end.
#[test]
fn each_notebook_arrow_points_to_its_own_end() -> TestResult {
    for rtl in [false, true] {
        let (_, mut window) = notebook(rtl, 12, 300.0)?;
        let [back, forward] = notebook_buttons(&window)?;
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        assert_eq!(
            arrow_points_left(&window, &shot, back)?,
            !rtl,
            "rtl {rtl}: the arrow back"
        );
        assert_eq!(
            arrow_points_left(&window, &shot, forward)?,
            rtl,
            "rtl {rtl}: the arrow forward"
        );
    }
    Ok(())
}

/// A release another widget takes ends the scroll button's press too
/// (review 56's S4): pressed, the pointer moves onto the trailing element,
/// which takes the release; back over the button it is hovered, not held.
#[test]
fn a_release_another_widget_takes_ends_the_scroll_buttons_press() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let labels = (0..12).map(|_| label("Tab")).collect();
    let taker =
        iced_widget::container(El::new(crate::widgets::slider::tests::TakesReleases)).width(40.0);
    let bar = TabBar::new(&r, labels, 0, |_| {})?
        .width(Length::Fixed(340.0))
        .trailing(taker)
        .id(widget::Id::new(ID));
    let mut window = Window::new(framed(bar, None), SIZE)?;
    let ground = over(
        Color::WHITE,
        crate::fill_of(&r.tab.bar(WidgetState::NONE), "fill")?.ok_or("no bar fill")?,
    );
    let hover = over(
        ground,
        crate::fill_of(&r.tab.scroll_button(WidgetState::HOVER), "fill")?.ok_or("no hover fill")?,
    );
    let [_, forward] = notebook_buttons(&window)?;
    let (bar_box, _) = nodes(&window);
    let on = mouse::Cursor::Available(Point::new(forward.x + 1.5, forward.y + 1.5));
    let trailing = mouse::Cursor::Available(Point::new(
        bar_box.x + bar_box.width - 20.0,
        bar_box.y + bar_box.height / 2.0,
    ));
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        on,
    );
    let (taken, _) = send_told(
        &mut window,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        trailing,
    );
    assert!(taken, "the trailing element takes the release");
    assert_eq!(bar_state(&window).and_then(|state| state.scrolling), None);
    let shot = shot_at(&mut window, on);
    assert!(
        near(
            px(&window, &shot, forward.x + 1.0, forward.y + 1.0),
            hover,
            2.0
        ),
        "back over the button: {:?}",
        px(&window, &shot, forward.x + 1.0, forward.y + 1.0)
    );
    Ok(())
}

/// GTK's scroll buttons take presses alone: no row says they take the
/// focus, so the notebook's bar with its buttons laid is one Tab stop, as a
/// bar without them (a guard: the buttons are drawn by the bar, no widgets
/// of their own).
#[test]
fn a_notebook_with_its_scroll_buttons_is_one_tab_stop() -> TestResult {
    struct Count(usize);
    impl widget::Operation for Count {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn widget::Operation)) {
            operate(self);
        }
        fn focusable(
            &mut self,
            _id: Option<&widget::Id>,
            _bounds: Rectangle,
            _state: &mut dyn widget::operation::Focusable,
        ) {
            self.0 = self.0.saturating_add(1);
        }
    }
    let (_, mut window) = notebook(false, 12, 300.0)?;
    notebook_buttons(&window)?;
    let mut count = Count(0);
    window.operate(&mut count);
    assert_eq!(count.0, 1);
    Ok(())
}

/// GN-77, from right to left: the button back stands at the bar's right
/// end, the one forward at its left, the first tab 1 under the right one.
#[test]
fn the_notebooks_buttons_from_right_to_left() -> TestResult {
    let (r, window) = notebook(true, 12, 300.0)?;
    let button = r.tab.scroll_button(WidgetState::NONE).min_size[0].ok_or("no button width")?;
    let (bar, tabs) = nodes(&window);
    let [back, forward] = bar_state(&window)
        .and_then(|state| state.buttons)
        .ok_or("no scroll buttons")?;
    assert_eq!(
        back.x + back.width,
        bar.width,
        "the button back at the right"
    );
    assert_eq!(forward.x, 0.0, "the button forward at the left");
    let first = *tabs.first().ok_or("no tab")?;
    assert_eq!(
        first.x + first.width,
        bar.x + bar.width - button + 1.0,
        "the first tab 1 under the button back"
    );
    Ok(())
}

/// adwaita, which states `tab.interaction` `GtkNotebook` (GN-81), from
/// right to left where `rtl`.
fn adwaita(rtl: bool) -> ResolvedTheme {
    let context = if rtl {
        ThemeContext::light().with_direction(native_theme::Direction::Rtl)
    } else {
        ThemeContext::light()
    };
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&context);
    assert_eq!(
        r.tab.interaction,
        Some(native_theme::TabInteraction::GtkNotebook)
    );
    r
}

/// adwaita's notebook of 12 tabs labelled "Tab", 300 wide, which does not
/// fit them, the one at `selected` open, each choice pushed to `chosen`.
fn notebook_bar(r: &ResolvedTheme, selected: usize, chosen: &Chosen) -> Mapped<El<'static>> {
    let push = Rc::clone(chosen);
    let labels = (0..12).map(|_| label("Tab")).collect();
    let bar = TabBar::new(r, labels, selected, move |i| {
        push.borrow_mut().push(i);
    })?
    .width(Length::Fixed(300.0))
    .id(widget::Id::new(ID));
    Ok(framed(bar, None))
}

/// A window of [`notebook_bar`].
fn notebook_window(
    r: &ResolvedTheme,
    selected: usize,
    chosen: &Chosen,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    Ok(Window::new(notebook_bar(r, selected, chosen)?, SIZE)?)
}

fn left_press() -> Event {
    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
}

fn left_release() -> Event {
    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
}

/// GN-81a: a left press on a scroll button of adwaita's notebook chooses
/// the next tab (the button at the trailing end) or the previous one, at
/// the press, never going round: at the first tab the button back chooses
/// none, at the last the one forward; every press, a disabled button's
/// too, gives the bar the focus, and no ring shows for it.
#[test]
fn a_press_on_a_notebook_arrow_steps_one_tab_and_never_goes_round() -> TestResult {
    let r = adwaita(false);
    for (selected, forward, want) in [
        (0, false, None),
        (0, true, Some(1)),
        (5, false, Some(4)),
        (5, true, Some(6)),
        (11, false, Some(10)),
        (11, true, None),
    ] {
        let what = format!("from {selected}, forward {forward}");
        let chosen = Chosen::default();
        let mut window = notebook_window(&r, selected, &chosen)?;
        let [back, ahead] = notebook_buttons(&window)?;
        let cursor = at(if forward { ahead } else { back }.center());
        assert!(!window.holds_focus(), "{what}: focused before the press");
        assert!(send(&mut window, left_press(), cursor), "{what}: not taken");
        assert_eq!(
            chosen.borrow().first().copied(),
            want,
            "{what}: at the press"
        );
        assert_eq!(chosen.borrow().len(), usize::from(want.is_some()), "{what}");
        assert!(window.holds_focus(), "{what}: the bar not focused");
        let _ = send(&mut window, left_release(), cursor);
        assert_eq!(
            chosen.borrow().len(),
            usize::from(want.is_some()),
            "{what}: the release chose"
        );
    }
    match tab_bar_look(&r, true)?.focus {
        TabFocus::Ring(pointer, _) => assert!(pointer.is_none(), "a ring for a press"),
        TabFocus::Underline(line) => assert!(line.keyboard_only, "a line for a press"),
        TabFocus::None => {}
    }
    Ok(())
}

/// Review 57's MINOR 5: under `tab.interaction` `GtkNotebook` the focus a
/// press gives shows nothing (GN-81a). kde-breeze, whose bar shows a
/// pointer's focus, with the interaction set to GTK's notebook: its focus
/// shows for a key's focus alone.
#[test]
fn under_the_notebook_interaction_a_pointers_focus_shows_nothing() -> TestResult {
    let pointer_shown = |focus: TabFocus| match focus {
        TabFocus::Ring(pointer, _) => pointer.is_some(),
        TabFocus::Underline(line) => !line.keyboard_only,
        TabFocus::None => false,
    };
    let mut r = kde();
    assert!(
        pointer_shown(tab_bar_look(&r, true)?.focus),
        "precondition: kde-breeze's bar shows a pointer's focus"
    );
    r.tab.interaction = Some(native_theme::TabInteraction::GtkNotebook);
    let focus = tab_bar_look(&r, true)?.focus;
    assert!(!pointer_shown(focus), "{focus:?}");
    assert!(
        !matches!(focus, TabFocus::None),
        "the key's focus kept: {focus:?}"
    );
    Ok(())
}

/// GN-81a and GN-81b: the scroll buttons are disabled at the first and the
/// last tab, not at the strip's ends: tab 1 open, its strip at its start,
/// the button back still chooses tab 0.
#[test]
fn the_notebooks_button_back_is_enabled_past_the_first_tab() -> TestResult {
    let r = adwaita(false);
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 1, &chosen)?;
    assert_eq!(bar_state(&window).map(|state| state.start), Some(0));
    let [back, _] = notebook_buttons(&window)?;
    let _ = send(&mut window, left_press(), at(back.center()));
    assert_eq!(*chosen.borrow(), vec![0]);
    Ok(())
}

/// GN-81a from right to left: the button forward, which stands at the
/// trailing end, the left, chooses the next tab, the one back the previous.
#[test]
fn a_press_on_a_right_to_left_notebook_arrow_steps_toward_its_end() -> TestResult {
    let r = adwaita(true);
    for (forward, want) in [(true, 6), (false, 4)] {
        let chosen = Chosen::default();
        let mut window = notebook_window(&r, 5, &chosen)?;
        let [back, ahead] = notebook_buttons(&window)?;
        assert!(ahead.x < back.x, "the button forward not at the left");
        let cursor = at(if forward { ahead } else { back }.center());
        let _ = send(&mut window, left_press(), cursor);
        assert_eq!(*chosen.borrow(), vec![want], "forward {forward}");
    }
    Ok(())
}

/// GN-81a: the button back is disabled at the first tab, not at the
/// strip's start: tab 1 open, the strip at its start, the button back is
/// drawn enabled, taking `tab.scroll_button(HOVER)`'s fill under the
/// pointer and its arrow at full opacity; tab 0 open, disabled.
#[test]
fn the_notebooks_button_back_is_drawn_enabled_past_the_first_tab() -> TestResult {
    let r = adwaita(false);
    let ground = over(
        Color::WHITE,
        crate::fill_of(&r.tab.bar(WidgetState::NONE), "fill")?.ok_or("no bar fill")?,
    );
    let hover = over(
        ground,
        crate::fill_of(&r.tab.scroll_button(WidgetState::HOVER), "fill")?.ok_or("no hover fill")?,
    );
    for (selected, enabled) in [(1, true), (0, false)] {
        let chosen = Chosen::default();
        let mut window = notebook_window(&r, selected, &chosen)?;
        assert_eq!(bar_state(&window).map(|state| state.start), Some(0));
        let [back, _] = notebook_buttons(&window)?;
        let shot = shot_at(&mut window, at(Point::new(back.x + 1.5, back.y + 1.5)));
        let want = if enabled { hover } else { ground };
        assert!(
            near(px(&window, &shot, back.x + 1.0, back.y + 1.0), want, 2.0),
            "tab {selected} open: {:?}",
            px(&window, &shot, back.x + 1.0, back.y + 1.0)
        );
    }
    Ok(())
}

/// GN-81 is read where the theme states `tab.interaction` `GtkNotebook`
/// alone: adwaita's notebook with no interaction stated lays its scroll
/// buttons (GN-77), and a press on one chooses no tab and gives no focus.
#[test]
fn a_notebook_without_its_interaction_steps_nothing_at_a_press() -> TestResult {
    let mut r = adwaita(false);
    r.tab.interaction = None;
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 5, &chosen)?;
    let [_, forward] = notebook_buttons(&window)?;
    let _ = send(&mut window, left_press(), at(forward.center()));
    assert!(chosen.borrow().is_empty(), "chose {:?}", chosen.borrow());
    assert!(!window.holds_focus(), "the bar took the focus");
    Ok(())
}

/// Review 57's MINOR 1 (review 56's MINOR 2): with no `tab.interaction`
/// stated, a press on the scroll button at the strip's end, which is
/// disabled, is not the bar's: it records no press and is left to what
/// lies round the bar.
#[test]
fn a_press_on_a_disabled_scroll_button_without_the_interaction_is_left_to_the_parent() -> TestResult
{
    let mut r = adwaita(false);
    r.tab.interaction = None;
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 0, &chosen)?;
    let [back, _] = notebook_buttons(&window)?;
    let (taken, _) = send_told(&mut window, left_press(), at(back.center()));
    assert!(!taken, "the bar took the press");
    assert_eq!(bar_state(&window).and_then(|state| state.scrolling), None);
    Ok(())
}

/// Review 57's MINOR 2: GN-81c's middle and right presses are read under
/// `tab.interaction` `GtkNotebook` alone: with no interaction stated, a
/// middle or a right press on a scroll button is not the bar's, chooses no
/// tab and gives no focus.
#[test]
fn a_middle_or_right_press_without_the_interaction_is_not_the_bars() -> TestResult {
    let mut r = adwaita(false);
    r.tab.interaction = None;
    for button in [mouse::Button::Middle, mouse::Button::Right] {
        let chosen = Chosen::default();
        let mut window = notebook_window(&r, 5, &chosen)?;
        let [_, forward] = notebook_buttons(&window)?;
        let (taken, _) = send_told(
            &mut window,
            Event::Mouse(mouse::Event::ButtonPressed(button)),
            at(forward.center()),
        );
        assert!(!taken, "{button:?}: the bar took the press");
        assert!(
            chosen.borrow().is_empty(),
            "{button:?}: chose {:?}",
            chosen.borrow()
        );
        assert!(!window.holds_focus(), "{button:?}: the bar took the focus");
    }
    Ok(())
}

/// A held scroll button lets go where the window loses the focus (iced w3
/// review, MINOR 4): no press held, no repeat due.
#[test]
fn a_held_notebook_arrow_lets_go_at_unfocus() -> TestResult {
    held_notebook_arrow_lets_go(true)
}

/// A held scroll button lets go where the buttons go, the tabs fitting
/// again (iced w3 review, MINOR 5): no press held, no repeat due.
#[test]
fn a_held_notebook_arrow_lets_go_when_the_buttons_go() -> TestResult {
    held_notebook_arrow_lets_go(false)
}

/// Holds adwaita's notebook's button forward, then unfocuses the window
/// (`unfocus`) or builds the bar again with three tabs, which fit: the
/// press must be let go.
fn held_notebook_arrow_lets_go(unfocus: bool) -> TestResult {
    let r = adwaita(false);
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 5, &chosen)?;
    let [_, forward] = notebook_buttons(&window)?;
    let cursor = at(forward.center());
    let _ = send(&mut window, left_press(), cursor);
    let held = bar_state(&window).map(|state| (state.scrolling, state.due.is_some()));
    assert_eq!(held, Some((Some(true), true)), "not held");
    if unfocus {
        let _ = send(
            &mut window,
            Event::Window(iced_core::window::Event::Unfocused),
            cursor,
        );
    } else {
        let labels = (0..3).map(|_| label("Tab")).collect();
        let bar = TabBar::new(&r, labels, 1, |_| {})?
            .width(Length::Fixed(300.0))
            .id(widget::Id::new(ID));
        window.rebuild(framed(bar, None));
        window.relayout();
        let _ = window.frame(Instant::now(), cursor);
    }
    let held = bar_state(&window).map(|state| (state.scrolling, state.due.is_some()));
    assert_eq!(held, Some((None, false)), "still held");
    Ok(())
}

/// A middle or a right press on a scroll button leaves no ring, also on a
/// bar a key focused (GN-81c: after a press no focus ring is shown).
#[test]
fn a_middle_or_right_press_on_a_notebook_arrow_leaves_no_ring() -> TestResult {
    let r = adwaita(false);
    for button in [mouse::Button::Middle, mouse::Button::Right] {
        let chosen = Chosen::default();
        let mut window = notebook_window(&r, 5, &chosen)?;
        focus_by_key(&mut window);
        let focus = bar_state(&window).map(|state| state.focus);
        assert_eq!(
            focus.map(|focus| (focus.field, focus.by_key)),
            Some((true, true))
        );
        let [_, forward] = notebook_buttons(&window)?;
        let _ = send(
            &mut window,
            Event::Mouse(mouse::Event::ButtonPressed(button)),
            at(forward.center()),
        );
        let focus = bar_state(&window).map(|state| state.focus);
        assert_eq!(
            focus.map(|focus| (focus.field, focus.by_key)),
            Some((true, false)),
            "{button:?}: the focus by a key kept"
        );
    }
    Ok(())
}

/// GN-82 (gnome-black-box.md): adwaita's held scroll
/// button with the pointer moved off it, onto a tab: the repeat goes on
/// unchanged (GN-82a), the button keeps its pressed fill (GN-82b), and the
/// release there steps no tab and ends the repeat (GN-82c).
#[test]
fn a_held_notebook_arrow_off_its_button_repeats_pressed_and_its_release_steps_none() -> TestResult {
    let r = adwaita(false);
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 5, &chosen)?;
    let [_, forward] = notebook_buttons(&window)?;
    let _ = send(&mut window, left_press(), at(forward.center()));
    assert_eq!(*chosen.borrow(), vec![6], "the step at the press");
    let due = bar_state(&window)
        .and_then(|state| state.due)
        .ok_or("no repeat due")?;
    let off = at(Point::new(forward.x - 40.0, forward.center_y()));
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(forward.x - 40.0, forward.center_y()),
        }),
        off,
    );
    window.rebuild(notebook_bar(&r, 6, &chosen)?);
    let _ = window.frame(due, off);
    assert_eq!(*chosen.borrow(), vec![6, 7], "the repeat off the button");
    window.rebuild(notebook_bar(&r, 7, &chosen)?);
    let _ = window.frame(due + Duration::from_millis(1), off);
    let [_, forward] = notebook_buttons(&window)?;
    let ground = over(
        Color::WHITE,
        crate::fill_of(&r.tab.bar(WidgetState::NONE), "fill")?.ok_or("no bar fill")?,
    );
    let pressed = over(
        ground,
        crate::fill_of(
            &r.tab
                .scroll_button(WidgetState::PRESSED | WidgetState::HOVER),
            "fill",
        )?
        .ok_or("no pressed fill")?,
    );
    // Two in from its leading side, past the tab that runs 1 under it,
    // hovered under the pointer.
    let shot = shot_at(&mut window, off);
    let inside = px(&window, &shot, forward.x + 2.0, forward.y);
    assert!(
        near(inside, pressed, 2.0),
        "the held button off it: {inside:?}, not {pressed:?} (the ground {ground:?})"
    );
    let _ = send(&mut window, left_release(), off);
    let _ = window.frame(due + Duration::from_secs(2), off);
    assert_eq!(
        *chosen.borrow(),
        vec![6, 7],
        "a step at or after the release"
    );
    Ok(())
}

/// GN-82b is read under `tab.interaction` `GtkNotebook` alone (review 58
/// S1): with no interaction stated, a held scroll button with the pointer
/// moved off it shows its fill at rest, not its pressed one.
#[test]
fn a_held_scroll_button_off_it_without_the_interaction_shows_its_rest_fill() -> TestResult {
    let mut r = adwaita(false);
    r.tab.interaction = None;
    let open = 5;
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, open, &chosen)?;
    let [_, forward] = notebook_buttons(&window)?;
    let _ = send(&mut window, left_press(), at(forward.center()));
    assert!(
        bar_state(&window)
            .and_then(|state| state.scrolling)
            .is_some(),
        "precondition: the press holds the button"
    );
    let position = Point::new(forward.x - 40.0, forward.center_y());
    let off = at(position);
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::CursorMoved { position }),
        off,
    );
    // The tab the press chose, else the one open before it.
    let shown = chosen.borrow().last().copied().unwrap_or(open);
    window.rebuild(notebook_bar(&r, shown, &chosen)?);
    assert!(
        bar_state(&window)
            .and_then(|state| state.scrolling)
            .is_some(),
        "precondition: the button still held after the move off it"
    );
    let [_, forward] = notebook_buttons(&window)?;
    let ground = over(
        Color::WHITE,
        crate::fill_of(&r.tab.bar(WidgetState::NONE), "fill")?.ok_or("no bar fill")?,
    );
    let rest = match crate::fill_of(&r.tab.scroll_button(WidgetState::NONE), "fill")? {
        Some(fill) => over(ground, fill),
        None => ground,
    };
    let shot = shot_at(&mut window, off);
    let inside = px(&window, &shot, forward.x + 2.0, forward.y);
    assert!(
        near(inside, rest, 2.0),
        "the held button off it: {inside:?}, not its rest fill {rest:?}"
    );
    Ok(())
}

/// GN-81b: held, the button forward chooses one more tab 500 ms after the
/// press and then one every 250 ms, each from the tab the application
/// opened last; the release stops it; at the last tab it stops.
#[test]
fn a_held_notebook_arrow_repeats_after_500_then_every_250_ms() -> TestResult {
    let r = adwaita(false);
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 0, &chosen)?;
    let [_, forward] = notebook_buttons(&window)?;
    let cursor = at(forward.center());
    let before = Instant::now();
    let _ = send(&mut window, left_press(), cursor);
    let after = Instant::now();
    assert_eq!(*chosen.borrow(), vec![1], "the first step at the press");
    let due = bar_state(&window)
        .and_then(|state| state.due)
        .ok_or("no repeat due")?;
    let first = Duration::from_millis(500);
    assert!(
        due >= before + first && due <= after + first,
        "the first repeat not 500 ms after the press"
    );
    window.rebuild(notebook_bar(&r, 1, &chosen)?);
    let _ = window.frame(due - Duration::from_millis(1), cursor);
    assert_eq!(*chosen.borrow(), vec![1], "a repeat before 500 ms");
    let _ = window.frame(due, cursor);
    assert_eq!(*chosen.borrow(), vec![1, 2], "the first repeat");
    window.rebuild(notebook_bar(&r, 2, &chosen)?);
    let _ = window.frame(due + Duration::from_millis(249), cursor);
    assert_eq!(
        *chosen.borrow(),
        vec![1, 2],
        "the next repeat before 250 ms"
    );
    let _ = window.frame(due + Duration::from_millis(250), cursor);
    assert_eq!(*chosen.borrow(), vec![1, 2, 3], "the next repeat");
    window.rebuild(notebook_bar(&r, 3, &chosen)?);
    let _ = send(&mut window, left_release(), cursor);
    let _ = window.frame(due + Duration::from_secs(2), cursor);
    assert_eq!(
        *chosen.borrow(),
        vec![1, 2, 3],
        "a repeat after the release"
    );

    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 10, &chosen)?;
    let [_, forward] = notebook_buttons(&window)?;
    let cursor = at(forward.center());
    let _ = send(&mut window, left_press(), cursor);
    assert_eq!(*chosen.borrow(), vec![11]);
    let due = bar_state(&window)
        .and_then(|state| state.due)
        .ok_or("no repeat due")?;
    window.rebuild(notebook_bar(&r, 11, &chosen)?);
    let _ = window.frame(due, cursor);
    assert_eq!(*chosen.borrow(), vec![11], "a repeat past the last tab");
    assert_eq!(bar_state(&window).and_then(|state| state.due), None);
    Ok(())
}

/// A release another widget took ends a held scroll button too: no step
/// when its repeat was due.
#[test]
fn a_held_notebook_arrow_released_where_another_widget_takes_it_stops() -> TestResult {
    let r = adwaita(false);
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 0, &chosen)?;
    let [_, forward] = notebook_buttons(&window)?;
    let cursor = at(forward.center());
    let _ = send(&mut window, left_press(), cursor);
    let due = bar_state(&window)
        .and_then(|state| state.due)
        .ok_or("no repeat due")?;
    window.rebuild(notebook_bar(&r, 1, &chosen)?);
    let mut messages: Vec<()> = Vec::new();
    let mut shell = Shell::new(&mut messages);
    shell.capture_event();
    window.element.as_widget_mut().update(
        &mut window.tree,
        &left_release(),
        Layout::new(&window.node),
        cursor,
        &window.renderer,
        &mut iced_core::clipboard::Null,
        &mut shell,
        &Rectangle::with_size(window.size),
    );
    assert_eq!(
        bar_state(&window).and_then(|state| state.scrolling),
        None,
        "still held"
    );
    let _ = window.frame(due, cursor);
    assert_eq!(*chosen.borrow(), vec![1], "a repeat after the release");
    Ok(())
}

/// GN-81c: a middle press on a scroll button of adwaita's notebook chooses
/// no tab and focuses the bar; a right press chooses the first tab on the
/// button back and the last one on the button forward, none on a disabled
/// button.
#[test]
fn a_middle_press_on_a_notebook_arrow_focuses_and_a_right_press_goes_to_an_end() -> TestResult {
    let r = adwaita(false);
    let pressed = |button| Event::Mouse(mouse::Event::ButtonPressed(button));
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 5, &chosen)?;
    let [back, forward] = notebook_buttons(&window)?;
    for button in [back, forward] {
        assert!(send(
            &mut window,
            pressed(mouse::Button::Middle),
            at(button.center())
        ));
    }
    assert!(chosen.borrow().is_empty(), "a middle press chose a tab");
    assert!(
        window.holds_focus(),
        "a middle press left the bar unfocused"
    );
    let _ = send(
        &mut window,
        pressed(mouse::Button::Right),
        at(forward.center()),
    );
    let _ = send(
        &mut window,
        pressed(mouse::Button::Right),
        at(back.center()),
    );
    assert_eq!(*chosen.borrow(), vec![11, 0]);
    for (selected, forward) in [(0, false), (11, true)] {
        let chosen = Chosen::default();
        let mut window = notebook_window(&r, selected, &chosen)?;
        let [back, ahead] = notebook_buttons(&window)?;
        let button = if forward { ahead } else { back };
        let _ = send(
            &mut window,
            pressed(mouse::Button::Right),
            at(button.center()),
        );
        assert!(
            chosen.borrow().is_empty(),
            "a right press on the disabled button from {selected}"
        );
    }
    Ok(())
}

/// GN-81e: with the focus, adwaita's notebook takes Left and Right and
/// Ctrl+Page Up and Ctrl+Page Down, each going round at the ends, Home and
/// End, Left and Right swapped from right to left; without the focus no
/// key. GN-81d: the wheel's lines choose no tab, move no strip and pass on.
#[test]
fn the_notebooks_keys_go_round_and_the_wheel_chooses_none() -> TestResult {
    let plain = |named| arrow(named, false);
    let ctrl = |named| {
        held_key(
            keyboard::Key::Named(named),
            None,
            false,
            keyboard::Modifiers::CTRL,
        )
    };
    let cases = [
        (
            false,
            0,
            plain(key::Named::ArrowLeft),
            Some(11),
            "Left at the first",
        ),
        (false, 0, plain(key::Named::ArrowRight), Some(1), "Right"),
        (
            false,
            11,
            plain(key::Named::ArrowRight),
            Some(0),
            "Right at the last",
        ),
        (false, 5, plain(key::Named::ArrowLeft), Some(4), "Left"),
        (
            false,
            0,
            ctrl(key::Named::PageUp),
            Some(11),
            "Ctrl+Page Up at the first",
        ),
        (
            false,
            11,
            ctrl(key::Named::PageDown),
            Some(0),
            "Ctrl+Page Down at the last",
        ),
        (
            false,
            5,
            ctrl(key::Named::PageDown),
            Some(6),
            "Ctrl+Page Down",
        ),
        (false, 5, plain(key::Named::Home), Some(0), "Home"),
        (false, 5, plain(key::Named::End), Some(11), "End"),
        (
            true,
            5,
            plain(key::Named::ArrowLeft),
            Some(6),
            "Left, right to left",
        ),
        (
            true,
            0,
            plain(key::Named::ArrowRight),
            Some(11),
            "Right at the first, right to left",
        ),
        (
            true,
            5,
            ctrl(key::Named::PageUp),
            Some(4),
            "Ctrl+Page Up, right to left",
        ),
    ];
    for (rtl, selected, event, want, what) in cases {
        let r = adwaita(rtl);
        let chosen = Chosen::default();
        let mut window = notebook_window(&r, selected, &chosen)?;
        focus_by_key(&mut window);
        let handled = window.event(event, mouse::Cursor::Unavailable);
        assert!(handled.captured, "{what}: not taken");
        assert_eq!(chosen.borrow().last().copied(), want, "{what}");
        assert_eq!(chosen.borrow().len(), 1, "{what}");
    }
    let r = adwaita(false);
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 5, &chosen)?;
    let handled = window.event(plain(key::Named::ArrowRight), mouse::Cursor::Unavailable);
    assert!(!handled.captured, "a key taken without the focus");
    let start = bar_state(&window).map(|state| state.start);
    let (_, tabs) = nodes(&window);
    let over = at(tabs.get(5).ok_or("no tab 5")?.center());
    for (x, y) in [(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)] {
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x, y },
        });
        assert!(
            !send(&mut window, wheel, over),
            "the wheel ({x}, {y}) taken"
        );
    }
    assert!(chosen.borrow().is_empty(), "the wheel chose a tab");
    assert_eq!(bar_state(&window).map(|state| state.start), start);
    Ok(())
}

/// The tabs adwaita's notebook in `window` shows whole between its scroll
/// buttons, the first and the last running 1 under them (GN-77).
fn notebook_shown(window: &Window<'_>) -> Result<Vec<usize>, String> {
    let [back, forward] = notebook_buttons(window)?;
    let (_, tabs) = nodes(window);
    Ok(tabs
        .iter()
        .take(12)
        .enumerate()
        .filter(|(_, tab)| {
            tab.x >= back.x + back.width - 1.0 - 0.01 && tab.x + tab.width <= forward.x + 1.0 + 0.01
        })
        .map(|(i, _)| i)
        .collect())
}

/// GN-81a, GN-81e: the notebook's strip moves only where the tab made
/// current was not shown, by whole tabs, as far as puts it at the end it
/// came in from; the first or the last tab shows the strip's first or last
/// tabs, each in the one layout that follows the choice.
#[test]
fn the_notebooks_strip_moves_only_for_a_hidden_tab() -> TestResult {
    let r = adwaita(false);
    let chosen = Chosen::default();
    let mut window = notebook_window(&r, 0, &chosen)?;
    let first = notebook_shown(&window)?;
    let k = first.len();
    assert!(
        (2..12).contains(&k) && first.first() == Some(&0),
        "shown at the start: {first:?}"
    );
    window.rebuild(notebook_bar(&r, k - 1, &chosen)?);
    assert_eq!(
        notebook_shown(&window)?,
        first,
        "a shown tab moved the strip"
    );
    window.rebuild(notebook_bar(&r, k, &chosen)?);
    let moved: Vec<usize> = (1..=k).collect();
    assert_eq!(notebook_shown(&window)?, moved, "the next hidden tab");
    window.rebuild(notebook_bar(&r, 1, &chosen)?);
    assert_eq!(
        notebook_shown(&window)?,
        moved,
        "a shown tab moved the strip"
    );
    window.rebuild(notebook_bar(&r, 0, &chosen)?);
    assert_eq!(notebook_shown(&window)?, first, "the tab hidden before");
    window.rebuild(notebook_bar(&r, 11, &chosen)?);
    let last: Vec<usize> = ((12 - k)..12).collect();
    assert_eq!(notebook_shown(&window)?, last, "the last tab");
    Ok(())
}
