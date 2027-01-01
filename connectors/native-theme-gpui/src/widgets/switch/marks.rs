//! The marks that tell a switch's on and off without colour, `switch.on_mark`
//! and `switch.off_mark`, where `switch.show_state_glyphs` asks for them.

use gpui::{AnyElement, App, Hsla, InteractiveElement as _, IntoElement as _, ParentElement as _};
use gpui::{Pixels, Styled as _, div, px};
use gpui_base::LogicalStyledExt as _;
use native_theme::{Paint, PartStated, PartStyle, ResolvedTheme, Stroke, WidgetState};

use crate::widgets::{PartFrame, length};
use crate::{Mapped, Unmapped};

/// A mark as it lies on its track.
pub(in crate::widgets) struct StateMark {
    frame: PartFrame,
    /// Its width and height.
    size: [Pixels; 2],
    /// Its distance from the track's start edge, or from its end edge.
    from_start: bool,
    away: Pixels,
    selector: &'static str,
}

/// The marks of a switch of `r` at `state`, `CHECKED`, `DISABLED`, both or
/// neither, each colour of theirs as `tone` makes it: none where the theme
/// does not ask for them, and none of the two that states neither a fill nor
/// a line for the state.
///
/// # Errors
///
/// [`Unmapped`] at the home of a mark that states no size of its own, a
/// place that is not finite, or a paint gpui cannot draw.
pub(super) fn of(
    r: &ResolvedTheme,
    state: WidgetState,
    tone: impl Fn(Hsla) -> Hsla,
) -> Mapped<Vec<StateMark>> {
    if r.switch.show_state_glyphs != Some(true) {
        return Ok(Vec::new());
    }
    let marks = [
        mark(
            &r.switch.on_mark(state),
            ("switch.on_mark", "native-switch-on-mark"),
            &tone,
        )?,
        mark(
            &r.switch.off_mark(state),
            ("switch.off_mark", "native-switch-off-mark"),
            &tone,
        )?,
    ];
    Ok(marks.into_iter().flatten().collect())
}

/// The mark `part`, read at its home, found under its selector.
fn mark(
    part: &PartStyle,
    (home, selector): (&'static str, &'static str),
    tone: &impl Fn(Hsla) -> Hsla,
) -> Mapped<Option<StateMark>> {
    let filled = part.stated.contains(PartStated::FILL) && part.fill != Paint::None;
    let lined = part.stated.contains(PartStated::STROKE)
        && !matches!(part.stroke.prevailing(), Stroke::None);
    if !filled && !lined {
        return Ok(None);
    }
    let [width, height] = part.min_size.map(|side| side.and_then(length));
    let (Some(width), Some(height)) = (width, height) else {
        return Err(Unmapped(home));
    };
    let from_start = part.margin.left > 0.0;
    let away = if from_start {
        part.margin.left
    } else {
        part.margin.right
    };
    let frame = PartFrame::new(part, home)?;
    let frame = match crate::fill_color(part) {
        Some(own) => frame.filled([tone(own); 3], tone),
        None => frame,
    };
    Ok(Some(StateMark {
        frame: frame.lined(tone),
        size: [width, height],
        from_start,
        away: length(away).ok_or(Unmapped(home))?,
        selector,
    }))
}

impl StateMark {
    /// The mark on a track `track` high, centred across it.
    pub(super) fn drawn(self, track: Pixels, cx: &App) -> AnyElement {
        let [width, height] = self.size;
        let top = px((f32::from(track) - f32::from(height)) / 2.);
        let selector = self.selector;
        let placed = self.frame.absolute().top(top).w(width).h(height);
        let placed = if self.from_start {
            placed.inset_s(self.away, cx)
        } else {
            placed.inset_e(self.away, cx)
        };
        placed
            .child(
                div()
                    .absolute()
                    .size_full()
                    .debug_selector(move || selector.into()),
            )
            .into_any_element()
    }
}
