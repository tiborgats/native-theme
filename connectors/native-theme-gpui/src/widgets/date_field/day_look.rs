//! What the theme states of a calendar's days themselves (`calendar.day`,
//! `calendar.day_label`), over the list's highlight and text.

use gpui::Hsla;
use native_theme::{
    CalendarDay, CalendarQuery, ListQuery, PartStated, ResolvedTheme, TextStated, WidgetState,
};

use super::super::frame::or_rounded;
use super::super::{FrameParts, LabelFont, PartFrame, laid_over, length};
use crate::Mapped;

/// The states a day rests in: one the user may choose, the chosen one, and
/// each of them where it may not be chosen.
const STATES: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::SELECTED,
    WidgetState::DISABLED,
    WidgetState::DISABLED.union(WidgetState::SELECTED),
];

const DAYS: [CalendarDay; 3] = [
    CalendarDay::InMonth,
    CalendarDay::Today,
    CalendarDay::OtherMonth,
];

/// A day's own look in one resting state.
pub(super) struct DayLook {
    /// Its box at rest, under the pointer and pressed: `calendar.day` over
    /// `list.highlight` at the same state; `None` where the theme states
    /// nothing of it, and the highlight is the list's alone.
    pub(super) parts: Option<FrameParts>,
    /// The box's stated least width and height, each where stated; `None` where
    /// neither is, and the highlight's margin places it.
    pub(super) size: Option<[Option<f32>; 2]>,
    /// The number's stated colour at rest, under the pointer and pressed
    /// ([`DayLook::letters`]).
    pub(super) text: [Option<Hsla>; 3],
    /// The number's font, where the theme states anything of it.
    pub(super) font: Option<LabelFont>,
    /// Whether the theme states the number's weight.
    pub(super) weighs: bool,
}

/// The looks the theme states, by the day and its state.
#[derive(Default)]
pub(super) struct DayLooks(Vec<(CalendarDay, WidgetState, DayLook)>);

impl DayLooks {
    /// What `r` states of its days; where `placed`, as its
    /// `calendar.table_placement` gives today and another month's days their
    /// colours, no colour of these. A box without corners has gpui-component's
    /// day's, `layout.corner_radius`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where a stated box is none gpui can draw, or a
    /// number's font lacks what a label needs.
    pub(super) fn of(r: &ResolvedTheme, placed: bool) -> Mapped<Self> {
        let mut looks = Vec::new();
        for day in DAYS {
            for state in STATES {
                if let Some(look) = DayLook::of(r, day, state, placed)? {
                    looks.push((day, state, look));
                }
            }
        }
        Ok(Self(looks))
    }

    pub(super) fn get(&self, day: CalendarDay, state: WidgetState) -> Option<&DayLook> {
        let mut looks = self.0.iter();
        let (_, _, look) = looks.find(|(d, s, _)| (*d, *s) == (day, state))?;
        Some(look)
    }

    /// The greatest stated width and height of a box: no cell is smaller.
    pub(super) fn largest(&self) -> [f32; 2] {
        let sizes = self.0.iter().filter_map(|(_, _, look)| look.size);
        sizes.fold([0.0; 2], |[w, h], [width, height]| {
            [
                w.max(width.unwrap_or_default()),
                h.max(height.unwrap_or_default()),
            ]
        })
    }
}

impl DayLook {
    /// The colour `r` states for the number of `day` at `state`. One that
    /// may not be chosen (`DISABLED`) has none where no rule states it for
    /// that state: the colour given is then an enabled day's, which would
    /// not tell the two apart. One whose own box has a fill of that state
    /// keeps its colour, as the fill tells them apart (Windows' today,
    /// windows.md E147), and so does another month's day the colour that
    /// month's days have of their own, as it fades them already.
    fn letters(r: &ResolvedTheme, day: CalendarDay, state: WidgetState) -> Option<Hsla> {
        let asked = |day| {
            let query = CalendarQuery::new(state).variant(day);
            query.asking(WidgetState::DISABLED)
        };
        let at = |day| r.calendar.day_label(asked(day));
        let label = at(day);
        let colour = crate::text_color_of(&label);
        let filled = r.calendar.day(asked(day)).from_state;
        let told = !state.contains(WidgetState::DISABLED)
            || label.from_state.contains(TextStated::COLOR)
            || filled.contains(PartStated::FILL)
            || (day == CalendarDay::OtherMonth
                && colour != crate::text_color_of(&at(CalendarDay::InMonth)));
        colour.filter(|_| told)
    }

    fn of(
        r: &ResolvedTheme,
        day: CalendarDay,
        state: WidgetState,
        placed: bool,
    ) -> Mapped<Option<Self>> {
        let asked = |s: WidgetState| CalendarQuery::new(s).variant(day);
        let own = FrameParts::of(state, |s| r.calendar.day(asked(s)));
        let states_box = [&own.rest, &own.hovered, &own.pressed]
            .into_iter()
            .any(|part| !part.stated.is_empty() || part.min_size != [None; 2]);
        let label = r.calendar.day_label(asked(state));
        let pointed = [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED];
        let text = if placed && day != CalendarDay::InMonth {
            [None; 3]
        } else {
            pointed.map(|s| Self::letters(r, day, state | s))
        };
        let lettered = !label.stated.difference(TextStated::COLOR).is_empty();
        if !states_box && !lettered && text == [None; 3] {
            return Ok(None);
        }
        let parts = states_box.then(|| {
            FrameParts::of(state, |s| {
                let under = or_rounded(r.list.highlight(ListQuery::new(s)), r.layout.corner_radius);
                laid_over::part(under, &r.calendar.day(asked(s)))
            })
        });
        if let Some(parts) = &parts {
            PartFrame::answering("own-day", parts, "calendar.day")?;
        }
        let size = own
            .rest
            .min_size
            .map(|side| side.and_then(length))
            .map(|side| side.map(f32::from));
        let font = lettered.then(|| {
            let text = laid_over::text(r.list.item_label(ListQuery::new(state)), &label);
            LabelFont::of(
                &text,
                r.typography.line_height_multiplier,
                "calendar.day_label",
            )
        });
        Ok(Some(Self {
            parts,
            size: (size != [None; 2]).then_some(size),
            text,
            font: font.transpose()?,
            weighs: label.stated.contains(TextStated::WEIGHT),
        }))
    }
}
