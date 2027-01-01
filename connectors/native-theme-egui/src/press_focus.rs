//! A press that leaves the keyboard focus where it is: egui takes the focus from a widget at a
//! press or a click beside it (`InputOptions::surrender_focus_on`, egui 0.38.1
//! `src/context.rs`, `Context::get_response`), where a theme's tool button leaves it in the
//! field it acts on (`toolbar.button_focus`, kde-more.md K140, windows-rows.md W-67).

use egui::{Context, Id, SurrenderFocusOn, ViewportId};

/// The widgets of one pass that leave the focus where it is, and that pass.
#[derive(Clone, Default)]
struct Keeps {
    pass: u64,
    ids: Vec<Id>,
}

/// The `Context`-data key of `viewport`'s [`Keeps`].
pub(crate) fn key_of(viewport: ViewportId) -> Id {
    Id::unique(("native-theme-egui/press-keeps-focus", viewport))
}

/// Tell the install plugin that a press on the widget `id` leaves the keyboard focus where it
/// is: in the pass the press or the click on it lands, egui takes the focus from no widget. Call
/// it in every pass the widget is shown, after its `Response` exists. Without an install plugin,
/// or in an application that runs its passes with `Context::begin_pass`, egui's own rule stands.
pub fn keep_focus_at_press(ctx: &Context, id: Id) {
    let pass = ctx.cumulative_pass_nr();
    let key = key_of(ctx.viewport_id());
    ctx.data_mut(|data| {
        let keeps = data.get_temp_mut_or_default::<Keeps>(key);
        if keeps.pass != pass {
            *keeps = Keeps {
                pass,
                ids: Vec::new(),
            };
        }
        keeps.ids.push(id);
    });
}

/// Forget the widgets of a `viewport` egui has closed.
pub(crate) fn forget(data: &mut egui::util::IdTypeMap, viewport: ViewportId) {
    data.remove::<Keeps>(key_of(viewport));
}

/// Whether a press or a click of this pass, just begun, landed on a widget that leaves the focus
/// where it is, told of in the last pass.
fn lands(ctx: &Context) -> bool {
    if !ctx.input(|i| i.pointer.any_pressed() || i.pointer.any_click()) {
        return false;
    }
    let key = key_of(ctx.viewport_id());
    let Some(keeps) = ctx.data(|data| data.get_temp::<Keeps>(key)) else {
        return false;
    };
    keeps.pass.saturating_add(1) >= ctx.cumulative_pass_nr()
        && ctx.interaction_snapshot(|at| {
            keeps
                .ids
                .iter()
                .any(|id| at.hovered.contains(id) || at.clicked == Some(*id))
        })
}

/// At a pass's begin, after egui found what its pointer is on and before a widget is shown:
/// where its press or click [`lands`] on such a widget, no widget gives up the focus in the pass.
/// The application's own rule, for [`restore`].
pub(crate) fn hold(ctx: &Context) -> Option<SurrenderFocusOn> {
    if !lands(ctx) {
        return None;
    }
    ctx.options_mut(|options| {
        let rule = &mut options.input_options.surrender_focus_on;
        let own = *rule;
        *rule = SurrenderFocusOn::Never;
        (own != SurrenderFocusOn::Never).then_some(own)
    })
}

/// At that pass's end the application's rule `own` again, unless it set another in the pass.
pub(crate) fn restore(ctx: &Context, own: SurrenderFocusOn) {
    ctx.options_mut(|options| {
        let rule = &mut options.input_options.surrender_focus_on;
        if *rule == SurrenderFocusOn::Never {
            *rule = own;
        }
    });
}
