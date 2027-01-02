//! The linear gradients the styles of iced's own widgets hand iced, each kept
//! for the one status it is the fill of: the cores in `toolkit::styles` give
//! a fill as one colour, a gradient's halfway along it.

use iced_core::theme::Theme;
use iced_core::{Background, Color};
use iced_widget::button::{Status, Style};
use native_theme::{
    ButtonQuery, InputWidget, PartStated, PartStyle, ResolvedTheme, StyleQuery, WidgetState,
};

use super::super::fill_color;
use super::super::ramp::Ramp;
use super::{HELD, asking, disabled_default, flat, flat_checked, flat_disabled_checked};
use crate::toolkit::styles::{self as old, ICED_DISABLED_BUTTON_ALPHA, SegmentedFade};

/// A fill's gradient, where it is one, beside the colour a style gives in
/// its place.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Shown(Option<(Color, Ramp)>);

impl Shown {
    /// The gradient `part` states as its fill.
    pub(crate) fn of(part: &PartStyle) -> Self {
        if !part.stated.contains(PartStated::FILL) {
            return Self(None);
        }
        Self(Ramp::of(&part.fill).map(|ramp| (ramp.middle(), ramp)))
    }

    /// This gradient and the colour in its place, both as `to` makes them.
    pub(super) fn mapped(&self, to: impl Fn(Color) -> Color) -> Self {
        let shown = self.0.as_ref();
        Self(shown.map(|(color, ramp)| (to(*color), ramp.mapped(&to))))
    }

    /// `background`, or the gradient where it is the colour in its place: a
    /// fill iced's own style gives in the status stays.
    pub(crate) fn in_place_of(&self, background: Background) -> Background {
        match (&self.0, background) {
            (Some((color, ramp)), Background::Color(given)) if *color == given => ramp.background(),
            _ => background,
        }
    }
}

/// Whether a rule states the fill of one of `parts` for the state asked.
fn states_fill(parts: [&PartStyle; 2]) -> bool {
    (parts.iter()).any(|part| part.from_state.contains(PartStated::FILL))
}

/// Whether `off`, a disabled part, is filled in another gradient than
/// `rest`, the part at rest, or one of the two alone in one: the styles'
/// cores compare the two fills' colours halfway along, which may be one.
pub(super) fn other_gradient(off: &PartStyle, rest: &PartStyle) -> bool {
    Shown::of(off) != Shown::of(rest)
}

/// Whether the two parts [`other_gradient`] compares are filled alike.
fn same_fill(off: &PartStyle, rest: &PartStyle) -> bool {
    fill_color(off) == fill_color(rest) && !other_gradient(off, rest)
}

/// The gradients of a button's fills in each of iced's statuses.
#[derive(Clone, Debug)]
pub(super) struct ButtonShown {
    rest: Shown,
    hovered: Shown,
    pressed: Shown,
    disabled: Shown,
}

impl ButtonShown {
    /// Those of a button whose part in a state is `part`'s, disabled
    /// `disabled`.
    fn new(part: impl Fn(WidgetState) -> Shown, disabled: Shown) -> Self {
        Self {
            rest: part(WidgetState::NONE),
            hovered: part(WidgetState::HOVER),
            pressed: part(WidgetState::PRESSED),
            disabled,
        }
    }

    /// Disabled, as `old::disabled_button` fades it: the disabled fill
    /// `off` where a rule states one for `stated`, the part of the button's
    /// kind in `DISABLED`, as stated where it is not `rest`'s, else `idle`,
    /// the button's own at rest.
    fn disabled(
        r: &ResolvedTheme,
        (stated, off): (&PartStyle, &PartStyle),
        rest: &PartStyle,
        idle: &Shown,
    ) -> Shown {
        let off = (stated.from_state.contains(PartStated::FILL)).then_some(off);
        match (off, r.button.disabled_opacity) {
            (Some(off), Some(opacity)) if same_fill(off, rest) => {
                Shown::of(off).mapped(|color| old::faded(color, opacity))
            }
            (Some(off), _) => Shown::of(off),
            (None, Some(opacity)) => idle.mapped(|color| old::faded(color, opacity)),
            (None, None) => idle.mapped(|color| color.scale_alpha(ICED_DISABLED_BUTTON_ALPHA)),
        }
    }

    /// The plain button's.
    pub(super) fn plain(r: &ResolvedTheme) -> Self {
        let body = |state: WidgetState| r.button.body(state);
        Self::with_its_disabled(r, body)
    }

    /// The primary button's.
    pub(super) fn primary(r: &ResolvedTheme) -> Self {
        Self::with_its_disabled(r, |state| {
            r.button.body(ButtonQuery::primary().state(state))
        })
    }

    /// Those of a button whose part in a state, `DISABLED` too, is `body`'s.
    fn with_its_disabled(r: &ResolvedTheme, body: impl Fn(WidgetState) -> PartStyle) -> Self {
        let (rest, off) = (body(WidgetState::NONE), body(WidgetState::DISABLED));
        let off = Self::disabled(r, (&off, &off), &rest, &Shown::of(&rest));
        Self::new(|state| Shown::of(&body(state)), off)
    }

    /// The default button's, the primary one's where the theme states it no
    /// fill of its own.
    pub(super) fn of_default(r: &ResolvedTheme) -> Self {
        let own = r.button.body(WidgetState::DEFAULT);
        if !own.from_state.contains(PartStated::FILL) {
            return Self::primary(r);
        }
        let rest = r.button.body(WidgetState::NONE);
        let alone = r.button.body(WidgetState::DISABLED);
        let off = disabled_default(r);
        Self {
            rest: Shown::of(&own),
            hovered: Shown::of(&own),
            disabled: Self::disabled(r, (&alone, &off), &rest, &Shown::of(&rest)),
            ..Self::plain(r)
        }
    }

    /// A checked button's in `state`, the primary one's in `primary` where
    /// the theme states no checked fill by the two queries `parts` answer.
    fn checked([flag, at]: [PartStyle; 2], primary: &Shown) -> Shown {
        if states_fill([&flag, &at]) {
            Shown::of(&at)
        } else {
            primary.clone()
        }
    }

    /// Those of a button that is on, whose part is `parts`' by the two
    /// queries, `off` disabled.
    fn on(r: &ResolvedTheme, parts: impl Fn(WidgetState) -> [PartStyle; 2], off: Shown) -> Self {
        let primary = Self::primary(r);
        Self {
            rest: Self::checked(parts(WidgetState::NONE), &primary.rest),
            hovered: Self::checked(parts(WidgetState::HOVER), &primary.hovered),
            pressed: Self::checked(parts(WidgetState::PRESSED), &primary.pressed),
            disabled: off,
        }
    }

    /// The parts of a toggle button that is on whose fills its style
    /// compares: disabled, and at rest, the primary button's where the theme
    /// states no checked fill.
    pub(super) fn toggle_parts(r: &ResolvedTheme) -> [PartStyle; 2] {
        let b = &r.button;
        let on = WidgetState::CHECKED;
        let flag = b.body(on);
        let rest = if flag.from_state.contains(PartStated::FILL) {
            flag
        } else {
            b.body(ButtonQuery::primary())
        };
        let both = ButtonQuery::new(WidgetState::DISABLED | on).asking(WidgetState::DISABLED);
        [b.body(both), rest]
    }

    /// A toggle button's that is on.
    pub(super) fn toggle(r: &ResolvedTheme) -> Self {
        let b = &r.button;
        let on = WidgetState::CHECKED;
        let parts = |state| [b.body(on), b.body(ButtonQuery::new(on | state).asking(on))];
        let [off, rest] = Self::toggle_parts(r);
        let alone = b.body(WidgetState::DISABLED);
        let off = Self::disabled(r, (&alone, &off), &rest, &Shown::of(&rest));
        Self::on(r, parts, off)
    }

    /// A tool bar button's, `checked` or not, with no opacity over a
    /// disabled one.
    pub(super) fn tool(r: &ResolvedTheme, checked: bool) -> Self {
        let t = &r.toolbar;
        if !checked {
            let shown = |state| Shown::of(&t.button(state));
            return Self::new(shown, shown(WidgetState::DISABLED));
        }
        let on = WidgetState::CHECKED;
        Self::on(
            r,
            |state| [t.button(on), t.button(asking(on | state, on))],
            Shown::of(&t.button(on | WidgetState::DISABLED)),
        )
    }

    /// A flat button's, `checked` or not; a disabled one has its own where a
    /// rule states its fill for `DISABLED`, else none.
    pub(super) fn flat(r: &ResolvedTheme, checked: bool) -> Self {
        let b = &r.button;
        let off = b.body(if checked {
            flat_disabled_checked()
        } else {
            flat(WidgetState::DISABLED)
        });
        let off = if off.from_state.contains(PartStated::FILL) {
            Shown::of(&off)
        } else {
            Shown::default()
        };
        if !checked {
            let shown = Self::new(|state| Shown::of(&b.body(flat(state))), off);
            return Self {
                rest: Shown::default(),
                ..shown
            };
        }
        Self::on(
            r,
            |state| {
                [
                    b.body(flat(WidgetState::CHECKED)),
                    b.body(flat_checked(state)),
                ]
            },
            off,
        )
    }

    /// A segment's of a segmented control, `selected` or not, a pressed one's
    /// that of [`HELD`]; a disabled one is faded with the control, as `fade`
    /// fades it.
    pub(super) fn segment(r: &ResolvedTheme, selected: bool, fade: SegmentedFade) -> Self {
        let part = |state: WidgetState| Shown::of(&r.segmented_control.segment(state));
        if selected {
            let chosen = part(WidgetState::SELECTED);
            let off = chosen.mapped(|color| fade.over_group(color));
            return Self {
                pressed: part(WidgetState::SELECTED | HELD),
                ..Self::new(|_| chosen.clone(), off)
            };
        }
        Self {
            rest: Shown::default(),
            pressed: part(HELD),
            ..Self::new(part, Shown::default())
        }
    }

    /// `style`, a button's, with these gradients in place of their colours.
    pub(super) fn with<F>(self, style: F) -> impl Fn(&Theme, Status) -> Style + Clone + use<F>
    where
        F: Fn(&Theme, Status) -> Style + Clone,
    {
        move |theme: &Theme, status| {
            let shown = match status {
                Status::Active => &self.rest,
                Status::Hovered => &self.hovered,
                Status::Pressed => &self.pressed,
                Status::Disabled => &self.disabled,
            };
            let style = style(theme, status);
            Style {
                background: style.background.map(|fill| shown.in_place_of(fill)),
                ..style
            }
        }
    }
}

/// The gradients of a check box's, a radio button's or a switch's track's
/// fills, each off and on.
#[derive(Clone, Debug)]
pub(super) struct CheckShown {
    rest: [Shown; 2],
    over: [Shown; 2],
    disabled: [Shown; 2],
}

impl CheckShown {
    /// Those of `part`, a disabled one's faded by `opacity` as one widget
    /// over `ground`, the state over rest `over` (the pointer's, or
    /// pressed).
    pub(super) fn of(
        part: impl Fn(StyleQuery) -> PartStyle,
        over: WidgetState,
        (ground, opacity): (Color, Option<f32>),
    ) -> Self {
        let both = [WidgetState::NONE, WidgetState::CHECKED];
        let rest = both.map(|on| Shown::of(&part(on.into())));
        let at = |flag: WidgetState| {
            both.map(|on| {
                let own = part(asking(flag | on, flag));
                if states_fill([&part(flag.into()), &own]) {
                    Shown::of(&own)
                } else {
                    Shown::of(&part(on.into()))
                }
            })
        };
        let disabled = at(WidgetState::DISABLED).map(|shown| match opacity {
            Some(opacity) => {
                shown.mapped(|color| old::faded_as_one(ground, ground, color, opacity))
            }
            None => shown,
        });
        Self {
            rest,
            over: at(over),
            disabled,
        }
    }

    fn pick([off, on]: &[Shown; 2], is_on: bool) -> &Shown {
        if is_on { on } else { off }
    }

    pub(super) fn at_rest(&self, is_on: bool) -> &Shown {
        Self::pick(&self.rest, is_on)
    }

    pub(super) fn over(&self, is_on: bool) -> &Shown {
        Self::pick(&self.over, is_on)
    }

    pub(super) fn off(&self, is_on: bool) -> &Shown {
        Self::pick(&self.disabled, is_on)
    }
}

/// The gradients of a text field's or a text area's fills in each of iced's
/// statuses.
#[derive(Clone, Debug)]
pub(super) struct FieldShown {
    pub(super) rest: Shown,
    pub(super) hovered: Shown,
    pub(super) focused: Shown,
    /// As `old::InputColors` dims it: the disabled fill as stated where it is
    /// not the one at rest, else faded.
    pub(super) disabled: Shown,
}

impl FieldShown {
    pub(super) fn of(input: &InputWidget) -> Self {
        let part = |state: WidgetState| {
            let own = input.field(state);
            if own.from_state.contains(PartStated::FILL) {
                own
            } else {
                input.field(WidgetState::NONE)
            }
        };
        let (rest, off) = (part(WidgetState::NONE), part(WidgetState::DISABLED));
        let disabled = match input.disabled_opacity {
            Some(opacity) if same_fill(&off, &rest) => {
                Shown::of(&off).mapped(|color| old::faded(color, opacity))
            }
            _ => Shown::of(&off),
        };
        Self {
            hovered: Shown::of(&part(WidgetState::HOVER)),
            focused: Shown::of(&part(WidgetState::FOCUSED)),
            rest: Shown::of(&rest),
            disabled,
        }
    }
}

#[cfg(test)]
mod tests;
