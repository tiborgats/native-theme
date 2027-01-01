//! Continuous corners at one end of a box alone, and in a pill.

use super::super::{CLEAR, Layer, Over, draw, whole};
use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// How far the canvas reaches past the boxes, above and left of 0 too.
const ROUND: i32 = 12;

/// The pixels from (-[`ROUND`], -[`ROUND`]) on, clear where nothing is
/// drawn.
#[derive(Debug)]
struct Canvas {
    side: i32,
    cells: Vec<Rgba>,
}

impl Canvas {
    /// What `lay` hands out as cells on a canvas for boxes up to `side`,
    /// each pixel once at the most.
    fn of(
        side: i32,
        lay: impl FnOnce(&mut dyn FnMut(&Cells)) -> Result<(), TooLarge>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let side = side + 2 * ROUND;
        let mut canvas = Self {
            side,
            cells: vec![CLEAR; usize::try_from(side * side)?],
        };
        let mut wrong = Vec::new();
        let done = lay(&mut |cells| {
            for y in cells.y..cells.y + cells.height {
                for x in cells.x..cells.x + cells.width {
                    match canvas.index(x, y).and_then(|i| canvas.cells.get_mut(i)) {
                        Some(cell) if *cell == CLEAR => *cell = cells.rgba,
                        _ => wrong.push((x, y)),
                    }
                }
            }
        });
        assert_eq!(done, Ok(()));
        assert!(wrong.is_empty(), "drawn twice or off the canvas: {wrong:?}");
        Ok(canvas)
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x + ROUND, y + ROUND);
        ((0..self.side).contains(&x) && (0..self.side).contains(&y))
            .then(|| usize::try_from(y * self.side + x).ok())
            .flatten()
    }

    fn alpha(&self, x: i32, y: i32) -> Result<u8, String> {
        (self.index(x, y))
            .and_then(|i| self.cells.get(i))
            .map(|[.., alpha]| *alpha)
            .ok_or(format!("({x}, {y}) off the canvas"))
    }

    /// Asserts that every channel of every pixel is `other`'s within a step
    /// of 255.
    fn is(&self, other: &Self, at: &str) {
        assert_eq!(self.side, other.side);
        for (i, (one, other)) in self.cells.iter().zip(&other.cells).enumerate() {
            let alike = one.iter().zip(other).all(|(a, b)| a.abs_diff(*b) <= 1);
            assert!(alike, "{at}, cell {i}: {one:?}, {other:?}");
        }
    }
}

/// A box `width` by `height` from `(left, top)`, each corner continuous.
fn boxed((left, top): (f64, f64), (width, height): (f64, f64), radii: [f64; 4]) -> Shape {
    Shape {
        left,
        top,
        right: left + width,
        bottom: top + height,
        radii,
        continuous: true,
    }
}

/// `shape` less 2 on every side.
fn inside(shape: &Shape) -> Shape {
    Shape {
        left: shape.left + 2.0,
        top: shape.top + 2.0,
        right: shape.right - 2.0,
        bottom: shape.bottom - 2.0,
        radii: shape.radii.map(|radius| (radius - 2.0).max(0.0)),
        continuous: true,
    }
}

/// Boxes round at the bottom alone, by radius and height, each radius in a
/// box with room for its curve first and then in lower ones.
const ONE_END: [(f64, f64); 7] = [
    (24.0, 100.0),
    (24.0, 64.0),
    (24.0, 50.0),
    (24.0, 30.0),
    (50.0, 200.0),
    (50.0, 120.0),
    (50.0, 90.0),
];

/// One of [`ONE_END`], its edges between two pixels.
fn one_end(radius: f64, height: f64) -> Shape {
    boxed((0.25, 0.5), (180.0, height), [0.0, 0.0, radius, radius])
}

/// A fill and a line of a box round at one end are those of the box
/// computed pixel by pixel on its own. Computed on the smallest box with
/// those corners, their curve had no room past its radius, up to 0.48 px
/// off; and a lower box took the cells kept for a higher one.
#[test]
fn a_box_round_at_one_end_keeps_its_curve() -> TestResult {
    for (radius, height) in ONE_END {
        let fill = Shade::Flat([0.2, 0.4, 0.6, 1.0]);
        assert_each_pixel_its_own(
            &one_end(radius, height),
            &fill,
            &format!("{radius} in {height}"),
        )?;
    }
    Ok(())
}

/// `outer` filled in `shade` under a line of 2 whose bottom has a colour of
/// its own.
fn filled(outer: &Shape, shade: &Shade) -> Formed {
    let (line, foot) = ([0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0]);
    Formed {
        fill: Some((*outer, shade.clone())),
        line: Some((*outer, inside(outer), [line, line, foot, line])),
        as_one: None,
    }
}

/// `shape` filled in black of `alpha`, with no line.
fn flat(shape: Shape, alpha: f64) -> Formed {
    Formed {
        fill: Some((shape, Shade::Flat([0.0, 0.0, 0.0, alpha]))),
        line: None,
        as_one: None,
    }
}

/// Asserts that the cells of [`filled`] are its pixels, each computed on
/// its own.
fn assert_each_pixel_its_own(outer: &Shape, shade: &Shade, at: &str) -> TestResult {
    let drawn = Canvas::of(210, |emit| draw_formed(filled(outer, shade), emit))?;
    let (fill, line) = match filled(outer, shade) {
        Formed {
            fill: Some((fill, shade)),
            line: Some((edge, hole, sides)),
            ..
        } => (
            (pass(shape_on_grid(&fill), None), shade),
            (
                pass(shape_on_grid(&edge), Some(shape_on_grid(&hole))),
                sides,
            ),
        ),
        _ => return Err("no fill and line".into()),
    };
    let laid = Laid {
        fill: Some(fill),
        line: Some(line),
        as_one: None,
    };
    let alone = Canvas::of(210, |emit| {
        for (x, y) in (0..210).flat_map(|y| (0..210).map(move |x| (x, y))) {
            emit(&Cells {
                x,
                y,
                width: 1,
                height: 1,
                rgba: laid.pixel(f64::from(x), f64::from(y)),
            });
        }
        Ok(())
    })?;
    drawn.is(&alone, at);
    Ok(())
}

/// A gradient along the line from `from` to `to`, its middle stop nearer to
/// its end.
fn ramp(from: [f64; 2], to: [f64; 2]) -> Shade {
    Shade::Ramp {
        from,
        to,
        stops: vec![
            (0.0, [1.0, 0.9, 0.0, 1.0]),
            (0.7, [0.0, 0.6, 0.3, 0.5]),
            (1.0, [0.2, 0.0, 1.0, 1.0]),
        ],
    }
}

/// A gradient straight down and one straight across are the box's pixels,
/// each computed on its own, and take as many cells on a box six times as
/// long the other way: one row or column of them is stretched. Computed
/// whole, each column of the one across was a cell for each run of rows.
#[test]
fn a_gradient_along_a_side_is_strips() -> TestResult {
    let counted = |shape: &Shape, shade: &Shade| {
        let mut cells = 0;
        draw_formed(filled(shape, shade), |_| cells += 1).map(|()| cells)
    };
    let end = |length: f64| 0.5 + length;
    for (size, longer) in [
        ((180.0, 60.0), (1080.0, 60.0)),
        ((60.0, 180.0), (60.0, 1080.0)),
    ] {
        let down = size.0 > size.1;
        let shade = if down {
            // The line a sine of 180 degrees gives lies off the axis.
            ramp([90.0, 0.5], [90.0 + 1e-14, end(size.1)])
        } else {
            ramp([0.25, 90.0], [0.25 + size.0, 90.0 - 1e-14])
        };
        let shape = boxed((0.25, 0.5), size, [10.0; 4]);
        assert_each_pixel_its_own(&shape, &shade, &format!("down: {down}"))?;
        let short = counted(&shape, &shade);
        let long = counted(&boxed((0.25, 0.5), longer, [10.0; 4]), &shade);
        assert_eq!(short, long, "down: {down}");
    }
    Ok(())
}

/// A slanting gradient is not laid, on a box of any size: nothing is drawn
/// and no cells are kept. Laid, a box 180 by 180 took a cell for nearly
/// every pixel.
#[test]
fn a_slanting_gradient_is_not_laid() {
    let kept = super::super::kept();
    for side in [18.0, 180.0, 700.0] {
        let shape = boxed((0.25, 0.5), (side, side), [4.0; 4]);
        let slanting = ramp([0.25, 0.5], [0.25 + side, 0.5 + side]);
        let mut cells = 0;
        let drawn = draw_formed(filled(&shape, &slanting), |_| cells += 1);
        assert_eq!((drawn, cells), (Err(TooLarge), 0), "{side}");
    }
    assert_eq!(super::super::kept(), kept);
}

/// As [`a_box_round_at_one_end_keeps_its_curve`], a shadow's, grown by its
/// spread and with the box cut out of it. Half as much blur takes more
/// tables round the largest radius than the bound of a shadow's cells.
#[test]
fn a_shadow_of_a_box_round_at_one_end_keeps_its_curve() -> TestResult {
    let layer = Layer {
        offset_x: 0.0,
        offset_y: 3.0,
        blur: 2.0,
        spread: 2.0,
        color: [0.0, 0.0, 0.0, 1.0],
        inset: false,
    };
    for (radius, height) in ONE_END {
        let part = one_end(radius, height);
        let drawn = Canvas::of(210, |emit| draw(&part, &[layer], Over::default(), emit))?;
        let alone = Canvas::of(210, |mut emit| {
            let slices = whole(&part, &[layer], Over::default()).ok_or(TooLarge)?;
            slices.lay_out([0; 4], &mut emit);
            Ok(())
        })?;
        drawn.is(&alone, &format!("{radius} in {height}"));
    }
    Ok(())
}

/// Pills and a round box: each the same from all four sides, whole along
/// its middle, its edge falling back row by row. Uncut, the curve ran past
/// the middle of the side.
#[test]
fn small_boxes_are_drawn_whole() -> TestResult {
    for (width, height, radius) in [(80, 28, 14.0), (18, 18, 9.0), (80, 24, 12.0)] {
        let size = (f64::from(width), f64::from(height));
        let shape = boxed((0.0, 0.0), size, [radius; 4]);
        let drawn = Canvas::of(80, |emit| draw_formed(flat(shape, 1.0), emit))?;
        let size = format!("{width} by {height}");
        for y in 0..height {
            let mut before = 0;
            for x in 0..width / 2 {
                let alpha = drawn.alpha(x, y)?;
                assert!(alpha >= before, "{size}, ({x}, {y}): {alpha} < {before}");
                before = alpha;
                let (right, below) = (width - 1 - x, height - 1 - y);
                for (x, y) in [(right, y), (x, below), (right, below)] {
                    let twin = drawn.alpha(x, y)?;
                    assert!(alpha.abs_diff(twin) <= 1, "{size}, ({x}, {y}): {twin}");
                }
            }
            // The curve starts 0.0024 radii inside the edge, which no more
            // than the outermost pixel shows.
            let middle = drawn.alpha(width / 2, y)?;
            let whole = if (1..height - 1).contains(&y) {
                255
            } else {
                230
            };
            assert!(middle >= whole, "{size}, row {y}: {middle}");
        }
        let side = drawn.alpha(0, height / 2)?;
        assert!(side >= 230, "{size}: {side}");
    }
    Ok(())
}

/// The left end of macOS 26's push button, 69 by 28 points at 2x in black
/// at 20 of 255 (the capture behind `fits.md` C1), its first three columns
/// in rows 16 to 27.
#[test]
fn a_push_buttons_end_is_the_captured_one() -> TestResult {
    let captured: [[u8; 3]; 12] = [
        [0, 0, 8],
        [0, 0, 17],
        [0, 3, 20],
        [0, 8, 20],
        [0, 13, 20],
        [0, 17, 20],
        [3, 20, 20],
        [6, 20, 20],
        [10, 20, 20],
        [13, 20, 20],
        [15, 20, 20],
        [18, 20, 20],
    ];
    let shape = boxed((0.0, 0.0), (138.0, 56.0), [28.0; 4]);
    let drawn = Canvas::of(138, |emit| draw_formed(flat(shape, 20.0 / 255.0), emit))?;
    for (y, row) in (16..).zip(captured) {
        for (x, want) in (0..).zip(row) {
            let got = drawn.alpha(x, y)?;
            assert!(got.abs_diff(want) <= 1, "({x}, {y}): {got}, not {want}");
        }
    }
    Ok(())
}
