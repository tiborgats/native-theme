//! A text area's text at a stated side nearer its frame than gpui-component
//! puts it.
//!
//! gpui-component sets the editor's padding by the `Textarea`'s `Size` in
//! each render of it (1.2.0 src/input/input.rs, `Input::render`), 4 across
//! at the smallest, and gpui-base lays the editor out at that before
//! anything of the application's runs. So the area is laid wider than its
//! frame by what the padding has too much, and clipped at the frame; what
//! gpui-base places by the padding afterwards, its scroll bars and the
//! pointer's reach, is told the stated side.

use gpui::{
    AnyElement, DefiniteLength, Edges, Entity, IntoElement as _, ParentElement as _, Pixels,
    Styled as _, canvas, div, prelude::FluentBuilder as _, px,
};
use gpui_component::Size;
use gpui_component::input::{Textarea, TextareaState};
use native_theme::{ResolvedTheme, WidgetState};

use crate::widgets::lengths::minus;

/// The size [`super::TextField::area`] lays its area at, the one whose
/// editor pads the least.
pub(super) const SIZE: Size = Size::XSmall;

/// The stated left and right of a text area whose editor pads more there;
/// `None` for a side its editor's padding already serves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Nearer {
    left: Option<Pixels>,
    right: Option<Pixels>,
}

impl Nearer {
    /// What `text_area.field` states nearer than `area`'s editor pads;
    /// `None` where it is so at neither side, or where the application gave
    /// the area a width of its own.
    pub(super) fn of(r: &ResolvedTheme, area: &mut Textarea) -> Option<Self> {
        let [_, right, _, left] = crate::padding_of(&r.text_area.field(WidgetState::NONE));
        let style = area.style();
        if style.size.width.is_some() {
            return None;
        }
        Self::of_sides((left, style.padding.left), (right, style.padding.right))
    }

    /// [`Nearer::of`] of each side's stated padding with the padding the
    /// area's root has there: none for a side the theme leaves unstated, or
    /// whose root is padded.
    fn of_sides(
        left: (Option<f32>, Option<DefiniteLength>),
        right: (Option<f32>, Option<DefiniteLength>),
    ) -> Option<Self> {
        let side = |(stated, root): (Option<f32>, Option<DefiniteLength>)| {
            stated
                .filter(|_| root.is_none_or(|root| root == px(0.).into()))
                .filter(|stated| stated.is_finite() && *stated >= 0.)
                .map(px)
                .filter(|stated| *stated < SIZE.input_px())
        };
        let nearer = Self {
            left: side(left),
            right: side(right),
        };
        (nearer.left.is_some() || nearer.right.is_some()).then_some(nearer)
    }

    /// `area` over `state`, as wide as the box it is put in, its text at the
    /// stated sides from that box. As high as that box where the box has a
    /// height, for an area whose own height is a share of it.
    pub(super) fn lay(self, state: &Entity<TextareaState>, area: Textarea) -> AnyElement {
        let state = state.clone();
        let own = SIZE.input_px();
        let paddings = Edges {
            top: SIZE.input_py(),
            right: self.right.unwrap_or(own),
            bottom: SIZE.input_py(),
            left: self.left.unwrap_or(own),
        };
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            // Before the editor in order: placed after the editor's padding
            // was read for its layout, before it is read for the rest.
            .child(
                canvas(
                    move |_, _, cx| {
                        state.update(cx, |state, _| state.set_editor_paddings(paddings));
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .size_0(),
            )
            .child(
                div()
                    .h_full()
                    .when_some(self.left, |area, left| area.ml(minus(left, own)))
                    .when_some(self.right, |area, right| area.mr(minus(right, own)))
                    .child(area),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A side the theme states below 4 is the one laid nearer. Unstated, at
    /// 4 or past it, or with a root the application padded, it is left to
    /// the editor, and with both sides so there is nothing to lay; without
    /// those conditions every text area's text would move.
    #[test]
    fn only_a_stated_side_below_the_editors_is_laid_nearer() {
        let root = |v: f32| Some(DefiniteLength::from(px(v)));
        assert_eq!(
            Nearer::of_sides((Some(0.), root(0.)), (Some(2.), None)),
            Some(Nearer {
                left: Some(px(0.)),
                right: Some(px(2.)),
            })
        );
        assert_eq!(
            Nearer::of_sides((Some(4.), root(0.)), (Some(1.), root(0.))),
            Some(Nearer {
                left: None,
                right: Some(px(1.)),
            }),
            "the editor pads 4 already"
        );
        for (stated, root, why) in [
            (None, root(0.), "unstated"),
            (Some(5.), root(1.), "past the editor's"),
            (Some(0.), root(3.), "the root is padded"),
            (Some(-1.), root(0.), "no padding"),
            (Some(f32::NAN), root(0.), "no number"),
        ] {
            assert_eq!(
                Nearer::of_sides((stated, root), (stated, root)),
                None,
                "{why}"
            );
        }
    }
}
