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
    labels: [Hsla; 3],
    /// Its line, 1 px of it, where the standard button's cannot be seen;
    /// `None`: the standard button's.
    line: Option<Hsla>,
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
                labels: [t.button_danger_foreground; 3],
                line: None,
                link: false,
            },
            ButtonVariant::Link => Self {
                fills: [None; 3],
                labels: [t.link, t.link_hover, t.link_active],
                line: None,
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
                labels: [t.button_foreground; 3],
                line: Some(t.input),
                link: false,
            },
        })
    }

    /// `part`, the theme's body at `query`, in the variant's fill, an
    /// outlined one's in gpui-component's line where the theme's cannot be
    /// seen, and a link's without a line or a shadow but for the line the
    /// focus gives it. A look of its own the theme states for a disabled
    /// button stands.
    pub(super) fn body(&self, r: &ResolvedTheme, query: ButtonQuery, part: &mut PartStyle) {
        let body = |state| r.button.body(query.state(state));
        let disabled = query.state.contains(WidgetState::DISABLED);
        if let Some(line) = self.line.filter(|_| !is_lined(part)) {
            // A theme that fades no disabled button dims it by its colours,
            // and has none for this line.
            let faded = r.button.disabled_opacity.is_some_and(|by| by < 1.0);
            let share = if disabled && !faded {
                KIT_DISABLED_LINE
            } else {
                1.0
            };
            part.stroke = Stroke::uniform(1.0, color(line.opacity(share)));
            part.stated |= PartStated::STROKE;
        }
        if self.link {
            // Under the pointer the line may be the focus's own again, so
            // the focus is asked alone; a disabled button's is another.
            let changed = |state, from| body(state).stroke != body(from).stroke;
            let focused = changed(query.state & FOCUS, WidgetState::NONE)
                && (!disabled || changed(query.state, query.state.difference(FOCUS)));
            if !focused {
                part.stroke = Stroke::None;
            }
            part.shadows = None;
            part.stated |= PartStated::SHADOWS;
        } else if off_differs(query.state, |state| body(state).fill) {
            return;
        }
        part.fill = match pick(self.fills, query.state) {
            Some(fill) => Paint::solid(color(fill)),
            None => Paint::None,
        };
        part.stated |= PartStated::FILL;
    }

    /// `text`, the theme's label at `query`, in the variant's colour.
    pub(super) fn label(&self, r: &ResolvedTheme, query: ButtonQuery, text: &mut TextStyle) {
        let colour = |state| r.button.label(query.state(state)).color;
        if !off_differs(query.state, colour) {
            text.color = color(pick(self.labels, query.state));
            text.stated |= TextStated::COLOR;
        }
    }

    /// `icon` in its label's colour, as gpui-component's icons are.
    pub(super) fn icon(&self, icon: &mut IconStyle) {
        icon.stated = icon.stated.difference(IconStated::COLOR);
    }
}

/// How opaque gpui-component leaves an outlined button's line while the
/// button is disabled (`button/button.rs`, `ButtonVariant::disabled`).
const KIT_DISABLED_LINE: f32 = 0.5;

/// The states a focus gives, by the pointer or by a key.
const FOCUS: WidgetState = WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE);

/// Whether `part` has a line that can be seen on a side; one gpui cannot
/// draw, which its frame reports, counts as one.
fn is_lined(part: &PartStyle) -> bool {
    match crate::stroke_sides(part, "button.body") {
        Ok(sides) => (sides.into_iter().flatten().flatten()).any(|(colour, _)| colour.a > 0.0),
        Err(_) => true,
    }
}

fn color(colour: Hsla) -> Color {
    let gpui::Rgba { r, g, b, a } = colour.into();
    Color::new(r, g, b, a)
}

/// The colour of a toolbar's button's label and icon under the pointer in
/// gpui-component's fill ([`pointed_fill`]): `accent_foreground`, a ghost
/// button's (`button/button.rs`, `hovered` of `ButtonVariant`); `None`
/// where the theme's stands.
pub(super) fn pointed_label(r: &ResolvedTheme, query: ButtonQuery) -> Option<Color> {
    let hovered = !query.state.contains(WidgetState::PRESSED)
        && pointed_fill(r, query, true, |state| r.toolbar.button(state)).is_some();
    let t = hovered
        .then(|| crate::mapping::theme_color(r).ok())
        .flatten()?;
    Some(color(t.accent_foreground))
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
    Some(Paint::solid(color(colour)))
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
