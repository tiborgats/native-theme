//! A popup the theme shows at once, by a transition of 0 ms or by none
//! (`PartStyle::transition`), and one of which it says nothing.

use super::*;

use native_theme::{
    ComboBoxRule, MenuRule, PartPatch, PopoverPatch, ThemePatch, Timing, Transition, WidgetPatchMap,
};

const ROLES: [Role; 3] = [Role::Menu, Role::ComboBoxList, Role::Popover];

/// `theme`'s light scheme, installed, past its first passes.
fn installed(theme: &Theme) -> Result<Context, crate::Unmapped> {
    let light = theme.resolve(&ThemeContext::light());
    let ctx = Context::default();
    crate::to_theme(&light, &light, &light, &light)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    for n in 0..4 {
        pass(&ctx, f64::from(n) * STEP_MS, |_| {});
    }
    Ok(ctx)
}

/// The opacity of a popup of `role` in the pass `ms` after it opened.
fn seen(ctx: &Context, role: Role, ms: f64) -> f32 {
    pass(ctx, 1000.0, |ui| popup(ui, "p", Some(role), MARK));
    pass(ctx, 1000.0 + ms, |ui| popup(ui, "p", Some(role), MARK)).opacity(MARK)
}

/// A menu, a drop-down's list and a popover the theme gives 0 ms, or says to have no transition,
/// are whole in their first frame, to the steps egui's fade rounds their colours by. Without the
/// code they come in by egui's own fade, here over 100 ms.
#[test]
fn a_popup_with_no_time_is_whole_in_its_first_frame() -> TestResult {
    let at_once = Transition {
        duration_ms: 0,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    for stated in [Some(at_once), None] {
        let panel = || PartPatch::new().transition(stated);
        let patch = ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().popover(PopoverPatch::new().panel(panel())))
            .menu(MenuRule::new().panel(panel()))
            .combo_box(ComboBoxRule::new().list(panel()));
        let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
        for role in ROLES {
            let got = seen(&installed(&theme)?, role, STEP_MS);
            assert!(got > 0.98, "{role:?} {stated:?}: {got}");
        }
    }
    Ok(())
}

/// A transition shorter than egui's own fade, here 50 ms of its 100, brings a popup in by its own
/// curve, above egui's, and the popup is whole once it is over. Were egui's fade a bound, each
/// reading would be lower: 0.47, 0.72 and 0.89.
#[test]
fn a_transition_shorter_than_eguis_fade_is_its_own() -> TestResult {
    let short = Transition {
        duration_ms: 50,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let panel = || PartPatch::new().transition(Some(short));
    let patch = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().popover(PopoverPatch::new().panel(panel())))
        .menu(MenuRule::new().panel(panel()))
        .combo_box(ComboBoxRule::new().list(panel()));
    let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
    for role in ROLES {
        for ms in [22.0_f32, 42.0, 62.0] {
            let ctx = installed(&theme)?;
            let want = ((ms + STEP_MS as f32 / 2.0) / 50.0).min(1.0);
            let got = seen(&ctx, role, f64::from(ms));
            assert!(
                (got - want).abs() < 0.02,
                "{role:?} at {ms} ms: {got}, not {want}"
            );
        }
    }
    Ok(())
}

/// A popup of whose coming the theme says nothing comes as egui's do: macOS' menus and lists, which
/// do not take its popovers' spring, and windows-11's popovers. Were an unstated transition read as
/// none, each would be whole at once.
#[test]
fn a_popup_the_theme_says_nothing_of_is_eguis() -> TestResult {
    for (preset, role) in [
        (Preset::MacosTahoe, Role::Menu),
        (Preset::MacosTahoe, Role::ComboBoxList),
        (Preset::Windows11, Role::Popover),
    ] {
        for ms in [10.0_f32, 40.0] {
            let ctx = installed(&Theme::preset(preset))?;
            let length = ctx.global_style().animation_time * 1000.0;
            // half a frame on, as egui counts
            let left = 1.0 - (ms + STEP_MS as f32 / 2.0) / length;
            let want = 1.0 - left * left;
            let got = seen(&ctx, role, f64::from(ms));
            assert!(
                (got - want).abs() < 0.02,
                "{preset:?} {role:?} at {ms} ms: {got}, not {want}"
            );
        }
    }
    Ok(())
}
