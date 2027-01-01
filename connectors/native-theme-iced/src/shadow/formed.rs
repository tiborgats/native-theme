//! A part's fill and its line as cells of their exact cover, where iced's
//! quad has no form for them: a fill in a gradient, a line whose sides
//! differ round a rounded corner, continuous corners. Every pixel is one
//! colour, so wgpu and tiny-skia draw the same.

use super::curve::REACH;
use super::{
    Cells, Grid, Pass, Rgba, Shape, Slices, TooLarge, cached, far_edges, fits_cells, own_cuts,
    rounded, shape_on_grid, sliced,
};

/// What a part draws inside its outer shadows, in physical pixels, each
/// colour red, green, blue (sRGB) and straight alpha, each 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Formed {
    /// The fill's shape and what it is painted in.
    pub fill: Option<(Shape, Shade)>,
    /// The line, `line.0` less `line.1`, and its colour on each side, top,
    /// right, bottom, left, clear where the side has none. Two sides meet on
    /// the line from the outer box's corner to the inner one's, as CSS's
    /// borders do (CSS Backgrounds and Borders Module Level 3, §4.2 and
    /// §5.3).
    pub line: Option<(Shape, Shape, [[f64; 4]; 4])>,
    /// The opacity the fill and the line are faded by as one, above 0, each
    /// colour's alpha times it: the line hides as much of the fill under it
    /// as its alpha before. `None` where each has its own colour.
    pub as_one: Option<f64>,
}

/// What a fill is painted in.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Shade {
    Flat([f64; 4]),
    /// The colours `stops` along the line from `from` to `to`, mixed
    /// premultiplied between two stops and even before the first and past
    /// the last.
    Ramp {
        from: [f64; 2],
        to: [f64; 2],
        stops: Vec<(f64, [f64; 4])>,
    },
}

/// The sides of a box a fill's colours are the same along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Even {
    Both,
    /// Each row one colour.
    Across,
    /// Each column one colour.
    Down,
}

/// A straight colour premultiplied.
fn premultiplied([r, g, b, a]: [f64; 4]) -> [f64; 4] {
    [r * a, g * a, b * a, a]
}

impl Shade {
    /// The sides of a box `width` by `height` its colours are the same
    /// along, and it with its line on the axis where that is one side: the
    /// sine of 180 degrees is no 0 in floating point, and the line of a
    /// gradient straight down would lie elsewhere in each width of the box.
    /// `None` for a gradient that runs at a slant to both.
    fn even(self, width: f64, height: f64) -> Option<(Even, Self)> {
        let (from, to, stops) = match self {
            Self::Flat(color) => return Some((Even::Both, Self::Flat(color))),
            Self::Ramp { from, to, stops } => (from, to, stops),
        };
        let along = [to[0] - from[0], to[1] - from[1]];
        let length = along[0] * along[0] + along[1] * along[1];
        // How far along the line its slant moves from one end of a side to
        // the other: a thousand-millionth shows in no step of 255.
        let straight = |slant: f64, side: f64| (slant * side).abs() <= 1e-9 * length;
        let (even, from, to) = if straight(along[0], width) {
            (Even::Across, [0.0, from[1]], [0.0, to[1]])
        } else if straight(along[1], height) {
            (Even::Down, [from[0], 0.0], [to[0], 0.0])
        } else {
            return None;
        };
        Some((even, Self::Ramp { from, to, stops }))
    }

    /// The premultiplied colour at the point `(x, y)`.
    fn at(&self, x: f64, y: f64) -> [f64; 4] {
        match self {
            Self::Flat(color) => premultiplied(*color),
            Self::Ramp { from, to, stops } => {
                let along = [to[0] - from[0], to[1] - from[1]];
                let length = along[0] * along[0] + along[1] * along[1];
                let t = if length > 0.0 {
                    ((x - from[0]) * along[0] + (y - from[1]) * along[1]) / length
                } else {
                    0.0
                };
                let after = stops.iter().position(|(offset, _)| *offset >= t);
                let stop = |index: usize| stops.get(index).copied();
                let (before, after) = match after {
                    Some(0) => (stop(0), stop(0)),
                    Some(index) => (stop(index.saturating_sub(1)), stop(index)),
                    None => (stops.last().copied(), stops.last().copied()),
                };
                let (Some((near, one)), Some((far, other))) = (before, after) else {
                    return [0.0; 4];
                };
                let share = if far > near {
                    ((t - near) / (far - near)).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (one, other) = (premultiplied(one), premultiplied(other));
                let mut mixed = one;
                for (mixed, other) in mixed.iter_mut().zip(other) {
                    *mixed += (other - *mixed) * share;
                }
                mixed
            }
        }
    }

    /// Moved by `(x, y)`.
    fn moved(self, (x, y): (f64, f64)) -> Self {
        match self {
            Self::Flat(color) => Self::Flat(color),
            Self::Ramp { from, to, stops } => Self::Ramp {
                from: [from[0] + x, from[1] + y],
                to: [to[0] + x, to[1] + y],
                stops,
            },
        }
    }

    /// Each number as its bits, onto `key`.
    fn push(&self, key: &mut Vec<u64>) {
        match self {
            Self::Flat(color) => {
                key.push(0);
                key.extend(color.map(f64::to_bits));
            }
            Self::Ramp { from, to, stops } => {
                key.push(1);
                key.extend([from[0], from[1], to[0], to[1]].map(f64::to_bits));
                for (offset, color) in stops {
                    key.push(offset.to_bits());
                    key.extend(color.map(f64::to_bits));
                }
            }
        }
    }
}

/// A [`Formed`] part whose shapes' floored left and top lie at 0, its shapes
/// as the passes [`own_cuts`] and [`Pass::stretched`] take.
struct Laid {
    fill: Option<(Pass, Shade)>,
    line: Option<(Pass, [[f64; 4]; 4])>,
    /// [`Formed::as_one`].
    as_one: Option<f64>,
}

/// `shape` less `hole` as a pass whose own colour is not read.
fn pass(shape: Shape, hole: Option<Shape>) -> Pass {
    Pass {
        shape,
        hole,
        rgba: [0.0; 4],
        qt: None,
    }
}

impl Laid {
    /// The fill's pass and the line's.
    fn passes(&self) -> Vec<Pass> {
        let fill = self.fill.iter().map(|(pass, _)| *pass);
        fill.chain(self.line.iter().map(|(pass, _)| *pass))
            .collect()
    }

    /// This part with each pass as `to` makes it.
    fn mapped(&self, to: impl Fn(&Pass) -> Pass) -> Self {
        Self {
            fill: (self.fill.as_ref()).map(|(pass, shade)| (to(pass), shade.clone())),
            line: (self.line.as_ref()).map(|(pass, sides)| (to(pass), *sides)),
            as_one: self.as_one,
        }
    }

    /// How wide and high this part, `width` by `height`, is where every
    /// continuous corner of its shapes has its full reach on both sides of
    /// its shape's middle; 0 for circular ones.
    fn curve_needs(&self, width: f64, height: f64) -> [f64; 2] {
        let passes = self.passes();
        let shapes = passes.iter().flat_map(Pass::shapes);
        let mut needs = [0.0_f64; 2];
        for shape in shapes.filter(|shape| shape.continuous) {
            let side = 2.0 * REACH * shape.radii.into_iter().fold(0.0, f64::max);
            let less = [width - shape.width(), height - shape.height()];
            for (need, less) in needs.iter_mut().zip(less) {
                *need = need.max(side + less);
            }
        }
        needs
    }

    /// Every number drawn, onto `key`, the right and bottom edges less
    /// `width` and `height`.
    fn push(&self, key: &mut Vec<u64>, width: f64, height: f64) {
        let held = [
            self.fill.is_some(),
            self.line.is_some(),
            self.as_one.is_some(),
        ];
        key.extend(held.map(u64::from));
        key.extend(self.as_one.map(f64::to_bits));
        if let Some((pass, shade)) = &self.fill {
            pass.push(key, width, height);
            shade.push(key);
        }
        if let Some((pass, sides)) = &self.line {
            pass.push(key, width, height);
            key.extend(sides.iter().flatten().map(|v| v.to_bits()));
        }
    }

    /// The colour of the pixel from `(x, y)`: the fill over the share of it
    /// the fill covers alone, the line over the share it covers, over the
    /// fill where that runs under it.
    fn pixel(&self, x: f64, y: f64) -> Rgba {
        let (band, inner, side) = match &self.line {
            Some((pass, sides)) => {
                let outer = pass.shape.covered(x, y);
                let inner = match &pass.hole {
                    Some(hole) if !hole.is_empty() => hole.covered(x, y).min(outer),
                    _ => 0.0,
                };
                (outer - inner, inner, side_at(pass, sides, x + 0.5, y + 0.5))
            }
            None => (0.0, 1.0, [0.0; 4]),
        };
        let (covered, fill) = match &self.fill {
            Some((pass, shade)) => (pass.shape.covered(x, y), shade.at(x + 0.5, y + 0.5)),
            None => (0.0, [0.0; 4]),
        };
        let alone = covered.min(inner);
        let under = (covered - alone).min(band);
        let line = premultiplied(side);
        let hides = (self.as_one).map_or(side[3], |opacity| (side[3] / opacity).min(1.0));
        let shown = alone + under * (1.0 - hides);
        let mut laid = [0.0; 4];
        for ((laid, line), fill) in laid.iter_mut().zip(line).zip(fill) {
            *laid = line * band + fill * shown;
        }
        rounded(laid)
    }

    /// The cells over the canvas the shapes reach; `None` where they would
    /// take more than the cache holds.
    fn grid(&self) -> Option<Grid> {
        let passes = self.passes();
        let reach = |edge: fn(&Shape) -> f64| {
            (passes.iter().map(|pass| edge(&pass.shape).ceil())).fold(0.0, f64::max)
        };
        let (x1, y1) = (reach(|shape| shape.right), reach(|shape| shape.bottom));
        let bytes = x1 * y1 * size_of::<Rgba>() as f64;
        // `as` saturates a canvas that large, which does not fit.
        if !bytes.is_finite() || !fits_cells(bytes as usize) {
            return None;
        }
        let (right, bottom) = (x1 as i32, y1 as i32);
        let mut cells = Vec::with_capacity((x1 * y1) as usize);
        for y in 0..bottom {
            cells.extend((0..right).map(|x| self.pixel(f64::from(x), f64::from(y))));
        }
        Some(Grid {
            left: 0,
            top: 0,
            right,
            bottom,
            width: usize::try_from(right).ok()?,
            cells,
        })
    }
}

/// The colour among `sides`, top, right, bottom, left, of the line `pass` at
/// the point `(x, y)`: of the two edges the point lies nearer to, across and
/// down, the one it lies less deep in, each depth in widths of that side's
/// line.
fn side_at(pass: &Pass, sides: &[[f64; 4]; 4], x: f64, y: f64) -> [f64; 4] {
    let outer = &pass.shape;
    let hole = pass.hole.unwrap_or(*outer);
    let [top, right, bottom, left] = *sides;
    let (across, wide, beside) = if x - outer.left < outer.right - x {
        (x - outer.left, hole.left - outer.left, left)
    } else {
        (outer.right - x, outer.right - hole.right, right)
    };
    let (down, high, over) = if y - outer.top < outer.bottom - y {
        (y - outer.top, hole.top - outer.top, top)
    } else {
        (outer.bottom - y, outer.bottom - hole.bottom, bottom)
    };
    // Depth over width against depth over width, without a division by the
    // width of a side with no line.
    if across * high < down * wide {
        beside
    } else {
        over
    }
}

/// The cells of `part`, each rectangle handed to `emit`. The shapes' edges
/// are put on the grid [`super::draw`] puts a box's on. A part with no
/// gradient whose box has room for strips is a nine-slice, as a shadow's
/// cells are; one whose gradient runs straight across or down is strips
/// between its two ends, one row or column of them computed; a box without
/// room for them is computed whole.
///
/// # Errors
///
/// [`TooLarge`] where the cells would take more than the cache holds, and
/// for a gradient at a slant to the box's sides, most of whose pixels would
/// each be a cell of its own: nothing is drawn.
pub(crate) fn draw_formed(part: Formed, mut emit: impl FnMut(&Cells)) -> Result<(), TooLarge> {
    let Formed { fill, line, as_one } = part;
    let whole = Laid {
        fill: fill
            .filter(|(shape, _)| !shape.is_empty())
            .map(|(shape, shade)| (pass(shape_on_grid(&shape), None), shade)),
        line: (line.filter(|(outer, ..)| !outer.is_empty())).map(|(outer, inner, sides)| {
            (
                pass(shape_on_grid(&outer), Some(shape_on_grid(&inner))),
                sides,
            )
        }),
        as_one,
    };
    let passes = whole.passes();
    let Some(first) = passes.first() else {
        return Ok(());
    };
    let edges = passes.iter().fold(
        [
            first.shape.left,
            first.shape.top,
            first.shape.right,
            first.shape.bottom,
        ],
        |[left, top, right, bottom], pass| {
            [
                left.min(pass.shape.left),
                top.min(pass.shape.top),
                right.max(pass.shape.right),
                bottom.max(pass.shape.bottom),
            ]
        },
    );
    let floors = edges.map(f64::floor);
    // `as` saturates a shape that far out, which is not drawn anyway.
    let anchors = floors.map(|floor| floor as i32);
    let (width, height) = (floors[2] - floors[0], floors[3] - floors[1]);
    let by = (-floors[0], -floors[1]);
    let own = whole.mapped(|pass| pass.moved(by));
    let own = Laid {
        fill: own.fill.map(|(pass, shade)| (pass, shade.moved(by))),
        ..own
    };
    let (even, own) = match own.fill {
        Some((pass, shade)) => {
            let (even, shade) = shade.even(width, height).ok_or(TooLarge)?;
            let fill = Some((pass, shade));
            (even, Laid { fill, ..own })
        }
        None => (Even::Both, own),
    };
    let strips = own_cuts(&own.passes(), width, height).filter(|[cl, ct, cr, cb]| {
        let across = f64::from(*cl) < width + f64::from(*cr);
        let down = f64::from(*ct) < height + f64::from(*cb);
        match even {
            Even::Both => across && down,
            Even::Across => across,
            Even::Down => down,
        }
    });
    let mut key = Vec::with_capacity(64);
    let slices = match strips {
        Some(cuts) => {
            // `as` saturates as above.
            let real = (width as i32, height as i32);
            let (fr, fb) = far_edges(cuts, real, own.curve_needs(width, height));
            // The side the colours change along is the part's own.
            let ((fr, fb), kind, (less_x, less_y)) = match even {
                Even::Across => ((fr, real.1), 6, (width, 0.0)),
                Even::Down => ((real.0, fb), 7, (0.0, height)),
                Even::Both => ((fr, fb), 4, (width, height)),
            };
            key.push(kind);
            own.push(&mut key, less_x, less_y);
            key.extend([fr, fb].map(|v| u64::from(v.unsigned_abs())));
            cached(key, || {
                let grow = (f64::from(fr) - width, f64::from(fb) - height);
                let least = own.mapped(|pass| pass.stretched((width, height), grow));
                let grid = least.grid()?;
                // Cut past the last pixel, the side the colours change along
                // is all in the strips across it and the corners' patches.
                let [cl, ct, cr, cb] = cuts;
                let cuts = match even {
                    Even::Across => [cl, grid.bottom, cr, grid.bottom.saturating_sub(fb)],
                    Even::Down => [grid.right, ct, grid.right.saturating_sub(fr), cb],
                    Even::Both => cuts,
                };
                let [x, y, ..] = cuts;
                let centre = grid.at(x, y);
                Some(Slices::Nine(sliced(&grid, cuts, (fr, fb), centre)))
            })
        }
        None => {
            key.push(5);
            own.push(&mut key, 0.0, 0.0);
            cached(key, || {
                let grid = own.grid()?;
                Some(Slices::Whole(grid.joined(
                    (grid.left, grid.right),
                    (grid.top, grid.bottom),
                    (0, 0),
                )))
            })
        }
    };
    slices.ok_or(TooLarge)?.lay_out(anchors, &mut emit);
    Ok(())
}

#[cfg(test)]
mod tests;
