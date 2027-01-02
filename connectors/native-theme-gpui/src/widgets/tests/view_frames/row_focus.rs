//! A frame round a view whose current row shows the focus itself.

use native_theme::{ListInteraction, ListRule, PartPatch, ThemePatch};

use super::*;
use crate::widgets::tests::part_rings::{ring_out, rings, with_global_ring};

/// Where the theme states a focus for `list.row`, the theme's own ring is
/// not drawn round the frame, unless the theme states no
/// `list.interaction`, by which a view knows its current row; a ring of the
/// frame's own is. Without the row asked the frame has the theme's beside
/// the row's.
#[gpui::test]
fn a_frame_leaves_the_focus_to_its_rows(cx: &mut TestAppContext) {
    let winui = Some(ListInteraction::WinUiListView);
    let ring = || PartPatch::new().focus(Some(ring_out(0.0, None)));
    for (row, own, interaction, drawn) in [
        (false, false, winui, 1),
        (true, false, winui, 0),
        (true, false, None, 1),
        (true, true, winui, 1),
    ] {
        let mut r = preset_resolved(Preset::Material3, &ThemeContext::light());
        with_global_ring(&mut r);
        r.list.interaction = interaction;
        for rule in [
            row.then(|| ListRule::new().row(ring())),
            own.then(|| ListRule::new().container(ring())),
        ]
        .into_iter()
        .flatten()
        {
            r.apply_patch(&ThemePatch::new().list(rule));
        }
        let (cx, focus) = framed(cx, Some(&r), |frame| frame);
        cx.simulate_keystrokes("a");
        cx.update(|window, cx| window.focus(&focus, cx));
        redraw(cx);
        let seen = rings(cx);
        assert_eq!(
            seen.len(),
            drawn,
            "the row's {row}, the frame's {own}, {interaction:?}: {seen:?}"
        );
    }
}
