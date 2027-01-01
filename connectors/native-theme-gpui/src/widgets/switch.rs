//! `Switch` (gpui-widgets spec §2.3): gpui-base's headless switch, track and thumb,
//! painted from `SwitchWidget`.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Pixels, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px, rems,
};
use gpui_base::{LogicalStyledExt as _, Switch as BaseSwitch, SwitchThumb, SwitchTrack, spring};
use gpui_component::{ActiveTheme as _, Disableable as _, FocusableExt as _, StyledExt as _};

use super::button::Holder;
use super::frame::{
    FramePointer, LayerFade, painted_fill as fill, painted_state_fill as state_fill_of,
};

use super::{
    FrameParts, KitDisabled, Part, PartBounds, PartFrame, ThemeSource, faded, finite, length, over,
    part_bounds,
};
use crate::{FrameLine, Mapped, Unmapped, hsla, radius, stated, text_color, text_color_of};

mod marks;

/// The space between the track and the label where the theme states no
/// `switch.label_gap`: gpui-component's own, `gap_2` (switch.rs:273).
pub(super) const LABEL_GAP: gpui::Rems = rems(0.5);

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// What a switch paints, per state, from `SwitchWidget`: gpui-component's own has
/// its track's and thumb's sizes in pixels and halves a disabled track's alpha.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SwitchLook {
    /// `switch.track(NONE).min_size[0]`.
    pub track_width: Pixels,
    /// `switch.track(NONE).min_size[1]`.
    pub track_height: Pixels,
    /// `switch.track(NONE).corners`.
    pub track_radius: Pixels,
    /// `switch.thumb(CHECKED).min_size[0]`; off, `switch.thumb(NONE)`'s where
    /// the theme states one.
    pub thumb: Pixels,
    /// The thumb's inset from the track's top: `0.5 × (track_height −
    /// thumb_diameter)`, the centred thumb the two numbers describe (negative
    /// where the thumb overhangs its track).
    pub inset: Pixels,
    /// The thumb's inset from either end of the track: [`inset`](Self::inset),
    /// or 0 where the thumb overhangs its track, which it then meets flush,
    /// as qqc2-desktop-style's handle does (docs/platform-facts.md §2.21).
    pub end_inset: Pixels,
    /// The track's colour in this state; of a fill with linear gradients what
    /// lies under them, transparent for gradients alone, which the widget
    /// paints over it. So is `thumb_color`.
    pub track: Hsla,
    /// The track's colour under the pointer, where the control is enabled.
    pub hover_track: Option<Hsla>,
    /// The track's outline, drawn inside it: `switch.track`'s stroke colour at
    /// the switch's state (`CHECKED` where checked, `DISABLED` where disabled)
    /// where the theme states it; `None` where the theme states no colour
    /// or no `switch.track(NONE).stroke.width` (docs/platform-facts.md §2.21);
    /// of sides in colours of their own, that of the round ends
    /// (`track_border_colors`).
    pub track_border: Option<Hsla>,
    /// The track's outline's colour on each side, top, right, bottom, left,
    /// where the sides differ in it; `None` where `track_border` is every
    /// side's.
    pub track_border_colors: Option<[Hsla; 4]>,
    /// The track outline's width: `switch.track(NONE).stroke.width`, 0 where
    /// [`track_border`](Self::track_border) is `None`; the widest side's
    /// where the theme states the line on some sides only.
    pub track_border_width: Pixels,
    /// The track outline's width on each side, top, right, bottom, left,
    /// where the theme states it per side and the sides differ; `None` where
    /// `track_border_width` is every side's.
    pub track_border_sides: Option<[Pixels; 4]>,
    /// The thumb's colour: `switch.thumb(CHECKED).fill`, off
    /// `switch.thumb(NONE).fill`, disabled `switch.thumb(DISABLED)`'s and
    /// `(DISABLED|CHECKED)`'s.
    pub thumb_color: Hsla,
    /// The thumb's outline, drawn inside it: `switch.thumb`'s stroke colour at
    /// the switch's state; `None` where the theme states no colour or no
    /// `switch.thumb(NONE).stroke.width`; of sides in colours of their own,
    /// one that two opposite sides share (`thumb_border_colors`).
    pub thumb_border: Option<Hsla>,
    /// The thumb's outline's colour on each side, as
    /// [`track_border_colors`](Self::track_border_colors).
    pub thumb_border_colors: Option<[Hsla; 4]>,
    /// The thumb outline's width: `switch.thumb(NONE).stroke.width`, 0 where
    /// [`thumb_border`](Self::thumb_border) is `None`; the widest side's
    /// where the theme states the line on some sides only.
    pub thumb_border_width: Pixels,
    /// The thumb outline's width on each side, top, right, bottom, left,
    /// where the theme states it per side and the sides differ; `None` where
    /// `thumb_border_width` is every side's.
    pub thumb_border_sides: Option<[Pixels; 4]>,
    /// The label's colour: `switch.label`'s at the switch's state, else the
    /// window's text, `colors.window.foreground`; where no rule states a
    /// disabled one, the enabled one dimmed once, as gpui-component letters it
    /// ([`SwitchLook::label_home`]).
    pub label: Hsla,
    /// The space between the track and the label: `switch.label_gap` where
    /// a 0.8.0 theme states it; `None`, gpui-component's own `gap_2`
    /// (gpui-component 0.10.0 switch.rs, `Switch::render`), where the theme
    /// states none (`SwitchWidget::label_gap` is `None`).
    pub label_gap: Option<Pixels>,
    /// The whole control's opacity: `switch.disabled_opacity` when disabled,
    /// on top of the disabled colours (docs/platform-facts.md §2.1.6), else 1.
    pub opacity: f32,
    /// What the look made of `track`, for the gradients over it.
    track_layers: LayerFade,
    /// What the look made of `thumb_color`, for the gradients over it.
    thumb_layers: LayerFade,
}

impl SwitchLook {
    /// The look of a switch of a 0.8.0 theme, `checked` or not, `disabled` or
    /// not, each field read at its home: the track and the thumb at the
    /// switch's state (`switch.track` and `switch.thumb` at `CHECKED` where
    /// checked and `DISABLED` where disabled; where no rule states the track's
    /// for `DISABLED`, the enabled switch dimmed once, as gpui-component's),
    /// the hovered track's fill where a rule states it, the track's and the
    /// thumb's strokes (the colour at the state, the width at rest; no stroke
    /// is no outline), the track's minimum size and corners, the thumb's
    /// minimum width at the checked state, the label's colour
    /// (`label_home`), `switch.label_gap` and `switch.disabled_opacity`.
    ///
    /// A checked track's hover is read at `HOVER|CHECKED` where a rule states
    /// the hovered track's fill, as 0.8.0 spec §2's two queries say (`from_state`:
    /// `switch.track(HOVER)`, and the track at `HOVER|CHECKED` asking
    /// `HOVER`): the hovered track's whole fill (0.8.0 spec §6, step 2), drawn in
    /// place of the track's, one equal to it included; where no rule states
    /// one, the track without the pointer.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where the theme leaves one of them
    /// unstated, states it in a form gpui cannot draw, or gives a length that
    /// is not finite.
    pub fn of(r: &native_theme::ResolvedTheme, checked: bool, disabled: bool) -> Mapped<Self> {
        use native_theme::{PartStated, StyleQuery, WidgetState};
        // The home of a property at the switch's state, for `Unmapped`:
        // each spelt whole, so a claim can cite the line that names it.
        let at = |[none, on, off, off_on]: [&'static str; 4]| match (checked, disabled) {
            (false, false) => none,
            (true, false) => on,
            (false, true) => off,
            (true, true) => off_on,
        };
        let at_rest = |none: &'static str, on: &'static str| if checked { on } else { none };
        let s = &r.switch;
        let rest = if checked {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        };
        let state = if disabled {
            rest | WidgetState::DISABLED
        } else {
            rest
        };
        let base = fill(
            &s.track(rest),
            at_rest("switch.track(NONE).fill", "switch.track(CHECKED).fill"),
        )?;
        let hover = if checked {
            let on = StyleQuery::new(WidgetState::HOVER | rest).asking(WidgetState::HOVER);
            if [WidgetState::HOVER.into(), on]
                .into_iter()
                .any(|query| s.track(query).from_state.contains(PartStated::FILL))
            {
                Some(fill(&s.track(on), "switch.track(HOVER|CHECKED).fill")?)
            } else {
                None
            }
        } else {
            state_fill_of(&s.track(WidgetState::HOVER), "switch.track(HOVER).fill")?
        };
        let track = s.track(WidgetState::NONE);
        let thumb = s.thumb(rest);
        marks::of(r, state, |own| own)?;
        let (label, _) = label(r, checked, disabled)?;
        let label_gap = s
            .label_gap
            .map(|gap| length(gap).ok_or(Unmapped("switch.label_gap")))
            .transpose()?;
        finite(
            Self::from_reads(
                &SwitchReads {
                    base,
                    track: fill(
                        &s.track(state),
                        at([
                            "switch.track(NONE).fill",
                            "switch.track(CHECKED).fill",
                            "switch.track(DISABLED).fill",
                            "switch.track(DISABLED|CHECKED).fill",
                        ]),
                    )?,
                    layers: [LayerFade::NONE; 2],
                    hover,
                    thumb: fill(
                        &s.thumb(state),
                        at([
                            "switch.thumb(NONE).fill",
                            "switch.thumb(CHECKED).fill",
                            "switch.thumb(DISABLED).fill",
                            "switch.thumb(DISABLED|CHECKED).fill",
                        ]),
                    )?,
                    track_border: outline(
                        &s.track(state),
                        at([
                            "switch.track(NONE).stroke.color",
                            "switch.track(CHECKED).stroke.color",
                            "switch.track(DISABLED).stroke.color",
                            "switch.track(DISABLED|CHECKED).stroke.color",
                        ]),
                    )?,
                    track_border_width: outline_width(&track, "switch.track(NONE).stroke.width")?,
                    thumb_border: outline(
                        &s.thumb(state),
                        at([
                            "switch.thumb(NONE).stroke.color",
                            "switch.thumb(CHECKED).stroke.color",
                            "switch.thumb(DISABLED).stroke.color",
                            "switch.thumb(DISABLED|CHECKED).stroke.color",
                        ]),
                    )?,
                    thumb_border_width: outline_width(
                        &s.thumb(WidgetState::NONE),
                        "switch.thumb(NONE).stroke.width",
                    )?,
                    label,
                    label_gap,
                    track_width: track.min_size[0],
                    track_height: track.min_size[1],
                    track_radius: radius(&track, "switch.track(NONE).corners")?,
                    thumb_diameter: thumb.min_size[0],
                    disabled_opacity: s.disabled_opacity,
                }
                .dimmed(r, checked, disabled),
                disabled,
            ),
            "switch.track(NONE).min_size",
        )
    }

    fn from_reads(s: &SwitchReads, disabled: bool) -> Option<Self> {
        let hover_track = (!disabled).then(|| s.hover.unwrap_or(s.base));
        let outline = |line: Option<FrameLine>, widths: Option<[f32; 4]>| match line.zip(widths) {
            Some((line, widths)) => {
                super::line_widths(widths).map(|(width, sides)| (Some(line), width, sides))
            }
            None => Some((None, px(0.), None)),
        };
        let (track_line, track_border_width, track_border_sides) =
            outline(s.track_border, s.track_border_width)?;
        let (thumb_line, thumb_border_width, thumb_border_sides) =
            outline(s.thumb_border, s.thumb_border_width)?;
        let [upstream_width, upstream_height] = UPSTREAM_TRACK;
        let track_height = length(s.track_height.unwrap_or(upstream_height))?;
        let thumb = length(s.thumb_diameter.unwrap_or(UPSTREAM_THUMB))?;
        let [track_layers, thumb_layers] = s.layers;
        Some(Self {
            track_width: length(s.track_width.unwrap_or(upstream_width))?,
            track_height,
            track_radius: length(s.track_radius)?,
            thumb,
            inset: px((f32::from(track_height) - f32::from(thumb)) / 2.),
            end_inset: px(((f32::from(track_height) - f32::from(thumb)) / 2.).max(0.)),
            track: s.track,
            hover_track,
            track_border: track_line.map(|line| line.color),
            track_border_colors: track_line.and_then(|line| line.colors),
            track_border_width,
            track_border_sides,
            thumb_color: s.thumb,
            thumb_border: thumb_line.map(|line| line.color),
            thumb_border_colors: thumb_line.and_then(|line| line.colors),
            thumb_border_width,
            thumb_border_sides,
            label: s.label,
            label_gap: s.label_gap,
            opacity: super::disabled_opacity_of(disabled, s.disabled_opacity),
            track_layers,
            thumb_layers,
        })
    }

    /// This look faded as one control over `ground`, the colour it is drawn
    /// on: where [`opacity`](Self::opacity) is below 1, the track composited
    /// over `ground`, the thumb and both outlines over the track and the
    /// label over `ground`,
    /// each faded by it over `ground`, the opacity then 1. As libadwaita
    /// fades a disabled switch, `filter: Opacity(..)` on the whole widget
    /// (docs/platform-facts.md §2.1.6), so the thumb keeps its colour on the
    /// track and the pair fades over the page, where fading each part on its
    /// own would fade the thumb over the faded track.
    #[must_use]
    pub fn faded_over(self, ground: Hsla) -> Self {
        if self.opacity >= 1. {
            return self;
        }
        let a = self.opacity;
        let track = over(ground, self.track);
        let edge = |edge: Hsla| faded(ground, track, edge, a);
        let sides = |sides: [Hsla; 4]| sides.map(edge);
        Self {
            track: faded(ground, ground, self.track, a),
            track_border: self.track_border.map(edge),
            track_border_colors: self.track_border_colors.map(sides),
            thumb_color: faded(ground, track, self.thumb_color, a),
            thumb_border: self.thumb_border.map(edge),
            thumb_border_colors: self.thumb_border_colors.map(sides),
            label: faded(ground, ground, self.label, a),
            opacity: 1.,
            track_layers: self.track_layers.over(ground, a),
            thumb_layers: self.thumb_layers.over(ground, a),
            ..self
        }
    }

    /// The thumb's start edge, from the track's start edge (the left, or the
    /// right in a right-to-left layout), at rest `checked` or not.
    #[must_use]
    pub fn thumb_left(&self, checked: bool) -> Pixels {
        if checked {
            px(f32::from(self.track_width) - f32::from(self.end_inset) - f32::from(self.thumb))
        } else {
            self.end_inset
        }
    }

    /// The home [`SwitchLook::of`] reads the label's colour at, for a
    /// switch of a 0.8.0 theme `checked` or not, `disabled` or not:
    /// `switch.label(<state>).color` where the theme states it (enabled, at
    /// rest or by a rule; disabled, where a rule states it for `DISABLED`,
    /// as the query with that flag alone says, 0.8.0 spec §2); else
    /// gpui-component's own label colour (0.8.0 spec §10, rule 0), the window's
    /// text its switch inherits, `foreground`, which [`crate::apply`]
    /// fills from `colors.window.foreground`; disabled where no rule states
    /// it, the enabled label's home, whose colour is then dimmed once.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where the colour falls to gpui-component's own and the
    /// theme states no colour at that home.
    pub fn label_home(
        r: &native_theme::ResolvedTheme,
        checked: bool,
        disabled: bool,
    ) -> Mapped<SwitchLabelHome> {
        label(r, checked, disabled).map(|(_, home)| home)
    }
}

/// Where a switch of a 0.8.0 theme takes its label's colour
/// ([`SwitchLook::label_home`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SwitchLabelHome {
    /// `switch.label(NONE).color`.
    Rest,
    /// `switch.label(CHECKED).color`.
    Checked,
    /// `switch.label(DISABLED).color`.
    Disabled,
    /// `switch.label(DISABLED|CHECKED).color`.
    DisabledChecked,
    /// gpui-component's own, `foreground`, from `colors.window.foreground`.
    WindowForeground,
}

impl SwitchLabelHome {
    /// The home, spelt whole.
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Self::Rest => "switch.label(NONE).color",
            Self::Checked => "switch.label(CHECKED).color",
            Self::Disabled => "switch.label(DISABLED).color",
            Self::DisabledChecked => "switch.label(DISABLED|CHECKED).color",
            Self::WindowForeground => "colors.window.foreground",
        }
    }

    /// Whether it is the home of a colour a rule states for `DISABLED`.
    #[must_use]
    pub fn is_disabled(self) -> bool {
        matches!(self, Self::Disabled | Self::DisabledChecked)
    }
}

/// The label's colour of a switch of a 0.8.0 theme and its home
/// ([`SwitchLook::label_home`]). Disabled, a rule stated for
/// `DISABLED` is asked by 0.8.0 spec §2's two queries, as
/// [`CheckboxLook::sized`](super::CheckboxLook::sized) asks the
/// disabled fill: with that flag alone and at the switch's state asking it;
/// a colour stated for `CHECKED` alone is not a disabled colour, and is
/// dimmed as gpui-component dims the label ([`KitDisabled`]).
fn label(
    r: &native_theme::ResolvedTheme,
    checked: bool,
    disabled: bool,
) -> Mapped<(Hsla, SwitchLabelHome)> {
    use native_theme::{StyleQuery, WidgetState};
    let shown = if checked {
        WidgetState::CHECKED
    } else {
        WidgetState::NONE
    };
    let home = label_home(
        &r.switch.label(shown),
        [
            &r.switch.label(WidgetState::DISABLED),
            &r.switch.label(
                StyleQuery::new(WidgetState::DISABLED | shown).asking(WidgetState::DISABLED),
            ),
        ],
        checked,
        disabled,
    );
    let colour = label_colour(r, home)?;
    let colour = if disabled && !home.is_disabled() {
        KitDisabled::of(r, r.switch.disabled_opacity).part(colour)
    } else {
        colour
    };
    Ok((colour, home))
}

/// The colour at a switch label's `home` ([`label`]): the switch's own
/// label at the home's state, or the window's text gpui-component's own
/// colour is filled from.
fn label_colour(r: &native_theme::ResolvedTheme, home: SwitchLabelHome) -> Mapped<Hsla> {
    use native_theme::WidgetState;
    let state = match home {
        SwitchLabelHome::WindowForeground => {
            return Ok(hsla(stated(
                r.colors.window.foreground,
                "colors.window.foreground",
            )?));
        }
        SwitchLabelHome::Rest => WidgetState::NONE,
        SwitchLabelHome::Checked => WidgetState::CHECKED,
        SwitchLabelHome::Disabled => WidgetState::DISABLED,
        SwitchLabelHome::DisabledChecked => WidgetState::DISABLED | WidgetState::CHECKED,
    };
    text_color(&r.switch.label(state), home.path())
}

/// The home of a switch's label colour ([`label`]) from the label the
/// theme gives the switch as shown (`shown`, at `CHECKED` where `checked`,
/// else at rest) and for `DISABLED` by 0.8.0 spec §2's two queries (`asked`: at
/// `DISABLED` alone, and at the disabled switch's state asking it):
/// disabled, the rule's colour where one for `DISABLED` states it; else the
/// stated colour, else gpui-component's `foreground`.
fn label_home(
    shown: &native_theme::TextStyle,
    asked: [&native_theme::TextStyle; 2],
    checked: bool,
    disabled: bool,
) -> SwitchLabelHome {
    use native_theme::TextStated;
    let ruled = asked
        .iter()
        .any(|label| label.from_state.contains(TextStated::COLOR));
    match (disabled && ruled, text_color_of(shown).is_some(), checked) {
        (true, _, false) => SwitchLabelHome::Disabled,
        (true, _, true) => SwitchLabelHome::DisabledChecked,
        (false, true, false) => SwitchLabelHome::Rest,
        (false, true, true) => SwitchLabelHome::Checked,
        (false, false, _) => SwitchLabelHome::WindowForeground,
    }
}

/// Whether a rule states `bit` of a switch's `part` for `DISABLED`, by 0.8.0
/// spec §2's two queries: at `DISABLED` alone, and at the disabled switch's
/// state asking it, `rest` its enabled one.
fn states_disabled(
    part: impl Fn(native_theme::StyleQuery) -> native_theme::PartStyle,
    rest: native_theme::WidgetState,
    bit: native_theme::PartStated,
) -> bool {
    use native_theme::{StyleQuery, WidgetState};
    [
        WidgetState::DISABLED.into(),
        StyleQuery::new(WidgetState::DISABLED | rest).asking(WidgetState::DISABLED),
    ]
    .into_iter()
    .any(|query| part(query).from_state.contains(bit))
}

/// Whether the disabled switch `s`, `checked` or not, is gpui-component's
/// own: no rule states its track's fill for `DISABLED`. Its thumb and its
/// outlines are then gpui-component's too, where no rule states them.
fn kit_disabled(s: &native_theme::SwitchWidget, checked: bool) -> bool {
    use native_theme::{PartStated, WidgetState};
    let rest = if checked {
        WidgetState::CHECKED
    } else {
        WidgetState::NONE
    };
    !states_disabled(|query| s.track(query), rest, PartStated::FILL)
}

/// The font a switch of a 0.8.0 theme letters its label in, each property
/// where `switch.label(NONE)` states it, else gpui-component's own (spec
/// §10, rule 0): its switch's label sets no family, weight or slant, so
/// the window's stand, and is `input_text_size(Size::Medium)`, `text_sm`
/// (gpui-component 0.10.0 switch.rs, `Switch::render`). One line tall, as
/// the theme-drawn checkbox's label: the line `switch.label(NONE)` states,
/// else `typography.line_height_multiplier` times its size.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SwitchLabelFont {
    /// `switch.label(NONE).family`, where stated.
    pub family: Option<SharedString>,
    /// `switch.label(NONE).size_px`, where stated; `None`, `text_sm`.
    pub size: Option<Pixels>,
    /// `switch.label(NONE).weight`, where stated.
    pub weight: Option<gpui::FontWeight>,
    /// `switch.label(NONE).style`, where stated.
    pub style: Option<gpui::FontStyle>,
    /// `typography.line_height_multiplier`, a multiple of the size, where
    /// the label states no line of its own.
    pub line_height: f32,
    /// `switch.label(NONE).line_height` in logical pixels, where stated.
    pub line: Option<Pixels>,
    /// `switch.label(NONE).line_gap` in logical pixels, where stated and
    /// not 0: what stands between two lines of the label.
    pub line_gap: Option<Pixels>,
}

impl SwitchLabelFont {
    /// The label's font of a switch of a 0.8.0 theme.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where the theme states a size that is not finite or not
    /// positive, or a slant gpui has no form for.
    pub fn of(r: &native_theme::ResolvedTheme) -> Mapped<Self> {
        use native_theme::WidgetState;
        Self::from_text(
            &r.switch.label(WidgetState::NONE),
            r.typography.line_height_multiplier,
        )
    }

    /// The font of the switch label `text` at rest, `line_height` a multiple
    /// of its size ([`of`](Self::of)).
    fn from_text(text: &native_theme::TextStyle, line_height: f32) -> Mapped<Self> {
        use native_theme::TextStated;
        let has = |bit: TextStated| text.stated.contains(bit);
        let size = if has(TextStated::SIZE_PX) {
            Some(
                length(text.size_px)
                    .filter(|size| *size > px(0.))
                    .ok_or(Unmapped("switch.label(NONE).size_px"))?,
            )
        } else {
            None
        };
        let style = if has(TextStated::STYLE) {
            Some(stated(
                crate::font_style(text.style),
                "switch.label(NONE).style",
            )?)
        } else {
            None
        };
        Ok(Self {
            family: has(TextStated::FAMILY).then(|| crate::font_family(&text.family)),
            size,
            weight: has(TextStated::WEIGHT).then(|| gpui::FontWeight(f32::from(text.weight))),
            style,
            line_height,
            line: crate::stated_line(text).map(px),
            line_gap: super::paragraph::line_gap(text),
        })
    }

    /// The text of a label in this font, one line tall.
    fn text(&self) -> gpui::Div {
        let text = match self.line {
            Some(line) => div().line_height(line),
            None => div().line_height(gpui::relative(self.line_height)),
        };
        let mut text = match self.size {
            Some(size) => text.text_size(size),
            None => text.text_sm(),
        };
        if let Some(family) = &self.family {
            text = text.font_family(family.clone());
        }
        if let Some(weight) = self.weight {
            text = text.font_weight(weight);
        }
        if let Some(style) = self.style {
            text.text_style().font_style = Some(style);
        }
        text
    }
}

/// The values [`SwitchLook::of`] builds the look from: the track at rest
/// in the checked state and at the switch's state, its hovered fill, the thumb
/// at the switch's state, the outlines' colours and widths (an outline where
/// both are stated), the label's colour and the sizes.
struct SwitchReads {
    base: Hsla,
    track: Hsla,
    /// What was made of the track's fill and of the thumb's, for the
    /// gradients over them.
    layers: [LayerFade; 2],
    hover: Option<Hsla>,
    thumb: Hsla,
    track_border: Option<FrameLine>,
    track_border_width: Option<[f32; 4]>,
    thumb_border: Option<FrameLine>,
    thumb_border_width: Option<[f32; 4]>,
    label: Hsla,
    label_gap: Option<Pixels>,
    /// `None` where the theme states none: gpui-component's own,
    /// [`UPSTREAM_TRACK`].
    track_width: Option<f32>,
    track_height: Option<f32>,
    track_radius: f32,
    /// `None` where the theme states none: gpui-component's own,
    /// [`UPSTREAM_THUMB`].
    thumb_diameter: Option<f32>,
    disabled_opacity: Option<f32>,
}

impl SwitchReads {
    /// These values of the switch of `r`, `checked` and `disabled` or not:
    /// disabled with no rule for its track ([`kit_disabled`]),
    /// gpui-component's own disabled switch, the enabled one at half strength
    /// or as `switch.disabled_opacity` is to fade it ([`KitDisabled`]), but
    /// for a part a rule states for `DISABLED`.
    fn dimmed(self, r: &native_theme::ResolvedTheme, checked: bool, disabled: bool) -> Self {
        use native_theme::{PartStated, WidgetState};
        let s = &r.switch;
        if !disabled || !kit_disabled(s, checked) {
            return self;
        }
        let rest = if checked {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        };
        let kit = KitDisabled::of(r, s.disabled_opacity);
        let thumb_states = |bit| states_disabled(|query| s.thumb(query), rest, bit);
        let track_lined = states_disabled(|query| s.track(query), rest, PartStated::STROKE);
        let line = |stated: bool, under, line: Option<FrameLine>| {
            line.map(|line| {
                if stated {
                    line
                } else {
                    line.toned(|colour| kit.line(under, colour))
                }
            })
        };
        let (thumb, thumb_layers) = if thumb_states(PartStated::FILL) {
            (self.thumb, LayerFade::NONE)
        } else {
            (kit.on_fill(self.base, self.thumb), kit.layers_on_fill())
        };
        Self {
            track: kit.part(self.base),
            thumb,
            layers: [kit.layers(), thumb_layers],
            track_border: line(track_lined, self.base, self.track_border),
            thumb_border: line(
                thumb_states(PartStated::STROKE),
                self.thumb,
                self.thumb_border,
            ),
            ..self
        }
    }
}

/// gpui-component's own track, width and height, at its default
/// `Size::Medium` (gpui-component 1.0.0 switch.rs:209), where the theme
/// states none.
const UPSTREAM_TRACK: [f32; 2] = [36., 20.];

/// gpui-component's own thumb at its default `Size::Medium`
/// (gpui-component 1.0.0 switch.rs:214), where the theme states none.
const UPSTREAM_THUMB: f32 = 16.;

/// A part's line as [`crate::frame_line`] reads it; `None` where it has none
/// or the theme states none (no outline, as gpui-component's switch draws
/// none).
fn outline(part: &native_theme::PartStyle, home: &'static str) -> Mapped<Option<FrameLine>> {
    use native_theme::{PartStated, Stroke};
    if !part.stated.contains(PartStated::STROKE) || matches!(part.stroke.prevailing(), Stroke::None)
    {
        return Ok(None);
    }
    crate::frame_line(part, home).map(Some)
}

/// The width of a part's line on each side, top, right, bottom, left
/// ([`outline`]).
fn outline_width(part: &native_theme::PartStyle, home: &'static str) -> Mapped<Option<[f32; 4]>> {
    Ok(outline(part, home)?.map(|line| line.widths))
}

/// A switch whose track, thumb and states are `SwitchWidget`'s,
/// where gpui-component's are its own ([`SwitchLook`]),
/// on gpui-base's headless `Switch`: a click and Space, on its release,
/// toggle it, Enter goes on to the dialog as on the platform, a disabled one
/// is inert, and it reports itself as a switch with its toggled state. The
/// thumb slides over `switch.thumb`'s `transition` at the state it goes to
/// (kde-more.md K54), at once where its curve cannot be drawn, and where the
/// theme states none on gpui-component's spring (switch.rs:240-254); the
/// track goes from colour to colour over `switch.track`'s, at the state it
/// goes to.
/// The track's and the thumb's lines are also those the theme states with the
/// pointer on the row and with the keyboard's focus (kde.md D39).
/// While focused, the track draws the theme's focus ring
/// (`focus_ring.stroke`'s colour and width and `focus_ring.offset`,
/// as the other theme-drawn controls draw it): for a focus that followed a
/// key press where the theme says keyboard only or states no trigger, on any
/// focus where it says always; where gpui-component's switch draws its own
/// (switch.rs:315-317).
///
/// It is laid out from the start edge of the layout direction
/// (`LayoutDirection::global`), the right in a right-to-left layout, as
/// gpui-component's switch is (gpui-component 0.10.0 switch.rs, `label_side`
/// and `inset_s`): the label after the track, and the thumb off at the
/// track's start end and on at its far end. A 0.8.0 theme places the label
/// before the track where `switch.label_side` says leading, and at the far
/// end of a row laid out wider than its content where
/// `switch.label_gap_stretches` says so. Where `switch.show_state_glyphs`
/// asks for them, `switch.on_mark` and `switch.off_mark` lie on the track
/// under the thumb, each at its stated distance from its end of the track,
/// mirrored with it. Where the theme states a focus for `switch.container`
/// the ring goes round the track, the gap and the label as one box, and none
/// round the track.
///
/// Where the theme states `button.interaction` `GtkButton`, Space and Enter
/// change it at their press and a press of the pointer gives it no focus
/// (gnome-rows.md GN-89.25, GN-89.26). Under `WinUiButton` Space holds it
/// down, drawn pressed, and changes it at its release, another key between
/// the two lifts it, and Enter does nothing. Under `NsButton` a press gives
/// it no focus. Where `button.takes_tab` is false Tab passes it by.
///
/// Controlled: [`Switch::on_change`] receives the requested value. Its
/// `Styled` style refines the row, after the widget's own: the row's layout,
/// box and spacing; the track and the label set their own colours and text.
/// Without a native theme it renders gpui-component's `Switch`.
pub struct Switch {
    id: ElementId,
    label: Option<SharedString>,
    checked: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    observer: Option<PartBounds>,
    backdrop: Option<Hsla>,
    accessibility_label: Option<SharedString>,
    tab_stop: bool,
    tab_index: isize,
    focus_ring: bool,
    style: StyleRefinement,
}

impl Switch {
    /// A new switch, off: a tab stop at index 0, as gpui-base's
    /// (switch.rs:256-257), that draws the focus ring, as gpui-component's
    /// (switch.rs:58).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            checked: false,
            disabled: false,
            on_change: None,
            observer: None,
            backdrop: None,
            accessibility_label: None,
            tab_stop: true,
            tab_index: 0,
            focus_ring: true,
            style: StyleRefinement::default(),
        }
    }

    /// The name a screen reader announces, where it is not the label drawn
    /// beside the track or no label is drawn; the drawn label stays as it
    /// is.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Whether Tab stops on it; `true` by default.
    #[must_use]
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Its place in its tab group's Tab order; `0` by default.
    #[must_use]
    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.tab_index = tab_index;
        self
    }

    /// Whether the track draws the focus ring while focused; `true` by
    /// default, as gpui-component's `FocusableExt::focus_ring`.
    #[must_use]
    pub fn focus_ring(mut self, focus_ring: bool) -> Self {
        self.focus_ring = focus_ring;
        self
    }

    /// The colour under the switch, which a disabled one is faded over as
    /// one control ([`SwitchLook::faded_over`]); the window's,
    /// `colors.window.background`, where not given.
    #[must_use]
    pub fn backdrop(mut self, backdrop: Hsla) -> Self {
        self.backdrop = Some(backdrop);
        self
    }

    /// Hands `observer` the bounds of the track, the thumb and the label as
    /// a frame lays them out ([`PartBounds`]).
    #[must_use]
    pub fn on_part_bounds(mut self, observer: PartBounds) -> Self {
        self.observer = Some(observer);
        self
    }

    /// The label drawn beside the track, and the name a screen reader
    /// announces where [`Switch::accessibility_label`] gives none.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Whether it is on.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Whether it is disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the requested value on activation.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    fn fallback(self) -> AnyElement {
        gpui_component::switch::Switch::new(self.id)
            .when_some(self.label, |switch, label| switch.label(label))
            .when_some(self.accessibility_label, |switch, label| {
                switch.accessibility_label(label)
            })
            .checked(self.checked)
            .disabled(self.disabled)
            .tab_stop(self.tab_stop)
            .tab_index(self.tab_index)
            .focus_ring(self.focus_ring)
            .refine_style(&self.style)
            .when_some(self.on_change, |switch, on_change| {
                switch.on_click(move |checked, window, cx| on_change(checked, window, cx))
            })
            .into_any_element()
    }
}

impl Styled for Switch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Switch {
    /// The theme-drawn row on gpui-base's switch, or the switch back where
    /// gpui-component's switch is drawn instead.
    pub(super) fn row(self, window: &mut Window, cx: &mut App) -> Result<BaseSwitch, Box<Self>> {
        let (checked, disabled) = (self.checked, self.disabled);
        let Some(theme) = ThemeSource::of(cx) else {
            return Err(Box::new(self));
        };
        let looks = theme.look(|r| SwitchLook::of(r, checked, disabled));
        let ground = self.backdrop.or_else(|| theme.background());
        let ThemeSource::Next(r) = theme;
        // One line of the label's font, the line box the model states,
        // centred on the track -- where gpui-component makes the line box the
        // track's height (switch.rs:349): `switch.label(NONE)`'s
        // ([`SwitchLabelFont`]).
        let text = SwitchLabelFont::of(r)
            .ok()
            .map(|font| (font.text(), font.line_gap));
        // Where the theme places the label (0.8.0 spec §5, the switch's
        // label): before the track where `switch.label_side` says leading,
        // else after it, gpui-component's own side (gpui-component 0.10.0
        // switch.rs, `label_side`, `Side::Right`); at the two ends of a row
        // laid out wider than its content where `switch.label_gap_stretches`
        // says so, else together at the gap, as gpui-component keeps them.
        let leading = r.switch.label_side == Some(native_theme::LabelSide::Leading);
        let stretches = r.switch.label_gap_stretches == Some(true);
        let (Some(look), Some(ground), Some((text, line_gap))) = (looks, ground, text) else {
            return Err(Box::new(self));
        };
        let fades = look.opacity < 1. || (disabled && kit_disabled(&r.switch, checked));
        let marks = state_marks(r, &look, ground, checked, disabled);
        let look = look.faded_over(ground);
        let observer = self.observer.as_ref();
        // The thumb slides over `switch.thumb`'s transition at the state it
        // goes to (K54), at once where its curve cannot be drawn, as the
        // check box's mark; where none is stated, on gpui-component's spring.
        let at = super::checked_disabled(checked, disabled);
        let thumb = r.switch.thumb(at);
        let motion = thumb
            .transition
            .map(|_| super::frame::Motion::of_part(&thumb).flatten());
        let thumb_left = match motion {
            Some(motion) => gpui_base::transition(
                (self.id.clone(), "thumb-slide"),
                look.thumb_left(checked),
                super::frame::Motion::policy(motion),
                window,
                cx,
            ),
            None => spring(
                (self.id.clone(), "thumb"),
                look.thumb_left(checked),
                cx.theme().motion_tokens().spring_move,
                window,
                cx,
            ),
        };
        // The switch's own focus handle, handed to the base switch as its one
        // tab stop (gpui-base switch.rs, `Switch::track_focus`), so the track
        // knows when to draw the ring -- the `Checkbox` pattern.
        let focus_handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let seen = super::focus_seen(
            (self.id.clone(), "focus-visible"),
            focus_handle.is_focused(window),
            window,
            cx,
        );
        let at = super::checked_disabled(checked, disabled);
        let rung = seen.filter(|_| !self.disabled && self.focus_ring);
        let [ring, whole_ring] = switch_rings(&self.id, at, rung, window, cx);
        // Held down by Space until its release under WinUI 3's buttons.
        let holder = Holder::of(false, cx)
            .filter(|holder| !disabled && matches!(holder, Holder::WinUi { .. }));
        let (hold, held) = super::button::space_hold(
            (self.id.clone(), "space"),
            focus_handle.is_focused(window),
            holder.is_some(),
            window,
            cx,
        );
        // The whole row is the control the pointer hovers.
        let pointer = FramePointer::default();
        let pressed = if held {
            native_theme::WidgetState::PRESSED
        } else {
            native_theme::WidgetState::NONE
        };
        let state = at | pressed | seen.map_or(native_theme::WidgetState::NONE, super::focus_state);
        let slides = (thumb_left != look.thumb_left(checked)).then_some((disabled, ground));
        let frames = ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| {
            Frames::of(r, &look, state, fades, &pointer, slides).ok()
        });
        let Some(frames) = frames else {
            return Err(Box::new(self));
        };
        let track = self.track(&look, (frames, marks), ring, thumb_left, window, cx);
        let space_alone = super::button::qbutton(cx) || super::button::winui_button(cx);
        // GNOME's keys act at their press, and its press takes no focus
        // (gnome-rows.md GN-89.25, GN-89.26), nor does AppKit's.
        let gtk = !disabled && super::button::gtk_button(cx);
        let by_tab = gtk || super::button::no_press_focus(cx);
        let by_key = self.on_change.clone().filter(|_| gtk);
        if gtk {
            super::keys::claim(cx);
        }
        Ok(BaseSwitch::new(self.id)
            .checked(checked)
            .disabled(self.disabled)
            .track_focus(&focus_handle)
            .tab_stop(self.tab_stop && super::interaction::takes_tab(cx))
            .tab_index(self.tab_index)
            .map(|switch| super::checkbox::space_only(switch, space_alone))
            .when_some(holder, |switch, holder| {
                super::button::held_row(switch, holder, &hold, &focus_handle)
            })
            .when_some(by_key, |switch, on_change| {
                super::button::acts_at_press(
                    switch.key_context(super::keys::LINK),
                    &focus_handle,
                    move |_, window, cx| on_change(&!checked, window, cx),
                )
            })
            .when(by_tab, |switch| {
                switch.on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            })
            .when_some(
                self.accessibility_label.or_else(|| self.label.clone()),
                |switch, label| switch.accessibility_label(label),
            )
            .when_some(self.on_change, |switch, on_change| {
                switch.on_change(move |next, _, window, cx| on_change(&next, window, cx))
            })
            .debug_selector(|| "native-switch-row".into())
            .relative()
            .child(super::frame::pointer_area(&pointer))
            .flex_row_dir(cx)
            .items_center()
            .map(|row| match look.label_gap {
                Some(gap) => row.gap(gap),
                None => row.gap(LABEL_GAP),
            })
            .when(stretches, |row| row.justify_between())
            .opacity(look.opacity)
            // The caller's style, refined onto the row after the widget's
            // own, as gpui-component refines its checkbox's (checkbox.rs:347);
            // its switch refines it onto a box round the row (switch.rs:257).
            .refine_style(&self.style)
            .map(|row| {
                let label = self.label.map(|label| {
                    text.text_color(look.label)
                        .debug_selector(|| "native-switch-label".into())
                        .child(super::paragraph::paragraph(label, line_gap))
                        .children(observer.map(|o| part_bounds(Part::Label, o, px(0.))))
                });
                if leading {
                    row.children(label).child(track)
                } else {
                    row.child(track).children(label)
                }
            })
            .when_some(whole_ring, |row, ring| ring.draw(row, window)))
    }
}

/// The marks of a switch of `r`, `checked` and `disabled` or not, on the
/// track of `look` before it is faded over `ground`, each faded as the thumb
/// is: as gpui-component's own disabled switch fades what stands on its fill
/// where that is drawn ([`kit_disabled`]), and by the theme's opacity.
fn state_marks(
    r: &native_theme::ResolvedTheme,
    look: &SwitchLook,
    ground: Hsla,
    checked: bool,
    disabled: bool,
) -> Vec<marks::StateMark> {
    let enabled = r.switch.track(super::checked_disabled(checked, false));
    let kit = (disabled && kit_disabled(&r.switch, checked))
        .then(|| KitDisabled::of(r, r.switch.disabled_opacity))
        .zip(crate::fill_color(&enabled));
    let (track, opacity) = (over(ground, look.track), look.opacity);
    let tone = |own: Hsla| {
        let own = kit.map_or(own, |(kit, under)| kit.on_fill(under, own));
        if opacity < 1. {
            faded(ground, track, own, opacity)
        } else {
            own
        }
    };
    marks::of(r, super::checked_disabled(checked, disabled), tone).unwrap_or_default()
}

/// The rings a switch under `id` draws at `at`, round its track and round its
/// content, the track, the gap and the label, `seen` how it has the focus
/// ([`super::focus_seen`]): round the content alone where the theme states a
/// focus for `switch.container`, else round the track, its own where the
/// theme states one and the theme's `focus_ring` where not.
fn switch_rings(
    id: &ElementId,
    at: native_theme::WidgetState,
    seen: Option<bool>,
    window: &mut Window,
    cx: &mut App,
) -> [Option<super::FocusRing>; 2] {
    use native_theme::{ResolvedTheme, WidgetState};
    let whole = move |r: &ResolvedTheme, focus: WidgetState| r.switch.container(focus | at);
    let rings = seen.and_then(|by_key| {
        let theme = ThemeSource::of(cx)?;
        let ThemeSource::Next(r) = theme;
        let own = super::OwnTrigger::KeyboardOnly;
        if !super::states_own_focus(r, by_key, whole) {
            let track = move |r: &ResolvedTheme, focus| r.switch.track(focus | at);
            return Some([
                theme.ring(by_key, own, track, super::RingHomes::SWITCH),
                None,
            ]);
        }
        let homes = super::RingHomes::SWITCH_CONTAINER;
        let ring = theme.ring(by_key, own, whole, homes);
        let content = whole(r, super::focus_state(by_key));
        Some([None, ring.map(|ring| ring.round(&content, &homes))])
    });
    let [track, whole] = rings.unwrap_or_default();
    type Ring = Option<super::FocusRing>;
    let fade = |key: &'static str, ring: Ring, window: &mut Window, cx: &mut App| {
        super::ring_fade::RingFade::of((id.clone(), key), window, cx).drawn(ring, window, cx)
    };
    [
        fade("focus-ring", track, window, cx),
        fade("container-focus-ring", whole, window, cx),
    ]
}

/// The track's and the thumb's boxes: the fill and the line of each as its
/// part states them, the fill ending under the line as the stroke's
/// alignment says.
pub(super) struct Frames {
    track: PartFrame,
    thumb: PartFrame,
    /// While the thumb slides: the checked track's fill, laid from the
    /// track's leading end to the thumb's far edge, and the track's line
    /// over it.
    slide: Option<(PartFrame, PartFrame)>,
}

impl Frames {
    /// The frames of a switch at `state`, filled as `look` says and, where
    /// it `fades`, by the theme's opacity or as gpui-component's own disabled
    /// switch ([`kit_disabled`]), lined so too; else in the lines the parts
    /// state, hovered with the pointer over `pointer`'s hitbox. The thumb is
    /// round, the track rounded as `look` says. The thumb's colours change at
    /// once: `switch.thumb`'s transition moves the thumb and nothing else
    /// (kde-more.md K190). The track's are mixed over `switch.track`'s
    /// transition of the state it goes to (macOS' by whether it is checked,
    /// a press at once: macos-rows.md MAC-60.39, MAC-60.40), and change at
    /// once where the theme states none, as gpui-component's (`switch.rs`,
    /// the track's colour by state). Where it states `switch.slide_fill`
    /// `BreezeTrack` they change at once too: while the thumb `slides` (with
    /// the switch's disabled flag and its ground) the track is filled as an
    /// unchecked one and the checked one's fill lies over it up to the
    /// thumb, the line the state's over both.
    fn of(
        r: &native_theme::ResolvedTheme,
        look: &SwitchLook,
        state: native_theme::WidgetState,
        fades: bool,
        pointer: &FramePointer,
        slides: Option<(bool, Hsla)>,
    ) -> Mapped<Self> {
        use native_theme::{Corners, PartStated, PartStyle, WidgetState};
        let parts = |part: &dyn Fn(WidgetState) -> PartStyle, radius: f32, mixes: bool| {
            FrameParts::pointed(state, |state| {
                let mut part = part(state);
                part.corners = Corners::uniform(radius);
                part.stated |= PartStated::CORNERS;
                part.transition = part.transition.filter(|_| mixes);
                part
            })
        };
        let breeze = r.switch.slide_fill == Some(native_theme::SlideFill::BreezeTrack);
        let track = f32::from(look.track_radius);
        let track = parts(&|s| r.switch.track(s), track, !breeze);
        let thumb = parts(&|s| r.switch.thumb(s), f32::from(look.thumb) / 2., false);
        let lined = |frame: PartFrame, line: Option<Hsla>, sides: Option<[Hsla; 4]>| match sides {
            _ if !fades => frame,
            Some(sides) => frame.lined_by_side(sides),
            None => match line {
                Some(line) => frame.lined(|_| line),
                None => frame,
            },
        };
        let frame = |id: &'static str,
                     parts: &FrameParts,
                     home: &'static str,
                     (fills, layers): ([Hsla; 3], LayerFade)|
         -> Mapped<PartFrame> {
            Ok(PartFrame::answering(id, parts, home)?
                .filled(fills, |own| layers.of(own))
                .sharing(pointer))
        };
        let thumb = frame(
            "thumb-frame",
            &thumb,
            "switch.thumb",
            (
                pointed_fills(
                    |s| r.switch.thumb(s),
                    state,
                    look.thumb_color,
                    None,
                    "switch.thumb",
                )?,
                look.thumb_layers,
            ),
        )?;
        let thumb = lined(thumb, look.thumb_border, look.thumb_border_colors);
        let Some((disabled, ground)) = slides.filter(|_| breeze) else {
            let fills = pointed_fills(
                |s| r.switch.track(s),
                state,
                look.track,
                look.hover_track,
                "switch.track",
            )?;
            let fills = (fills, look.track_layers);
            let track = frame("track-frame", &track, "switch.track", fills)?;
            return Ok(Self {
                track: lined(track, look.track_border, look.track_border_colors),
                thumb,
                slide: None,
            });
        };
        // The fill of the switch `checked` or not, ending under the line the
        // switch is shown with.
        let fill = |id: &'static str, checked: bool| -> Mapped<PartFrame> {
            let look = SwitchLook::of(r, checked, disabled)?.faded_over(ground);
            let fills = pointed_fills(
                |s| r.switch.track(s),
                super::checked_disabled(checked, disabled),
                look.track,
                look.hover_track,
                "switch.track",
            )?;
            let fills = (fills, look.track_layers);
            let filled = |s: WidgetState| {
                let off = s.difference(WidgetState::CHECKED);
                let own = r.switch.track(if checked {
                    off | WidgetState::CHECKED
                } else {
                    off
                });
                let mut part = r.switch.track(s);
                part.fill = own.fill;
                part.stated =
                    part.stated.difference(PartStated::FILL) | (own.stated & PartStated::FILL);
                part
            };
            let track = parts(&filled, f32::from(look.track_radius), false);
            Ok(frame(id, &track, "switch.track", fills)?.lined(|_| gpui::transparent_black()))
        };
        let line = PartFrame::answering("track-line", &track, "switch.track")?
            .line_only()
            .sharing(pointer);
        Ok(Self {
            track: fill("track-frame", false)?,
            thumb,
            slide: Some((
                fill("track-checked-fill", true)?,
                lined(line, look.track_border, look.track_border_colors),
            )),
        })
    }
}

/// The fills of a switch's part at `state`, under the pointer and pressed
/// there: `own` at rest, `hovered` under the pointer where the look read one,
/// else what the part states there, and pressed what it states at HOVER and
/// PRESSED, as `FrameParts::pointed` reads the rest of the part; at a
/// `state` with PRESSED, a switch a key holds down, what the part states
/// pressed in all three. A disabled switch keeps `own`.
fn pointed_fills(
    part: impl Fn(native_theme::WidgetState) -> native_theme::PartStyle,
    state: native_theme::WidgetState,
    own: Hsla,
    hovered: Option<Hsla>,
    home: &'static str,
) -> Mapped<[Hsla; 3]> {
    use native_theme::WidgetState;
    if state.contains(WidgetState::DISABLED) {
        return Ok([own; 3]);
    }
    let over = state | WidgetState::HOVER;
    let pressed = state.contains(WidgetState::PRESSED);
    let own = if pressed {
        fill(&part(state), home)?
    } else {
        own
    };
    let under_pointer = match hovered.filter(|_| !pressed) {
        Some(hovered) => hovered,
        None => fill(&part(over), home)?,
    };
    Ok([
        own,
        under_pointer,
        fill(&part(over | WidgetState::PRESSED), home)?,
    ])
}

impl Switch {
    /// The track in `look` and `frames`, its `marks` on it, its thumb
    /// `thumb_left` from its start edge, over the marks, and `ring` over it:
    /// the focus ring, while focused (a focus the theme rings,
    /// `ThemeSource::ring`), enabled, and told to (`focus_ring`).
    pub(super) fn track(
        &self,
        look: &SwitchLook,
        (frames, marks): (Frames, Vec<marks::StateMark>),
        ring: Option<super::FocusRing>,
        thumb_left: Pixels,
        window: &Window,
        cx: &App,
    ) -> SwitchTrack {
        let observer = self.observer.as_ref();
        SwitchTrack::new((self.id.clone(), "track"))
            .checked(self.checked)
            .disabled(self.disabled)
            .relative()
            .flex_none()
            .w(look.track_width)
            .h(look.track_height)
            .rounded(look.track_radius)
            .debug_selector(|| "native-switch-track".into())
            // A box of its own under the thumb: gpui paints a box's border
            // after its children, so on the track it would cross the thumb,
            // which KDE's switch lays over its track's outline (not
            // measured).
            .child(frames.track.absolute().top_0().left_0().size_full())
            .children(
                frames
                    .slide
                    .map(|(fill, line)| {
                        let fill = fill.absolute().top_0().h_full().inset_s(px(0.), cx);
                        [
                            fill.w(px(f32::from(thumb_left) + f32::from(look.thumb)))
                                .into_any_element(),
                            line.absolute()
                                .top_0()
                                .left_0()
                                .size_full()
                                .into_any_element(),
                        ]
                    })
                    .into_iter()
                    .flatten(),
            )
            .children(
                marks
                    .into_iter()
                    .map(|mark| mark.drawn(look.track_height, cx)),
            )
            .child(
                SwitchThumb::new(self.checked)
                    .disabled(self.disabled)
                    .absolute()
                    .top(look.inset)
                    .inset_s(thumb_left, cx)
                    .size(look.thumb)
                    .rounded_full()
                    .child(
                        frames.thumb.size_full().child(
                            div()
                                .size_full()
                                .debug_selector(|| "native-switch-thumb".into())
                                .children(observer.map(|o| part_bounds(Part::Thumb, o, px(0.)))),
                        ),
                    ),
            )
            .children(observer.map(|o| part_bounds(Part::Track, o, px(0.))))
            // Last, so it paints over the outline and the thumb.
            .when_some(ring, |track, ring| ring.draw(track, window))
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.row(window, cx) {
            Ok(row) => row.into_any_element(),
            Err(switch) => switch.fallback(),
        }
    }
}

#[cfg(test)]
mod tests {
    use native_theme::{
        Color, Preset, ResolvedTheme, Scheme, SwitchPatch, SwitchRule, TextPatch, Theme,
        ThemeContext, ThemePatch, WidgetPatchMap, WidgetState,
    };

    use super::*;

    /// ios-13 light, which states no switch label gap (the label leads at
    /// the row's margin), with `patch` laid over it.
    fn unlabelled(patch: &ThemePatch) -> ResolvedTheme {
        let mut r = Theme::preset(Preset::Ios13)
            .resolve(&ThemeContext::default().with_scheme(Scheme::Light));
        r.apply_patch(patch);
        r
    }

    /// The label is one line tall at the line the theme states for it, in
    /// logical pixels, as the other theme-drawn labels: kde-breeze states
    /// its text lines.
    #[test]
    fn a_switch_label_takes_its_stated_line() -> Mapped<()> {
        use native_theme::WidgetState;
        let r = Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::default().with_scheme(Scheme::Light));
        let label = r.switch.label(WidgetState::NONE);
        let stated = crate::mapping::stated_line(&label);
        assert!(stated.is_some(), "kde-breeze states the label's line");
        assert_eq!(SwitchLabelFont::of(&r)?.line, stated.map(px));
        Ok(())
    }

    /// Where the theme states no label, its colour is gpui-component's own:
    /// the window's text, disabled too; no font property is
    /// taken. Every bundled preset states its switch label (M2.FS4), so the
    /// choice is checked on a label that states nothing.
    #[test]
    fn an_unstated_switch_label_is_gpui_components_own() -> Mapped<()> {
        let unstated = native_theme::TextStyle::default();
        for checked in [false, true] {
            for disabled in [false, true] {
                assert_eq!(
                    label_home(&unstated, [&unstated, &unstated], checked, disabled),
                    SwitchLabelHome::WindowForeground
                );
            }
        }
        let font = SwitchLabelFont::from_text(&unstated, 1.25)?;
        assert_eq!(
            (font.family, font.size, font.weight, font.style),
            (None, None, None, None)
        );
        assert_eq!((font.line_height, font.line), (1.25, None));
        // ios-13 states its label, so its switch reads it at the switch's own homes.
        let r = unlabelled(&ThemePatch::new());
        for (checked, disabled, home) in [
            (false, false, SwitchLabelHome::Rest),
            (true, false, SwitchLabelHome::Checked),
            (false, true, SwitchLabelHome::Disabled),
            (true, true, SwitchLabelHome::DisabledChecked),
        ] {
            assert_eq!(SwitchLook::label_home(&r, checked, disabled)?, home);
        }
        Ok(())
    }

    /// gpui-component's own label colour, which no bundled preset reaches
    /// (each states its switch label), is read at the window's text:
    /// `foreground` at `colors.window.foreground`; a theme not stating it
    /// lacks it.
    #[test]
    fn gpui_components_own_label_colour_is_the_window_text() -> Mapped<()> {
        let red = Color::rgb(1.0, 0.0, 0.0);
        let mut r = unlabelled(&ThemePatch::new());
        r.colors.window.foreground = Some(red);
        assert_eq!(
            label_colour(&r, SwitchLabelHome::WindowForeground)?,
            hsla(red)
        );
        r.colors.window.foreground = None;
        assert_eq!(
            label_colour(&r, SwitchLabelHome::WindowForeground),
            Err(Unmapped("colors.window.foreground"))
        );
        Ok(())
    }

    /// A theme patched to state the label's colour, size and weight, a
    /// disabled colour for `DISABLED`, and the gap: the look and the font
    /// take each at the switch's own home.
    #[test]
    fn a_stated_switch_label_is_read_at_its_homes() -> Mapped<()> {
        let red = Color::rgb(1.0, 0.0, 0.0);
        let blue = Color::rgb(0.0, 0.0, 1.0);
        let r = unlabelled(
            &ThemePatch::new()
                .widget_rules(WidgetPatchMap::new().switch(SwitchPatch::new().label_gap(13.0)))
                .switch(
                    SwitchRule::new().label(TextPatch::new().color(red).size_px(17.0).weight(700)),
                )
                .switch(
                    SwitchRule::new()
                        .states(WidgetState::DISABLED)
                        .label(TextPatch::new().color(blue)),
                ),
        );
        for (checked, disabled, colour, home) in [
            (false, false, red, SwitchLabelHome::Rest),
            (true, false, red, SwitchLabelHome::Checked),
            (false, true, blue, SwitchLabelHome::Disabled),
            (true, true, blue, SwitchLabelHome::DisabledChecked),
        ] {
            let look = SwitchLook::of(&r, checked, disabled)?;
            assert_eq!(look.label, hsla(colour), "{home:?}");
            assert_eq!(look.label_gap, Some(px(13.0)), "{home:?}");
            assert_eq!(SwitchLook::label_home(&r, checked, disabled)?, home);
        }
        let font = SwitchLabelFont::of(&r)?;
        assert_eq!(font.size, Some(px(17.0)));
        assert_eq!(font.weight, Some(gpui::FontWeight(700.0)));
        Ok(())
    }

    /// A theme stating the label's colour for `CHECKED` alone: the checked
    /// switch takes it, and the disabled checked one, which no rule for
    /// `DISABLED` colours, has its home, so that it is drawn dimmed, and not
    /// the disabled home, whose colour the `DISABLED|CHECKED` query also
    /// returns.
    #[test]
    fn a_checked_label_colour_is_not_the_disabled_checked_one() -> Mapped<()> {
        let red = Color::rgb(1.0, 0.0, 0.0);
        let r = unlabelled(
            &ThemePatch::new().switch(
                SwitchRule::new()
                    .states(WidgetState::CHECKED)
                    .label(TextPatch::new().color(red)),
            ),
        );
        assert_eq!(SwitchLook::of(&r, true, false)?.label, hsla(red));
        assert_eq!(
            text_color_of(&r.switch.label(WidgetState::DISABLED | WidgetState::CHECKED)),
            Some(hsla(red))
        );
        // ios-13 states its label for `DISABLED` too (M2.FS4), so the disabled checked switch
        // reads that rule; with no rule for `DISABLED`, the checked colour does not stand in.
        assert_eq!(
            SwitchLook::label_home(&r, true, true)?,
            SwitchLabelHome::DisabledChecked
        );
        let checked_alone = r.switch.label(WidgetState::CHECKED);
        let unstated = native_theme::TextStyle::default();
        assert_eq!(
            label_home(&checked_alone, [&unstated, &unstated], true, true),
            SwitchLabelHome::Checked
        );
        assert!(
            !SwitchLabelHome::Checked.is_disabled(),
            "the disabled switch dims the checked colour"
        );
        Ok(())
    }
}
