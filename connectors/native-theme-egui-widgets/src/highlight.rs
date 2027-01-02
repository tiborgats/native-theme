//! The highlight of a list's row (`list.highlight`) where this crate paints it: under a day of
//! the calendar, under a colour of a drop-down; and a side bar's item (`sidebar.item`), drawn alike.

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui;
use native_theme_egui::native_theme::PartStyle;
use native_theme_egui::{Note, stroke_color_over, stroke_width_of};

use crate::indicator::{Outline, under_line};
use crate::reads;

/// The box of a highlight in one state.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Highlight {
    pub(crate) fill: Option<egui::Color32>,
    pub(crate) line: egui::Stroke,
    pub(crate) corners: egui::CornerRadius,
    pub(crate) under_line: f32,
}

impl Highlight {
    /// `part`, `own`'s fill, line and corners where the theme states none of them.
    pub(crate) fn of(part: Option<&PartStyle>, own: Self, unmapped: &mut Vec<Note>) -> Self {
        Self::of_at(part, own, "list.highlight.fill", unmapped)
    }

    /// [`Self::of`] for a highlight whose fill's home is `home`.
    pub(crate) fn of_at(
        part: Option<&PartStyle>,
        own: Self,
        home: &'static str,
        unmapped: &mut Vec<Note>,
    ) -> Self {
        let Some(part) = part.filter(|part| !part.stated.is_empty()) else {
            return own;
        };
        let fill = reads::fill(part, home, unmapped);
        let line = stroke_width_of(part)
            .zip(reads::stroke_color_of(part))
            .map(|(width, color)| egui::Stroke::new(width, stroke_color_over(part, color, fill)));
        let square = egui::CornerRadius::ZERO;
        Self {
            fill: fill.or(own.fill),
            line: line.unwrap_or(egui::Stroke::NONE),
            corners: reads::radius_of(part)
                .map_or(own.corners, |radius| to_corner_radius(square, radius)),
            under_line: under_line(part),
        }
    }

    #[cfg(feature = "datepicker")]
    pub(crate) fn paint(&self, ui: &egui::Ui, rect: egui::Rect) {
        Outline::Box(rect, self.corners).paint(ui.painter(), self.fill, self.line, self.under_line);
    }

    /// Paints the box at `rect` as `part`'s own, which the look was read from
    /// ([`Outline::paint_part`]).
    pub(crate) fn paint_part(&self, ui: &egui::Ui, rect: egui::Rect, part: &PartStyle) {
        let bed = (self.under_line, None);
        let outline = Outline::Box(rect, self.corners);
        outline.paint_part(ui.painter(), part, self.fill, self.line, bed);
    }
}
