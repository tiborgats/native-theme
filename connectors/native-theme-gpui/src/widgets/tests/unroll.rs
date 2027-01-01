//! A menu's and a drop-down's panel that unroll (native-theme `PanelUnroll`),
//! read as what of the panel's fill the scene lets through, on the test clock
//! moved by hand.

use gpui_component::IndexPath;
use gpui_component::searchable_list::SearchableVec;
use native_theme::{PanelUnroll, ResolvedTheme, Timing, Transition};

use super::overlay::{later, shown};
use super::*;

/// How long the tests' panels are on their way, in milliseconds.
const LASTS: u32 = 200;

fn over(duration_ms: u32) -> Transition {
    Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    }
}

fn unroll(hidden: f32, content_moves: bool) -> Option<PanelUnroll> {
    Some(PanelUnroll {
        hidden,
        content_moves,
        transition: over(LASTS),
    })
}

/// The top and the lower edge of what is let through of the largest quad as
/// large as `panel`, and how far down the quad itself lies, from `panel`'s
/// top; `None` where none is painted.
fn seen(cx: &mut VisualTestContext, panel: Bounds<Pixels>) -> Option<[f32; 3]> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let whole = panel.scale(scale);
        part_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid().is_some_and(|fill| fill.a > 0.0))
            .rfind(|q| {
                (q.bounds.size.width.0 - whole.size.width.0).abs() < 1.0
                    && (q.bounds.size.height.0 - whole.size.height.0).abs() < 1.0
                    && (q.bounds.origin.x.0 - whole.origin.x.0).abs() < 1.0
            })
            .map(|q| {
                let through = q.bounds.intersect(&q.content_mask.bounds);
                [through.top(), through.bottom(), q.bounds.top()]
                    .map(|y| ((y.0 - whole.origin.y.0) / scale).round())
            })
    })
}

/// kde-breeze light whose panels come and go at once but for `edit`.
fn theme(edit: impl FnOnce(&mut ResolvedTheme)) -> ResolvedTheme {
    use native_theme::{ComboBoxRule, MenuRule, PartPatch, ThemePatch};
    let still = || PartPatch::new().transition(over(0));
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new()
            .menu(MenuRule::new().panel(still()))
            .combo_box(ComboBoxRule::new().list(still())),
    );
    r.menu.exit_transition = None;
    r.combo_box.list_exit_transition = None;
    edit(&mut r);
    r
}

/// A button's menu whose panel is stated to begin by half its height slides
/// out from under the button: its lower half at the button's edge in the
/// first frame, three quarters half way, whole at the end, its place and
/// what it covers the whole panel's all along. Without the unrolling it is
/// whole at once.
#[gpui::test]
fn a_menu_slides_out_from_its_button(cx: &mut TestAppContext) {
    let r = theme(|r| r.menu.unroll = unroll(0.5, true));
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            Button::new("b")
                .label("B")
                .menu(|rows| rows.item(MenuItem::new("One")).item(MenuItem::new("Two")))
                .into_any_element()
        }),
    );
    focus_next(cx);
    activate_key(cx, "space");
    redraw(cx);
    let panel = bounds(cx, "native-menu-panel-0");
    let high = f32::from(panel.size.height);
    let out_by = |cx: &mut VisualTestContext, hidden: f32, when: &str| {
        let now = seen(cx, panel).unwrap_or_default();
        let want = [0.0, high - hidden, -hidden];
        assert!(
            now.iter()
                .zip(want)
                .all(|(now, want)| (now - want).abs() <= 1.0),
            "{when}: {now:?}, not {want:?}"
        );
    };
    out_by(cx, high / 2.0, "at first");
    later(cx, u64::from(LASTS) / 2);
    out_by(cx, high / 4.0, "half way");
    later(cx, u64::from(LASTS) / 2);
    later(cx, 1);
    assert_eq!(seen(cx, panel), Some([0.0, high, 0.0]), "whole");
    assert_eq!(bounds(cx, "native-menu-panel-0"), panel, "its place");
}

/// A submenu unrolls by its own statement, and by the menu's where it has
/// none.
#[test]
fn a_submenu_unrolls_by_its_own() {
    use crate::widgets::unroll::Unroll;
    let looks = |own| {
        let r = theme(|r| {
            r.menu.unroll = unroll(0.5, true);
            r.menu.submenu_unroll = own;
        });
        MenuLook::of(&r).ok().map(|look| look.unrolls)
    };
    let of = |stated: Option<PanelUnroll>| Unroll::of(stated.as_ref());
    let half = of(unroll(0.5, true));
    assert_eq!(looks(None), Some([half, half]));
    let own = of(unroll(0.67, true));
    assert_eq!(looks(unroll(0.67, true)), Some([half, own]));
}

/// A drop-down's list stands still as it unrolls and rolls up, cut off at the
/// end away from its field alone, and is gone when the longer of its two ways
/// out ends, the rolling up here. Without the exit's it is gone at once.
#[gpui::test]
fn a_list_unrolls_and_rolls_up(cx: &mut TestAppContext) {
    let r = theme(|r| {
        r.combo_box.list_unroll = unroll(0.5, false);
        r.combo_box.list_exit_unroll = unroll(0.8, false);
    });
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|window, cx| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                let rows = SearchableVec::new(vec!["One", "Two", "Three"]);
                DropDownState::new(rows, vec![IndexPath::default()], window, cx)
            });
            DropDown::new(&state).id("dd").into_any_element()
        }),
    );
    focus_next(cx);
    activate_key(cx, "f4");
    redraw(cx);
    let panel = bounds(cx, "native-drop-down-panel");
    let high = f32::from(panel.size.height);
    let cut = |part: f32| (high * (1.0 - part)).round();
    let near = |cx: &mut VisualTestContext, part: f32, when: &str| {
        let Some([top, bottom, lies]) = seen(cx, panel) else {
            panic!("{when}: no panel");
        };
        assert!((bottom - cut(part)).abs() <= 1.0, "{when}: {bottom}");
        assert_eq!(lies, 0.0, "{when}: it stands still");
        assert!(top <= 0.0, "{when}: {top}");
    };
    near(cx, 0.5, "at first");
    later(cx, u64::from(LASTS));
    later(cx, 1);
    near(cx, 0.0, "open");

    activate_key(cx, "escape");
    redraw(cx);
    near(cx, 0.0, "as it closes");
    later(cx, u64::from(LASTS) / 2);
    near(cx, 0.4, "half way out");
    later(cx, u64::from(LASTS) / 2);
    later(cx, 1);
    assert!(!shown(cx, "native-drop-down-vanishing"), "gone");
}
