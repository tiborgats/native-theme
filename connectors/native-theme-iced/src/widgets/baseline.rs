//! Where a widget that draws a line of text itself puts it, so that its
//! baseline falls on the device row the platform rounds to
//! (`TextStyle::centre_baseline`).

use native_theme::{InputWidget, TextStyle, WidgetState};

use super::drop_down::text_size;
use crate::scale;

#[cfg(test)]
pub(crate) mod tests;

/// A part of a pixel no place is told apart by: what adding and halving
/// `f32`s leaves of a whole number is well below it.
pub(crate) const NOISE: f32 = 1.0 / 1024.0;

/// How far below a middle a text's baseline lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Baseline {
    /// Below the middle of the box the platform centres the text in.
    in_box: f32,
    /// Below the middle of the text's own line, where the renderer puts it.
    in_line: f32,
}

impl Baseline {
    /// `style`'s, where it states its `centre_baseline` and the size that
    /// belongs to.
    pub(crate) fn of(style: &TextStyle) -> Option<Self> {
        text_size(style).and_then(|_| Self::stated(style))
    }

    /// `style`'s, where it states its `centre_baseline`.
    fn stated(style: &TextStyle) -> Option<Self> {
        let centre = style.centre_baseline.filter(|centre| centre.is_finite())?;
        Some(Self {
            in_box: centre,
            in_line: centre,
        })
    }
}

/// The top of a line `line` high whose text is centred on `middle`: with a
/// `baseline` and a window whose scale [`crate::window_scale`] states, the
/// top that puts the baseline on
/// `floor(scale x (middle + centre_baseline) + 0.5)`, where a [`scroll`]
/// area moves it too, else the line's own middle on `middle`.
///
/// The renderers draw a glyph's baseline on the device y of the line's top,
/// cut to a whole pixel where Qt rounds it (`LayoutGlyph::physical`,
/// cosmic-text 0.15.0 `src/layout.rs`), plus the baseline's place in the
/// line, rounded by itself (`draw` in iced_tiny_skia 0.14.1 `src/text.rs`,
/// `prepare` in cryoglyph 0.1.0 `src/text_render.rs`): the top is put half a
/// device pixel below the row that many rows above the baseline's.
///
/// [`scroll`]: super::scroll()
pub(crate) fn line_top(baseline: Option<Baseline>, middle: f32, line: f32) -> f32 {
    paragraph_top(baseline, middle, line, 0.0)
}

/// The top of a paragraph that puts one of its lines, `line` high and
/// `above` below that top, where [`line_top`] puts a line alone: the
/// renderers round the baseline's place in the whole paragraph by itself.
///
/// Qt lays the lines of a text one whole line under the other (kde-more.md
/// K174) and rounds each one's baseline by itself (K188): each follows the
/// rule of a line alone in a box as high as the line.
pub(crate) fn paragraph_top(baseline: Option<Baseline>, middle: f32, line: f32, above: f32) -> f32 {
    let (Some(baseline), Some(scale)) = (baseline, scale::stated()) else {
        return middle - line / 2.0 - above;
    };
    let scrolled = scale::scrolled();
    let row = (scale * (middle - scrolled + baseline.in_box) + 0.5).floor();
    let in_paragraph = (scale * (above + line / 2.0 + baseline.in_line)).round();
    (row - in_paragraph + 0.5) / scale + scrolled
}

/// Where a field puts its text and its placeholder
/// (`InputWidget::text_box_height`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FieldText {
    /// The size the baselines belong to.
    size: f32,
    /// The height of the box the text stands in, where stated.
    height: Option<f32>,
    text: Option<Baseline>,
    placeholder: Option<Baseline>,
}

impl FieldText {
    /// `input`'s, where its text states a size, which is the placeholder's
    /// too (iced draws both in one font and size: a placeholder of another
    /// size says nothing here). The text's `centre_baseline` is counted from
    /// the middle of the text box, so where the box is stated the line's own
    /// comes from the placeholder; without one the text is the renderer's to
    /// centre. A placeholder of no size of its own is drawn in the text's
    /// face, so its `centre_baseline` counts only beside the text's own:
    /// where a patch changed the text's face, taking the text's away, the
    /// placeholder's belongs to the face before it. This guard also drops a
    /// theme file's placeholder baseline stated without the text's own,
    /// which would be valid (no preset states one: kde-breeze states both
    /// or neither); it stays only until the core clears the placeholder's
    /// stale value on such a patch.
    pub(crate) fn of(input: &InputWidget) -> Option<Self> {
        let text = input.text(WidgetState::NONE);
        let size = text_size(&text)?;
        let height = input
            .text_box_height
            .filter(|height| height.is_finite() && *height > 0.0);
        let placeholder = input.placeholder(WidgetState::NONE);
        let text = Baseline::of(&text);
        let placeholder = match text_size(&placeholder) {
            Some(own) if own != size => None,
            Some(_) => Baseline::stated(&placeholder),
            None => text.and_then(|_| Baseline::stated(&placeholder)),
        };
        Some(Self {
            size,
            height,
            text: match height {
                None => text,
                Some(_) => text.zip(placeholder).map(|(text, face)| Baseline {
                    in_line: face.in_line,
                    ..text
                }),
            },
            placeholder,
        })
    }

    /// The top of a line `line` high of text `size` large, of the
    /// placeholder where `empty`, in a field whose top is `field` and whose
    /// text lies round `middle`. The box is centred there, its top rounded
    /// up to a whole logical pixel of the field.
    pub(crate) fn top(self, size: f32, empty: bool, field: f32, middle: f32, line: f32) -> f32 {
        let baseline = if empty { self.placeholder } else { self.text };
        let baseline = baseline.filter(|_| size == self.size && scale::stated().is_some());
        let middle = match (baseline, self.height) {
            (Some(_), Some(height)) => {
                field + (middle - field - height / 2.0 - NOISE).ceil() + height / 2.0
            }
            _ => middle,
        };
        line_top(baseline, middle, line)
    }
}
