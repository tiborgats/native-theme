//! [`Switch`]: a two-state switch, a thumb on a track.

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui::{self, AtomExt as _, accesskit};
use native_theme_egui::native_theme::{
    ButtonInteraction, Direction, LabelSide, PartStyle, ResolvedTheme as NtResolvedTheme,
    SlideFill, StyleQuery, TextStated, WidgetState,
};
use native_theme_egui::{
    Motion, Note, Role, ThemeAtlas, fade, focus_by_key, register_focus_container,
    register_focus_shape,
};

use crate::fade::OwnParts;
use crate::indicator::{Outline, under_line};
use crate::parts::Parts;
use crate::{keys, layers, motion, reads, scope, text};

mod marks;

/// A two-state switch: `switch`'s track and thumb, the label after it, or before it where the
/// theme states `switch.label_side` `Leading`.
///
/// **Tier P.** `egui/src/widgets/` has no switch or toggle module (`button`, `checkbox`,
/// `color_picker`, `drag_value`, `hyperlink`, `image`, `label`, `progress_bar`,
/// `radio_button`, `separator`, `slider`, `spinner`, `text_edit`), and the connector's
/// substitute, `Button::new(..).selected(checked)` (`egui/src/widgets/button.rs:270`),
/// shows the track colours as a button's fill and no thumb.
///
/// Built as egui's own `Checkbox` is (`egui-0.37.0/src/widgets/checkbox.rs`, `Checkbox::ui`):
/// a `WidgetAtom` of the track and the label, sensing `Sense::click()`, but for a theme Tab goes
/// past the switch under (`button.takes_tab` `false`); a click flips the value
/// and marks the response changed.
///
/// * The track is `switch.track(NONE)`'s minimum size, rounded by its corners (a pill: half
///   its height), filled with `switch.track(CHECKED)`'s or `switch.track(NONE)`'s fill. While
///   hovered it is filled with `switch.track(HOVER)`'s fill (on a checked switch, read at
///   `HOVER|CHECKED`) where a rule for `HOVER` states it: the whole fill it shows, taken as it
///   is (spec §6, step 2); while pressed, by the pointer or Space, with `switch.track(PRESSED)`'s
///   (`PRESSED|CHECKED`) where a rule for `PRESSED` states it. The thumb's fill is the one
///   `switch.thumb` states at the switch's state.
/// * The thumb is a circle `switch.thumb(CHECKED)`'s minimum width across, in its fill, centred
///   on the track's axis, its edge `switch.thumb_inset` from the track's ends where the theme
///   states it (K830), else inset `0.5 · (track height − thumb diameter)` from its ends; a
///   thumb taller than its track overhangs it above and below and sits flush with its ends, as
///   qqc2-desktop-style's handle does (`docs/platform-facts.md` §2.21). While off it is
///   `switch.thumb(NONE)`'s width across in its fill where the theme states them, else the
///   checked thumb's (Material's 16 in `outline`, against 24 in `on-primary`). It moves, and
///   grows or shrinks, over `switch.thumb`'s `transition` at the switch's new state, a pressed
///   one's as were it not pressed, past its end where the curve overshoots, at once where none is stated or under reduced motion. The
///   whole track goes from the fill and line it shows to the new state's over the `transition`
///   `switch.track` states there, wherever the thumb is, at once where that is none or 0 ms (a
///   press on macOS). Where `switch.slide_fill` states `BreezeTrack` the track is, while the thumb
///   travels, in its unchecked fill instead, the checked one over it from its leading end to the
///   thumb's far edge, and the two outlines are the new state's at once
///   (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K190). Where the theme's
///   `context.direction` is `Rtl`, the switch is mirrored: the label at the track's other side, off
///   at the right, on at the left.
/// * The track and the thumb are outlined inside their edges in `switch.track`'s and
///   `switch.thumb`'s stroke colours, on or off, at rest, under the pointer, pressed, with a
///   focus a key gave and disabled, each at once and as wide as at rest, where the theme states the colour
///   and the width; a stroke stated as none is no outline (`docs/platform-facts.md` §2.21).
/// * The label is in `switch.label`'s colour at the switch's state where the theme states it,
///   else in the body text's (`typography.body.color`); hovered and pressed, where no rule
///   for the state states one, in egui's own hovered and pressed label colours. Its size is
///   `switch.label(NONE)`'s where stated, in the family the atlas draws that text style in
///   (`ThemeAtlas::font_family`; the crate's README, *Rendering notes*); it lies `switch.label_gap` from the track (egui's
///   `Spacing::icon_spacing` where unstated), and where `switch.label_gap_stretches` states
///   `true`, a switch laid out wider than its content puts the label and the track at its ends.
/// * `.enabled(false)` paints `switch.track` and `switch.thumb` at `DISABLED` (and
///   `DISABLED|CHECKED`), each fill and outline colour the enabled one's where unstated, and
///   the label in `switch.label(DISABLED)`'s colour where a rule states it, else
///   `colors.disabled_text`, faded by `switch.disabled_opacity` as one widget over the
///   backdrop (the crate's *Disabled*): the thumb on the track, the pair over
///   [`Switch::backdrop`]; a part the theme gives a disabled colour of its own, other than the
///   enabled one, is drawn in it as stated. Under `ui.add_enabled(false, ..)` it is faded as one by the
///   calling `Ui`'s `disabled_alpha`, the fade egui gave the painter taken back.
///
/// * Where the theme states `switch.show_state_glyphs` `true`, the track shows `switch.on_mark`
///   and `switch.off_mark` at the switch's state, under the thumb, each in its `min_size`, fill,
///   stroke and corners, centred across the track and as far from an end of it as the side of its
///   `margin` above zero states (`left` from the track's leading end, `right` from its trailing
///   one, mirrored with the track). They stay at their places while the thumb slides, and a mark
///   with neither a fill nor a stroke for the state is not shown.
///
/// The focus ring surrounds the track (`register_focus_shape`), or, where `switch.container`
/// states a focus, the box of the track, the gap and the label (`register_focus_container`).
/// AccessKit sees a `Role::Switch`, toggled as the value is.
///
/// With no atlas installed, a switch size that is not finite, or a theme that states no
/// track size, checked thumb size, track or checked thumb fill (or one egui cannot paint), or
/// track corners egui can draw as one radius, or that states a label size that is not a
/// positive finite number, it adds `egui::Checkbox`, egui's own two-state control.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Switch<'a> {
    on: &'a mut bool,
    label: Option<egui::WidgetText>,
    enabled: bool,
    backdrop: Option<egui::Color32>,
}

impl<'a> Switch<'a> {
    /// A switch showing, and flipping, `on`.
    pub fn new(on: &'a mut bool) -> Self {
        Self {
            on,
            label: None,
            enabled: true,
            backdrop: None,
        }
    }

    /// The text beside the track, after it or, where the theme states `switch.label_side`
    /// `Leading`, before it, which also names the switch for assistive technology.
    pub fn label(mut self, text: impl Into<egui::WidgetText>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// `false` shows the platform's disabled switch, its disabled colours faded by
    /// `switch.disabled_opacity` as one widget over its backdrop ([`Self::backdrop`]), and takes no
    /// input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The colour under the switch, which a disabled one is faded over as one widget: the thumb
    /// on its track, the pair over the backdrop ([`crate::fade::fade_as_one`]); the window's,
    /// `colors.window.background`, where not given.
    pub fn backdrop(mut self, backdrop: egui::Color32) -> Self {
        self.backdrop = Some(backdrop);
        self
    }
}

/// The track and thumb sizes, every one finite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Geometry {
    pub(crate) track: egui::Vec2,
    pub(crate) radius: f32,
    pub(crate) thumb: f32,
    /// The thumb while off: `switch.thumb(NONE)`'s minimum width, or `thumb`.
    pub(crate) unchecked_thumb: f32,
    /// `switch.track(NONE)`'s stroke width; `None` draws no track outline.
    pub(crate) track_border: Option<f32>,
    /// `switch.thumb(NONE)`'s stroke width; `None` draws no thumb outline.
    pub(crate) thumb_border: Option<f32>,
    /// The checked thumb's outline width, `switch.thumb(CHECKED)`'s stroke width; `None` draws
    /// no outline on a checked thumb.
    pub(crate) checked_thumb_border: Option<f32>,
    /// The space between the track and the label; `None`, egui's own `Spacing::icon_spacing`.
    pub(crate) label_gap: Option<f32>,
    /// The label's size, the 0.8.0 theme's `switch.label(NONE).size_px`; `None`, egui's own.
    pub(crate) label_size: Option<f32>,
    /// The label before the track: the 0.8.0 theme's `switch.label_side` stated `Leading`;
    /// `false`, after it, the side egui's own `Checkbox` lays its text on.
    pub(crate) leading: bool,
    /// The width a switch laid out wider than its content has left over put between the label
    /// and the track, the two at the ends of the row with the gap the least space between them:
    /// the 0.8.0 theme's `switch.label_gap_stretches` stated `true`; `false`, the two kept
    /// together at the gap, as egui's own `Checkbox` keeps them.
    pub(crate) stretches: bool,
}

impl Geometry {
    /// The geometry of a switch of a 0.8.0 theme: the track's minimum size and corners at
    /// rest, the thumb's minimum width checked and at rest (the checked one where the theme
    /// states none at rest), the outlines' widths at rest and the thumb's checked (a stroke
    /// stated as none is no outline), `switch.label_gap` and the label's size at rest; `None`
    /// where the theme states no track or checked thumb size, corners egui cannot draw as one
    /// radius, or a label size that is not a positive finite number, which sends the switch to
    /// egui's own counterpart.
    pub(crate) fn of(r: &NtResolvedTheme) -> Option<Self> {
        let sw = &r.switch;
        let label = sw.label(WidgetState::NONE);
        let label_size = Self::label_size(
            label
                .stated
                .contains(TextStated::SIZE_PX)
                .then_some(label.size_px),
        )?;
        let track = sw.track(WidgetState::NONE);
        let rest_thumb = sw.thumb(WidgetState::NONE);
        let checked_thumb = sw.thumb(WidgetState::CHECKED);
        let [width, height] = track.min_size;
        let (width, height) = (scope::length(width?)?, scope::length(height?)?);
        let [thumb, _] = checked_thumb.min_size;
        let thumb = scope::length(thumb?)?;
        let [unchecked_thumb, _] = rest_thumb.min_size;
        let unchecked_thumb = match unchecked_thumb {
            Some(d) => scope::length(d)?,
            None => thumb,
        };
        let border = |width: Option<f32>| match width {
            Some(w) => scope::length(w).map(Some),
            None => Some(None),
        };
        Some(Self {
            track: egui::vec2(width, height),
            radius: scope::length(reads::radius(&track, Some(width), Some(height))?)?,
            thumb,
            unchecked_thumb,
            track_border: border(reads::stroke_width_of(&track))?,
            thumb_border: border(reads::stroke_width_of(&rest_thumb))?,
            checked_thumb_border: border(reads::stroke_width_of(&checked_thumb))?,
            label_gap: border(sw.label_gap)?,
            label_size,
            leading: sw.label_side == Some(LabelSide::Leading),
            stretches: sw.label_gap_stretches == Some(true),
        })
    }

    /// The label's size of the size the theme states of `switch.label(NONE)`, `stated`:
    /// `Some(None)` where it states none, egui's own; `None` where it states one that is not a
    /// positive finite number, which sends the switch to egui's own counterpart.
    pub(crate) fn label_size(stated: Option<f32>) -> Option<Option<f32>> {
        match stated {
            Some(size) => Some(Some(scope::length(size).filter(|size| *size > 0.0)?)),
            None => Some(None),
        }
    }
}

/// The outline colours of the track and the thumb of an off and of an on switch at one state,
/// each the resting one where no rule states it for the state; `None` where that is no line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Lines {
    track: Option<egui::Color32>,
    on_track: Option<egui::Color32>,
    thumb: Option<egui::Color32>,
    on_thumb: Option<egui::Color32>,
}

impl Lines {
    fn of(r: &NtResolvedTheme, state: WidgetState) -> Self {
        let sw = &r.switch;
        let on = state | WidgetState::CHECKED;
        Self {
            track: reads::stroke_color_of(&sw.track(state)),
            on_track: reads::stroke_color_of(&sw.track(on)),
            thumb: reads::stroke_color_of(&sw.thumb(state)),
            on_thumb: reads::stroke_color_of(&sw.thumb(on)),
        }
    }

    /// The track's and the thumb's, of a switch that is on (`checked`) or off.
    pub(crate) fn at(self, checked: bool) -> (Option<egui::Color32>, Option<egui::Color32>) {
        if checked {
            (self.on_track, self.on_thumb)
        } else {
            (self.track, self.thumb)
        }
    }
}

/// The colours a switch reads of a theme, every colour read in one place, so the crate's
/// colour-leaf coverage test sees the widget's reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    pub(crate) checked_background: egui::Color32,
    /// The hovered on track's whole fill: the theme's stated fill as it is; `None`, the rest
    /// fill.
    pub(crate) hover_checked_background: Option<egui::Color32>,
    /// The pressed on track's whole fill where a rule for `PRESSED` states it for an on switch;
    /// `None`, the fill it shows unpressed.
    pub(crate) pressed_checked_background: Option<egui::Color32>,
    pub(crate) unchecked_background: egui::Color32,
    /// The hovered off track's whole fill, as [`Self::hover_checked_background`] over
    /// `unchecked_background`.
    pub(crate) hover_unchecked_background: Option<egui::Color32>,
    /// The pressed off track's, as [`Self::pressed_checked_background`].
    pub(crate) pressed_unchecked_background: Option<egui::Color32>,
    pub(crate) disabled_checked_background: Option<egui::Color32>,
    pub(crate) disabled_unchecked_background: Option<egui::Color32>,
    pub(crate) thumb_background: egui::Color32,
    pub(crate) unchecked_thumb_background: Option<egui::Color32>,
    pub(crate) disabled_thumb_color: Option<egui::Color32>,
    /// A disabled checked switch's thumb: `switch.thumb(DISABLED|CHECKED)`'s fill.
    pub(crate) disabled_checked_thumb_color: Option<egui::Color32>,
    /// The outlines at rest.
    pub(crate) lines: Lines,
    /// Under the pointer.
    pub(crate) hover_lines: Lines,
    /// With a focus a key gave (`FOCUS_VISIBLE`).
    pub(crate) focus_lines: Lines,
    /// With both.
    pub(crate) hover_focus_lines: Lines,
    pub(crate) disabled_lines: Lines,
    /// Disabled, under the pointer.
    pub(crate) disabled_hover_lines: Lines,
    /// The label: `switch.label(NONE)`'s colour, else `typography.body.color`; `None`, egui's
    /// own.
    pub(crate) text: Option<egui::Color32>,
    /// A hovered switch's label: the 0.8.0 theme's `switch.label(HOVER)` colour where a rule
    /// for `HOVER` states it; `None`, egui's own hovered label colour,
    /// the scope's `widgets.hovered.fg_stroke.color` (egui 0.37.0
    /// `src/theme/default_style.rs:172-186`, `src/widget_style/mod.rs:44-50`).
    pub(crate) hover_text: Option<egui::Color32>,
    /// A pressed switch's label: the 0.8.0 theme's `switch.label(PRESSED)` colour where a rule
    /// for `PRESSED` states it; `None`, egui's own pressed label colour,
    /// the scope's `widgets.active.fg_stroke.color` (egui 0.37.0
    /// `src/theme/default_style.rs:172-186`, `src/widget_style/mod.rs:44-50`).
    pub(crate) pressed_text: Option<egui::Color32>,
    /// A disabled switch's label: `switch.label(DISABLED)`'s colour where a rule states it, else
    /// `colors.disabled_text` ([`Look::label_colors`]).
    pub(crate) disabled_text: Option<egui::Color32>,
    /// An on switch's label: the 0.8.0 theme's `switch.label(CHECKED)` colour where a rule for
    /// `CHECKED` states it, else as [`Self::text`].
    pub(crate) checked_text: Option<egui::Color32>,
    /// A hovered on switch's label: the 0.8.0 theme's `switch.label(HOVER|CHECKED)` colour
    /// where it states one for `HOVER`; `None`, egui's own hovered
    /// label colour, as [`Self::hover_text`]'s.
    pub(crate) checked_hover_text: Option<egui::Color32>,
    /// A pressed on switch's label: the 0.8.0 theme's `switch.label(PRESSED|CHECKED)` colour
    /// where it states one for `PRESSED`; `None`, egui's own pressed
    /// label colour, as [`Self::pressed_text`]'s.
    pub(crate) checked_pressed_text: Option<egui::Color32>,
    /// A disabled on switch's label: the 0.8.0 theme's `switch.label(DISABLED|CHECKED)` colour
    /// where it states one for `DISABLED`, else as [`Self::disabled_text`].
    pub(crate) checked_disabled_text: Option<egui::Color32>,
    /// `colors.window.background`: the colour faded over where no backdrop is given; `None`,
    /// egui's own fade of a disabled widget.
    pub(crate) background: Option<egui::Color32>,
}

impl Look {
    /// The colours of a switch of a 0.8.0 theme: `switch.track` and `switch.thumb` at `NONE`, `CHECKED`, `DISABLED` and
    /// `DISABLED|CHECKED`, a disabled one asked at its state directly (egui has no disabled
    /// switch whose treatment an unstated value would keep, so spec §2's one-flag query does
    /// not apply); a hovered track's fill where the theme states it for `HOVER` (read at
    /// `HOVER|CHECKED` on a checked switch, where the query with that flag alone or the one at
    /// `HOVER|CHECKED` asking it says so, spec §2, `from_state`), and a pressed one's where it
    /// states it for `PRESSED`; the label's colour at `switch.label`, else the body text's
    /// (`typography.body.color`), a hovered and a pressed one's at `switch.label(HOVER)` and
    /// `switch.label(PRESSED)` where a rule for that state states it, else egui's own hovered
    /// and pressed label colours ([`Self::hover_text`], [`Self::pressed_text`]), a
    /// disabled one's at `switch.label(DISABLED)` where a rule states it, else
    /// `colors.disabled_text`; an on switch's label at `switch.label(CHECKED)` where a rule for
    /// `CHECKED` states it, else as an off one's, and hovered, pressed or disabled at
    /// `switch.label(<state>|CHECKED)` where the query with that state's flag alone or the one
    /// at `<state>|CHECKED` asking it states it ([`Self::checked_text`] and the fields after
    /// it); the window's background as the ground. A fill stated as layers
    /// that are all gradients is read as unstated ([`reads::fill`]). `None` where the theme
    /// states no fill, or one as such layers, at `switch.track(NONE)`, `switch.track(CHECKED)`
    /// or `switch.thumb(CHECKED)`, which sends the switch to egui's own counterpart.
    pub(crate) fn of(r: &NtResolvedTheme) -> Option<Self> {
        Self::noted(r, &mut Vec::new())
    }

    /// [`Self::of`], with a [`Note::Unmapped`] in `unmapped` at each fill's home the
    /// theme states as layers that are all gradients, read as unstated ([`reads::fill`]), its
    /// marks' too.
    pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) -> Option<Self> {
        marks::noted(r, unmapped);
        let sw = &r.switch;
        let track = |s: WidgetState| sw.track(s);
        let thumb = |s: WidgetState| sw.thumb(s);
        let (on, off, off_on) = (
            WidgetState::CHECKED,
            WidgetState::DISABLED,
            WidgetState::DISABLED | WidgetState::CHECKED,
        );
        let hover = track(WidgetState::HOVER);
        let (body, disabled) = (reads::body_text(r), reads::disabled_text_color(r));
        let (text, disabled_text) = Self::label_colors(
            reads::text_color_of(&sw.label(WidgetState::NONE)),
            reads::state_text_color_of(&sw.label(off)),
            body,
            disabled,
        );
        // An on switch's label in a state: where the theme states it for the state's flag.
        let on_label = |flag: WidgetState| {
            reads::ruled_text(
                &sw.label(flag),
                &sw.label(StyleQuery::new(flag | on).asking(flag)),
            )
        };
        let (checked_text, checked_disabled_text) = Self::label_colors(
            reads::text_color_of(&sw.label(on)),
            on_label(off),
            body,
            disabled,
        );
        let mut fill = |part: &PartStyle, home: &'static str| reads::fill(part, home, unmapped);
        let checked_background = fill(&track(on), "switch.track(CHECKED).fill");
        let unchecked_background = fill(&track(WidgetState::NONE), "switch.track(NONE).fill");
        let disabled_checked_background =
            fill(&track(off_on), "switch.track(DISABLED|CHECKED).fill");
        let disabled_unchecked_background = fill(&track(off), "switch.track(DISABLED).fill");
        let thumb_background = fill(&thumb(on), "switch.thumb(CHECKED).fill");
        let unchecked_thumb_background = fill(&thumb(WidgetState::NONE), "switch.thumb(NONE).fill");
        let disabled_thumb_color = fill(&thumb(off), "switch.thumb(DISABLED).fill");
        let disabled_checked_thumb_color =
            fill(&thumb(off_on), "switch.thumb(DISABLED|CHECKED).fill");
        let hover_checked_background = reads::ruled_fill(
            &hover,
            &sw.track(
                StyleQuery::new(WidgetState::HOVER | WidgetState::CHECKED)
                    .asking(WidgetState::HOVER),
            ),
            "switch.track(HOVER|CHECKED).fill",
            unmapped,
        );
        let hover_unchecked_background =
            reads::ruled_fill(&hover, &hover, "switch.track(HOVER).fill", unmapped);
        let held = track(WidgetState::PRESSED);
        let held_on = sw.track(
            StyleQuery::new(WidgetState::PRESSED | WidgetState::CHECKED)
                .asking(WidgetState::PRESSED),
        );
        let pressed_checked_background = reads::ruled_fill(
            &held_on,
            &held_on,
            "switch.track(PRESSED|CHECKED).fill",
            unmapped,
        );
        let pressed_unchecked_background =
            reads::ruled_fill(&held, &held, "switch.track(PRESSED).fill", unmapped);
        Some(Self {
            checked_background: checked_background?,
            hover_checked_background,
            pressed_checked_background,
            unchecked_background: unchecked_background?,
            hover_unchecked_background,
            pressed_unchecked_background,
            disabled_checked_background,
            disabled_unchecked_background,
            thumb_background: thumb_background?,
            unchecked_thumb_background,
            disabled_thumb_color,
            disabled_checked_thumb_color,
            lines: Lines::of(r, WidgetState::NONE),
            hover_lines: Lines::of(r, WidgetState::HOVER),
            focus_lines: Lines::of(r, WidgetState::FOCUS_VISIBLE),
            hover_focus_lines: Lines::of(r, WidgetState::HOVER | WidgetState::FOCUS_VISIBLE),
            disabled_lines: Lines::of(r, off),
            disabled_hover_lines: Lines::of(
                r,
                if reads::disabled_control_lights(r) {
                    off | WidgetState::HOVER
                } else {
                    off
                },
            ),
            text,
            hover_text: reads::state_text_color_of(&sw.label(WidgetState::HOVER)),
            pressed_text: reads::state_text_color_of(&sw.label(WidgetState::PRESSED)),
            disabled_text: Some(disabled_text),
            checked_text,
            checked_hover_text: on_label(WidgetState::HOVER),
            checked_pressed_text: on_label(WidgetState::PRESSED),
            checked_disabled_text: Some(checked_disabled_text),
            background: reads::window_background(r),
        })
    }

    /// The label's colours at rest and disabled of what the theme states of them: `stated`,
    /// `switch.label`'s colour at the switch's state (`NONE`, or `CHECKED` on an on switch),
    /// else `body`, the body text's (`typography.body.color`); `stated_disabled`, the colour a
    /// rule for `DISABLED` states of `switch.label`, else `disabled`, the theme's disabled text
    /// (`colors.disabled_text`).
    pub(crate) fn label_colors(
        stated: Option<egui::Color32>,
        stated_disabled: Option<egui::Color32>,
        body: Option<egui::Color32>,
        disabled: egui::Color32,
    ) -> (Option<egui::Color32>, egui::Color32) {
        (stated.or(body), stated_disabled.unwrap_or(disabled))
    }
}

/// What a switch paints with, read from the atlas before its scope opens.
struct Paint {
    geometry: Geometry,
    sw: Look,
    /// The colour a disabled switch is faded over as one widget, by its own `.enabled(false)`
    /// or under a disabled calling `Ui`; `None` where it is enabled, or nothing is to be faded
    /// as one (`crate::fade::outer_fade`).
    ground: Option<egui::Color32>,
    /// The label's font: [`Geometry::label_size`] in the family the atlas draws
    /// `switch.label(NONE)` in (`ThemeAtlas::font_family`: its own face where it states another
    /// family, weight or slant than the body's, egui's `Proportional` otherwise), lowered to the
    /// atlas's `text_size_cap`; `None`, egui's own.
    font: Option<egui::FontId>,
}

/// The parts of a disabled switch the theme gives a colour of their own
/// ([`crate::fade::own_disabled`]): each is drawn in it as stated, and the fade dims the others
/// alone.
#[derive(Clone, Copy, Debug, Default)]
struct OwnDisabled {
    /// The fill of the track of a switch that is off, and of one that is on.
    tracks: [bool; 2],
    /// The switch's own track.
    track: bool,
    line: bool,
    thumb: bool,
    thumb_line: bool,
    label: bool,
}

impl OwnDisabled {
    /// Those of a disabled switch that is on (`checked`) or off.
    fn of(r: &NtResolvedTheme, checked: bool) -> Self {
        let sw = &r.switch;
        let (off, on) = (
            WidgetState::DISABLED,
            WidgetState::DISABLED | WidgetState::CHECKED,
        );
        let state = if checked { on } else { off };
        let fill = |part: PartStyle| reads::fill(&part, "switch.track(NONE).fill", &mut Vec::new());
        let own = |state, color: &dyn Fn(WidgetState) -> Option<egui::Color32>| {
            crate::fade::own_disabled(state, color).is_some()
        };
        let tracks = [off, on].map(|state| own(state, &|q| fill(sw.track(q))));
        Self {
            tracks,
            track: own(state, &|q| fill(sw.track(q))),
            line: own(state, &|q| reads::stroke_color_of(&sw.track(q))),
            thumb: own(state, &|q| fill(sw.thumb(q))),
            thumb_line: own(state, &|q| reads::stroke_color_of(&sw.thumb(q))),
            label: own(state, &|q| reads::text_color_of(&sw.label(q))),
        }
    }
}

impl egui::Widget for Switch<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let Switch {
            on,
            label,
            enabled,
            backdrop,
        } = self;
        // Faded as one where disabled here, or under a disabled calling `Ui` whose fade it
        // takes back.
        let as_one = (!enabled && ui.is_enabled()) || crate::fade::outer_fade(ui).is_some();
        let paint = ThemeAtlas::from_ctx(ui.ctx()).and_then(|atlas| {
            let r = atlas.resolved(ui.ctx())?;
            let (sw, geometry) = (Look::of(r)?, Geometry::of(r)?);
            let cap = atlas.text_size_cap();
            let family = atlas.font_family(&r.switch.label(WidgetState::NONE));
            Some(Paint {
                geometry,
                sw,
                ground: as_one.then(|| backdrop.or(sw.background)).flatten(),
                font: geometry
                    .label_size
                    .map(|size| egui::FontId::new(cap.map_or(size, |cap| size.min(cap)), family)),
            })
        });
        match paint {
            Some(paint) => {
                // the switch paints its parts itself, and fades them so
                let ground = paint.ground.map(|ground| (ground, OwnParts::default()));
                scope::open_faded(ui, Role::Switch, false, enabled, ground, |ui| {
                    switch_ui(ui, on, label, &paint)
                })
            }
            None => {
                let checkbox = match label {
                    Some(label) => egui::Checkbox::new(on, label),
                    None => egui::Checkbox::without_text(on),
                };
                ui.add_enabled(enabled, checkbox)
            }
        }
    }
}

fn switch_ui(
    ui: &mut egui::Ui,
    on: &mut bool,
    label: Option<egui::WidgetText>,
    paint: &Paint,
) -> egui::Response {
    let Paint {
        geometry: g,
        sw,
        ground,
        font,
    } = paint;
    if let Some(font) = font {
        ui.style_mut().override_font_id = Some(font.clone());
    }
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let resolved = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
    let rtl = resolved.is_some_and(|r| r.context.direction == Direction::Rtl);
    let label_at_left = g.leading != rtl;
    let words = resolved.map(|r| r.switch.label(WidgetState::NONE));
    let (extend, font) = (egui::TextWrapMode::Extend, egui::FontSelection::Default);
    let label = label.map(|label| text::several(ui, label, words.as_ref(), Some(extend), font));
    // Faded as one over `ground` (the painter's opacity kept), or not at all here: where the
    // platform dims by colour alone (`disabled_alpha` 1) the colours are as stated.
    let alpha = ui.visuals().disabled_alpha();
    let ground = &ground.filter(|_| alpha < 1.0);
    // The atom holds the track and a thumb that overhangs it above and below.
    let largest = g.thumb.max(g.unchecked_thumb);
    let atom = egui::vec2(g.track.x, g.track.y.max(largest));
    let mut min_size = egui::Vec2::splat(ui.spacing().interact_size.y);
    min_size.y = min_size.y.max(atom.y);
    let text = label.as_ref().map(|l| l.text().to_string());
    // The label as the layout sizes it (`egui/src/atomics/atom_kind.rs:134-135`), for `Parts`.
    let label_size = label.as_ref().map(|l| {
        l.clone()
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::FontSelection::Default,
            )
            .size()
    });
    let gap = g.label_gap.unwrap_or(ui.spacing().icon_spacing);
    // A stretching gap is an atom of the gap's width between the label and the track that grows
    // into the width left over (`egui-0.37.0/src/atomics/container_atom.rs`,
    // `SizedContainerAtom::paint_at`), the atoms laid without a gap of their own: egui lays its
    // gap between every two atoms, so `Atom::grow` beside a gap would keep twice the gap.
    let stretched = g.stretches && label.is_some();
    let mut atoms = match label {
        Some(label) => egui::Atoms::new(label),
        None => egui::Atoms::new(()),
    };
    let rect_id = egui::IdSalt::new("native-theme-egui-widgets::switch");
    let gap_id = egui::IdSalt::new("native-theme-egui-widgets::switch::gap");
    // The gap atom lies against the label in its grown cell, so its rect ends where the label
    // begins (or begins where it ends).
    let gap_atom = |align| {
        egui::Atom::custom(gap_id, egui::vec2(gap, 0.0))
            .atom_grow(true)
            .atom_align(align)
    };
    let track_atom = egui::Atom::custom(rect_id, atom);
    if label_at_left {
        if stretched {
            atoms.push_right(gap_atom(egui::Align2::LEFT_CENTER));
        }
        atoms.push_right(track_atom);
    } else {
        if stretched {
            atoms.push_left(gap_atom(egui::Align2::RIGHT_CENTER));
        }
        atoms.push_left(track_atom);
    }

    let id = ui.next_auto_id();
    let past = resolved.is_some_and(keys::passed_by);
    let (mut prepared, press) = keys::add(ui, id, keys::Enter::Passes, |ui, press| {
        let prepared = egui::WidgetAtom::new(atoms)
            .gap(if stretched { 0.0 } else { gap })
            .sense(keys::sense(ui, id, past))
            .min_size(min_size)
            .allocate(ui);
        (prepared, press)
    });
    if let Some(r) = resolved {
        // a press gives GTK's switch no focus (GN-89.25)
        if r.button.interaction == Some(ButtonInteraction::WinUiButton) {
            keys::focus_at_press(&prepared.response, r);
        }
        let _ = keys::click_let_go(&mut prepared.response, r, true);
    }
    if prepared.response.clicked() {
        *on = !*on;
        prepared.response.mark_changed();
    }
    let enabled = ui.is_enabled();
    let checked = *on;
    prepared.response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::CheckBox,
            enabled,
            checked,
            text.as_deref().unwrap_or_default(),
        )
    });
    ui.ctx()
        .accesskit_node_builder(prepared.response.id, |node| {
            node.set_role(accesskit::Role::Switch);
            node.set_toggled(if checked {
                accesskit::Toggled::True
            } else {
                accesskit::Toggled::False
            });
        });

    let hovered = enabled && prepared.response.hovered();
    // Space draws WinUI's switch not pressed (windows.md E144)
    let held = press.held
        && resolved.is_none_or(|r| r.button.interaction != Some(ButtonInteraction::WinUiButton));
    let pressed = enabled && (prepared.response.is_pointer_button_down_on() || held);
    let focused = enabled && prepared.response.has_focus();
    let by_key = focused && focus_by_key(ui.ctx(), prepared.response.id);
    let lines = match (enabled, hovered, by_key) {
        (true, false, false) => sw.lines,
        (true, true, false) => sw.hover_lines,
        (true, false, true) => sw.focus_lines,
        (true, true, true) => sw.hover_focus_lines,
        // egui hovers no disabled widget, and the theme may state its line (K223)
        (false, ..) if prepared.response.contains_pointer() => sw.disabled_hover_lines,
        (false, ..) => sw.disabled_lines,
    };
    let mut state = if enabled {
        let mut state = WidgetState::NONE;
        if hovered {
            state |= WidgetState::HOVER;
        }
        if pressed {
            state |= WidgetState::PRESSED;
        }
        if focused {
            state |= if by_key {
                WidgetState::FOCUS_VISIBLE
            } else {
                WidgetState::FOCUSED
            };
        }
        state
    } else {
        WidgetState::DISABLED
    };
    if checked {
        state |= WidgetState::CHECKED;
    }
    let lines = match resolved {
        Some(r) if pressed => Lines::of(r, state.difference(WidgetState::CHECKED)),
        _ => lines,
    };
    let part = resolved.map(|r| r.switch.thumb(state));
    // the thumb's way is no press's: a theme may state that a held thumb takes its colour at once,
    // and one pressed while it slides goes on (macOS, MAC-60.54)
    let slide = resolved.and_then(|r| {
        let goes = r.switch.thumb(state.difference(WidgetState::PRESSED));
        let rest = r.switch.thumb(WidgetState::NONE);
        Motion::of(r, motion::way(&rest, &goes), "").ok().flatten()
    });
    let target = if checked { 1.0 } else { 0.0 };
    // a curve that overshoots takes the thumb past its end, as large as it is there
    let position = fade(ui.ctx(), prepared.response.id, target, slide);
    let (rest_text, hover_text, pressed_text, disabled_text) = if checked {
        (
            sw.checked_text,
            sw.checked_hover_text,
            sw.checked_pressed_text,
            sw.checked_disabled_text,
        )
    } else {
        (sw.text, sw.hover_text, sw.pressed_text, sw.disabled_text)
    };
    let text = if !enabled {
        disabled_text
    } else if pressed {
        Some(pressed_text.unwrap_or(ui.visuals().widgets.active.text_color()))
    } else if hovered {
        Some(hover_text.unwrap_or(ui.visuals().widgets.hovered.text_color()))
    } else {
        rest_text
    };
    let text = text.unwrap_or(prepared.container.fallback_text_color);
    let own = resolved
        .filter(|_| !enabled)
        .map(|r| OwnDisabled::of(r, checked))
        .unwrap_or_default();
    prepared.container.fallback_text_color = match ground {
        Some(ground) if !own.label => crate::fade::over(*ground, (*ground, false), text, alpha),
        _ => text,
    };
    let words = resolved.map(|r| r.switch.label(state));
    let (laid, down) = text::settled_round(ui, words.as_ref(), |own| own, |ui| prepared.paint(ui));
    let Some(atom_rect) = laid.rect(rect_id) else {
        return laid.response;
    };
    // From the atom's left edge, as `Checkbox` places its box (`egui/src/widgets/checkbox.rs:129-132`).
    let track = egui::Rect::from_center_size(
        egui::pos2(atom_rect.left() + 0.5 * atom.x, atom_rect.center().y),
        g.track,
    );
    let radius = to_corner_radius(egui::CornerRadius::ZERO, g.radius);
    register_focus_shape(ui.ctx(), laid.response.id, track, radius);

    // The off track's fill and the on one's at the switch's state.
    let at_state = |rest: egui::Color32, stated: [Option<egui::Color32>; 3]| {
        let [hover, held, disabled] = stated;
        match enabled {
            true => held
                .filter(|_| pressed)
                .or(hover.filter(|_| hovered))
                .unwrap_or(rest),
            false => disabled.unwrap_or(rest),
        }
    };
    let off = at_state(
        sw.unchecked_background,
        [
            sw.hover_unchecked_background,
            sw.pressed_unchecked_background,
            sw.disabled_unchecked_background,
        ],
    );
    let on = at_state(
        sw.checked_background,
        [
            sw.hover_checked_background,
            sw.pressed_checked_background,
            sw.disabled_checked_background,
        ],
    );
    let fill = if checked { on } else { off };
    let (edge, thumb_edge) = lines.at(checked);
    let edge = edge.zip(g.track_border);
    let thumb_edge = thumb_edge.zip(if checked {
        g.checked_thumb_border
    } else {
        g.thumb_border
    });
    let (rest_thumb, disabled_thumb) = if checked {
        (sw.thumb_background, sw.disabled_checked_thumb_color)
    } else {
        (
            sw.unchecked_thumb_background.unwrap_or(sw.thumb_background),
            sw.disabled_thumb_color,
        )
    };
    let thumb = if enabled {
        part.as_ref()
            .and_then(|part| reads::fill(part, "switch.thumb(NONE).fill", &mut Vec::new()))
            .unwrap_or(rest_thumb)
    } else {
        disabled_thumb.unwrap_or(rest_thumb)
    };
    // The thumb grows from its off diameter to its on one as it travels.
    let diameter = egui::lerp(g.unchecked_thumb..=g.thumb, position.clamp(0.0, 1.0));
    // The thumb's centre travels between the two ends of the track's axis: its edge
    // `switch.thumb_inset` in from each end where the theme states it (K830: 0, flush); else
    // half the track's height in: the thumb inset `0.5 · (track_height − thumb_diameter)`, a
    // thumb taller than the track half its own diameter in, flush with the end.
    let stated_inset = resolved
        .and_then(|r| r.switch.thumb_inset)
        .filter(|inset| inset.is_finite());
    let half = match stated_inset {
        Some(inset) => inset + 0.5 * diameter,
        None => 0.5 * g.track.y.max(diameter),
    };
    let (off_end, on_end) = match rtl {
        true => (track.right() - half, track.left() + half),
        false => (track.left() + half, track.right() - half),
    };
    let centre = egui::pos2(egui::lerp(off_end..=on_end, position), track.center().y);
    // Where the track's and the thumb's fills end under their outlines, which lie inside them.
    let track_end = resolved
        .map(|r| under_line(&r.switch.track(state)))
        .unwrap_or_default();
    let thumb_end = part.as_ref().map(under_line).unwrap_or_default();
    // Faded as one: the track over the ground, the thumb over the track, each outline over as
    // much of its own fill as lies under it. A part in a colour of its own is not faded, and what
    // lies on it fades over it.
    let on_ground = ground.map(|ground| ground.blend(fill));
    let on_track = if own.track { on_ground } else { *ground };
    let on_thumb = on_ground
        .filter(|_| own.thumb)
        .map(|track| track.blend(thumb))
        .or(on_track);
    // `colour` on `under`, faded over `base` but where it is a part's own
    let faded = |base: Option<egui::Color32>,
                 under: Option<egui::Color32>,
                 own: bool,
                 colour: egui::Color32| match base.zip(under) {
        Some((base, under)) if !own => crate::fade::over(base, (under, false), colour, alpha),
        _ => colour,
    };
    let under = |ground: Option<egui::Color32>, fill: egui::Color32, end: f32| {
        ground.map(|ground| ground.blend(fill.gamma_multiply(1.0 - end)))
    };
    let edge = edge.map(|(colour, width)| {
        let under = under(*ground, fill, track_end);
        egui::Stroke::new(width, faded(on_track, under, own.line, colour))
    });
    let thumb_edge = thumb_edge.map(|(colour, width)| {
        let under = under(on_ground, thumb, thumb_end);
        egui::Stroke::new(width, faded(on_thumb, under, own.thumb_line, colour))
    });
    let (fill, thumb) = (
        faded(*ground, *ground, own.track, fill),
        faded(on_track, on_ground, own.thumb, thumb),
    );
    let painter = ui.painter();
    // Where the theme states that the fill follows the thumb: while the thumb travels, from the
    // frame it sets off in, the unchecked fill and over it the checked one from the track's
    // leading end to the thumb's far edge (kde-more.md K190); the track's line, as the thumb's, is
    // the switch's own at once.
    let edge = edge.unwrap_or(egui::Stroke::NONE);
    let follows = resolved.is_some_and(|r| r.switch.slide_fill == Some(SlideFill::BreezeTrack));
    // Elsewhere the whole track goes to its new look by the transition of the state it goes to,
    // wherever the thumb is, at once where that is none.
    let blend = resolved.filter(|_| !follows).and_then(|r| {
        let [rest, now] = [WidgetState::NONE, state].map(|state| r.switch.track(state));
        Motion::of(r, motion::way(&rest, &now), "").ok().flatten()
    });
    let blending = laid.response.id.with("native-theme-switch-track");
    let (fill, edge) = fade(ui.ctx(), blending, (fill, edge), blend);
    let hidden = egui::Stroke::new(edge.width, egui::Color32::TRANSPARENT);
    let fill = if position != target && follows {
        let under = ground.map(|ground| ground.blend(off));
        let [own_off, own_on] = own.tracks;
        let base = if own_off { under } else { *ground };
        let off = Some(faded(*ground, *ground, own_off, off));
        Outline::Box(track, radius).paint(painter, off, hidden, track_end);
        let mut reached = track;
        // the checked fill ends at the thumb's far edge, not as far within it as under a line
        let far = 0.5 * diameter + track_end * edge.width;
        if rtl {
            reached.set_left((centre.x - far).max(track.left()));
        } else {
            reached.set_right((centre.x + far).min(track.right()));
        }
        let on = Some(faded(base, under, own_on, on));
        Outline::Box(reached, radius).paint(painter, on, hidden, track_end);
        None
    } else {
        Some(fill)
    };
    let body = resolved.map(|r| r.switch.track(state)).unwrap_or_default();
    Outline::Box(track, radius).paint_part(painter, &body, fill, edge, (track_end, None));
    let marks = resolved.map_or_else(Vec::new, |r| marks::of(r, state, track, rtl));
    for mark in &marks {
        mark.paint(painter, |own, colour| {
            faded(on_track, on_ground, own, colour)
        });
    }
    let stroke = thumb_edge.unwrap_or(egui::Stroke::NONE);
    // the thumb's own layers in the switch's state (the 0.8.3 spec, E10): the outer ones under
    // it, the inner ones over it, nothing lying over a thumb; faded as the thumb is
    let knob = egui::Rect::from_center_size(centre, egui::Vec2::splat(diameter));
    let drawn = layers::Drawn::round(knob, thumb, stroke)
        .filled_to(
            thumb_end,
            part.as_ref().and_then(crate::indicator::line_inset),
        )
        .faded(ground.map(|_| alpha));
    if let Some(part) = &part {
        layers::paint_outer(ui, part, drawn);
    }
    let circle = Outline::Circle(centre, 0.5 * diameter);
    match &part {
        Some(part) => {
            circle.paint_part(ui.painter(), part, Some(thumb), stroke, (thumb_end, None));
        }
        None => circle.paint(ui.painter(), Some(thumb), stroke, thumb_end),
    }
    if let Some(part) = &part {
        layers::paint_inner(ui, part, drawn);
    }
    let mut parts = Parts::default();
    parts.push("track", track);
    parts.push(
        "thumb",
        egui::Rect::from_center_size(centre, egui::Vec2::splat(diameter)),
    );
    for mark in &marks {
        parts.push(mark.name, mark.rect);
    }
    let mut whole = track;
    if let Some(size) = label_size {
        // Against the stretching gap's atom where it lies between them, else the gap from the
        // track.
        let label = match (laid.rect(gap_id).filter(|_| stretched), label_at_left) {
            (Some(gap_rect), true) => crate::parts::text_before(gap_rect, 0.0, size),
            (Some(gap_rect), false) => crate::parts::text_after(gap_rect, 0.0, size),
            (None, true) => crate::parts::text_before(atom_rect, gap, size),
            (None, false) => crate::parts::text_after(atom_rect, gap, size),
        };
        whole = whole.union(label);
        parts.push("label", label.translate(egui::vec2(0.0, down)));
    }
    register_focus_container(ui.ctx(), laid.response.id, whole, ui.clip_rect());
    parts.store(ui.ctx(), laid.response.id);
    laid.response
}
