//! A day of the grid where the theme states its own box and number, `calendar.day` and
//! `calendar.day_label`: what they do not state is the list's highlight and label, as the grid
//! draws a day without them; the weekdays' names over them (`calendar.weekday_label`), and the
//! line over a day that cannot be chosen (`calendar.refused_day_strike`).

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    CalendarDay, CalendarQuery, CalendarWidget, PartStated, PartStyle, ResolvedTheme, StyleQuery,
    TextStated, TextStyle, WidgetState,
};
use native_theme_egui::{
    Note, ThemeAtlas, disabled_label, edge_strokes_of, padding_of, paint_edges, stroke_width_of,
    to_color32,
};

use super::grid::Letters;
use crate::highlight::Highlight;
use crate::indicator::{Outline, line_inset};
use crate::{fade, reads, scope};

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

    /// What a cell holds at least: the box of any day, its number in its own letters, `own` with
    /// what `calendar.day_label` states.
    pub(super) fn size(&self, ui: &egui::Ui, own: &Letters) -> egui::Vec2 {
        let mut most = egui::Vec2::ZERO;
        for which in [
            CalendarDay::InMonth,
            CalendarDay::Today,
            CalendarDay::OtherMonth,
        ] {
            for state in [WidgetState::NONE, WidgetState::SELECTED] {
                let day = self.at(which, state);
                let letters = self.letters(ui, &day, own);
                let number = letters.as_ref().unwrap_or(own).size(ui, "88");
                let [wide, high] = day.boxed(number);
                let held = egui::vec2(wide.unwrap_or(number.x), high.unwrap_or(number.y));
                most = most.max(held);
            }
        }
        most
    }

    /// The stated colour of the number of a day `which` that cannot be chosen: the one the theme
    /// states for it alone, else its own dimmed by `colors.disabled_opacity`, or, where that is 1,
    /// the theme's disabled text.
    pub(super) fn off_color(&self, ui: &egui::Ui, which: CalendarDay) -> Option<egui::Color32> {
        let r = self.atlas.resolved(ui.ctx())?;
        let off = WidgetState::DISABLED;
        let alpha = r.colors.disabled_opacity;
        let ask = |q: StyleQuery| CalendarQuery::new(q.state).asking(q.asked).variant(which);
        let label = |q| r.calendar.day_label(ask(q));
        reads::text_color_of(&label(StyleQuery::new(off)))?;
        let dimmed = disabled_label(
            r,
            off,
            alpha,
            egui::Color32::TRANSPARENT,
            |q| r.calendar.day(ask(q)),
            label,
        );
        let color = reads::text_color_of(&dimmed)?;
        let own = fade::own_disabled_label(off, |state| label(StyleQuery::new(state)));
        Some(own.unwrap_or(color.gamma_multiply(alpha)))
    }

    /// The letters of `day`, `own` with what `calendar.day_label` states in place of it; `None`
    /// where it states none but a colour ([`Day::color`]).
    pub(super) fn letters(&self, ui: &egui::Ui, day: &Day, own: &Letters) -> Option<Letters> {
        self.over(ui, &day.label, own)
    }

    /// `own` with what `label` states in place of it; `None` where that is none but a colour.
    fn over(&self, ui: &egui::Ui, label: &TextStyle, own: &Letters) -> Option<Letters> {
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

    /// The letters of the weekdays' names, `own` a day's without its own text: what
    /// `calendar.weekday_label` states over what `calendar.day_label` does.
    pub(super) fn names(&self, ui: &egui::Ui, own: Letters) -> Letters {
        let day = self.at(CalendarDay::InMonth, WidgetState::NONE).label;
        [&day, &self.calendar.weekday_label]
            .into_iter()
            .fold(own, |own, label| {
                let color = reads::text_color_of(label).unwrap_or(own.color);
                let mut over = self.over(ui, label, &own).unwrap_or(own);
                over.color = color;
                over
            })
    }

    /// The colour of the line over the day `which` in `state` that cannot be chosen, where it is
    /// the number's: on today and in a disabled calendar the one `calendar.day_label` states for
    /// the state (windows.md E147), dimmed as the number is where the day is `off`; `None` on any
    /// other day, and where the theme states none.
    pub(super) fn strike_color(
        &self,
        ui: &egui::Ui,
        (which, state): (CalendarDay, WidgetState),
        off: bool,
    ) -> Option<egui::Color32> {
        if which != CalendarDay::Today && ui.is_enabled() {
            None
        } else if off {
            self.off_color(ui, which)
        } else {
            self.at(which, state).color()
        }
    }

    /// `calendar.refused_day_strike` over a day whose box is `rect`, its number `font` large, in
    /// `color` or, without one, its own; nothing where the theme states none or a length egui
    /// cannot draw.
    pub(super) fn strike(
        &self,
        ui: &egui::Ui,
        rect: egui::Rect,
        font: f32,
        color: Option<egui::Color32>,
    ) {
        let Some(strike) = self.calendar.refused_day_strike else {
            return;
        };
        let (Some(width), Some(_)) = (scope::length(strike.width), scope::length(strike.side_em))
        else {
            return;
        };
        let ends = strike
            .line(rect.size().into(), font)
            .map(|end| crate::vectors::moved(rect.min, end.into()));
        let color = color.unwrap_or_else(|| to_color32(strike.color));
        ui.painter()
            .line_segment(ends, egui::Stroke::new(width, color));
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

    /// Its box's width and height where the theme states a size: that one, its least, or more
    /// where its number, `text` large, needs it in the stated padding.
    fn boxed(&self, text: egui::Vec2) -> [Option<f32>; 2] {
        let [wide, high] = self.size();
        let [top, right, bottom, left] =
            padding_of(&self.part).map(|side| side.and_then(scope::length).unwrap_or_default());
        [
            wide.map(|wide| wide.max(left + text.x + right)),
            high.map(|high| high.max(top + text.y + bottom)),
        ]
    }

    /// Its box ([`Self::boxed`]) in the middle of `cell`; an axis without a size `own`'s.
    pub(super) fn place(&self, cell: egui::Rect, own: egui::Rect, text: egui::Vec2) -> egui::Rect {
        let [wide, high] = self.boxed(text);
        let mut rect = own;
        if let Some(wide) = wide {
            let half = 0.5 * wide;
            rect.min.x = cell.center().x - half;
            rect.max.x = cell.center().x + half;
        }
        if let Some(high) = high {
            let half = 0.5 * high;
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

    /// Its box `rect` as `lit` ([`Self::highlight`]), the line's centre as far inside the edge as
    /// the theme states it, and over it a line along each edge that states one where the box has
    /// not one all round.
    pub(super) fn paint(&self, ui: &egui::Ui, rect: egui::Rect, lit: Option<Highlight>) {
        if let Some(lit) = lit {
            let inset = line_inset(&self.part);
            Outline::stated_box(rect, &self.part, lit.corners).paint_at(
                ui.painter(),
                lit.fill,
                lit.line,
                (lit.under_line, inset),
            );
        }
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
