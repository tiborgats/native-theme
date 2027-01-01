//! The boxes of a number field's two step buttons (`input.step_button`),
//! under the glyphs on them.

use iced_core::Rectangle;
use native_theme::{Direction, PartStyle, ResolvedTheme, Stroke, WidgetState};

use super::super::row::{at_a_frames_corner, paint_inside, part_opacity_of};
use crate::Mapped;
use crate::paint::Look;

const HOME: &str = "input.step_button";

/// The states a step button is asked in, as its glyph is ([`StepBoxes::at`]).
const STATES: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::HOVER.union(WidgetState::PRESSED),
    WidgetState::DISABLED,
];

/// What the two buttons' boxes draw.
pub(super) struct StepBoxes {
    /// By [`STATES`].
    looks: Box<[Look; 4]>,
    /// The field's line on each side, top, right, bottom, left, and the
    /// radius of its inside, whose corners a box keeps within.
    line: [f32; 4],
    inner_radius: f32,
}

impl StepBoxes {
    /// `r`'s, each line that is stated by sides with its left and its right
    /// side in each other's place from right to left, a disabled one that
    /// looks as the one at rest at `input.disabled_opacity`, as the field and
    /// the glyph are; `None` where no state draws one.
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
        let look = |state: WidgetState| -> Mapped<Look> {
            let look = Look::of(&part(state), HOME, None)?;
            let own = r.input.disabled_opacity;
            let Some(dimmed) = own.filter(|_| state == WidgetState::DISABLED) else {
                return Ok(look);
            };
            let dim = part_opacity_of(dimmed, state, state, part, HOME)?;
            Ok(look.at_opacity(dim))
        };
        let [rest, hover, pressed, disabled] = STATES;
        let looks = [look(rest)?, look(hover)?, look(pressed)?, look(disabled)?];
        if !looks.iter().any(Look::draws) {
            return Ok(None);
        }
        let field = Look::of(&r.input.field(WidgetState::NONE), "input.field(NONE)", None)?;
        let line = field.line_sides();
        let [top, _, _, left] = line;
        Ok(Some(Self {
            looks: Box::new(looks),
            line,
            inner_radius: (field.radius() - top.max(left)).max(0.0),
        }))
    }

    /// The box of a button at `state`.
    fn at(&self, state: WidgetState) -> &Look {
        let [rest, hover, pressed, disabled] = &*self.looks;
        if state.contains(WidgetState::DISABLED) {
            disabled
        } else if state.contains(WidgetState::PRESSED) {
            pressed
        } else if state.contains(WidgetState::HOVER) {
            hover
        } else {
            rest
        }
    }

    /// Paints the boxes of `buttons` at `states` in the field at `field`,
    /// each corner at least as round as keeps it inside the field's line.
    /// Whether one of them lies at a corner of the field, where it may be
    /// drawn in a layer of its own ([`at_a_frames_corner`]).
    pub(super) fn draw<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        buttons: [Rectangle; 2],
        states: [WidgetState; 2],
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
        for (button, state) in buttons.into_iter().zip(states) {
            let look = self.at(state);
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
