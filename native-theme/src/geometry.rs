//! Geometry of a part: edges, corners, strokes, shadows, transforms and the
//! pointer cursor.

use std::sync::Arc;

use super::color::Color;
use super::paint::Paint;

/// Four side lengths in logical pixels: padding, margins, insets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Edges {
    /// The top side.
    pub top: f32,
    /// The right side.
    pub right: f32,
    /// The bottom side.
    pub bottom: f32,
    /// The left side.
    pub left: f32,
}

impl Edges {
    /// Zero on every side.
    pub const ZERO: Self = Self {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    /// `v` on every side.
    #[must_use]
    pub const fn all(v: f32) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }

    /// `vertical` at the top and bottom, `horizontal` at the left and right.
    #[must_use]
    pub const fn symmetric(vertical: f32, horizontal: f32) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }

    /// Each side as given.
    #[must_use]
    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }
}

/// A part's corner radii and the curve that draws them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Corners {
    /// The radii.
    pub radius: CornerRadius,
    /// The curve.
    pub curve: CornerCurve,
}

impl Corners {
    /// Square corners.
    pub const NONE: Self = Self {
        radius: CornerRadius::None,
        curve: CornerCurve::Circular,
    };

    /// Circular corners of radius `r`.
    #[must_use]
    pub const fn uniform(r: f32) -> Self {
        Self {
            radius: CornerRadius::Uniform(r),
            curve: CornerCurve::Circular,
        }
    }

    /// Continuous (squircle) corners of radius `r`.
    #[must_use]
    pub const fn continuous(r: f32) -> Self {
        Self {
            radius: CornerRadius::Uniform(r),
            curve: CornerCurve::Continuous,
        }
    }

    /// Circular ends of half the part's shorter side.
    #[must_use]
    pub const fn pill() -> Self {
        Self {
            radius: CornerRadius::Pill,
            curve: CornerCurve::Circular,
        }
    }
}

/// The radii of a part's corners, in logical pixels.
///
/// Where the theme's painter is Qt's ([`LayoutMetrics::raster_rule`](crate::LayoutMetrics::raster_rule)
/// [`RasterRule::QtRaster`](crate::RasterRule::QtRaster)), a radius longer
/// than half a side of the box it rounds is cut to half that side on that
/// axis alone, the corner then a quarter ellipse, as Qt's `drawRoundedRect`
/// cuts it ([`QtPath::rounded_rect`](crate::QtPath::rounded_rect)), not
/// scaled on both axes as CSS scales it. The box is the outline, or a path
/// inside it ([`StrokeAlign`]), rounded at the radius less its distance from
/// the outline and cut to half its own sides. A connector's path builder
/// cuts it the same way there; where `raster_rule` is `None`, it fits an
/// over-long radius as its toolkit's own rounded box does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum CornerRadius {
    /// Square corners.
    #[default]
    None,
    /// One radius for every corner.
    Uniform(f32),
    /// A radius per corner.
    PerCorner {
        /// The top-left corner.
        top_left: f32,
        /// The top-right corner.
        top_right: f32,
        /// The bottom-right corner.
        bottom_right: f32,
        /// The bottom-left corner.
        bottom_left: f32,
    },
    /// Half the part's shorter side.
    Pill,
    /// The container's radius less `inset`, at least `min_radius`.
    Concentric {
        /// The distance from the container's edge.
        inset: f32,
        /// The smallest radius.
        min_radius: f32,
    },
}

/// The curve of a rounded corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum CornerCurve {
    /// A circular arc.
    #[default]
    Circular,
    /// A continuous-curvature (squircle) curve.
    Continuous,
}

/// The top-left corner that [`CornerCurve::Continuous`] draws at `radius` in
/// a box of `size` (its width and height, in logical pixels): three cubic
/// Bézier curves, each its start, two controls and end, running on from one
/// to the next from the left edge to the top edge, in logical pixels from
/// the box's corner. The other three corners are its mirror images.
///
/// The curve starts at 1.52866 radii along each edge, or in the middle of
/// the edge where that is nearer, the radius kept; a radius longer than half
/// the box's shorter side is cut to it, as the curve would leave the box.
/// Where the middle is nearer than 1.08849 radii, as in a pill, the published
/// curve runs on past the middle and comes back over it: the part past it is
/// cut off, so the corner starts in the middle but up to 0.0025 radii inside
/// the edge, where its mirror image begins. The corner never leaves its
/// quarter of the box and runs from one edge to the other without turning
/// back.
///
/// The curve without that cut gives the alpha of every corner pixel of macOS
/// 26's push button and unchecked check box, each in four sizes, within one
/// step of 255: `fit_corner.py` computed it (fits.md C1). This function, with
/// the cut, is compared with fewer of them: the upper rows of the regular and
/// the large check box, and the first three columns of the large push
/// button's pill, where the cut shows.
///
/// `None` where the radius or a side is not above 0, or a side is not
/// finite; an infinite radius is cut as any other that is too long.
#[must_use]
pub fn continuous_corner(radius: f32, size: [f32; 2]) -> Option<[[[f32; 2]; 4]; 3]> {
    let above_zero = |v: f32| v.is_finite() && v > 0.0;
    let [width, height] = size;
    if !(radius > 0.0 && above_zero(width) && above_zero(height)) {
        return None;
    }
    let radius = radius.min(width / 2.0).min(height / 2.0);
    let start = |side: f32| (side / 2.0 / radius).min(1.52866);
    let [a, b, c, d] = corner_end(start(width)).map(|[across, along]| [along, across]);
    let corner = [
        corner_end(start(height)),
        [
            [0.07491, 0.63149],
            [0.16906, 0.37282],
            [0.37282, 0.16906],
            [0.63149, 0.07491],
        ],
        [d, c, b, a],
    ];
    Some(corner.map(|curve| curve.map(|point| point.map(|v: f32| v * radius))))
}

/// The end of [`continuous_corner`] along one edge, in radii: its points
/// across and along the edge, from `start` along it to the corner's middle
/// curve.
fn corner_end(start: f32) -> [[f32; 2]; 4] {
    const CONTROLS: [f32; 2] = [1.08849, 0.86841];
    const JOIN: [f32; 2] = [0.07491, 0.63149];
    let [first, second] = CONTROLS;
    let curve = [[0.0, start], [0.0, first], [0.0, second], JOIN];
    if start >= first {
        return curve;
    }
    // Along the edge the curve is `start` at 0 and again at the smaller root of
    // `linear + square * t + cube * t * t`, whose discriminant is positive for a start from 1 to
    // `first`: there it is cut (de Casteljau).
    let linear = 3.0 * (first - start);
    let square = 3.0 * (start - 2.0 * first + second);
    let cube = JOIN[1] - start + 3.0 * (first - second);
    let root = (square * square - 4.0 * linear * cube).max(0.0).sqrt();
    let t = 2.0 * linear / (root - square);
    let between = |[x0, y0]: [f32; 2], [x1, y1]: [f32; 2]| [x0 + (x1 - x0) * t, y0 + (y1 - y0) * t];
    let [p0, p1, p2, p3] = curve;
    let (q0, q1, q2) = (between(p0, p1), between(p1, p2), between(p2, p3));
    let (r0, r1) = (between(q0, q1), between(q1, q2));
    [[between(r0, r1)[0], start], r1, q2, p3]
}

/// A part's outline.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stroke {
    /// No outline.
    #[default]
    None,
    /// One width and colour on every side.
    Uniform {
        /// The width, in logical pixels.
        width: f32,
        /// The colour.
        color: Color,
        /// How far the fill runs under it ([`StrokeAlign`]).
        align: StrokeAlign,
    },
    /// A width and paint per side.
    Complex(Arc<ComplexStroke>),
}

impl Stroke {
    /// One width and colour on every side, the fill under the whole of it.
    #[must_use]
    pub const fn uniform(width: f32, color: Color) -> Self {
        Self::Uniform {
            width,
            color,
            align: StrokeAlign::Inside,
        }
    }

    /// One width and colour on every side, the fill ending where `align`
    /// says.
    #[must_use]
    pub const fn uniform_aligned(width: f32, color: Color, align: StrokeAlign) -> Self {
        Self::Uniform {
            width,
            color,
            align,
        }
    }

    /// A width and paint per side, the fill ending where `align` says.
    #[must_use]
    pub fn sides(
        top: StrokeSide,
        right: StrokeSide,
        bottom: StrokeSide,
        left: StrokeSide,
        align: StrokeAlign,
    ) -> Self {
        Self::Complex(Arc::new(ComplexStroke {
            top,
            right,
            bottom,
            left,
            align,
        }))
    }

    /// The stroke a toolkit with one border colour draws.
    ///
    /// A per-side stroke whose four sides have one width and each a
    /// [`Paint::Solid`] paint (any alpha), at least three of the four colours
    /// equal, gives [`Stroke::Uniform`] of that width and colour in the
    /// stroke's alignment. Every other stroke, [`Stroke::None`] and
    /// [`Stroke::Uniform`] included, gives a clone of itself (a
    /// [`Stroke::Complex`] clone is an `Arc` clone). A side painted as layers
    /// ([`Paint::Complex`], even one solid layer) or [`Paint::None`] does not
    /// reduce. Four equal sides reduce to that colour. Four sides of width 0,
    /// whatever their paints, reduce to a uniform width-0 stroke, drawn as
    /// none, in the first solid colour among them, else transparent.
    #[must_use]
    pub fn prevailing(&self) -> Self {
        let Self::Complex(sides) = self else {
            return self.clone();
        };
        let four = [&sides.top, &sides.right, &sides.bottom, &sides.left];
        if four.iter().all(|side| side.width == 0.0) {
            let color = four.iter().find_map(|side| match side.paint {
                Paint::Solid(color) => Some(color),
                _ => None,
            });
            return Self::Uniform {
                width: 0.0,
                color: color.unwrap_or(Color::TRANSPARENT),
                align: sides.align,
            };
        }
        let width = sides.top.width;
        let solid = |side: &StrokeSide| match side.paint {
            Paint::Solid(color) if side.width == width => Some(color),
            _ => None,
        };
        let (Some(top), Some(right), Some(bottom), Some(left)) = (
            solid(&sides.top),
            solid(&sides.right),
            solid(&sides.bottom),
            solid(&sides.left),
        ) else {
            return self.clone();
        };
        let colors = [top, right, bottom, left];
        colors
            .iter()
            .find(|color| colors.iter().filter(|other| other == color).count() >= 3)
            .map_or_else(
                || self.clone(),
                |&color| Self::Uniform {
                    width,
                    color,
                    align: sides.align,
                },
            )
    }
}

/// The sides of a [`Stroke::Complex`]; made by [`Stroke::sides`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ComplexStroke {
    /// The top side.
    pub top: StrokeSide,
    /// The right side.
    pub right: StrokeSide,
    /// The bottom side.
    pub bottom: StrokeSide,
    /// The left side.
    pub left: StrokeSide,
    /// How far the fill runs under it ([`StrokeAlign`]).
    pub align: StrokeAlign,
}

/// One side of a [`ComplexStroke`].
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct StrokeSide {
    /// The width, in logical pixels.
    pub width: f32,
    /// The paint.
    pub paint: Paint,
}

/// How far a part's fill runs under its stroke.
///
/// The stroke lies at one place whatever its alignment: a band of its width
/// centred on its centre line, which lies
/// [`stroke_inset`](crate::PartStyle::stroke_inset) inside the part's
/// outline (its box rounded by its corners), half the width where that is
/// unstated, the band then along the inside of the outline. Where
/// `stroke_inset` is less than half the width, the band reaches outside the
/// box by the difference, unless the part's
/// [`clip`](crate::PartStyle::clip) cuts it; layout reserves no room for it.
/// No alignment and
/// no inset moves layout: the part's padding starts the stroke's width
/// inside the outline. The alignment names the stroke's place against the
/// edge of the fill; the stroke is painted over the fill.
///
/// Under an opaque stroke the three paint the same picture on every pixel
/// the stroke covers whole. They differ where a translucent stroke shows
/// what is under it, and on the pixels a stroke covers partly, the rim of a
/// round corner: there [`Inside`](Self::Inside) shows the fill through the
/// rest of the pixel, [`Center`](Self::Center) and
/// [`Outside`](Self::Outside) what lies behind the part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum StrokeAlign {
    /// The stroke lies inside the fill: the fill covers the whole outline,
    /// under the whole stroke, its corners' radii the outline's (CSS
    /// `background-clip: border-box`).
    #[default]
    Inside,
    /// The stroke is centred on the fill's edge: the fill ends at the
    /// stroke's centre line ([`PartStyle::stroke_inset`](crate::PartStyle::stroke_inset),
    /// half the width where unstated), its corners' radii less by that
    /// inset, not below 0 (one path painted with a brush and a pen, as Qt's
    /// painter does).
    Center,
    /// The stroke lies round the fill: the fill ends at the stroke's inner
    /// edge, the whole width inside the outline where the inset is unstated,
    /// its corners' radii less by that distance, not below 0 (CSS
    /// `background-clip: padding-box`).
    Outside,
}

/// One shadow of a part.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct ShadowLayer {
    /// The horizontal offset, in logical pixels.
    pub offset_x: f32,
    /// The vertical offset, in logical pixels.
    pub offset_y: f32,
    /// The blur radius, in logical pixels.
    pub blur: f32,
    /// The spread, in logical pixels.
    pub spread: f32,
    /// The colour.
    pub color: Color,
    /// Whether the shadow lies inside the part. It then lies inside the
    /// part's line, and its offset, blur and spread count from that line's
    /// inner edge, not from the outline (CSS `box-shadow`'s `inset`): with a
    /// line 1 wide at the foot, a vertical offset of −1 with no blur colours
    /// the row above the line.
    pub inset: bool,
}

/// A 2D transform of a part about an origin.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct Transform {
    /// The horizontal and vertical scale.
    pub scale: [f32; 2], // default [1.0, 1.0]
    /// The rotation, in degrees.
    pub rotation_deg: f32, // default 0.0
    /// The translation, in logical pixels.
    pub translation: [f32; 2], // default [0.0, 0.0]
    /// The origin, normalised to the part.
    pub origin: [f32; 2], // normalized [0.5, 0.5]
}

impl Transform {
    /// No transform.
    pub const IDENTITY: Self = Self {
        scale: [1.0, 1.0],
        rotation_deg: 0.0,
        translation: [0.0, 0.0],
        origin: [0.5, 0.5],
    };

    /// Whether this transform changes nothing: unit scale, no rotation and
    /// no translation (the origin then does not matter).
    #[must_use]
    pub fn is_identity(&self) -> bool {
        self.scale == Self::IDENTITY.scale
            && self.rotation_deg == Self::IDENTITY.rotation_deg
            && self.translation == Self::IDENTITY.translation
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// The pointer cursor over a part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Cursor {
    /// The platform's default arrow.
    #[default]
    Default,
    /// A pointing hand.
    Pointer,
    /// A text beam.
    Text,
    /// An open hand.
    Grab,
    /// A closed hand.
    Grabbing,
    /// Column resize.
    ColResize,
    /// Row resize.
    RowResize,
    /// Not allowed.
    NotAllowed,
    /// Busy in the background.
    Progress,
}

#[cfg(test)]
mod tests {
    use super::super::paint::{BlendMode, PaintLayer};
    use super::*;

    /// How much of each pixel of one row lies inside the corner, the pixels
    /// one unit wide, 32 lines read in the row.
    fn covered<const N: usize>(corner: [[[f32; 2]; 4]; 3], row: usize) -> [f32; N] {
        let points: Vec<[f32; 2]> = corner
            .iter()
            .flat_map(|[a, b, c, d]| {
                (0..=64u8).map(move |i| {
                    let t = f32::from(i) / 64.0;
                    let u = 1.0 - t;
                    [0, 1].map(|k| {
                        u * u * u * a[k]
                            + 3.0 * u * u * t * b[k]
                            + 3.0 * u * t * t * c[k]
                            + t * t * t * d[k]
                    })
                })
            })
            .collect();
        let mut pixels = [0.0; N];
        for line in 0..32u8 {
            let y = row as f32 + (f32::from(line) + 0.5) / 32.0;
            let mut edge = 0.0;
            for pair in points.windows(2) {
                let [[x0, y0], [x1, y1]] = [pair[0], pair[1]];
                if y0 >= y && y > y1 {
                    edge = x0 + (x1 - x0) * (y0 - y) / (y0 - y1);
                }
            }
            for (x, pixel) in pixels.iter_mut().enumerate() {
                *pixel += (x as f32 + 1.0 - edge).clamp(0.0, 1.0) / 32.0;
            }
        }
        pixels
    }

    /// The unchecked check box of macOS 26, black at alpha 25/255, at two
    /// pixels a point: the upper rows of its top-left quarter as captured
    /// (os-probe run 51618929382, fits.md C1), the regular one of 16 points
    /// at a radius of 5.5 and the large one of 18 at 6.5. A circle differs by
    /// 4 and 5 steps there, the published path, which cuts the radius in so
    /// small a box, by 6 and 13.
    #[test]
    fn the_continuous_corner_is_macos_26_s() {
        let regular: [[i16; 16]; 7] = [
            [0, 0, 0, 0, 0, 0, 1, 8, 14, 18, 21, 23, 24, 25, 25, 25],
            [0, 0, 0, 0, 1, 13, 24, 25, 25, 25, 25, 25, 25, 25, 25, 25],
            [0, 0, 0, 3, 20, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25],
            [0, 0, 3, 23, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25],
            [0, 1, 20, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25],
            [
                0, 13, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25,
            ],
            [
                1, 24, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25,
            ],
        ];
        let large: [[i16; 18]; 5] = [
            [0, 0, 0, 0, 0, 0, 0, 0, 2, 8, 14, 18, 21, 23, 24, 24, 25, 25],
            [
                0, 0, 0, 0, 0, 0, 6, 18, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25,
            ],
            [
                0, 0, 0, 0, 1, 15, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25,
            ],
            [
                0, 0, 0, 2, 20, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25,
            ],
            [
                0, 0, 1, 20, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25,
            ],
        ];
        fn compare<const N: usize>(seen: &[[i16; N]], radius: f32) {
            let side = 2.0 * N as f32;
            let corner = continuous_corner(radius, [side; 2]);
            assert!(corner.is_some());
            for (y, seen) in seen.iter().enumerate() {
                let drawn: [f32; N] = corner.map_or([0.0; N], |corner| covered(corner, y));
                for (x, (drawn, seen)) in drawn.into_iter().zip(seen).enumerate() {
                    let off = ((drawn * 25.0).round() - f32::from(*seen)).abs();
                    assert!(off <= 1.0, "{side} [{x}, {y}]: {drawn} against {seen}");
                }
            }
        }
        compare(&regular, 11.0);
        compare(&large, 13.0);
    }

    /// The large push button of macOS 26, a pill 69 by 28 points at two
    /// pixels a point, black at alpha 20/255: its first three columns from
    /// the seventeenth row down to the middle (the same run, `push-large`).
    /// With the first control held at the middle instead of the curve cut
    /// there, the last rows differ by 3.
    #[test]
    fn the_continuous_corner_is_macos_26_s_in_a_pill() {
        let seen: [[i16; 3]; 12] = [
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
        let corner = continuous_corner(28.0, [138.0, 56.0]);
        assert!(corner.is_some());
        for (y, seen) in seen.iter().enumerate() {
            let drawn: [f32; 3] = corner.map_or([0.0; 3], |corner| covered(corner, 16 + y));
            for (drawn, seen) in drawn.into_iter().zip(seen) {
                let off = ((drawn * 20.0).round() - f32::from(*seen)).abs();
                assert!(off <= 1.0, "row {}: {drawn} against {seen}", 16 + y);
            }
        }
    }

    /// Every sample of the corner lies further from the left edge and nearer
    /// to the top one than the sample before it, inside its quarter of the
    /// box: a curve that turned back put two samples of egui's outline on one
    /// point, and the shape had no fill. The boxes are pills, where the
    /// published curve runs past the middle, and ones with a little more room
    /// than a pill.
    #[test]
    fn the_continuous_corner_never_turns_back() {
        for (radius, size) in [
            (14.0, [80.0, 28.0]),
            (14.0, [28.0, 80.0]),
            (9.0, [18.0, 18.0]),
            (20.0, [100.0, 20.0]),
            (10.0, [20.5, 21.0]),
            (10.0, [21.7, 21.8]),
            (10.0, [24.0, 40.0]),
            (6.0, [65.0, 24.0]),
        ] {
            let corner = continuous_corner(radius, size);
            assert!(corner.is_some(), "{radius} in {size:?}");
            let [width, height] = size;
            let mut last: Option<[f32; 2]> = None;
            for [a, b, c, d] in corner.into_iter().flatten() {
                for i in 0..=32u8 {
                    let t = f32::from(i) / 32.0;
                    let u = 1.0 - t;
                    let [x, y] = [0, 1].map(|k| {
                        u * u * u * a[k]
                            + 3.0 * u * u * t * b[k]
                            + 3.0 * u * t * t * c[k]
                            + t * t * t * d[k]
                    });
                    let inside = x >= 0.0 && y >= 0.0 && x <= width / 2.0 && y <= height / 2.0;
                    assert!(inside, "{radius} in {size:?}: [{x}, {y}]");
                    // A curve ends where the next one starts.
                    if let Some([x0, y0]) = last.filter(|_| i > 0) {
                        assert!(
                            x >= x0 && y <= y0 && [x, y] != [x0, y0],
                            "{radius} in {size:?}: [{x}, {y}] after [{x0}, {y0}]"
                        );
                    }
                    last = Some([x, y]);
                }
            }
        }
    }

    /// The corner stays in its box: it starts in the middle of a short edge,
    /// the radius cut to half the shorter side, an infinite one too, which
    /// otherwise drew no corner at all; nothing is drawn from a radius or a
    /// side that is none.
    #[test]
    fn the_continuous_corner_fits_its_box() {
        let ends = |radius, size| {
            continuous_corner(radius, size).map(|[first, _, last]| [first[0][1], last[3][0]])
        };
        assert_eq!(ends(10.0, [100.0, 100.0]), Some([15.2866; 2]));
        assert_eq!(ends(10.0, [100.0, 24.0]), Some([12.0, 15.2866]));
        assert_eq!(ends(20.0, [100.0, 20.0]), Some([10.0, 15.2866]));
        assert_eq!(
            continuous_corner(f32::INFINITY, [100.0, 20.0]),
            continuous_corner(10.0, [100.0, 20.0])
        );
        for (radius, side) in [
            (0.0, 10.0),
            (f32::NAN, 10.0),
            (4.0, 0.0),
            (4.0, -1.0),
            (4.0, f32::INFINITY),
        ] {
            assert_eq!(continuous_corner(radius, [side, 10.0]), None);
        }
    }

    #[test]
    fn constructors() -> Result<(), String> {
        assert_eq!(Edges::all(2.0), Edges::new(2.0, 2.0, 2.0, 2.0));
        assert_eq!(Edges::symmetric(1.0, 3.0), Edges::new(1.0, 3.0, 1.0, 3.0));
        assert_eq!(Edges::default(), Edges::ZERO);
        assert_eq!(Corners::default(), Corners::NONE);
        assert_eq!(Corners::continuous(4.0).curve, CornerCurve::Continuous);
        assert_eq!(Corners::uniform(4.0).radius, CornerRadius::Uniform(4.0));
        assert_eq!(Corners::pill().radius, CornerRadius::Pill);
        assert_eq!(
            Stroke::uniform(1.0, Color::BLACK),
            Stroke::uniform_aligned(1.0, Color::BLACK, StrokeAlign::Inside)
        );
        let side = StrokeSide {
            width: 1.0,
            paint: Paint::solid(Color::BLACK),
        };
        let Stroke::Complex(sides) = Stroke::sides(
            side.clone(),
            StrokeSide::default(),
            side.clone(),
            StrokeSide::default(),
            StrokeAlign::Outside,
        ) else {
            return Err("Stroke::sides must give Stroke::Complex".to_owned());
        };
        assert_eq!(sides.top, side);
        assert_eq!(sides.right, StrokeSide::default());
        assert_eq!(sides.align, StrokeAlign::Outside);
        Ok(())
    }

    fn solid_side(width: f32, color: Color) -> StrokeSide {
        StrokeSide {
            width,
            paint: Paint::solid(color),
        }
    }

    fn four(sides: [StrokeSide; 4], align: StrokeAlign) -> Stroke {
        let [top, right, bottom, left] = sides;
        Stroke::sides(top, right, bottom, left, align)
    }

    #[test]
    fn prevailing_reduces_three_equal_solid_sides_of_one_width() {
        let main = Color::WHITE;
        let edge = Color::BLACK.with_alpha(0.5);
        for odd in 0..4 {
            let sides =
                std::array::from_fn(|i| solid_side(2.0, if i == odd { edge } else { main }));
            assert_eq!(
                four(sides, StrokeAlign::Outside).prevailing(),
                Stroke::uniform_aligned(2.0, main, StrokeAlign::Outside),
                "odd side {odd}"
            );
        }
    }

    #[test]
    fn prevailing_reduces_four_equal_sides_and_four_zero_widths() {
        let equal = four(
            std::array::from_fn(|_| solid_side(1.0, Color::BLACK)),
            StrokeAlign::Center,
        );
        assert_eq!(
            equal.prevailing(),
            Stroke::uniform_aligned(1.0, Color::BLACK, StrokeAlign::Center)
        );
        let zero = four(
            std::array::from_fn(|_| solid_side(0.0, Color::BLACK)),
            StrokeAlign::Inside,
        );
        assert_eq!(zero.prevailing(), Stroke::uniform(0.0, Color::BLACK));
    }

    #[test]
    fn prevailing_reduces_four_zero_widths_whatever_their_paints() {
        let (a, b) = (Color::WHITE, Color::BLACK);
        let unpainted = StrokeSide::default();
        let layered = StrokeSide {
            width: 0.0,
            paint: Paint::layers(vec![PaintLayer::Solid {
                color: a,
                blend: BlendMode::Normal,
            }]),
        };
        let solid = |color| solid_side(0.0, color);
        for (sides, color) in [
            ([solid(a), solid(a), solid(b), solid(b)], a),
            ([unpainted.clone(), layered, solid(b), solid(a)], b),
            (
                std::array::from_fn(|_| unpainted.clone()),
                Color::TRANSPARENT,
            ),
        ] {
            assert_eq!(
                four(sides, StrokeAlign::Outside).prevailing(),
                Stroke::uniform_aligned(0.0, color, StrokeAlign::Outside)
            );
        }
    }

    #[test]
    fn prevailing_leaves_other_per_side_strokes() {
        let a = Color::WHITE;
        let b = Color::BLACK;
        let two_two = four(
            [
                solid_side(1.0, a),
                solid_side(1.0, a),
                solid_side(1.0, b),
                solid_side(1.0, b),
            ],
            StrokeAlign::Inside,
        );
        let unequal_widths = four(
            [
                solid_side(1.0, a),
                solid_side(1.0, a),
                solid_side(2.0, a),
                solid_side(1.0, a),
            ],
            StrokeAlign::Inside,
        );
        let layered = four(
            [
                solid_side(1.0, a),
                solid_side(1.0, a),
                StrokeSide {
                    width: 1.0,
                    paint: Paint::layers(vec![PaintLayer::Solid {
                        color: a,
                        blend: BlendMode::Normal,
                    }]),
                },
                solid_side(1.0, a),
            ],
            StrokeAlign::Inside,
        );
        let unpainted = four(
            [
                solid_side(1.0, a),
                solid_side(1.0, a),
                StrokeSide {
                    width: 1.0,
                    paint: Paint::None,
                },
                solid_side(1.0, a),
            ],
            StrokeAlign::Inside,
        );
        let track = four(
            [
                StrokeSide::default(),
                StrokeSide::default(),
                StrokeSide::default(),
                solid_side(1.0, a),
            ],
            StrokeAlign::Inside,
        );
        for stroke in [two_two, unequal_widths, layered, unpainted, track] {
            assert_eq!(stroke.prevailing(), stroke);
        }
    }

    #[test]
    fn prevailing_leaves_none_and_uniform() {
        assert_eq!(Stroke::None.prevailing(), Stroke::None);
        let uniform = Stroke::uniform_aligned(3.0, Color::WHITE, StrokeAlign::Outside);
        assert_eq!(uniform.prevailing(), uniform);
    }

    #[test]
    fn transform_identity() {
        assert_eq!(Transform::default(), Transform::IDENTITY);
        assert!(Transform::IDENTITY.is_identity());
        let moved_origin = Transform {
            origin: [0.0, 0.0],
            ..Transform::IDENTITY
        };
        assert!(moved_origin.is_identity());
        let scaled = Transform {
            scale: [2.0, 1.0],
            ..Transform::IDENTITY
        };
        assert!(!scaled.is_identity());
    }
}
