//! The lengths a preset derives from a text's font, after a patch changes
//! that text (KDE spec §2: values that belong to the face and the size).
//!
//! The patch layer has no face to measure, so it treats them as it treats a
//! text's `centre_baseline`: a length derived from the face's own metrics is
//! taken away where the patch changes that face (its family, size, weight,
//! slant or width), and a length derived from the text line alone is derived
//! again from the patched line. A length the patch states itself stays as it
//! states it.

use std::sync::Arc;

use super::{Finite, ThemePatch, least_query};
use crate::query::WidgetState;
use crate::rules::{Patched, TextProp};
use crate::style::{FontStyle, FontWidth, PartStated, TextStated, TextStyle};
use crate::widgets::{InputWidget, ResolvedTheme};

/// What makes a text's face: its family, size, weight, slant and width.
#[derive(PartialEq)]
struct Face {
    family: Arc<str>,
    size_px: f32,
    weight: u16,
    style: FontStyle,
    width: FontWidth,
}

impl Face {
    fn of(text: &TextStyle) -> Self {
        Self {
            family: text.family.clone(),
            size_px: text.size_px,
            weight: text.weight,
            style: text.style,
            width: text.width,
        }
    }

    /// The face `own` is drawn in where it is drawn in `under`'s but for the
    /// parts of the face it states itself.
    fn over(own: &TextStyle, under: &TextStyle) -> Self {
        let from = |part: TextStated| {
            if own.stated.contains(part) {
                own
            } else {
                under
            }
        };
        Self {
            family: from(TextStated::FAMILY).family.clone(),
            size_px: from(TextStated::SIZE_PX).size_px,
            weight: from(TextStated::WEIGHT).weight,
            style: from(TextStated::STYLE).style,
            width: from(TextStated::WIDTH).width,
        }
    }

    /// The parts of the face in which `other` differs from this one.
    fn changed(&self, other: &Self) -> TextStated {
        [
            (self.family != other.family, TextStated::FAMILY),
            (self.size_px != other.size_px, TextStated::SIZE_PX),
            (self.weight != other.weight, TextStated::WEIGHT),
            (self.style != other.style, TextStated::STYLE),
            (self.width != other.width, TextStated::WIDTH),
        ]
        .into_iter()
        .filter(|(differs, _)| *differs)
        .fold(TextStated::default(), |parts, (_, part)| parts | part)
    }
}

/// A text's face and its line, as a theme states them at rest.
#[derive(PartialEq)]
struct Source {
    face: Face,
    line: f32,
}

impl Source {
    fn of(text: &TextStyle) -> Self {
        Self {
            face: Face::of(text),
            line: text.line_height,
        }
    }
}

/// A text field's text and the face its placeholder is drawn in, each at
/// rest, and the face its placeholder is drawn in where each of the
/// placeholder's rules applies.
struct Field {
    text: Source,
    placeholder: Face,
    placeholder_rules: Vec<Face>,
}

impl Field {
    fn of(field: &InputWidget) -> Self {
        let text = field.text(WidgetState::NONE);
        Self {
            placeholder: Face::over(&field.placeholder(WidgetState::NONE), &text),
            text: Source::of(&text),
            placeholder_rules: field
                .placeholder
                .selectors()
                .map(|selector| {
                    let query = least_query(selector);
                    Face::over(&field.placeholder(query), &field.text(query))
                })
                .collect(),
        }
    }

    /// The text box of `field`, which reads as `after` now, taken away where
    /// the text's face changed and the patch does not state it
    /// (`text_box_stated`); the placeholder's `centre_baseline` and
    /// `line_gap` taken away where the face it is drawn in changed: its
    /// base's where it changed at rest, and those an earlier rule restates
    /// where it changed where the rule applies, but for a rule that states
    /// each part of the face that changed there. A rule the patch appended
    /// keeps its own.
    fn follow(&self, after: &Self, field: &mut InputWidget, text_box_stated: bool) {
        if after.text.face != self.text.face && !text_box_stated {
            field.text_box_height = None;
        }
        let changed: Vec<TextStated> = self
            .placeholder_rules
            .iter()
            .zip(&after.placeholder_rules)
            .map(|(before, after)| before.changed(after))
            .collect();
        field.placeholder.retain_indexed(|index, _, own, prop| {
            !matches!(prop, TextProp::CentreBaseline(_) | TextProp::LineGap(_))
                || changed
                    .get(index)
                    .is_none_or(|changed| stated_by(own).contains(*changed))
        });
        if self.placeholder.changed(&after.placeholder).is_empty() {
            return;
        }
        field.placeholder.edit(
            |base| {
                base.centre_baseline = None;
                base.line_gap = None;
            },
            |_| {},
        );
    }
}

/// The properties `props` state.
fn stated_by(props: &[TextProp]) -> TextStated {
    let mut style = TextStyle::default();
    for prop in props {
        style.apply(prop);
    }
    style.stated
}

/// The texts a preset derives lengths from, read before a patch: the combo
/// box's label, the tab's label, each text field's text and placeholder, and
/// the body.
pub(super) struct FontSources {
    combo_box: Source,
    tab: Source,
    input: Field,
    text_area: Field,
    body: Source,
}

impl FontSources {
    /// The sources in `theme`, each at rest, a text field's placeholder also
    /// where each of its rules applies.
    pub(super) fn of(theme: &ResolvedTheme) -> Self {
        Self {
            combo_box: Source::of(&theme.combo_box.label(WidgetState::NONE)),
            tab: Source::of(&theme.tab.label(WidgetState::NONE)),
            input: Field::of(&theme.input),
            text_area: Field::of(&theme.text_area),
            body: Source::of(&theme.typography.body),
        }
    }

    /// The lengths of `theme`, which `patch` has changed from the theme these
    /// sources were read from, following the texts they derive from.
    pub(super) fn follow(&self, theme: &mut ResolvedTheme, patch: &ThemePatch) {
        let after = Self::of(theme);
        let widgets = &patch.widget_rules;

        let combo_box = &mut theme.combo_box;
        let stated = |value: Option<f32>| value.filter(Finite::all_finite).is_some();
        if stated(widgets.combo_box.edit_height) {
            combo_box.edit_height_from_line = None;
        } else if after.combo_box.line != self.combo_box.line
            && let Some(height) = combo_box.edit_height_for(after.combo_box.line)
        {
            combo_box.edit_height = Some(height);
        }

        let tab = &mut theme.tab;
        if let Some([height, top_line]) = tab.padding_from_height
            && after.tab != self.tab
        {
            let room = (height - after.tab.line) / 2.0;
            let derived = (after.tab.face == self.tab.face)
                .then_some((room - top_line, room))
                .filter(|(above, below)| {
                    above.is_finite() && *above >= 0.0 && below.is_finite() && *below >= 0.0
                });
            if derived.is_none() {
                tab.padding_from_height = None;
            }
            tab.tab.edit(
                |base| {
                    let vertical = PartStated::PADDING_TOP | PartStated::PADDING_BOTTOM;
                    match derived {
                        Some((above, below)) => {
                            base.padding.top = above;
                            base.padding.bottom = below;
                            base.stated = base.stated.union(vertical);
                        }
                        None => {
                            base.padding.top = 0.0;
                            base.padding.bottom = 0.0;
                            base.stated = base.stated.difference(vertical);
                        }
                    }
                },
                |_| {},
            );
        }

        self.input.follow(
            &after.input,
            &mut theme.input,
            stated(widgets.input.text_box_height),
        );
        self.text_area.follow(
            &after.text_area,
            &mut theme.text_area,
            stated(widgets.text_area.text_box_height),
        );

        let calendar = &mut theme.calendar;
        if stated(widgets.calendar.cell_min_height) {
            calendar.cell_height_from_font = false;
        } else if calendar.cell_height_from_font && after.body.face != self.body.face {
            calendar.cell_height_from_font = false;
            calendar.cell_min_height = None;
        }
    }
}
