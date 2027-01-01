use iced_core::layout::Layout;
use iced_widget::{Space, container};
use native_theme::{
    Color as Stated, Corners, Paint, PaintLayer, PartPatch, PopoverPatch, Preset, Stroke,
    StrokeAlign, StrokeSide, Theme, ThemeContext, ThemePatch, WidgetPatchMap,
};

use super::*;
use crate::Unmapped;
use crate::widgets::Popover;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

const WINDOW: Size = Size::new(200.0, 160.0);
const WHITE: [u8; 3] = [255; 3];
const RED: [u8; 3] = [255, 0, 0];
const SIDES: [Position; 4] = [
    Position::Top,
    Position::Bottom,
    Position::Left,
    Position::Right,
];

/// kde-breeze with a red popover on corners of 5, with no shadow and a black
/// line 1 wide inside its edge, and `arrow`.
fn stated(arrow: PartPatch) -> ResolvedTheme {
    let panel = PartPatch::new()
        .fill(Paint::solid(Stated::rgb(1.0, 0.0, 0.0)))
        .stroke(Stroke::uniform(1.0, Stated::BLACK))
        .corners(Corners::uniform(5.0))
        .shadows(None)
        .transition(None)
        .fades(None);
    let popover = PopoverPatch::new().panel(panel).arrow(arrow);
    Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().widget_rules(WidgetPatchMap::new().popover(popover)))
        .resolve(&ThemeContext::light())
}

/// GNOME's arrow, 24 wide at the panel and 12 high (gnome.md E54).
fn gnome() -> PartPatch {
    PartPatch::new().min_size([Some(24.0), Some(12.0)])
}

/// `r`'s popover round a room of 80 by 60, `beside` its anchor, 30 in from
/// the window's corner.
fn window(
    r: &ResolvedTheme,
    beside: Option<(Position, Option<f32>)>,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let content: El<'static> = Space::new().width(80.0).height(60.0).into();
    let mut popover = Popover::new(r, content)?;
    if let Some((position, along)) = beside {
        popover = popover.beside(position, along);
    }
    let element: El<'static> = container(popover).padding(30.0).into();
    Ok(Window::new(element, WINDOW)?)
}

/// The boxes of the popover and of its panel.
fn boxes(window: &Window<'_>) -> Option<(Rectangle, Rectangle)> {
    let popover = Layout::new(&window.node).children().next()?;
    Some((popover.bounds(), popover.children().next()?.bounds()))
}

/// The pixel `a` along the edge from `middle`, `out` of it, where the popover
/// is on the side `position` of its anchor.
fn at(panel: Rectangle, position: Position, middle: f32, a: f32, out: f32) -> Point {
    match position {
        Position::Bottom => Point::new(panel.x + middle + a, panel.y - out),
        Position::Right => Point::new(panel.x - out, panel.y + middle + a),
        Position::Left => Point::new(panel.x + panel.width + out, panel.y + middle + a),
        Position::Top | Position::FollowCursor => {
            Point::new(panel.x + middle + a, panel.y + panel.height + out)
        }
    }
}

/// Asserts that the arrow of `panel` is a triangle 24 wide and 12 high with
/// its tip's middle `middle` along the edge, its foot over the panel's line.
fn assert_arrow(window: &mut Window<'_>, place: (Rectangle, Position, f32)) -> TestResult {
    let pixels = [
        (0.5, 9.5, RED),
        (-4.5, 5.5, RED),
        (4.5, 5.5, RED),
        (-9.5, 0.5, RED),
        (9.5, 0.5, RED),
        (-8.5, -0.5, RED),
        (8.5, -0.5, RED),
        (-9.5, 5.5, WHITE),
        (9.5, 5.5, WHITE),
        (-14.5, 0.5, WHITE),
        (14.5, 0.5, WHITE),
        (0.5, 12.5, WHITE),
        (14.5, -0.5, [0; 3]),
    ];
    assert_pixels(window, place, &pixels)
}

/// Asserts the colours of `pixels`, each so far along the edge from `middle`
/// and so far out of `panel` ([`at`]).
fn assert_pixels(
    window: &mut Window<'_>,
    (panel, position, middle): (Rectangle, Position, f32),
    pixels: &[(f32, f32, [u8; 3])],
) -> TestResult {
    let shot = window.shot(1.0);
    for &(a, out, want) in pixels {
        let Point { x, y } = at(panel, position, middle, a, out);
        let got = window
            .pixel(&shot, 1.0, x.floor() as u32, y.floor() as u32)
            .ok_or("no pixel")?;
        assert!(
            got.iter()
                .zip(want)
                .all(|(got, want)| got.abs_diff(want) <= 2),
            "{position:?}: {got:?} at {a} along, {out} out, expected {want:?}"
        );
    }
    Ok(())
}

/// A stated arrow stands on the side of the anchor, in the panel's fill over
/// its line, in the middle of the edge, and the popover is its height longer
/// there. Without the code there is no arrow and the panel fills the popover.
#[test]
fn a_stated_arrow_points_from_the_panel_to_its_anchor() -> TestResult {
    let r = stated(gnome());
    for position in SIDES {
        let mut window = window(&r, Some((position, None)))?;
        let (popover, panel) = boxes(&window).ok_or("no popover")?;
        let (room, long) = match position {
            Position::Left | Position::Right => ((12.0, 0.0), panel.height),
            _ => ((0.0, 12.0), panel.width),
        };
        assert_eq!(
            (popover.width - panel.width, popover.height - panel.height),
            room,
            "{position:?}"
        );
        let first = matches!(position, Position::Bottom | Position::Right);
        let before = (panel.x - popover.x, panel.y - popover.y);
        assert_eq!(
            before,
            if first { room } else { (0.0, 0.0) },
            "{position:?}"
        );
        assert_arrow(&mut window, (panel, position, long / 2.0))?;
    }
    Ok(())
}

/// The arrow points where the application says, no nearer to the panel's
/// corners than its foot has room beside their rounding.
#[test]
fn the_arrow_points_where_it_is_told_clear_of_the_corners() -> TestResult {
    let r = stated(gnome());
    for position in SIDES {
        for (along, want) in [(30.0, 30.0), (0.0, 17.0), (-50.0, 17.0)] {
            let mut window = window(&r, Some((position, Some(along))))?;
            let (_, panel) = boxes(&window).ok_or("no popover")?;
            assert_arrow(&mut window, (panel, position, want))?;
        }
    }
    Ok(())
}

/// On a panel without a line an opaque arrow's foot goes a pixel under the
/// edge, as far while the popover fades as at rest; by the faded colour it
/// would jump by that pixel in the fade's last frame. A translucent arrow's
/// goes no further than the line.
#[test]
fn a_fade_does_not_move_the_arrows_foot() -> TestResult {
    let mut r = stated(gnome());
    r.popover.panel.stroke = Stroke::None;
    let arrow = Arrow::of(&r)?.ok_or("no arrow")?;
    for opacity in [0.25, 0.5, 1.0] {
        let depth = crate::opacity::with_opacity(opacity, || arrow.depth(2.0));
        assert_eq!(depth, 0.5, "at {opacity}");
    }
    let color = Color {
        a: 0.5,
        ..arrow.color
    };
    assert_eq!(Arrow { color, ..arrow }.depth(2.0), 0.0);
    Ok(())
}

/// The arrow is drawn in a fill of its own where the theme states one; one
/// that cannot be drawn is reported.
#[test]
fn an_arrow_takes_its_own_fill() -> TestResult {
    let green = Paint::solid(Stated::rgb(0.0, 1.0, 0.0));
    let r = stated(gnome().fill(green));
    let arrow = Arrow::of(&r)?.ok_or("no arrow")?;
    assert_eq!(arrow.color, Color::from_rgb(0.0, 1.0, 0.0));
    let mut r = stated(gnome().fill(Paint::None));
    r.popover.arrow.fill = Paint::layers(Vec::<PaintLayer>::new());
    assert_eq!(Arrow::of(&r), Err(Unmapped("popover.arrow")));
    Ok(())
}

/// The line the arrow states lies inside its two edges, 3 wide, in the colour
/// of the panel's side it is on, over the fill and from under the panel's
/// edge, as far as the panel's line goes, so that this one runs on into it
/// (macOS, MAC-60.18). Without the code the arrow is its fill alone.
#[test]
fn an_arrow_is_drawn_with_its_own_line() -> TestResult {
    let sides = [[0, 255, 0], [0, 0, 255], [255, 255, 0], [255, 0, 255]];
    let [top, right, bottom, left] = sides.map(|[r, g, b]: [u8; 3]| StrokeSide {
        width: 3.0,
        paint: Paint::solid(Stated::from_srgb8(r, g, b, 255)),
    });
    let r = stated(gnome().stroke(Stroke::sides(top, right, bottom, left, StrokeAlign::Inside)));
    let [top, right, bottom, left] = sides;
    for (position, line) in [
        (Position::Bottom, top),
        (Position::Left, right),
        (Position::Top, bottom),
        (Position::Right, left),
    ] {
        let mut window = window(&r, Some((position, None)))?;
        let (_, panel) = boxes(&window).ok_or("no popover")?;
        let long = match position {
            Position::Left | Position::Right => panel.height,
            _ => panel.width,
        };
        let pixels = [
            (0.5, 9.5, line),
            (-4.5, 5.5, line),
            (4.5, 5.5, line),
            (-8.5, 0.5, line),
            (8.5, 0.5, line),
            (-9.5, -0.5, line),
            (9.5, -0.5, line),
            (0.5, 5.5, RED),
            (-5.5, 0.5, RED),
            (5.5, 0.5, RED),
            (-5.5, -0.5, RED),
            (5.5, -0.5, RED),
            (-9.5, 5.5, WHITE),
            (14.5, -0.5, [0; 3]),
        ];
        assert_pixels(&mut window, (panel, position, long / 2.0), &pixels)?;
    }
    Ok(())
}

/// A line wider than the arrow has room for fills it, and is no wider than
/// it. Without the bounds its corners cross over.
#[test]
fn a_wide_line_fills_the_arrow() -> TestResult {
    let line = Stroke::uniform(20.0, Stated::rgb(0.0, 0.0, 1.0));
    let arrow = Arrow::of(&stated(gnome().stroke(line)))?.ok_or("no arrow")?;
    let (width, color) = arrow.line(Position::Bottom).ok_or("no line")?;
    assert_eq!(color, Color::from_rgb(0.0, 0.0, 1.0));
    assert_eq!(
        arrow.band(width),
        [
            (-12.0, -1.0),
            (-12.0, 0.0),
            (0.0, 12.0),
            (12.0, 0.0),
            (12.0, -1.0),
            (0.0, -1.0),
            (0.0, -1.0),
            (0.0, -1.0),
        ]
    );
    Ok(())
}

/// Every pixel as before where the theme states no size for the arrow,
/// whatever side is named, and where the application names none.
#[test]
fn no_arrow_is_drawn_where_the_theme_or_the_application_names_none() -> TestResult {
    let unstated = stated(PartPatch::new());
    let plain = window(&unstated, None)?.shot(1.0);
    for position in SIDES {
        let shot = window(&unstated, Some((position, None)))?.shot(1.0);
        assert!(shot == plain, "{position:?}: an arrow no theme states");
    }
    assert!(window(&stated(gnome()), None)?.shot(1.0) == plain);
    let over = Some((Position::FollowCursor, None));
    assert!(window(&stated(gnome()), over)?.shot(1.0) == plain);
    for half in [
        [Some(24.0), None],
        [None, Some(12.0)],
        [Some(0.0), Some(12.0)],
    ] {
        let mut r = kde();
        r.popover.arrow.min_size = half;
        assert_eq!(Arrow::of(&r)?, None, "{half:?}");
    }
    Ok(())
}
