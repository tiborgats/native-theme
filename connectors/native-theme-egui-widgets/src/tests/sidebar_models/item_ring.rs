//! The focus ring of a side bar where the theme states it on the item (`sidebar.item`), as GTK's
//! and WinUI's do, or on the whole side bar (`sidebar.container`).

use super::super::part_rings::{drawn, ringed, unringed};
use super::*;

use crate::indicator::inset;
use native_theme_egui::native_theme::{PartPatch, SidebarRule, ThemePatch, WidgetState as S};

/// A side bar under `model` whose `item` and `container` state these of a focus.
fn window(model: &str, item: PartPatch, container: PartPatch) -> (Window, Resolved) {
    let rule = SidebarRule::new()
        .states(S::FOCUSED)
        .item(item)
        .container(container);
    let theme = patched_theme(Preset::KdeBreeze, model).with_patch(ThemePatch::new().sidebar(rule));
    (Window::of(&theme, 400.0), light(&theme))
}

/// The ring of `sidebar.item` goes round the current item, 3 inside its box less its margin: the
/// item Tab finds, the one a key moves to, none after a press and again at the next key; and no
/// ring goes round the side bar, whose container states none. Without the item's word to the
/// connector there would be no ring; without the press's the ring would stay on the item pressed,
/// and without the key's none would come back after it.
#[test]
fn a_side_bar_s_current_item_has_its_ring() -> TestResult {
    let none = egui::Modifiers::NONE;
    for model in [GTK, WIN_UI] {
        let (window, r) = window(model, ringed(-3.0), unringed());
        let rest = r.sidebar.item(S::NONE);
        let round = |item: usize| -> Result<Vec<egui::Rect>, String> {
            Ok(vec![inset(window.row(item)?, &rest).shrink(3.0)])
        };
        let shown = || drawn(&window.drawn(idle()), &r);
        assert_eq!(shown()?, [], "{model}: no focus");
        window.key(egui::Key::Tab, none);
        assert_eq!(window.focused(), window.bar.get(), "{model}");
        assert_eq!(shown()?, round(3)?, "{model}: Tab");
        window.key(egui::Key::ArrowDown, none);
        assert_eq!(shown()?, round(4)?, "{model}: Down");
        let at = window.row(1)?.center();
        window.settle(pointer(at, true));
        window.settle(pointer(at, false));
        assert_eq!(window.page.get(), 1, "{model}: the click");
        assert_eq!(window.focused(), window.bar.get(), "{model}: the click");
        assert_eq!(shown()?, [], "{model}: the click");
        window.key(egui::Key::ArrowDown, none);
        assert_eq!(shown()?, round(2)?, "{model}: Down after the click");
    }
    Ok(())
}

/// A side bar whose item states no ring has none at the item, and the container's where that
/// states one: round the whole side bar, 2 out of it. Were the stated none not final, the
/// theme's ring would go round the side bar, a second one beside the container's.
#[test]
fn an_item_without_a_ring_has_none() -> TestResult {
    let none = egui::Modifiers::NONE;
    for model in [GTK, WIN_UI] {
        let (window, r) = window(model, unringed(), PartPatch::new());
        window.key(egui::Key::Tab, none);
        assert_eq!(window.focused(), window.bar.get(), "{model}");
        assert_eq!(drawn(&window.drawn(idle()), &r)?, [], "{model}");
    }
    let (window, r) = window(GTK, unringed(), ringed(2.0));
    window.key(egui::Key::Tab, none);
    let out = window.drawn(idle());
    let bar = window.bar.get().ok_or("no side bar")?;
    let bar = window.ctx.read_response(bar).ok_or("no side bar")?.rect;
    assert_eq!(drawn(&out, &r)?, [bar.expand(2.0)]);
    Ok(())
}
