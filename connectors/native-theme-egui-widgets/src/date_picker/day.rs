//! A day of the grid where the theme states its own box and number, `calendar.day` and
//! `calendar.day_label`: what they do not state is the list's highlight and label, as the grid
//! draws a day without them.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    CalendarDay, CalendarQuery, CalendarWidget, PartStated, PartStyle, ResolvedTheme, TextStated,
    TextStyle, WidgetState,
};
use native_theme_egui::{
    Note, ThemeAtlas, edge_strokes_of, padding_of, paint_edges, stroke_width_of,
};

use super::grid::Letters;
use crate::highlight::Highlight;
use crate::{reads, scope};

const FILL_HOME: &str = "calendar.day.fill";

/// The theme's days.
#[derive(Clone, Debug)]
pub(super) struct Days {
    calendar: CalendarWidget,
    atlas: ThemeAtlas,
}

/// One day's stated look.
pub(super) struct Day {
    part: PartStyle,
    label: TextStyle,
}

impl Days {
    pub(super) fn of(atlas: Option<&ThemeAtlas>, r: Option<&ResolvedTheme>) -> Option<Self> {
        let (atlas, r) = atlas.zip(r)?;
        Some(Self {
            calendar: r.calendar.clone(),
            atlas: atlas.clone(),
        })
    }

    pub(super) fn at(&self, day: CalendarDay, state: WidgetState) -> Day {
        let q = CalendarQuery::new(state).variant(day);
        Day {
            part: self.calendar.day(q),
            label: self.calendar.day_label(q),
        }
    }

    /// The stated size of a resting day's box.
    pub(super) fn size(&self) -> egui::Vec2 {
        let [wide, high] = self.at(CalendarDay::InMonth, WidgetState::NONE).size();
        egui::vec2(wide.unwrap_or_default(), high.unwrap_or_default())
    }

    /// The letters of `day`, `own` with what `calendar.day_label` states in place of it; `None`
    /// where it states none but a colour ([`Day::color`]).
    pub(super) fn letters(&self, ui: &egui::Ui, day: &Day, own: &Letters) -> Option<Letters> {
        let label = &day.label;
        let has = |bit| label.stated.contains(bit);
        if label.stated.difference(TextStated::COLOR).is_empty() {
            return None;
        }
        let mut style = own.style.clone()?;
        if has(TextStated::FAMILY) {
            style.family = label.family.clone();
        }
        if has(TextStated::SIZE_PX) {
            style.size_px = label.size_px;
        }
        if has(TextStated::WEIGHT) {
            style.weight = label.weight;
        }
        if has(TextStated::STYLE) {
            style.style = label.style;
        }
        if has(TextStated::LINE_HEIGHT) {
            style.line_height = label.line_height;
        }
        style.stated |= label.stated;
        Some(Letters::of(ui, Some(&self.atlas), Some(&style), own.color))
    }
}

impl Day {
    fn size(&self) -> [Option<f32>; 2] {
        self.part
            .min_size
            .map(|side| side.and_then(scope::length).filter(|side| *side > 0.0))
    }

    /// The stated colour of its number.
    pub(super) fn color(&self) -> Option<egui::Color32> {
        reads::text_color_of(&self.label)
    }

    /// Its box: the stated size, its least, in the middle of `cell`, more where its number, `text`
    /// large, needs it in the stated padding; an axis without a size `own`'s.
    pub(super) fn place(&self, cell: egui::Rect, own: egui::Rect, text: egui::Vec2) -> egui::Rect {
        let [wide, high] = self.size();
        let [top, right, bottom, left] =
            padding_of(&self.part).map(|side| side.and_then(scope::length).unwrap_or_default());
        let mut rect = own;
        if let Some(wide) = wide {
            let half = 0.5 * wide.max(left + text.x + right);
            rect.min.x = cell.center().x - half;
            rect.max.x = cell.center().x + half;
        }
        if let Some(high) = high {
            let half = 0.5 * high.max(top + text.y + bottom);
            rect.min.y = cell.center().y - half;
            rect.max.y = cell.center().y + half;
        }
        rect
    }

    /// Its box's look over `own`, that of a day without one of its own, whose corners are
    /// `corners`; `own` where the theme states none.
    pub(super) fn highlight(
        &self,
        own: Option<Highlight>,
        corners: egui::CornerRadius,
    ) -> Option<Highlight> {
        let drawn = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
        if !self.part.stated.intersects(drawn) {
            return own;
        }
        let under = own.unwrap_or(Highlight {
            fill: None,
            line: egui::Stroke::NONE,
            corners,
            under_line: 0.0,
        });
        let mut lit = Highlight::of_at(Some(&self.part), under, FILL_HOME, &mut Vec::new());
        if !self.part.stated.contains(PartStated::STROKE) {
            lit.line = under.line;
            lit.under_line = under.under_line;
        }
        Some(lit)
    }

    /// The lines of a box that has not one all round: a line along each edge that states one.
    pub(super) fn paint_lines(&self, ui: &egui::Ui, rect: egui::Rect) {
        let apart = stroke_width_of(&self.part).is_none();
        if apart && edge_strokes_of(&self.part).iter().any(Option::is_some) {
            paint_edges(ui.painter(), rect, &self.part);
        }
    }
}

/// The fills of a day egui cannot paint, for `crate::fills_unmapped`.
pub(super) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    for day in [
        CalendarDay::InMonth,
        CalendarDay::Today,
        CalendarDay::OtherMonth,
    ] {
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::SELECTED,
            WidgetState::DISABLED,
        ] {
            let part = r.calendar.day(CalendarQuery::new(state).variant(day));
            let _ = reads::fill(&part, FILL_HOME, unmapped);
        }
    }
}
