//! A button of a variant the theme has no rule for: gpui-component's colours
//! of the theme on the standard button's box ([`Kit`]).

use gpui::Hsla;
use gpui_component::Colorize as _;
use native_theme::{
    ButtonQuery, ButtonVariant, Color, IconStated, IconStyle, Paint, PartStated, PartStyle,
    ResolvedTheme, Stroke, TextStated, TextStyle, WidgetState,
};

use super::POINTED;

/// gpui-component's colours of a variant (`button/button.rs`, `normal`,
/// `hovered` and `active` of `ButtonVariant`, the outlined one the default's
/// with `outline`), at rest, under the pointer and pressed.
#[derive(Clone, Copy, Debug)]
pub(super) struct Kit {
    /// `None`: no fill.
    fills: [Option<Hsla>; 3],
    /// `None`: the standard button's.
    labels: Option<[Hsla; 3]>,
    /// Whether it is a link: its label alone, underlined.
    pub(super) link: bool,
}

impl Kit {
    /// The colours of `variant` under `r`; `None` where the theme has a rule
    /// for it, for the variants gpui-component has no other look for, and
    /// where the theme's colours cannot be mapped.
    pub(super) fn of(r: &ResolvedTheme, variant: ButtonVariant) -> Option<Self> {
        if !matches!(
            variant,
            ButtonVariant::Destructive | ButtonVariant::Outlined | ButtonVariant::Link
        ) {
            return None;
        }
        let ruled = POINTED.iter().any(|&state| {
            let [own, standard] = [ButtonQuery::from(variant), ButtonQuery::default()]
                .map(|query| query.state(state));
            r.button.body(own) != r.button.body(standard)
                || r.button.label(own) != r.button.label(standard)
        });
        if ruled {
            return None;
        }
        let t = crate::mapping::theme_color(r).ok()?;
        let input = |share| t.input.mix_oklab(Hsla::transparent_black(), share);
        Some(match variant {
            ButtonVariant::Destructive => Self {
                fills: [
                    t.button_danger,
                    t.button_danger_hover,
                    t.button_danger_active,
                ]
                .map(Some),
                labels: Some([t.button_danger_foreground; 3]),
                link: false,
            },
            ButtonVariant::Link => Self {
                fills: [None; 3],
                labels: Some([t.link, t.link_hover, t.link_active]),
                link: true,
            },
            // At rest `Theme::input_background`.
            _ => Self {
                fills: [
                    if r.is_dark() {
                        input(0.3)
                    } else {
                        t.background
                    },
                    input(0.5),
                    input(0.7),
                ]
                .map(Some),
                labels: None,
                link: false,
            },
        })
    }

    /// `part`, the theme's body at `query`, in the variant's fill, and a
    /// link's without a line or a shadow but for the line the focus gives
    /// it. A look of its own the theme states for a disabled button stands.
    pub(super) fn body(&self, r: &ResolvedTheme, query: ButtonQuery, part: &mut PartStyle) {
        let body = |state| r.button.body(query.state(state));
        if self.link {
            let resting = body(query.state.difference(WidgetState::FOCUSED)).stroke;
            if part.stroke == resting {
                part.stroke = Stroke::None;
            }
            part.shadows = None;
            part.stated |= PartStated::SHADOWS;
        } else if off_differs(query.state, |state| body(state).fill) {
            return;
        }
        part.fill = match pick(self.fills, query.state) {
            Some(fill) => {
                let gpui::Rgba { r, g, b, a } = fill.into();
                Paint::solid(Color::new(r, g, b, a))
            }
            None => Paint::None,
        };
        part.stated |= PartStated::FILL;
    }

    /// `text`, the theme's label at `query`, in the variant's colour.
    pub(super) fn label(&self, r: &ResolvedTheme, query: ButtonQuery, text: &mut TextStyle) {
        let colour = |state| r.button.label(query.state(state)).color;
        if let Some(labels) = self.labels
            && !off_differs(query.state, colour)
        {
            let gpui::Rgba { r, g, b, a } = pick(labels, query.state).into();
            text.color = Color::new(r, g, b, a);
            text.stated |= TextStated::COLOR;
        }
    }

    /// `icon` in its label's colour, as gpui-component's icons are, where
    /// the variant colours that.
    pub(super) fn icon(&self, icon: &mut IconStyle) {
        if self.labels.is_some() {
            icon.stated = icon.stated.difference(IconStated::COLOR);
        }
    }
}

/// The fill gpui-component gives a primary button and a toolbar's under the
/// pointer and pressed, where the theme has no rule for that state's:
/// `button_primary_hover` and `button_primary_active` (`button/button.rs`,
/// `hovered` and `active` of `ButtonVariant`), and a toolbar's, a ghost one
/// (`Button::prepare_for_toolbar`), `accent`, half as opaque in a dark theme,
/// and `button_active`. `stated` is the theme's body at a state.
pub(super) fn pointed_fill(
    r: &ResolvedTheme,
    query: ButtonQuery,
    toolbar: bool,
    stated: impl Fn(WidgetState) -> PartStyle,
) -> Option<Paint> {
    let state = query.state;
    let primary = query.variant.variant == ButtonVariant::Primary;
    let pressed = state.contains(WidgetState::PRESSED);
    let at = if pressed {
        WidgetState::PRESSED
    } else {
        WidgetState::HOVER
    };
    if !(toolbar || primary)
        || !state.contains(at)
        || state.intersects(WidgetState::DISABLED | WidgetState::CHECKED)
        || stated(at).from_state.contains(PartStated::FILL)
    {
        return None;
    }
    let t = crate::mapping::theme_color(r).ok()?;
    let colour = match (toolbar, pressed) {
        (true, true) => t.button_active,
        (true, false) if r.is_dark() => t.accent.opacity(0.5),
        (true, false) => t.accent,
        (false, true) => t.button_primary_active,
        (false, false) => t.button_primary_hover,
    };
    let gpui::Rgba { r, g, b, a } = colour.into();
    Some(Paint::solid(Color::new(r, g, b, a)))
}

/// Whether `state` is a disabled one whose `look` is neither the enabled nor
/// the resting one.
fn off_differs<T: PartialEq>(state: WidgetState, look: impl Fn(WidgetState) -> T) -> bool {
    let off = look(state);
    state.contains(WidgetState::DISABLED)
        && off != look(state.difference(WidgetState::DISABLED))
        && off != look(WidgetState::NONE)
}

/// Which of the three looks a button at `state` shows: the pressed one while
/// it is on too (`ButtonVariant::selected`), the resting one while disabled.
fn pick<T>([rest, hovered, pressed]: [T; 3], state: WidgetState) -> T {
    if state.contains(WidgetState::DISABLED) {
        rest
    } else if state.intersects(WidgetState::PRESSED | WidgetState::CHECKED) {
        pressed
    } else if state.contains(WidgetState::HOVER) {
        hovered
    } else {
        rest
    }
}
