//! The marks that tell a switch's on and off without colour: `switch.on_mark` and
//! `switch.off_mark`, where the theme states `switch.show_state_glyphs` `true`.

use native_theme_egui::Note;
use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui;
use native_theme_egui::native_theme::{PartStyle, ResolvedTheme, WidgetState};

use crate::indicator::{Outline, line_inset, under_line};
use crate::{fade, reads, scope};

/// Whether the theme states that the track shows its marks.
fn are_shown(r: &ResolvedTheme) -> bool {
    r.switch.show_state_glyphs == Some(true)
}

/// A [`Note::Unmapped`] in `unmapped` at the fill of each mark the theme shows that it states as
/// layers that are all gradients, read as unstated ([`reads::fill`]).
pub(super) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    if !are_shown(r) {
        return;
    }
    let (sw, off, on) = (&r.switch, WidgetState::NONE, WidgetState::CHECKED);
    for (part, home) in [
        (sw.on_mark(off), "switch.on_mark(NONE).fill"),
        (sw.on_mark(on), "switch.on_mark(CHECKED).fill"),
        (sw.off_mark(off), "switch.off_mark(NONE).fill"),
        (sw.off_mark(on), "switch.off_mark(CHECKED).fill"),
    ] {
        let _ = reads::fill(&part, home, unmapped);
    }
}

/// One mark at a switch's state.
pub(super) struct Mark {
    /// Its name among the switch's [`crate::parts::Parts`].
    pub(super) name: &'static str,
    pub(super) rect: egui::Rect,
    part: PartStyle,
    fill: Option<egui::Color32>,
    line: Option<(egui::Color32, f32)>,
    /// Whether a disabled switch's mark has a colour of its own, which takes no fade
    /// ([`fade::own_disabled`]).
    own: bool,
}

/// The marks a switch at `state` shows on `track`, laid from its right end where `rtl`: each in
/// its `min_size`, the side of its `margin` above zero its distance from that end of the track,
/// centred across it. One with neither a fill nor a line for the state, or with no size, is none.
pub(super) fn of(r: &ResolvedTheme, state: WidgetState, track: egui::Rect, rtl: bool) -> Vec<Mark> {
    if !are_shown(r) {
        return Vec::new();
    }
    let sw = &r.switch;
    let on = mark("on_mark", |q| sw.on_mark(q), state, track, rtl);
    let off = mark("off_mark", |q| sw.off_mark(q), state, track, rtl);
    on.into_iter().chain(off).collect()
}

fn mark(
    name: &'static str,
    style: impl Fn(WidgetState) -> PartStyle,
    state: WidgetState,
    track: egui::Rect,
    rtl: bool,
) -> Option<Mark> {
    let part = style(state);
    let fill = |q| {
        let fill = reads::fill(&style(q), "switch.on_mark(NONE).fill", &mut Vec::new());
        fill.filter(|color| color.a() > 0)
    };
    let line = reads::stroke_color_of(&part)
        .zip(reads::stroke_width_of(&part))
        .filter(|(_, width)| width.is_finite() && *width > 0.0);
    let (filled, rect) = (fill(state), place(&part, track, rtl)?);
    if filled.is_none() && line.is_none() {
        return None;
    }
    let ink = |q| fill(q).or_else(|| reads::stroke_color_of(&style(q)));
    let own = state.contains(WidgetState::DISABLED) && fade::own_disabled(state, ink).is_some();
    Some(Mark {
        name,
        rect,
        part,
        fill: filled,
        line,
        own,
    })
}

/// Where the mark `part` stands on `track`; `None` where the theme states no size above zero of
/// it, or a length that is not finite.
fn place(part: &PartStyle, track: egui::Rect, rtl: bool) -> Option<egui::Rect> {
    let [width, height] = part.min_size;
    let size = egui::vec2(scope::length(width?)?, scope::length(height?)?);
    let (start, end) = (part.margin.left, part.margin.right);
    let along = if end > 0.0 && start <= 0.0 {
        track.width() - end - size.x
    } else {
        start
    };
    let left = match rtl {
        true => track.right() - along - size.x,
        false => track.left() + along,
    };
    let rect = egui::Rect::from_min_size(egui::pos2(left, track.center().y - 0.5 * size.y), size);
    (rect.is_finite() && rect.is_positive()).then_some(rect)
}

impl Mark {
    /// Paints it, each of its colours as `faded` gives it, told whether it is the disabled
    /// mark's own.
    pub(super) fn paint(
        &self,
        painter: &egui::Painter,
        faded: impl Fn(bool, egui::Color32) -> egui::Color32,
    ) {
        let radius = reads::radius(
            &self.part,
            Some(self.rect.width()),
            Some(self.rect.height()),
        );
        let corners = to_corner_radius(egui::CornerRadius::ZERO, radius.unwrap_or_default());
        let line = self.line.map_or(egui::Stroke::NONE, |(color, width)| {
            egui::Stroke::new(width, faded(self.own, color))
        });
        let bed = (under_line(&self.part), line_inset(&self.part));
        let fill = self.fill.map(|color| faded(self.own, color));
        Outline::Box(self.rect, corners).paint_part(painter, &self.part, fill, line, bed);
    }
}
