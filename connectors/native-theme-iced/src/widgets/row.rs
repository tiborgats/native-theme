//! The row painter (spec I8): a row of a list, a drop-down's list or a
//! side bar by its state, its fill, margin, corners and line cut by the
//! view; and a label shortened with "…" to the room it is given.

use iced_core::text::{self, Difference, paragraph};
use iced_core::{Color, Rectangle};
use native_theme::{PartStated, PartStyle, TextStyle};

use crate::paint::{Look, paint_part};
use crate::{Mapped, text_color_of};

/// The ellipsis a shortened label ends in.
const ELLIPSIS: &str = "\u{2026}";

/// `over` with each of its fill, stroke, corners, shadows and margin
/// sides that it leaves unstated taken from `under`, where `under` states
/// it: a row's own part over the part it looks as where it states
/// nothing.
pub(crate) fn merged(over: &PartStyle, under: &PartStyle) -> PartStyle {
    let mut part = over.clone();
    let take = |bit: PartStated| !over.stated.contains(bit) && under.stated.contains(bit);
    if take(PartStated::FILL) {
        part.fill = under.fill.clone();
        part.stated |= PartStated::FILL;
    }
    if take(PartStated::STROKE) {
        part.stroke = under.stroke.clone();
        part.stated |= PartStated::STROKE;
    }
    if take(PartStated::CORNERS) {
        part.corners = under.corners;
        part.stated |= PartStated::CORNERS;
    }
    if take(PartStated::SHADOWS) {
        part.shadows = under.shadows.clone();
        part.stated |= PartStated::SHADOWS;
    }
    if take(PartStated::MARGIN_TOP) {
        part.margin.top = under.margin.top;
        part.stated |= PartStated::MARGIN_TOP;
    }
    if take(PartStated::MARGIN_RIGHT) {
        part.margin.right = under.margin.right;
        part.stated |= PartStated::MARGIN_RIGHT;
    }
    if take(PartStated::MARGIN_BOTTOM) {
        part.margin.bottom = under.margin.bottom;
        part.stated |= PartStated::MARGIN_BOTTOM;
    }
    if take(PartStated::MARGIN_LEFT) {
        part.margin.left = under.margin.left;
        part.stated |= PartStated::MARGIN_LEFT;
    }
    part
}

/// What [`paint_row`] draws of a row in one state, read once from its part
/// ([`RowLook::of`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RowLook {
    /// The highlight's fill, line, corners and shadows.
    look: Look,
    /// The margin between the row's edge and its highlight, top, right,
    /// bottom, left, on each side the part states one.
    margin: [Option<f32>; 4],
    /// Whether the part states its corners: then the whole highlight is
    /// drawn, rounded by them, and the view's clip cuts it.
    pub(crate) corners: bool,
    /// The label's colour, where its text style states one.
    text: Option<Color>,
}

impl RowLook {
    /// The look of the row `part` at `home`, its label `label`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] at `home` where the part states a value the
    /// painter cannot draw ([`Look::of`]).
    pub(crate) fn of(
        part: &PartStyle,
        home: &'static str,
        label: Option<&TextStyle>,
    ) -> Mapped<Self> {
        let side = |bit: PartStated, v: f32| part.stated.contains(bit).then_some(v);
        let m = &part.margin;
        Ok(Self {
            look: Look::of(part, home, None)?,
            margin: [
                side(PartStated::MARGIN_TOP, m.top),
                side(PartStated::MARGIN_RIGHT, m.right),
                side(PartStated::MARGIN_BOTTOM, m.bottom),
                side(PartStated::MARGIN_LEFT, m.left),
            ],
            corners: part.stated.contains(PartStated::CORNERS),
            text: label.and_then(text_color_of),
        })
    }

    /// The label's colour, where its style states one.
    pub(crate) fn text(&self) -> Option<Color> {
        self.text
    }

    /// `row` inset by the margin on each side the part states one, as wide
    /// and as tall as `row` on a side it leaves unstated; no less than
    /// empty.
    pub(crate) fn highlight_box(&self, row: Rectangle) -> Rectangle {
        let [top, right, bottom, left] = self.margin;
        let mut inset = row;
        if let Some(top) = top {
            inset.y += top;
            inset.height -= top;
        }
        if let Some(bottom) = bottom {
            inset.height -= bottom;
        }
        if let Some(left) = left {
            inset.x += left;
            inset.width -= left;
        }
        if let Some(right) = right {
            inset.width -= right;
        }
        inset.width = inset.width.max(0.0);
        inset.height = inset.height.max(0.0);
        inset
    }
}

/// `radius` on the corners `[top_left, top_right, bottom_right,
/// bottom_left]` marks, square on the others.
fn rounded_at(radius: f32, marks: [bool; 4]) -> [f32; 4] {
    marks.map(|rounded| if rounded { radius } else { 0.0 })
}

/// The part of `row` that `view` shows and its corners: rounded by
/// `radius` where they meet a corner of `frame`, the frame's inside, square
/// elsewhere; `None` where the view shows none of it. An edge meets the
/// frame's within half a pixel: a scrolled view rounds its translation to
/// whole pixels (iced_widget 0.14.2 `src/scrollable.rs`, `translation`), so
/// a row scrolled flush with the frame can lie that far off it; a
/// thousandth of a pixel more holds that case against f32's rounding.
fn shown_fill(
    row: Rectangle,
    view: Rectangle,
    frame: Rectangle,
    radius: f32,
) -> Option<(Rectangle, [f32; 4])> {
    let shown = row.intersection(&view)?;
    let meets = |a: f32, b: f32| (a - b).abs() <= 0.5 + 1e-3;
    let top = meets(shown.y, frame.y);
    let bottom = meets(shown.y + shown.height, frame.y + frame.height);
    let left = meets(shown.x, frame.x);
    let right = meets(shown.x + shown.width, frame.x + frame.width);
    Some((
        shown,
        rounded_at(
            radius,
            [top && left, top && right, bottom && right, bottom && left],
        ),
    ))
}

/// `shown`, the part of `row` the view shows, pushed out on each side the
/// view cuts the row by as much as the row passes the view there, at most
/// `width`, so the view's clip hides the part of a line `width` wide drawn
/// on it that the view leaves out, as Breeze clips a row to its view, its
/// line with it. A side the row passes by no more than a thousandth of a
/// pixel is not cut.
fn past_the_cut(shown: Rectangle, row: Rectangle, width: f32) -> Rectangle {
    let out = |past: f32| if past > 1e-3 { past.min(width) } else { 0.0 };
    let top = out(shown.y - row.y);
    let bottom = out((row.y + row.height) - (shown.y + shown.height));
    let left = out(shown.x - row.x);
    let right = out((row.x + row.width) - (shown.x + shown.width));
    Rectangle {
        x: shown.x - left,
        y: shown.y - top,
        width: shown.width + left + right,
        height: shown.height + top + bottom,
    }
}

/// Paints the highlight of `row` in `look`, the row drawn in a view that
/// shows `view` of it and lies in a frame whose inside is `frame`, both in
/// the coordinates the row draws in, the inside's corners rounded by
/// `inner_radius`: the row inset by the part's margin
/// ([`RowLook::highlight_box`]). Where the part states its corners the
/// whole box is drawn, rounded by them, and the view's clip cuts it, as
/// Breeze clips a row to its view; elsewhere the part of the box the view
/// shows, rounded by `inner_radius` where it meets a corner of the frame's
/// inside, pushed past each side the view cuts by at most the line's
/// width. Nothing where the box lies outside the view.
pub(crate) fn paint_row<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    row: Rectangle,
    view: Rectangle,
    frame: Rectangle,
    inner_radius: f32,
    look: &RowLook,
) {
    let highlight = look.highlight_box(row);
    if look.corners {
        if highlight.intersection(&view).is_some() {
            paint_part(renderer, highlight, &look.look);
        }
        return;
    }
    let Some((shown, radii)) = shown_fill(highlight, view, frame, inner_radius) else {
        return;
    };
    let drawn = look.look.clone().with_radii(radii);
    let bounds = past_the_cut(shown, highlight, drawn.line_width());
    paint_part(renderer, bounds, &drawn);
}

/// The longest start of `text`'s content, cut at a character's boundary,
/// that fits `room` with "…" after it, and the "…"; `None` where the whole
/// content fits. Shaped as `text` asks, on one line. Where not even "…"
/// fits, the "…" alone.
pub(crate) fn shortened<P: text::Paragraph>(
    text: text::Text<&str, P::Font>,
    room: f32,
) -> Option<String> {
    let line = text::Text {
        wrapping: text::Wrapping::None,
        bounds: iced_core::Size::new(f32::INFINITY, text.bounds.height),
        ..text
    };
    if P::with_text(line).min_width() <= room {
        return None;
    }
    let content = text.content;
    let start = |cut: usize| content.get(..cut).unwrap_or_default();
    let width = |cut: usize| {
        let candidate = format!("{}{ELLIPSIS}", start(cut));
        P::with_text(text::Text {
            content: candidate.as_str(),
            ..line
        })
        .min_width()
    };
    // Every boundary but the end, where the whole content would stand.
    let cuts: Vec<usize> = content.char_indices().map(|(at, _)| at).collect();
    // The longest start that fits: the widths grow with the start, and the
    // empty start, the first boundary, is taken where none fits.
    let (mut low, mut high) = (0_usize, cuts.len().saturating_sub(1));
    while low < high {
        let middle = low.saturating_add(high.saturating_sub(low).div_ceil(2));
        let fits = cuts.get(middle).is_some_and(|&cut| width(cut) <= room);
        if fits {
            low = middle;
        } else {
            high = middle.saturating_sub(1);
        }
    }
    let kept = match cuts.get(low) {
        Some(&cut) => start(cut),
        None => "",
    };
    Some(format!("{kept}{ELLIPSIS}"))
}

/// A label shaped once and shortened to its room ([`shortened`]), shaped
/// again only where its content, room, font, size or line height change.
#[derive(Debug, Default)]
pub(crate) struct Label<P: text::Paragraph> {
    /// The whole content.
    content: String,
    /// The room it was shortened to.
    room: f32,
    /// What is drawn: the content, or its start and "…".
    shown: paragraph::Plain<P>,
}

impl<P: text::Paragraph> Label<P> {
    /// Brings the label to `text` in `room`; returns whether it changed.
    pub(crate) fn update(&mut self, text: text::Text<&str, P::Font>, room: f32) -> bool {
        let same = self.content == text.content
            && self.room == room
            && self.shown.raw().compare(text.with_content(())) == Difference::None;
        if same {
            return false;
        }
        text.content.clone_into(&mut self.content);
        self.room = room;
        let shown = shortened::<P>(text, room);
        let content = shown.as_deref().unwrap_or(text.content);
        let _ = self.shown.update(text::Text { content, ..text });
        true
    }

    /// The paragraph drawn.
    pub(crate) fn paragraph(&self) -> &P {
        self.shown.raw()
    }

    /// The text drawn.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn shown(&self) -> &str {
        self.shown.content()
    }
}
