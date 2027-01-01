//! A frame's line narrower than a device pixel keeps the pixel it is drawn
//! in free of the rows inside it, in an open drop-down's list and in a
//! sidebar.

use gpui::SharedString;
use gpui_component::IndexPath;
use gpui_component::searchable_list::SearchableVec;
use native_theme::{ComboBoxRule, PartPatch, SidebarRule, Stroke, ThemePatch};

use super::overlay::settle;
use super::*;
use crate::widgets::{DropDown, DropDownState, Sidebar, SidebarItem};

/// The rows of a list in a line of 0.5 with no padding lie one device pixel
/// inside the panel on every side at scale 1 and at 2. Without the room at
/// scale 1 they start on the line, and the current row's fill covers it. No
/// preset states both: the macOS ones' lists are given them.
#[gpui::test]
fn an_open_lists_rows_stand_off_a_line_of_half_a_pixel(base: &mut TestAppContext) {
    for preset in [
        Preset::MacosTahoe,
        Preset::MacosMonterey,
        Preset::MacosGoldenGate,
    ] {
        let mut r = preset_resolved(preset, &ThemeContext::light());
        let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
        let thin = PartPatch::new()
            .stroke(Stroke::uniform(0.5, red))
            .padding(native_theme::Edges::all(0.0));
        r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().list(thin)));
        for scale in [1.0, 2.0] {
            let mut app = base.clone();
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(|window, cx| {
                    let state = window.use_keyed_state("dd-state", cx, |window, cx| {
                        let titles = ["One", "Two", "Three"].map(SharedString::from);
                        let items = SearchableVec::new(titles.to_vec());
                        DropDownState::new(items, vec![IndexPath::default()], window, cx)
                    });
                    let field = DropDown::new(&state).id("dd");
                    div().w(px(200.)).child(field).into_any_element()
                }),
            );
            cx.simulate_scale_factor_change(scale);
            settle(cx);
            let field = bounds(cx, "dd");
            cx.simulate_click(centre(field), Modifiers::default());
            settle(cx);
            let panel = bounds(cx, "native-drop-down-panel");
            let rows = bounds(cx, "native-drop-down-rows");
            for (side, room) in [
                ("top", rows.top() - panel.top()),
                ("right", panel.right() - rows.right()),
                ("bottom", panel.bottom() - rows.bottom()),
                ("left", rows.left() - panel.left()),
            ] {
                let device = f32::from(room) * scale;
                assert!(
                    device >= 1.0 - 1e-3,
                    "{preset:?} at {scale}, {side}: {device} device pixels"
                );
            }
        }
    }
}

/// A sidebar's items stand as far in from a line of 0.5 as from one of 1,
/// both drawn in one device pixel at scale 1. Without the room the first
/// starts a pixel further out, on the line.
#[gpui::test]
fn a_sidebars_items_stand_off_a_line_of_half_a_pixel(base: &mut TestAppContext) {
    let inset = |width: f32| {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
        let line = PartPatch::new().stroke(Stroke::uniform(width, red));
        r.apply_patch(&ThemePatch::new().sidebar(SidebarRule::new().container(line)));
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                let side = Sidebar::new("side").item(SidebarItem::new("Item"));
                div().flex().size_full().child(side).into_any_element()
            }),
        );
        redraw(cx);
        let item = bounds(cx, "native-sidebar-item-0");
        item.origin - bounds(cx, "side").origin
    };
    assert_eq!(inset(0.5), inset(1.0));
}
