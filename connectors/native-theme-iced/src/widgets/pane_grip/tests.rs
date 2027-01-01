use iced_widget::pane_grid::Content;
use native_theme::{Color, Corners, Paint, PartPatch, SplitterRule, ThemePatch};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

const SIZE: Size = Size::new(400.0, 300.0);
const LEEWAY: f32 = 6.0;
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
/// A point of the mark between the first pane and the two beside it, over
/// the first pane; its middle is the line's, (200, 150).
const SIDE: [u32; 2] = [197, 150];
/// A point of the mark between the second pane and the third under it, its
/// middle the line's, (301, 150).
const UNDER: [u32; 2] = [292, 150];

fn part(fill: Color) -> PartPatch {
    PartPatch::new()
        .fill(Paint::solid(fill))
        .min_size([Some(6.0), Some(20.0)])
        .corners(Corners::uniform(0.0))
}

/// kde-breeze with a line of 4 and a mark of 6 across and 20 along: red,
/// green under the pointer, blue while it is dragged, cyan in a grid that is
/// not resized.
fn theme() -> ResolvedTheme {
    let rule = |state, fill| {
        ThemePatch::new().splitter(SplitterRule::new().states(state).grip(part(fill)))
    };
    let mut r = kde();
    r.splitter.divider_width = 4.0;
    for (state, fill) in [
        (WidgetState::NONE, Color::rgb(1.0, 0.0, 0.0)),
        (WidgetState::HOVER, Color::rgb(0.0, 1.0, 0.0)),
        (WidgetState::PRESSED, Color::rgb(0.0, 0.0, 1.0)),
        (WidgetState::DISABLED, Color::rgb(0.0, 1.0, 1.0)),
    ] {
        r.apply_patch(&rule(state, fill));
    }
    r
}

/// A pane, and two beside it one over the other.
fn panes() -> Result<State<()>, &'static str> {
    let (mut state, first) = State::new(());
    let (second, _) = state
        .split(Axis::Vertical, first, ())
        .ok_or("no vertical split")?;
    state
        .split(Axis::Horizontal, second, ())
        .ok_or("no horizontal split")?;
    Ok(state)
}

fn grid(state: &State<()>, leeway: Option<f32>) -> PaneGrid<'_, (), Theme, iced::Renderer> {
    let grid = PaneGrid::new(state, |_, _, _| Content::new(iced_widget::Space::new()));
    match leeway {
        Some(leeway) => grid.on_resize(leeway, |_| ()),
        None => grid,
    }
}

fn shown(
    window: &mut Window<'_>,
    cursor: mouse::Cursor,
    points: [[u32; 2]; 2],
) -> [Option<[u8; 3]>; 2] {
    let shot = window.shot_under(1.0, cursor);
    points.map(|[x, y]| window.pixel(&shot, 1.0, x, y))
}

/// Each split has the mark in the middle of its line, its first size across
/// it: one on a split's own state alone, its neighbour at rest. Taken for a
/// width and a height the one under the second pane would be 6 wide.
#[test]
fn a_mark_stands_on_each_split_in_its_state() -> TestResult {
    let r = theme();
    let state = panes()?;
    let element: El<'_> = pane_grid_splits(&r, &state, Some(LEEWAY), grid(&state, Some(LEEWAY)))?;
    let mut window = Window::new(element, SIZE)?;
    let away = mouse::Cursor::Unavailable;
    let side = mouse::Cursor::Available(Point::new(196.0, 20.0));
    let under = mouse::Cursor::Available(Point::new(380.0, 150.0));
    let left = mouse::Button::Left;
    let both = [SIDE, UNDER];
    assert_eq!(shown(&mut window, away, both), [Some(RED); 2]);
    // Past the marks' ends, along the one and across the other.
    let ends = shown(&mut window, away, [[200, 161], [301, 154]]);
    assert!(!ends.contains(&Some(RED)), "{ends:?}");
    assert_eq!(shown(&mut window, side, both), [Some(GREEN), Some(RED)]);
    assert_eq!(shown(&mut window, under, both), [Some(RED), Some(GREEN)]);
    window.event(Event::Mouse(mouse::Event::ButtonPressed(left)), under);
    assert_eq!(shown(&mut window, under, both), [Some(RED), Some(BLUE)]);
    window.event(Event::Mouse(mouse::Event::ButtonReleased(left)), under);
    assert_eq!(shown(&mut window, under, both), [Some(RED), Some(GREEN)]);
    Ok(())
}

/// A grid that is not resized has the disabled mark, the pointer on it or
/// not, on the disabled handle's line, and one whose first pane is maximized
/// has none.
#[test]
fn a_grid_without_a_split_to_take_has_no_live_mark() -> TestResult {
    let mut r = theme();
    let line = PartPatch::new().fill(Paint::solid(Color::rgb(0.0, 1.0, 0.0)));
    let off = SplitterRule::new().states(WidgetState::DISABLED);
    r.apply_patch(&ThemePatch::new().splitter(off.handle(line)));
    let mut state = panes()?;
    let on = mouse::Cursor::Available(Point::new(200.0, 150.0));
    let element: El<'_> = pane_grid_splits(&r, &state, None, grid(&state, None))?;
    let mut window = Window::new(element, SIZE)?;
    let cyan = Some([0, 255, 255]);
    assert_eq!(shown(&mut window, on, [SIDE, UNDER]), [cyan; 2]);
    // A point of each line past its mark's end.
    let lines = shown(&mut window, on, [[200, 20], [380, 150]]);
    assert_eq!(lines, [Some(GREEN); 2]);
    drop(window);
    let first = *state.iter().next().ok_or("no pane")?.0;
    state.maximize(first);
    let element: El<'_> = pane_grid_splits(&r, &state, Some(LEEWAY), grid(&state, Some(LEEWAY)))?;
    let mut window = Window::new(element, SIZE)?;
    let seen = shown(&mut window, mouse::Cursor::Unavailable, [SIDE, UNDER]);
    assert!(!seen.contains(&Some(RED)), "{seen:?}");
    Ok(())
}

/// The line between two panes, and the mark on it, each go from white to the
/// red of a split under the pointer by their transitions, 100 ms, and the
/// grid asks for frames only until they are there. At once, each is red at
/// the first frame.
#[test]
fn a_line_and_its_mark_go_along_their_transitions() -> TestResult {
    use crate::widgets::text_field::tests::{Timed, assert_between, reddened};
    use native_theme::Preset;

    let hover = WidgetState::HOVER;
    let line = reddened(Preset::KdeBreeze, hover, |patch, states, part| {
        patch.splitter(SplitterRule::new().states(states).handle(part))
    });
    let mark = reddened(Preset::KdeBreeze, hover, |patch, states, part| {
        let part = (part.min_size([Some(6.0), Some(20.0)])).corners(Corners::uniform(0.0));
        patch.splitter(SplitterRule::new().states(states).grip(part))
    });
    let state = panes()?;
    let [away, over] = [
        mouse::Cursor::Unavailable,
        mouse::Cursor::Available(Point::new(200.0, 20.0)),
    ];
    for (mut r, [x, y], what) in [(line, [200, 20], "the line"), (mark, SIDE, "the mark")] {
        r.splitter.divider_width = 4.0;
        let grid = grid(&state, Some(LEEWAY)).style(crate::styles::pane_grid(&r)?);
        let mut timed = Timed::new(pane_grid_splits(&r, &state, Some(LEEWAY), grid)?, SIZE)?;
        for (ms, cursor, share, runs) in [
            (0, away, 0.0, false),
            (1000, over, 0.0, true),
            (1050, over, 0.5, true),
            (1200, over, 1.0, false),
        ] {
            let frame = timed.at(ms, cursor);
            let what = format!("{what}, {ms}");
            assert_between(frame.px((x, y)), [255; 3], RED, share, &what);
            assert_eq!(frame.redraw, runs, "{what}");
        }
    }
    Ok(())
}

/// A line translucent under the pointer changes at once, as iced's own line
/// lies under the one on its way: laid twice it is denser than either state.
#[test]
fn a_translucent_line_changes_at_once() {
    use crate::widgets::text_field::tests::reddened;

    let of = |alpha: f32| {
        reddened(
            native_theme::Preset::KdeBreeze,
            WidgetState::HOVER,
            |patch, states, part| {
                let fill = Paint::solid(Color::rgb(1.0, 0.0, 0.0).with_alpha(alpha));
                let part = part.fill(fill);
                patch.splitter(SplitterRule::new().states(states).handle(part))
            },
        )
    };
    assert!(Motions::of(&of(1.0)).line.is_some());
    assert!(Motions::of(&of(0.5)).line.is_none());
}

/// A theme that states no mark draws the lines alone, as
/// [`crate::widgets::pane_grid_lines`]; a mark without a size is told.
#[test]
fn a_silent_theme_draws_the_lines_alone() -> TestResult {
    let mut r = kde();
    let state = panes()?;
    let lines = crate::widgets::pane_grid_lines(&r, grid(&state, Some(LEEWAY)))?;
    let splits = pane_grid_splits(&r, &state, Some(LEEWAY), grid(&state, Some(LEEWAY)))?;
    let lines = Window::new(lines, SIZE)?.shot(1.0);
    assert!(Window::new(splits, SIZE)?.shot(1.0) == lines);
    let fill = PartPatch::new().fill(Paint::solid(Color::rgb(1.0, 0.0, 0.0)));
    r.apply_patch(&ThemePatch::new().splitter(SplitterRule::new().grip(fill)));
    let unsized_mark = pane_grid_splits(&r, &state, None, grid(&state, None)).map(drop);
    assert_eq!(unsized_mark, Err(Unmapped("splitter.grip(..).min_size")));
    Ok(())
}
