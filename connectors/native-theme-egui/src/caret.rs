//! The blink of a text field's caret where the theme states more of it than egui draws (the
//! 0.8.4 spec, §2.1): the fade of its edges (`caret.fade_ms`) and the time after which it stops
//! blinking, the caret shown (`caret.blink_timeout_ms`).
//!
//! egui's `TextEdit` paints its caret or leaves it out by a clock of its own, which no other
//! crate may read or end (egui-0.38.1 `src/text_selection/visuals.rs`, `paint_text_cursor`). So
//! while a text field has the focus under such a theme, the styles it reads show the caret for an
//! endless time ([`shown`]): egui then paints it in every pass and asks for no repaint, as no
//! duration is that long, and the install plugin takes what the blink hides of it away at the
//! pass's end ([`end_pass`]) and asks for a repaint at the next change alone. Under a theme that
//! states neither nothing of this runs: the blink is egui's.

use std::sync::Arc;

use egui::layers::ShapeIdx;
use egui::style::TextCursorStyle;
use egui::text::CCursorRange;
use egui::{Context, Id, Shape};
use native_theme::CaretSpec;

use crate::ThemeAtlas;

/// A theme's blink, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CaretBlink {
    on: f64,
    off: f64,
    /// How long each edge fades, above 0; `None` where the caret goes and comes at once.
    fade: Option<f64>,
    timeout: Option<f64>,
}

impl CaretBlink {
    /// The blink of `cursor`, a compiled style's, with the fade and the time-out `spec` states;
    /// `None` where it states neither, or the caret is steady: egui's own blink then.
    fn of(spec: &CaretSpec, cursor: &TextCursorStyle) -> Option<Self> {
        let seconds = |ms: u32| f64::from(ms) / 1000.0;
        let (on, off) = (
            f64::from(cursor.on_duration),
            f64::from(cursor.off_duration),
        );
        // the fade is read only where both times are stated (`CaretSpec::fade_ms`)
        let both = spec.blink_on_ms.is_some() && spec.blink_off_ms.is_some();
        let fade = spec.fade_ms.filter(|ms| both && *ms > 0).map(seconds);
        let timeout = spec.blink_timeout_ms.map(seconds);
        let blinks = cursor.blink && on > 0.0 && off > 0.0 && (on + off).is_finite();
        (blinks && (fade.is_some() || timeout.is_some())).then_some(Self {
            on,
            off,
            fade,
            timeout,
        })
    }

    /// [`CaretBlink::of`] the installed theme, in the scheme and for the window whose pass runs.
    fn installed(ctx: &Context) -> Option<Self> {
        let atlas = ThemeAtlas::from_ctx(ctx)?;
        let spec = atlas.resolved(ctx)?.caret;
        Self::of(&spec, &atlas.styles(ctx).base.visuals.text_cursor)
    }

    /// The caret's opacity `since` seconds after its blink started, shown, and in how many
    /// seconds it changes next: 0 while it fades, `None` once the time-out stopped it.
    fn at(&self, since: f64) -> (f32, Option<f64>) {
        let since = since.max(0.0);
        let to_end = self.timeout.map(|timeout| timeout - since);
        if to_end.is_some_and(|left| left <= 0.0) {
            return (1.0, None);
        }
        let phase = since.rem_euclid(self.on + self.off);
        let is_on = phase < self.on;
        let (left, half) = if is_on {
            (self.on - phase, self.on)
        } else {
            (self.on + self.off - phase, self.off)
        };
        // the share of this half's own look that is left: whole until its last `fade`
        let (own, next) = match self.fade.map(|fade| fade.min(half)) {
            Some(fade) if left <= fade => (left / fade, 0.0),
            Some(fade) => (1.0, left - fade),
            None => (1.0, left),
        };
        let opacity = if is_on { own } else { 1.0 - own };
        let next = to_end.map_or(next, |end| next.min(end));
        (opacity as f32, Some(next.max(0.0)))
    }
}

/// The focused text field of a viewport whose blink the plugin draws.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CaretClock {
    id: Id,
    /// When the blink last started, shown, in egui's seconds; `None` in a window without the
    /// focus, where there is no caret.
    started: Option<f64>,
    /// The selection after the last pass.
    range: Option<CCursorRange>,
}

/// The key of the word, while a pass of `viewport` runs, that its focused text field's blink is
/// the plugin's: a role's scope then takes the style [`shown`] makes of its cell.
pub(crate) fn held_key_of(viewport: egui::ViewportId) -> Id {
    Id::unique(("native-theme-egui/caret held", viewport))
}

/// Whether the blink of the focused text field of the window whose pass runs is the plugin's.
pub(crate) fn held(ctx: &Context) -> bool {
    let key = held_key_of(ctx.viewport_id());
    ctx.data(|data| data.get_temp::<bool>(key)).is_some()
}

/// `style` with its caret shown for an endless time, where it blinks; else `style` itself.
pub(crate) fn shown(style: &Arc<egui::Style>) -> Arc<egui::Style> {
    let cursor = &style.visuals.text_cursor;
    if !cursor.blink || cursor.on_duration.is_infinite() {
        return Arc::clone(style);
    }
    let mut shown = egui::Style::clone(style);
    shown.visuals.text_cursor.on_duration = f32::INFINITY;
    Arc::new(shown)
}

/// Start the blink of the focused text field `id` at `started`, a time of egui's
/// (`InputState::time`), in **this pass**, by a clock of the caller's: a field that keeps its
/// caret shown by another rule than egui's, under a held key say (`input.caret_typing`).
///
/// `true` where the installed theme states a fade (`caret.fade_ms`) or a time-out
/// (`caret.blink_timeout_ms`) of its blink, which the install plugin then draws from `started`:
/// the field paints its caret whole in every pass and asks for no repaint for it. `false` where it
/// states neither, or no atlas is installed: the blink is the caller's to draw. Call it once the
/// field has been added, in every pass it has the focus in.
#[must_use]
pub fn caret_blink_from(ctx: &Context, id: Id, started: f64) -> bool {
    let drawn = CaretBlink::installed(ctx).is_some();
    if drawn {
        crate::plugin::with_entry(ctx, |entry| entry.caret = Some((id, started)));
    }
    drawn
}

/// The end of a pass whose root `Ui` is `ui`: the caret of the focused text field, a widget of
/// this pass that keeps a `TextEdit`'s state under its id, drawn by its blink where the installed
/// theme states a fade or a time-out; `clock` is the viewport's, `None` while there is no such
/// field.
///
/// The blink starts again, shown, where egui starts its own: at a change of the text or the
/// selection and at a press on the field (`TextEditState::last_interaction_time`, which egui
/// keeps to itself), and when the focus comes to the field or the window has it again; for a
/// field of [`caret_blink_from`], where its caller says. A caret the field's scope or the root's
/// style states steady, or blinking by times of its own, is left alone.
pub(crate) fn end_pass(ui: &egui::Ui, clock: &mut Option<CaretClock>) {
    let ctx = ui.ctx();
    let last = clock.take();
    let Some(id) = ctx.memory(|m| m.focused()) else {
        return;
    };
    let Some(widget) = ctx.viewport(|v| v.this_pass.widgets.get(id).copied()) else {
        return;
    };
    let Some(state) = egui::TextEdit::load_state(ctx, id) else {
        return;
    };
    let Some(blink) = CaretBlink::installed(ctx) else {
        if last.is_some() {
            // the styles are egui's blink's again in the next pass
            ctx.request_repaint();
        }
        return;
    };
    let (from, cursor) = crate::plugin::caret_look(ui, &widget);
    if !cursor.blink {
        return;
    }
    let (now, focused, touched) = ctx.input(|i| {
        let pressed = i.pointer.any_down()
            && i.pointer
                .interact_pos()
                .is_some_and(|at| widget.interact_rect.contains(at));
        // a deletion after the cursor leaves it where it was
        let deleted = i.key_pressed(egui::Key::Delete);
        (i.time, i.focused, pressed || deleted)
    });
    let range = state.cursor.char_range();
    let goes_on = last
        .filter(|last| last.id == id && last.range == range && !touched)
        .and_then(|last| last.started);
    let started = from.or(goes_on).unwrap_or(now);
    *clock = Some(CaretClock {
        id,
        started: focused.then_some(started),
        range,
    });
    if !focused {
        return; // egui paints no caret in a window without the focus
    }
    if last.is_some() && from.is_none() && cursor.on_duration.is_finite() {
        return; // a style of the application's own, which egui blinks
    }
    let (opacity, next) = blink.at(now - started);
    if draw_at(ctx, &widget, cursor.stroke, opacity) {
        if let Some(next) = next {
            ctx.request_repaint_after_secs(next as f32);
        }
    } else if last.is_none() {
        // egui's own clock hid it: shown from the next pass on
        ctx.request_repaint();
    }
}

/// Draws the caret egui painted in the text field `widget` at `opacity`; whether it painted one.
/// It is the last vertical line on the field's layer in the field and in `stroke`, the style's; no
/// other line is taken for it, so a caret the application gave a stroke of its own stays as egui
/// painted it.
fn draw_at(ctx: &Context, widget: &egui::WidgetRect, stroke: egui::Stroke, opacity: f32) -> bool {
    // a caret at the text's start or end stands on the edge of a field without a margin
    let room = widget.rect.expand(2.0);
    ctx.graphics_mut(|graphics| {
        let list = graphics.entry(widget.layer_id);
        let mut caret = None;
        for (at, clipped) in list.all_entries().enumerate() {
            if let Shape::LineSegment {
                points: [top, bottom],
                stroke: of,
            } = &clipped.shape
                && *of == stroke
                && top.x == bottom.x
                && room.contains(top.lerp(*bottom, 0.5))
            {
                caret = Some(at);
            }
        }
        let Some(at) = caret else {
            return false;
        };
        list.mutate_shape(ShapeIdx(at), |clipped| {
            if opacity <= 0.0 {
                clipped.shape = Shape::Noop;
            } else if let Shape::LineSegment { stroke, .. } = &mut clipped.shape {
                stroke.color = stroke.color.gamma_multiply(opacity);
            }
        });
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A blink of 500 ms shown and 250 hidden, with a fade and a time-out in milliseconds.
    fn blink_of(fade: u32, timeout: Option<u32>) -> Option<CaretBlink> {
        let mut spec = CaretSpec::default();
        spec.blink_on_ms = Some(500);
        spec.blink_off_ms = Some(250);
        spec.fade_ms = Some(fade);
        spec.blink_timeout_ms = timeout;
        let cursor = TextCursorStyle {
            on_duration: 0.5,
            off_duration: 0.25,
            ..Default::default()
        };
        CaretBlink::of(&spec, &cursor)
    }

    /// The opacity at `since` in thousandths, and its next change in milliseconds.
    fn looks(blink: CaretBlink, since: f64) -> (i32, Option<i32>) {
        let (opacity, next) = blink.at(since);
        let whole = |v: f64| (v * 1000.0).round() as i32;
        (whole(f64::from(opacity)), next.map(whole))
    }

    /// A caret of 500 ms shown and 250 hidden fading over 125: whole up to 375 ms, half at the
    /// middle of its fade out, gone at 500 and until 625, half at the middle of its fade in, and
    /// whole again at 750. Each look says when it changes next, 0 while it fades, which a repaint
    /// is asked for at. Without the fade the caret is whole at 437.5.
    #[test]
    fn the_fade_s_edges_and_its_middle() -> Result<(), &'static str> {
        let blink = blink_of(125, None).ok_or("a blink with a fade")?;
        for (since, opacity, next) in [
            (0.0, 1000, 375),
            (0.25, 1000, 125),
            (0.375, 1000, 0),
            (0.4375, 500, 0),
            (0.5, 0, 125),
            (0.5625, 0, 63),
            (0.625, 0, 0),
            (0.6875, 500, 0),
            (0.75, 1000, 375),
            (7.5 + 0.4375, 500, 0),
        ] {
            assert_eq!(looks(blink, since), (opacity, Some(next)), "at {since}");
        }
        Ok(())
    }

    /// A fade longer than a half of the blink takes that half as a whole (`CaretSpec::fade_ms`):
    /// 1000 ms over 500 shown and 250 hidden leaves from the start and comes back from the end
    /// of it.
    #[test]
    fn a_fade_longer_than_a_half_is_cut_to_it() -> Result<(), &'static str> {
        let blink = blink_of(1000, None).ok_or("a blink with a fade")?;
        for (since, opacity) in [
            (0.0, 1000),
            (0.25, 500),
            (0.5, 0),
            (0.625, 500),
            (0.6875, 750),
        ] {
            assert_eq!(looks(blink, since), (opacity, Some(0)), "at {since}");
        }
        Ok(())
    }

    /// Past the time-out the caret is shown and changes no more, in a half that hid it too; the
    /// next change before it is the time-out where that comes first. Without the time-out the
    /// caret is gone at 2.0.
    #[test]
    fn the_time_out_leaves_the_caret_shown() -> Result<(), &'static str> {
        let blink = blink_of(0, Some(2000)).ok_or("a blink with a time-out")?;
        assert_eq!(looks(blink, 0.0), (1000, Some(500)));
        assert_eq!(looks(blink, 0.5), (0, Some(250)), "gone at once, no fade");
        assert_eq!(looks(blink, 1.75), (1000, Some(250)));
        assert_eq!(looks(blink, 2.0), (1000, None));
        assert_eq!(looks(blink, 2.1), (1000, None), "the hidden half's time");
        assert_eq!(looks(blink, 1e9), (1000, None));
        let blink = blink_of(0, Some(1875)).ok_or("a blink with a time-out")?;
        assert_eq!(looks(blink, 1.75), (1000, Some(125)), "the time-out first");
        Ok(())
    }

    /// Of the upright lines in a field only the caret's, by its stroke, takes the opacity: a line
    /// of another colour painted after it keeps its own, and where there is no caret nothing is
    /// faded. Were any upright line taken for it, the other would fade in a field without one.
    #[test]
    fn only_the_caret_s_own_line_fades() {
        let stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(200, 100, 0));
        let other = egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 100, 200));
        let half = egui::Stroke::new(1.0, stroke.color.gamma_multiply(0.5));
        for (caret, drawn) in [(true, vec![half, other]), (false, vec![other])] {
            let mut seen = None;
            let _ = crate::install_tests::pass(&Context::default(), Default::default(), |ui| {
                let field = ui.allocate_response(egui::vec2(40.0, 20.0), egui::Sense::click());
                let mut line = |x: f32, stroke: egui::Stroke| {
                    let x = field.rect.left() + x;
                    ui.painter().line_segment(
                        [
                            egui::pos2(x, field.rect.top()),
                            egui::pos2(x, field.rect.bottom()),
                        ],
                        stroke,
                    );
                };
                if caret {
                    line(10.0, stroke);
                }
                line(20.0, other);
                let widget = ui
                    .ctx()
                    .viewport(|v| v.this_pass.widgets.get(field.id).copied());
                let found = widget.map(|widget| draw_at(ui.ctx(), &widget, stroke, 0.5));
                let mut lines = Vec::new();
                ui.painter().for_each_shape(|clipped| {
                    if let Shape::LineSegment { stroke, .. } = &clipped.shape {
                        lines.push(*stroke);
                    }
                });
                seen = Some((found, lines));
            });
            assert_eq!(seen, Some((Some(caret), drawn)));
        }
    }

    /// egui's own blink stays where the theme states neither a fade nor a time-out, a fade of 0
    /// (the caret goes at once), a fade without both times, or a steady caret: were any of them
    /// taken over, the plugin would ask for the repaints of a theme that states nothing new.
    #[test]
    fn a_blink_with_neither_is_egui_s_own() {
        assert_eq!(blink_of(0, None), None);
        let mut spec = CaretSpec::default();
        let own = TextCursorStyle::default();
        assert_eq!(CaretBlink::of(&spec, &own), None, "nothing stated");
        spec.fade_ms = Some(100);
        spec.blink_on_ms = Some(500);
        assert_eq!(CaretBlink::of(&spec, &own), None, "one time stated");
        spec.blink_timeout_ms = Some(1000);
        let blink = CaretBlink::of(&spec, &own);
        assert_eq!(blink.map(|b| (b.fade, b.timeout)), Some((None, Some(1.0))));
        let steady = TextCursorStyle {
            blink: false,
            ..Default::default()
        };
        assert_eq!(CaretBlink::of(&spec, &steady), None, "steady");
    }
}
