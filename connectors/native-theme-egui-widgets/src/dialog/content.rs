//! What a dialog's body holds (`dialog.text_align`, `DialogTextAlign::StartWithContent`), read
//! from what it painted: egui tells no text from another widget.

use native_theme_egui::egui;
use native_theme_egui::native_theme::DialogTextAlign;

use crate::text::each_shape;

/// Whether the body painted in `ui` since `first` was the next shape puts its texts at the
/// leading edge where `text` states `StartWithContent`: where it painted anything but texts and
/// pictures, a control of the application's or its check box, or `body_lines` lines of text or
/// more. `None` where `text` states otherwise, and where nothing painted shows.
pub(super) fn leads(
    ui: &egui::Ui,
    first: egui::layers::ShapeIdx,
    text: Option<DialogTextAlign>,
) -> Option<bool> {
    let Some(DialogTextAlign::StartWithContent { body_lines }) = text else {
        return None;
    };
    if !ui.is_visible() || ui.opacity() <= 0.0 {
        return None;
    }
    let mut found = Found::default();
    each_shape(ui, first, |shape| found.add(shape));
    let most = usize::try_from(body_lines).unwrap_or(usize::MAX);
    Some(found.control || found.lines >= most.max(1))
}

#[derive(Clone, Copy, Debug, Default)]
struct Found {
    /// The lines of its texts.
    lines: usize,
    /// Whether it painted anything that is no text and no picture.
    control: bool,
}

impl Found {
    fn add(&mut self, shape: &egui::Shape) {
        match shape {
            egui::Shape::Noop => {}
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| self.add(shape)),
            egui::Shape::Text(text) => {
                self.lines = self.lines.saturating_add(text.galley.rows.len());
            }
            egui::Shape::Rect(rect) => {
                let bare = rect.fill.a() == 0 && rect.stroke.is_empty();
                self.control |= rect.brush.is_none() && !bare;
            }
            _ => self.control = true,
        }
    }
}
