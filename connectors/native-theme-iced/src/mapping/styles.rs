//! Style functions that give iced's widgets the platform's own colors.
//!
//! Requires the `widgets` feature (on by default).
//!
//! iced derives every widget style from the six-color `Palette`, so a widget
//! state it has no palette slot for -- a button's pressed fill, an input's
//! focus border -- is a value iced invents by lightening or darkening. The
//! palette this connector builds cannot correct that: the slot does not
//! exist. These functions do, by handing each widget the resolved theme's own
//! values.
//!
//! Pass a function's style to the widget's style setter, from the
//! `ResolvedTheme` the iced `Theme` was built from. A function returns
//! [`Unmapped`] where the theme states a value in a form iced cannot draw;
//! the widget then keeps iced's own style:
//!
//! ```rust
//! use iced::widget::{Button, TextInput, button, text_input};
//! use native_theme_iced::native_theme::{Preset, Theme, ThemeContext};
//! use native_theme_iced::styles;
//!
//! let resolved = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
//! let save: Button<'_, ()> = button("Save").style(styles::button_primary(&resolved)?);
//! let name: TextInput<'_, ()> = text_input("Name", "").style(styles::text_input(&resolved)?);
//! # Ok::<(), native_theme_iced::Unmapped>(())
//! ```
//!
//! Which function styles which widget:
//!
//! | iced widget | Function |
//! |---|---|
//! | `button` | [`button`], [`button_primary`], [`button_danger`], [`button_success`], [`button_warning`], [`button_link`], [`button_toggle`], [`toolbar_button`], [`button_default`]; [`segment`] and [`expander`] for the buttons of a segmented control and of an expander's header |
//! | `text_input`, and `ComboBox::input_style` | [`text_input`] |
//! | `text_editor` | [`text_editor`] |
//! | `checkbox` | [`checkbox`], [`checkbox_over`] |
//! | `radio` | [`radio`] |
//! | `toggler` | [`toggler`], [`toggler_over`] |
//! | `pick_list` | [`pick_list`]; [`menu`] for its `menu_style`, and a `ComboBox`'s |
//! | `slider`, `vertical_slider` | [`slider`], [`vertical_slider`] |
//! | `scrollable` | [`scrollable`]; [`scrollbar`] for its `direction` |
//! | `progress_bar` | [`progress_bar`] |
//! | `rule` | [`rule`]; [`toolbar_rule`] under a toolbar |
//! | `pane_grid` | [`pane_grid`]; [`pane`] for each pane's `Content::style`, inside [`crate::widgets::pane_grid_lines`] |
//! | `tooltip` | [`tooltip`] |
//! | `container` | [`container_card`], [`dialog`], [`toolbar`], [`segmented_control`], [`segment_separator`], [`expander_frame`]: the surfaces iced has no widget for |
//! | `iced::application(..).style(..)` | [`application`], the window's background |
//! | the `iced_aw` widgets (feature `iced_aw`) | `aw::card`, `aw::menu`, `aw::tab_bar`, `aw::sidebar`, `aw::selection_list`, `aw::spinner`, `aw::badge`, `aw::labeled_frame`, `aw::date_picker`, `aw::color_picker`, `aw::time_picker` |
//!
//! Each style captures the values it needs by value and is a `'static`
//! closure a widget can store. Every closure is `Clone`: it captures only
//! colors and floats, so cloning is free, and each signature says `+ Clone`,
//! since an `impl Trait` return type leaks only auto traits.
//! `iced_aw::SelectionList::new_with` requires it (see `aw::selection_list`).
//!
//! A `Style` field the theme does not state is read from iced's own default
//! for that widget, inside the closure, while the widget is drawn, from the
//! `&Theme` in effect; a style that reads one assumes that theme is the one
//! [`crate::to_theme`] built from the same `ResolvedTheme`.
//!
//! Each function reads its values at their homes in the table of homes into a
//! source struct and hands it to its core in the crate's private
//! `toolkit::styles`, which builds the style.

use iced_core::border::Radius;
use iced_core::theme::Theme;
use iced_core::{Background, Padding, Shadow, Vector};
use native_theme::{
    ButtonQuery, IconStated, Orientation, Paint, PartStated, PartStyle, ResolvedTheme, StatusKind,
    Stroke, StyleQuery, TextStated, TextStyle, WidgetState, WindowState,
};

use super::borders::{
    flagged, line, line_or_none, outline_or_iced, part_outline, part_radii, radius, state_line,
    stroke_width,
};
use super::{
    Mapped, Unmapped, border_stroke, bottom_side, fill, fill_of, padding_of, state_fill_of,
    state_text_color, state_text_color_of, stated, text_color_of, to_color,
};
use crate::toolkit::styles::{
    self as old, ButtonSource, CheckFills, CheckboxSource, CheckedBorders, CheckedStates,
    DisabledHint, ExpanderSource, Faint, InputSource, Layer, Line, LinkSource, MenuSource,
    PartOutline, PickListSource, ScrollbarSource, SegmentedSource, SliderSource, StateLine,
    SwitchEdges, SwitchSource, ToolbarButtonSource, ToolbarLabels, ToolbarOutline,
};
pub use crate::toolkit::styles::{SegmentPosition, composite_over};
use shown::{ButtonShown, CheckShown, FieldShown, Shown, other_gradient};

/// A part's fill, where stated, as the state's whole fill (spec §6, step
/// 2): its colour as [`fill`] reads it, or, for a stated `Paint::None`, no
/// fill, which paints nothing in that state.
fn layer(part: &PartStyle, home: &'static str) -> Mapped<Layer> {
    match part.fill {
        Paint::None if part.stated.contains(PartStated::FILL) => Ok(Layer::Nothing),
        _ => fill(part, home).map(Layer::Whole),
    }
}

/// [`layer`] where a rule states the fill for the queried state (its
/// `from_state` bit); `None` where none does.
pub(crate) fn state_layer(part: &PartStyle, home: &'static str) -> Mapped<Option<Layer>> {
    if part.from_state.contains(PartStated::FILL) {
        layer(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// The query at `state` asking `flag` (`StyleQuery::asking`): the second
/// of the spec's two queries for a flag the connector keeps its own
/// treatment of, a part drawn at a state wider than the flag (spec §2,
/// `from_state`).
fn asking(state: WidgetState, flag: WidgetState) -> StyleQuery {
    StyleQuery::new(state).asking(flag)
}

/// [`ButtonSource`] of the 0.8.0 model. A state option no rule states for
/// its state (its `from_state` bit clear) is `None`, and the state is then
/// iced's own for that status (spec §2, `from_state`). A button that states
/// no disabled opacity takes iced's own disabled look for each colour the
/// theme leaves to iced (spec §10, rule 0). The fill, the label and each
/// border property at rest, of the plain and of the primary button, are
/// `None` where the theme leaves them unstated, iced's own class's at rest
/// there (spec §10, rule 0).
fn button_source(r: &ResolvedTheme) -> Mapped<ButtonSource> {
    let b = &r.button;
    let rest = b.body(WidgetState::NONE);
    let hover = b.body(WidgetState::HOVER);
    let pressed = b.body(WidgetState::PRESSED);
    let default = b.body(WidgetState::DEFAULT);
    let primary = b.body(ButtonQuery::primary());
    let primary_off = b.body(ButtonQuery::primary().state(WidgetState::DISABLED));
    let c = &r.colors;
    let checked_background =
        state_fill_of(&b.body(WidgetState::CHECKED), "button.body(CHECKED).fill")?;
    let checked_label = state_text_color(
        &b.label(WidgetState::CHECKED),
        "button.label(CHECKED).color",
    )?;
    let [checked_off, checked_rest] = ButtonShown::toggle_parts(r);
    Ok(ButtonSource {
        other_disabled_gradient: other_gradient(&b.body(WidgetState::DISABLED), &rest),
        other_checked_disabled_gradient: other_gradient(&checked_off, &checked_rest),
        background: fill_of(&rest, "button.body(NONE).fill")?,
        hover_background: state_layer(&hover, "button.body(HOVER).fill")?,
        active_background: state_layer(&pressed, "button.body(PRESSED).fill")?,
        disabled_background: state_fill_of(
            &b.body(WidgetState::DISABLED),
            "button.body(DISABLED).fill",
        )?,
        checked_disabled_background: flagged(
            &b.body(WidgetState::DISABLED),
            &b.body(
                ButtonQuery::new(WidgetState::DISABLED | WidgetState::CHECKED)
                    .asking(WidgetState::DISABLED),
            ),
            PartStated::FILL,
            |p| fill(p, "button.body(DISABLED|CHECKED).fill"),
        )?,
        checked_background,
        label: text_color_of(&b.label(WidgetState::NONE)),
        hover_label: state_text_color(&b.label(WidgetState::HOVER), "button.label(HOVER).color")?,
        active_label: state_text_color(
            &b.label(WidgetState::PRESSED),
            "button.label(PRESSED).color",
        )?,
        disabled_label: state_text_color(
            &b.label(WidgetState::DISABLED),
            "button.label(DISABLED).color",
        )?,
        checked_label,
        checked_states: checked_states(
            |query: ButtonQuery| b.body(query),
            |query: ButtonQuery| b.label(query),
            (checked_background, checked_label),
            (
                "button.body(HOVER|CHECKED).fill",
                "button.body(PRESSED|CHECKED).fill",
            ),
        )?,
        disabled_opacity: b.disabled_opacity,
        border: part_outline!(rest, "button.body(NONE)")?,
        primary_border: part_outline!(primary, "button.body(NONE; variant=Primary)")?,
        hover_border_color: state_line(&hover, "button.body(HOVER).stroke.color")?,
        pressed_border_color: state_line(&pressed, "button.body(PRESSED).stroke.color")?,
        primary_hover_border_color: state_line(
            &b.body(ButtonQuery::primary().state(WidgetState::HOVER)),
            "button.body(HOVER; variant=Primary).stroke.color",
        )?,
        primary_pressed_border_color: state_line(
            &b.body(ButtonQuery::primary().state(WidgetState::PRESSED)),
            "button.body(PRESSED; variant=Primary).stroke.color",
        )?,
        disabled_border_color: state_line(
            &b.body(WidgetState::DISABLED),
            "button.body(DISABLED).stroke.color",
        )?,
        primary_disabled_border_color: state_line(
            &primary_off,
            "button.body(DISABLED; variant=Primary).stroke.color",
        )?,
        // A checked toggle's own strokes, which [`button_toggle`] reads alone.
        checked_borders: CheckedBorders::default(),
        primary_background: fill_of(&primary, "button.body(NONE; variant=Primary).fill")?,
        primary_label: text_color_of(&b.label(ButtonQuery::primary())),
        primary_hover_background: state_layer(
            &b.body(ButtonQuery::primary().state(WidgetState::HOVER)),
            "button.body(HOVER; variant=Primary).fill",
        )?,
        primary_active_background: state_layer(
            &b.body(ButtonQuery::primary().state(WidgetState::PRESSED)),
            "button.body(PRESSED; variant=Primary).fill",
        )?,
        primary_hover_label: state_text_color(
            &b.label(ButtonQuery::primary().state(WidgetState::HOVER)),
            "button.label(HOVER; variant=Primary).color",
        )?,
        primary_active_label: state_text_color(
            &b.label(ButtonQuery::primary().state(WidgetState::PRESSED)),
            "button.label(PRESSED; variant=Primary).color",
        )?,
        primary_disabled_background: state_fill_of(
            &primary_off,
            "button.body(DISABLED; variant=Primary).fill",
        )?,
        primary_disabled_label: state_text_color(
            &b.label(ButtonQuery::primary().state(WidgetState::DISABLED)),
            "button.label(DISABLED; variant=Primary).color",
        )?,
        primary_other_disabled_gradient: other_gradient(&primary_off, &primary),
        default_background: state_fill_of(&default, "button.body(DEFAULT).fill")?,
        default_label: state_text_color(
            &b.label(WidgetState::DEFAULT),
            "button.label(DEFAULT).color",
        )?,
        default_border_color: state_line(&default, "button.body(DEFAULT).stroke.color")?,
        window_background: to_color(stated(c.window.background, "colors.window.background")?),
        window_text: to_color(stated(c.window.foreground, "colors.window.foreground")?),
    })
}

/// What [`old::button_destructive_from`] reads: [`button_source`] with the
/// destructive button's fills, labels and strokes (`variant=Destructive`)
/// in place of the push button's and the primary one's; `None`
/// where the theme states no destructive button of its own, its body and its
/// label being the push button's at rest, under the pointer and pressed.
fn destructive_source(r: &ResolvedTheme) -> Mapped<Option<ButtonSource>> {
    let b = &r.button;
    let at = |state: WidgetState| ButtonQuery::destructive().state(state);
    let own = [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED]
        .into_iter()
        .any(|state| b.body(at(state)) != b.body(state) || b.label(at(state)) != b.label(state));
    if !own {
        return Ok(None);
    }
    let rest = b.body(at(WidgetState::NONE));
    let hover = b.body(at(WidgetState::HOVER));
    let pressed = b.body(at(WidgetState::PRESSED));
    let disabled = b.body(at(WidgetState::DISABLED));
    let background = fill_of(&rest, "button.body(NONE; variant=Destructive).fill")?;
    let label = text_color_of(&b.label(at(WidgetState::NONE)));
    Ok(Some(ButtonSource {
        background,
        primary_background: background,
        primary_hover_background: state_layer(
            &hover,
            "button.body(HOVER; variant=Destructive).fill",
        )?,
        primary_active_background: state_layer(
            &pressed,
            "button.body(PRESSED; variant=Destructive).fill",
        )?,
        disabled_background: state_fill_of(
            &disabled,
            "button.body(DISABLED; variant=Destructive).fill",
        )?,
        label,
        primary_label: label,
        primary_hover_label: state_text_color(
            &b.label(at(WidgetState::HOVER)),
            "button.label(HOVER; variant=Destructive).color",
        )?,
        primary_active_label: state_text_color(
            &b.label(at(WidgetState::PRESSED)),
            "button.label(PRESSED; variant=Destructive).color",
        )?,
        disabled_label: state_text_color(
            &b.label(at(WidgetState::DISABLED)),
            "button.label(DISABLED; variant=Destructive).color",
        )?,
        border: part_outline!(rest, "button.body(NONE; variant=Destructive)")?,
        hover_border_color: state_line(
            &hover,
            "button.body(HOVER; variant=Destructive).stroke.color",
        )?,
        pressed_border_color: state_line(
            &pressed,
            "button.body(PRESSED; variant=Destructive).stroke.color",
        )?,
        disabled_border_color: state_line(
            &disabled,
            "button.body(DISABLED; variant=Destructive).stroke.color",
        )?,
        ..button_source(r)?
    }))
}

/// [`CheckedBorders`] of the 0.8.0 model: a checked push button's stroke at
/// rest where a rule states `button.body(CHECKED)`'s; under the pointer and
/// pressed the theme's answer for `CHECKED | HOVER` and `CHECKED | PRESSED`
/// where it states the stroke for `CHECKED` by the spec's two queries
/// (spec §2, `from_state`: `CHECKED` alone, or the state's own query asking
/// `CHECKED`); disabled its answer for `DISABLED | CHECKED` where it states
/// the stroke so for `CHECKED` or for `DISABLED`, the two flags the style
/// keeps a treatment of there. Each `None` where it does not, and the
/// unchecked button's border stays in that status (spec §10, rule 0a).
/// Each is drawn at the width the theme states for it: iced draws a
/// button's border on its bounds and lays it out by its padding alone
/// ([`old::Outline::with_state`]), so the width moves no content.
fn checked_borders(r: &ResolvedTheme) -> Mapped<CheckedBorders> {
    let b = &r.button;
    let read = |part: &PartStyle, (color, width): (&'static str, &'static str)| {
        Ok(StateLine {
            line: line_or_none(part, color)?,
            width: stroke_width(part, width)?,
        })
    };
    let checked = b.body(WidgetState::CHECKED);
    let at = |state: WidgetState, flag: WidgetState| b.body(ButtonQuery::new(state).asking(flag));
    let on = |state: WidgetState, homes| {
        flagged(
            &checked,
            &at(WidgetState::CHECKED | state, WidgetState::CHECKED),
            PartStated::STROKE,
            |p| read(p, homes),
        )
    };
    let rest = checked
        .from_state
        .contains(PartStated::STROKE)
        .then(|| {
            read(
                &checked,
                (
                    "button.body(CHECKED).stroke.color",
                    "button.body(CHECKED).stroke.width",
                ),
            )
        })
        .transpose()?;
    let hover = on(
        WidgetState::HOVER,
        (
            "button.body(HOVER|CHECKED).stroke.color",
            "button.body(HOVER|CHECKED).stroke.width",
        ),
    )?;
    let pressed = on(
        WidgetState::PRESSED,
        (
            "button.body(PRESSED|CHECKED).stroke.color",
            "button.body(PRESSED|CHECKED).stroke.width",
        ),
    )?;
    let both = WidgetState::DISABLED | WidgetState::CHECKED;
    let homes = (
        "button.body(DISABLED|CHECKED).stroke.color",
        "button.body(DISABLED|CHECKED).stroke.width",
    );
    let disabled = match on(WidgetState::DISABLED, homes)? {
        Some(line) => Some(line),
        None => flagged(
            &b.body(WidgetState::DISABLED),
            &at(both, WidgetState::DISABLED),
            PartStated::STROKE,
            |p| read(p, homes),
        )?,
    };
    Ok(CheckedBorders {
        rest,
        hover,
        pressed,
        disabled,
    })
}

/// A part's stroke width where a rule states its stroke for the queried
/// state (its `from_state` bit), as [`stroke_width`] reads it; `None`
/// where none does.
fn state_stroke_width(part: &PartStyle, home: &'static str) -> Mapped<Option<f32>> {
    if part.from_state.contains(PartStated::STROKE) {
        stroke_width(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// [`ToolbarOutline`] of the 0.8.0 model: `toolbar.button(NONE)`'s stroke
/// and corners, `button.body(NONE)`'s corners where it states none
/// (`tool_body`), the width of each state's stroke a rule states, a disabled
/// button's stroke where a rule states it for `DISABLED`
/// (`toolbar.button(DISABLED)`), and a disabled checked button's stroke, the
/// theme's answer for
/// `DISABLED | CHECKED` where it states the stroke for `CHECKED` or for
/// `DISABLED` by the spec's two queries (spec §2, `from_state`), as
/// [`checked_borders`] reads a checked push button's.
pub(super) fn toolbar_outline(r: &ResolvedTheme) -> Mapped<ToolbarOutline> {
    let t = &r.toolbar;
    let width = |state: WidgetState, home| state_stroke_width(&t.button(state), home);
    let (hover, pressed, checked) = (
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::CHECKED,
    );
    let both = WidgetState::DISABLED | checked;
    let read = |part: &PartStyle| {
        Ok(StateLine {
            line: line_or_none(part, "toolbar.button(DISABLED|CHECKED).stroke.color")?,
            width: stroke_width(part, "toolbar.button(DISABLED|CHECKED).stroke.width")?,
        })
    };
    let on = |flag: WidgetState| {
        flagged(
            &t.button(flag),
            &t.button(asking(both, flag)),
            PartStated::STROKE,
            read,
        )
    };
    let checked_disabled = match on(checked)? {
        Some(line) => Some(line),
        None => on(WidgetState::DISABLED)?,
    };
    let off = t.button(WidgetState::DISABLED);
    let disabled = if off.from_state.contains(PartStated::STROKE) {
        Some(StateLine {
            line: line_or_none(&off, "toolbar.button(DISABLED).stroke.color")?,
            width: stroke_width(&off, "toolbar.button(DISABLED).stroke.width")?,
        })
    } else {
        None
    };
    Ok(ToolbarOutline {
        rest: part_outline!(
            super::tool_body(r, WidgetState::NONE.into()),
            "toolbar.button(NONE)"
        )?,
        hover_width: width(hover, "toolbar.button(HOVER).stroke.width")?,
        pressed_width: width(pressed, "toolbar.button(PRESSED).stroke.width")?,
        checked_width: width(checked, "toolbar.button(CHECKED).stroke.width")?,
        checked_hover_width: width(
            hover | checked,
            "toolbar.button(HOVER|CHECKED).stroke.width",
        )?,
        checked_pressed_width: width(
            pressed | hover | checked,
            "toolbar.button(PRESSED|HOVER|CHECKED).stroke.width",
        )?,
        disabled,
        checked_disabled,
    })
}

/// [`CheckedStates`] of the 0.8.0 model, of a button whose part in a state
/// is `body`'s and whose label is `label`'s: a checked button's fill under
/// the pointer and pressed is asked of the theme only where it states the
/// checked fill for `CHECKED`, by the spec's two queries (spec §2,
/// `from_state`): `CHECKED` alone (`checked`'s fill), or the state's own
/// query asking `CHECKED`; its label only where it states the checked label
/// so (`checked`'s label, or the state's own query); each then the theme's
/// answer for `CHECKED | HOVER` and `CHECKED | PRESSED` (spec §10, rule 0:
/// "what the theme states for the state is laid over"). Where it does not,
/// the checked button is iced's own way of showing the state in every
/// status (spec §10, rule 0a). `homes` are the hovered and the pressed
/// fill's.
fn checked_states<V: Default>(
    body: impl Fn(StyleQuery<V>) -> PartStyle,
    label: impl Fn(StyleQuery<V>) -> TextStyle,
    checked: (Option<iced_core::Color>, Option<iced_core::Color>),
    homes: (&'static str, &'static str),
) -> Mapped<CheckedStates> {
    let (checked_fill, checked_label) = checked;
    let at = |state: WidgetState| {
        StyleQuery::<V>::new(WidgetState::CHECKED | state).asking(WidgetState::CHECKED)
    };
    let fill = |state: WidgetState, home| {
        let part = body(at(state));
        if checked_fill.is_some() || part.from_state.contains(PartStated::FILL) {
            fill_of(&part, home)
        } else {
            Ok(None)
        }
    };
    let label_in = |state: WidgetState| {
        let text = label(at(state));
        (checked_label.is_some() || text.from_state.contains(TextStated::COLOR))
            .then(|| text_color_of(&text))
            .flatten()
    };
    Ok(CheckedStates {
        hover_background: fill(WidgetState::HOVER, homes.0)?,
        pressed_background: fill(WidgetState::PRESSED, homes.1)?,
        hover_label: label_in(WidgetState::HOVER),
        pressed_label: label_in(WidgetState::PRESSED),
    })
}

/// [`ToolbarButtonSource`] of the 0.8.0 model: a checked button's fill and
/// label under the pointer and pressed as [`checked_states`] reads them,
/// and a disabled one's fill and label the theme's answers for the state it
/// is in, `DISABLED | CHECKED` where checked.
fn toolbar_button_source(r: &ResolvedTheme) -> Mapped<ToolbarButtonSource> {
    let t = &r.toolbar;
    let both = WidgetState::DISABLED | WidgetState::CHECKED;
    let hover = t.button(WidgetState::HOVER);
    let checked = t.button(WidgetState::CHECKED);
    let checked_background = state_fill_of(&checked, "toolbar.button(CHECKED).fill")?;
    let checked_label = state_text_color(
        &t.button_label(WidgetState::CHECKED),
        "toolbar.button_label(CHECKED).color",
    )?;
    Ok(ToolbarButtonSource {
        outline: toolbar_outline(r)?,
        rest_background: fill_of(&t.button(WidgetState::NONE), "toolbar.button(NONE).fill")?,
        disabled_background: fill_of(
            &t.button(WidgetState::DISABLED),
            "toolbar.button(DISABLED).fill",
        )?,
        checked_disabled_background: fill_of(
            &t.button(both),
            "toolbar.button(DISABLED|CHECKED).fill",
        )?,
        hover_background: state_layer(&hover, "toolbar.button(HOVER).fill")?,
        active_background: state_layer(
            &t.button(WidgetState::PRESSED),
            "toolbar.button(PRESSED).fill",
        )?,
        checked_background,
        checked_states: checked_states(
            |query: StyleQuery| t.button(query),
            |query: StyleQuery| t.button_label(query),
            (checked_background, checked_label),
            (
                "toolbar.button(HOVER|CHECKED).fill",
                "toolbar.button(PRESSED|CHECKED).fill",
            ),
        )?,
        hover_border_color: state_line(&hover, "toolbar.button(HOVER).stroke.color")?,
        checked_border_color: state_line(&checked, "toolbar.button(CHECKED).stroke.color")?,
        pressed_border_color: state_line(
            &t.button(WidgetState::PRESSED),
            "toolbar.button(PRESSED).stroke.color",
        )?,
        checked_hover_border_color: state_line(
            &t.button(WidgetState::HOVER | WidgetState::CHECKED),
            "toolbar.button(HOVER|CHECKED).stroke.color",
        )?,
        checked_pressed_border_color: state_line(
            &t.button(WidgetState::PRESSED | WidgetState::HOVER | WidgetState::CHECKED),
            "toolbar.button(PRESSED|HOVER|CHECKED).stroke.color",
        )?,
        labels: ToolbarLabels {
            rest: text_color_of(&t.button_label(WidgetState::NONE)),
            hover: state_text_color(
                &t.button_label(WidgetState::HOVER),
                "toolbar.button_label(HOVER).color",
            )?,
            pressed: state_text_color(
                &t.button_label(WidgetState::PRESSED),
                "toolbar.button_label(PRESSED).color",
            )?,
            checked: checked_label,
            disabled: state_text_color(
                &t.button_label(WidgetState::DISABLED),
                "toolbar.button_label(DISABLED).color",
            )?,
            checked_disabled: t
                .button_label(WidgetState::DISABLED)
                .from_state
                .union(
                    t.button_label(asking(both, WidgetState::DISABLED))
                        .from_state,
                )
                .contains(TextStated::COLOR)
                .then(|| text_color_of(&t.button_label(both)))
                .flatten(),
        },
    })
}

/// The platform's own plain button, for `button(..).style(..)`.
///
/// This is the neutral class, so it replaces `iced_widget::button::secondary`,
/// which paints the palette's `secondary` family and derives its hovered fill
/// by strengthening that slot. It is not iced's *default* class: a `Button`
/// with no `.style(..)` gets `button::primary` (`button.rs:588-590`), which
/// [`button_primary`] replaces. An iced button takes no keyboard focus
/// (iced_widget 0.14.2 `src/button.rs:257-273`), so a focused state has no
/// receiver. `shadow` and `snap` come from `button::Style::default()`;
/// `snap` is a renderer setting (`cfg!(feature = "crisp")`).
///
/// Disabled, it is outlined in `button.body(DISABLED)`'s stroke where a rule
/// states it for `DISABLED`, else in the one at rest, faded as the fill is.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background or
/// foreground, or states a value in a form iced cannot draw (a concentric
/// radius); a value at rest it leaves
/// unstated is iced's own class's (spec §10, rule 0).
pub fn button(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    Ok(ButtonShown::plain(r).with(old::button_from(&button_source(r)?)))
}

/// The platform's own toggle button, for `button(..).style(..)`: [`button`]
/// while it is off, and while `checked` a toggle button that is on.
///
/// iced's button has no checked status,
/// so a checked toggle whose theme states no checked fill
/// (`button.body(CHECKED)`) is drawn in [`button_primary`]'s fill and label
/// in the same status, a stated `button.label(CHECKED)` laid over; its
/// corners and shadow are the unchecked button's, and so is its outline in a
/// status the theme states no checked stroke for: a checked stroke stated
/// for `CHECKED` is drawn at rest, and under the pointer, pressed and
/// disabled the theme's answer for `CHECKED | HOVER`, `CHECKED | PRESSED`
/// and `DISABLED | CHECKED` where it states it by the spec's two queries
/// for `CHECKED`, or for `DISABLED` there. A disabled toggle that is off
/// takes `button.body(DISABLED)`'s stroke where a rule states it for
/// `DISABLED`, as [`button`]. A stated checked
/// fill is lettered in `button.label(CHECKED)` where stated, else in the
/// label at rest (spec §10, rule 0a). Where the theme states the checked
/// fill, a checked button under the pointer and pressed is filled in
/// `button.body(CHECKED | HOVER)`'s and `button.body(CHECKED | PRESSED)`'s;
/// where it states the checked label, it is lettered in
/// `button.label(CHECKED | HOVER)`'s and `(CHECKED | PRESSED)`'s (spec §10,
/// rule 0), as [`toolbar_button`]. Where the theme states the disabled fill
/// (`button.body(DISABLED)`), a disabled checked toggle is filled in its
/// answer for `button.body(DISABLED | CHECKED)`, as a disabled checked
/// toolbar button is.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background or
/// foreground, or states a value in a form iced cannot draw (a concentric
/// radius); a value at rest it leaves
/// unstated is iced's own class's (spec §10, rule 0).
pub fn button_toggle(
    r: &ResolvedTheme,
    checked: bool,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    let source = ButtonSource {
        checked_borders: checked_borders(r)?,
        ..button_source(r)?
    };
    let shown = if checked {
        ButtonShown::toggle(r)
    } else {
        ButtonShown::plain(r)
    };
    Ok(shown.with(old::button_toggle_from(&source, checked)))
}

/// A toolbar's button, for `button(..).style(..)`: in the toolbar's states
/// where the theme states them, and `checked` a toolbar button that is on.
///
/// iced has no toolbar and no flat button class; this replaces the flat
/// button an application would otherwise build. iced lays a button out by
/// its padding and draws the border on its bounds (iced_widget 0.14.2
/// `src/button.rs:379-385`), so the border's width moves no content.
/// `shadow` and `snap` come from `button::Style::default()`, as
/// [`button`]'s do.
///
/// A checked button whose theme states
/// no checked fill (`toolbar.button(CHECKED)`) is drawn in
/// [`button_primary`]'s fill and label in the same status, a stated
/// `toolbar.button_label(CHECKED)` laid over, and a stated checked fill lettered in
/// it, else in the label at rest, as [`button_toggle`] (spec §10, rule 0a).
/// Where the theme states the checked fill, a checked button under the
/// pointer and pressed is filled in `toolbar.button(CHECKED | HOVER)`'s and
/// `toolbar.button(CHECKED | PRESSED)`'s; where it states the checked label,
/// it is lettered in `toolbar.button_label(CHECKED | HOVER)`'s and
/// `(CHECKED | PRESSED)`'s (spec §10, rule 0). A button that is off is filled
/// at rest in `toolbar.button(NONE)`'s fill, and a disabled one in
/// `toolbar.button(DISABLED)`'s, a disabled checked one in
/// `toolbar.button(DISABLED | CHECKED)`'s, each where stated, else in none.
/// A hovered or pressed fill is `toolbar.button(HOVER)`'s or
/// `toolbar.button(PRESSED)`'s where a rule states it, else iced's own
/// (spec §10, rule 0), never the push button's. The labels are
/// `toolbar.button_label(<state>)`'s: at rest where stated, else iced's
/// own; another state's where a rule states it, a disabled checked one's that
/// of `(DISABLED | CHECKED)` where a rule states one for `DISABLED`, else as
/// iced's own class derives it from the label at rest, never the push
/// button's. The outline
/// is the toolbar button's own (spec §5, the toolbar's `button` part):
/// `toolbar.button(NONE)`'s stroke, iced's own neutral class's where
/// unstated (spec §10, rule 0), and a state's stroke a rule states drawn at
/// that stroke's width, never the push button's (`button.body(NONE)`); its
/// corners `toolbar.button(NONE)`'s, the push button's where unstated, as
/// its padding is ([`crate::widgets::tool_button_padding`]), else iced's
/// own; a disabled one's outline `toolbar.button(DISABLED)`'s
/// where a rule states the stroke for `DISABLED`, else the outline at rest;
/// a disabled checked one's `toolbar.button(DISABLED | CHECKED)`'s where the
/// theme states the stroke for `CHECKED` or for `DISABLED` by the spec's two
/// queries, else the outline at rest. A disabled button's fill and outline
/// are faded by `colors.disabled_opacity` where the theme draws the disabled
/// part as the enabled one, checked or not; else its disabled look is the
/// dimmed one.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background or
/// foreground, or states a value in a form iced cannot draw (a concentric
/// radius); a value at rest it leaves
/// unstated is iced's own class's (spec §10, rule 0).
pub fn toolbar_button(
    r: &ResolvedTheme,
    checked: bool,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    use iced_widget::button::Status;

    let style = toolbar_button_undimmed(r, checked)?;
    let on = if checked {
        WidgetState::CHECKED
    } else {
        WidgetState::NONE
    };
    let [enabled, disabled] = [on, on | WidgetState::DISABLED].map(|state| {
        let part = r.toolbar.button(state);
        (part.fill, part.stroke, part.corners, part.shadows)
    });
    let opacity = (enabled == disabled).then_some(r.colors.disabled_opacity);
    Ok(move |theme: &Theme, status| {
        let drawn = style(theme, status);
        match (status, opacity) {
            (Status::Disabled, Some(opacity)) => old::faded_body(drawn, opacity),
            _ => drawn,
        }
    })
}

/// [`toolbar_button`] with no opacity laid over a disabled button's body,
/// which `widgets::Button` fades as one part.
pub(crate) fn toolbar_button_undimmed(
    r: &ResolvedTheme,
    checked: bool,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    let style = old::toolbar_button_from(&button_source(r)?, &toolbar_button_source(r)?, checked);
    Ok(ButtonShown::tool(r, checked).with(style))
}

/// [`toolbar_button_undimmed`] of a button whose line and corners at rest,
/// and in each state the theme states no line for, are `rest`'s.
pub(crate) fn toolbar_button_outlined(
    r: &ResolvedTheme,
    checked: bool,
    rest: &PartStyle,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    let mut source = toolbar_button_source(r)?;
    source.outline.rest = part_outline!(*rest, "toolbar.button(NONE)")?;
    let style = old::toolbar_button_from(&button_source(r)?, &source, checked);
    Ok(ButtonShown::tool(r, checked).with(style))
}

/// The platform's own primary button, for `button(..).style(..)`.
///
/// Replaces `iced_widget::button::primary`, which is also iced's *default*
/// class (`button.rs:588-590`): it paints the palette's `primary` family and
/// derives its hovered fill by strengthening that slot. See `class_button`
/// for the disabled state and the border, which is the primary variant's own
/// (windows-11 lays its stroke inside the box, the plain button's outside).
/// Where the theme states the primary fill, the hovered and pressed fills
/// are iced's own derivation, but from the primary fill, not from the
/// palette slot `button::primary` reads: the pair is generated here as iced
/// generates the palette's (`Primary::generate`, `palette.rs:504-516`,
/// called by `Extended::generate` at `:394-421`), and painted as
/// `button::primary` paints it (`button.rs:598-610`): the pair's `strong`
/// fill while hovered, its `base` fill while pressed, and its label in both.
///
/// Disabled, it is filled in `button.body(DISABLED; variant=Primary).fill`
/// and lettered in `button.label(DISABLED; variant=Primary).color` where a
/// rule states that fill for `DISABLED`, one that names no variant too, else
/// in its pair at rest, faded; outlined in
/// `button.body(DISABLED; variant=Primary)`'s stroke where a rule states it
/// for `DISABLED` (windows-11: none), else in the one at rest, faded as the
/// fill is.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background or
/// foreground, or states a value in a form iced cannot draw (a concentric
/// radius); a value at rest it leaves
/// unstated is iced's own class's (spec §10, rule 0).
pub fn button_primary(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    Ok(ButtonShown::primary(r).with(old::button_primary_from(&button_source(r)?)))
}

/// The platform's own default button, the one Enter activates in a dialog, for
/// `button(..).style(..)`.
///
/// Where the theme states no fill of its own for the default button, it is
/// [`button_primary`] in every state: the default button is the primary one
/// on macOS and Windows (`docs/platform-facts.md` §2.3).
/// Where it states one, a disabled default button is the disabled plain one
/// in the theme's fill and stroke for `button.body(DISABLED|DEFAULT)`.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background or
/// foreground, or states a value in a form iced cannot draw (a concentric
/// radius); a value at rest it leaves
/// unstated is iced's own class's (spec §10, rule 0).
pub fn button_default(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    let source = button_source(r)?;
    let alone = r.button.body(WidgetState::DISABLED);
    let off = disabled_default(r);
    let disabled = ButtonSource {
        disabled_background: flagged(&alone, &off, PartStated::FILL, |p| {
            fill(p, "button.body(DISABLED|DEFAULT).fill")
        })?,
        disabled_border_color: flagged(&alone, &off, PartStated::STROKE, |p| {
            line_or_none(p, "button.body(DISABLED|DEFAULT).stroke.color")
        })?,
        other_disabled_gradient: other_gradient(&off, &r.button.body(WidgetState::NONE)),
        ..source
    };
    Ok(ButtonShown::of_default(r).with(old::button_default_from(&source, &disabled)))
}

/// The body of a disabled default button, asked for `DISABLED`.
fn disabled_default(r: &ResolvedTheme) -> PartStyle {
    let both = WidgetState::DISABLED | WidgetState::DEFAULT;
    (r.button).body(ButtonQuery::new(both).asking(WidgetState::DISABLED))
}

/// The platform's own destructive button, for `button(..).style(..)`.
///
/// Replaces `iced_widget::button::danger`, which paints the palette's `danger`
/// family on a hardcoded `border::rounded(2)`. Where the theme states a
/// destructive button, a body or a label of `variant=Destructive` other than
/// the push button's at rest, under the pointer or pressed, it is that one,
/// each state's fill, label and stroke read as [`button_primary`] reads the
/// primary button's. Where it states none, the idle fill is the error
/// role's fill, the label its foreground where the theme states one
/// (`RequiredValue::StatusForeground`), else the text iced pairs with the
/// fill; see `class_button` for what the other states are and why.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background or
/// foreground, or states a value in a form iced cannot draw (a concentric
/// radius); a value at rest it leaves
/// unstated is iced's own class's (spec §10, rule 0).
pub fn button_danger(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    let stated = destructive_source(r)?.map(|source| old::button_destructive_from(&source));
    let of_the_role = old::class_button(
        &button_source(r)?,
        Some(to_color(r.colors.error.fill)),
        super::status_text(r, StatusKind::Error),
        iced_widget::button::danger,
    );
    Ok(
        move |theme: &Theme, status: iced_widget::button::Status| match &stated {
            Some(stated) => stated(theme, status),
            None => of_the_role(theme, status),
        },
    )
}

/// The platform's own confirming button, for `button(..).style(..)`.
///
/// Replaces `iced_widget::button::success`. The idle fill is the success
/// role's fill, the label its foreground where the theme states one, else
/// the text iced pairs with the fill; see `class_button` for what the other
/// states are and why.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background or
/// foreground, or states a value in a form iced cannot draw (a concentric
/// radius); a value at rest it leaves
/// unstated is iced's own class's (spec §10, rule 0).
pub fn button_success(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    Ok(old::class_button(
        &button_source(r)?,
        Some(to_color(r.colors.success.fill)),
        super::status_text(r, StatusKind::Success),
        iced_widget::button::success,
    ))
}

/// The platform's own risky-action button, for `button(..).style(..)`.
///
/// Replaces `iced_widget::button::warning`. The idle fill is the warning
/// role's fill, the label its foreground where the theme states one, else
/// the text iced pairs with the fill; see `class_button` for what the other
/// states are and why.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background or
/// foreground, or states a value in a form iced cannot draw (a concentric
/// radius); a value at rest it leaves
/// unstated is iced's own class's (spec §10, rule 0).
pub fn button_warning(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    Ok(old::class_button(
        &button_source(r)?,
        Some(to_color(r.colors.warning.fill)),
        super::status_text(r, StatusKind::Warning),
        iced_widget::button::warning,
    ))
}

/// The platform's own hyperlink, as a button, for `button(..).style(..)`.
///
/// Replaces `iced_widget::button::text`, which paints the window's own label
/// and dims it to 80 % alpha on hover; the platform states its link colours
/// instead. The link carries no stroke and no shadow geometry, so the
/// border's colour and width, `shadow` and `snap` are iced's own for a text
/// button. The corners its fill is drawn in are `link.container(NONE)`'s,
/// else those of a button of the link variant (`button.body(variant=Link)`),
/// whose padding the link takes too.
///
/// Disabled its label is `link.label(DISABLED)`'s, where that is the one at
/// rest faded by the theme's
/// `colors.disabled_opacity`, the link stating none of its own. A label no
/// rule states for `HOVER` or `PRESSED` is the one at rest. A hover
/// fill no `HOVER` rule states is iced's own text button's, and so is each
/// of the fill and the label at rest and the disabled label the theme
/// leaves unstated (spec §10, rule 0).
///
/// # Errors
///
/// [`super::Unmapped`] where a state's fill is stated in a form iced cannot
/// paint (a layered paint with no fallback colour).
pub fn button_link(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    link(r, false)
}

/// The platform's own hyperlink, visited or not, as a button, for
/// `button(..).style(..)`: [`button_link`] where `visited` is false; where
/// it is true, the label at rest `link.label(VISITED)`, hovered and pressed
/// `link.label(VISITED|HOVER)` and `link.label(VISITED|PRESSED)` where a
/// rule states them (a `VISITED` rule, or the unvisited `HOVER` and
/// `PRESSED` ones the model applies to a visited link too), the label at
/// rest otherwise. Whether a link was visited the application says.
///
/// # Errors
///
/// [`super::Unmapped`] where a state's fill or label is stated in a form
/// iced cannot paint (a layered paint with no fallback colour).
pub fn link(
    r: &ResolvedTheme,
    visited: bool,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    Ok(old::button_link_from(&link_source(r, visited)?))
}

/// A button that looks like the background, for `button(..).style(..)`:
/// replaces `iced_widget::button::background`, as [`button_flat`] draws it
/// (its label, its border and its homes) with each status's fill laid over
/// the window background, `colors.window.background` (opaque in every
/// preset; a translucent one is handed on as stated): the window
/// itself at rest, the stated hovered, pressed and disabled flat fills
/// (`button.body(HOVER; variant=Flat).fill`, `(PRESSED; ..)`,
/// `(DISABLED; ..)`) over it, the window where no rule states the disabled
/// one, and
/// iced's own `background.weak` and `background.strong` where a rule states
/// no hovered or pressed one (spec §10, rule 0): the slots iced_widget 0.14.2 `button.rs`
/// `background` reads hovered and pressed, under the palette the connector
/// installs, where `background.weak.color` is the theme's surface
/// (`extended::apply_overrides`).
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background, or as
/// [`button_flat`].
pub fn button_background(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    use iced_widget::button::Status;
    let look = button_flat(r, false)?;
    let b = &r.button;
    let window = to_color(stated(
        r.colors.window.background,
        "colors.window.background",
    )?);
    let hover = state_fill_of(
        &b.body(flat(WidgetState::HOVER)),
        "button.body(HOVER; variant=Flat).fill",
    )?;
    let pressed = state_fill_of(
        &b.body(flat(WidgetState::PRESSED)),
        "button.body(PRESSED; variant=Flat).fill",
    )?;
    let disabled = state_fill_of(
        &b.body(flat(WidgetState::DISABLED)),
        "button.body(DISABLED; variant=Flat).fill",
    )?;
    let over = move |fill: iced_core::Color| old::composite_over(fill, window);
    Ok(move |theme: &Theme, status: Status| {
        let p = theme.extended_palette();
        let fill = match status {
            Status::Active => window,
            Status::Disabled => disabled.map_or(window, over),
            Status::Hovered => hover.map_or(p.background.weak.color, over),
            Status::Pressed => pressed.map_or(p.background.strong.color, over),
        };
        iced_widget::button::Style {
            background: Some(iced_core::Background::Color(fill)),
            ..look(theme, status)
        }
    })
}

/// The query of a flat button in `state`: `ButtonQuery::flat`, the
/// `variant=Flat` button of the table of homes.
pub(crate) fn flat(state: WidgetState) -> ButtonQuery {
    ButtonQuery::flat().state(state)
}

/// The query of a flat button checked in `state`, `CHECKED | state`,
/// asking `CHECKED` (`StyleQuery::asking`): the second of the spec's two
/// queries for the checked look [`button_flat`] keeps its own way of
/// showing, the first `flat(CHECKED)` (spec §2, `from_state`).
fn flat_checked(state: WidgetState) -> ButtonQuery {
    flat(WidgetState::CHECKED | state).asking(WidgetState::CHECKED)
}

/// The query of a disabled flat button that is on, asking what a rule
/// states for `DISABLED`.
fn flat_disabled_checked() -> ButtonQuery {
    flat(WidgetState::DISABLED | WidgetState::CHECKED).asking(WidgetState::DISABLED)
}

/// The border iced is handed for `part`'s stroke, a state's own, on a
/// button it paints `under` under: the stroke's colour laid over the fill
/// as its alignment lays it ([`Line::over`]), at its width, a stated
/// `Stroke::None` 0 wide; square, the caller rounds it.
fn state_border(
    part: &PartStyle,
    under: iced_core::Color,
    (color, width): (&'static str, &'static str),
) -> Mapped<iced_core::Border> {
    let line = line_or_none(part, color)?;
    Ok(iced_core::Border {
        color: line.over(under),
        width: line.width(stroke_width(part, width)?),
        ..iced_core::Border::default()
    })
}

/// The platform's own flat button, for `button(..).style(..)`, as the gpui
/// connector's `variants::ghost_button` reads its homes, each the flat
/// button's (`variant=Flat`): no fill and no frame at rest, its label
/// `button.label(NONE; variant=Flat).color`;
/// `button.body(HOVER; variant=Flat).fill` and
/// `button.label(HOVER; variant=Flat).color` under the pointer,
/// `button.body(PRESSED; variant=Flat).fill` and
/// `button.label(PRESSED; variant=Flat).color` while pressed;
/// `button.label(DISABLED; variant=Flat).color` disabled, faded by
/// `button.disabled_opacity` where it is the label at rest, another colour
/// being the dimmed one. Outlined hovered
/// by `button.body(HOVER; variant=Flat).stroke` and pressed by
/// `button.body(PRESSED; variant=Flat).stroke` where a rule states it for
/// the state (Breeze's Highlight pen), laid over that state's fill as its
/// alignment lays it, on the bounds, over the padding, so it moves nothing
/// (iced_widget 0.14.2 `src/button.rs`, `layout` and `draw`); rounded by
/// `button.body(NONE; variant=Flat).corners`. A rule that names no variant
/// answers the flat button's query too, so where no rule states the flat
/// button it takes the button's own states.
///
/// While `checked`, a toggle that is on, a state iced's button has no
/// status for (spec §10, rule 0a): filled in
/// `button.body(CHECKED; variant=Flat).fill` where a rule states it,
/// lettered in `button.label(CHECKED; variant=Flat).color` where a rule
/// states it, else in the label at rest; where no rule states the fill, in
/// [`button_primary`]'s fill and label in the same status, a stated checked
/// label laid over. Where the theme states the checked fill, label or
/// stroke for `CHECKED` by the spec's two queries (spec §2, `from_state`),
/// the checked button under the pointer and pressed takes the theme's
/// answer for `CHECKED | HOVER` and `CHECKED | PRESSED`, as
/// [`button_toggle`] draws the plain button; where none states the stroke,
/// it is outlined as the unchecked button in the same status.
///
/// Disabled, it is filled in `button.body(DISABLED; variant=Flat).fill`
/// where a rule states it, and while `checked` in the theme's answer for
/// `button.body(DISABLED | CHECKED; variant=Flat)`, its fill, its stroke and
/// its label, where a rule states that fill for `DISABLED`; where none does
/// it is drawn unchecked. A label unstated under the pointer or pressed
/// is the one at rest; each other property the theme leaves unstated in a
/// status is iced's own flat button's, `button::text` (spec §10, rule 0).
/// iced's button takes no keyboard focus; [`crate::widgets::Button`] draws
/// the focused look.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a value in a form iced cannot
/// draw (a layered fill with no fallback colour, a concentric radius), or
/// where [`button_primary`] maps none.
pub fn button_flat(
    r: &ResolvedTheme,
    checked: bool,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    use iced_widget::button::{Status, Style};
    let b = &r.button;
    let label = text_color_of(&b.label(flat(WidgetState::NONE)));
    let hover_part = b.body(flat(WidgetState::HOVER));
    let hover = state_fill_of(&hover_part, "button.body(HOVER; variant=Flat).fill")?;
    let hover_label = state_text_color(
        &b.label(flat(WidgetState::HOVER)),
        "button.label(HOVER; variant=Flat).color",
    )?;
    let pressed_part = b.body(flat(WidgetState::PRESSED));
    let pressed = state_fill_of(&pressed_part, "button.body(PRESSED; variant=Flat).fill")?;
    let pressed_label = state_text_color(
        &b.label(flat(WidgetState::PRESSED)),
        "button.label(PRESSED; variant=Flat).color",
    )?;
    let disabled = state_fill_of(
        &b.body(flat(WidgetState::DISABLED)),
        "button.body(DISABLED; variant=Flat).fill",
    )?;
    let off_label = |query: ButtonQuery, home| -> Mapped<Option<iced_core::Color>> {
        let stated = state_text_color(&b.label(query), home)?;
        Ok(stated.map(|off| match b.disabled_opacity {
            Some(opacity) if label == Some(off) => old::faded(off, opacity),
            _ => off,
        }))
    };
    let disabled_label = off_label(
        flat(WidgetState::DISABLED),
        "button.label(DISABLED; variant=Flat).color",
    )?;
    let checked_part = b.body(flat(WidgetState::CHECKED));
    let checked_fill = state_fill_of(&checked_part, "button.body(CHECKED; variant=Flat).fill")?;
    let checked_label = state_text_color(
        &b.label(flat(WidgetState::CHECKED)),
        "button.label(CHECKED; variant=Flat).color",
    )?;
    let checked_stroke = checked_part.from_state.contains(PartStated::STROKE);
    let homes = [
        (
            "button.body(CHECKED; variant=Flat).fill",
            "button.body(CHECKED; variant=Flat).stroke.color",
            "button.body(CHECKED; variant=Flat).stroke.width",
        ),
        (
            "button.body(HOVER|CHECKED; variant=Flat).fill",
            "button.body(HOVER|CHECKED; variant=Flat).stroke.color",
            "button.body(HOVER|CHECKED; variant=Flat).stroke.width",
        ),
        (
            "button.body(PRESSED|CHECKED; variant=Flat).fill",
            "button.body(PRESSED|CHECKED; variant=Flat).stroke.color",
            "button.body(PRESSED|CHECKED; variant=Flat).stroke.width",
        ),
    ];
    let mut checked_states = [(None, None, None); 3];
    for ((slot, state), (fill_home, color_home, width_home)) in checked_states
        .iter_mut()
        .zip([WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED])
        .zip(homes)
    {
        let part = b.body(flat_checked(state));
        let lettering = b.label(flat_checked(state));
        let fill = if checked_fill.is_some() || part.from_state.contains(PartStated::FILL) {
            fill_of(&part, fill_home)?.or(checked_fill)
        } else {
            None
        };
        let label = if checked_label.is_some() || lettering.from_state.contains(TextStated::COLOR) {
            text_color_of(&lettering).or(checked_label)
        } else {
            None
        };
        let edge = if checked_stroke || part.from_state.contains(PartStated::STROKE) {
            Some((
                line_or_none(&part, color_home)?,
                stroke_width(&part, width_home)?,
            ))
        } else {
            None
        };
        *slot = (fill, label, edge);
    }
    let primary = button_primary(r)?;
    let radius = super::radius_of(&b.body(flat(WidgetState::NONE)));
    let edge = |part: &PartStyle, fill: Option<iced_core::Color>, homes| {
        if part.from_state.contains(PartStated::STROKE) {
            state_border(part, fill.unwrap_or(iced_core::Color::TRANSPARENT), homes).map(Some)
        } else {
            Ok(None)
        }
    };
    let hover_edge = edge(
        &hover_part,
        hover,
        (
            "button.body(HOVER; variant=Flat).stroke.color",
            "button.body(HOVER; variant=Flat).stroke.width",
        ),
    )?;
    let pressed_edge = edge(
        &pressed_part,
        pressed,
        (
            "button.body(PRESSED; variant=Flat).stroke.color",
            "button.body(PRESSED; variant=Flat).stroke.width",
        ),
    )?;
    let off_part = b.body(flat_disabled_checked());
    let checked_off = match state_fill_of(
        &off_part,
        "button.body(DISABLED|CHECKED; variant=Flat).fill",
    )? {
        Some(fill) => Some((
            fill,
            off_label(
                flat_disabled_checked(),
                "button.label(DISABLED|CHECKED; variant=Flat).color",
            )?
            .or(disabled_label),
            edge(
                &off_part,
                Some(fill),
                (
                    "button.body(DISABLED|CHECKED; variant=Flat).stroke.color",
                    "button.body(DISABLED|CHECKED; variant=Flat).stroke.width",
                ),
            )?,
        )),
        None => None,
    };
    let style = move |theme: &Theme, status: Status| {
        let rest = iced_widget::button::text(theme, Status::Active);
        let own = iced_widget::button::text(theme, status);
        let (fill, stated_label, edge) = match status {
            Status::Active => (None, None, None),
            Status::Hovered => (hover, hover_label, hover_edge),
            Status::Pressed => (pressed, pressed_label, pressed_edge),
            Status::Disabled => (disabled, disabled_label, None),
        };
        let border = edge.map_or(own.border, |edge| iced_core::Border {
            radius: own.border.radius,
            ..edge
        });
        let border = radius.map_or(border, |radius| border.rounded(radius));
        let unchecked = Style {
            background: old::in_state(
                fill.map(|fill| Some(iced_core::Background::Color(fill))),
                None,
                (rest.background, own.background),
            ),
            text_color: old::flat_label(stated_label, label, theme, status),
            border,
            ..own
        };
        if !checked {
            return unchecked;
        }
        if status == Status::Disabled {
            return checked_off.map_or(unchecked, |(fill, stated_label, edge)| Style {
                background: Some(iced_core::Background::Color(fill)),
                text_color: old::flat_label(stated_label, label, theme, status),
                border: edge.map_or(unchecked.border, |edge| iced_core::Border {
                    radius: unchecked.border.radius,
                    ..edge
                }),
                ..unchecked
            });
        }
        let [at_rest, hovered, held] = &checked_states;
        let (fill, checked_text, edge) = match status {
            Status::Hovered => hovered,
            Status::Pressed => held,
            Status::Active | Status::Disabled => at_rest,
        };
        let (background, text_color) = match *fill {
            Some(fill) => (
                Some(iced_core::Background::Color(fill)),
                checked_text.unwrap_or(label.unwrap_or(rest.text_color)),
            ),
            None => {
                let shown = primary(theme, status);
                (shown.background, checked_text.unwrap_or(shown.text_color))
            }
        };
        let under = old::painted(background);
        let border = edge.map_or(unchecked.border, |(line, width)| iced_core::Border {
            color: line.over(under),
            width: line.width(width),
            radius: unchecked.border.radius,
        });
        Style {
            background,
            text_color,
            border,
            ..unchecked
        }
    };
    Ok(ButtonShown::flat(r, checked).with(style))
}

/// [`LinkSource`] of the 0.8.0 model.
fn link_source(r: &ResolvedTheme, visited: bool) -> Mapped<LinkSource> {
    let l = &r.link;
    let (label, hover_label, active_label) = if visited {
        let v = WidgetState::VISITED;
        (
            text_color_of(&l.label(v)),
            state_text_color(
                &l.label(v | WidgetState::HOVER),
                "link.label(HOVER|VISITED).color",
            )?,
            state_text_color(
                &l.label(v | WidgetState::PRESSED),
                "link.label(PRESSED|VISITED).color",
            )?,
        )
    } else {
        (
            text_color_of(&l.label(WidgetState::NONE)),
            state_text_color(&l.label(WidgetState::HOVER), "link.label(HOVER).color")?,
            state_text_color(&l.label(WidgetState::PRESSED), "link.label(PRESSED).color")?,
        )
    };
    let container = l.container(WidgetState::NONE);
    Ok(LinkSource {
        background: fill_of(&container, "link.container(NONE).fill")?,
        hover_background: state_layer(
            &l.container(WidgetState::HOVER),
            "link.container(HOVER).fill",
        )?,
        pressed_background: state_layer(
            &l.container(WidgetState::PRESSED),
            "link.container(PRESSED).fill",
        )?,
        label,
        hover_label,
        active_label,
        disabled_label: text_color_of(&l.label(WidgetState::DISABLED)),
        disabled_opacity: r.colors.disabled_opacity,
        radius: match radius_or_iced(&container, "link.container(NONE).corners")? {
            Some(radius) => Some(radius),
            None => radius_or_iced(
                &r.button.body(ButtonQuery::link()),
                "button.body(variant=Link).corners",
            )?,
        },
    })
}

/// [`InputSource`] of the 0.8.0 model, of the field `$w` of `$r` (`input`
/// or `text_area`, each its own widget), every home under `$home`. The
/// field draws no focus ring: [`super::focus_ring`] paints the ring over
/// it, an inset one too (spec §2, `FocusIndicator`).
macro_rules! input_source {
    ($r:expr, $w:ident, $home:literal) => {{
        let r: &ResolvedTheme = $r;
        let i = &r.$w;
        let rest = i.field(WidgetState::NONE);
        Ok::<InputSource, Unmapped>(InputSource {
            other_disabled_gradient: other_gradient(&i.field(WidgetState::DISABLED), &rest),
            background: fill_of(&rest, concat!($home, ".field(NONE).fill"))?,
            hover_background: state_fill_of(
                &i.field(WidgetState::HOVER),
                concat!($home, ".field(HOVER).fill"),
            )?,
            focus_background: state_fill_of(
                &i.field(WidgetState::FOCUSED),
                concat!($home, ".field(FOCUSED).fill"),
            )?,
            disabled_background: state_fill_of(
                &i.field(WidgetState::DISABLED),
                concat!($home, ".field(DISABLED).fill"),
            )?,
            text: text_color_of(&i.text(WidgetState::NONE)),
            disabled_text: state_text_color(
                &i.text(WidgetState::DISABLED),
                concat!($home, ".text(DISABLED).color"),
            )?,
            disabled_opacity: i.disabled_opacity,
            border: part_outline!(rest, concat!($home, ".field(NONE)"))?,
            hover_border_color: state_line(
                &i.field(WidgetState::HOVER),
                concat!($home, ".field(HOVER).stroke.color"),
            )?,
            focus_border_color: state_line(
                &i.field(WidgetState::FOCUSED),
                concat!($home, ".field(FOCUSED).stroke.color"),
            )?,
            disabled_border_color: state_line(
                &i.field(WidgetState::DISABLED),
                concat!($home, ".field(DISABLED).stroke.color"),
            )?,
            placeholder: text_color_of(&i.placeholder(WidgetState::NONE)),
            disabled_placeholder: disabled_hint(r, |state| i.placeholder(state)),
            selection: to_color(r.colors.text_selection.background),
        })
    }};
}

/// The platform's own text field, for `text_input(..).style(..)` and for
/// `ComboBox::input_style(..)`.
///
/// Replaces `iced_widget::text_input::default` (`text_input.rs:1758`), which
/// paints the field on the *window* background and derives its hovered and
/// focused borders from the palette's background and primary families.
/// `icon` has no source in the model, which carries no input-icon colour,
/// and comes from `text_input::default(theme, status)`.
///
/// A hovered or focused field's stroke the
/// theme states nothing for is iced's own field's (`text_input::default`
/// recolours the border under the pointer and when focused), its width and
/// corners the theme's at rest (spec §2, `from_state`); so is a disabled
/// field's value no rule for `DISABLED` states (`input.text(DISABLED)`):
/// `text_input::default` recolours it when disabled. A disabled field's
/// placeholder is `input.placeholder(DISABLED)`'s, dimmed as a disabled
/// label is where that is the one at rest: by `colors.disabled_opacity`, or
/// drawn in `colors.disabled_text` where the opacity dims nothing. The field
/// draws no focus ring, an inset one included: [`super::focus_ring`] paints
/// it over the field.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a value in a form iced cannot
/// draw (a layered fill with no fallback colour); a
/// value at rest it leaves unstated is iced's own field's (spec §10, rule
/// 0).
pub fn text_input(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::text_input::Status) -> iced_widget::text_input::Style + Clone + use<>,
> {
    let style = old::text_input_from(&text_input_source(r)?);
    let shown = FieldShown::of(&r.input);
    Ok(move |theme: &Theme, status| {
        use iced_widget::text_input::Status;
        let fill = match status {
            Status::Active => &shown.rest,
            Status::Hovered => &shown.hovered,
            Status::Focused { .. } => &shown.focused,
            Status::Disabled => &shown.disabled,
        };
        let style = style(theme, status);
        iced_widget::text_input::Style {
            background: fill.in_place_of(style.background),
            ..style
        }
    })
}

/// [`InputSource`] of the 0.8.0 model's text field.
fn text_input_source(r: &ResolvedTheme) -> Mapped<InputSource> {
    input_source!(r, input, "input")
}

/// The platform's own multi-line text field, for `text_editor(..).style(..)`.
///
/// Replaces `iced_widget::text_editor::default` (`text_editor.rs:1466`), which
/// derives the same values from the palette that `text_input::default` does.
/// `text_editor::Style` has no `icon` field (`text_editor.rs:1425-1436`).
///
/// The text area's own colours and border,
/// a hovered or focused stroke the theme states nothing for as
/// [`text_input`]'s, against iced's own `text_editor::default`, a disabled
/// area's placeholder (`text_area.placeholder`) dimmed as [`text_input`]'s;
/// no focus ring, as [`text_input`].
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a value in a form iced cannot
/// draw (a layered fill with no fallback colour); a
/// value at rest it leaves unstated is iced's own text area's (spec §10,
/// rule 0).
pub fn text_editor(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::text_editor::Status) -> iced_widget::text_editor::Style + Clone + use<>,
> {
    let style = old::text_editor_from(&text_area_source(r)?);
    let shown = FieldShown::of(&r.text_area);
    Ok(move |theme: &Theme, status| {
        use iced_widget::text_editor::Status;
        let fill = match status {
            Status::Active => &shown.rest,
            Status::Hovered => &shown.hovered,
            Status::Focused { .. } => &shown.focused,
            Status::Disabled => &shown.disabled,
        };
        let style = style(theme, status);
        iced_widget::text_editor::Style {
            background: fill.in_place_of(style.background),
            ..style
        }
    })
}

/// [`InputSource`] of the 0.8.0 model's text area.
pub(crate) fn text_area_source(r: &ResolvedTheme) -> Mapped<InputSource> {
    input_source!(r, text_area, "text_area")
}

/// [`CheckFills`] of the 0.8.0 model, of the indicator of `$w` (the check
/// box's or the radio's), every home under `$home`.
macro_rules! check_fills {
    ($w:expr, $home:literal) => {{
        let w = $w;
        let hover = w.indicator(WidgetState::HOVER);
        let checked_hover = w.indicator(asking(
            WidgetState::HOVER | WidgetState::CHECKED,
            WidgetState::HOVER,
        ));
        Ok::<CheckFills, Unmapped>(CheckFills {
            checked: fill_of(
                &w.indicator(WidgetState::CHECKED),
                concat!($home, ".indicator(CHECKED).fill"),
            )?,
            unchecked: fill_of(
                &w.indicator(WidgetState::NONE),
                concat!($home, ".indicator(NONE).fill"),
            )?,
            hover_fill: state_layer(&hover, concat!($home, ".indicator(HOVER).fill"))?
                .map(Layer::as_given),
            checked_hover_fill: flagged(&hover, &checked_hover, PartStated::FILL, |p| {
                layer(p, concat!($home, ".indicator(HOVER|CHECKED).fill"))
            })?
            .map(Layer::as_given),
            checked_border: edge(
                &w.indicator(WidgetState::CHECKED),
                concat!($home, ".indicator(CHECKED).stroke.color"),
            )?
            .map(|(_, line)| line),
            unchecked_border: edge(
                &w.indicator(WidgetState::NONE),
                concat!($home, ".indicator(NONE).stroke.color"),
            )?
            .map(|(_, line)| line),
            hover_border: state_line(&hover, concat!($home, ".indicator(HOVER).stroke.color"))?,
            checked_hover_border: flagged(&hover, &checked_hover, PartStated::STROKE, |p| {
                line_or_none(p, concat!($home, ".indicator(HOVER|CHECKED).stroke.color"))
            })?,
            hover_label: state_text_color(
                &w.label(WidgetState::HOVER),
                concat!($home, ".label(HOVER).color"),
            )?,
        })
    }};
}

/// [`CheckboxSource`] of the 0.8.0 model.
fn checkbox_source(r: &ResolvedTheme) -> Mapped<CheckboxSource> {
    let c = &r.checkbox;
    let rest = c.indicator(WidgetState::NONE);
    let mark = c.checkmark(WidgetState::CHECKED);
    let disabled = c.indicator(WidgetState::DISABLED);
    let disabled_on = asking(
        WidgetState::DISABLED | WidgetState::CHECKED,
        WidgetState::DISABLED,
    );
    Ok(CheckboxSource {
        fills: check_fills!(c, "checkbox")?,
        disabled_background: state_fill_of(&disabled, "checkbox.indicator(DISABLED).fill")?,
        checked_disabled_background: flagged(
            &disabled,
            &c.indicator(disabled_on),
            PartStated::FILL,
            |p| fill(p, "checkbox.indicator(DISABLED|CHECKED).fill"),
        )?,
        disabled_border: state_line(&disabled, "checkbox.indicator(DISABLED).stroke.color")?,
        checked_disabled_border: flagged(
            &disabled,
            &c.indicator(disabled_on),
            PartStated::STROKE,
            |p| line_or_none(p, "checkbox.indicator(DISABLED|CHECKED).stroke.color"),
        )?,
        disabled_opacity: c.disabled_opacity,
        mark: mark
            .stated
            .contains(IconStated::COLOR)
            .then(|| to_color(mark.color)),
        disabled_mark: {
            let checked = c.checkmark(disabled_on);
            (c.checkmark(WidgetState::DISABLED)
                .from_state
                .union(checked.from_state)
                .contains(IconStated::COLOR)
                && checked.stated.contains(IconStated::COLOR))
            .then(|| to_color(checked.color))
        },
        label: text_color_of(&c.label(WidgetState::NONE)),
        disabled_label: text_color_of(&c.label(WidgetState::DISABLED)),
        checked_disabled_label: {
            let off = c.label(WidgetState::DISABLED);
            let checked = c.label(disabled_on);
            if off
                .from_state
                .union(checked.from_state)
                .contains(TextStated::COLOR)
            {
                text_color_of(&checked)
            } else {
                text_color_of(&off)
            }
        },
        border_width: edge(&rest, "checkbox.indicator(NONE).stroke.width")?.map(|(width, _)| width),
        border_radius: radius_or_iced(&rest, "checkbox.indicator(NONE).corners")?,
    })
}

/// The platform's own checkbox, for `checkbox(..).style(..)`.
///
/// Replaces `iced_widget::checkbox::primary` (`checkbox.rs:569`), the class a
/// `Checkbox` gets with no `.style(..)`: it paints the palette's background
/// family and takes the check mark from `primary.base.text`.
///
/// The box's side length and the gap to its label are the consumer's
/// builder geometry rather than `Style` fields: they belong to
/// `Checkbox::size(..)` (`checkbox.rs:176`), which lays the box out as a
/// square of exactly that (`:287`), and to `Checkbox::spacing(..)`
/// (`checkbox.rs:188`).
///
/// A disabled box is faded as one widget over the window ([`checkbox_over`]
/// takes another backdrop): its fill over the window, its border and mark
/// over the fill, its label over the window, each then faded over the
/// window (`docs/platform-facts.md` §2.1.6), but for a box, a mark or a
/// label the theme states in another colour than the enabled one's, which
/// no opacity dims; it is stroked in what a rule
/// for `DISABLED` states
/// (`checkbox.indicator(DISABLED)`, `indicator(DISABLED|CHECKED)` checked),
/// else in iced's own disabled border colour where iced's own box changes
/// it (spec §2, `from_state`; §10, rule 0); a disabled checked box
/// lettered in `checkbox.label(DISABLED|CHECKED)` where a rule for
/// `DISABLED` states it by the two queries (`label(DISABLED)`, or
/// `label(DISABLED|CHECKED)` asking `DISABLED`), else as the unchecked one,
/// in `checkbox.label(DISABLED)`.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background, or
/// states a value in a form iced cannot draw (a layered fill with no
/// fallback colour, a concentric radius); a value at
/// rest it leaves unstated is iced's own box's (spec §10, rule 0).
pub fn checkbox(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::checkbox::Status) -> iced_widget::checkbox::Style + Clone + use<>,
> {
    let window = stated(r.colors.window.background, "colors.window.background")?;
    checkbox_over(r, to_color(window))
}

/// [`checkbox`] for a box drawn on `backdrop` rather than on the window: a
/// disabled box is faded as one widget over `backdrop`.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a value in a form iced cannot
/// draw (a layered fill with no fallback colour, a
/// concentric radius); a value at rest it leaves unstated is iced's own
/// box's (spec §10, rule 0).
pub fn checkbox_over(
    r: &ResolvedTheme,
    backdrop: iced_core::Color,
) -> Mapped<
    impl Fn(&Theme, iced_widget::checkbox::Status) -> iced_widget::checkbox::Style + Clone + use<>,
> {
    let style = old::checkbox_from(&checkbox_source(r)?, backdrop);
    let shown = CheckShown::of(
        |query: StyleQuery| r.checkbox.indicator(query),
        WidgetState::HOVER,
        (backdrop, r.checkbox.disabled_opacity),
    );
    Ok(move |theme: &Theme, status| {
        use iced_widget::checkbox::Status;
        let fill = match status {
            Status::Active { is_checked } => shown.at_rest(is_checked),
            Status::Hovered { is_checked } => shown.over(is_checked),
            Status::Disabled { is_checked } => shown.off(is_checked),
        };
        let style = style(theme, status);
        iced_widget::checkbox::Style {
            background: fill.in_place_of(style.background),
            ..style
        }
    })
}

/// The platform's own radio button, for `radio(..).style(..)`: the radio's
/// own indicator, dot and label.
///
/// Replaces `iced_widget::radio::default` (`radio.rs:532`), which paints a
/// transparent circle outlined in the palette's primary family.
/// `radio::Style` carries its border as a width and a colour rather than as
/// an iced `Border`, so there is no corner radius to give it. The circle's
/// diameter -- the whole circle, not the selected dot, which iced draws at
/// half of it (`radio.rs:409`) -- belongs to `Radio::size(..)`
/// (`radio.rs:200`, laid out at `:300`), and the gap to the label to
/// `Radio::spacing(..)` (`radio.rs:212`); the dot's own diameter has no
/// receiver in `radio::Style`, and [`crate::radio()`] applies this
/// style with both builders and draws that dot.
///
/// iced's radio has no disabled status (iced_widget 0.14.2 `src/radio.rs`,
/// `Status`), so `radio.indicator(DISABLED)` has no receiver.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a value in a form iced cannot
/// draw (a layered fill with no fallback colour); a
/// value at rest it leaves unstated is iced's own radio's (spec §10, rule
/// 0).
pub fn radio(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme, iced_widget::radio::Status) -> iced_widget::radio::Style + Clone + use<>>
{
    let (fills, dot, label, width) = radio_source(r)?;
    let style = old::radio_from(fills, dot, label, width);
    let shown = CheckShown::of(
        |query: StyleQuery| r.radio.indicator(query),
        WidgetState::HOVER,
        (iced_core::Color::TRANSPARENT, None),
    );
    Ok(move |theme: &Theme, status| {
        use iced_widget::radio::Status;
        let fill = match status {
            Status::Active { is_selected } => shown.at_rest(is_selected),
            Status::Hovered { is_selected } => shown.over(is_selected),
        };
        let style = style(theme, status);
        iced_widget::radio::Style {
            background: fill.in_place_of(style.background),
            ..style
        }
    })
}

/// What [`radio`] hands [`old::radio_from`]: the circle's fills and
/// strokes, the dot, the label and the stroke's width, each at rest `None`
/// where the theme leaves it unstated.
type RadioSource = (
    CheckFills,
    Option<iced_core::Color>,
    Option<iced_core::Color>,
    Option<f32>,
);

/// [`RadioSource`] of the 0.8.0 model.
fn radio_source(r: &ResolvedTheme) -> Mapped<RadioSource> {
    let w = &r.radio;
    Ok((
        check_fills!(w, "radio")?,
        fill_of(&w.dot(WidgetState::CHECKED), "radio.dot(CHECKED).fill")?,
        text_color_of(&w.label(WidgetState::NONE)),
        edge(
            &w.indicator(WidgetState::NONE),
            "radio.indicator(NONE).stroke.width",
        )?
        .map(|(width, _)| width),
    ))
}

/// A part's outline as the switch takes it, its width and its stroke, where
/// the theme states a stroke, no stroke ([`Line::none`], 0 wide) where it
/// states none; `None` where it states nothing, iced's own (none) then
/// drawn.
fn edge(part: &PartStyle, home: &'static str) -> Mapped<Option<(f32, Line)>> {
    if !part.stated.contains(PartStated::STROKE) {
        return Ok(None);
    }
    Ok(Some((stroke_width(part, home)?, line_or_none(part, home)?)))
}

/// A part's corner radius where stated; `None`, iced's own, where not.
fn radius_or_iced(part: &PartStyle, home: &'static str) -> Mapped<Option<f32>> {
    if part.stated.contains(PartStated::CORNERS) {
        radius(part, home).map(Some)
    } else {
        Ok(None)
    }
}

/// [`switch_source_with`] of no further state.
fn switch_source(r: &ResolvedTheme) -> Mapped<SwitchSource> {
    switch_source_with(r, WidgetState::NONE)
}

/// [`SwitchSource`] of the 0.8.0 model, the lines of each status those the
/// theme states for it together with `also`: the keyboard's focus, or the
/// pointer on a disabled switch.
fn switch_source_with(r: &ResolvedTheme, also: WidgetState) -> Mapped<SwitchSource> {
    let s = &r.switch;
    let off = s.track(WidgetState::NONE);
    let on = s.track(WidgetState::CHECKED);
    let thumb_on = s.thumb(WidgetState::CHECKED);
    let thumb_off = s.thumb(WidgetState::NONE);
    let [_, track_height] = off.min_size;
    let [thumb_diameter, _] = thumb_on.min_size;
    let [unchecked_thumb_diameter, _] = thumb_off.min_size;
    let hover = WidgetState::HOVER;
    let hover_on = asking(hover | WidgetState::CHECKED, hover);
    let checked = WidgetState::CHECKED;
    let disabled = WidgetState::DISABLED;
    let disabled_on = asking(disabled | checked, disabled);
    Ok(SwitchSource {
        disabled_opacity: s.disabled_opacity,
        checked_background: fill_of(&on, "switch.track(CHECKED).fill")?,
        unchecked_background: fill_of(&off, "switch.track(NONE).fill")?,
        hovered_checked_background: flagged(
            &s.track(hover),
            &s.track(hover_on),
            PartStated::FILL,
            |p| layer(p, "switch.track(HOVER|CHECKED).fill"),
        )?
        .map(Layer::as_given),
        hovered_unchecked_background: state_layer(&s.track(hover), "switch.track(HOVER).fill")?
            .map(Layer::as_given),
        disabled_checked_background: flagged(
            &s.track(disabled),
            &s.track(disabled_on),
            PartStated::FILL,
            |p| fill(p, "switch.track(DISABLED|CHECKED).fill"),
        )?,
        disabled_unchecked_background: state_fill_of(
            &s.track(disabled),
            "switch.track(DISABLED).fill",
        )?,
        thumb_background: fill_of(&thumb_on, "switch.thumb(CHECKED).fill")?,
        unchecked_thumb_background: fill_of(&thumb_off, "switch.thumb(NONE).fill")?,
        hovered_thumb: flagged(&s.thumb(hover), &s.thumb(hover_on), PartStated::FILL, |p| {
            layer(p, "switch.thumb(HOVER|CHECKED).fill")
        })?
        .map(Layer::as_given),
        hovered_unchecked_thumb: state_layer(&s.thumb(hover), "switch.thumb(HOVER).fill")?
            .map(Layer::as_given),
        disabled_thumb_color: flagged(
            &s.thumb(disabled),
            &s.thumb(disabled_on),
            PartStated::FILL,
            |p| fill(p, "switch.thumb(DISABLED|CHECKED).fill"),
        )?,
        disabled_unchecked_thumb_color: state_fill_of(
            &s.thumb(disabled),
            "switch.thumb(DISABLED).fill",
        )?,
        track_borders: SwitchEdges {
            rest: [
                edge(&s.track(also), "switch.track(NONE).stroke")?,
                edge(&s.track(also | checked), "switch.track(CHECKED).stroke")?,
            ],
            hovered: [
                edge(&s.track(also | hover), "switch.track(HOVER).stroke")?,
                edge(
                    &s.track(also | hover | checked),
                    "switch.track(HOVER|CHECKED).stroke",
                )?,
            ],
            disabled: [
                edge(&s.track(also | disabled), "switch.track(DISABLED).stroke")?,
                edge(
                    &s.track(also | disabled | checked),
                    "switch.track(DISABLED|CHECKED).stroke",
                )?,
            ],
        },
        thumb_borders: SwitchEdges {
            rest: [
                edge(&s.thumb(also), "switch.thumb(NONE).stroke")?,
                edge(&s.thumb(also | checked), "switch.thumb(CHECKED).stroke")?,
            ],
            hovered: [
                edge(&s.thumb(also | hover), "switch.thumb(HOVER).stroke")?,
                edge(
                    &s.thumb(also | hover | checked),
                    "switch.thumb(HOVER|CHECKED).stroke",
                )?,
            ],
            disabled: [
                edge(&s.thumb(also | disabled), "switch.thumb(DISABLED).stroke")?,
                edge(
                    &s.thumb(also | disabled | checked),
                    "switch.thumb(DISABLED|CHECKED).stroke",
                )?,
            ],
        },
        track_radius: radius_or_iced(&off, "switch.track(NONE).corners")?,
        track_height,
        thumb_diameter,
        unchecked_thumb_diameter,
    })
}

/// The platform's own switch, for `toggler(..).style(..)`.
///
/// Replaces `iced_widget::toggler::default` (`toggler.rs:561`), which paints
/// the track from the palette's primary family and, hovered and toggled,
/// halves the alpha of the thumb.
///
/// A disabled switch is faded as one widget over the window
/// ([`toggler_over`] takes another backdrop): the thumb over the track, the
/// track over the window, each then faded over the window
/// (`docs/platform-facts.md` §2.1.6, libadwaita's `filter: Opacity(..)`);
/// but a track or a thumb the theme states in another colour than the
/// enabled one's is drawn as stated.
///
/// `border_radius` is the track's radius, and it shapes the whole widget:
/// iced paints the track and the thumb as two quads with the *same* radius
/// (`toggler.rs:435`, `:461`), and its own `None` would make both perfectly
/// round (`toggler.rs:427-429`) whatever the platform states.
///
/// `padding_ratio` is the inset the track's height and the thumb's
/// diameter state between them, in the unit iced's receiver takes: it
/// multiplies the ratio by the track's height to get the padding on each
/// side (`toggler.rs:444`) and gives the thumb what is left
/// (`toggler.rs:453-454`), so the ratio is
/// `(track_height - thumb_diameter) / (2 * track_height)`. A theme that
/// states no track height, or a thumb taller than its track, would ask for
/// a division by zero or a negative inset; there the ratio is iced's own
/// instead. kde-breeze's thumb is taller than its track
/// (docs/platform-facts.md §2.21), which iced's toggler cannot draw:
/// [`crate::switch()`] draws it. The track's height is the consumer's
/// builder geometry rather than a `Style` field: it belongs to
/// `Toggler::size(..)` (`toggler.rs:171`) -- iced lays the track out as
/// `2 × size` by `size` (`:287`), so the platform's track width follows from
/// it and has no separate receiver.
///
/// iced draws the track's and the thumb's borders inside their quads, in
/// place of the fill under them, so each outline is emitted over the fill
/// under it in each state as it lies (`Line::over`). `text_color` comes from
/// `toggler::default(theme, status)`: the model states no font for a
/// switch, and iced's `None` inherits the surrounding one.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background, or
/// states a value in a form iced cannot draw (a layered fill with no
/// fallback colour, a concentric radius); a fill at rest
/// it leaves unstated is iced's own switch's (spec §10, rule 0).
pub fn toggler(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::toggler::Status) -> iced_widget::toggler::Style + Clone + use<>,
> {
    let window = stated(r.colors.window.background, "colors.window.background")?;
    toggler_over(r, to_color(window))
}

/// [`toggler`] for a switch drawn on `backdrop` rather than on the window: a
/// disabled switch is faded as one widget over `backdrop`.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a value in a form iced cannot
/// draw (a layered fill with no fallback colour, a
/// concentric radius); a fill at rest it leaves unstated is iced's own
/// switch's (spec §10, rule 0).
pub fn toggler_over(
    r: &ResolvedTheme,
    backdrop: iced_core::Color,
) -> Mapped<
    impl Fn(&Theme, iced_widget::toggler::Status) -> iced_widget::toggler::Style + Clone + use<>,
> {
    let style = old::toggler_from(&switch_source(r)?, backdrop);
    Ok(shown_toggler(r, backdrop, WidgetState::HOVER, style))
}

/// `style`, a toggler's over `backdrop`, with the gradients `switch.track`
/// states, `over` the state it draws as iced's hovered one.
fn shown_toggler<F>(
    r: &ResolvedTheme,
    backdrop: iced_core::Color,
    over: WidgetState,
    style: F,
) -> impl Fn(&Theme, iced_widget::toggler::Status) -> iced_widget::toggler::Style + Clone + use<F>
where
    F: Fn(&Theme, iced_widget::toggler::Status) -> iced_widget::toggler::Style + Clone,
{
    use iced_widget::toggler::Status;
    let shown = CheckShown::of(
        |query: StyleQuery| r.switch.track(query),
        over,
        (backdrop, r.switch.disabled_opacity),
    );
    move |theme: &Theme, status| {
        let fill = match status {
            Status::Active { is_toggled } => shown.at_rest(is_toggled),
            Status::Hovered { is_toggled } => shown.over(is_toggled),
            Status::Disabled { is_toggled } => shown.off(is_toggled),
        };
        let style = style(theme, status);
        iced_widget::toggler::Style {
            background: fill.in_place_of(style.background),
            ..style
        }
    }
}

/// The fill `switch.thumb` states for an enabled switch off and on in
/// `state`, every state that holds: the one at rest where no rule states one
/// for them; `None` where none is stated at all.
fn thumb_fills(r: &ResolvedTheme, state: WidgetState) -> Mapped<[Option<iced_core::Color>; 2]> {
    let at = |state| fill_of(&r.switch.thumb(state), "switch.thumb(..).fill");
    Ok([at(state)?, at(state | WidgetState::CHECKED)?])
}

/// [`toggler_over`] as [`crate::switch()`] draws it, of a switch that is also
/// in the states `also`, its track's and its thumb's lines theirs:
/// `FOCUS_VISIBLE` while it shows the keyboard's focus, `HOVER` while it is
/// disabled under the pointer, which iced's status does not tell. Its thumb
/// under the pointer is as the theme states it ([`thumb_fills`]), never
/// iced's own hovered one.
///
/// # Errors
///
/// As [`toggler_over`].
pub(crate) fn toggler_with(
    r: &ResolvedTheme,
    backdrop: iced_core::Color,
    also: WidgetState,
) -> Mapped<
    impl Fn(&Theme, iced_widget::toggler::Status) -> iced_widget::toggler::Style + Clone + use<>,
> {
    let mut source = switch_source_with(r, also)?;
    [source.hovered_unchecked_thumb, source.hovered_thumb] =
        thumb_fills(r, also | WidgetState::HOVER)?;
    // A disabled thumb's fill is compared with the one at rest, which the
    // pointer on it does not change.
    if !also.contains(WidgetState::HOVER) {
        [source.unchecked_thumb_background, source.thumb_background] = thumb_fills(r, also)?;
    }
    let style = old::toggler_from(&source, backdrop);
    Ok(shown_toggler(r, backdrop, WidgetState::HOVER, style))
}

/// [`toggler_over`]'s look of a pressed switch, on and off (the `bool`),
/// `also` in `HOVER` under the pointer, or in `FOCUS_VISIBLE` where Space
/// holds it with the pointer away: the track as `switch.track(PRESSED)`
/// states it, with `HOVER` only under the pointer (Breeze draws a hover look
/// only for the pointer, all-lanes item 8a), the thumb's fill
/// ([`thumb_fills`]) and both lines as they are pressed in `also`. Where the
/// theme states no fill for a pressed track, it is the hovered one under the
/// pointer and the one at rest away from it; a thumb the theme states none
/// for is the hovered one under the pointer where that is stated, else the
/// one at rest.
///
/// # Errors
///
/// As [`toggler_over`].
pub(crate) fn toggler_pressed_over(
    r: &ResolvedTheme,
    backdrop: iced_core::Color,
    also: WidgetState,
) -> Mapped<impl Fn(&Theme, bool) -> iced_widget::toggler::Style + use<>> {
    use iced_widget::toggler::Status;
    let s = &r.switch;
    let pressed = WidgetState::PRESSED;
    let pointed = also.contains(WidgetState::HOVER);
    let at = if pointed {
        pressed | WidgetState::HOVER
    } else {
        pressed
    };
    let mut source = switch_source_with(r, pressed | also)?;
    source.track_borders.hovered = source.track_borders.rest;
    source.thumb_borders.hovered = source.thumb_borders.rest;
    let checked = flagged(
        &s.track(pressed),
        &s.track(asking(at | WidgetState::CHECKED, pressed)),
        PartStated::FILL,
        |p| layer(p, "switch.track(PRESSED|CHECKED).fill"),
    )?
    .map(Layer::as_given);
    let unchecked = flagged(
        &s.track(pressed),
        &s.track(asking(at, pressed)),
        PartStated::FILL,
        |p| layer(p, "switch.track(PRESSED).fill"),
    )?
    .map(Layer::as_given);
    let stated = (unchecked.is_some(), checked.is_some());
    source.hovered_checked_background = checked.or(source.hovered_checked_background);
    source.hovered_unchecked_background = unchecked.or(source.hovered_unchecked_background);
    // The same whether the track takes the hovered status or the one at rest.
    let [off, on] = thumb_fills(r, pressed | also)?;
    [source.unchecked_thumb_background, source.thumb_background] = [off, on];
    [source.hovered_unchecked_thumb, source.hovered_thumb] = [off, on];
    let style = old::toggler_from(&source, backdrop);
    let style = shown_toggler(r, backdrop, at, style);
    Ok(move |theme: &Theme, is_toggled: bool| {
        let by_pressed = if is_toggled { stated.1 } else { stated.0 };
        style(
            theme,
            if by_pressed || pointed {
                Status::Hovered { is_toggled }
            } else {
                Status::Active { is_toggled }
            },
        )
    })
}

/// The platform's own drop-down field, for `pick_list(..).style(..)`: the
/// combo box's field, its label and the input's placeholder.
///
/// Replaces `iced_widget::pick_list::default` (`pick_list.rs:904`), which
/// paints the field in the palette's weak background and outlines it in the
/// primary family once it is hovered or open. An open field
/// (`pick_list::Status::Opened`) carries whether it is under the pointer
/// (`pick_list.rs:838-849`). `handle_color` comes from
/// `pick_list::default(theme, status)`. The arrow's size belongs to
/// `PickList::handle(..)`
/// (`pick_list.rs:269`), which iced uses as the font size of the arrow glyph
/// (`:600-634`); [`crate::pick_list_handle()`] gives the handle, the
/// open chevron the platforms draw at that size.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a value in a form iced cannot
/// draw (a layered fill with no fallback colour); a
/// value at rest it leaves unstated is iced's own field's (spec §10, rule
/// 0).
pub fn pick_list(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::pick_list::Status) -> iced_widget::pick_list::Style + Clone + use<>,
> {
    Ok(old::pick_list_from(&pick_list_source(r)?))
}

/// [`PickListSource`] of the 0.8.0 model.
fn pick_list_source(r: &ResolvedTheme) -> Mapped<PickListSource> {
    let c = &r.combo_box;
    let rest = c.field(WidgetState::NONE);
    let hover = c.field(WidgetState::HOVER);
    let open = c.field(WidgetState::OPEN);
    let open_hover = c.field(WidgetState::OPEN | WidgetState::HOVER);
    Ok(PickListSource {
        background: fill_of(&rest, "combo_box.field(NONE).fill")?,
        hovered_background: state_layer(&hover, "combo_box.field(HOVER).fill")?
            .map(Layer::as_given),
        label: text_color_of(&c.label(WidgetState::NONE)),
        placeholder: text_color_of(&r.input.placeholder(WidgetState::NONE)),
        open_background: state_layer(&open, "combo_box.field(OPEN).fill")?,
        open_hover_background: state_layer(&open_hover, "combo_box.field(OPEN|HOVER).fill")?,
        border: part_outline!(rest, "combo_box.field(NONE)")?,
        hover_border_color: state_line(&hover, "combo_box.field(HOVER).stroke.color")?,
        open_border_color: state_line(&open, "combo_box.field(OPEN).stroke.color")?,
        open_hover_border_color: state_line(
            &open_hover,
            "combo_box.field(OPEN|HOVER).stroke.color",
        )?,
    })
}

/// A part's shadow as iced draws one, where the theme states the part's
/// shadows: iced's menu and container draw one outset shadow by its offset,
/// blur and colour, so it is the first outset layer, its spread and every
/// other layer dropped, and no shadow (`Shadow::default()`, transparent)
/// where the theme states none outset. `None` where the theme states no
/// shadow, iced's own then.
fn shadow(part: &PartStyle) -> Option<Shadow> {
    if !part.stated.contains(PartStated::SHADOWS) {
        return None;
    }
    let outset = part
        .shadows
        .as_deref()
        .and_then(|layers| layers.iter().find(|layer| !layer.inset));
    Some(outset.map_or_else(Shadow::default, |layer| Shadow {
        color: to_color(layer.color),
        offset: Vector::new(layer.offset_x, layer.offset_y),
        blur_radius: layer.blur,
    }))
}

/// The platform's own drop-down, for `.menu_style(..)` on a `PickList` or a
/// `ComboBox`.
///
/// Replaces `iced_widget::overlay::menu::default` (`overlay/menu.rs:646`),
/// which paints the list in the palette's weak background and its selected
/// row in the primary family. A menu has no `Status`, so the closure takes
/// the theme alone. A selected row is a row highlight, painted over a panel
/// the widget also paints, so it is emitted as given rather than
/// composited: a translucent fill (KDE, Windows) lays itself over the panel.
///
/// The menu's panel, its items and their labels,
/// framed by the menu's own stroke where the theme states one, else by the
/// popover's (spec §5, notes to the table, the menu's popup frame). iced
/// rounds the popup and the item highlight with one radius
/// (`overlay/menu.rs:550`), which is
/// `menu.item`'s corners where the theme states them (spec §5,
/// `menu.border`), else `menu.panel`'s (material-3's container shape,
/// platform-facts.md §2.6); the panel's shadow is `shadow`'s. Each value
/// the theme leaves unstated is iced's own.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a frame, corners or highlight
/// iced cannot take; a panel fill or an item label colour it leaves
/// unstated is iced's own menu's (spec §10, rule 0).
pub fn menu(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::overlay::menu::Style + Clone + use<>> {
    let style = old::menu_from(&menu_source(r)?);
    let shown = Shown::of(&r.menu.panel(WidgetState::NONE));
    Ok(move |theme: &Theme| {
        let style = style(theme);
        iced_widget::overlay::menu::Style {
            background: shown.in_place_of(style.background),
            ..style
        }
    })
}

/// [`MenuSource`] of the 0.8.0 model.
fn menu_source(r: &ResolvedTheme) -> Mapped<MenuSource> {
    let m = &r.menu;
    let panel = m.panel(WidgetState::NONE);
    let (frame, color_home, width_home) = if panel.stated.contains(PartStated::STROKE) {
        (
            &panel,
            "menu.panel(NONE).stroke.color",
            "menu.panel(NONE).stroke.width",
        )
    } else {
        (
            &r.popover.panel,
            "popover.panel.stroke.color",
            "popover.panel.stroke.width",
        )
    };
    let (line, width) = if frame.stated.contains(PartStated::STROKE) {
        let line = match border_stroke(&frame.stroke) {
            Stroke::None => None,
            _ => Some(line(frame, color_home)?),
        };
        (line, Some(stroke_width(frame, width_home)?))
    } else {
        (None, None)
    };
    Ok(MenuSource {
        background: fill_of(&panel, "menu.panel(NONE).fill")?,
        label: text_color_of(&m.item_label(WidgetState::NONE)),
        selected_label: state_text_color(
            &m.item_label(WidgetState::HOVER),
            "menu.item_label(HOVER).color",
        )?,
        selected_background: state_fill_of(&m.item(WidgetState::HOVER), "menu.item(HOVER).fill")?,
        line,
        width,
        radius: match radius_or_iced(&m.item(WidgetState::NONE), "menu.item(NONE).corners")? {
            Some(item) => Some(item),
            None => radius_or_iced(&panel, "menu.panel(NONE).corners")?,
        },
        shadow: shadow(&panel),
    })
}

/// A part's stroke at rest as the slider's thumb takes it: its width and
/// its stroke where stated, `None` for each where not or where the stroke
/// is none or one iced's one border cannot draw.
fn thumb_edge(part: &PartStyle) -> Mapped<(Option<f32>, Option<Line>)> {
    if !part.stated.contains(PartStated::STROKE)
        || matches!(border_stroke(&part.stroke), Stroke::None)
    {
        return Ok((None, None));
    }
    Ok((
        Some(stroke_width(part, "slider.thumb(NONE).stroke.width")?),
        Some(line(part, "slider.thumb(NONE).stroke.color")?),
    ))
}

/// The platform's own slider, for `slider(..).style(..)`.
///
/// Replaces `iced_widget::slider::default` (`slider.rs:676`), which paints
/// both the filled rail and the handle from the palette's primary family and
/// the remaining rail from the strong background. The handle's size is the
/// thumb's diameter, halved because iced states a circular handle by its
/// radius. iced draws
/// the handle as one quad with its border, inside the handle
/// (`slider.rs:506-522`). iced's `Hovered` and `Dragged` cover the whole
/// slider, not the handle alone (`slider.rs:421-427`), and it has no
/// focused status (`slider.rs:578-585`), so a focused thumb is not drawn.
///
/// The rail's two fills, its height and its corners (`slider.track(NONE)`'s,
/// the half-round ends of iced's own rail where the theme states none), the
/// thumb's fill, diameter and strokes, each laid over the fill the thumb
/// paints in that status; under the pointer and dragged, the thumb's own
/// where the theme states it, else iced's handle fill and the stroke at
/// rest.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a fill, a stroke or corners
/// iced cannot take; a rail or thumb fill at rest it leaves unstated is iced's own
/// slider's (spec §10, rule 0).
pub fn slider(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::slider::Status) -> iced_widget::slider::Style + Clone + use<>,
> {
    slider_across(r, Orientation::Horizontal)
}

/// [`slider`] for `vertical_slider(..).style(..)`, which takes the same
/// `slider::Style` (iced_widget 0.14.2 `src/vertical_slider.rs`): the rail
/// as wide as the vertical track (`slider.track(NONE; orientation=Vertical)
/// .min_size[0]`), where the theme states the track's thickness per
/// orientation.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a fill or a stroke iced cannot
/// take; a rail or thumb fill at rest it leaves unstated is iced's own
/// slider's (spec §10, rule 0).
pub fn vertical_slider(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::slider::Status) -> iced_widget::slider::Style + Clone + use<>,
> {
    slider_across(r, Orientation::Vertical)
}

/// [`slider`] of a slider laid out along `orientation`: the rail across it
/// the track's thickness that orientation's own query gives (its height
/// horizontal, its width vertical; iced's own where unstated).
fn slider_across(
    r: &ResolvedTheme,
    orientation: Orientation,
) -> Mapped<
    impl Fn(&Theme, iced_widget::slider::Status) -> iced_widget::slider::Style + Clone + use<>,
> {
    Ok(old::slider_from(&slider_source(r, orientation)?))
}

/// [`SliderSource`] of the 0.8.0 model, for a slider along `orientation`.
fn slider_source(r: &ResolvedTheme, orientation: Orientation) -> Mapped<SliderSource> {
    let s = &r.slider;
    let track = s.track(StyleQuery::new(WidgetState::NONE).orientation(orientation));
    let [width, height] = track.min_size;
    let track_height = match orientation {
        Orientation::Vertical => width,
        Orientation::Horizontal => height,
    };
    let thumb = s.thumb(WidgetState::NONE);
    let [thumb_diameter, _] = thumb.min_size;
    let hover = s.thumb(WidgetState::HOVER);
    let pressed = s.thumb(WidgetState::PRESSED);
    let (width, rest_line) = thumb_edge(&thumb)?;
    Ok(SliderSource {
        fill_color: fill_of(
            &s.active_track(WidgetState::NONE),
            "slider.active_track(NONE).fill",
        )?,
        hovered_fill_color: state_fill_of(
            &s.active_track(WidgetState::HOVER),
            "slider.active_track(HOVER).fill",
        )?,
        dragged_fill_color: state_fill_of(
            &s.active_track(WidgetState::PRESSED),
            "slider.active_track(PRESSED).fill",
        )?,
        track_color: fill_of(&s.track(WidgetState::NONE), "slider.track(NONE).fill")?,
        track_height,
        track_radius: track
            .stated
            .contains(PartStated::CORNERS)
            .then(|| part_radii(&track, "slider.track(NONE).corners"))
            .transpose()?,
        thumb_color: fill_of(&thumb, "slider.thumb(NONE).fill")?,
        hovered_thumb: state_layer(&hover, "slider.thumb(HOVER).fill")?.map(Layer::as_given),
        pressed_thumb: state_layer(&pressed, "slider.thumb(PRESSED).fill")?.map(Layer::as_given),
        thumb_diameter,
        thumb_border_line_width: width,
        thumb_border_color: rest_line,
        thumb_hover_border_color: state_line(&hover, "slider.thumb(HOVER).stroke.color")?,
        thumb_pressed_border_color: state_line(&pressed, "slider.thumb(PRESSED).stroke.color")?,
    })
}

/// The platform's own scrollbars, for `scrollable(..).style(..)`, as near as
/// iced's own `Scrollable` draws them: `widgets::scroll` draws the groove's
/// line on one edge, the pointer on the groove and the handle's least
/// length, which iced's rails cannot.
///
/// Replaces `iced_widget::scrollable::default` (`scrollable.rs:2345`), which
/// paints both rails in the palette's weak background and takes their
/// scrollers from the strongest background, or from the primary family once
/// one is hovered or dragged. Where the theme's scrollbar floats over the
/// content, both rails and their scrollers are transparent while the
/// scrollable is `Active`, and shown while the pointer is over it
/// (`Hovered`) or drags a scroller: iced 0.14 draws a floating bar in every
/// status and has no auto-hide, its style asked for `Dragged`, `Hovered` or
/// `Active` alone (iced_widget 0.14.2 `src/scrollable.rs:1097-1121`,
/// `:1176-1182`), and nothing tells a style that the content was scrolled,
/// so the bar is revealed on hover, not on scroll as the platforms' overlay
/// scrollbars are. iced states the two axes separately, and its `Status`
/// carries which one the pointer is on (`scrollable.rs:2237-2267`), so a
/// hovered vertical scrollbar leaves the horizontal one idle -- as iced's
/// own default does. The `Status` also says whether either scrollbar is
/// *disabled*, meaning its content does not overflow; those two booleans
/// change nothing here. The two widths are not `Style` fields: they are
/// built into the `Scrollbar` that [`scrollbar`] returns.
///
/// The rail's fill, the scroller at rest (the
/// handle of the view `view` says: `thumb(NONE)` in the view that has the
/// focus, `thumb(UNFOCUSED_VIEW)` where `view` holds `UNFOCUSED_VIEW`, as a
/// connector sets it only where the view lacks the focus, spec §5, S3;
/// spec §3, `WidgetState`; iced's scrollable reports no view focus, so the
/// caller passes it, `UNFOCUSED_VIEW` while the window is inactive; no other
/// bit of `view` is read), under the pointer and dragged (`thumb(PRESSED)`,
/// spec §5, `scrollbar.thumb_active_color`), with its outline and corners
/// where the theme states them (Breeze's pen round a pill), each value the
/// theme states nothing for iced's own, and whether the bar floats.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a fill, a stroke or corners
/// iced cannot take; a rail or scroller fill at rest it leaves unstated is
/// iced's own scrollable's (spec §10, rule 0).
pub fn scrollable(
    r: &ResolvedTheme,
    view: WidgetState,
) -> Mapped<
    impl Fn(&Theme, iced_widget::scrollable::Status) -> iced_widget::scrollable::Style + Clone + use<>,
> {
    Ok(old::scrollable_from(&scrollbar_source(r, view)?))
}

/// [`ScrollbarSource`] of the 0.8.0 model, in the view `view` says.
fn scrollbar_source(r: &ResolvedTheme, view: WidgetState) -> Mapped<ScrollbarSource> {
    let s = &r.scrollbar;
    let (rest, fill_home, stroke_home, corners_home) = if view.contains(WidgetState::UNFOCUSED_VIEW)
    {
        (
            WidgetState::UNFOCUSED_VIEW,
            "scrollbar.thumb(UNFOCUSED_VIEW).fill",
            "scrollbar.thumb(UNFOCUSED_VIEW).stroke",
            "scrollbar.thumb(UNFOCUSED_VIEW).corners",
        )
    } else {
        (
            WidgetState::NONE,
            "scrollbar.thumb(NONE).fill",
            "scrollbar.thumb(NONE).stroke",
            "scrollbar.thumb(NONE).corners",
        )
    };
    let thumb = s.thumb(rest);
    let hover = s.thumb(WidgetState::HOVER);
    let pressed = s.thumb(WidgetState::PRESSED);
    Ok(ScrollbarSource {
        track: fill_of(&s.track(WidgetState::NONE), "scrollbar.track(NONE).fill")?,
        thumb: fill_of(&thumb, fill_home)?,
        hovered_thumb: state_fill_of(&hover, "scrollbar.thumb(HOVER).fill")?,
        dragged_thumb: state_fill_of(&pressed, "scrollbar.thumb(PRESSED).fill")?,
        overlay_mode: s.overlay_mode,
        thumb_edge: edge(&thumb, stroke_home)?,
        thumb_radius: radius_or_iced(&thumb, corners_home)?.map(Radius::new),
        hovered_thumb_line: state_line(&hover, "scrollbar.thumb(HOVER).stroke.color")?,
        dragged_thumb_line: state_line(&pressed, "scrollbar.thumb(PRESSED).stroke.color")?,
    })
}

/// The platform's own scrollbar geometry, for
/// `scrollable(..).direction(Direction::Vertical(..))` and its horizontal and
/// two-axis siblings; `widgets::scroll` lays out bars of its own.
///
/// Not a closure and not a `Style`: a scrollbar's geometry is built into
/// the `Scrollbar` a `Direction` carries, so it cannot travel with
/// [`scrollable`]. Pass the result to
/// `scrollable(..).direction(Direction::Vertical(..))`, or to
/// `Direction::Horizontal(..)`, or to both fields of `Direction::Both`. The
/// groove's thickness reaches it through `Scrollbar::width`
/// (`scrollable.rs:355`), the thumb's through `Scrollbar::scroller_width`
/// (`:367`). Whether the bar floats over the contents or sits beside them:
/// iced's only switch is `Scrollbar::spacing`: a scrollbar with one "will
/// always be displayed, will take layout space, and will not float over the
/// contents" (`scrollable.rs:378-383`), so a bar that does not float gets
/// `.spacing(0)` -- zero is the absence of a gap rather than a length -- and
/// one that floats keeps iced's floating default, which is no call at all.
/// The margin and the anchor stay `Scrollbar::new()`'s own. A least thumb
/// length has no receiver in iced 0.14: iced sizes the scroller itself,
/// `(bounds * ratio).max(2.0)` (`scrollable.rs:2068`), and exposes no
/// minimum.
///
/// The groove's and the thumb's thickness
/// across a vertical bar (`min_size[0]`, which the model states equal to
/// `max_size[0]` and to a horizontal bar's `min_size[1]`, spec §5), iced's
/// own where unstated, and whether the bar floats. iced's `Scrollbar` has
/// one width in every state: a bar the theme widens under the pointer
/// (GNOME's floating one, gnome-rows.md GN-84.19) keeps the one at rest,
/// where `widgets::scroll` (feature `widgets`) draws each.
#[must_use = "this returns the configured scrollbar; it does not apply it"]
pub fn scrollbar(r: &ResolvedTheme) -> iced_widget::scrollable::Scrollbar {
    let s = &r.scrollbar;
    let vertical = StyleQuery::new(WidgetState::NONE).orientation(Orientation::Vertical);
    let [groove_width, _] = s.track(vertical).min_size;
    let [thumb_width, _] = s.thumb(vertical).min_size;
    old::scrollbar_from(groove_width, thumb_width, s.overlay_mode)
}

/// The label's colour of a disabled segment, unselected and selected: in a
/// control `segmented_control.disabled_opacity` fades, the one the theme
/// states for it alone, `None` where that is the enabled one's; else the
/// label's as [`faint_label`] dims it, a selected one's its own where
/// [`keeps_chosen_label`].
pub(crate) fn disabled_segment_labels(r: &ResolvedTheme) -> [Option<iced_core::Color>; 2] {
    let s = &r.segmented_control;
    let faded = s.disabled_opacity.is_some_and(|opacity| opacity < 1.0);
    [WidgetState::NONE, WidgetState::SELECTED].map(|selected| {
        let label = |state| s.label(state | selected);
        let [rest, off] = [WidgetState::NONE, WidgetState::DISABLED].map(label);
        let off = text_color_of(&off);
        if faded {
            return off.filter(|off| Some(*off) != text_color_of(&rest));
        }
        let keeps = keeps_chosen_label(r, selected, |q| [s.track(WidgetState::NONE), s.segment(q)]);
        let faint = faint_label(r, label).filter(|_| !keeps);
        off.map(|color| faint.map_or(color, |faint| faint.ink(color)))
    })
}

/// The flags of a segment the pointer holds: it lies over the segment it
/// presses, so both hold, and core's rules say which of the two states'
/// fills shows.
pub(crate) const HELD: WidgetState = WidgetState::HOVER.union(WidgetState::PRESSED);

/// [`SegmentedSource`] of the 0.8.0 model. The line between two segments
/// is the separator part's fill (spec §5, notes to the table: a separator
/// part is the line itself), and where the theme states none, the
/// outline's colour, the one line colour 0.7.2 states for the control (the
/// table of homes, `segmented_control.border.color`); no line where the
/// outline is stated as none, or left unstated, iced's own container's,
/// which draws none. The group fill, the labels, the outline and the
/// selected segment's fill at rest are each iced's own where the theme
/// leaves them unstated (spec §10, rule 0). A held segment's fill is that of
/// [`HELD`], its label there the one the theme states for `PRESSED`.
fn segmented_source(r: &ResolvedTheme) -> Mapped<SegmentedSource> {
    let s = &r.segmented_control;
    let held_label = |selected: WidgetState| {
        state_text_color_of(&s.label(asking(selected | HELD, WidgetState::PRESSED)))
    };
    let track = s.track(WidgetState::NONE);
    let segment = s.segment(WidgetState::NONE);
    let separator = s.separator(WidgetState::NONE);
    let disabled_labels = disabled_segment_labels(r);
    Ok(SegmentedSource {
        window_background: to_color(stated(
            r.colors.window.background,
            "colors.window.background",
        )?),
        background: fill_of(&track, "segmented_control.track(NONE).fill")?,
        label: text_color_of(&s.label(WidgetState::NONE)),
        border: part_outline!(track, "segmented_control.track(NONE)")?,
        separator: if separator.stated.contains(PartStated::FILL) {
            Some(fill(&separator, "segmented_control.separator(NONE).fill")?)
        } else if !track.stated.contains(PartStated::STROKE)
            || matches!(border_stroke(&track.stroke), Stroke::None)
        {
            None
        } else {
            Some(line(&track, "segmented_control.track(NONE).stroke.color")?.color)
        },
        active_background: fill_of(
            &s.segment(WidgetState::SELECTED),
            "segmented_control.segment(SELECTED).fill",
        )?,
        active_pressed_background: fill_of(
            &s.segment(WidgetState::SELECTED | HELD),
            "segmented_control.segment(HOVER|PRESSED|SELECTED).fill",
        )?,
        active_pressed_text_color: held_label(WidgetState::SELECTED),
        active_text_color: text_color_of(&s.label(WidgetState::SELECTED)),
        hover_background: state_layer(
            &s.segment(WidgetState::HOVER),
            "segmented_control.segment(HOVER).fill",
        )?
        .map(Layer::as_given),
        pressed_background: state_layer(
            &s.segment(HELD),
            "segmented_control.segment(HOVER|PRESSED).fill",
        )?
        .map(Layer::as_given),
        pressed_label: held_label(WidgetState::NONE),
        disabled_opacity: s.disabled_opacity,
        disabled_labels,
        shadow: shadow(&track),
        padding: padding_of(&track).map(|side| side.unwrap_or(Padding::ZERO.top)),
        segment_radius: if segment.stated.contains(PartStated::CORNERS) {
            Some(part_radii(
                &segment,
                "segmented_control.segment(NONE).corners",
            )?)
        } else {
            None
        },
    })
}

/// The platform's own segmented control, for the `container(..).style(..)`
/// that holds its segments.
///
/// iced has no segmented control, so one is built from iced's own widgets: a
/// container holding a row of buttons, each styled by [`segment`], with a
/// [`segment_separator`] between each two where the control states a
/// separator width; the row's height is `Shrink`, so a separator, `Fill`
/// tall, spans the segments' height. A segment paints only what it lays
/// over the group (its selected or hovered fill), so a translucent group
/// fill shows once, over what lies under the control, as gpui's showcase
/// draws the control.
///
/// `disabled` is whether the control is disabled, its segments built with no
/// `on_press`: a disabled control is faded as one widget over the window
/// (`docs/platform-facts.md` §2.1.6): the group fill, the outline, the
/// separators ([`segment_separator`] with the same `disabled`), the segments
/// and their labels ([`segment`], `Status::Disabled`), each composited over
/// what it lies on and faded over the window, but a label the theme states
/// in another colour than the enabled one's is as stated. Where the opacity
/// is 1 the
/// colours are as stated, and a label the theme states no other colour for
/// is in `colors.disabled_text`, but for the selected one where that could
/// hardly be read on its fill. The flag must agree with the
/// segments' status: a
/// container styled enabled round segments built with no `on_press` draws an
/// unfaded group under faded segments, and one styled disabled round enabled
/// segments the reverse. The control's height is not a `Style` field: it is
/// the control's outer height, which a consumer gives the segments less the
/// outline and the track's padding above and below them. Padding is not one
/// either: the consumer pads the container by the outline's width and
/// `segmented_control.track(NONE).padding` on each side the theme states it
/// (adwaita's 3, round segments 28 tall: 34, `docs/platform-facts.md`
/// §2.25).
///
/// The group fill and the outline,
/// its stroke laid over the group by its alignment, and the track's shadow
/// as `shadow` gives it.
///
/// Below scale 1 iced lays a container's ground where it puts its quad, not
/// on KDE's device span; [`crate::widgets::Segmented`] draws the track
/// through the connector's painter, on the span.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background, or
/// states a value in a form iced cannot draw (a layered fill with no
/// fallback colour, a concentric radius); a value at
/// rest it leaves unstated is iced's own container's (spec §10, rule 0).
pub fn segmented_control(
    r: &ResolvedTheme,
    disabled: bool,
) -> Mapped<impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<>> {
    let source = segmented_source(r)?;
    let fade = old::SegmentedFade::of(&source, disabled);
    let track = r.segmented_control.track(WidgetState::NONE);
    let shown = Shown::of(&track).mapped(|color| fade.over_ground(color));
    let style = old::segmented_control_from(&source, disabled);
    Ok(move |theme: &Theme| {
        let style = style(theme);
        iced_widget::container::Style {
            background: style.background.map(|fill| shown.in_place_of(fill)),
            ..style
        }
    })
}

/// The line between two segments of the platform's own segmented control,
/// for `container(space()).width(separator_width).height(Fill).style(..)`
/// between them in the row [`segmented_control`] holds. A container, not a
/// `rule::vertical`, because a rule rounds its line's x to a whole point
/// (iced_widget 0.14.2 `src/rule.rs`, `draw`), off the segments' edges.
/// `text_color`, `border`, `shadow` and `snap` are
/// `container::Style::default()`'s. A separator width of 0 is no line: the
/// consumer adds none. `disabled` fades it with the control, as
/// [`segmented_control`] says.
///
/// Below scale 1 iced lays a container's ground where it puts its quad, not
/// on KDE's device span; [`crate::widgets::Segmented`] draws its separators
/// itself, each a line placed as Qt's pen.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background, or
/// states a value in a form iced cannot draw (a layered fill with no
/// fallback colour, a concentric radius).
pub fn segment_separator(
    r: &ResolvedTheme,
    disabled: bool,
) -> Mapped<impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<>> {
    Ok(old::segment_separator_from(&segmented_source(r)?, disabled))
}

/// The separators' colour in each of `states`, the flags of the two segments
/// beside one and the control's `DISABLED`, as [`segment_separator`] draws
/// it at rest; `None` where there is none. A disabled one that is the
/// enabled one's is faded with the control, another is as stated.
///
/// # Errors
///
/// As [`segment_separator`].
pub(crate) fn segment_separators(
    r: &ResolvedTheme,
    states: &[WidgetState],
) -> Mapped<Vec<Option<iced_core::Color>>> {
    let mut source = segmented_source(r)?;
    let unstated = source.separator;
    let own = |state: WidgetState| {
        let part = r.segmented_control.separator(state);
        if part.stated.contains(PartStated::FILL) {
            fill(&part, "segmented_control.separator(..).fill").map(Some)
        } else {
            Ok(unstated)
        }
    };
    (states.iter())
        .map(|state| {
            let color = own(*state)?;
            let enabled = state.difference(WidgetState::DISABLED);
            let fades = state.contains(WidgetState::DISABLED) && color == own(enabled)?;
            source.separator = color;
            let drawn = old::segment_separator_from(&source, fades)(&Theme::Light).background;
            Ok(drawn.and_then(|background| match background {
                Background::Color(color) => Some(color).filter(|color| color.a > 0.0),
                Background::Gradient(_) => None,
            }))
        })
        .collect()
}

/// One segment of the platform's own segmented control, for
/// `button(..).style(..)` inside the container [`segmented_control`] styles.
///
/// `selected` is whether this is the chosen segment, and `position` where it
/// sits, which decides its corners. A disabled segment is its enabled self
/// faded as one with the control, as [`segmented_control`] says: iced gives
/// a button `Status::Disabled` when it has no `on_press`, so a disabled
/// control's segments are built without one, and its container and
/// separators are styled with `disabled` true to agree. Each segment is
/// rounded by `segmented_control.segment(NONE).corners` on every corner
/// where the theme states them (adwaita's 6, libadwaita's
/// `calc($button_radius - var(---group-padding))` on every toggle,
/// `_toggle-group.scss:29` at libadwaita 1.10.0). Where it states none, a
/// segment rounds the corners it shares with the control's outline
/// concentric with it -- the outline's corner radius less its width and the
/// larger of the track's two paddings that meet at the corner, and never
/// below zero -- so its fill stays inside the rounded outline; its other
/// corners are square. The segment has no border of its own -- the control's
/// outline is the container's, its separators [`segment_separator`]'s -- so
/// the border's colour and width are iced's own for a button,
/// `button::Style::default()`'s none, and so are `shadow` and `snap`.
///
/// A hovered segment's fill where the theme states one for `HOVER`, else no
/// fill: iced's own for a segment, `button::Style::default()`, changes
/// nothing between statuses. A pressed one lies under the pointer that holds
/// it: its fill is that of `HOVER` with `PRESSED`, so a theme that states no
/// pressed fill keeps the hovered one, and its label the one the theme
/// states for `PRESSED`, else the one at rest. The selected segment's fill
/// is that of `SELECTED`, pressed that of `HOVER` and `PRESSED` with it, and
/// its label is taken in the same way.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states no window background, or
/// states a value in a form iced cannot draw (a layered fill with no
/// fallback colour, a concentric radius); a fill or a
/// label at rest it leaves unstated is iced's own segment's (spec §10, rule
/// 0).
pub fn segment(
    r: &ResolvedTheme,
    selected: bool,
    position: SegmentPosition,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    let source = segmented_source(r)?;
    let shown = ButtonShown::segment(r, selected, old::SegmentedFade::of(&source, true));
    Ok(shown.with(old::segment_from(&source, selected, position)))
}

/// What tells a disabled label of `r` from an enabled one, `label` its style
/// by state; `None` where the theme letters it in another colour, or states
/// the same one for it and an opacity of 1, that look being the disabled one.
/// Else a platform dims by one mechanism (platform-facts.md §2.1.6): by
/// `colors.disabled_opacity` where that is below 1, and where it is 1 by
/// `colors.disabled_text`, without which the label would look enabled. A
/// label that states no colour is taken in the body text's.
pub(crate) fn faint_label(
    r: &ResolvedTheme,
    label: impl Fn(WidgetState) -> native_theme::TextStyle,
) -> Option<Faint> {
    let [rest, off] = [WidgetState::NONE, WidgetState::DISABLED].map(label);
    // A selected label's colour is stated for its selection, not for this.
    let stated =
        off.from_state.contains(TextStated::COLOR) && !rest.from_state.contains(TextStated::COLOR);
    let color = |style| text_color_of(style).or_else(|| text_color_of(&r.typography.body));
    let opacity = r.colors.disabled_opacity;
    if color(&off) != color(&rest) {
        None
    } else if opacity < 1.0 {
        Some(Faint::Opacity(opacity))
    } else {
        (!stated).then(|| Faint::Color(to_color(r.colors.disabled_text)))
    }
}

/// The [`DisabledHint`] of a field of `r` whose placeholder's style by state
/// is `placeholder`.
pub(crate) fn disabled_hint(
    r: &ResolvedTheme,
    placeholder: impl Fn(WidgetState) -> TextStyle,
) -> DisabledHint {
    DisabledHint {
        stated: text_color_of(&placeholder(WidgetState::DISABLED)),
        faint: faint_label(r, placeholder),
    }
}

/// The contrast with what it lies on under which `colors.disabled_text` can
/// hardly be read, and the share of its contrast on the resting ground down
/// to which it reads about as well as there: tolerances, no look of the
/// theme's.
const HARDLY_READ: f32 = 2.0;
const AS_ON_THE_GROUND: f32 = 0.9;

/// Whether a disabled part chosen in `state` keeps its selected label's
/// colour in place of [`faint_label`]'s: where `colors.disabled_text` could
/// hardly be read on its fill, and clearly worse than on the ground the part
/// shows unchosen (the macOS presets' accent fills, and macos-monterey's
/// grey ones in dark). `layers` are the parts drawn there by state, the
/// lowest first, over the window's background. False where the theme states no window background, or a fill iced cannot
/// draw, which the part's own look reports.
pub(crate) fn keeps_chosen_label<const N: usize>(
    r: &ResolvedTheme,
    state: WidgetState,
    layers: impl Fn(WidgetState) -> [PartStyle; N],
) -> bool {
    let state = state | WidgetState::DISABLED;
    let contrast = |state| {
        let window = to_color(r.colors.window.background?);
        let ground = layers(state).iter().try_fold(window, |under, part| {
            let fill = fill_of(part, "a chosen part's fill").ok()?;
            Some(fill.map_or(under, |fill| composite_over(fill, under)))
        })?;
        let text = composite_over(to_color(r.colors.disabled_text), ground);
        let [text, ground] = [text, ground].map(|c| native_theme::Color::new(c.r, c.g, c.b, c.a));
        Some(text.contrast_ratio(ground))
    };
    let resting = state.difference(WidgetState::SELECTED | WidgetState::CHECKED);
    contrast(state)
        .zip(contrast(resting))
        .is_some_and(|(on_fill, on_ground)| {
            on_fill < HARDLY_READ && on_fill < AS_ON_THE_GROUND * on_ground
        })
}

/// [`ExpanderSource`] of the 0.8.0 model.
fn expander_source(r: &ResolvedTheme) -> Mapped<ExpanderSource> {
    let x = &r.expander;
    let frame = x.container(WidgetState::NONE);
    let label = |state| x.header_label(state);
    let disabled_label = text_color_of(&label(WidgetState::DISABLED))
        .map(|color| faint_label(r, label).map_or(color, |faint| faint.ink(color)));
    Ok(ExpanderSource {
        header_background: fill_of(&x.header(WidgetState::NONE), "expander.header(NONE).fill")?,
        disabled_background: state_layer(
            &x.header(WidgetState::DISABLED),
            "expander.header(DISABLED).fill",
        )?
        .map(Layer::as_given),
        hover_background: state_layer(
            &x.header(WidgetState::HOVER),
            "expander.header(HOVER).fill",
        )?
        .map(Layer::as_given),
        pressed_background: state_layer(
            &x.header(WidgetState::PRESSED),
            "expander.header(PRESSED).fill",
        )?
        .map(Layer::as_given),
        label: text_color_of(&label(WidgetState::NONE)),
        hover_label: text_color_of(&label(WidgetState::HOVER)),
        pressed_label: text_color_of(&label(WidgetState::PRESSED)),
        disabled_label,
        disabled_opacity: r.colors.disabled_opacity,
        border: part_outline!(frame, "expander.container(NONE)")?,
        background: fill_of(&frame, "expander.container(NONE).fill")?,
        frame_enabled: x.frame_enabled,
        shadow: shadow(&frame),
    })
}

/// The header of the platform's own expander, for `button(..).style(..)`.
///
/// iced has no expander, so one is built from iced's own widgets: a button
/// whose label is the disclosure arrow and the title, above the body a
/// consumer shows while it is expanded. The arrow's colour is
/// [`expander_arrow_color`](crate::expander_arrow_color). The header
/// draws no outline -- its width is 0 -- whatever the theme states of the
/// frame: a framed expander's frame holds its header and its body together,
/// [`expander_frame`], an unframed one has none, as the egui connector draws
/// it: platforms either frame header and body together (WinUI, libadwaita)
/// or neither, none the header alone (`docs/platform-facts.md` §2.27).
/// `shadow` and `snap` come from `button::Style::default()`.
///
/// The header's fill is `expander.header(NONE)`'s, none where the theme
/// states none; a hovered, pressed or disabled header's the one the theme
/// states for the state, else the one at rest, which `colors.disabled_opacity`
/// dims on a disabled header. Its label is `expander.header_label`'s for the
/// state; where a disabled header's is the one at rest it is dimmed by
/// `colors.disabled_opacity`, and where the theme dims by no opacity it is
/// `colors.disabled_text`.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a value in a form iced cannot
/// draw (a layered fill with no fallback colour, a
/// concentric radius); a label or a frame property it leaves unstated is
/// iced's own (spec §10, rule 0).
pub fn expander(
    r: &ResolvedTheme,
) -> Mapped<
    impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<>,
> {
    Ok(old::expander_from(&expander_source(r)?))
}

/// The frame of the platform's own expander, for the `container(..).style(..)`
/// that holds its header and its body, where the theme states the expander
/// framed.
///
/// libadwaita and WinUI frame an expander's header and body together, and
/// KDE frames neither (`docs/platform-facts.md` §2.27), so the frame is the
/// container round both, and the header [`expander`] styles draws no outline
/// of its own. `background` is `expander.container(NONE).fill` where the
/// frame is drawn and the theme states it, the stroke laid over it by its
/// alignment, else `None`, iced's own for a container, no fill;
/// `text_color` is `None`, iced's own, the label of whatever the expander
/// sits in, and `snap` comes from `container::Style::default()`; the
/// container's shadow is as `shadow` gives it where the frame is drawn.
///
/// Below scale 1 iced lays a container's ground where it puts its quad, not
/// on KDE's device span; [`crate::widgets::part_box`] of `expander.container(NONE)`
/// draws the frame through the connector's painter, on the span.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a value in a form iced cannot
/// draw (a layered fill with no fallback colour, a
/// concentric radius); a frame property it leaves unstated is iced's own
/// container's (spec §10, rule 0).
pub fn expander_frame(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<>> {
    Ok(old::expander_frame_from(&expander_source(r)?))
}

/// The platform's own progress bar, for `progress_bar(..).style(..)`.
///
/// Replaces `iced_widget::progress_bar::primary` (`progress_bar.rs:287`), the
/// class a `ProgressBar` gets with no `.style(..)`: it paints the track in the
/// palette's strong background and the bar in the primary family. A
/// progress bar has no `Status`, so the closure takes the theme alone.
///
/// The bar's thickness is not a `Style` field: it is the argument of
/// `ProgressBar::girth(..)` (`progress_bar.rs:97`), set where the widget is
/// built. A least length has no receiver: `ProgressBar::length(..)`
/// (`progress_bar.rs:91`) takes the `Length` the consumer lays the bar out
/// with, never a floor under it.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states a stroke or corners iced
/// cannot take; a track or bar fill, a stroke or corners it leaves
/// unstated are iced's own bar's (spec §10, rule 0).
pub fn progress_bar(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::progress_bar::Style + Clone + use<>> {
    let (track, filled, border) = progress_bar_source(r)?;
    Ok(old::progress_bar_from(track, filled, border))
}

/// What [`progress_bar`] hands [`old::progress_bar_from`]: the track's and
/// the bar's fills and the track's border, each `None` where unstated.
type ProgressBarSource = (
    Option<iced_core::Color>,
    Option<iced_core::Color>,
    PartOutline,
);

/// [`ProgressBarSource`] of the 0.8.0 model.
fn progress_bar_source(r: &ResolvedTheme) -> Mapped<ProgressBarSource> {
    let p = &r.progress_bar;
    let track = p.track(WidgetState::NONE);
    Ok((
        fill_of(&track, "progress_bar.track(NONE).fill")?,
        fill_of(&p.fill(WidgetState::NONE), "progress_bar.fill(NONE).fill")?,
        part_outline!(track, "progress_bar.track(NONE)")?,
    ))
}

/// The platform's own separator, for `rule::horizontal(..).style(..)` and
/// `rule::vertical(..).style(..)`: the separator's colour.
///
/// Replaces `iced_widget::rule::default` (`rule.rs:304`), which paints the
/// line in the palette's strong background. The line's *thickness* is not a
/// `Style` field: it is the constructor's argument. The corner `radius` of
/// the line, the `fill_mode` that decides how much of the container it
/// spans, and `snap` come from `rule::default(theme)`.
#[must_use = "this returns the style function; it does not apply it"]
pub fn rule(r: &ResolvedTheme) -> impl Fn(&Theme) -> iced_widget::rule::Style + Clone + use<> {
    old::rule_from(Some(to_color(r.separator.color)))
}

/// The toolbar's bottom edge, for `rule::horizontal(..).style(..)` under the
/// bar [`toolbar`] styles, at the height
/// [`crate::toolbar_border_line_width`] gives `rule::horizontal`.
/// `radius`, `fill_mode` and `snap` are iced's, as [`rule`]'s are.
///
/// Of a stroke per side, which iced's one container border cannot draw, its
/// bottom side's colour, since the rule under the bar is that line (spec
/// I2); iced's own rule's where the theme leaves the stroke unstated (spec
/// §10, rule 0); a stroke stated as none, a bottom side 0 wide, and one
/// stroke all round (a stroke per side that `Stroke::prevailing` reduces to
/// one too), which [`toolbar`]'s container draws as its border, is
/// no rule, drawn transparent. A stroke per side's other sides are not
/// drawn here: [`crate::widgets::tool_bar`] draws every side it states. The
/// rule is a line of its own under the bar, not a border over the bar's
/// fill, so no fill is composited under it.
///
/// # Errors
///
/// None: every stroke the theme states has a bottom side.
pub fn toolbar_rule(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::rule::Style + Clone + use<>> {
    let bar = r.toolbar.bar(WidgetState::NONE);
    let line = match bottom_side(&bar.stroke) {
        _ if !bar.stated.contains(PartStated::STROKE) => None,
        // The frame all round is the container's ([`toolbar`]).
        _ if matches!(bar.stroke.prevailing(), Stroke::Uniform { .. }) => {
            Some(iced_core::Color::TRANSPARENT)
        }
        Stroke::Uniform { color, .. } => Some(to_color(color)),
        _ => Some(iced_core::Color::TRANSPARENT),
    };
    Ok(old::rule_from(line))
}

/// The platform's own split lines, for `pane_grid(..).style(..)`: the
/// splitter's handle under the pointer, `splitter.handle(HOVER).fill`, and
/// dragged, `splitter.handle(HOVER|PRESSED).fill`, and its divider width.
///
/// Replaces `iced_widget::pane_grid::default` (`pane_grid.rs:1319`), the class
/// a `PaneGrid` gets with no `.style(..)`, which draws a hovered split in the
/// palette's primary and a picked one in its strong primary, both 2 px wide.
/// A picked split is one being dragged, the line under the pointer, so where
/// the theme states nothing for the press it keeps its hover. iced
/// draws a split only while it is hovered or picked (`pane_grid.rs:949-956`),
/// never at rest, so a divider's colour at rest has no receiver.
/// `hovered_region`, the highlight under a pane dragged over another, comes
/// from `pane_grid::default(theme)`.
///
/// A handle fill the theme leaves unstated is iced's own split's (spec §10,
/// rule 0).
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states the hovered or the dragged
/// handle's fill in a form iced cannot paint (a layered fill with no fallback
/// colour).
pub fn pane_grid(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::pane_grid::Style + Clone + use<>> {
    let s = &r.splitter;
    let hovered = fill_of(&s.handle(WidgetState::HOVER), "splitter.handle(HOVER).fill")?;
    let picked = fill_of(
        &s.handle(WidgetState::HOVER | WidgetState::PRESSED),
        "splitter.handle(HOVER|PRESSED).fill",
    )?;
    Ok(old::pane_grid_from(hovered, picked, s.divider_width))
}

/// A pane's own fill, for `pane_grid::Content::style(..)`: the window's
/// background, `window.frame(normal).fill`, which [`application`] paints
/// under the window, the theme's base style's where the theme leaves it
/// unstated (spec §10, rule 0).
///
/// A pane in [`crate::widgets::pane_grid_lines`] needs a fill of its own:
/// the grid stands on the splitter's line colour, which shows wherever a
/// pane leaves it bare.
///
/// Below scale 1 iced lays a pane's fill where it puts its quad, not on
/// KDE's device span; a pane's content in [`crate::widgets::part_box`] of the
/// window's frame, with no `Content::style`, is drawn through the
/// connector's painter, on the span.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states the frame's fill in a form
/// iced cannot paint (a layered fill with no fallback colour).
pub fn pane(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<>> {
    let background = fill_of(
        &r.window.frame(WindowState::default()),
        "window.frame(normal).fill",
    )?;
    Ok(old::pane_from(background))
}

/// The platform's own tooltip, for `Tooltip::style(..)`.
///
/// A tooltip is styled as a container (`tooltip.rs:139-148`), so this returns a
/// `container::Style` and replaces `iced_widget::container::transparent`
/// (`container.rs:573`) -- the class a `Tooltip` gets with no `.style(..)`,
/// which paints nothing at all and leaves the tip floating over whatever is
/// under it. `shadow` and `snap` come from `container::Style::default()`;
/// `snap` is a renderer setting. A tip's greatest width is not a `Style`
/// field: iced wraps the tip's own content element, so a consumer gives that
/// element the width.
///
/// The panel's fill, the text colour and the
/// panel's border, each iced's own container's (`container::Style::default()`:
/// no fill, the inherited text colour, no line and square corners) where the
/// theme leaves it unstated (spec §10, rule 0).
///
/// Below scale 1 iced lays a container's ground where it puts its quad, not
/// on KDE's device span; [`crate::widgets::Tooltip`] draws the tip through
/// the connector's painter.
///
/// # Errors
///
/// [`super::Unmapped`] where the panel's fill or border is stated in a form
/// iced cannot draw (a layered fill with no fallback colour, a concentric
/// radius).
pub fn tooltip(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<>> {
    let t = &r.tooltip;
    Ok(old::panel_from(
        fill_of(&t.panel, "tooltip.panel.fill")?,
        text_color_of(&t.text),
        Some(outline_or_iced!(t.panel, "tooltip.panel")?),
    ))
}

/// The platform's own card, for `container(..).style(..)`.
///
/// Replaces `iced_widget::container::transparent` (`container.rs:573`), the
/// class a `Container` gets with no `.style(..)`, and the `rounded_box` a
/// consumer reaches for instead, which paints the palette's weak background on
/// a hardcoded radius. `text_color` stays `None`, which is iced's own value
/// and means *inherit*: a card does not recolour the text inside it. `shadow`
/// and `snap` are iced's, as they are on a button.
///
/// The card's fill and border, each iced's
/// own container's where the theme states none (the table of homes,
/// `card.border.*`: `unstated_if_unset`; spec §10, rule 0).
///
/// Below scale 1 iced lays a container's ground where it puts its quad, not
/// on KDE's device span; [`crate::widgets::card`] draws the card through
/// the connector's painter, on the span.
///
/// # Errors
///
/// [`super::Unmapped`] where the card's fill or border is stated in a form
/// iced cannot draw.
pub fn container_card(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<>> {
    let card = r.card.container(WidgetState::NONE);
    Ok(old::panel_from(
        fill_of(&card, "card.container(NONE).fill")?,
        None,
        Some(outline_or_iced!(card, "card.container(NONE)")?),
    ))
}

/// The role a status class shows: the accent, the secondary (muted) role,
/// or a status of success, warning or danger (`colors.error`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusRole {
    /// `colors.accent`, iced's `primary` class.
    Accent,
    /// `colors.window.foreground_muted` with `colors.window.background` on
    /// it, iced's `secondary` class.
    Secondary,
    /// `colors.success`.
    Success,
    /// `colors.warning`.
    Warning,
    /// `colors.error`, iced's `danger` class.
    Danger,
}

/// A role's fill and the text on it, as the theme states them; `None` where
/// iced's own pair of the class stands ([`RoleColors::on`]).
#[derive(Clone, Copy, Debug)]
struct RoleColors {
    role: StatusRole,
    fill: Option<iced_core::Color>,
    text: Option<iced_core::Color>,
}

impl RoleColors {
    /// `role`'s colours in `r`: the accent's fill and foreground; a
    /// status's fill and its foreground where the theme states it
    /// (`RequiredValue::StatusForeground`, 1005); the muted text with the
    /// window's background on it, both iced's where the theme states either
    /// not.
    fn of(r: &ResolvedTheme, role: StatusRole) -> Self {
        let c = &r.colors;
        let status =
            |fill: native_theme::Color, kind| (Some(to_color(fill)), super::status_text(r, kind));
        let (fill, text) = match role {
            StatusRole::Accent => (
                Some(to_color(c.accent.fill)),
                Some(to_color(c.accent.foreground)),
            ),
            StatusRole::Secondary => match (c.window.foreground_muted, c.window.background) {
                (Some(muted), Some(window)) => (Some(to_color(muted)), Some(to_color(window))),
                _ => (None, None),
            },
            StatusRole::Success => status(c.success.fill, StatusKind::Success),
            StatusRole::Warning => status(c.warning.fill, StatusKind::Warning),
            StatusRole::Danger => status(c.error.fill, StatusKind::Error),
        };
        Self { role, fill, text }
    }

    /// The fill and the text on it over iced's palette `p` (a theme's
    /// `extended_palette()`), each iced's own pair of the role's class
    /// (`<class>.base`) where the theme states it not.
    fn on(&self, p: &iced_core::theme::palette::Extended) -> (iced_core::Color, iced_core::Color) {
        let pair = match self.role {
            StatusRole::Accent => p.primary.base,
            StatusRole::Secondary => p.secondary.base,
            StatusRole::Success => p.success.base,
            StatusRole::Warning => p.warning.base,
            StatusRole::Danger => p.danger.base,
        };
        (
            self.fill.unwrap_or(pair.color),
            self.text.unwrap_or(pair.text),
        )
    }
}

/// A box in the colours of `role`, for `container(..).style(..)`: iced's
/// status classes (`container::primary`, `secondary`, `success`,
/// `warning`, `danger`) with the role's fill and the text on it
/// ([`StatusRole`]), in the theme's corners and line: a status's
/// `message.container` of its kind (`colors.error`'s of
/// `StatusKind::Error`), each iced's own class's where the theme states it
/// not; the accent's and the secondary role's iced's own, as no part of the
/// model is theirs: no line and corners of 2 (iced_widget 0.14.2
/// `src/container.rs`, `style`, `border::rounded(2)`). A
/// message's box of its own, its icon and its text, or a badge, read the
/// theme's parts `message` and `badge` instead.
///
/// Below scale 1 iced lays a container's ground where it puts its quad, not
/// on KDE's device span; [`crate::widgets::part_box`] of the part draws it through
/// the connector's painter, on the span.
///
/// # Errors
///
/// [`super::Unmapped`] where the part's line or corners are stated in a
/// form iced cannot draw.
pub fn container_status(
    r: &ResolvedTheme,
    role: StatusRole,
) -> Mapped<impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<>> {
    let colors = RoleColors::of(r, role);
    let kind = match role {
        StatusRole::Accent | StatusRole::Secondary => None,
        StatusRole::Success => Some(StatusKind::Success),
        StatusRole::Warning => Some(StatusKind::Warning),
        StatusRole::Danger => Some(StatusKind::Error),
    };
    let outline = match kind {
        Some(kind) => part_outline!(r.message.container(kind), "message.container")?,
        None => PartOutline {
            stroke: None,
            radius: None,
        },
    };
    Ok(move |theme: &Theme| {
        let (fill, text) = colors.on(theme.extended_palette());
        let iced = match role {
            StatusRole::Accent => iced_widget::container::primary(theme),
            StatusRole::Secondary => iced_widget::container::secondary(theme),
            StatusRole::Success => iced_widget::container::success(theme),
            StatusRole::Warning => iced_widget::container::warning(theme),
            StatusRole::Danger => iced_widget::container::danger(theme),
        };
        iced_widget::container::Style {
            background: Some(iced_core::Background::Color(fill)),
            text_color: Some(text),
            border: outline.or(iced.border).over(fill),
            ..iced
        }
    })
}

/// [`checkbox`] in the colours of `role`, for `checkbox(..).style(..)`: a
/// checked box at rest and hovered filled and outlined in the role's fill,
/// its mark in the text on it ([`StatusRole`]); an unchecked or disabled
/// box [`checkbox`]'s.
///
/// # Errors
///
/// As [`checkbox`].
pub fn checkbox_status(
    r: &ResolvedTheme,
    role: StatusRole,
) -> Mapped<
    impl Fn(&Theme, iced_widget::checkbox::Status) -> iced_widget::checkbox::Style + Clone + use<>,
> {
    use iced_widget::checkbox::Status;
    let base = checkbox(r)?;
    let colors = RoleColors::of(r, role);
    Ok(move |theme: &Theme, status| {
        let mut style = base(theme, status);
        if let Status::Active { is_checked: true } | Status::Hovered { is_checked: true } = status {
            let (fill, text) = colors.on(theme.extended_palette());
            style.background = iced_core::Background::Color(fill);
            style.border.color = fill;
            style.icon_color = text;
        }
        style
    })
}

/// [`progress_bar`] with its filled part in the fill of `role`
/// ([`StatusRole`]); the track and its line [`progress_bar`]'s. A fill that
/// does not show on the track (the secondary role's under adwaita, whose
/// groove is the muted text's opaque colour) would leave the bar looking
/// empty: the filled part is then in the window's text colour, as iced's own
/// of the class, `secondary.base`, is the placeholder's, next to the same
/// grey.
///
/// # Errors
///
/// As [`progress_bar`].
pub fn progress_bar_status(
    r: &ResolvedTheme,
    role: StatusRole,
) -> Mapped<impl Fn(&Theme) -> iced_widget::progress_bar::Style + Clone + use<>> {
    let base = progress_bar(r)?;
    let colors = RoleColors::of(r, role);
    Ok(move |theme: &Theme| {
        let palette = theme.extended_palette();
        let (fill, _) = colors.on(palette);
        let style = base(theme);
        // The palette's text is the window's.
        let fill = match style.background {
            iced_core::Background::Color(groove) if composite_over(fill, groove) == groove => {
                palette.background.base.text
            }
            _ => fill,
        };
        iced_widget::progress_bar::Style {
            bar: iced_core::Background::Color(fill),
            ..style
        }
    })
}

/// The platform's dialog surface, for `container(..).style(..)` on the
/// container a consumer draws a dialog in: iced 0.14 and `iced_aw` 0.14.1
/// have no dialog widget.
///
/// The body's texts inherit the text colour; the title's colour is
/// [`crate::dialog_title_font_color`], for the consumer's title text.
/// `shadow` and `snap` come from `container::Style::default()`; `snap` is a
/// renderer setting. The padding and the bounds are
/// [`crate::dialog_padding`], [`crate::dialog_max_width`],
/// [`crate::dialog_max_height`], [`crate::dialog_min_width`]
/// and [`crate::dialog_min_height`].
///
/// The panel's fill, the body colour and the
/// panel's border, each iced's own container's where the theme leaves it
/// unstated (spec §10, rule 0).
///
/// Below scale 1 iced lays a container's ground where it puts its quad, not
/// on KDE's device span; [`crate::widgets::dialog`] draws the dialog
/// through the connector's painter, laid as KDE lays a window.
///
/// # Errors
///
/// [`super::Unmapped`] where the panel's fill or border is stated in a form
/// iced cannot draw.
pub fn dialog(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<>> {
    let d = &r.dialog;
    Ok(old::panel_from(
        fill_of(&d.panel, "dialog.panel.fill")?,
        text_color_of(&d.body),
        Some(outline_or_iced!(d.panel, "dialog.panel")?),
    ))
}

/// The platform's toolbar surface, for `container(..).style(..)` on the
/// container a consumer draws its toolbar in: iced 0.14 and `iced_aw` 0.14.1
/// have no toolbar widget (docs/platform-facts.md §2.13).
///
/// The bar's texts inherit the text colour. A stroke the theme states as
/// one line all round, or as none, is the container's border, with the
/// stated corners, each unstated one iced's own (spec §10, rule 0), and so
/// is a stroke per side that `Stroke::prevailing` reduces to one line (spec
/// §10, rule 2); any other stroke per side, which iced's one border cannot
/// draw, is no border, its
/// bottom side the rule under the bar, [`toolbar_rule`] at
/// [`crate::toolbar_border_line_width`] (kde-breeze's), and
/// [`crate::widgets::tool_bar`] draws every side it states. `shadow` and
/// `snap` come from `container::Style::default()`: `snap` is a renderer
/// setting. The padding, the gap between the items
/// and the outer height are [`crate::toolbar_padding`],
/// [`crate::toolbar_item_gap`] and
/// [`crate::toolbar_bar_height`].
///
/// The bar's fill and the button label's colour,
/// each iced's own container's where the theme leaves it unstated (spec
/// §10, rule 0).
///
/// Below scale 1 iced lays a container's ground where it puts its quad, not
/// on KDE's device span; [`crate::widgets::tool_bar`] draws the bar through
/// the connector's painter, on the span.
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states the bar's fill in a form
/// iced cannot paint (a layered fill with no fallback colour), its line
/// all round in an alignment iced has no form for or its corners in a
/// kind iced cannot round.
pub fn toolbar(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<>> {
    let t = &r.toolbar;
    let bar = t.bar(WidgetState::NONE);
    let outline = match bar.stroke.prevailing() {
        Stroke::Complex(_) => None,
        Stroke::None | Stroke::Uniform { .. } => Some(outline_or_iced!(bar, "toolbar.bar")?),
    };
    Ok(old::panel_from(
        fill_of(&bar, "toolbar.bar(NONE).fill")?,
        text_color_of(&t.button_label(WidgetState::NONE)),
        outline,
    ))
}

/// The application's own background and default text, for
/// `iced::application(..).style(..)` (`iced-0.14.0/src/application.rs:394-399`).
///
/// Replaces the theme's base style, `Base::base`
/// (`iced_core-0.14.0/src/theme.rs:291-293`), which takes the background from
/// the palette's background (`:328-336`); the text colour is the base
/// style's. iced paints the background under the whole window and gives the
/// text colour to every text that states none (`theme::Style`,
/// `iced_core-0.14.0/src/theme.rs:222-230`). `application(..).style(..)`
/// takes `Fn(&State, &Theme) -> theme::Style`, so call this inside it, from
/// the `ResolvedTheme` the state keeps.
///
/// The fill of a normal window's frame,
/// the theme's base style's where the theme leaves it unstated (spec §10,
/// rule 0).
///
/// # Errors
///
/// [`super::Unmapped`] where the theme states the frame's fill in a form
/// iced cannot paint (a layered fill with no fallback colour).
pub fn application(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_core::theme::Style + Clone + use<>> {
    let background = fill_of(
        &r.window.frame(WindowState::default()),
        "window.frame(normal).fill",
    )?;
    Ok(old::application_from(background))
}

#[cfg(feature = "iced_aw")]
pub mod aw;
pub(crate) mod shown;

#[cfg(test)]
mod tests;
