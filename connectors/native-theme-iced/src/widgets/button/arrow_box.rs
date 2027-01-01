//! The box round an expander header's arrow, `expander.arrow_button`.

use iced_core::{Padding, Rectangle, Size};
use native_theme::{ArrowSide, Direction, PartStated, PartStyle, ResolvedTheme, WidgetState};

use super::FOCUS;
use crate::Mapped;
use crate::fade::{PartFade, PartMoves};
use crate::paint::{Look, paint_part};
use crate::to_color;

/// The states of a header the box is asked in.
const STATES: [WidgetState; 7] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED,
    FOCUS,
    FOCUS.union(WidgetState::HOVER),
    FOCUS.union(WidgetState::PRESSED),
    WidgetState::DISABLED,
];

/// The box, read once from the theme.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ArrowBox {
    /// By [`STATES`].
    looks: Vec<Look>,
    /// How it goes from one state's look to the next's; `None` at once.
    pub(super) moves: Option<PartMoves>,
    size: Size,
    /// The margin from the header's edge the box stands at, where stated,
    /// and whether that is the right edge.
    beside: (Option<f32>, bool),
}

impl ArrowBox {
    /// The box of `r`; `None` where the theme states no width or no height
    /// for it. A disabled one drawn as at rest is faded as one with the
    /// header over the window by `colors.disabled_opacity`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the painter cannot draw it.
    pub(super) fn of(r: &ResolvedTheme) -> Mapped<Option<Self>> {
        let part = |state: WidgetState| r.expander.arrow_button(state);
        let look = |state| Look::of(&part(state), "expander.arrow_button(..)", None);
        let rest: PartStyle = part(WidgetState::NONE);
        let length = |side: &f32| side.is_finite() && *side > 0.0;
        let [Some(width), Some(height)] = rest.min_size.map(|side| side.filter(length)) else {
            return Ok(None);
        };
        let at_rest = look(WidgetState::NONE)?;
        let window = r.colors.window.background.map(to_color);
        let looks = STATES
            .into_iter()
            .map(|state| {
                let own = look(state)?;
                Ok(match window {
                    Some(window) if state == WidgetState::DISABLED && own == at_rest => {
                        own.faded_in_group(window, r.colors.disabled_opacity)
                    }
                    _ => own,
                })
            })
            .collect::<Mapped<Vec<_>>>()?;
        let trailing = r.expander.arrow_side == Some(ArrowSide::Trailing);
        let rtl = r.context.direction == Direction::Rtl;
        // A resolved margin is mirrored already.
        let at_right = trailing != rtl;
        let (side, margin) = if at_right {
            (PartStated::MARGIN_RIGHT, rest.margin.right)
        } else {
            (PartStated::MARGIN_LEFT, rest.margin.left)
        };
        let margin = (rest.stated.contains(side) && margin.is_finite()).then_some(margin);
        let homes = (
            "expander.arrow_button(NONE).transition",
            "expander.arrow_button(NONE).fades",
        );
        Ok(Some(Self {
            looks,
            moves: PartMoves::of(r, homes, STATES, part),
            size: Size::new(width, height),
            beside: (margin, at_right),
        }))
    }

    /// The box's size, which the arrow stands in the middle of.
    pub(super) fn size(&self) -> Size {
        self.size
    }

    /// The header's `padding` with the box at its margin from the edge.
    pub(super) fn padding(&self, padding: Padding) -> Padding {
        match self.beside {
            (Some(right), true) => Padding { right, ..padding },
            (Some(left), false) => Padding { left, ..padding },
            (None, _) => padding,
        }
    }

    /// Draws the box at `bounds` of a header in `state`, on its way there by
    /// `fade`.
    pub(super) fn paint<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        state: WidgetState,
        fade: &PartFade,
    ) {
        let at = |state| {
            let at = STATES.iter().position(|one| *one == state)?;
            self.looks.get(at)
        };
        if let Some(own) = at(state) {
            let way = fade.look(self.moves.as_ref(), state, |x| at(x).unwrap_or(own).clone());
            paint_part(renderer, bounds, way.as_ref().unwrap_or(own));
        }
    }
}

#[cfg(test)]
mod tests {
    use iced_core::{Element, Layout, Length, mouse};
    use iced_widget::Space;
    use native_theme::{
        Corners, Edges, ExpanderRule, Paint, PartPatch, Preset, Theme, ThemeContext, ThemePatch,
    };

    use crate::widgets::text_field::tests::{El, TestResult, Window};
    use crate::widgets::{Button, expander_arrow};

    use super::*;

    const SIZE: Size = Size::new(200.0, 40.0);
    const RED: [u8; 3] = [255, 0, 0];

    fn red() -> PartPatch {
        PartPatch::new().fill(Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0)))
    }

    /// WinUI's expander whose arrow stands in a box 32 by 32, 8 from the
    /// header's left edge or 4 from its right one, filled where the header
    /// is hovered.
    fn theme(side: ArrowSide, direction: Direction) -> ResolvedTheme {
        let margin = Edges {
            left: 8.0,
            right: 4.0,
            ..Edges::ZERO
        };
        let button = PartPatch::new()
            .min_size([Some(32.0); 2])
            .margin(margin)
            .corners(Corners::uniform(4.0));
        let patch = ThemePatch::new()
            .expander(ExpanderRule::new().arrow_button(button))
            .expander(
                ExpanderRule::new()
                    .states(WidgetState::HOVER)
                    .arrow_button(red()),
            );
        let mut r = Theme::preset(Preset::Windows11)
            .with_patch(patch)
            .resolve(&ThemeContext::light().with_direction(direction));
        r.expander.arrow_side = Some(side);
        r
    }

    /// The columns of the window's middle row that are red with the pointer
    /// over the header, or not.
    fn filled(r: &ResolvedTheme, hovered: bool) -> Result<Vec<u32>, Box<dyn std::error::Error>> {
        let arrow: El<'static> = Space::new().into();
        let title = Space::new().width(Length::Fixed(40.0));
        let style = crate::styles::expander(r)?;
        let header = Button::expander_header(r, style, arrow, title, 6.0)?
            .padding(0.0)
            .on_press_maybe(Some(()));
        let element: El<'static> = Element::from(header);
        let mut window = Window::new(element, SIZE)?;
        let cursor = if hovered {
            mouse::Cursor::Available(iced_core::Point::new(100.0, 20.0))
        } else {
            mouse::Cursor::Unavailable
        };
        let _ = window.frame(iced_core::time::Instant::now(), cursor);
        let shot = window.shot_under(1.0, cursor);
        Ok((0..SIZE.width as u32)
            .filter(|x| window.pixel(&shot, 1.0, *x, 20) == Some(RED))
            .collect())
    }

    /// The box stands at its margin from the edge the arrow is at, in the
    /// header's state, 32 wide, whatever the header's own padding; from
    /// right to left at the other edge, by the margin stated there. Without the part no pixel of it is drawn and the
    /// arrow stands at the padding.
    #[test]
    fn the_arrows_box_stands_at_its_margin() -> TestResult {
        let (ltr, rtl) = (Direction::Ltr, Direction::Rtl);
        for (side, direction, right) in [
            (ArrowSide::Trailing, ltr, true),
            (ArrowSide::Leading, ltr, false),
            (ArrowSide::Trailing, rtl, false),
            (ArrowSide::Leading, rtl, true),
        ] {
            let r = theme(side, direction);
            let want: Vec<u32> = if right {
                (164..196).collect()
            } else {
                (8..40).collect()
            };
            let what = format!("{side:?}, {direction:?}");
            assert_eq!(filled(&r, true)?, want, "{what}");
            assert!(filled(&r, false)?.is_empty(), "{what}");
        }
        Ok(())
    }

    /// A theme that states no box has none, and its header's row is the
    /// arrow as it was given and the title.
    #[test]
    fn a_silent_theme_has_no_box() -> TestResult {
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        assert_eq!(ArrowBox::of(&r)?, None);
        let arrow: El<'static> = expander_arrow(&r, false, false)?;
        let title = Space::new().width(Length::Fixed(40.0));
        let style = crate::styles::expander(&r)?;
        let header = Button::expander_header(&r, style, arrow, title, 6.0)?;
        let window = Window::new(Element::from(header), SIZE)?;
        let row = (Layout::new(&window.node).children().next()).ok_or("no row")?;
        let first = row.children().next().ok_or("no arrow")?.bounds();
        assert!(first.width <= r.expander.arrow(WidgetState::NONE).size + 1.0);
        Ok(())
    }
}
