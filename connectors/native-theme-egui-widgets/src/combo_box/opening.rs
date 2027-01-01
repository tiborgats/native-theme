//! An open list shown with its row in view from its first frame on. egui lays a list unseen in the
//! pass it opens in, and moves its rows two passes after a row asked to be seen
//! (`egui-0.38.1/src/containers/area.rs`, a sizing pass; `scroll_area.rs`, `ScrollArea::begin` and
//! `Prepared::end`): the row asks in the unseen pass, and the next one, whose rows egui lays still
//! where they were, is laid again before its frame is shown (`egui::Context::request_discard`).
//! egui lays a frame twice at most (`egui::Options::max_passes`): where something else has the pass
//! of the opening click laid again, one frame shows the rows where they were.

use native_theme_egui::egui;

use super::pop_up::is_whole;
use super::{Current, current_key};

/// How far the open list a pass lays is with its opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    /// It opens, and its rows are laid unseen.
    Measured,
    /// It is drawn for the first time, its rows still where the last pass had them.
    First,
    /// Its rows were not where they belong in the last pass.
    Again,
    /// Its first rows come to a list that was open without them.
    Late,
    Open,
}

/// An open list's rows, as they were last laid.
#[derive(Clone, Copy, Debug)]
struct Laid {
    pass: u64,
    phase: Phase,
    /// The row to be seen was not in view.
    stale: bool,
    /// The list brings its row into view itself, and its rows do not ask.
    own: bool,
}

fn key(ui: &egui::Ui) -> egui::Id {
    let popup = ui.layer_id().id;
    popup.with("native_theme_egui_widgets::combo_box::opening")
}

/// Answers `read` of the rows of the open list `ui` is in, which are laid in this pass.
fn with<R>(ui: &egui::Ui, read: impl FnOnce(&mut Laid) -> R) -> R {
    let key = key(ui);
    let pass = ui.ctx().cumulative_pass_nr();
    let sizing = ui.is_sizing_pass();
    ui.ctx().data_mut(|d| {
        let last = d.get_temp::<Laid>(key);
        let mut laid = last
            .filter(|last| last.pass == pass)
            .unwrap_or_else(|| Laid {
                pass,
                phase: match last.filter(|last| last.pass.saturating_add(1) >= pass) {
                    _ if sizing => Phase::Measured,
                    None => Phase::Late,
                    Some(last) if last.phase == Phase::Measured => Phase::First,
                    Some(last) if last.stale => Phase::Again,
                    Some(_) => Phase::Open,
                },
                stale: false,
                own: false,
            });
        let read = read(&mut laid);
        d.insert_temp(key, laid);
        read
    })
}

/// The phase of the open list `ui` is in.
pub(super) fn phase(ui: &egui::Ui) -> Phase {
    with(ui, |laid| laid.phase)
}

/// The list `ui` is in brings its row into view itself, after its rows are laid.
pub(super) fn by_itself(ui: &egui::Ui) {
    with(ui, |laid| laid.own = true);
}

/// Whether the next row of the open list `ui` is in, `selected` whether it is the chosen one, asks
/// to be seen ([`bring`]): the chosen row while the list opens. In no later pass: the user scrolls
/// the list then. Asked once for each row.
pub(super) fn asks(ui: &egui::Ui, selected: bool) -> bool {
    with(ui, |laid| {
        selected && laid.phase != Phase::Open && !laid.own
    })
}

/// Brings the `row` laid in `ui` into the view of the list it is in, moved no further than that.
pub(super) fn bring(ui: &egui::Ui, row: &egui::Response) {
    if phase(ui) != Phase::First {
        row.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
        return;
    }
    let ctx = ui.ctx();
    if is_whole(ui, row) {
        ctx.data_mut(|d| {
            let key = current_key(ui.layer_id().id);
            if let Some(mut current) = d.get_temp::<Current>(key) {
                current.reveal = false;
                d.insert_temp(key, current);
            }
        });
    } else {
        with(ui, |laid| laid.stale = true);
        ctx.request_discard("a list opens with its row in view");
    }
}
