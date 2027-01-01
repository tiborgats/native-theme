//! The ring a theme states on a whole list or side bar (`list.container`, `sidebar.container`),
//! whose scope holds widgets of the application's own beside it.

use egui::Rect;
use native_theme::{ListRule, SidebarRule};

use super::*;
use crate::NativeThemeUiExt as _;
use crate::plugin::{register_focus_container, register_focus_item};

/// The 3 px rings a Tab brings a button in a scope of `role` under `ctx`, and the button's
/// rectangle; the button is told a part of the control that box grown by 10 is, where `told`.
fn rings(ctx: &egui::Context, role: Role, told: bool) -> Result<(Vec<Rect>, Rect), String> {
    let mut button = None;
    let mut show = |ui: &mut egui::Ui| {
        ui.native_scope(role, RoleVariant::Normal, |ui| {
            let response = ui.button("own");
            if told {
                let all = response.rect.expand(10.0);
                register_focus_container(ui.ctx(), response.id, all, all);
            }
            button = Some(response.rect);
        });
    };
    let tab = egui::RawInput {
        events: vec![key_event(egui::Key::Tab, egui::Modifiers::NONE)],
        ..Default::default()
    };
    let _ = pass(ctx, egui::RawInput::default(), &mut show);
    let _ = pass(ctx, tab, &mut show);
    let out = pass(ctx, egui::RawInput::default(), &mut show);
    let rings = out.shapes.iter().filter_map(|s| match &s.shape {
        egui::Shape::Rect(r) if r.stroke.width == 3.0 => Some(r.rect),
        _ => None,
    });
    let rings = rings.collect();
    Ok((rings, button.ok_or("no button")?))
}

/// A list's or a side bar's own ring goes round the box told for the widget that holds the focus,
/// and round no button of the application's in the same scope: were the scope's word enough, each
/// such button would have the ring of the whole list.
#[test]
fn a_view_s_ring_goes_round_the_view_alone() -> TestResult {
    let part = PartPatch::new().focus(magenta_ring(FocusKind::Ring, 3.0, 1.0));
    let patch = ThemePatch::new()
        .list(
            ListRule::new()
                .states(WidgetState::FOCUSED)
                .container(part.clone()),
        )
        .sidebar(
            SidebarRule::new()
                .states(WidgetState::FOCUSED)
                .container(part),
        );
    for role in [Role::List, Role::Sidebar] {
        let (ctx, _, _) = patched_ring_harness(patch.clone())?;
        let (shown, _) = rings(&ctx, role, false)?;
        assert_eq!(shown, [], "{role:?}: an application's button");
        let (ctx, _, _) = patched_ring_harness(patch.clone())?;
        let (shown, button) = rings(&ctx, role, true)?;
        assert_eq!(shown, [button.expand(10.0).expand(1.0)], "{role:?}: told");
    }
    Ok(())
}

/// The ring of a current item, 3 wide and 1 out, stands past its view by those 4 at a side the item
/// lies within, not at the one that cuts the item, and is not drawn round an item scrolled out of
/// the view. Clipped to the view grown at every side, a ring would show over what stands beside the
/// view while its item does not.
#[test]
fn an_item_s_ring_stays_in_the_view_that_cuts_it() -> TestResult {
    let part = PartPatch::new().focus(magenta_ring(FocusKind::Ring, 3.0, 1.0));
    let patch = ThemePatch::new().list(ListRule::new().states(WidgetState::FOCUSED).row(part));
    let across = |top, bottom| Rect::from_min_max(egui::pos2(20.0, top), egui::pos2(120.0, bottom));
    let view = across(20.0, 120.0);
    let clip = |top, bottom| Rect::from_min_max(egui::pos2(16.0, top), egui::pos2(124.0, bottom));
    let cases = [
        ("inside", across(40.0, 60.0), Some(clip(16.0, 124.0))),
        ("the first", across(20.0, 40.0), Some(clip(16.0, 124.0))),
        ("cut above", across(10.0, 30.0), Some(clip(20.0, 124.0))),
        ("cut below", across(110.0, 130.0), Some(clip(16.0, 120.0))),
        ("out above", across(0.0, 20.0), None),
        ("out below", across(121.0, 141.0), None),
    ];
    for (case, item, want) in cases {
        let (ctx, _, _) = patched_ring_harness(patch.clone())?;
        let mut show = |ui: &mut egui::Ui| {
            ui.native_scope(Role::List, RoleVariant::Normal, |ui| {
                let id = ui.button("the view").id;
                register_focus_item(ui.ctx(), id, item, egui::CornerRadius::ZERO, view);
            });
        };
        let tab = egui::RawInput {
            events: vec![key_event(egui::Key::Tab, egui::Modifiers::NONE)],
            ..Default::default()
        };
        let _ = pass(&ctx, egui::RawInput::default(), &mut show);
        let _ = pass(&ctx, tab, &mut show);
        let out = pass(&ctx, egui::RawInput::default(), &mut show);
        let rings = out.shapes.iter().filter_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.stroke.width == 3.0 => Some((r.rect, s.clip_rect)),
            _ => None,
        });
        let want: Vec<_> = want
            .into_iter()
            .map(|clip| (item.expand(1.0), clip))
            .collect();
        assert_eq!(rings.collect::<Vec<_>>(), want, "{case}");
    }
    Ok(())
}

/// kde-breeze's list and side bar state no ring round themselves, which says nothing of a button
/// the application puts in their scope: it keeps the theme's. Were the container's word the
/// part's too, as a check box's is, a Tab would show nothing on it.
#[test]
fn an_application_s_widget_in_a_view_keeps_its_ring() -> TestResult {
    let (ctx, kde, _) = patched_ring_harness(ThemePatch::new())?;
    for role in [Role::List, Role::Sidebar] {
        let rings = kde
            .scheme(ctx.theme())
            .part_rings(role, RoleVariant::Normal);
        assert_eq!(rings.keyboard, PartRing::Global, "{role:?}");
        assert_eq!(rings.whole, [None; 2], "{role:?}");
    }
    Ok(())
}
