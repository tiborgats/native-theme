//! The dialogs of each viewport in the order they opened, and the widget each gives the focus
//! back to once it is gone (kde-more.md K189: `finalizeExitTransition`).

use native_theme_egui::egui;

/// One dialog that is open, leaving, or gone and owing the focus.
#[derive(Clone, Copy, Debug)]
struct Level {
    key: egui::Id,
    layer: egui::LayerId,
    pass: u64,
    /// The widget that gets the focus back.
    before: Option<egui::Id>,
    /// The dialog under it, which `before` is in.
    under: Option<egui::Id>,
    leaving: bool,
}

/// Hands what `gone` owes to the dialogs opened over it, which would else give the focus to a
/// widget that is gone with it; whether there was one.
fn hand_on(levels: &mut [Level], gone: Level) -> bool {
    let mut handed = false;
    for level in levels.iter_mut().filter(|l| l.under == Some(gone.key)) {
        level.before = gone.before;
        level.under = gone.under;
        handed = true;
    }
    handed
}

/// `f` with the viewport's dialogs, less those the last pass did not show, and this pass.
fn with<R>(ctx: &egui::Context, f: impl FnOnce(&mut Vec<Level>, u64) -> R) -> R {
    let id = egui::Id::unique(("native-theme-dialogs", ctx.viewport_id()));
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let levels = d.get_temp_mut_or_default::<Vec<Level>>(id);
        let (mut kept, dropped): (Vec<Level>, Vec<Level>) = std::mem::take(levels)
            .into_iter()
            .partition(|l| l.pass.saturating_add(1) >= pass);
        for gone in dropped {
            hand_on(&mut kept, gone);
        }
        *levels = kept;
        f(levels, pass)
    })
}

/// Dialog `key` opens in `layer`: what has the focus loses it, to get it back later. Opened over
/// a dialog that leaves, it takes over what that one owes.
pub(super) fn opened(ctx: &egui::Context, key: egui::Id, layer: egui::LayerId) {
    let focused = ctx.memory(|m| m.focused());
    let place = focused.and_then(|id| ctx.read_response(id));
    let place = place.map(|response| response.layer_id);
    with(ctx, |levels, pass| {
        if let Some(level) = levels.iter_mut().find(|l| l.key == key) {
            level.before = focused.or(level.before);
            level.pass = pass;
            level.leaving = false;
            return;
        }
        let (mut before, mut under) = (focused, None);
        // the focus is in a dialog, or in a popup of the one opened last: the window under them
        // takes none
        let below = match levels.iter().rposition(|l| Some(l.layer) == place) {
            Some(at) => levels.get_mut(at),
            None => levels.last_mut(),
        };
        if let Some(below) = below {
            under = Some(below.key);
            if below.leaving {
                before = below.before.take();
                under = below.under;
            }
        }
        levels.push(Level {
            key,
            layer,
            pass,
            before,
            under,
            leaving: false,
        });
    });
    if let Some(focused) = focused {
        ctx.memory_mut(|m| m.surrender_focus(focused));
    }
}

/// Dialog `key` is shown in this pass, open or `leaving`.
pub(super) fn shown(ctx: &egui::Context, key: egui::Id, leaving: bool) {
    with(ctx, |levels, pass| {
        let mut left = None;
        if let Some(level) = levels.iter_mut().find(|l| l.key == key) {
            level.pass = pass;
            if leaving && !level.leaving {
                left = Some(*level);
            }
            level.leaving = leaving;
        }
        if let Some(left) = left
            && hand_on(levels, left)
            && let Some(level) = levels.iter_mut().find(|l| l.key == key)
        {
            level.before = None;
        }
    });
}

/// Gives the focus back from dialog `key`, gone, in the pass it goes and in the one after it:
/// while the dialog was the last pass's top modal layer, egui takes the focus from a widget
/// under it that is added after this call (`Context::create_widget`). A focus the program has
/// set by then stays.
pub(super) fn give_back(ctx: &egui::Context, key: egui::Id) {
    let top = ctx.memory(|m| m.top_modal_layer());
    let before = with(ctx, |levels, pass| {
        let level = levels.iter_mut().find(|l| l.key == key)?;
        let (before, again) = (level.before, top == Some(level.layer));
        if again {
            level.pass = pass;
        } else {
            levels.retain(|l| l.key != key);
        }
        before.map(|before| (before, again))
    });
    let Some((before, again)) = before else {
        return;
    };
    ctx.memory_mut(|m| {
        if m.focused().is_none() {
            m.request_focus(before);
        }
    });
    if again {
        ctx.request_repaint();
    }
}

/// Takes the focus from a widget in `layer`.
pub(super) fn give_up_focus(ctx: &egui::Context, layer: egui::LayerId) {
    let focused = ctx.memory(|m| m.focused());
    if let Some(focused) = focused
        && let Some(response) = ctx.read_response(focused)
        && response.layer_id == layer
    {
        ctx.memory_mut(|m| m.surrender_focus(focused));
    }
}
