//! The width of a dialog as wide as its content (kde-more.md K189; the 0.8.3 spec, E16, *Size and
//! keys*): measured by egui's sizing pass, and grown for what a drawn pass lays out beyond it.

use native_theme_egui::ThemeAtlas;
use native_theme_egui::egui;
use native_theme_egui::egui::emath::GuiRounding as _;

use crate::popups;

/// What the width was measured in: where it changes, the dialog is measured again.
#[derive(Clone, Debug)]
pub(super) struct Basis {
    /// The greatest width the window leaves the panel.
    room: f32,
    /// The greatest height it leaves it.
    high: f32,
    /// Pixels to a point.
    scale: f32,
    theme: egui::Theme,
    atlas: Option<ThemeAtlas>,
    /// `Dialog::width_key`.
    key: Option<u64>,
}

impl Basis {
    /// That of this pass of `ctx`, in which the window leaves the panel `most`.
    pub(super) fn now(
        ctx: &egui::Context,
        atlas: Option<&ThemeAtlas>,
        most: egui::Vec2,
        key: Option<u64>,
    ) -> Self {
        Self {
            room: most.x,
            high: most.y,
            scale: ctx.pixels_per_point(),
            theme: ctx.theme(),
            atlas: atlas.cloned(),
            key,
        }
    }

    /// Whether the two are one but for the room.
    fn same(&self, other: &Self) -> bool {
        let theme = |basis: &Self| {
            let atlas = basis.atlas.as_ref()?;
            atlas.resolved_for(basis.theme).map(std::ptr::from_ref)
        };
        self.scale == other.scale
            && self.theme == other.theme
            && self.key == other.key
            && theme(self) == theme(other)
    }
}

/// What the three areas of a pass need.
#[derive(Clone, Copy, Debug)]
pub(super) struct Needs {
    /// The width of the widest: in a sizing pass of whatever it has laid out, in a drawn one more
    /// than the panel has only where something stands out.
    pub(super) wide: f32,
    /// Whether they are higher than the window leaves them, and the body scrolls.
    pub(super) over: bool,
}

/// The panel's width.
#[derive(Clone, Debug, Default)]
pub(super) struct Width {
    /// What the panel needs to be wide, its line with it, in whole points, whatever the window
    /// leaves it; `None` until it is measured.
    pub(super) wide: Option<f32>,
    /// `None` while a measure is due, whatever changes back meanwhile.
    basis: Option<Basis>,
    /// The room of the pass before.
    room_before: Option<f32>,
    /// Whether the areas were higher than the window leaves them, and the bar has its room in
    /// `wide`.
    over: bool,
}

impl Width {
    /// Whether an open dialog is measured in this pass, which is then discarded: only a frame's
    /// first, which has its events and which a drawn one follows, not while the pointer holds
    /// what reads it against its own place, not while a popup is open, which would go with its
    /// widget's place in this pass, not where Tab hands the focus on, and for more room once
    /// that room stands. Where it waits for neither a held button nor a popup, asks for the next
    /// pass.
    pub(super) fn due(&mut self, ctx: &egui::Context, now: &Basis) -> bool {
        let stands = self.room_before.replace(now.room) == Some(now.room);
        let known = self.basis.as_ref().filter(|_| self.wide.is_some());
        let changed = known.is_none_or(|known| !known.same(now));
        let roomier = known.is_some_and(|known| now.room > known.room);
        if changed {
            self.basis = None;
        }
        let once = ctx.options(|o| o.max_passes.get()) == 1;
        let held = ctx.input(|i| i.pointer.any_down()) || popups::any_open(ctx);
        if !(changed || roomier) || once || held {
            return false;
        }
        let is_tab = |event: &egui::Event| {
            matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Tab,
                    pressed: true,
                    ..
                }
            )
        };
        let waits = ctx.input(|i| i.pointer.any_released() || i.raw.events.iter().any(is_tab));
        let due = (changed || stands) && !waits && ctx.current_pass_index() == 0;
        if !due {
            ctx.request_repaint();
        }
        due
    }

    /// Takes what a sizing pass has found the panel to need, at least `least`, its areas `over`
    /// the height the window leaves them or not.
    pub(super) fn measured(&mut self, needs: Needs, least: f32, now: &Basis) {
        self.wide = Some(needs.wide.round_ui().ceil().max(least));
        self.over = needs.over;
        self.room_before = Some(now.room);
        self.basis = Some(now.clone());
    }

    /// Has the dialog measured again where the window has got lower or higher and the areas of a
    /// drawn pass are `over` its height now, or no longer: the bar has come or gone.
    pub(super) fn bar(&mut self, ctx: &egui::Context, over: bool, now: &Basis) {
        let resized = self.basis.as_ref().is_some_and(|b| b.high != now.high);
        if resized && over != self.over {
            self.basis = None;
            ctx.request_repaint();
        }
    }

    /// Takes what the panel needs by a drawn pass where that is more than it has, half a pixel
    /// at least, as what fills it must not creep by its rounding, and has the frame drawn again;
    /// whether it did. Not while a button of the pointer is down.
    pub(super) fn grow(&mut self, ui: &egui::Ui, needs: f32, now: &Basis) -> bool {
        let half = 0.5 / ui.pixels_per_point();
        let beyond = |wide: f32| needs.min(now.room) - wide.min(now.room) >= half;
        if !self.wide.is_some_and(beyond) || ui.input(|i| i.pointer.any_down()) {
            return false;
        }
        self.wide = Some(needs.round_ui().ceil());
        ui.ctx()
            .request_discard("a dialog's content stands out of it");
        if !ui.ctx().will_discard() {
            ui.ctx().request_repaint();
        }
        true
    }
}

/// Puts the widgets of the layer of `ui` back where the pass before has drawn them: the next pass
/// takes its hover from the places of this one, which is discarded. One that was not there has no
/// place, and is hovered from its second drawn pass on, as in egui.
pub(super) fn keep_places(ui: &mut egui::Ui) {
    let layer = ui.layer_id();
    let nowhere = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(-1.0, -1.0));
    let places: Vec<_> = ui.ctx().viewport(|v| {
        let now = v.this_pass.widgets.get_layer(layer);
        // not by `visible`, which egui sets of no widget in a pass it discards
        now.filter(|w| w.enabled)
            .map(|w| {
                let before = v.prev_pass.widgets.get(w.id);
                let before = before.filter(|before| before.layer_id == layer);
                let place = before.map_or((nowhere, nowhere), |w| (w.rect, w.interact_rect));
                (w.id, w.sense, place)
            })
            .collect()
    });
    let clip = ui.clip_rect();
    for (id, sense, (rect, seen)) in places {
        ui.set_clip_rect(seen);
        let _ = ui.interact(rect, id, sense);
    }
    ui.set_clip_rect(clip);
}
