//! The natural width of a dialog as wide as its content: what its title, body and footer need,
//! read from the pass that has just laid them out and used by the next one (kde-more.md K189).

use native_theme_egui::egui;
use native_theme_egui::egui::emath::{GUI_ROUNDING, GuiRounding as _};

/// The panel's width, and what of the body no wider panel makes room for.
#[derive(Clone, Debug, Default)]
pub(super) struct Natural {
    /// What the panel needs to be wide, its line with it, whatever the window leaves it; `None`
    /// until its content has been laid out once.
    pub(super) wide: Option<f32>,
    /// Whether the window leaves it less.
    cut: bool,
    /// The body in the first pass that drew it, in the room it needs: what is broken or stands
    /// out there is so for its own sake.
    first: Option<Own>,
    /// What the panel was made wider for at the end of the last pass.
    widened: Own,
    /// What a wider panel did not change: texts with a greatest width of the program's own, and
    /// what stands out.
    own: Own,
}

/// What of a body is broken into lines or stands out of it.
#[derive(Clone, Debug, Default)]
struct Own {
    /// The body's width.
    room: f32,
    texts: Vec<Broken>,
    /// How far something stands out of the body: a button after a field of infinite width.
    beyond: Option<f32>,
}

/// A text of the body that does not fit on its lines, or is cut off.
#[derive(Clone, Copy, Debug)]
struct Broken {
    /// The width it is broken at.
    at: f32,
    /// How much wider the body is.
    beside: f32,
    /// The width of its longest line if it were not broken.
    line: f32,
}

/// The broken texts among the shapes of `layer` from `first` on, in a body as wide as `room`.
fn broken(
    ctx: &egui::Context,
    layer: egui::LayerId,
    first: egui::layers::ShapeIdx,
    room: f32,
) -> Vec<Broken> {
    let text = |shape: &egui::epaint::ClippedShape| {
        let egui::Shape::Text(text) = &shape.shape else {
            return None;
        };
        let galley = &text.galley;
        let at = galley.job.wrap.max_width;
        // a line the text itself ends is none it was broken at
        let lines = galley.rows.iter().filter(|row| !row.ends_with_newline);
        (at.is_finite() && (galley.elided || lines.count() > 1)).then(|| Broken {
            at,
            beside: room - at,
            line: galley.intrinsic_size().x,
        })
    };
    ctx.graphics(|graphics| {
        let shapes = graphics.get(layer).map(|list| list.all_entries());
        let shapes = shapes.into_iter().flatten().skip(first.0);
        shapes.filter_map(text).collect()
    })
}

impl Natural {
    /// What the body needs: `content`, the width of what it has laid out in `room`, or more for a
    /// text broken into lines, unless the body breaks it there whatever its width.
    pub(super) fn body(
        &mut self,
        ui: &egui::Ui,
        first: egui::layers::ShapeIdx,
        room: f32,
        content: f32,
    ) -> f32 {
        // a pass that measures draws nothing
        if ui.is_sizing_pass() {
            return content;
        }
        let half = 0.5 / ui.pixels_per_point();
        let same = |one: f32, other: f32| (one - other).abs() < half;
        let texts = broken(ui.ctx(), ui.layer_id(), first, room);
        let beyond = Some(content - room).filter(|beyond| *beyond >= half);
        let Some(drawn) = &self.first else {
            let drawn = Own {
                room,
                texts,
                beyond,
            };
            // cut by the window it is broken for want of room
            self.first = Some(if self.cut { Own::default() } else { drawn });
            return if self.cut { content } else { room };
        };
        let last = std::mem::take(&mut self.widened);
        let grown = room >= last.room + half;
        let is = |known: Option<f32>| known.zip(beyond).is_some_and(|(one, now)| same(one, now));
        self.widened.room = room;
        let mut wide = if is(drawn.beyond) || is(self.own.beyond) {
            room
        } else if grown && is(last.beyond) {
            // back to the width before
            self.own.beyond = beyond;
            last.room
        } else {
            self.widened.beyond = beyond;
            content
        };
        for mut text in texts {
            let before = last.texts.iter().find(|old| same(old.line, text.line));
            let stayed = before.filter(|old| grown && same(old.at, text.at));
            let known = self.own.texts.iter().any(|own| same(own.at, text.at));
            if let Some(stayed) = stayed.filter(|_| !known) {
                self.own.texts.push(*stayed);
            }
            if let Some(own) = self.own.texts.iter().find(|own| same(own.at, text.at)) {
                wide = wide.max((own.at + own.beside).min(room));
                continue;
            }
            let is = |old: &Broken| same(old.at, text.at) && same(old.line, text.line);
            if drawn.texts.iter().any(is) {
                continue;
            }
            wide = wide.max(room).max(text.beside + text.line + half);
            if let Some(before) = before {
                text.beside = text.beside.min(before.beside);
            }
            self.widened.texts.push(text);
        }
        wide
    }

    /// Takes `wide` as what the panel needs from the next pass on, in whole points and at least
    /// `least`, where it may be `most` wide; not while a button of the pointer is down, as what
    /// it holds may read it against its own place.
    pub(super) fn set(&mut self, ui: &egui::Ui, wide: f32, least: f32, most: f32) {
        let wide = wide.round_ui();
        let held = ui.input(|i| i.pointer.any_down());
        let kept = self.wide.is_some_and(|before| {
            // something as wide as the panel, which may have been rounded up or cut
            let drawn = before.min(most);
            held || (wide <= drawn + GUI_ROUNDING && wide > drawn - 1.0)
        });
        let next = wide.ceil().max(least);
        if kept || self.wide == Some(next) {
            self.widened = Own::default();
        } else {
            self.wide = Some(next);
            ui.ctx().request_repaint();
        }
        self.cut = self.wide.is_some_and(|wide| wide > most);
    }
}
