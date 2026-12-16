//! A text style of the theme as egui lays it: its face, its size and its line box.

use std::sync::Arc;

use native_theme_egui::egui;
use native_theme_egui::native_theme::{TextStated, TextStyle};
use native_theme_egui::{ThemeAtlas, text_color_of};

use crate::scope;

/// `text`'s font in `ui`: its size where stated, lowered to the atlas's `text_size_cap`, else the
/// `Body` slot's of the `Ui`'s style, in the family the atlas draws it in
/// (`ThemeAtlas::font_family`).
pub(crate) fn font(ui: &egui::Ui, atlas: &ThemeAtlas, text: &TextStyle) -> egui::FontId {
    let size = text
        .stated
        .contains(TextStated::SIZE_PX)
        .then_some(text.size_px)
        .and_then(scope::length)
        .filter(|size| *size > 0.0)
        .map(|size| atlas.text_size_cap().map_or(size, |cap| size.min(cap)));
    let size = size.unwrap_or_else(|| egui::TextStyle::Body.resolve(ui.style()).size);
    egui::FontId::new(size, atlas.font_family(text))
}

/// `words` in `text`'s font, its line box where stated, and its colour where stated (else the
/// text colour it is painted in).
pub(crate) fn rich(
    ui: &egui::Ui,
    atlas: &ThemeAtlas,
    text: &TextStyle,
    words: impl Into<String>,
) -> egui::RichText {
    let rich = egui::RichText::new(words)
        .font(font(ui, atlas, text))
        .line_height(line_height(text));
    match text_color_of(text) {
        Some(color) => rich.color(color),
        None => rich,
    }
}

/// `text`'s line box where stated.
pub(crate) fn line_height(text: &TextStyle) -> Option<f32> {
    text.stated
        .contains(TextStated::LINE_HEIGHT)
        .then_some(text.line_height)
        .and_then(scope::length)
}

/// `rich` laid as one line, cut with an ellipsis at `width`.
pub(crate) fn line(ui: &egui::Ui, rich: egui::RichText, width: f32) -> Arc<egui::Galley> {
    egui::WidgetText::from(rich).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        width,
        egui::FontSelection::Default,
    )
}
