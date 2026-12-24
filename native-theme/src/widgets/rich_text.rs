//! Rich text: the inline code, the list markers and the block quotes a text
//! view draws in a document, such as one from Markdown (backlog 5481).

use super::WidgetOrigin;
use crate::layout::TitleAlign;
use crate::style::{PartStyle, TextStyle};

/// The look of a rich-text document's own elements, as a text view draws
/// them: inline code, a list's markers and a block quote. The document's
/// plain text is the view's text, as elsewhere; this widget holds what
/// differs from it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct RichTextWidget {
    /// Native or synthesized. Where a preset states no part of the widget,
    /// it has not read its platform for it yet, and `Native` says nothing
    /// there.
    pub origin: WidgetOrigin,
    /// Inline code's box round its text: its fill, its line and its corners.
    pub code: PartStyle,
    /// Inline code's text.
    pub code_label: TextStyle,
    /// A bulleted list item's marker: its fill, its size (`min_size`) and
    /// its corners, centred on the item's first line,
    /// [`bullet_gap`](Self::bullet_gap) before the item's text.
    pub bullet: PartStyle,
    /// A numbered list item's marker, its number and the mark after it
    /// ("1."), as text.
    pub number: TextStyle,
    /// Where a numbered list's markers stand in their column, before the
    /// item's text; `None` where no source states it.
    pub number_align: Option<TitleAlign>,
    /// How far each level of a list indents its items' text from the edge
    /// of the document's text, in logical pixels; `None` where no source
    /// states it.
    pub list_indent: Option<f32>,
    /// The distance from a bullet's trailing edge to its item's text, in
    /// logical pixels; `None` where no source states it.
    pub bullet_gap: Option<f32>,
    /// A block quote's box: its distance from the edges of the document's
    /// text (`margin`), its line and its fill.
    pub quote: PartStyle,
    /// A block quote's text.
    pub quote_label: TextStyle,
}

impl RichTextWidget {
    /// A rich-text widget of these parts, no metric stated.
    pub(crate) fn new(
        origin: WidgetOrigin,
        code: PartStyle,
        code_label: TextStyle,
        bullet: PartStyle,
        number: TextStyle,
        quote: PartStyle,
        quote_label: TextStyle,
    ) -> Self {
        Self {
            origin,
            code,
            code_label,
            bullet,
            number,
            number_align: None,
            list_indent: None,
            bullet_gap: None,
            quote,
            quote_label,
        }
    }

    /// A rich-text widget that states nothing: every part empty, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            PartStyle::default(),
            TextStyle::default(),
            PartStyle::default(),
            TextStyle::default(),
            PartStyle::default(),
            TextStyle::default(),
        )
    }

    /// Whether the rich text is the platform's own.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }
}
