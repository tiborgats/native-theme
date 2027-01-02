//! `Checkbox`, `Radio` and `RadioGroup` (gpui-widgets spec §2.1, §2.2): gpui-base's
//! headless checkbox and radio, painted from `CheckboxWidget` and `RadioWidget`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AnyElement, App, Axis, Bounds, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    KeyDownEvent, Modifiers, MouseButton, ParentElement, PathBuilder, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, accesskit,
    canvas, div, fill, point, prelude::FluentBuilder as _, px, svg,
};
use gpui_base::{
    Checkbox as BaseCheckbox, Radio as BaseRadio, RadioGroup as BaseRadioGroup, spring,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, IconName, IconNamed as _, StyledExt as _,
};

use super::interaction::takes_tab;
use super::{KitDisabled, Part, PartBounds, ThemeSource, faded, finite, length, over, part_bounds};
use crate::Mapped;

/// The group name the indicator's hover style listens to: the whole row
/// (indicator and label) is the control the pointer hovers, as on the
/// platforms.
const HOVER_GROUP: &str = "native-theme-checkbox";

/// What a checkbox or a radio paints, per state, from `CheckboxWidget` or `RadioWidget`:
/// gpui-component sizes its own in rems and halves a disabled one's alpha, which no
/// theme reaches. The render reads only this; the tests check it leaf by leaf.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckboxLook {
    /// `checkbox.indicator(NONE).min_size[0]`: the square's side, or the circle's
    /// diameter (docs/platform-facts.md:984).
    pub indicator: Pixels,
    /// `radio.dot(NONE).min_size[0]`: the dot a selected radio draws, or
    /// `None` where the theme states none or a length that is not finite --
    /// the radio then draws the check box's mark (`mark_stroke`).
    pub dot: Option<Pixels>,
    /// `checkbox.indicator(NONE).corners` (a radio is round instead).
    pub radius: Pixels,
    /// `checkbox.indicator(NONE).stroke.width`; the widest side's where the
    /// theme states the line on some sides only (`border_sides`).
    pub border_width: Pixels,
    /// The line's width on each side, top, right, bottom, left, where the
    /// theme states it per side and the sides differ, a line on some sides
    /// only; `None` where `border_width` is every side's.
    pub border_sides: Option<[Pixels; 4]>,
    /// The indicator's fill in this state; of one with linear gradients what
    /// lies under them, transparent for gradients alone, which the widget
    /// paints over it.
    pub fill: Hsla,
    /// The fill while the pointer is over an enabled control: `hover_background` composited over
    /// the unchecked fill, or that fill where the theme states no hover, unchecked only (0.7.2
    /// states none checked); of a 0.8.0 theme, the fill resolved at `HOVER` and the checked state
    /// as it is, the rest fill unchecked where none, checked only where not the checked fill.
    pub hover_fill: Option<Hsla>,
    /// The indicator's border colour while the pointer is over the control:
    /// `hover_border_color`, for an enabled control, checked or not; `None`
    /// where the theme states none, and the border at rest stays.
    pub hover_border: Option<Hsla>,
    /// The indicator's border colour in this state.
    pub border: Hsla,
    /// The check mark's colour.
    pub mark: Hsla,
    /// `checkbox.checkmark(NONE).stroke_width`: the mark's line, or `None` where the
    /// theme states none or a length that is not finite -- the checkbox then
    /// draws gpui-component's `IconName::Check`, through the application's icon
    /// resolver (`set_icon_resolver`), as gpui-component's check box does.
    pub mark_stroke: Option<Pixels>,
    /// The side of the square a checkbox's mark is drawn in: the indicator
    /// inside `checkbox.indicator(NONE).padding` where the theme states it, and
    /// inside its border on a side it leaves unstated -- "checkmark fills
    /// indicator" (docs/platform-facts.md:1237, §2.5).
    pub mark_size: Pixels,
    /// Whether the theme states any side of `checkbox.indicator(NONE).padding`: the
    /// mark's box is then that square, where it is otherwise the box its
    /// line paints.
    pub mark_padded: bool,
    /// The label's colour.
    pub label: Hsla,
    /// `checkbox.label_gap`.
    pub label_gap: Pixels,
    /// The whole control's opacity: `checkbox.disabled_opacity` when
    /// disabled, on top of the disabled colours, else 1.
    pub opacity: f32,
    /// What the look made of `fill`, for the gradients over it.
    layers: LayerFade,
}

impl CheckboxLook {
    /// The look of a check box of a 0.8.0 theme, `checked` or not, `disabled`
    /// or not, each field at its home in `checkbox`
    /// ([`CheckboxLook::radio`] says where). An unstated hover leaves the
    /// unchecked fill at rest; a checked box is bordered in its checked
    /// stroke, an unchecked one in its stroke at rest; a stated hover stroke
    /// recolours the border under the pointer; a disabled control is faded by
    /// `checkbox.disabled_opacity` where the theme states one
    /// (docs/platform-facts.md §2.1.6), else its unruled parts upstream's way.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) where the theme leaves one of them
    /// unstated, states it in a form gpui cannot draw, or gives a length that
    /// is not finite (the widget then falls back to gpui-component's).
    pub fn of(r: &native_theme::ResolvedTheme, checked: bool, disabled: bool) -> Mapped<Self> {
        Self::sized(r, false, checked, disabled)
    }

    /// A radio's look of a 0.8.0 theme: the indicator's minimum width, an exact width being
    /// stated as its minimum and maximum, its fill at rest, checked, hovered
    /// where a rule states it for `HOVER`, and disabled where one states it
    /// for `DISABLED` (at the control's checked state), its stroke at rest
    /// (width, the unchecked control's colour), checked, hovered and disabled
    /// where a rule states it, and its padding, of `radio.indicator`; the dot's
    /// colour, `radio.dot(CHECKED).fill`; the label's colour at rest and
    /// disabled, `radio.label`; and `radio.label_gap` and
    /// `radio.disabled_opacity`. The fields 0.7.2 keeps for both controls in
    /// one place, the corner radius, the check mark's stroke and the dot's
    /// diameter, are read at their one home: `checkbox.indicator(NONE)
    /// .corners`, `checkbox.checkmark(NONE).stroke_width` and the minimum
    /// width of `radio.dot(NONE)`. A check box reads the same of `checkbox`,
    /// its mark's colour at `checkbox.checkmark(CHECKED).color`.
    ///
    /// # Errors
    ///
    /// As [`CheckboxLook::of`]'s.
    pub fn radio(r: &native_theme::ResolvedTheme, checked: bool, disabled: bool) -> Mapped<Self> {
        Self::sized(r, true, checked, disabled)
    }

    fn sized(
        r: &native_theme::ResolvedTheme,
        radio: bool,
        checked: bool,
        disabled: bool,
    ) -> Mapped<Self> {
        use crate::{
            control_line, fill as part_fill, icon_color, padding_of, radius, stated, stroke_color,
            text_color,
        };
        use native_theme::{IconStated, PartStated, StyleQuery, WidgetState};
        let at = |checkbox: &'static str, radio_home: &'static str| {
            if radio { radio_home } else { checkbox }
        };
        let indicator = |state: StyleQuery| {
            if radio {
                r.radio.indicator(state)
            } else {
                r.checkbox.indicator(state)
            }
        };
        let label = |state: StyleQuery| {
            if radio {
                r.radio.label(state)
            } else {
                r.checkbox.label(state)
            }
        };
        let rest = indicator(WidgetState::NONE.into());
        let on = indicator(WidgetState::CHECKED.into());
        let shown = if checked {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        };
        // 0.8.0 spec §2's two queries: the indicator's `bit` stated for `flag` at
        // `flag` alone or at the control's state asking `flag`.
        let ruled = |flag: WidgetState, bit| {
            [flag.into(), StyleQuery::new(flag | shown).asking(flag)]
                .into_iter()
                .any(|query| indicator(query).from_state.contains(bit))
        };
        let disabled_fill = if ruled(WidgetState::DISABLED, PartStated::FILL) {
            Some(painted_fill(
                &indicator((WidgetState::DISABLED | shown).into()),
                match (radio, checked) {
                    (false, false) => "checkbox.indicator(DISABLED).fill",
                    (false, true) => "checkbox.indicator(DISABLED|CHECKED).fill",
                    (true, false) => "radio.indicator(DISABLED).fill",
                    (true, true) => "radio.indicator(DISABLED|CHECKED).fill",
                },
            )?)
        } else {
            None
        };
        let hover_border = if ruled(WidgetState::HOVER, PartStated::STROKE) {
            Some(stroke_color(
                &indicator((WidgetState::HOVER | shown).into()),
                match (radio, checked) {
                    (false, false) => "checkbox.indicator(HOVER).stroke.color",
                    (false, true) => "checkbox.indicator(HOVER|CHECKED).stroke.color",
                    (true, false) => "radio.indicator(HOVER).stroke.color",
                    (true, true) => "radio.indicator(HOVER|CHECKED).stroke.color",
                },
            )?)
        } else {
            None
        };
        let mark = if radio {
            part_fill(
                &r.radio.dot(WidgetState::CHECKED),
                "radio.dot(CHECKED).fill",
            )?
        } else {
            let check = r.checkbox.checkmark(WidgetState::CHECKED);
            if !check.stated.contains(IconStated::COLOR) {
                return Err(crate::Unmapped("checkbox.checkmark(CHECKED).color"));
            }
            icon_color(&check)
        };
        let check = r.checkbox.checkmark(WidgetState::NONE);
        finite(
            Self::from_reads(
                &CheckboxReads {
                    indicator_width: stated(
                        rest.min_size[0],
                        at(
                            "checkbox.indicator(NONE).min_size[0]",
                            "radio.indicator(NONE).min_size[0]",
                        ),
                    )?,
                    unchecked: painted_fill(
                        &rest,
                        at(
                            "checkbox.indicator(NONE).fill",
                            "radio.indicator(NONE).fill",
                        ),
                    )?,
                    checked: painted_fill(
                        &on,
                        at(
                            "checkbox.indicator(CHECKED).fill",
                            "radio.indicator(CHECKED).fill",
                        ),
                    )?,
                    disabled_fill,
                    hover: hovered_fill(
                        &indicator((WidgetState::HOVER | shown).into()),
                        &on,
                        radio,
                        checked,
                        disabled,
                    )?,
                    border: stroke_color(
                        &on,
                        at(
                            "checkbox.indicator(CHECKED).stroke.color",
                            "radio.indicator(CHECKED).stroke.color",
                        ),
                    )?,
                    unchecked_border: stroke_color(
                        &rest,
                        at(
                            "checkbox.indicator(NONE).stroke.color",
                            "radio.indicator(NONE).stroke.color",
                        ),
                    )?,
                    hover_border,
                    mark,
                    label: text_color(
                        &label(shown.into()),
                        match (radio, checked) {
                            (false, false) => "checkbox.label(NONE).color",
                            (false, true) => "checkbox.label(CHECKED).color",
                            (true, false) => "radio.label(NONE).color",
                            (true, true) => "radio.label(CHECKED).color",
                        },
                    )?,
                    disabled_text: disabled_label(
                        &label(WidgetState::DISABLED.into()),
                        &label(
                            StyleQuery::new(WidgetState::DISABLED | shown)
                                .asking(WidgetState::DISABLED),
                        ),
                        match (radio, checked) {
                            (false, false) => "checkbox.label(DISABLED).color",
                            (false, true) => "checkbox.label(DISABLED|CHECKED).color",
                            (true, false) => "radio.label(DISABLED).color",
                            (true, true) => "radio.label(DISABLED|CHECKED).color",
                        },
                    )?,
                    disabled_opacity: own_opacity(r, radio),
                    kit: KitDisabled::of(r, own_opacity(r, radio)),
                    border_widths: control_line(
                        &rest,
                        at(
                            "checkbox.indicator(NONE).stroke.width",
                            "radio.indicator(NONE).stroke.width",
                        ),
                    )?
                    .1,
                    padding: padding_of(&rest),
                    dot: r.radio.dot(WidgetState::NONE).min_size[0],
                    radius: radius(
                        &r.checkbox.indicator(WidgetState::NONE),
                        "checkbox.indicator(NONE).corners",
                    )?,
                    mark_stroke: check
                        .stroke_width
                        .filter(|_| check.stated.contains(IconStated::STROKE_WIDTH)),
                    label_gap: if radio {
                        r.radio.label_gap
                    } else {
                        r.checkbox.label_gap
                    },
                    disabled_mark: if radio {
                        let dot = |state| r.radio.dot(state);
                        let asked = StyleQuery::new(DISABLED_CHECKED).asking(WidgetState::DISABLED);
                        if [WidgetState::DISABLED.into(), asked]
                            .into_iter()
                            .any(|query| dot(query).from_state.contains(PartStated::FILL))
                        {
                            Some(part_fill(&dot(asked), "radio.dot(DISABLED|CHECKED).fill")?)
                        } else {
                            None
                        }
                    } else {
                        checked_disabled_mark(
                            &r.checkbox.checkmark(WidgetState::DISABLED),
                            &r.checkbox.checkmark(
                                StyleQuery::new(DISABLED_CHECKED).asking(WidgetState::DISABLED),
                            ),
                        )?
                    },
                    disabled_border: if ruled(WidgetState::DISABLED, PartStated::STROKE) {
                        Some(stroke_color(
                            &indicator((WidgetState::DISABLED | shown).into()),
                            match (radio, checked) {
                                (false, false) => "checkbox.indicator(DISABLED).stroke.color",
                                (false, true) => {
                                    "checkbox.indicator(DISABLED|CHECKED).stroke.color"
                                }
                                (true, false) => "radio.indicator(DISABLED).stroke.color",
                                (true, true) => "radio.indicator(DISABLED|CHECKED).stroke.color",
                            },
                        )?)
                    } else {
                        None
                    },
                },
                checked,
                disabled,
            ),
            at("checkbox.indicator(NONE)", "radio.indicator(NONE)"),
        )
    }

    fn from_reads(c: &CheckboxReads, checked: bool, disabled: bool) -> Option<Self> {
        let enabled_fill = if checked { c.checked } else { c.unchecked };
        // Disabled, the fill a rule states for `DISABLED`; else
        // gpui-component's own disabled fill ([`KitDisabled`]).
        let (fill, layers) = match (disabled, c.disabled_fill) {
            (true, Some(fill)) => (fill, LayerFade::NONE),
            (true, None) => (c.kit.part(enabled_fill), c.kit.layers()),
            (false, _) => (enabled_fill, LayerFade::NONE),
        };
        let hover_fill = c.hover.or((!checked && !disabled).then_some(c.unchecked));
        let enabled_border = if checked {
            c.border
        } else {
            c.unchecked_border
        };
        // Disabled, the stroke a rule states for `DISABLED`; else
        // gpui-component's own disabled border: none round a checked box in
        // its own colour.
        let border = match (disabled, c.disabled_border) {
            (true, Some(border)) => border,
            (true, None) if checked => c.kit.line(enabled_fill, enabled_border),
            (true, None) => c.kit.part(enabled_border),
            (false, _) => enabled_border,
        };
        // And the mark and the label a rule states for it, else
        // gpui-component's own.
        let (mark, label) = if disabled {
            (
                c.disabled_mark
                    .unwrap_or_else(|| c.kit.on_fill(c.checked, c.mark)),
                c.disabled_text.unwrap_or_else(|| c.kit.part(c.label)),
            )
        } else {
            (c.mark, c.label)
        };
        let opacity = super::disabled_opacity_of(disabled, c.disabled_opacity);
        let hover_border = c.hover_border.filter(|_| !disabled);
        let indicator = length(c.indicator_width)?;
        let (border_width, border_sides) = super::line_widths(c.border_widths)?;
        let [top, right, bottom, left] = c.padding;
        let [top_line, right_line, bottom_line, left_line] = c.border_widths;
        let inset = |side: Option<f32>, line: f32| {
            side.filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(line)
        };
        let across = c.indicator_width - inset(left, left_line) - inset(right, right_line);
        let down = c.indicator_width - inset(top, top_line) - inset(bottom, bottom_line);
        let mark_size = length(across.min(down).max(0.0))?;
        let mark_padded = c.padding.iter().any(Option::is_some);
        Some(Self {
            indicator,
            dot: c.dot.and_then(length),
            radius: length(c.radius)?,
            border_width,
            border_sides,
            fill,
            hover_fill,
            hover_border,
            border,
            mark,
            mark_stroke: c.mark_stroke.and_then(length),
            mark_size,
            mark_padded,
            label,
            label_gap: length(c.label_gap)?,
            opacity,
            layers,
        })
    }

    /// This look faded as one control over `ground`, the colour it is drawn
    /// on: where [`opacity`](Self::opacity) is below 1, each colour composited
    /// over what lies under it -- the fill over `ground`, the border and the
    /// mark over the fill, the label over `ground` -- and faded by it over
    /// `ground`, the opacity then 1. As the platform that fades a disabled
    /// control by opacity fades it (docs/platform-facts.md §2.1.6, GNOME), so
    /// the mark is drawn on its fill and the pair fades over the page, where
    /// fading each part on its own would fade the mark over the faded fill.
    #[must_use]
    pub fn faded_over(self, ground: Hsla) -> Self {
        if self.opacity >= 1. {
            return self;
        }
        let a = self.opacity;
        let fill = over(ground, self.fill);
        Self {
            fill: faded(ground, ground, self.fill, a),
            border: faded(ground, fill, self.border, a),
            mark: faded(ground, fill, self.mark, a),
            label: faded(ground, ground, self.label, a),
            opacity: 1.,
            layers: self.layers.over(ground, a),
            ..self
        }
    }
}

/// The values a 0.8.0 constructor of [`CheckboxLook`] builds the look from: the
/// indicator's fills (the disabled one at the control's checked state, where
/// stated), its strokes, the mark's and the label's colours, and the sizes;
/// the padding top, right, bottom, left.
struct CheckboxReads {
    indicator_width: f32,
    unchecked: Hsla,
    checked: Hsla,
    disabled_fill: Option<Hsla>,
    hover: Option<Hsla>,
    border: Hsla,
    unchecked_border: Hsla,
    hover_border: Option<Hsla>,
    /// The stroke disabled (at the control's checked state), where a rule
    /// states it for `DISABLED`.
    disabled_border: Option<Hsla>,
    mark: Hsla,
    label: Hsla,
    /// The label disabled, where a rule states it for `DISABLED`.
    disabled_text: Option<Hsla>,
    disabled_opacity: Option<f32>,
    /// gpui-component's own treatment of the parts disabled that no rule
    /// states.
    kit: KitDisabled,
    /// The line's width on each side, top, right, bottom, left.
    border_widths: [f32; 4],
    padding: [Option<f32>; 4],
    dot: Option<f32>,
    radius: f32,
    mark_stroke: Option<f32>,
    label_gap: f32,
    /// The mark disabled (checked), where a rule states it for `DISABLED`.
    disabled_mark: Option<Hsla>,
}

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// The parts a checkbox and a radio share.
pub(super) struct Parts {
    id: ElementId,
    label: Option<SharedString>,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    observer: Option<PartBounds>,
    backdrop: Option<Hsla>,
    accessibility_label: Option<SharedString>,
    tab_stop: bool,
    tab_index: isize,
    style: StyleRefinement,
    /// Whether it reads its label with mnemonics (`Checkbox::mnemonics`,
    /// `Radio::mnemonics`).
    mnemonics: bool,
    /// Its label as written where it marked a character, for the line
    /// under the mark.
    written: Option<SharedString>,
    /// The part of its row past its text, which answers neither the
    /// pointer nor a click where it is set ([`beyond_text`]).
    outside: Outside,
    /// The radios of the group this radio is laid in, which it joins as it
    /// is drawn.
    group: Option<GroupRadios>,
}

/// A radio of a [`RadioGroup`] as it was last drawn.
struct GroupRadio {
    focus: FocusHandle,
    checked: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    /// Where its row was laid, once it was.
    place: Rc<Cell<Option<Bounds<Pixels>>>>,
}

/// A group's radios, in its order.
type GroupRadios = Rc<RefCell<Vec<GroupRadio>>>;

impl Parts {
    /// gpui-base's own tab order, a tab stop at index 0 (gpui-base 0.9.1 checkbox.rs:79-80,
    /// radio.rs:72-73); unused inside a [`RadioGroup`] (gpui-base 0.12.0 `src/radio.rs:203-218`).
    fn new(id: ElementId) -> Self {
        Self {
            id,
            label: None,
            checked: false,
            indeterminate: false,
            disabled: false,
            on_change: None,
            observer: None,
            backdrop: None,
            accessibility_label: None,
            tab_stop: true,
            tab_index: 0,
            style: StyleRefinement::default(),
            mnemonics: false,
            written: None,
            outside: Outside::default(),
            group: None,
        }
    }

    /// The character the label marks where it is read with mnemonics, the
    /// label then stripped of its marks.
    fn read_mark(&mut self) -> Option<char> {
        if !self.mnemonics {
            return None;
        }
        let label = self.label.take()?;
        self.label = Some(super::mnemonic::shown(&label, true));
        let mark = super::mnemonic::mark_of(&label);
        self.written = mark.map(|_| label);
        mark
    }

    /// Its label as shown, its lines `line_gap` apart, with the line under
    /// its mark where it reads mnemonics (`mnemonic::lined`).
    fn label_text(&self, label: SharedString, line_gap: Option<Pixels>, cx: &App) -> AnyElement {
        match &self.written {
            Some(written) => super::mnemonic::lined(
                written,
                super::paragraph::laid(label, line_gap, false, None, None),
                super::mnemonic::line_mode(cx),
                super::mnemonic::LabelOwner::CheckBox,
            ),
            None => super::paragraph::paragraph(label, line_gap),
        }
    }

    /// Offers the control, a radio button where `round`, to its window's
    /// mnemonics where its label marks `mark`: a check box toggled and
    /// focused, a radio button checked and focused, or each focused alone
    /// on its turn in a tie (K617, K618, K621, K647).
    fn offer(
        &self,
        mark: Option<char>,
        round: bool,
        focus: &gpui::FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) {
        use native_theme::fonts::{MnemonicControl, MnemonicControlKind, MnemonicEffect};

        let id = (self.id.clone(), "mnemonic");
        if mark.is_none() {
            return super::mnemonic::offer_in_box(id, !self.disabled, focus, window, cx);
        }
        let kind = if round {
            MnemonicControlKind::Radio {
                checked: self.checked,
            }
        } else {
            MnemonicControlKind::CheckBox
        };
        let control = MnemonicControl::new(mark, !self.disabled, true, kind);
        // Activating an indeterminate box requests `true`, as a click does.
        let next = self.indeterminate || !self.checked;
        let (change, own) = (self.on_change.clone(), focus.clone());
        let act: super::mnemonic::Act = Rc::new(move |effect, window, cx| {
            let value = match effect {
                MnemonicEffect::ToggleAndFocus => Some(next),
                MnemonicEffect::CheckAndFocus => Some(true),
                MnemonicEffect::Focus => None,
                _ => return,
            };
            own.focus(window, cx);
            if let (Some(value), Some(change)) = (value, &change) {
                change(&value, window, cx);
            }
        });
        super::mnemonic::offer(id, control, Some(focus), act, window, cx);
    }

    /// What a key does to the control, a radio button where `round`: it asks
    /// for the value a click would, a chosen radio button for none.
    fn by_key(&self, round: bool) -> impl Fn(&mut Window, &mut App) + 'static + use<> {
        let next = self.indeterminate || !self.checked;
        let change = self.on_change.clone().filter(|_| !round || next);
        move |window, cx| {
            if let Some(change) = &change {
                change(&next, window, cx);
            }
        }
    }

    /// The control drawn from the theme: the look `of` gives, faded as one
    /// over the backdrop the caller gave or the window's,
    /// `colors.window.background` ([`CheckboxLook::faded_over`]); its
    /// indicator, round when `round`, and its label in `checkbox.label`, in
    /// the row `base` builds from these parts and the row's focus handle --
    /// the control's headless primitive, styled as the row the pointer hovers
    /// and the focus ring follows, the caller's style refined onto it after
    /// the widget's own, as gpui-component refines its checkbox's
    /// (checkbox.rs:347). Without a native theme or a finite look it hands
    /// the parts back, for gpui-component's control. An indeterminate control
    /// takes the mixed look ([`CheckboxLook::mixed`]). The indicator leads, on the start edge of the
    /// layout direction (`LayoutDirection::global`), as gpui-component lays
    /// its checkbox out (checkbox.rs, `flex_row_dir`).
    fn render<E>(
        mut self,
        round: bool,
        window: &mut Window,
        cx: &mut App,
        base: impl FnOnce(Self, &gpui::FocusHandle) -> E,
    ) -> Result<E, Box<Self>>
    where
        E: Styled + ParentElement + InteractiveElement + IntoElement,
    {
        let mark = self.read_mark();
        let (checked, disabled) = (self.checked || self.indeterminate, self.disabled);
        let Some(theme) = ThemeSource::of(cx) else {
            return Err(Box::new(self));
        };
        let looks = if round {
            theme.look(|r| CheckboxLook::radio(r, checked, disabled))
        } else if self.indeterminate {
            theme.look(|r| CheckboxLook::mixed(r, disabled))
        } else {
            theme.look(|r| CheckboxLook::of(r, checked, disabled))
        };
        let font = if round {
            theme.label_font(
                |r| r.radio.label(native_theme::WidgetState::NONE),
                "radio.label(NONE)",
            )
        } else {
            theme.label_font(
                |r| r.checkbox.label(native_theme::WidgetState::NONE),
                "checkbox.label(NONE)",
            )
        };
        let ground = self.backdrop.or_else(|| theme.background());
        let (Some(look), Some(ground), Some(font)) = (looks, ground, font) else {
            return Err(Box::new(self));
        };
        let look = look.faded_over(ground);
        let (text, gap) = (font.text(), font.line_gap);
        let focus_handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        self.offer(mark, round, &focus_handle, window, cx);
        self.tab_stop &= takes_tab(cx);
        let place = self.group.take().map(|group| {
            let place = Rc::<Cell<Option<Bounds<Pixels>>>>::default();
            group.borrow_mut().push(GroupRadio {
                focus: focus_handle.clone(),
                checked: self.checked,
                disabled: self.disabled,
                on_change: self.on_change.clone(),
                place: place.clone(),
            });
            place
        });
        let focused = focus_handle.is_focused(window);
        let seen = super::focus_seen((self.id.clone(), "focus-visible"), focused, window, cx);
        // The indicator's own ring where stated, round it; the container's where stated, round
        // the row; where neither states one the global ring, round the row.
        let at = super::checked_disabled(checked, disabled);
        let part = move |r: &native_theme::ResolvedTheme, focus| {
            if round {
                r.radio.indicator(focus | at)
            } else {
                r.checkbox
                    .indicator(mixed_state(r, focus | at, self.indeterminate))
            }
        };
        let homes = if round {
            super::RingHomes::RADIO
        } else {
            super::RingHomes::CHECKBOX
        };
        let (indicator_ring, row_ring) =
            rings_drawn((&self.id, seen), part, homes, (round, at), window, cx);
        // Read again, and once more below for the line: the keyed states, of
        // the focus, of the two rings and of the line's clocks, each take `cx`
        // mutably.
        let theme = ThemeSource::of(cx);
        let corners = theme.and_then(|theme| container_corners(theme, round, at));
        let around = match theme {
            Some(ThemeSource::Next(r)) => Around::of(r, round, at),
            None => Around::default(),
        };
        let clocks = window
            .use_keyed_state((self.id.clone(), "focus-line"), cx, |_, _| {
                super::frame::Clocks::default()
            })
            .read(cx)
            .clone();
        let line = match ThemeSource::of(cx) {
            Some(ThemeSource::Next(r)) if around.lined => super::underline::Underline::fading(
                r,
                (seen.filter(|_| !disabled), at),
                if round {
                    super::RingHomes::RADIO_CONTAINER
                } else {
                    super::RingHomes::CHECKBOX_CONTAINER
                },
                |r, state| container(r, round, state),
                &clocks,
                window,
                cx,
            ),
            _ => None,
        };
        let label_box = super::underline::TextBox::default();
        let text = text.when(line.is_some(), |text| {
            text.child(super::underline::text_box(
                label_box.clone(),
                CHECKBOX_FOCUS_UNDERLINE_SELECTOR,
            ))
        });
        let line = line.filter(|_| self.label.is_some());
        let takes = super::button::gtk_button(cx)
            || super::button::winui_button(cx)
            || !round && super::button::qbutton(cx);
        let pressed = on_press(&self, takes, &focus_handle);
        // Under `QAbstractButton` a check box answers the pointer over its
        // indicator and its text alone (kde-more.md K1072).
        let text_at: Option<Rc<Cell<Option<Bounds<Pixels>>>>> =
            (!round && super::button::qbutton(cx)).then(Rc::default);
        let text = match &text_at {
            Some(at) => text.child(recorded_at(at.clone())),
            None => text,
        };
        let (indicator, label) =
            indicator_and_label(&self, &look, round, (text, gap), indicator_ring, window, cx);
        let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
        let beyond = text_at
            .filter(|_| label.is_some())
            .map(|at| beyond_text(at, self.outside.clone(), rtl));
        let (style, id) = (std::mem::take(&mut self.style), self.id.clone());
        let [top, right, bottom, left] = around.padding.map(px);
        let gtk = !disabled && super::button::gtk_button(cx);
        let by_key = self.by_key(round);
        let signs = (!round && !disabled && !self.indeterminate && super::button::winui_button(cx))
            .then(|| (checked, self.on_change.clone()));
        let row = space_pressed(id, base(self, &focus_handle), window, cx);
        let row = match signs {
            Some((checked, change)) => keypad_signs(row, checked, change, &focus_handle),
            None => row,
        };
        let row = if gtk {
            super::keys::claim(cx);
            super::button::acts_at_press(
                row.key_context(super::keys::LINK),
                &focus_handle,
                move |_, window, cx| by_key(window, cx),
            )
        } else {
            row
        };
        Ok(row
            .debug_selector(|| "native-checkbox-row".into())
            .group(HOVER_GROUP)
            .map(|row| gpui_base::LogicalStyledExt::flex_row_dir(row, cx))
            .items_center()
            .gap(look.label_gap)
            // The row the focus ring follows, as gpui-component rounds it
            // (checkbox.rs:343), or as the theme rounds the container.
            .rounded(px(f32::from(cx.theme().radius) / 2.))
            .when_some(corners, super::frame::rounded)
            .on_mouse_down(MouseButton::Left, pressed)
            .opacity(look.opacity)
            .relative()
            .pt(top)
            .pr(right)
            .pb(bottom)
            .pl(left)
            .when_some(around.min_size[0], |row, least| row.min_w(px(least)))
            .when_some(around.min_size[1], |row, least| row.min_h(px(least)))
            .children(
                around
                    .frame
                    .map(|frame| frame.absolute().top_0().left_0().size_full()),
            )
            .children(indicator)
            .children(label)
            .children(beyond)
            .children(place.map(recorded_at))
            .children(line.map(|line| line.painter(label_box, [px(0.); 4])))
            .refine_style(&style)
            // The ring follows the row, for a radio as for a checkbox, as
            // gpui-component's and the egui connector's do: last, over the indicator
            // and the label, and after the caller's refinement.
            .when_some(row_ring, |row, ring| ring.draw(row, window)))
    }
}

/// A box over the whole of its parent, a label or a radio's row, that hands
/// `at` the parent's bounds as it is laid out.
fn recorded_at(at: Rc<Cell<Option<Bounds<Pixels>>>>) -> impl IntoElement {
    canvas(move |bounds, _, _| at.set(Some(bounds)), |_, (), _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

/// A box over the whole of its parent, a check box's row, that sets
/// `outside` to the part of the row past the end of its text, the label
/// `text` was laid at ([`recorded_at`], laid out before it): there the box
/// is neither hovered nor pressed and a click does not toggle it, and the
/// press goes on to what lies under the row (kde-more.md K1072: past the
/// text, inside the widget, the away look and no toggle). The text's end is
/// its right one, its left one right to left (`rtl`).
fn beyond_text(
    text: Rc<Cell<Option<Bounds<Pixels>>>>,
    outside: Outside,
    rtl: bool,
) -> impl IntoElement {
    canvas(
        move |row, _, _| {
            let past = text.get().map(|text| {
                if rtl {
                    Bounds::from_corners(row.origin, point(text.left(), row.bottom()))
                } else {
                    Bounds::from_corners(point(text.right(), row.top()), row.bottom_right())
                }
            });
            outside.set(past.filter(|past| past.size.width > px(0.)));
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The debug selector of the box laid over a check box's or radio's label
/// while the line of its focus is drawn under it, the label's own
/// ([`Underline`](super::underline::Underline), native-theme
/// `FocusKind::Underline`: kde-breeze's, kde-more.md K205).
pub(crate) const CHECKBOX_FOCUS_UNDERLINE_SELECTOR: &str = "native-checkbox-focus-underline";

/// The part a whole check box is, or a radio where `round`.
fn container(
    r: &native_theme::ResolvedTheme,
    round: bool,
    state: native_theme::WidgetState,
) -> native_theme::PartStyle {
    if round {
        r.radio.container(state)
    } else {
        r.checkbox.container(state)
    }
}

/// What a check box's or radio's container gives its row.
#[derive(Default)]
struct Around {
    /// The room round the indicator and the label, top, right, bottom,
    /// left: the stated padding inside the container's line, none unstated.
    padding: [f32; 4],
    /// The row's least width and height, finite.
    min_size: [Option<f32>; 2],
    /// Its own fill, line and shadow, where the theme states one.
    frame: Option<PartFrame>,
    /// Whether the theme states a focus of its own for it.
    lined: bool,
}

impl Around {
    fn of(r: &native_theme::ResolvedTheme, round: bool, state: native_theme::WidgetState) -> Self {
        use native_theme::PartStated;
        let home = if round {
            "radio.container"
        } else {
            "checkbox.container"
        };
        let part = container(r, round, state);
        let drawn = PartStated::FILL | PartStated::STROKE | PartStated::SHADOWS;
        Self {
            padding: super::frame::padding_inside(&part, [0.; 4], home),
            min_size: part.min_size.map(|least| least.filter(|v| v.is_finite())),
            frame: part
                .stated
                .intersects(drawn)
                .then(|| PartFrame::new(&part, home).ok())
                .flatten(),
            lined: part.stated.contains(PartStated::FOCUS),
        }
    }
}

/// gpui-component's check mark, the Lucide `check` icon it draws as
/// `IconName::Check` (gpui-kit-assets 0.9.1 `assets/icons/check.svg`,
/// `M20 6 9 17l-5-5`): a polyline through these points of its view box,
/// round-capped and round-joined (`stroke-linecap`, `stroke-linejoin`).
const CHECK_POINTS: &[(f32, f32)] = &[(20., 6.), (9., 17.), (4., 12.)];

/// gpui-component's mixed mark, the Lucide `minus` icon it draws as
/// `IconName::Minus` for an indeterminate checkbox (gpui-component 0.10.0
/// checkbox.rs:370; gpui-kit-assets 0.10.0 `assets/icons/minus.svg`,
/// `M5 12h14`, round-capped): a line through these points of the same
/// view box.
const MINUS_POINTS: &[(f32, f32)] = &[(5., 12.), (19., 12.)];

/// The side of those icons' view box (`viewBox="0 0 24 24"`).
const CHECK_VIEW_BOX: f32 = 24.;

/// A checked disabled box's mark, `checked`
/// (`checkbox.checkmark(DISABLED|CHECKED)`, asking `DISABLED`), where a rule
/// states the mark's colour for `DISABLED` by 0.8.0 spec §2's two queries (`from_state`):
/// at `DISABLED` alone (`disabled`) or at `checked`; `None` where none does.
///
/// # Errors
///
/// [`crate::Unmapped`] where a rule states it for `DISABLED` but the
/// checked disabled mark's colour is unstated.
pub(super) fn checked_disabled_mark(
    disabled: &native_theme::IconStyle,
    checked: &native_theme::IconStyle,
) -> Mapped<Option<Hsla>> {
    use native_theme::IconStated;
    if ![disabled, checked]
        .iter()
        .any(|mark| mark.from_state.contains(IconStated::COLOR))
    {
        return Ok(None);
    }
    if !checked.stated.contains(IconStated::COLOR) {
        return Err(crate::Unmapped(
            "checkbox.checkmark(DISABLED|CHECKED).color",
        ));
    }
    Ok(Some(crate::icon_color(checked)))
}

/// A disabled, checked control's state.
const DISABLED_CHECKED: native_theme::WidgetState =
    native_theme::WidgetState::DISABLED.union(native_theme::WidgetState::CHECKED);

/// The opacity the theme `r` fades a disabled check box by, or a `radio`.
fn own_opacity(r: &native_theme::ResolvedTheme, radio: bool) -> Option<f32> {
    if radio {
        r.radio.disabled_opacity
    } else {
        r.checkbox.disabled_opacity
    }
}

/// A disabled check box's or radio's label, `label` the label at the
/// disabled control's state asking `DISABLED`, `alone` the one at `DISABLED`
/// alone, its home `home`: `label`'s where a rule states its colour for
/// `DISABLED` by 0.8.0 spec §2's two queries (`from_state`); `None` where none
/// does.
fn disabled_label(
    alone: &native_theme::TextStyle,
    label: &native_theme::TextStyle,
    home: &'static str,
) -> Mapped<Option<Hsla>> {
    use native_theme::TextStated;
    [alone, label]
        .iter()
        .any(|text| text.from_state.contains(TextStated::COLOR))
        .then(|| crate::text_color(label, home))
        .transpose()
}

/// The fill an enabled check box or radio, `checked` or not, draws under the
/// pointer, where a rule states one: its indicator's at `HOVER` and the
/// control's checked state (`hovered`), the fill the engine resolves there in
/// rule order (0.8.0 spec §3); checked, none where that is the checked fill (`on`'s),
/// which then does not change under the pointer. `None` disabled.
fn hovered_fill(
    hovered: &native_theme::PartStyle,
    on: &native_theme::PartStyle,
    radio: bool,
    checked: bool,
    disabled: bool,
) -> Mapped<Option<Hsla>> {
    let hover = painted_state_fill(
        hovered,
        match (radio, checked) {
            (false, false) => "checkbox.indicator(HOVER).fill",
            (false, true) => "checkbox.indicator(HOVER|CHECKED).fill",
            (true, false) => "radio.indicator(HOVER).fill",
            (true, true) => "radio.indicator(HOVER|CHECKED).fill",
        },
    )?;
    if disabled || !checked {
        return Ok(hover.filter(|_| !disabled));
    }
    let rest = painted_fill(
        on,
        if radio {
            "radio.indicator(CHECKED).fill"
        } else {
            "checkbox.indicator(CHECKED).fill"
        },
    )?;
    Ok(hover.filter(|hover| *hover != rest))
}

/// The state a check box whose focus, checked and disabled flags are `at`
/// queries its indicator at for its focus ring: while `mixed`,
/// `INDETERMINATE` in place of `CHECKED` where a rule states the ring for
/// `INDETERMINATE` by 0.8.0 spec §2's two queries (`from_state`: at `INDETERMINATE`
/// alone, or at that state asking it), as [`CheckboxLook::mixed`]
/// reads the look; else `at`, the checked box's, as gpui-component draws a
/// mixed box as a checked one (gpui-component 0.10.0 checkbox.rs:354-358;
/// 0.8.0 spec §10, rule 0).
pub(super) fn mixed_state(
    r: &native_theme::ResolvedTheme,
    at: native_theme::WidgetState,
    mixed: bool,
) -> native_theme::WidgetState {
    use native_theme::{PartStated, StyleQuery, WidgetState};
    const MIXED: WidgetState = WidgetState::INDETERMINATE;
    let state = at.difference(WidgetState::CHECKED) | MIXED;
    let ruled = [MIXED.into(), StyleQuery::new(state).asking(MIXED)]
        .into_iter()
        .any(|query| {
            r.checkbox
                .indicator(query)
                .from_state
                .contains(PartStated::FOCUS)
        });
    if mixed && ruled { state } else { at }
}

/// The rings the check box `id`, or a radio where `round`, draws in this
/// frame, `seen` its focus: [`rings`]'s, each on its way in or out where the
/// theme states a transition for it.
fn rings_drawn(
    (id, seen): (&gpui::ElementId, Option<bool>),
    part: impl Fn(&native_theme::ResolvedTheme, native_theme::WidgetState) -> native_theme::PartStyle,
    homes: super::RingHomes,
    at: (bool, native_theme::WidgetState),
    window: &mut Window,
    cx: &mut App,
) -> (Option<super::FocusRing>, Option<super::FocusRing>) {
    let [own, row] = ["focus-ring", "row-focus-ring"]
        .map(|ring| super::ring_fade::RingFade::of((id.clone(), ring), window, cx));
    let (own_ring, row_ring) = match (ThemeSource::of(cx), seen) {
        (Some(theme), Some(by_key)) => rings(theme, by_key, part, homes, at),
        _ => (None, None),
    };
    (
        own.drawn(own_ring, window, cx),
        row.drawn(row_ring, window, cx),
    )
}

/// The rings a focused check box, or a radio where `round`, draws at the
/// state `at`, its focus `by_key` or not: round its indicator, `part` at
/// `homes`, the one the theme states for it, and round its row the one it
/// states for the container. Where it states a focus for neither, the
/// theme's own ring goes round the row.
fn rings(
    theme: ThemeSource<'_>,
    by_key: bool,
    part: impl Fn(&native_theme::ResolvedTheme, native_theme::WidgetState) -> native_theme::PartStyle,
    homes: super::RingHomes,
    (round, at): (bool, native_theme::WidgetState),
) -> (Option<super::FocusRing>, Option<super::FocusRing>) {
    let ThemeSource::Next(r) = theme;
    let whole = |r: &native_theme::ResolvedTheme, focus: native_theme::WidgetState| {
        container(r, round, focus | at)
    };
    let whole_homes = if round {
        super::RingHomes::RADIO_CONTAINER
    } else {
        super::RingHomes::CHECKBOX_CONTAINER
    };
    let trigger = super::OwnTrigger::KeyboardOnly;
    let own = super::states_own_focus(r, by_key, &part);
    let round_row = !own || super::states_own_focus(r, by_key, whole);
    (
        own.then(|| theme.ring(by_key, trigger, &part, homes))
            .flatten(),
        round_row
            .then(|| theme.ring(by_key, trigger, whole, whole_homes))
            .flatten(),
    )
}

/// The corners of the container of a check box, or of a radio where `round`,
/// at the state `at`, top left, top right, bottom right, bottom left: the
/// stated ones; square where the theme states a ring for the container and
/// no corners, its ring's then the offset round; `None` elsewhere, the row
/// rounded as gpui-component rounds it.
fn container_corners(
    theme: ThemeSource<'_>,
    round: bool,
    at: native_theme::WidgetState,
) -> Option<[f32; 4]> {
    let ThemeSource::Next(r) = theme;
    let part = container(r, round, at);
    let home = if round {
        "radio.container.corners"
    } else {
        "checkbox.container.corners"
    };
    if part.stated.contains(native_theme::PartStated::CORNERS) {
        return super::ring_corners(&part.corners, home).ok();
    }
    let ringed = [false, true].into_iter().any(|by_key| {
        let focused = container(r, round, super::focus_state(by_key) | at);
        focused.stated.contains(native_theme::PartStated::FOCUS)
            && focused
                .focus
                .is_some_and(|f| f.kind == native_theme::FocusKind::Ring)
    });
    ringed.then_some([0.0; 4])
}

/// Where the theme states a focus for the container of a check box, or of a
/// radio where `round`, that neither the ring round the row nor the line
/// under its label can draw, its home.
fn container_focus_unmapped(
    r: &native_theme::ResolvedTheme,
    round: bool,
) -> Option<crate::Unmapped> {
    use native_theme::{FocusKind, PartStated, Stroke};
    let homes = if round {
        super::RingHomes::RADIO_CONTAINER
    } else {
        super::RingHomes::CHECKBOX_CONTAINER
    };
    [false, true].into_iter().find_map(|by_key| {
        let part = container(r, round, super::focus_state(by_key));
        if !part.stated.contains(PartStated::FOCUS) {
            return None;
        }
        let f = part.focus.as_deref()?;
        match (f.kind, &f.stroke) {
            (FocusKind::Underline, Stroke::None | Stroke::Uniform { .. }) => None,
            (FocusKind::Underline, _) => Some(crate::Unmapped(homes.stroke)),
            _ => super::part_ring_unmapped(r, &part, homes),
        }
    })
}

/// gpui-component's mark, the polyline through `points` of its icon's view
/// box ([`CHECK_POINTS`], [`MINUS_POINTS`]), in a `size` square, its line
/// `stroke` wide in `colour`, faded to `opacity`: the polyline scaled to the
/// box and stroked at the width the theme states, where the icon file
/// strokes it at its own two view-box units. Its round caps and joins are
/// discs as wide as the line on the points.
fn stroked_check(
    points: &'static [(f32, f32)],
    size: Pixels,
    stroke: Pixels,
    colour: Hsla,
    opacity: f32,
) -> AnyElement {
    let colour = Hsla {
        a: colour.a * opacity,
        ..colour
    };
    let mark = canvas(
        move |bounds: Bounds<Pixels>, _, _| bounds,
        move |_, bounds, window, _| {
            if opacity <= 0. {
                return;
            }
            let scale = f32::from(size) / CHECK_VIEW_BOX;
            let at = |(x, y): (f32, f32)| {
                point(
                    px(f32::from(bounds.origin.x) + x * scale),
                    px(f32::from(bounds.origin.y) + y * scale),
                )
            };
            let mut path = PathBuilder::stroke(stroke);
            if let [first, rest @ ..] = points {
                path.move_to(at(*first));
                for p in rest {
                    path.line_to(at(*p));
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, colour);
            }
            let r = f32::from(stroke) / 2.;
            for p in points {
                let c = at(*p);
                window.paint_quad(
                    fill(
                        Bounds::new(
                            point(px(f32::from(c.x) - r), px(f32::from(c.y) - r)),
                            gpui::size(stroke, stroke),
                        ),
                        colour,
                    )
                    .corner_radii(px(r)),
                );
            }
        },
    )
    .size_full();
    div()
        .size(size)
        .flex_none()
        .debug_selector(|| "native-checkbox-mark".into())
        .child(mark)
        .into_any_element()
}

/// The box `stroked_check` paints through `points` in a `size` square with
/// a line `stroke` wide, as (left, top, width, height) in that square: its
/// points scaled to the square, and half the line round them, where its
/// round caps and joins reach.
fn stroked_check_bounds(points: &[(f32, f32)], size: f32, stroke: f32) -> (f32, f32, f32, f32) {
    let scale = size / CHECK_VIEW_BOX;
    let (mut left, mut top, mut right, mut bottom) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in points {
        left = left.min(x);
        top = top.min(y);
        right = right.max(x);
        bottom = bottom.max(y);
    }
    let r = stroke / 2.;
    (
        left * scale - r,
        top * scale - r,
        (right - left) * scale + stroke,
        (bottom - top) * scale + stroke,
    )
}

/// `row`, a check box's, radio's or switch's focused element, made to act on
/// Space alone, on the key's release: Qt's buttons press with Space and
/// Select, and Enter goes on to the dialog's default button (kde-more.md
/// K177, K234); they act at the release (K1071). gpui turns
/// the release of Enter or Space on a focused element into a click (gpui 0.3.0
/// `elements/div.rs`, `Interactivity::paint`, which clicks only where the
/// event's default is not prevented); the release of Enter has its default
/// prevented here, in the capture phase, so no click follows, while both
/// its press and its release go on to the listeners round the control.
/// gpui names no Select key, so Select is not answered. Only where the
/// theme states it (`alone`, [`super::button::qbutton`], and WinUI 3's, whose
/// Enter does nothing to these three, [`super::button::winui_button`]);
/// elsewhere `row` is handed back, acting on Enter and Space as gpui-base's
/// controls do.
pub(super) fn space_only<E: InteractiveElement>(row: E, alone: bool) -> E {
    if !alone {
        return row;
    }
    row.capture_key_up(|event, window, _| {
        let stroke = &event.keystroke;
        if stroke.key == "enter" && !stroke.modifiers.modified() {
            window.prevent_default();
        }
    })
}

/// `row`, the focused element of the check box or radio keyed `id`, made
/// to act on Space alone ([`space_only`]) and held down while Space is
/// held, acting at its release, and lifted without acting by Escape or by
/// the focus leaving (all-lanes item 8; K177, K166; the release and the focus
/// leaving K1071, Escape a push button's K1059), in WinUI by any other key: its indicator is drawn pressed meanwhile
/// ([`indicator_and_label`]). Only where the theme states Qt's or WinUI's
/// `button.interaction` ([`Holder`](super::button::Holder)); elsewhere `row` is
/// handed back as gpui-base's.
fn space_pressed<E: InteractiveElement>(
    id: ElementId,
    row: E,
    window: &mut Window,
    cx: &mut App,
) -> E {
    let Some(holder) = super::button::Holder::of(false, cx) else {
        return row;
    };
    let focus = window
        .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let focused = focus.is_focused(window);
    let (hold, _) = super::button::space_hold((id, "space"), focused, true, window, cx);
    super::button::held_row(space_only(row, true), holder, &hold, &focus)
}

/// `row`, the focused element of a check box of two states, `checked` now,
/// that the keypad's `+` checks and its `-` unchecks at the key's press,
/// where the theme states WinUI 3's buttons (native-theme
/// `ButtonInteraction::WinUiButton`). gpui names the keypad's keys `add` and
/// `subtract` on Linux; on Windows and macOS it names them as the main
/// keyboard's (gpui_platform_windows 0.3.0 `keyboard.rs`,
/// `get_key_from_vkey`), so there those act too.
fn keypad_signs<E: InteractiveElement>(
    row: E,
    checked: bool,
    change: Option<ChangeHandler>,
    focus: &FocusHandle,
) -> E {
    let own = focus.clone();
    row.on_key_down(move |event: &KeyDownEvent, window, cx| {
        let stroke = &event.keystroke;
        let next = match stroke.key.as_str() {
            "add" => true,
            "subtract" => false,
            "+" if cfg!(not(target_os = "linux")) => true,
            "-" if cfg!(not(target_os = "linux")) => false,
            _ => return,
        };
        if stroke.modifiers.modified() || event.is_held || !own.is_focused(window) {
            return;
        }
        cx.stop_propagation();
        if let Some(change) = change.as_ref().filter(|_| next != checked) {
            change(&next, window, cx);
        }
    })
}

use super::frame::{
    Crossing, FramePointer, LayerFade, Motion, Outside, Passes, painted_fill, painted_state_fill,
    pointer_area,
};
use super::{FrameParts, Mark, PartFrame};
use native_theme::MarkShape;

/// What a check box or a radio draws from its theme beside its
/// [`CheckboxLook`], read before the control's keyed states take the app.
#[derive(Default)]
struct Drawn {
    /// An enabled control's indicator, `PartFrame::answering` the whole
    /// row's pointer (kde-more.md K111; Qt's click rectangle, box and label);
    /// a disabled one's, answering no pointer, where it fades its check as an
    /// enabled one ([`fades_disabled`]); `None` for any other disabled
    /// control, where the look's own box is drawn, faded as one where the
    /// theme fades it, and where the frame is not mapped.
    frame: Option<PartFrame>,
    /// A disabled control's box in the look's colours ([`still_box`]);
    /// `None` enabled, for a disabled one drawn in `frame`, and where the
    /// frame is not mapped.
    still: Option<PartFrame>,
    /// The theme's mark (`marks.check`, `marks.mixed`) for a check box, its
    /// size and its stroke: `checkbox.checkmark`'s where stated, else the
    /// look's; `None` where the theme states no shape, or a line's width
    /// is unknown, and the toolkit's glyph is drawn.
    mark: Option<(MarkShape, Pixels, Pixels)>,
    /// How a check box's mark appears from unchecked, where the theme states
    /// `checkbox.check_reveal` `DrawnAlong` (kde-breeze, K178): drawn along
    /// its line and faded in over the indicator's `transition` (K52), at
    /// once when it goes and between partly checked and checked; whole and
    /// gone at once where the reveal is unstated beside a stated transition
    /// (adwaita, gnome-rows.md GN-92.9); `None` for a radio and where the
    /// transition is unstated, and gpui-component's opacity spring stays.
    mark_motion: Option<Option<Motion>>,
    /// Whether the mark comes in a time of its own
    /// (`checkbox.check_reveal_transition`, WinUI's): whole in opacity from
    /// its first frame, a partly checked one's at once, and gone with the
    /// box's fill.
    mark_apart: bool,
    /// How a radio's dot grows and shrinks, where the theme states
    /// `radio.dot_reveal` `BreezeGrow` (K53, K179): over `radio.dot`'s
    /// `transition` at the state it goes to; whole and gone at once where
    /// that transition takes no time (adwaita, gnome-rows.md GN-92.8);
    /// `None` where neither holds, and gpui-component's opacity spring
    /// stays.
    dot_motion: Option<Option<Motion>>,
    /// How a check box's or radio's check comes and goes: the indicator's
    /// `transition` checked, then unchecked; for a disabled one at once but
    /// where it fades as an enabled one ([`fades_disabled`]).
    check_motion: [Option<Motion>; 2],
    /// The box unchecked, whose line is drawn while the check changes
    /// ([`PartFrame::line_of`]; K179 for the radio's circle), where no
    /// `passes` draw it; `None` where the frame is not mapped, and where the
    /// theme states no `checkbox.check_reveal` for a check box or no
    /// `radio.dot_reveal` for a radio, whose line then changes with its
    /// fill.
    off: Option<PartFrame>,
    /// The passes the box is painted in, settled, where the theme states the
    /// indicator's fades; else the frame's looks are drawn.
    passes: Option<Passes>,
    /// The state of a control that is on, `CHECKED` or `INDETERMINATE`, as
    /// the indicator is read at it; of one that is off, `CHECKED`.
    on_state: native_theme::WidgetState,
}

impl Drawn {
    fn of(
        r: &native_theme::ResolvedTheme,
        parts: &Parts,
        round: bool,
        look: &CheckboxLook,
        pointer: &FramePointer,
        held: bool,
    ) -> Self {
        use native_theme::{Corners, PartStated, WidgetState};
        let mixed = parts.indeterminate && !round;
        let on_state = if mixed
            && r.checkbox
                .indicator(WidgetState::INDETERMINATE)
                .from_state
                .intersects(PartStated::FILL | PartStated::STROKE)
        {
            WidgetState::INDETERMINATE
        } else {
            WidgetState::CHECKED
        };
        let on = parts.checked || parts.indeterminate;
        let state = if on { on_state } else { WidgetState::NONE };
        let indicator = |s: WidgetState| {
            if round {
                let mut part = r.radio.indicator(s);
                part.corners = Corners::pill();
                part.stated |= PartStated::CORNERS;
                part
            } else {
                r.checkbox.indicator(s)
            }
        };
        let home = if round {
            "radio.indicator"
        } else {
            "checkbox.indicator"
        };
        let at = super::checked_disabled(false, parts.disabled);
        let faded_off = parts.disabled && fades_disabled(r, round);
        // Pressed while Space is held on it ([`space_pressed`]), else as the
        // pointer has it; a disabled box that fades its check answers no
        // pointer.
        let frame = if parts.disabled {
            faded_off
                .then(|| PartFrame::new(&indicator(at | state), home).ok())
                .flatten()
        } else {
            let id = (parts.id.clone(), "indicator");
            let parts = if held {
                FrameParts::held(state, indicator)
            } else {
                FrameParts::of(state, indicator)
            };
            PartFrame::answering(id, &parts, home)
                .ok()
                .map(|frame| frame.sharing(pointer))
        };
        let still = (parts.disabled && !faded_off)
            .then(|| still_box(&indicator(at | state), home, look, round))
            .flatten();
        let mark = theme_mark(r, round, mixed, at | on_state, look);
        let reveals = r.checkbox.check_reveal.is_some();
        let apart = r
            .checkbox
            .check_reveal_transition
            .filter(|_| reveals && !round);
        let mark_motion = match apart {
            Some(stated) => Some(Motion::drawn(Some(stated)).filter(|_| on && !mixed)),
            None => indicator(at | on_state)
                .transition
                .filter(|_| !round)
                .map(|stated| {
                    if on && reveals {
                        Motion::of(Some(stated)).flatten()
                    } else {
                        None
                    }
                }),
        };
        let dot_state = if parts.checked {
            at | WidgetState::CHECKED
        } else {
            at
        };
        let dot = r.radio.dot(dot_state);
        let grows = r.radio.dot_reveal == Some(native_theme::DotReveal::BreezeGrow);
        let dot_motion = dot
            .transition
            .filter(|t| grows || (t.duration_ms == 0 && t.delay_ms == 0))
            .map(|_| Motion::of_part(&dot).flatten());
        let check_motion = [at | on_state, at].map(|s| {
            Motion::drawn(indicator(s).transition).filter(|_| !parts.disabled || faded_off)
        });
        let pressed = if held {
            WidgetState::PRESSED
        } else {
            WidgetState::NONE
        };
        let passes = Passes::of(r, round, at | state | pressed);
        // Breeze's box keeps its unchecked line while the check comes or
        // goes, where the theme states the check's reveal (a check box's)
        // by the box's own fade or the dot's (a radio's, K179).
        let breeze_line = if round {
            grows
        } else {
            reveals && apart.is_none()
        };
        let off = (!parts.disabled && passes.is_none() && breeze_line)
            .then(|| {
                let id = (parts.id.clone(), "indicator-off");
                PartFrame::answering(id, &FrameParts::of(at, indicator), home).ok()
            })
            .flatten();
        Self {
            passes,
            on_state,
            frame,
            still,
            mark,
            mark_motion,
            mark_apart: apart.is_some(),
            dot_motion,
            check_motion,
            off,
        }
    }
}

/// Whether a disabled check box (a radio where `round`) of the theme `r`
/// fades its check as an enabled one, as KDE's does (kde-more.md K319: the
/// fill and the mark in the Disabled group's colours, settled at 103 to
/// 131 ms, the mark dropped at once on unchecking as K318's): where the
/// theme states the indicator's fades, whose passes then paint the box
/// ([`Passes`]), its fill for `DISABLED`, and no opacity below 1 that fades
/// the control as one ([`CheckboxLook::faded_over`]).
fn fades_disabled(r: &native_theme::ResolvedTheme, round: bool) -> bool {
    use native_theme::{PartStated, WidgetState};
    let (rest, disabled, opacity) = if round {
        (
            r.radio.indicator(WidgetState::NONE),
            r.radio.indicator(WidgetState::DISABLED),
            r.radio.disabled_opacity,
        )
    } else {
        (
            r.checkbox.indicator(WidgetState::NONE),
            r.checkbox.indicator(WidgetState::DISABLED),
            r.checkbox.disabled_opacity,
        )
    };
    rest.stated_fades().is_some()
        && disabled.from_state.contains(PartStated::FILL)
        && !matches!(opacity, Some(a) if a < 1.0)
}

/// The theme's mark of a check box at `state` (`marks.check`, `marks.mixed`
/// where `mixed`), its size and its stroke: `checkbox.checkmark`'s where
/// stated, else `look`'s; `None` for a radio, where the theme states no
/// shape, or where a line's width is unknown.
fn theme_mark(
    r: &native_theme::ResolvedTheme,
    round: bool,
    mixed: bool,
    state: native_theme::WidgetState,
    look: &CheckboxLook,
) -> Option<(MarkShape, Pixels, Pixels)> {
    let shape = if mixed {
        &r.marks.mixed
    } else {
        &r.marks.check
    };
    let shape = shape.as_ref().filter(|_| !round)?;
    sized_mark(r, shape, state, look)
}

/// `shape` as a check box's mark at `state`, with its size and its stroke,
/// as [`theme_mark`] says.
fn sized_mark(
    r: &native_theme::ResolvedTheme,
    shape: &MarkShape,
    state: native_theme::WidgetState,
    look: &CheckboxLook,
) -> Option<(MarkShape, Pixels, Pixels)> {
    use native_theme::IconStated;
    let check = r.checkbox.checkmark(state);
    let size = if check.stated.contains(IconStated::SIZE) {
        length(check.size)?
    } else {
        look.mark_size
    };
    let stroke = match (shape, check.stroke_width) {
        (_, Some(width)) if check.stated.contains(IconStated::STROKE_WIDTH) => length(width)?,
        (MarkShape::Lines { .. }, _) => look.mark_stroke?,
        _ => px(0.),
    };
    Some((shape.clone(), size, stroke))
}

/// A check box's or radio's mark in `look`: a radio's dot `dot_now` (its
/// size and opacity) where `look` has a dot, else the theme's `themed` mark
/// at `opacity`, drawn along its line to `share`, else gpui-component's
/// glyph (a dash where `indeterminate`).
fn mark_element(
    look: &CheckboxLook,
    round: bool,
    themed: Option<(MarkShape, Pixels, Pixels)>,
    indeterminate: bool,
    dot_now: impl FnOnce(Pixels) -> (Pixels, f32),
    (opacity, share): (f32, f32),
    cx: &App,
) -> AnyElement {
    let (points, icon) = if indeterminate {
        (MINUS_POINTS, IconName::Minus)
    } else {
        (CHECK_POINTS, IconName::Check)
    };
    match (look.dot.filter(|_| round), themed) {
        // A radio's dot, `radio_dot_diameter` across, centred in the circle
        // (docs/platform-facts.md:1241, §2.5).
        (Some(dot), _) => {
            let (size, opacity) = dot_now(dot);
            div()
                .size(dot)
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .debug_selector(|| "native-radio-dot".into())
                .child(
                    div()
                        .size(size)
                        .flex_none()
                        .rounded_full()
                        .when(opacity > 0., |mark| mark.bg(look.mark).opacity(opacity)),
                )
                .into_any_element()
        }
        // The theme's own mark, in a square of the check mark's size laid
        // over the box's middle, so a mark of the box's size lies on the
        // box's outer edge, where Breeze counts its points (K36, K37).
        (None, Some((shape, size, stroke))) => div()
            .flex_none()
            .size(look.mark_size.max(size))
            .flex()
            .items_center()
            .justify_center()
            .debug_selector(|| "native-checkbox-mark".into())
            .when(opacity > 0., |mark| {
                mark.child(Mark::new(&shape, size, stroke, look.mark.opacity(opacity)).drawn(share))
            })
            .into_any_element(),
        // The mark fills the indicator inside its padding, or its border:
        // "checkmark fills indicator" (docs/platform-facts.md:1237, §2.5).
        (None, None) => {
            let inner = look.mark_size;
            match look.mark_stroke {
                // gpui-component's own glyph, stroked as the theme states
                // (docs/platform-facts.md:1242, §2.5).
                Some(stroke) => stroked_check(points, inner, stroke, look.mark, opacity),
                // gpui-component's own glyph by its asset path, which the
                // application's icon resolver is asked for first, as
                // gpui-component's check box asks it (gpui-component
                // checkbox.rs:258-261).
                None => svg()
                    .size(inner)
                    .flex_none()
                    .text_color(look.mark)
                    .when(opacity > 0., |mark| {
                        mark.path(gpui_component::resolve_icon_path(icon.path(), cx))
                            .opacity(opacity)
                    })
                    .into_any_element(),
            }
        }
    }
}

/// The frame of a disabled indicator as `part` states it, in the colours of
/// `look`, which the widget has faded over its ground where the theme fades
/// it: the fill ends under the line as the stroke's alignment says. `None`
/// where a [`PartFrame`] cannot draw it.
fn still_box(
    part: &native_theme::PartStyle,
    home: &'static str,
    look: &CheckboxLook,
    round: bool,
) -> Option<PartFrame> {
    use native_theme::{Corners, PartStated};
    let mut part = part.clone();
    part.corners = if round {
        Corners::pill()
    } else {
        Corners::uniform(f32::from(look.radius))
    };
    part.stated |= PartStated::CORNERS;
    let frame = PartFrame::new(&part, home).ok()?;
    let layers = look.layers;
    let frame = frame.filled([look.fill; 3], |own| layers.of(own));
    Some(frame.lined(|_| look.border))
}

/// The box of a check box or radio in `look`: `still`'s, a disabled one's
/// own frame, in the room of the edge; without it one quad draws the fill
/// and the edge, as a look faded as one
/// (`CheckboxLook::faded_over`) holds opaque colours, so the edge gpui draws
/// over its own fill (gpui_renderer_wgpu src/shaders.wgsl:905, `fs_quad`)
/// shows no fill through it.
fn look_box(look: &CheckboxLook, round: bool, still: Option<PartFrame>) -> gpui::Div {
    if let Some(still) = still {
        let sides = look.border_sides.unwrap_or([look.border_width; 4]);
        let [top, right, bottom, left] = sides.map(|side| px(-f32::from(side)));
        return super::edged(
            div()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(look.indicator),
            look.border_width,
            look.border_sides,
        )
        .border_color(gpui::transparent_black())
        // The corners its focus ring follows.
        .map(|box_| match round {
            true => box_.rounded_full(),
            false => box_.rounded(look.radius),
        })
        .child(
            still
                .absolute()
                .top(top)
                .right(right)
                .bottom(bottom)
                .left(left),
        );
    }
    let box_ = super::edged(
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(look.indicator),
        look.border_width,
        look.border_sides,
    )
    .border_color(look.border)
    .bg(look.fill);
    if round {
        box_.rounded_full()
    } else {
        box_.rounded(look.radius)
    }
}

/// A check box's (a radio's where `round`) indicator alone, checked or not,
/// as another control shows it (a menu's checkable row, K40): its theme's
/// box at `state`, `HOVER` for the look under the pointer, `DISABLED` for a
/// disabled one, with its mark at once, a check box's of the `shape` the
/// control has, and no pointer, focus or ring of its own. `None` where the
/// theme states no look gpui can draw.
pub(super) fn indicator_alone(
    r: &native_theme::ResolvedTheme,
    round: bool,
    checked: bool,
    shape: Option<&MarkShape>,
    state: native_theme::WidgetState,
    cx: &App,
) -> Option<AnyElement> {
    use native_theme::{Corners, PartStated, WidgetState};
    let disabled = state.contains(WidgetState::DISABLED);
    let look = if round {
        CheckboxLook::radio(r, checked, disabled)
    } else {
        CheckboxLook::of(r, checked, disabled)
    }
    .ok()?;
    let at = if checked {
        state | WidgetState::CHECKED
    } else {
        state
    };
    let themed = shape
        .filter(|_| !round)
        .and_then(|shape| sized_mark(r, shape, at, &look));
    let mark =
        checked.then(|| mark_element(&look, round, themed, false, |dot| (dot, 1.), (1., 1.), cx));
    let part = if round {
        let mut part = r.radio.indicator(at);
        part.corners = Corners::pill();
        part.stated |= PartStated::CORNERS;
        part
    } else {
        r.checkbox.indicator(at)
    };
    let home = if round {
        "radio.indicator"
    } else {
        "checkbox.indicator"
    };
    let frame = (!disabled)
        .then(|| PartFrame::new(&part, home).ok())
        .flatten()
        .map(|frame| match Passes::of(r, round, at) {
            Some(passes) => frame.in_passes(passes),
            None => frame,
        });
    let indicator = match frame {
        Some(frame) => frame
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(look.indicator)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .debug_selector(|| "native-menu-indicator".into()),
            )
            .children(mark)
            .into_any_element(),
        None => {
            let hovered = state.contains(WidgetState::HOVER);
            let still = disabled
                .then(|| still_box(&part, home, &look, round))
                .flatten();
            look_box(&look, round, still)
                .when_some(look.hover_fill.filter(|_| hovered), |b, fill| b.bg(fill))
                .when_some(look.hover_border.filter(|_| hovered), |b, edge| {
                    b.border_color(edge)
                })
                .debug_selector(|| "native-menu-indicator".into())
                .children(mark)
                .opacity(look.opacity)
                .into_any_element()
        }
    };
    Some(indicator)
}

/// How far a check kept under `id` has come towards being `on` by `motion`
/// in the frame `window` paints, and whether it is on its way ([`Crossing`]):
/// at once where the application asks for less motion and under a new theme.
fn crossed(
    id: impl Into<ElementId>,
    on: bool,
    motion: Option<Motion>,
    window: &mut Window,
    cx: &mut App,
) -> (f32, bool) {
    let now = cx.background_executor().now();
    let motion = motion.filter(|_| !cx.reduce_motion());
    let theme = super::frame::theme_shown(cx);
    let kept = window.use_keyed_state(id, cx, |_, _| (theme, Crossing::default()));
    let (share, running) = kept.update(cx, |(under, crossing), _| {
        if *under != theme {
            (*under, *crossing) = (theme, Crossing::default());
        }
        crossing.frame(on, motion, now)
    });
    if running {
        window.request_animation_frame();
    }
    (share, running)
}

/// The indicator box, its mark and the label of a checkbox or radio in
/// `look`, round when `round`, the label in `text`, its lines as far apart as
/// given with it. An enabled control's box is its theme's frame
/// ([`Drawn::frame`]), laid after the region of the row it answers,
/// [`pointer_area`].
fn indicator_and_label(
    parts: &Parts,
    look: &CheckboxLook,
    round: bool,
    (text, line_gap): (gpui::Div, Option<Pixels>),
    ring: Option<super::FocusRing>,
    window: &mut Window,
    cx: &mut App,
) -> (Vec<AnyElement>, Option<AnyElement>) {
    let pointer = FramePointer::away(parts.outside.clone());
    let focused = window
        .use_keyed_state(parts.id.clone(), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .is_focused(window);
    let space = (parts.id.clone(), "space");
    let (_, held) = super::button::space_hold(space, focused, !parts.disabled, window, cx);
    let drawn = match ThemeSource::of(cx) {
        Some(ThemeSource::Next(r)) => Drawn::of(r, parts, round, look, &pointer, held),
        None => Drawn::default(),
    };
    let on = parts.checked || parts.indeterminate;
    let id = parts.id.clone();
    // From unchecked the mark is drawn along its line over the indicator's
    // transition and fades in over the same time, as Breeze leaves the
    // painter's opacity at the animation's progress (K52; measured
    // 2026-12-15, `kde-measure/keys-and-marks`); it
    // goes at once. Between partly checked and checked the share stays
    // whole, so the other mark stands at once, as Breeze starts no
    // animation between two states that are not off. Where the theme
    // states a transition and no reveal, the mark is whole and gone at
    // once; where it states no transition, gpui-component's fade in and out
    // on a spring (checkbox.rs:233-239). gpui holds both still under
    // reduced motion.
    let (opacity, share) = match drawn.mark_motion {
        Some(motion) => {
            let (share, _) = crossed((id.clone(), "mark-drawn"), on, motion, window, cx);
            (share.clamp(0.0, 1.0), share)
        }
        None => (
            spring(
                (id.clone(), "mark"),
                if on { 1. } else { 0. },
                cx.theme().motion_tokens().spring_control,
                window,
                cx,
            ),
            1.0,
        ),
    };
    // While the check changes, the box's line is the unchecked one, so it
    // turns to it at once on unchecking and to the checked one only at the
    // end on checking, as Breeze's does, while the fill fades
    // (`kde-measure/keys-and-marks`, 2026-12-15); where the theme states
    // the box's fades, its passes say both ([`Passes`]).
    let [checking, unchecking] = drawn.check_motion;
    let motion = if on { checking } else { unchecking };
    let (now, running) = crossed((id.clone(), "check-line"), on, motion, window, cx);
    let changing = running.then_some(now);
    // The state it changes to or from, and whether its mark is the mixed one,
    // kept for a box no longer on.
    let state = (drawn.on_state, parts.indeterminate);
    let turned = window.use_keyed_state((id.clone(), "turned"), cx, |_, _| state);
    if on {
        turned.update(cx, |turned, _| *turned = state);
    }
    let (flag, was_mixed) = *turned.read(cx);
    // A mark with a time of its own is whole in opacity from its first frame
    // and goes with the box's fill, a partly checked one's at once.
    let (opacity, share) = match (drawn.mark_apart, on) {
        (false, _) => (opacity, share),
        (true, true) => (1.0, share),
        (true, false) if was_mixed => (0.0, 1.0),
        (true, false) => (now.clamp(0.0, 1.0), 1.0),
    };
    let observer = parts.observer.as_ref();
    // An indeterminate checkbox's mark is gpui-component's dash in place of
    // its check (gpui-component 0.10.0 checkbox.rs:368-371).
    let points = if parts.indeterminate {
        MINUS_POINTS
    } else {
        CHECK_POINTS
    };
    let themed_mark = drawn.mark.is_some();
    // A radio's dot is grown from nothing and shrunk to it over
    // `radio.dot`'s transition where the theme states that it grows (K53),
    // whole and gone at once where that transition takes no time, else faded
    // on gpui-component's spring. The dot shrinks and fades together, its
    // opacity the share of its size, as Breeze draws it at
    // `radius * animation` under the animation's opacity
    // (`renderRadioButton`; measured 2026-12-15, `kde-measure/keys-and-marks`).
    let dot_now = look
        .dot
        .filter(|_| round)
        .map(|dot| match drawn.dot_motion {
            Some(motion) => {
                let (share, _) =
                    crossed((id.clone(), "dot-size"), parts.checked, motion, window, cx);
                (px(f32::from(dot) * share), share.clamp(0., 1.))
            }
            None => (dot, opacity),
        });
    let mark = mark_element(
        look,
        round,
        drawn.mark,
        parts.indeterminate,
        |dot| dot_now.unwrap_or((dot, opacity)),
        (opacity, share),
        cx,
    );
    // Where its bounds are asked for, the mark in a box of its own size
    // that reports them: the stroked check's the box its line paints, the
    // polyline's points and its round ends half the line out from them;
    // the dot's and the icon's their whole box.
    let mark = match observer {
        Some(observer) => {
            // The box its line paints; the whole square where the theme
            // states the padding round it.
            let stroked = look
                .mark_stroke
                .filter(|_| !(round && look.dot.is_some()) && !look.mark_padded && !themed_mark)
                .map(|stroke| {
                    stroked_check_bounds(points, f32::from(look.mark_size), f32::from(stroke))
                });
            let reported = part_bounds(Part::Mark, observer, px(0.)).into_any_element();
            let reported = match stroked {
                Some((left, top, width, height)) => div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .w(px(width))
                    .h(px(height))
                    .child(reported)
                    .into_any_element(),
                None => reported,
            };
            div()
                .flex_none()
                .relative()
                .child(mark)
                .child(reported)
                .into_any_element()
        }
        None => mark,
    };
    // An enabled control's box is its part's frame, its three looks and
    // their fades as the theme states them (K52, K111), the pointer the
    // whole row's ([`Drawn::frame`]); a disabled one's, where it fades its
    // check (K319), its disabled look, answering no pointer.
    if let Some(frame) = drawn.frame {
        let frame = match (drawn.passes, drawn.off.filter(|_| running)) {
            (Some(passes), _) => frame.in_passes(passes.changing(changing.map(|c| (flag, c)))),
            (None, Some(off)) => frame.line_of(off),
            (None, None) => frame,
        };
        let indicator = frame
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(look.indicator)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .debug_selector(|| "native-checkbox-indicator".into()),
            )
            .child(mark)
            .children(observer.map(|o| part_bounds(Part::Indicator, o, px(0.))));
        let indicator = match ring {
            Some(ring) => ring.draw(indicator, window),
            None => indicator,
        }
        .into_any_element();
        let label = parts.label.clone().map(|label| {
            text.relative()
                .text_color(look.label)
                .debug_selector(|| "native-checkbox-label".into())
                .child(parts.label_text(label, line_gap, cx))
                .children(observer.map(|o| part_bounds(Part::Label, o, px(0.))))
                .into_any_element()
        });
        let pointed = (!parts.disabled).then(|| pointer_area(&pointer).into_any_element());
        return (pointed.into_iter().chain([indicator]).collect(), label);
    }
    let indicator = look_box(look, round, drawn.still)
        .when(
            look.hover_fill.is_some() || look.hover_border.is_some(),
            |box_| {
                let (fill, edge) = (look.hover_fill, look.hover_border);
                box_.group_hover(HOVER_GROUP, move |style| {
                    let style = match fill {
                        Some(fill) => style.bg(fill),
                        None => style,
                    };
                    match edge {
                        Some(edge) => style.border_color(edge),
                        None => style,
                    }
                })
            },
        )
        .debug_selector(|| "native-checkbox-indicator".into())
        .child(mark)
        .children(observer.map(|o| part_bounds(Part::Indicator, o, look.border_width)));
    // The indicator's own ring, last, over its mark and its edge.
    let indicator = match ring {
        Some(ring) => ring.draw(indicator, window),
        None => indicator,
    }
    .into_any_element();
    let label = parts.label.clone().map(|label| {
        text.relative()
            .text_color(look.label)
            .debug_selector(|| "native-checkbox-label".into())
            .child(parts.label_text(label, line_gap, cx))
            .children(observer.map(|o| part_bounds(Part::Label, o, px(0.))))
            .into_any_element()
    });
    (vec![indicator], label)
}

/// A checkbox whose indicator, mark, label and states are `CheckboxWidget`'s,
/// where gpui-component's are its own ([`CheckboxLook`]), on gpui-base's headless
/// `Checkbox`: a click and Space, on its release, toggle it, Enter goes on
/// to the dialog where the theme states `button.interaction`
/// `QAbstractButton` (`space_only`) and toggles it elsewhere, as
/// gpui-base's does, a pointer press gives it the focus in the first case
/// and under `GtkButton` alone (`on_press`), a disabled one is inert, and
/// it reports itself as a checkbox with its toggled state. Under
/// `GtkButton` Space and Enter toggle it at their press (gnome-rows.md
/// GN-89.25, GN-89.26). Under `WinUiButton` a press of the pointer gives it
/// the focus, Space holds it down and toggles it at its release, another key
/// between the two lifting it, Enter does nothing, and the keypad's `+`
/// checks and its `-` unchecks one that is not indeterminate. Where
/// `button.takes_tab` is false Tab passes it by.
///
/// Enabled, its box is a [`PartFrame`] of `checkbox.indicator`, hovered and
/// pressed with the pointer on the box or its label, as Qt's click
/// rectangle is both (kde-more.md K111): its fill, line and their fades are
/// the theme's. Under `button.interaction` `QAbstractButton` the part of a
/// wider row past its text answers neither the pointer nor a click, which
/// goes on to what lies under it (K1072). Where the theme states `marks.check` (`marks.mixed` for an
/// indeterminate box), that shape is drawn ([`Mark`]) at
/// `checkbox.checkmark`'s size and stroke, centred on the box, drawn along
/// its line over the indicator's `transition` and gone at once when
/// unchecked; the mixed mark's squares appear when that time has passed, as
/// Breeze draws them (K52).
///
/// Focused, it is ringed round its indicator where the theme states a ring
/// for `checkbox.indicator`, and round its row, the indicator with its label,
/// where it states one for `checkbox.container`; the theme's own ring,
/// `focus_ring`, goes round the row where it states a focus for neither. A
/// line stated for the container is drawn under the label.
///
/// Controlled, as gpui-component's: [`Checkbox::on_change`] receives the
/// requested value, and the owner writes it back. Its `Styled` style refines
/// the row, after the widget's own: the row's layout, box and spacing; the
/// indicator and the label set their own colours and text. Without a native
/// theme it renders gpui-component's `Checkbox`.
///
/// The check mark: where the theme states `checkbox.checkmark(NONE).stroke_width`,
/// the connector draws gpui-component's check glyph stroked at that width;
/// where it states none, the mark is gpui-component's `IconName::Check`,
/// resolved through the application's icon resolver
/// (`gpui_component::set_icon_resolver`), as gpui-component's own check box
/// draws it. An [`indeterminate`](Checkbox::indeterminate) one draws
/// gpui-component's `IconName::Minus` the same way, in the box as when
/// checked. With an installed `icons::WidgetIcons` (feature
/// `svg-rasterize`), that resolver answers both from the theme's icon set
/// where the handle serves it.
pub struct Checkbox {
    parts: Parts,
}

impl Checkbox {
    /// A new, unchecked checkbox.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            parts: Parts::new(id.into()),
        }
    }

    /// The label drawn beside the indicator, and the name a screen reader
    /// announces where [`Checkbox::accessibility_label`] gives none.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.label = Some(label.into());
        self
    }

    /// Whether it is checked.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.parts.checked = checked;
        self
    }

    /// Reads its label as KDE's Qt reads it: `&x` marks x as its mnemonic
    /// and `&&` is a literal `&` (`native_theme::fonts::qt_mnemonic`), the
    /// label shown with its marks stripped. Where the theme states a
    /// mnemonic mode (`typography.mnemonic_underline`), Alt and its letter
    /// toggles it and gives it the focus, wherever the focus is in its
    /// window (kde-more.md K617); in a tie of any size and kinds, with menu
    /// titles too, the sharers take their turns in the order they were
    /// made, the controls before the titles, wrapping, and on its turn it
    /// takes the focus alone, checked or not, toggled not (K621, K660 to
    /// K663, K675, K679; `native_theme::fonts::mnemonic_in_window`). A
    /// disabled one neither reacts nor counts (K623). Without it the label
    /// shows as written, `&` included.
    #[must_use]
    pub fn mnemonics(mut self) -> Self {
        self.parts.mnemonics = true;
        self
    }

    /// Whether it is disabled: inert, in the disabled colours, and no tab
    /// stop; one focused when it becomes disabled keeps the focus, so that
    /// Tab can leave it.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.parts.disabled = disabled;
        self
    }

    /// Whether it shows the mixed state, as a checkbox over a group whose
    /// items are only partly checked: gpui-base's indeterminate state, drawn
    /// as when checked with gpui-component's dash in place of the check, in
    /// the fill, stroke and mark colour a 0.8.0 theme states for
    /// `INDETERMINATE` ([`CheckboxLook::mixed`]). While
    /// set it wins over [`checked`](Self::checked), and activating it requests
    /// `true`, as gpui-component's (gpui-component 0.10.0 checkbox.rs:256,
    /// gpui-base 0.10.0 checkbox.rs:142).
    #[must_use]
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.parts.indeterminate = indeterminate;
        self
    }

    /// Called with the requested checked value on activation.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.parts.on_change = Some(Rc::new(handler));
        self
    }

    /// Hands `observer` the bounds of the box, the check mark and the label
    /// as a frame lays them out ([`PartBounds`]).
    #[must_use]
    pub fn on_part_bounds(mut self, observer: PartBounds) -> Self {
        self.parts.observer = Some(observer);
        self
    }

    /// The colour under the checkbox, which a disabled one is faded over as
    /// one control ([`CheckboxLook::faded_over`]); the window's,
    /// `colors.window.background`, where not given.
    #[must_use]
    pub fn backdrop(mut self, backdrop: Hsla) -> Self {
        self.parts.backdrop = Some(backdrop);
        self
    }

    /// The name a screen reader announces, where it is not the label drawn
    /// beside the indicator or no label is drawn; the drawn label stays as
    /// it is.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.accessibility_label = Some(label.into());
        self
    }

    /// Whether Tab stops on it; `true` by default.
    #[must_use]
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.parts.tab_stop = tab_stop;
        self
    }

    /// Its place in its tab group's Tab order; `0` by default.
    #[must_use]
    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.parts.tab_index = tab_index;
        self
    }

    fn fallback(parts: Parts) -> AnyElement {
        gpui_component::checkbox::Checkbox::new(parts.id)
            .when_some(parts.label, |checkbox, label| checkbox.label(label))
            .when_some(parts.accessibility_label, |checkbox, label| {
                checkbox.accessibility_label(label)
            })
            .checked(parts.checked)
            .indeterminate(parts.indeterminate)
            .disabled(parts.disabled)
            .tab_stop(parts.tab_stop)
            .tab_index(parts.tab_index)
            .refine_style(&parts.style)
            .when_some(parts.on_change, |checkbox, on_change| {
                checkbox.on_click(move |checked, window, cx| on_change(checked, window, cx))
            })
            .into_any_element()
    }
}

impl Styled for Checkbox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.parts.style
    }
}

impl Checkbox {
    /// The theme-drawn row on gpui-base's checkbox, or the parts back where
    /// gpui-component's checkbox is drawn instead.
    pub(super) fn row(self, window: &mut Window, cx: &mut App) -> Result<BaseCheckbox, Box<Parts>> {
        self.parts.render(false, window, cx, |parts, focus| {
            BaseCheckbox::new(parts.id)
                .checked(parts.checked)
                .indeterminate(parts.indeterminate)
                .disabled(parts.disabled)
                .track_focus(focus)
                .tab_stop(parts.tab_stop)
                .tab_index(parts.tab_index)
                .when_some(
                    parts.accessibility_label.or(parts.label),
                    |checkbox, name| checkbox.accessibility_label(name),
                )
                .when_some(parts.on_change, |checkbox, on_change| {
                    let outside = parts.outside;
                    checkbox.on_change(move |next, event, window, cx| {
                        if past_text(&outside, event) {
                            return;
                        }
                        window.prevent_default();
                        on_change(&(next == gpui_base::CheckboxState::Checked), window, cx);
                    })
                })
        })
    }
}

/// What a press of the left button on the row of `parts` does: it leaves the
/// focus where it is, as gpui-component's controls do, and gives it to the
/// control's own `focus` where the theme states that a press does (`takes`,
/// `button.interaction` `QAbstractButton`, kde-more.md K205, and `GtkButton`,
/// gnome-rows.md GN-89.25) and the control is enabled and pressed on its indicator or its text ([`beyond_text`]).
fn on_press(
    parts: &Parts,
    takes: bool,
    focus: &gpui::FocusHandle,
) -> impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static {
    let taken = (takes && !parts.disabled).then(|| (focus.clone(), parts.outside.clone()));
    move |event, window, cx| {
        window.prevent_default();
        if let Some((focus, outside)) = &taken {
            let past = outside.get();
            if !past.is_some_and(|past| past.contains(&event.position)) {
                focus.focus(window, cx);
            }
        }
    }
}

/// Whether the click `event` was pressed or let go past the text of its
/// check box, where `outside` holds that part ([`beyond_text`]): a click
/// there does not toggle it (kde-more.md K1072).
fn past_text(outside: &Outside, event: &gpui::ClickEvent) -> bool {
    match (outside.get(), event) {
        (Some(past), gpui::ClickEvent::Mouse(click)) => {
            past.contains(&click.down.position) || past.contains(&click.up.position)
        }
        _ => false,
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.row(window, cx) {
            Ok(row) => row.into_any_element(),
            Err(parts) => Self::fallback(*parts),
        }
    }
}

/// A radio button: [`Checkbox`]'s look in a circle (docs/platform-facts.md
/// §2.5, :1249), on gpui-base's headless `Radio`. Activating an unchecked
/// one requests `true`; a checked one does nothing. The mark is a dot
/// `radio.dot(NONE).min_size[0]` across in `radio.dot(CHECKED).fill`, centred in the
/// circle (:1241); where the theme states no dot size (ios-13 and the
/// colour-scheme presets), it is gpui-component's own check glyph
/// (radio.rs:254), drawn as [`Checkbox`]'s mark is: stroked by the connector
/// at `checkbox.checkmark(NONE).stroke_width` where the theme states it, else
/// gpui-component's `IconName::Check` through the application's icon
/// resolver (`gpui_component::set_icon_resolver`). Its focus is shown as
/// [`Checkbox`]'s, from `radio.indicator` and `radio.container`. Its `Styled`
/// style refines the row, as [`Checkbox`]'s does. The arrow keys do nothing on
/// one outside a [`RadioGroup`], under `WinUiButton` too, where they would
/// move the focus among the radios of one parent: gpui tells an element as it
/// renders nothing of its siblings.
pub struct Radio {
    parts: Parts,
    position: Option<(usize, usize)>,
}

impl Radio {
    /// A new, unchecked radio.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            parts: Parts::new(id.into()),
            position: None,
        }
    }

    /// The label drawn beside the circle, and the name a screen reader
    /// announces where [`Radio::accessibility_label`] gives none.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.label = Some(label.into());
        self
    }

    /// Whether it is the selected one of its group.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.parts.checked = checked;
        self
    }

    /// Reads its label as KDE's Qt reads it, `&x` marking x and `&&` a
    /// literal `&`, shown with its marks stripped. Where the theme states a
    /// mnemonic mode, Alt and its letter checks it and gives it the focus,
    /// or gives a checked one the focus alone (kde-more.md K618); in a tie
    /// of any size and kinds, with menu titles too, the sharers take their
    /// turns in the order they were made, the controls before the titles,
    /// wrapping, and on its turn it takes the focus alone, checked or not,
    /// nothing checked (K647, K660, K664, K675, K677;
    /// `native_theme::fonts::mnemonic_in_window`). Without it the label
    /// shows as written, `&` included.
    #[must_use]
    pub fn mnemonics(mut self) -> Self {
        self.parts.mnemonics = true;
        self
    }

    /// Whether it is disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.parts.disabled = disabled;
        self
    }

    /// Its one-based position in a group of `size`, for assistive
    /// technology ("option 2 of 5").
    #[must_use]
    pub fn set_position(mut self, position: usize, size: usize) -> Self {
        self.position = Some((position, size));
        self
    }

    /// Called with `true` when an unchecked radio is activated. Inside a
    /// [`RadioGroup`] that includes an arrow key moving the focus to it: the
    /// group checks the radio it moves to (gpui-base 0.12.0
    /// `src/radio_group.rs:188-252`).
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.parts.on_change = Some(Rc::new(handler));
        self
    }

    /// Hands `observer` the bounds of the circle, the dot and the label as
    /// a frame lays them out ([`PartBounds`]).
    #[must_use]
    pub fn on_part_bounds(mut self, observer: PartBounds) -> Self {
        self.parts.observer = Some(observer);
        self
    }

    /// The colour under the radio, which a disabled one is faded over as one
    /// control ([`CheckboxLook::faded_over`]); the window's,
    /// `colors.window.background`, where not given.
    #[must_use]
    pub fn backdrop(mut self, backdrop: Hsla) -> Self {
        self.parts.backdrop = Some(backdrop);
        self
    }

    /// The name a screen reader announces, where it is not the label drawn
    /// beside the circle or no label is drawn; the drawn label stays as
    /// it is.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.accessibility_label = Some(label.into());
        self
    }

    /// Whether Tab stops on it; `true` by default. A standalone radio's
    /// setting: inside a [`RadioGroup`] the group is one Tab stop and this is
    /// not used (gpui-base 0.12.0 `src/radio.rs:203-218`).
    #[must_use]
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.parts.tab_stop = tab_stop;
        self
    }

    /// Its place in its tab group's Tab order; `0` by default. A standalone
    /// radio's setting: inside a [`RadioGroup`] the group decides the radio's
    /// tab stop and this is not used (gpui-base 0.12.0
    /// `src/radio.rs:203-218`).
    #[must_use]
    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.parts.tab_index = tab_index;
        self
    }

    fn fallback(parts: Parts) -> AnyElement {
        gpui_component::radio::Radio::new(parts.id)
            .when_some(parts.label, |radio, label| radio.label(label))
            .when_some(parts.accessibility_label, |radio, label| {
                radio.accessibility_label(label)
            })
            .checked(parts.checked)
            .disabled(parts.disabled)
            .tab_stop(parts.tab_stop)
            .tab_index(parts.tab_index)
            .refine_style(&parts.style)
            .when_some(parts.on_change, |radio, on_change| {
                radio.on_click(move |checked, window, cx| on_change(checked, window, cx))
            })
            .into_any_element()
    }
}

impl Styled for Radio {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.parts.style
    }
}

impl Radio {
    /// The theme-drawn row on gpui-base's radio, or the parts back where
    /// gpui-component's radio is drawn instead.
    pub(super) fn row(self, window: &mut Window, cx: &mut App) -> Result<BaseRadio, Box<Parts>> {
        let position = self.position;
        self.parts.render(true, window, cx, |parts, focus| {
            BaseRadio::new(parts.id)
                .checked(parts.checked)
                .disabled(parts.disabled)
                .track_focus(focus)
                .tab_stop(parts.tab_stop)
                .tab_index(parts.tab_index)
                .when_some(parts.accessibility_label.or(parts.label), |radio, name| {
                    radio.accessibility_label(name)
                })
                .when_some(position, |radio, (position, size)| {
                    radio.set_position(position, size)
                })
                .when_some(parts.on_change, |radio, on_change| {
                    radio.on_change(move |next, _, window, cx| {
                        window.prevent_default();
                        on_change(&next, window, cx);
                    })
                })
        })
    }
}

impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.row(window, cx) {
            Ok(row) => row.into_any_element(),
            Err(parts) => Self::fallback(*parts),
        }
    }
}

/// A group of [`Radio`]s: gpui-base's `RadioGroup` (role `RadioGroup`, its
/// orientation), each radio told its position in the set. It lays its radios
/// out with the caller's style only: the model states no space between
/// them.
///
/// The group is one Tab stop, which Tab enters on the checked radio (the
/// first enabled one when none is checked); a radio's own
/// [`Radio::tab_index`] and [`Radio::tab_stop`] are not used inside it. An
/// arrow key moves the focus to the next or previous enabled radio, wrapping
/// at both ends, and calls that radio's [`Radio::on_change`] with `true`
/// (gpui-base 0.12.0 `src/radio_group.rs:15-32`, `:188-252`;
/// `src/radio.rs:203-218`). Standalone radios keep their own settings.
/// Where the theme states `button.interaction` `WinUiButton` the arrows stop
/// at the ends, Right and Left go to the radio that lies there, in one column
/// to none, and with Ctrl they move the focus alone; where
/// `button.takes_tab` is false Tab reaches none of the radios.
pub struct RadioGroup {
    id: ElementId,
    axis: Axis,
    style: StyleRefinement,
    radios: Vec<Radio>,
}

impl RadioGroup {
    /// A new, vertical group.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Vertical,
            style: StyleRefinement::default(),
            radios: Vec::new(),
        }
    }

    /// Lays the radios out along `axis`, a row from the right right to left.
    #[must_use]
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Adds the radios, in order.
    #[must_use]
    pub fn children(mut self, radios: impl IntoIterator<Item = Radio>) -> Self {
        self.radios.extend(radios);
        self
    }
}

impl Styled for RadioGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let total = self.radios.len();
        let radios = GroupRadios::default();
        let children: Vec<Radio> = self
            .radios
            .into_iter()
            .enumerate()
            .map(|(ix, mut radio)| {
                radio.parts.group = Some(radios.clone());
                radio.set_position(ix.saturating_add(1), total)
            })
            .collect();
        let winui = super::button::winui_button(cx);
        let arrows = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
            arrow_in_group(&radios, winui, event, window, cx);
        };
        // gpui-base's group makes one of its radios a Tab stop whatever the
        // radio says (gpui-base 1.2.0 `radio.rs`), so where Tab reaches none
        // the group is an element of its own.
        if !takes_tab(cx) {
            let group = div()
                .id(self.id)
                .role(Role::RadioGroup)
                .aria_orientation(match self.axis {
                    Axis::Horizontal => accesskit::Orientation::Horizontal,
                    Axis::Vertical => accesskit::Orientation::Vertical,
                })
                .a11y_synthetic_children(move |builder| {
                    builder.parent_node().set_size_of_set(total);
                })
                .capture_key_down(arrows);
            return laid_group(group, self.axis, &self.style, children, cx).into_any_element();
        }
        let group = BaseRadioGroup::new(self.id)
            .axis(self.axis)
            .when(winui, |group| group.capture_key_down(arrows));
        laid_group(group, self.axis, &self.style, children, cx).into_any_element()
    }
}

/// `group` holding `radios` along `axis`, a row's first radio at the right
/// right to left, in the caller's `style`.
fn laid_group<E: Styled + ParentElement + InteractiveElement>(
    group: E,
    axis: Axis,
    style: &StyleRefinement,
    radios: Vec<Radio>,
    cx: &App,
) -> E {
    use gpui_base::LogicalStyledExt as _;
    let group = group.debug_selector(|| "native-radio-group".into()).flex();
    match axis {
        Axis::Vertical => group.flex_col(),
        Axis::Horizontal => group.flex_row_dir(cx),
    }
    .refine_style(style)
    .children(radios)
}

/// The radios of a group that lie to the right of the one at `at`, or to its
/// left where not `right`, as high as a part of it, the nearest first: none
/// in a group of one column.
fn beside(radios: &[GroupRadio], at: usize, right: bool) -> Vec<usize> {
    use super::lengths::minus;
    let place = |ix: usize| radios.get(ix).and_then(|radio| radio.place.get());
    let Some(from) = place(at) else {
        return Vec::new();
    };
    let mut there: Vec<(Pixels, usize)> = (0..radios.len())
        .filter_map(|ix| {
            let to = place(ix)?;
            let away = if right {
                minus(to.left(), from.left())
            } else {
                minus(from.left(), to.left())
            };
            let level = to.top() < from.bottom() && from.top() < to.bottom();
            (level && away > px(0.)).then_some((away, ix))
        })
        .collect();
    there.sort_unstable();
    there.into_iter().map(|(_, ix)| ix).collect()
}

/// An arrow key in a group of `radios`, one of which has the focus: Down and
/// Right move the focus to the next enabled one and Up and Left to the one
/// before, Left and Right swapped from right to left, and check it, as
/// gpui-base's group does (`radio_group.rs`, `handle_key_down`). Under WinUI
/// 3's rules (`winui`, native-theme `ButtonInteraction::WinUiButton`,
/// windows.md E144) Right and Left go to the radio that lies there
/// ([`beside`]), the group's ends do not lead into each other, and with Ctrl
/// the focus moves alone.
fn arrow_in_group(
    radios: &GroupRadios,
    winui: bool,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let stroke = &event.keystroke;
    let alone = winui && stroke.modifiers == Modifiers::control();
    if stroke.modifiers.modified() && !alone {
        return;
    }
    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
    let key = stroke.key.as_str();
    let forward = match key {
        "down" => true,
        "up" => false,
        "right" => !rtl,
        "left" => rtl,
        _ => return,
    };
    let by_place = winui && matches!(key, "right" | "left");
    let target = {
        let radios = radios.borrow();
        let Some(at) = radios.iter().position(|r| r.focus.is_focused(window)) else {
            return;
        };
        let (before, after) = (0..at, at.saturating_add(1)..radios.len());
        let order: Vec<usize> = match (forward, winui) {
            _ if by_place => beside(&radios, at, key == "right"),
            (true, true) => after.collect(),
            (true, false) => after.chain(before).collect(),
            (false, true) => before.rev().collect(),
            (false, false) => before.rev().chain(after.rev()).collect(),
        };
        order
            .into_iter()
            .filter_map(|ix| radios.get(ix))
            .find(|radio| !radio.disabled)
            .map(|radio| {
                let change = radio.on_change.clone().filter(|_| !alone && !radio.checked);
                (radio.focus.clone(), change)
            })
    };
    cx.stop_propagation();
    window.prevent_default();
    let Some((focus, change)) = target else {
        return;
    };
    window.focus(&focus, cx);
    window.refresh();
    if let Some(change) = change {
        change(&true, window, cx);
    }
}

impl CheckboxLook {
    /// The look of a mixed (indeterminate) check box of a 0.8.0 theme,
    /// `disabled` or not: the checked box's ([`CheckboxLook::of`]), its
    /// indicator's fill and stroke and its mark's colour each read at
    /// `INDETERMINATE` in place of `CHECKED`, with `DISABLED` and `HOVER` as
    /// the checked box reads them, where a rule states it for
    /// `INDETERMINATE` by 0.8.0 spec §2's two queries (`from_state`: at
    /// `INDETERMINATE` alone, or at the state it is read at asking it), and
    /// each of `DISABLED` and `HOVER` by the same two; where none does, the
    /// checked box's, as gpui-component draws an indeterminate box as a
    /// checked one (gpui-component 0.10.0 checkbox.rs:354-358; 0.8.0 spec §10,
    /// rule 0).
    ///
    /// # Errors
    ///
    /// As [`CheckboxLook::of`]'s.
    pub fn mixed(r: &native_theme::ResolvedTheme, disabled: bool) -> Mapped<Self> {
        use super::frame::painted_fill as fill;
        use crate::{Unmapped, icon_color, stroke_color};
        use native_theme::{IconStated, IconStyle, PartStated, StyleQuery, WidgetState};
        const MIXED: WidgetState = WidgetState::INDETERMINATE;
        let off = WidgetState::DISABLED | MIXED;
        let hover = WidgetState::HOVER | MIXED;
        let shown = if disabled { off } else { MIXED };
        let c = &r.checkbox;
        let mut look = Self::of(r, true, disabled)?;
        let indicator = |state: WidgetState| c.indicator(state);
        let mark = |state: WidgetState| c.checkmark(state);
        let asked =
            |flag: WidgetState, at: WidgetState| [flag.into(), StyleQuery::new(at).asking(flag)];
        // Whether a rule states the indicator's `bit` for `flag` at `at`.
        let ruled = |flag, at, bit| {
            asked(flag, at)
                .into_iter()
                .any(|query| c.indicator(query).from_state.contains(bit))
        };
        // Disabled, the one a rule states for `DISABLED`; else the enabled one
        // dimmed, as gpui-component dims a disabled checked box's.
        let kit = KitDisabled::of(r, c.disabled_opacity);
        let enabled_fill = if ruled(MIXED, MIXED, PartStated::FILL) {
            fill(&indicator(MIXED), "checkbox.indicator(INDETERMINATE).fill")?
        } else {
            fill(
                &indicator(WidgetState::CHECKED),
                "checkbox.indicator(CHECKED).fill",
            )?
        };
        if ruled(MIXED, shown, PartStated::FILL) {
            let ruled_off = ruled(WidgetState::DISABLED, off, PartStated::FILL);
            (look.fill, look.layers) = match (disabled, ruled_off) {
                (false, _) => (
                    fill(&indicator(MIXED), "checkbox.indicator(INDETERMINATE).fill")?,
                    LayerFade::NONE,
                ),
                (true, true) => (
                    fill(
                        &indicator(off),
                        "checkbox.indicator(DISABLED|INDETERMINATE).fill",
                    )?,
                    LayerFade::NONE,
                ),
                (true, false) => (kit.part(enabled_fill), kit.layers()),
            };
        }
        if ruled(MIXED, hover, PartStated::FILL) {
            let hovered = painted_state_fill(
                &indicator(hover),
                "checkbox.indicator(HOVER|INDETERMINATE).fill",
            )?;
            look.hover_fill = hovered.filter(|hover| !disabled && *hover != look.fill);
        }
        if ruled(MIXED, shown, PartStated::STROKE) {
            let on = "checkbox.indicator(INDETERMINATE).stroke.color";
            look.border = match (
                disabled,
                ruled(WidgetState::DISABLED, off, PartStated::STROKE),
            ) {
                (false, _) => stroke_color(&indicator(MIXED), on)?,
                (true, true) => stroke_color(
                    &indicator(off),
                    "checkbox.indicator(DISABLED|INDETERMINATE).stroke.color",
                )?,
                (true, false) => kit.line(enabled_fill, stroke_color(&indicator(MIXED), on)?),
            };
        }
        if ruled(MIXED, hover, PartStated::STROKE) {
            let hovered = ruled(WidgetState::HOVER, hover, PartStated::STROKE);
            look.hover_border = if hovered && !disabled {
                Some(stroke_color(
                    &indicator(hover),
                    "checkbox.indicator(HOVER|INDETERMINATE).stroke.color",
                )?)
            } else {
                None
            };
        }
        let colour = |icon: &IconStyle, home: &'static str| {
            if icon.stated.contains(IconStated::COLOR) {
                Ok(icon_color(icon))
            } else {
                Err(Unmapped(home))
            }
        };
        let mark_ruled = |flag, at| {
            asked(flag, at)
                .into_iter()
                .any(|query| c.checkmark(query).from_state.contains(IconStated::COLOR))
        };
        if mark_ruled(MIXED, shown) {
            let on = "checkbox.checkmark(INDETERMINATE).color";
            let mark_off = mark_ruled(WidgetState::DISABLED, off);
            look.mark = match (disabled, mark_off) {
                (false, _) => colour(&mark(MIXED), on)?,
                (true, true) => colour(
                    &mark(off),
                    "checkbox.checkmark(DISABLED|INDETERMINATE).color",
                )?,
                (true, false) => kit.on_fill(enabled_fill, colour(&mark(MIXED), on)?),
            };
        }
        Ok(look)
    }

    /// Where a 0.8.0 theme states a focus for the whole check box
    /// (`checkbox.container(FOCUSED).focus`) the theme-drawn one cannot draw,
    /// its home ([`RingHomes::CHECKBOX_CONTAINER`](super::RingHomes::CHECKBOX_CONTAINER)):
    /// its kind, a fill, or a stroke stated per side; `None` where it draws
    /// the stated ring or line, or the theme states none.
    #[must_use]
    pub fn focus_unmapped(r: &native_theme::ResolvedTheme) -> Option<crate::Unmapped> {
        container_focus_unmapped(r, false)
    }

    /// [`CheckboxLook::focus_unmapped`] of a radio
    /// (`radio.container(FOCUSED).focus`).
    #[must_use]
    pub fn radio_focus_unmapped(r: &native_theme::ResolvedTheme) -> Option<crate::Unmapped> {
        container_focus_unmapped(r, true)
    }
}
