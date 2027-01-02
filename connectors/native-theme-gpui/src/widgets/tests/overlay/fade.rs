//! What a dialog's and a sheet's scrolled body fades into
//! (`layout.scroll_edge_fade`).

use super::super::edge_fade::{faded_kde, foot_fades_into};
use super::*;

/// A body longer than its room fades into the panel it lies in, whose fill
/// is not the window's. Without the panel handed on it fades into the
/// window's.
#[gpui::test]
fn a_long_body_fades_into_its_panel(cx: &mut TestAppContext) {
    let (r, window) = faded_kde();
    let dialog = crate::fill_color(&r.dialog.panel);
    let sheet = crate::fill_color(&r.card.container(WidgetState::NONE));
    for (what, fill) in [("dialog", dialog), ("sheet", sheet)] {
        let fill = fill.expect("kde-breeze fills its panels");
        assert_ne!(fill, window, "{what}: precondition");
        let (mut cx, _) = themed(cx, &r);
        let cx = &mut cx;
        if what == "dialog" {
            open(cx, |dialog| sample(dialog, 2000.));
        } else {
            let opened = open_sheet_of(cx, gpui_base::Placement::Right, |sheet| {
                sheet.child(body(2000.))
            });
            assert_eq!(opened, Shown::Ours);
        }
        settle(cx);
        settle(cx);
        assert_eq!(foot_fades_into(cx, fill), 1, "{what}: into its panel");
        assert_eq!(foot_fades_into(cx, window), 0, "{what}: into the window");
    }
}
