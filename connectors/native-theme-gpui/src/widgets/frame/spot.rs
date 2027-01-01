//! A part of a size of its own painted over the box it lies in: the dot in
//! a slider's handle, the line under a segment, the bar beside a selected
//! row, the boxes round a combo box's and an expander's arrow.

use gpui::{App, Bounds, ElementId, Hsla, IntoElement, Pixels, Styled as _, Window, canvas};
use gpui_base::{LayoutDirection, TransitionState};
use native_theme::{PartStated, PartStyle};

use super::{FrameLook, FrameParts, FramePointer, Look, Motion, from_sides, sides_of, theme_shown};
use super::{snapped_line, snapped_line_to};
use crate::{Mapped, Unmapped};

/// Where a [`Spot`] lies in its box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// In the middle of what its margin leaves.
    Middle,
    /// Its margin's leading side from the leading edge, in the middle of the
    /// height where the margin states both sides above and below or neither.
    Start,
    /// Its margin's lower side from the lower edge, in the middle of the
    /// width.
    Foot,
    /// As [`Start`](Self::Start), at the trailing edge.
    End,
}

/// One look of a [`Spot`].
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    look: Look,
    /// The width and the height, `None` where unstated: all the margin
    /// leaves.
    size: [Option<f32>; 2],
    /// Top, right, bottom, left.
    margin: [Option<f32>; 4],
}

impl Shown {
    /// `None` where `part` states no fill, or one of no alpha, and, `boxed`,
    /// neither a line nor a size: nothing is drawn, nor stands in it.
    fn of(part: &PartStyle, home: &'static str, boxed: bool) -> Mapped<Option<Self>> {
        let look = Look::of(part, home)?;
        let seen = |colour: Hsla| colour.a > 0.0;
        let filled = part.stated.contains(PartStated::FILL)
            && (look.fill.is_some_and(seen) || !look.gradients.is_empty());
        let lined = boxed
            && look
                .sides
                .iter()
                .flatten()
                .any(|(c, w)| seen(*c) && *w > 0.0);
        let sized = boxed && part.min_size.iter().any(Option::is_some);
        if !filled && !lined && !sized {
            return Ok(None);
        }
        for side in part.min_size.into_iter().flatten() {
            if !side.is_finite() || side < 0.0 {
                return Err(Unmapped(home));
            }
        }
        Ok(Some(Self {
            look,
            size: part.min_size,
            margin: crate::stated_margin_of(part, [home; 4])?,
        }))
    }

    /// The part's box in `bounds`, its leading side the right one where
    /// `rtl`; its margin's sides are the resolved theme's, the left one the
    /// left one either way. A stated length is as many device pixels of
    /// `scale` wherever the box stands.
    fn placed(
        &self,
        place: Place,
        rtl: bool,
        bounds: Bounds<Pixels>,
        scale: f32,
    ) -> Bounds<Pixels> {
        let [left, top, right, bottom] = sides_of(bounds);
        let [above, after, below, before] = self.margin;
        let [width, height] = self.size;
        let (across, down) = match place {
            Place::Middle => (At::Middle, At::Middle),
            Place::Start | Place::End => {
                let trailing = (place == Place::End) != rtl;
                let across = if trailing { At::End } else { At::Start };
                (across, At::of(above, below))
            }
            Place::Foot => (At::Middle, At::End),
        };
        let (left, right) = across.within([left, right], [before, after], width, scale);
        let (top, bottom) = down.within([top, bottom], [above, below], height, scale);
        from_sides(left, top, right, bottom)
    }
}

/// Which end of its room a length is held to.
#[derive(Clone, Copy)]
enum At {
    Start,
    Middle,
    End,
}

impl At {
    /// The end whose margin alone is stated, else the middle.
    fn of(before: Option<f32>, after: Option<f32>) -> Self {
        match (before, after) {
            (Some(_), None) => Self::Start,
            (None, Some(_)) => Self::End,
            _ => Self::Middle,
        }
    }

    /// Where a length of `size`, all of the room where `None`, lies between
    /// `edges` less the `margins` at both; the end it is held to, in the
    /// middle its near one, on a device pixel of `scale`.
    fn within(
        self,
        edges: [f32; 2],
        margins: [Option<f32>; 2],
        size: Option<f32>,
        scale: f32,
    ) -> (f32, f32) {
        let [before, after] = margins.map(Option::unwrap_or_default);
        let (from, to) = (edges[0] + before, edges[1] - after);
        let room = (to - from).max(0.0);
        let Some(size) = size else {
            return (from, from + room);
        };
        match self {
            Self::Start => snapped_line(from, size, scale),
            Self::Middle => snapped_line(from + (room - size) / 2.0, size, scale),
            Self::End => snapped_line_to(from + room, size, scale),
        }
    }
}

/// A part of a size of its own painted over a box ([`Place`]), at rest,
/// hovered and pressed as the frame whose pointer it shares is, each look at
/// its own size; it changes at once but where it is [`fading`](Self::fading).
#[derive(Clone)]
pub(crate) struct Spot {
    looks: [Option<Shown>; 3],
    place: Place,
    pointer: Option<FramePointer>,
    /// Its colours on their way to the look it shows.
    fade: Option<SpotFade>,
}

/// What a [`Spot`] that fades keeps from frame to frame.
#[derive(Clone)]
pub(crate) struct SpotFade(TransitionState<Look>);

impl SpotFade {
    /// The one the window keeps under `id`.
    pub(crate) fn of(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let theme = theme_shown(cx);
        let kept = window.use_keyed_state(id, cx, |_, _| (theme, TransitionState::default()));
        kept.update(cx, |(was, fade), _| {
            // A new theme is drawn at once, its colours not faded to.
            if std::mem::replace(was, theme) != theme {
                *fade = TransitionState::default();
            }
            Self(fade.clone())
        })
    }
}

impl Spot {
    /// The spot `parts` states; `None` where none of its looks states a
    /// fill: nothing is drawn.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at `home` where a look states what a
    /// [`PartFrame`](super::PartFrame) cannot draw, or a size or a margin
    /// that is not a finite length of 0 or more.
    pub(crate) fn of(parts: &FrameParts, home: &'static str, place: Place) -> Mapped<Option<Self>> {
        Self::read(parts, home, place, false)
    }

    /// [`Spot::of`] for a box that states a line alone too, or a size alone:
    /// what stands on it keeps its place.
    pub(crate) fn boxed(
        parts: &FrameParts,
        home: &'static str,
        place: Place,
    ) -> Mapped<Option<Self>> {
        Self::read(parts, home, place, true)
    }

    fn read(
        parts: &FrameParts,
        home: &'static str,
        place: Place,
        boxed: bool,
    ) -> Mapped<Option<Self>> {
        let looks = [
            Shown::of(&parts.rest, home, boxed)?,
            Shown::of(&parts.hovered, home, boxed)?,
            Shown::of(&parts.pressed, home, boxed)?,
        ];
        Ok(looks.iter().any(Option::is_some).then_some(Self {
            looks,
            place,
            pointer: None,
            fade: None,
        }))
    }

    /// It over the whole of its box, whatever size and margin it states: its
    /// box is laid out by them.
    pub(crate) fn filling(mut self) -> Self {
        for shown in self.looks.iter_mut().flatten() {
            shown.size = [None; 2];
            shown.margin = [None; 4];
        }
        self
    }

    /// Its margin at rest, top, right, bottom and left: the padding that
    /// centres what stands on a [`Place::Middle`] one.
    pub(crate) fn room(&self) -> [f32; 4] {
        let [rest, hovered, pressed] = &self.looks;
        let shown = rest.as_ref().or(hovered.as_ref()).or(pressed.as_ref());
        shown
            .map_or([None; 4], |shown| shown.margin)
            .map(Option::unwrap_or_default)
    }

    /// Its largest stated width and height in any look.
    pub(crate) fn size(&self) -> [f32; 2] {
        self.looks
            .iter()
            .flatten()
            .fold([0.0; 2], |[width, height], shown| {
                let [w, h] = shown.size.map(Option::unwrap_or_default);
                [width.max(w), height.max(h)]
            })
    }

    /// Takes the look of the frame that shares `pointer`
    /// ([`PartFrame::sharing`](super::PartFrame)); without one it is at rest.
    pub(crate) fn sharing(mut self, pointer: &FramePointer) -> Self {
        self.pointer = Some(pointer.clone());
        self
    }

    /// Its colours going from one look to the next by the new one's
    /// `transition`, as a [`PartFrame`](super::PartFrame)'s do, `fade` kept
    /// from frame to frame; at once still where one of its looks is not
    /// drawn.
    pub(crate) fn fading(mut self, fade: SpotFade) -> Self {
        self.fade = self.looks.iter().all(Option::is_some).then_some(fade);
        self
    }

    /// Filled with what `colour` makes of its fills and of the gradients over
    /// them ([`Gradient::toned`](super::gradient::Gradient::toned)).
    pub(crate) fn filled(mut self, colour: impl Fn(Hsla) -> Hsla) -> Self {
        for shown in self.looks.iter_mut().flatten() {
            shown.look.fill = shown.look.fill.map(&colour);
            for gradient in &mut shown.look.gradients {
                *gradient = gradient.toned(&colour);
            }
        }
        self
    }

    /// Paints it in `bounds`.
    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let picked = self
            .pointer
            .as_ref()
            .map_or(FrameLook::Rest, |pointer| pointer.look(window));
        match (&self.fade, self.shown(picked)) {
            (Some(SpotFade(fade)), Some(shown)) => {
                let policy = Motion::policy(shown.look.change());
                let look = fade.sample(shown.look.clone(), policy, window, cx).value;
                self.paint_look(shown, &look, bounds, window, cx);
            }
            _ => self.paint_at(picked, bounds, window, cx),
        }
    }

    /// What it shows as `picked`.
    fn shown(&self, picked: FrameLook) -> Option<&Shown> {
        let [rest, hovered, pressed] = &self.looks;
        match picked {
            FrameLook::Rest => rest.as_ref(),
            FrameLook::Hovered => hovered.as_ref(),
            FrameLook::Pressed => pressed.as_ref(),
        }
    }

    /// Paints `look` where `shown` lies in `bounds`.
    fn paint_look(
        &self,
        shown: &Shown,
        look: &Look,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &App,
    ) {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let bounds = shown.placed(self.place, rtl, bounds, window.scale_factor());
        look.paint(bounds, None, None, window);
    }

    /// Paints it in `bounds` as `picked`, whatever its pointer, mirrored from
    /// right to left ([`LayoutDirection::global`]).
    pub(crate) fn paint_at(
        &self,
        picked: FrameLook,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &App,
    ) {
        if let Some(shown) = self.shown(picked) {
            self.paint_look(shown, &shown.look, bounds, window, cx);
        }
    }

    /// An absolute box over the whole of its parent that paints it there.
    pub(crate) fn over(self) -> impl IntoElement + use<> {
        canvas(
            |_, _, _| {},
            move |bounds, (), window, cx| self.paint(bounds, window, cx),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

/// A part over the whole of a box that answers no pointer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ground(Look);

impl Ground {
    /// `part`'s; `None` where it states no fill, or one of no alpha.
    ///
    /// # Errors
    ///
    /// As [`Spot::of`].
    pub(crate) fn of(part: &PartStyle, home: &'static str) -> Mapped<Option<Self>> {
        Ok(Shown::of(part, home, false)?.map(|shown| Self(shown.look)))
    }

    /// An absolute box over the whole of its parent that paints it there.
    pub(crate) fn over(&self) -> impl IntoElement + use<> {
        let look = self.0.clone();
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| look.paint(bounds, None, None, window),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use native_theme::{Color, Edges, Paint};

    use super::*;

    fn shown(size: [Option<f32>; 2], margin: [Option<f32>; 4]) -> Shown {
        let sides = [
            PartStated::MARGIN_TOP,
            PartStated::MARGIN_RIGHT,
            PartStated::MARGIN_BOTTOM,
            PartStated::MARGIN_LEFT,
        ];
        let mut part = PartStyle::default();
        part.fill = Paint::Solid(Color::BLACK);
        part.min_size = size;
        part.stated |= PartStated::FILL;
        for (bit, _) in sides.into_iter().zip(margin).filter(|(_, v)| v.is_some()) {
            part.stated |= bit;
        }
        let [top, right, bottom, left] = margin.map(Option::unwrap_or_default);
        part.margin = Edges {
            top,
            right,
            bottom,
            left,
        };
        let shown = Shown::of(&part, "test.part", false).expect("maps");
        shown.expect("a fill is stated")
    }

    fn placed(
        size: [Option<f32>; 2],
        margin: [Option<f32>; 4],
        place: Place,
        rtl: bool,
    ) -> [f32; 4] {
        let room = from_sides(10.0, 20.0, 110.0, 60.0);
        sides_of(shown(size, margin).placed(place, rtl, room, 1.0))
    }

    /// A bar 3 wide is as many device pixels wide wherever its row stands, its
    /// edges on them, and 4 from the row's rounded edge within a pixel. Each
    /// of its edges rounded on its own, it was 4 pixels at 1.25 here and 3
    /// there.
    #[test]
    fn a_spot_is_as_wide_wherever_it_stands() {
        let margins = [None, Some(4.0), None, Some(4.0)];
        let bar = shown([Some(3.0), Some(16.0)], margins);
        for (scale, wide, high) in [(1.25, 4.0, 20.0), (1.5, 4.0, 24.0), (1.75, 5.0, 28.0)] {
            for step in 0..40_u8 {
                let at = f32::from(step) * 0.37;
                let row = from_sides(at, at, at + 100.0, at + 40.0);
                let ways = [Place::Start, Place::Foot, Place::Middle]
                    .into_iter()
                    .flat_map(|place| [(place, false), (place, true)]);
                for (place, rtl) in ways {
                    let what = format!("{place:?}, {rtl}, at {at} x {scale}");
                    let found = bar.placed(place, rtl, row, scale);
                    let [left, top, right, bottom] = sides_of(found).map(|edge| edge * scale);
                    for edge in [left, top, right, bottom] {
                        assert!((edge - edge.round()).abs() < 1e-3, "{what}: {edge}");
                    }
                    assert!((right - left - wide).abs() < 1e-3, "{what}: {left} {right}");
                    assert!((bottom - top - high).abs() < 1e-3, "{what}: {top} {bottom}");
                    let from_edge = match (place, rtl) {
                        (Place::Start, false) => left / scale - at,
                        (Place::Start, true) => at + 100.0 - right / scale,
                        _ => continue,
                    };
                    assert!((from_edge - 4.0).abs() <= 0.51 / scale, "{what}");
                }
            }
        }
    }

    /// Left, top, right and bottom in a box from 10, 20 to 110, 60.
    #[test]
    fn a_spot_lies_where_its_margin_and_size_say() {
        let none = [None; 4];
        let dot = placed([Some(12.0), Some(12.0)], none, Place::Middle, false);
        assert_eq!(dot, [54.0, 34.0, 66.0, 46.0], "a dot in the middle");
        let bar = [Some(3.0), Some(16.0)];
        let from_left = [None, None, None, Some(4.0)];
        assert_eq!(
            placed(bar, from_left, Place::Start, false),
            [14.0, 32.0, 17.0, 48.0],
            "a bar 4 from the start, in the middle of the height"
        );
        let from_right = [None, Some(4.0), None, None];
        assert_eq!(
            placed(bar, from_right, Place::Start, true),
            [103.0, 32.0, 106.0, 48.0],
            "from right to left, 4 from the right"
        );
        assert_eq!(
            placed(bar, from_left, Place::Start, true),
            [107.0, 32.0, 110.0, 48.0],
            "the left side's margin is the left one's"
        );
        let box_ = ([Some(30.0), None], [Some(4.0); 4]);
        assert_eq!(
            placed(box_.0, box_.1, Place::End, false),
            [76.0, 24.0, 106.0, 56.0],
            "W-129: 30 wide, 4 from the top, the end and the bottom"
        );
        assert_eq!(
            placed(box_.0, box_.1, Place::End, true),
            [14.0, 24.0, 44.0, 56.0],
            "from right to left at the left"
        );
        let held = [Some(6.0), None, Some(6.0), None];
        assert_eq!(
            placed([Some(3.0), None], held, Place::Start, false),
            [10.0, 26.0, 13.0, 54.0],
            "as high as its margin leaves"
        );
        let foot = [None, None, Some(2.0), None];
        assert_eq!(
            placed([Some(16.0), Some(3.0)], foot, Place::Foot, false),
            [52.0, 55.0, 68.0, 58.0],
            "a line 2 over the foot"
        );
        let less = [None, Some(8.0), None, Some(8.0)];
        assert_eq!(
            placed([None, Some(3.0)], less, Place::Foot, false),
            [18.0, 57.0, 102.0, 60.0],
            "the whole width less the margin"
        );
    }

    /// A box that states its size alone is there, for the mark that stands in
    /// its middle.
    #[test]
    fn a_box_of_a_size_alone_keeps_its_place() {
        let mut sized = PartStyle::default();
        sized.min_size = [Some(16.0), Some(18.0)];
        let parts = FrameParts::of(native_theme::WidgetState::NONE, |_| sized.clone());
        let size = |spot: Mapped<Option<Spot>>| spot.ok().flatten().map(|spot| spot.size());
        let boxed = Spot::boxed(&parts, "test.part", Place::Middle);
        assert_eq!(size(boxed), Some([16.0, 18.0]));
        let bar = Spot::of(&parts, "test.part", Place::Start);
        assert_eq!(size(bar), None, "a bar is its fill");
    }

    /// A part that states no fill draws nothing, one of a line alone its box
    /// where it is one.
    #[test]
    fn an_unstated_spot_is_none() {
        let part = PartStyle::default();
        let parts = FrameParts::of(native_theme::WidgetState::NONE, |_| part.clone());
        let spot = Spot::of(&parts, "test.part", Place::Middle);
        assert!(spot.expect("maps").is_none());
        let mut lined = PartStyle::default();
        lined.stroke = native_theme::Stroke::uniform(1.0, Color::BLACK);
        lined.stated |= PartStated::STROKE;
        let parts = FrameParts::of(native_theme::WidgetState::NONE, |_| lined.clone());
        let bar = Spot::of(&parts, "test.part", Place::Start);
        assert!(bar.expect("maps").is_none(), "a bar is its fill");
        let round = Spot::boxed(&parts, "test.part", Place::Middle);
        assert!(round.expect("maps").is_some(), "a box its line too");
    }
}
