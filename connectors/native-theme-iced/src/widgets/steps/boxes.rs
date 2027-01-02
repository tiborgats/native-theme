//! The boxes of a number field's two step buttons (`input.step_button`),
//! under the glyphs on them.

use iced_core::Rectangle;
use native_theme::{Direction, PartStated, PartStyle, ResolvedTheme, Stroke, WidgetState};

use super::super::row::{at_a_frames_corner, paint_inside};
use super::{Opacities, StepFade};
use crate::Mapped;
use crate::fade::PartMoves;
use crate::paint::Look;

const HOME: &str = "input.step_button";

/// The states a button can be in, one held with the pointer beside it too.
const STATES: [WidgetState; 5] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::HOVER.union(WidgetState::PRESSED),
    WidgetState::PRESSED,
    WidgetState::DISABLED,
];

/// What the two buttons' boxes draw.
#[derive(Debug)]
pub(super) struct StepBoxes {
    /// At rest, under the pointer, pressed, unable to step, and of a
    /// disabled field ([`StepBoxes::at`]).
    looks: Box<[Look; 5]>,
    /// How a box goes from one state's look to the next's; `None` at once.
    pub(super) moves: Option<PartMoves>,
    /// The field's line on each side, top, right, bottom, left, and the
    /// radius of its inside, whose corners a box keeps within.
    line: [f32; 4],
    inner_radius: f32,
}

impl StepBoxes {
    /// `r`'s, each line that is stated by sides with its left and its right
    /// side in each other's place from right to left, each at its
    /// [`Opacities`], `input.disabled_opacity` over a disabled one that else
    /// looks as the one at rest, as the field and the glyph are, and their
    /// fades or their transition ([`PartMoves::of`]); `None` where no state
    /// draws one.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states a box, or under one the
    /// field, in a form iced cannot draw.
    pub(super) fn of(r: &ResolvedTheme) -> Mapped<Option<Self>> {
        let rtl = r.context.direction == Direction::Rtl;
        let part = |state: WidgetState| {
            let part = r.input.step_button(state);
            if rtl { mirrored(part) } else { part }
        };
        // The opacity is laid over the look ([`Look::at_opacity`]).
        let whole = |state: WidgetState| {
            let mut whole = part(state);
            whole.opacity = 1.0;
            Look::of(&whole, HOME, None)
        };
        let own = |state: WidgetState| {
            let part = part(state);
            (part.stated.contains(PartStated::OPACITY)).then_some(part.opacity)
        };
        let alike = whole(WidgetState::NONE)? == whole(WidgetState::DISABLED)?;
        let opacities = Opacities::of(own, r.input.disabled_opacity.filter(|_| alike));
        let look = |state: WidgetState, off: bool| -> Mapped<Look> {
            let look = whole(state)?;
            Ok(match opacities.at(state, off) {
                Some(opacity) => look.at_opacity(opacity),
                None => look,
            })
        };
        let pressed = WidgetState::HOVER | WidgetState::PRESSED;
        let looks = [
            look(WidgetState::NONE, false)?,
            look(WidgetState::HOVER, false)?,
            look(pressed, false)?,
            look(WidgetState::DISABLED, false)?,
            look(WidgetState::DISABLED, true)?,
        ];
        if !looks.iter().any(Look::draws) {
            return Ok(None);
        }
        let field = Look::of(&r.input.field(WidgetState::NONE), "input.field(NONE)", None)?;
        let line = field.line_sides();
        let [top, _, _, left] = line;
        let moves = PartMoves::of(
            r,
            (
                "input.step_button(NONE).transition",
                "input.step_button(NONE).fades",
            ),
            STATES,
            |state| {
                part(if state.contains(WidgetState::PRESSED) {
                    pressed
                } else {
                    state
                })
            },
        );
        Ok(Some(Self {
            looks: Box::new(looks),
            moves,
            line,
            inner_radius: (field.radius() - top.max(left)).max(0.0),
        }))
    }

    /// The box of a button at `state`, in a disabled field where `off`.
    fn at(&self, state: WidgetState, off: bool) -> &Look {
        let [rest, hover, pressed, at_end, field_disabled] = &*self.looks;
        if state.contains(WidgetState::DISABLED) {
            if off { field_disabled } else { at_end }
        } else if state.contains(WidgetState::PRESSED) {
            pressed
        } else if state.contains(WidgetState::HOVER) {
            hover
        } else {
            rest
        }
    }

    /// Paints the boxes of `buttons` at `states`, on their way there by
    /// `fades`, in the field at `field`, disabled where `off`, each corner at
    /// least as round as keeps it inside the field's line. Whether one of
    /// them lies at a corner of the field, where it may be drawn in a layer
    /// of its own ([`at_a_frames_corner`]).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        buttons: [Rectangle; 2],
        fades: &[StepFade; 2],
        states: [WidgetState; 2],
        off: bool,
        field: Rectangle,
        clip: Rectangle,
    ) -> bool {
        let [top, right, bottom, left] = self.line;
        let inside = Rectangle {
            x: field.x + left,
            y: field.y + top,
            width: (field.width - left - right).max(0.0),
            height: (field.height - top - bottom).max(0.0),
        };
        let mut cornered = false;
        for ((button, state), fade) in buttons.into_iter().zip(states).zip(fades) {
            let way = (fade.boxed).look(self.moves.as_ref(), state, |x| self.at(x, off).clone());
            let look = way.as_ref().unwrap_or_else(|| self.at(state, off));
            if look.draws() {
                paint_inside(renderer, button, clip, inside, self.inner_radius, look);
                cornered |= at_a_frames_corner(button, clip, inside, self.inner_radius);
            }
        }
        cornered
    }
}

/// `part` with its line's left and right sides in each other's place.
fn mirrored(mut part: PartStyle) -> PartStyle {
    if let Stroke::Complex(sides) = &part.stroke {
        part.stroke = Stroke::sides(
            sides.top.clone(),
            sides.left.clone(),
            sides.bottom.clone(),
            sides.right.clone(),
            sides.align,
        );
    }
    part
}
