//! The line of a tool button that shows a text, `toolbar.text_button_stroke`.

use native_theme::{PartStated, PartStyle, Stroke};

/// `part`, `toolbar.button` in a state without the focus, with `line` for its
/// stroke where it states none: `toolbar.text_button_stroke` of a button that
/// shows a text, `None` of another. A focus's line is `toolbar.button`'s
/// alone.
pub(in crate::widgets) fn lined(mut part: PartStyle, line: Option<&Stroke>) -> PartStyle {
    if let Some(line) = line
        && !part.stated.contains(PartStated::STROKE)
    {
        part.stroke = line.clone();
        part.stated |= PartStated::STROKE;
    }
    part
}
