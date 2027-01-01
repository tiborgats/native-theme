//! The caret of a text field while keys come, as the theme states it for a field of one line
//! (`input.caret_typing`) and for a text area (`text_area.caret_typing`) in an input's scope, and
//! the one clock of the focused field's blink, which the install plugin draws by too
//! ([`crate::caret::end_pass`]). egui starts its caret's blink again at a change of the text or
//! the selection alone.

use egui::layers::ShapeIdx;
use egui::text::CCursorRange;
use egui::{Id, Shape, Ui};
use native_theme::{CaretTyping, ResolvedTheme};

use crate::caret::CaretBlink;
use crate::plugin::is_modifier;

/// The times a caret's blink counts from, in egui's seconds (`InputState::time`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BlinkTimes {
    /// When the blink last started, shown: its phase and its fades count from here.
    pub(crate) started: f64,
    /// What last kept it going: its time-out counts from here.
    pub(crate) kept: f64,
}

/// The clock of the focused field's caret, kept from one pass to the next.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Clock {
    field: Id,
    /// The pass it was last read in: a field not laid, or not focused, in the next one starts a
    /// clock of its own.
    pass: u64,
    times: BlinkTimes,
    /// The selection after the last pass.
    range: Option<CCursorRange>,
    /// The modifiers held in the last pass.
    modifiers: egui::Modifiers,
}

/// What happened to the focused field in a pass.
#[derive(Clone, Copy, Debug, Default)]
struct Happened {
    /// A key's press, a repeat a press too; a modifier's alone is none, and leaves the blink as it
    /// is (kde-more.md K955).
    pressed: bool,
    /// A key's release, a modifier's among them.
    released: bool,
    /// A change of the text or the selection, or the pointer held on the field: where egui starts
    /// its own blink again.
    changed: bool,
    /// The pointer held on the field.
    pointer: bool,
}

impl BlinkTimes {
    /// The times of a caret that answers the keys as `typing` says, after `what` happened at
    /// `now`, of the blink `blink`. `None` is egui's own caret.
    ///
    /// Under [`CaretTyping::Unaffected`] a key puts the time-out off and leaves the phase, and
    /// starts the blink again, shown, once the time-out has ended it: GTK's entry blinks through
    /// keys that come after it (gnome-rows.md GN-74).
    fn answered(
        self,
        typing: Option<CaretTyping>,
        what: Happened,
        now: f64,
        blink: &CaretBlink,
    ) -> Self {
        let again = Self {
            started: now,
            kept: now,
        };
        let typed = what.pressed || what.changed;
        match typing {
            Some(CaretTyping::SolidUntilRelease) if typed || what.released => again,
            Some(CaretTyping::ShownAtPress | CaretTyping::Unaffected) if what.pointer => again,
            // shown until the blink's next turn, where it hides
            Some(CaretTyping::ShownAtPress) if typed => Self {
                started: blink.shown_by(now, self.started),
                kept: now,
            },
            Some(CaretTyping::Unaffected) if typed && blink.ended(now - self.kept) => again,
            Some(CaretTyping::Unaffected) if typed => Self { kept: now, ..self },
            Some(
                CaretTyping::SolidUntilRelease
                | CaretTyping::ShownAtPress
                | CaretTyping::Unaffected,
            ) => self,
            _ if what.changed => again,
            _ => self,
        }
    }
}

/// The `Context` data key of the [`Clock`] of `viewport`, which the install plugin drops with the
/// viewport's other entries once egui has closed it.
pub(crate) fn clock_key_of(viewport: egui::ViewportId) -> Id {
    Id::unique(("native-theme-egui/caret clock", viewport))
}

/// The blink's times an input's scope kept for the caret of `field` in this pass; `None` for a
/// field in no scope whose theme states how typing acts on its caret.
pub(crate) fn kept_now(ctx: &egui::Context, field: Id) -> Option<BlinkTimes> {
    let (key, pass) = (clock_key_of(ctx.viewport_id()), ctx.cumulative_pass_nr());
    ctx.data(|d| d.get_temp::<Clock>(key))
        .filter(|clock| clock.field == field && clock.pass == pass)
        .map(|clock| clock.times)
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
    /// blink has it hidden, `area` whether it is a text area. Where the theme states a fade or a
    /// time-out of the blink the clock alone is kept: the install plugin draws the caret by it at
    /// the pass's end ([`crate::caret::end_pass`]).
    pub(crate) fn finish(self, ui: &Ui, field: Id, area: bool) {
        let ctx = ui.ctx();
        // egui shows no caret in a window without the system's focus
        if !ctx.input(|i| i.focused) {
            return;
        }
        let [line, text_area] = self.typing;
        let typing = if area { text_area } else { line };
        if let Some(blink) = CaretBlink::installed(ctx) {
            keep_clock(ctx, field, typing, &blink);
            return;
        }
        let cursor = ui.visuals().text_cursor;
        let Some(blink) = CaretBlink::of_times(&cursor) else {
            return;
        };
        let times = keep_clock(ctx, field, typing, &blink);
        let (opacity, next) = blink.at(ctx.input(|i| i.time), times);
        if let Some(next) = next {
            ctx.request_repaint_after_secs(next as f32);
        }
        if opacity > 0.0 {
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

/// Carries the clock of the focused `field`'s caret over this pass, in which it answers the keys
/// as `typing` says, and gives the times `blink` counts from.
pub(crate) fn keep_clock(
    ctx: &egui::Context,
    field: Id,
    typing: Option<CaretTyping>,
    blink: &CaretBlink,
) -> BlinkTimes {
    let (key, pass) = (clock_key_of(ctx.viewport_id()), ctx.cumulative_pass_nr());
    let range = egui::TextEdit::load_state(ctx, field).and_then(|s| s.cursor.char_range());
    let rect = ctx.viewport(|v| v.this_pass.widgets.get(field).map(|w| w.interact_rect));
    let (now, modifiers, pressed, released, pointer, deleted) = ctx.input(|i| {
        let key = |down: bool| {
            i.events.iter().any(|event| {
                matches!(event, egui::Event::Key { key, pressed, .. }
                    if *pressed == down && !(down && is_modifier(*key)))
            })
        };
        let held = i.pointer.any_down()
            && i.pointer
                .press_origin()
                .zip(rect)
                .is_some_and(|(at, rect)| rect.contains(at));
        // a deletion after the cursor leaves it where it was
        let deleted = i.key_pressed(egui::Key::Delete);
        (i.time, i.modifiers, key(true), key(false), held, deleted)
    });
    let last = ctx
        .data(|d| d.get_temp::<Clock>(key))
        .filter(|last| last.field == field && last.pass.saturating_add(1) >= pass);
    let new = BlinkTimes {
        started: now,
        kept: now,
    };
    let times = last.map_or(new, |last| {
        let was = last.modifiers;
        let what = Happened {
            pressed,
            released: released
                || (was.alt && !modifiers.alt)
                || (was.ctrl && !modifiers.ctrl)
                || (was.shift && !modifiers.shift)
                || (was.mac_cmd && !modifiers.mac_cmd),
            changed: last.range != range || pointer || deleted,
            pointer,
        };
        last.times.answered(typing, what, now, blink)
    });
    let clock = Clock {
        field,
        pass,
        times,
        range,
        modifiers,
    };
    ctx.data_mut(|d| d.insert_temp(key, clock));
    times
}
