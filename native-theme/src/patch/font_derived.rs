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

use super::{Finite, ThemePatch};
use crate::query::WidgetState;
use crate::style::{FontStyle, FontWidth, PartStated, TextStyle};
use crate::widgets::ResolvedTheme;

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

/// The texts a preset derives lengths from, read before a patch: the combo
/// box's label, the tab's label, the text field's text and the body.
pub(super) struct FontSources {
    combo_box: Source,
    tab: Source,
    input: Source,
    body: Source,
}

impl FontSources {
    /// The sources in `theme`, each at rest.
    pub(super) fn of(theme: &ResolvedTheme) -> Self {
        Self {
            combo_box: Source::of(&theme.combo_box.label(WidgetState::NONE)),
            tab: Source::of(&theme.tab.label(WidgetState::NONE)),
            input: Source::of(&theme.input.text(WidgetState::NONE)),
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
            let derived = Some((room - top_line, room))
                .filter(|_| after.tab.face == self.tab.face)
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

        if after.input.face != self.input.face && !stated(widgets.input.text_box_height) {
            theme.input.text_box_height = None;
        }

        let calendar = &mut theme.calendar;
        if stated(widgets.calendar.cell_min_height) {
            calendar.cell_height_from_font = false;
        } else if calendar.cell_height_from_font && after.body.face != self.body.face {
            calendar.cell_height_from_font = false;
            calendar.cell_min_height = None;
        }
    }
}
