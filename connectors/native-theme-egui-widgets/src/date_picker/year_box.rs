//! The raised box a year is entered in (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K241).

use native_theme_egui::egui;
use native_theme_egui::native_theme::{BevelFrame, PartStyle, ResolvedTheme, WidgetState};
use native_theme_egui::{Note, padding_of, to_color32};

use crate::field::{Bare, Field};
use crate::{reads, scope, text};

/// The box a theme states in `calendar.year_popup`, `year_bevel` and `year_field_chars`.
#[derive(Clone, Copy, Debug)]
pub(super) struct YearBox<'a> {
    r: &'a ResolvedTheme,
    part: &'a PartStyle,
    bevel: &'a BevelFrame,
}

impl<'a> YearBox<'a> {
    /// The box of `r`; `None` where it states no bevel.
    pub(super) fn of(r: &'a ResolvedTheme) -> Option<Self> {
        Some(Self {
            r,
            part: &r.calendar.year_popup,
            bevel: r.calendar.year_bevel.as_ref()?,
        })
    }

    /// The box with the field `id` of `year`, whose text alone stands in it.
    pub(super) fn show(
        &self,
        ui: &mut egui::Ui,
        id: egui::Id,
        year: &mut String,
    ) -> egui::Response {
        let bevel = self.bevel.width();
        let [top, right, bottom, left] = padding_of(self.part).map(|side| {
            let side = side.and_then(scope::length);
            side.unwrap_or(bevel)
        });
        let whole = |side: f32| egui::Margin::from(side).left;
        let fill = reads::fill(self.part, FILL_HOME, &mut Vec::new());
        let radius = reads::radius(self.part, None, None).unwrap_or_default();
        let frame = egui::Frame::new()
            .inner_margin(egui::Margin {
                left: whole(left),
                right: whole(right),
                top: whole(top),
                bottom: whole(bottom),
            })
            .corner_radius(radius)
            .fill(fill.unwrap_or(ui.visuals().text_edit_bg_color()));
        let font = egui::TextStyle::Body.resolve(ui.style());
        let chars = self.r.calendar.year_field_chars.and_then(scope::length);
        let qt = text::qt_metrics(ui.ctx());
        let width = chars.map(|chars| {
            // a character's width in whole points, as Qt's metrics give it, where the theme
            // states them (`typography.text_metrics`); else egui's own advance
            let advance = ui.fonts_mut(|fonts| fonts.glyph_width(&font, 'x'));
            let advance = if qt { advance.round() } else { advance };
            left + chars * advance + right
        });
        let line = self.r.input.text_box_height.and_then(scope::length);
        let line = line
            .or_else(|| text::line_height(&self.r.input.text(WidgetState::NONE)))
            .unwrap_or_else(|| ui.fonts_mut(|fonts| fonts.row_height(&font)));
        let field = Field {
            id,
            width,
            enabled: true,
            trailing: 0.0,
            bare: Some(Bare {
                frame,
                height: top + line + bottom,
            }),
            least: None,
            corners: None,
            escape: false,
        };
        let (response, _) = field.show(ui, year, &[], |_, _, _| {});
        self.raise(ui, response.rect);
        response
    }

    /// The bevel in the outermost pixels of `rect`, its lines on whole ones.
    fn raise(&self, ui: &egui::Ui, rect: egui::Rect) {
        let ppp = ui.pixels_per_point();
        let on_pixel = |at: f32| (at * ppp).round() / ppp;
        let outer = egui::Rect::from_min_max(
            egui::pos2(on_pixel(rect.left()), on_pixel(rect.top())),
            egui::pos2(on_pixel(rect.right()), on_pixel(rect.bottom())),
        );
        let (line, mid) = (self.bevel.line_width, self.bevel.mid_width);
        let [light, middle, dark] =
            [self.bevel.light, self.bevel.mid, self.bevel.dark].map(to_color32);
        // the light line is the outermost at the left and top, over its whole length, the dark
        // one at the right and bottom; the innermost the other way round
        for (from, to, above, below) in [
            (0.0, line, light, dark),
            (line, line + mid, middle, middle),
            (line + mid, self.bevel.width(), dark, light),
        ] {
            let ring = outer.shrink(on_pixel(from));
            let width = on_pixel(to) - on_pixel(from);
            let vertical = |x: f32| egui::Rect::from_x_y_ranges(x..=x + width, ring.y_range());
            let level = |y: f32| egui::Rect::from_x_y_ranges(ring.x_range(), y..=y + width);
            for (strip, color) in [
                (vertical(ring.right() - width), below),
                (level(ring.bottom() - width), below),
                (vertical(ring.left()), above),
                (level(ring.top()), above),
            ] {
                let square = egui::CornerRadius::ZERO;
                ui.painter().rect_filled(strip, square, color);
            }
        }
    }
}

const FILL_HOME: &str = "calendar.year_popup.fill";

/// The fill of the box egui cannot paint, for `crate::fills_unmapped`.
pub(super) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    if let Some(year) = YearBox::of(r) {
        let _ = reads::fill(year.part, FILL_HOME, unmapped);
    }
}
