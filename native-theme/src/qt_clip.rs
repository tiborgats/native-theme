//! The painter clip Qt's raster engine holds after `setClipRect` and `setClipPath`
//! ([`QtClip`]): a rectangle of whole device pixels, or spans of coverage row by row, and the
//! rule that makes a clip path seen through a narrower clip a rectangle.
//!
//! Implemented from a behavioural description (clean room, D10) of Qt 6.12.1's raster paint
//! engine, the path fill description's third part (section 6) and its vectors W
//! (`tests/vectors/qt_path_fill_4.txt`) alone; no code taken from Qt.

use crate::qt_path::{QtFillRule, QtPath, QtPathCoverage, qt_clip_coverage, qt_clip_rect};
use crate::qt_rect::DevicePixels;

/// One run of one coverage along a device row: its row, first and last column and coverage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    y: i64,
    first: i64,
    last: i64,
    coverage: u8,
}

/// The clip's form (the third part, 6.1).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Form {
    /// A rectangle set as one: one span of 255 per row over its columns for a later clip path.
    Rect(DevicePixels),
    /// A rectangle the test made of spans (6.2 step 4), which it keeps for a later clip path
    /// (6.3).
    Tested(DevicePixels, Vec<Span>),
    /// A tested rectangle met with a rectangle: what a later clip path meets is not described.
    Met(DevicePixels),
    /// Spans, in row order and from left to right in a row.
    Spans(Vec<Span>),
}

/// A painter clip as Qt 6.12.1's raster engine holds it (the path fill description's third
/// part, section 6): a rectangle of whole device pixels, inside which a drawing keeps its
/// coverage, or spans, each a run of one coverage along a row, under which a drawing's coverage
/// is scaled ([`crate::qt_clip_coverage`]).
///
/// Start from [`QtClip::rect`] (the whole device, a system clip of one rectangle, or
/// `setClipRect`), then meet it with each later clip ([`QtClip::with_rect`],
/// [`QtClip::with_path`]); `setClipPath` that replaces the clip meets the base clip, the system
/// clip or the device. Both take whole device pixels: for `setClipRect(QRectF)` under a scale
/// and an offset the caller takes them from [`crate::qt_clip_rect`] of the rectangle's path
/// ([`QtPath::add_rect`]), each mapped corner rounded half away from zero, as Qt clips (its
/// `setClipRect(QRectF)` and `setClipPath` of that path gave one image in 3,000 of 3,000
/// drawings through Qt 6.12.1 for this crate, scales 0.5 to 2, offsets 0 to 0.75, the hint on
/// and off, a third of them with corners on half pixels). An antialiased clip path is rasterised, its runs (neighbouring pixels of
/// one coverage) met with the current clip's spans, each overlap a span of the two coverages'
/// product; where then every row from the first span's to the last holds one span, all over the
/// same columns, the clip is that rectangle and every pixel in it counts as 255, a partly
/// covered row too (so a rounded clip path wider than the device, or than a narrower clip
/// before it, is a rectangle there). Such a rectangle keeps its spans: a later clip path meets
/// them at their own coverages, a later rectangle the rectangle. Checked on the 11 clips of the
/// description's vectors W, every pixel.
///
/// A clip path's antialiasing is the `Antialiasing` hint of the drawing made through it, not
/// the hint at `setClipPath` (measured by the strict review of round 35: a clip path set with
/// the hint on left a drawing with it off no partly covered pixel, one set with the hint off
/// gave a drawing with it on the antialiased clip). The spans here are the antialiased clip's,
/// so the coverage [`QtClip::at`] gives holds for drawings with the hint on; a drawing with the
/// hint off ([`crate::qt_fill_rect`] not antialiased, [`crate::qt_aliased_rect`]) through a
/// clip that is not a rectangle is not covered.
///
/// Not covered: the rasteriser hands its runs over in batches of 256 and merges a run only with
/// the one before it in its batch, so a row whose runs straddle a batch keeps two there (the
/// description read it, not drawn): the clip takes every row's runs merged. A rectangle met with
/// spans, and a clip path met with a tested rectangle that a rectangle cut since, are not
/// described (`None`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QtClip {
    form: Form,
}

impl QtClip {
    /// The rectangle `pixels` as a clip: the whole device, a system clip of one rectangle, or a
    /// `setClipRect` that replaces the clip.
    #[must_use]
    pub const fn rect(pixels: DevicePixels) -> Self {
        Self {
            form: Form::Rect(pixels),
        }
    }

    /// The clip met with the rectangle `pixels` (`setClipRect` intersecting it, or a clip path
    /// [`crate::qt_clip_rect`] takes): the two rectangles' overlap in whole pixels. `None` where
    /// the clip is spans, which the description does not cover.
    #[must_use]
    pub fn with_rect(&self, pixels: DevicePixels) -> Option<Self> {
        let form = match &self.form {
            Form::Rect(r) => Form::Rect(meet(*r, pixels)),
            Form::Tested(r, _) | Form::Met(r) => Form::Met(meet(*r, pixels)),
            Form::Spans(_) => return None,
        };
        Some(Self { form })
    }

    /// The clip met with `setClipPath(path)` by `rule` under
    /// `QTransform(scale, 0, 0, scale, offset[0], offset[1])`, rasterised in the command's device
    /// rectangle `device` (the system clip's box in the device, or the device): a rectangle path
    /// as [`crate::qt_clip_rect`] takes it ([`QtClip::with_rect`]); any other path antialiased,
    /// its fill's runs ([`crate::qt_fill_path`]) met with the clip's spans, then made a
    /// rectangle where the test holds ([`QtClip`]). `None` where [`QtClip::with_rect`],
    /// [`crate::qt_clip_rect`] or [`crate::qt_fill_path`] is, and where the clip is a tested
    /// rectangle a rectangle cut since.
    #[must_use]
    pub fn with_path(
        &self,
        path: &QtPath,
        rule: QtFillRule,
        scale: f64,
        offset: [f64; 2],
        device: DevicePixels,
    ) -> Option<Self> {
        if crate::qt_path::rectangle_path(path).is_some() {
            return self.with_rect(qt_clip_rect(path, scale, offset, device)?);
        }
        if matches!(self.form, Form::Met(_)) {
            return None;
        }
        let fill = crate::qt_path::qt_fill_path(path, rule, scale, offset, device)?;
        let mut spans = Vec::new();
        for run in runs(&fill) {
            let within = |s: &Span| s.first.max(run.first) <= s.last.min(run.last);
            let met = |s: &Span| Span {
                y: run.y,
                first: s.first.max(run.first),
                last: s.last.min(run.last),
                coverage: qt_clip_coverage(run.coverage, s.coverage),
            };
            match &self.form {
                Form::Rect(r) => {
                    let whole = Span {
                        y: run.y,
                        first: r.left,
                        last: r.right,
                        coverage: 255,
                    };
                    if r.top <= run.y && run.y <= r.bottom && within(&whole) {
                        spans.push(met(&whole));
                    }
                }
                Form::Tested(_, kept) | Form::Spans(kept) => {
                    let from = kept.partition_point(|s| s.y < run.y);
                    let row = kept.iter().skip(from).take_while(|s| s.y == run.y);
                    spans.extend(row.filter(|s| within(s)).map(met));
                }
                Form::Met(_) => return None,
            }
        }
        Some(Self {
            form: tested(spans),
        })
    }

    /// The rectangle the clip is, where it is one: set as one, met with one, or made one by the
    /// test.
    #[must_use]
    pub fn rectangle(&self) -> Option<DevicePixels> {
        match self.form {
            Form::Rect(r) | Form::Tested(r, _) | Form::Met(r) => Some(r),
            Form::Spans(_) => None,
        }
    }

    /// The clip's coverage, of 255, at the pixel at column `x`, row `y`: 255 inside a rectangle,
    /// a span's coverage where the clip is spans, nothing (0) elsewhere. A drawing's coverage
    /// there is [`crate::qt_clip_coverage`] of the two, for a drawing with the `Antialiasing`
    /// hint on: under a clip of spans a drawing with it off is not covered ([`QtClip`]).
    #[must_use]
    pub fn at(&self, x: i64, y: i64) -> u8 {
        let inside = match &self.form {
            Form::Rect(r) | Form::Tested(r, _) | Form::Met(r) => r.contains(x, y).then_some(255),
            Form::Spans(spans) => {
                let from = spans.partition_point(|s| (s.y, s.last) < (y, x));
                spans
                    .get(from)
                    .filter(|s| s.y == y && s.first <= x)
                    .map(|s| s.coverage)
            }
        };
        match inside {
            Some(coverage) => coverage,
            None => OUTSIDE,
        }
    }

    /// The box of the clip's pixels, the box a drawing under it is cut to (the second part,
    /// 4.3); empty where the clip holds none.
    #[must_use]
    pub fn bounding_box(&self) -> DevicePixels {
        match &self.form {
            Form::Rect(r) | Form::Tested(r, _) | Form::Met(r) => *r,
            Form::Spans(spans) => {
                let boxed = spans
                    .iter()
                    .map(|s| DevicePixels::new(s.first, s.y, s.last, s.y))
                    .reduce(|a, b| {
                        DevicePixels::new(
                            a.left.min(b.left),
                            a.top.min(b.top),
                            a.right.max(b.right),
                            a.bottom.max(b.bottom),
                        )
                    });
                match boxed {
                    Some(b) => b,
                    None => nothing(),
                }
            }
        }
    }
}

/// The coverage of a pixel outside the clip: nothing of a drawing is kept there.
const OUTSIDE: u8 = 0;

/// The empty box.
const fn nothing() -> DevicePixels {
    DevicePixels {
        left: 0,
        top: 0,
        right: -1,
        bottom: -1,
    }
}

/// The overlap of two boxes, empty where they do not meet.
fn meet(a: DevicePixels, b: DevicePixels) -> DevicePixels {
    let met = DevicePixels::new(
        a.left.max(b.left),
        a.top.max(b.top),
        a.right.min(b.right),
        a.bottom.min(b.bottom),
    );
    if met.is_empty() { nothing() } else { met }
}

/// The runs of a fill row by row (6.2 step 2): neighbouring pixels of one coverage above 0, left
/// to right.
fn runs(fill: &QtPathCoverage) -> Vec<Span> {
    let p = fill.pixels;
    let mut out: Vec<Span> = Vec::new();
    for y in p.top..=p.bottom {
        for x in p.left..=p.right {
            let Some(coverage) = fill.at(x, y).filter(|&c| c > 0) else {
                continue;
            };
            match out.last_mut() {
                Some(run)
                    if run.y == y
                        && run.last.checked_add(1) == Some(x)
                        && run.coverage == coverage =>
                {
                    run.last = x;
                }
                _ => out.push(Span {
                    y,
                    first: x,
                    last: x,
                    coverage,
                }),
            }
        }
    }
    out
}

/// The clip `spans` make (6.2 step 4): the rectangle of the first span's columns over its rows
/// where every row from the first span's to the last holds one span over those columns, the
/// spans kept; else the spans.
fn tested(spans: Vec<Span>) -> Form {
    let Some(&first) = spans.first() else {
        return Form::Spans(spans);
    };
    let one_per_row = spans
        .iter()
        .zip(first.y..)
        .all(|(s, y)| s.y == y && s.first == first.first && s.last == first.last);
    match spans.last() {
        Some(last) if one_per_row => Form::Tested(
            DevicePixels::new(first.first, first.y, first.last, last.y),
            spans,
        ),
        _ => Form::Spans(spans),
    }
}
