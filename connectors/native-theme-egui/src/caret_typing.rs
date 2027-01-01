//! The caret of a text field in an input's scope while keys come, as the theme states it for a
//! field of one line (`input.caret_typing`) and for a text area (`text_area.caret_typing`).
//! egui starts its caret's blink again at a change of the text or the selection alone.

use egui::layers::ShapeIdx;
use egui::text::CCursorRange;
use egui::{Id, Shape, Ui};
use native_theme::{CaretTyping, ResolvedTheme};

/// The clock of the focused field's caret, kept from one pass to the next.
#[derive(Clone, Copy, Debug)]
struct Clock {
    field: Id,
    /// The pass it was last read in: a field not laid, or not focused, in the next one starts a
    /// clock of its own.
    pass: u64,
    /// When the blink last started, shown, in egui's seconds.
    started: f64,
    /// The selection after the last pass.
    range: Option<CCursorRange>,
    /// The modifiers held in the last pass.
    modifiers: egui::Modifiers,
}

/// What happened to the focused field in a pass.
#[derive(Clone, Copy, Debug, Default)]
struct Happened {
    /// A key's press, a repeat a press too.
    pressed: bool,
    /// A key's release, a modifier's among them.
    released: bool,
    /// A change of the text or the selection, or the pointer held on the field: where egui starts
    /// its own blink again.
    changed: bool,
    /// The pointer held on the field.
    pointer: bool,
}

impl Clock {
    /// When the blink started for a caret that answers the keys as `typing` says, after `what`
    /// happened at `now`; `on` and `cycle` the shown half and both halves. `None` is egui's own
    /// caret.
    fn started(
        self,
        typing: Option<CaretTyping>,
        what: Happened,
        now: f64,
        on: f64,
        cycle: f64,
    ) -> f64 {
        match typing {
            Some(CaretTyping::SolidUntilRelease)
                if what.pressed || what.released || what.changed =>
            {
                now
            }
            Some(CaretTyping::ShownAtPress) if what.pointer => now,
            Some(CaretTyping::ShownAtPress) if what.pressed || what.changed => {
                // shown until the blink's next turn, where it hides
                let phase = (now - self.started).max(0.0).rem_euclid(cycle);
                if phase < on {
                    self.started
                } else {
                    now - phase + cycle - on
                }
            }
            Some(CaretTyping::SolidUntilRelease | CaretTyping::ShownAtPress) => self.started,
            _ if what.changed => now,
            _ => self.started,
        }
    }
}

/// The `Context` data key of the [`Clock`] of the viewport in hand.
fn clock_key(ctx: &egui::Context) -> Id {
    Id::unique(("native-theme-egui/caret typing", ctx.viewport_id()))
}

/// The clock of `field` as `pass`, or the pass before it, left it.
fn clock(ctx: &egui::Context, field: Id, pass: u64) -> Option<Clock> {
    let key = clock_key(ctx);
    ctx.data(|d| d.get_temp::<Clock>(key))
        .filter(|last| last.field == field && last.pass.saturating_add(1) >= pass)
}

/// When the blink of `field`'s caret last started, shown, in egui's seconds (`InputState::time`),
/// as `pass` (`Context::cumulative_pass_nr`) or the pass before it left it; `None` for a field
/// whose caret the theme states no typing for, or that had not the focus there.
pub(crate) fn blink_started(ctx: &egui::Context, field: Id, pass: u64) -> Option<f64> {
    clock(ctx, field, pass).map(|clock| clock.started)
}

/// The caret of the field focused in an input's scope, from before the scope's contents are added
/// ([`TypedCaret::begin`]) to after ([`TypedCaret::finish`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct TypedCaret {
    /// How the caret of a field of one line answers the keys, and a text area's.
    typing: [Option<CaretTyping>; 2],
    first: ShapeIdx,
}

impl TypedCaret {
    /// Has egui paint the caret of a field in `ui` in every pass, for [`TypedCaret::finish`] to
    /// take it away in the blink's hidden half; `None`, and egui's own blink, where `r` states
    /// how neither caret answers the keys, the caret does not blink, or no field has the focus.
    pub(crate) fn begin(ui: &mut Ui, r: &ResolvedTheme) -> Option<Self> {
        let typing = [r.input.caret_typing, r.text_area.caret_typing];
        if typing == [None; 2] || !ui.visuals().text_cursor.blink {
            return None;
        }
        let focused = ui.ctx().memory(|m| m.focused())?;
        egui::TextEdit::load_state(ui.ctx(), focused)?;
        ui.visuals_mut().text_cursor.blink = false;
        let layer = ui.layer_id();
        let first = ui.ctx().graphics_mut(|g| g.entry(layer).next_idx());
        Some(Self { typing, first })
    }

    /// Takes the caret of `field`, the focused field the scope's contents added, away where its
    /// blink has it hidden, `area` whether it is a text area.
    pub(crate) fn finish(self, ui: &Ui, field: Id, area: bool) {
        let ctx = ui.ctx();
        // egui shows no caret in a window without the system's focus
        if !ctx.input(|i| i.focused) {
            return;
        }
        let cursor = ui.visuals().text_cursor;
        let (on, off) = (
            f64::from(cursor.on_duration),
            f64::from(cursor.off_duration),
        );
        let cycle = on + off;
        if !cycle.is_finite() || cycle <= 0.0 {
            return;
        }
        let [line, text_area] = self.typing;
        keep_clock(ctx, field, if area { text_area } else { line }, (on, cycle));
        let Some(started) = blink_started(ctx, field, ctx.cumulative_pass_nr()) else {
            return;
        };
        let phase = (ctx.input(|i| i.time) - started).max(0.0).rem_euclid(cycle);
        let shown = phase < on;
        let wake = if shown { on - phase } else { cycle - phase };
        ctx.request_repaint_after_secs(wake as f32);
        if shown {
            return;
        }
        let drawn = cursor.stroke.color.gamma_multiply(ui.opacity());
        let layer = ui.layer_id();
        ctx.graphics_mut(|g| {
            let list = g.entry(layer);
            for at in self.first.0..list.next_idx().0 {
                list.mutate_shape(ShapeIdx(at), |clipped| {
                    if let Shape::LineSegment {
                        points: [top, bottom],
                        stroke,
                    } = clipped.shape
                        && top.x == bottom.x
                        && stroke.width == cursor.stroke.width
                        && [cursor.stroke.color, drawn].contains(&stroke.color)
                    {
                        clipped.shape = Shape::Noop;
                    }
                });
            }
        });
    }
}

/// Carries the clock of `field`'s caret over this pass, in which it answers the keys as `typing`
/// says, `on` and `cycle` its blink's shown half and both halves.
fn keep_clock(
    ctx: &egui::Context,
    field: Id,
    typing: Option<CaretTyping>,
    (on, cycle): (f64, f64),
) {
    let pass = ctx.cumulative_pass_nr();
    let range = egui::TextEdit::load_state(ctx, field).and_then(|s| s.cursor.char_range());
    let rect = ctx.viewport(|v| v.this_pass.widgets.get(field).map(|w| w.interact_rect));
    let (now, modifiers, pressed, released, pointer) = ctx.input(|i| {
        let key = |down: bool| {
            i.events
                .iter()
                .any(|event| matches!(event, egui::Event::Key { pressed, .. } if *pressed == down))
        };
        let held = i.pointer.any_down()
            && i.pointer
                .press_origin()
                .zip(rect)
                .is_some_and(|(at, rect)| rect.contains(at));
        (i.time, i.modifiers, key(true), key(false), held)
    });
    let started = clock(ctx, field, pass).map_or(now, |last| {
        let was = last.modifiers;
        let what = Happened {
            pressed,
            released: released
                || (was.alt && !modifiers.alt)
                || (was.ctrl && !modifiers.ctrl)
                || (was.shift && !modifiers.shift)
                || (was.mac_cmd && !modifiers.mac_cmd),
            changed: last.range != range || pointer,
            pointer,
        };
        last.started(typing, what, now, on, cycle)
    });
    let clock = Clock {
        field,
        pass,
        started,
        range,
        modifiers,
    };
    let key = clock_key(ctx);
    ctx.data_mut(|d| d.insert_temp(key, clock));
}
