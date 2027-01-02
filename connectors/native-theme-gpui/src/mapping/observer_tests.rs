//! The connector's observer and installation on a 0.8.0 theme installed
//! through [`super::apply`]: what `apply` installs, what the observer of
//! gpui-base's theme restores after an upstream rebuild, and the
//! application's own settings both keep.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Hsla, TestAppContext, TextRenderingMode, px};
use gpui_base::input::CursorBlink;
use gpui_component::scroll::ScrollbarMode;
use gpui_component::theme::{Theme as GpuiTheme, ThemeColor, ThemeMode, ThemeToken};
use native_theme::{
    Antialiasing, ButtonQuery, Color, ListRule, MotionPreference, Paint, Palette, PartPatch,
    Preset, ResolvedTheme, SubpixelOrder, TextRendering, Theme, ThemeContext, ThemePatch,
    WidgetState, WindowState,
};

use super::{Installed, apply, fill, text_rendering_mode_of, to_theme};
use crate::{
    AccessibilityPreferences, ActiveNativeTheme as _, NativeTheme, StoredVariant,
    apply_accessibility, base_overrides_for, colors, repair_base_palette,
};

/// What a test's body returns: `Err` names what it could not read or map.
type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// The outcome of a test's body, which must be `Ok`.
fn passes(ran: TestResult) {
    assert!(ran.is_ok(), "{:?}", ran.err());
}

/// `preset` resolved for `ctx`.
fn resolved(preset: Preset, ctx: &ThemeContext) -> ResolvedTheme {
    Theme::preset(preset).resolve(ctx)
}

/// kde-breeze under the catppuccin-mocha palette, which locks it to the dark
/// scheme, resolved for `ctx`.
fn mocha_at(ctx: &ThemeContext) -> ResolvedTheme {
    Theme::preset(Preset::KdeBreeze)
        .with_palette(Palette::catppuccin_mocha())
        .resolve(ctx)
}

/// [`mocha_at`] for the dark scheme.
fn mocha() -> ResolvedTheme {
    mocha_at(&ThemeContext::dark())
}

/// The window's fill, the styled theme's `background`.
fn window_fill(r: &ResolvedTheme) -> TestResult<Hsla> {
    Ok(fill(
        &r.window.frame(WindowState::default()),
        "window.frame(normal).fill",
    )?)
}

/// The splitter's handle at rest and under the pointer, gpui-base's
/// `resizable.handle` and `active_handle`.
fn handles(r: &ResolvedTheme) -> TestResult<(Hsla, Hsla)> {
    let s = &r.splitter;
    Ok((
        fill(&s.handle(WidgetState::NONE), "splitter.handle(NONE).fill")?,
        fill(&s.handle(WidgetState::HOVER), "splitter.handle(HOVER).fill")?,
    ))
}

/// The theme the observer tests install, [`mocha`], with the precondition
/// every one of them relies on: the native *active* handle colour
/// (`splitter.handle(HOVER).fill`) differs from `drag_border`, which
/// upstream's projection writes there.
fn observer_theme() -> TestResult<ResolvedTheme> {
    let r = mocha();
    let (_, active) = handles(&r)?;
    if active == to_theme(&r)?.drag_border {
        return Err(
            "precondition: the native active-handle colour must differ from upstream's drag_border"
                .into(),
        );
    }
    Ok(r)
}

fn reduced(on: bool) -> AccessibilityPreferences {
    let mut prefs = AccessibilityPreferences::default();
    prefs.reduce_motion = on;
    prefs
}

/// GPUI Kit 0.6.4 spec §5: `false` is the absence of a request. gpui-base (or the
/// application) may have switched the flag on; a theme resolved for full
/// motion must not switch it off.
#[gpui::test]
fn apply_with_full_motion_keeps_a_flag_it_did_not_set(cx: &mut TestAppContext) {
    let r = mocha();
    assert_eq!(r.context.motion, MotionPreference::Full, "precondition");
    let ran = cx.update(|cx| -> TestResult {
        cx.set_reduce_motion(true); // stands for gpui-base's OS reading
        apply(&r, cx)?;
        assert!(cx.reduce_motion());
        Ok(())
    });
    passes(ran);
}

#[gpui::test]
fn releasing_a_request_keeps_a_flag_that_was_already_on(cx: &mut TestAppContext) {
    cx.update(|cx| {
        cx.set_reduce_motion(true);
        apply_accessibility(&reduced(true), cx);
        apply_accessibility(&reduced(false), cx);
        assert!(cx.reduce_motion(), "the connector never switched it on");
    });
}

#[gpui::test]
fn a_repeated_request_is_released_once(cx: &mut TestAppContext) {
    cx.update(|cx| {
        apply_accessibility(&reduced(true), cx);
        apply_accessibility(&reduced(true), cx);
        assert!(cx.reduce_motion());
        apply_accessibility(&reduced(false), cx);
        assert!(!cx.reduce_motion());
    });
}

#[gpui::test]
fn apply_accessibility_forwards_reduce_motion(cx: &mut TestAppContext) {
    cx.update(|cx| {
        apply_accessibility(&reduced(true), cx); // works without a NativeTheme
        assert!(cx.reduce_motion());
        apply_accessibility(&reduced(false), cx);
        assert!(!cx.reduce_motion());
    });
}

/// `apply` tells an installed widget-icons handle the theme's icons: the set
/// it loads is the theme's, not one the application fixed.
#[cfg(all(feature = "svg-rasterize", feature = "lucide-icons"))]
#[gpui::test]
fn apply_tells_the_installed_handle(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        use crate::icons::{WidgetIcons, WidgetIconsReport};
        use native_theme::icons::IconSet;
        let mut r = mocha();
        r.icons.set = IconSet::Lucide;
        cx.update(|cx| -> TestResult {
            gpui_kit::init(cx);
            let handle = WidgetIcons::new();
            let _assets = handle.assets(());
            handle.install(cx);
            apply(&r, cx)?;
            let report = handle.report();
            assert!(
                matches!(
                    &report,
                    WidgetIconsReport::Loaded(set) if set.set == IconSet::Lucide && !set.fixed
                ),
                "Lucide is loaded, the theme's: {report:?}"
            );
            Ok(())
        })
    }
}

/// §12: after `apply`, every receiver holds the native value; after upstream
/// rebuilds the base layer, the observer restores it; and the test returning
/// proves the observer terminates. Two changes catch a stale `reapplying`.
#[gpui::test]
fn apply_installs_and_survives_theme_change(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let _ = observer_theme()?;
        let r = mocha_at(&ThemeContext::dark().with_motion(MotionPreference::Reduced));
        let (handle, active) = handles(&r)?;
        let expected_mode = if r.scrollbar.overlay_mode {
            ScrollbarMode::Scrolling
        } else {
            ScrollbarMode::Always
        };
        let native_palette = to_theme(&r)?.colors;

        // No gpui_component::init here: apply must initialise the styled layer
        // itself when it is absent (D29) and must not panic.
        cx.update(|cx| apply(&r, cx))?;

        cx.update(|cx| {
            assert!(GpuiTheme::global(cx).is_dark());
            let base = gpui_base::Theme::global(cx);
            assert_eq!(base.scrollbar.mode(), expected_mode);
            assert_eq!(base.resizable.handle, Some(handle));
            assert_eq!(base.resizable.active_handle, Some(active));
            assert!(cx.reduce_motion());
            assert!(cx.native_theme().and_then(|t| t.resolved(cx)).is_some());
            // Upstream's projection writes `drag_border` into active_handle; the
            // helper's precondition makes the restore assertions below meaningful.
            assert_ne!(GpuiTheme::global(cx).drag_border, active);
            GpuiTheme::change(ThemeMode::Dark, None, cx); // rebuilds gpui_base::Theme
        });
        cx.update(|cx| {
            assert_eq!(
                gpui_base::Theme::global(cx).resizable.active_handle,
                Some(active),
                "observer restored the native value after the first rebuild"
            );
            // D43: the rebuild reset the 12 private base-palette fields to
            // upstream's constants; the observer copied the native ones back.
            let styled = GpuiTheme::global(cx);
            assert_eq!(
                styled.red, native_palette.red,
                "red restored after Theme::change"
            );
            assert_eq!(styled.magenta_light, native_palette.magenta_light);
            GpuiTheme::change(ThemeMode::Dark, None, cx);
        });
        cx.update(|cx| {
            assert_eq!(
                gpui_base::Theme::global(cx).resizable.active_handle,
                Some(active),
                "and after the second rebuild (no stale reapplying flag)"
            );
        });
        Ok(())
    }
}

/// §3.3, D38: the observer activates at the end of the effect flush that
/// installs it, so a rebuild in the *same* update as the first `apply` (an
/// application calling `Theme::sync_system_appearance` right after it) is
/// delivered while the observer is inactive. The deferred re-write in
/// `install_observer_once` closes that gap; without it this test fails.
#[gpui::test]
fn apply_then_change_in_the_same_update_keeps_overrides(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let r = observer_theme()?;
        let (_, active) = handles(&r)?;
        let native_palette = to_theme(&r)?.colors;
        cx.update(|cx| -> TestResult {
            apply(&r, cx)?;
            GpuiTheme::change(ThemeMode::Dark, None, cx); // same update: observer not yet active
            Ok(())
        })?;
        cx.update(|cx| {
            assert_eq!(
                gpui_base::Theme::global(cx).resizable.active_handle,
                Some(active),
                "the deferred re-write restored the overrides after a same-update rebuild"
            );
            assert_eq!(
                GpuiTheme::global(cx).red,
                native_palette.red,
                "and the base palette (D43)"
            );
        });
        Ok(())
    }
}

/// D43 precondition: upstream's rebuild really does reset the base palette
/// (otherwise the repair assertions above would be vacuous). Upstream's
/// own dark palette, read after a plain `init` + `change`, differs from the
/// theme's; `Theme::change` after `apply` would install it were there no
/// repair, and the repaired value is the theme's.
#[gpui::test]
fn theme_change_resets_private_base_palette_without_repair(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let r = observer_theme()?;
        let native_palette = to_theme(&r)?.colors;
        let upstream_red = cx.update(|cx| {
            gpui_component::init(cx);
            GpuiTheme::change(ThemeMode::Dark, None, cx);
            GpuiTheme::global(cx).red
        });
        assert_ne!(
            upstream_red, native_palette.red,
            "the theme's danger colour must differ from upstream's red for this test to mean anything"
        );
        cx.update(|cx| apply(&r, cx))?;
        cx.update(|cx| GpuiTheme::change(ThemeMode::Dark, None, cx));
        cx.update(|cx| {
            let red = GpuiTheme::global(cx).red;
            assert_ne!(red, upstream_red, "the repair replaced upstream's constant");
            assert_eq!(red, native_palette.red);
        });
        Ok(())
    }
}

/// D43 with the tokens: after `apply` and an upstream rebuild, each of the
/// 12 base-palette tokens is its plain field's solid colour, the native
/// one; without the repair the rebuild leaves upstream's constants in
/// both, which the precondition shows for `red`.
#[gpui::test]
fn the_base_palette_repair_keeps_the_tokens_with_the_colours(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let r = observer_theme()?;
        let native = to_theme(&r)?.colors;
        let upstream = cx.update(|cx| {
            gpui_component::init(cx);
            GpuiTheme::change(ThemeMode::Dark, None, cx);
            GpuiTheme::global(cx).tokens.red
        });
        assert_ne!(
            upstream.color, native.red,
            "upstream's red token must differ from the theme's for this test to mean anything"
        );
        cx.update(|cx| apply(&r, cx))?;
        cx.update(|cx| GpuiTheme::change(ThemeMode::Dark, None, cx));
        cx.update(|cx| {
            let styled = GpuiTheme::global(cx);
            macro_rules! check {
                ($($f:ident),*) => {$(
                    assert_eq!(
                        styled.tokens.$f,
                        ThemeToken::from(native.$f),
                        concat!("tokens.", stringify!($f), " is not the native solid colour")
                    );
                    assert_eq!(styled.colors.$f, native.$f);
                )*};
            }
            check!(
                red,
                red_light,
                green,
                green_light,
                blue,
                blue_light,
                yellow,
                yellow_light,
                magenta,
                magenta_light,
                cyan,
                cyan_light
            );
        });
        // A token that no longer matches a colour that does is repaired too:
        // the probe compares the tokens, not the colours alone.
        cx.update(|cx| {
            GpuiTheme::global_mut(cx).tokens.red = upstream;
            assert_eq!(GpuiTheme::global(cx).colors.red, native.red);
            repair_base_palette(cx);
            assert_eq!(
                GpuiTheme::global(cx).tokens.red,
                ThemeToken::from(native.red),
                "a token that differs while its colour matches is not repaired"
            );
        });
        Ok(())
    }
}

/// macos-tahoe's light and dark schemes, with the preconditions the tests
/// of the capped colours rely on: both share one display name (so both are
/// stored), the cap changes the selected row's colour, `list_active`, in
/// each, and the two row colours and the two selections are distinct (so a
/// restore from the wrong variant fails); each selection is above the alpha
/// upstream caps its own fallback at (0.3), so a cap of it would show.
fn tahoe() -> TestResult<(ResolvedTheme, ResolvedTheme)> {
    let light = resolved(Preset::MacosTahoe, &ThemeContext::light());
    let dark = resolved(Preset::MacosTahoe, &ThemeContext::dark());
    assert_eq!(
        to_theme(&light)?.theme_name(),
        to_theme(&dark)?.theme_name(),
        "precondition: one display name, so both variants are stored"
    );
    let [light_list, _] = two_natives(&light)?;
    let [dark_list, _] = two_natives(&dark)?;
    let (light_selection, dark_selection) = (selection_of(&light)?, selection_of(&dark)?);
    for (selection, list) in [(light_selection, light_list), (dark_selection, dark_list)] {
        assert!(list.a > 0.2, "precondition: the cap changes list_active");
        assert!(
            selection.a > 0.3,
            "precondition: a cap of selection would change it"
        );
    }
    assert_ne!(
        light_selection, dark_selection,
        "precondition: two selections"
    );
    assert_ne!(light_list, dark_list, "precondition: two list_actives");
    Ok((light, dark))
}

/// The `list_active` and `table_active` `apply` installs.
fn two_natives(r: &ResolvedTheme) -> TestResult<[Hsla; 2]> {
    let tc = to_theme(r)?.colors;
    Ok([tc.list_active, tc.table_active])
}

/// The `selection` `apply` installs.
fn selection_of(r: &ResolvedTheme) -> TestResult<Hsla> {
    Ok(to_theme(r)?.colors.selection)
}

/// The two capped fields of `styled`, each with its token.
fn two(styled: &GpuiTheme) -> [(&'static str, Hsla, ThemeToken); 2] {
    [
        (
            "list_active",
            styled.colors.list_active,
            styled.tokens.list_active,
        ),
        (
            "table_active",
            styled.colors.table_active,
            styled.tokens.table_active,
        ),
    ]
}

/// `selection` and the two capped fields of `styled`, each with its token:
/// what upstream's own switch makes of all three where no stored variant
/// states them.
fn selection_and_two(styled: &GpuiTheme) -> [(&'static str, Hsla, ThemeToken); 3] {
    let [list, table] = two(styled);
    [
        (
            "selection",
            styled.colors.selection,
            styled.tokens.selection,
        ),
        list,
        table,
    ]
}

/// Each of the two fields is `expected`, with its solid token.
fn assert_two(cx: &App, expected: [Hsla; 2], what: &str) {
    for ((name, color, token), want) in two(GpuiTheme::global(cx)).into_iter().zip(expected) {
        assert_eq!(color, want, "{name}, {what}");
        assert_eq!(token, ThemeToken::from(want), "the token of {name}, {what}");
    }
}

/// `selection` is `expected`, the native colour as given, with its solid
/// token, and gpui-base's selection token and the text view's selection are
/// `expected` too.
fn assert_selection(cx: &App, expected: Hsla, what: &str) {
    let styled = GpuiTheme::global(cx);
    assert_eq!(styled.colors.selection, expected, "selection, {what}");
    assert_eq!(
        styled.tokens.selection,
        ThemeToken::from(expected),
        "the token of selection, {what}"
    );
    assert_eq!(
        gpui_base::Theme::global(cx).tokens.colors.selection,
        expected,
        "gpui-base's selection token, {what}"
    );
    assert_eq!(
        gpui_base::text::editor_host::RenderContext::from_app(cx)
            .style()
            .selection(),
        expected,
        "the text view's selection, {what}"
    );
}

/// Count the deliveries of `gpui_base::Theme` notifications. The
/// subscription activates at the end of this update's flush, so register
/// it in an update of its own, before the one it measures.
fn count_deliveries(cx: &mut App) -> Rc<Cell<usize>> {
    let count = Rc::new(Cell::new(0));
    let counter = count.clone();
    cx.observe_global::<gpui_base::Theme>(move |_| counter.set(counter.get() + 1))
        .detach();
    count
}

/// Both of tahoe's schemes installed, the dark one last.
fn apply_both(light: &ResolvedTheme, dark: &ResolvedTheme, cx: &mut App) -> TestResult {
    apply(light, cx)?;
    apply(dark, cx)?;
    Ok(())
}

/// The precondition of the restore and the exactness end to end: with no
/// observer, upstream's `Theme::change` keeps `selection` as the config
/// states it, the native colour as given (gpui-component 0.13.0
/// `src/theme/schema.rs:1069-1079`), and leaves each of the two row colours
/// exactly at the native colour with the cap's alpha, and its solid token;
/// `colors::restore_capped` recognises that and writes the native colour
/// back. Once for macos-tahoe's opaque dark selections, once for a
/// translucent native above the cap (`#3daee980`, written `#rrggbbaa` into
/// the config), the selection too.
#[gpui::test]
fn theme_change_caps_the_two_without_the_restore(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (_, dark) = tahoe()?;
        let mut translucent = dark.clone();
        let wash = Color::from_srgb8(0x3d, 0xae, 0xe9, 0x80);
        translucent.colors.text_selection.background = wash;
        translucent.apply_patch(
            &ThemePatch::new().list(
                ListRule::new()
                    .states(WidgetState::SELECTED)
                    .highlight(PartPatch::new().fill(Paint::Solid(wash))),
            ),
        );
        assert!(
            two_natives(&translucent)?
                .into_iter()
                .chain([selection_of(&translucent)?])
                .all(|n| n.a > 0.3 && n.a < 1.0),
            "precondition: a translucent native above the cap and upstream's fallback cap"
        );
        cx.update(gpui_component::init);
        for (what, variant) in [("macos-tahoe dark", &dark), ("#3daee980", &translucent)] {
            let theme = to_theme(variant)?;
            let native = two_natives(variant)?;
            let selection = selection_of(variant)?;
            let capped = Installed::of(variant, &theme)?.capped;
            cx.update(|cx| {
                GpuiTheme::global_mut(cx).dark_theme = theme.dark_theme.clone();
                GpuiTheme::change(ThemeMode::Dark, None, cx);
            });
            cx.update(|cx| {
                assert_eq!(
                    GpuiTheme::global(cx).colors.selection,
                    selection,
                    "{what}: selection is not the native colour as given"
                );
                let fields = two(GpuiTheme::global(cx));
                for ((name, color, token), n) in fields.into_iter().zip(native) {
                    let at_cap = n.alpha(colors::ROW_SELECTION_ALPHA_CAP);
                    assert_eq!(
                        color, at_cap,
                        "{what}: {name} is not the native colour at the cap"
                    );
                    assert_eq!(
                        token,
                        ThemeToken::from(at_cap),
                        "{what}: the token of {name} is not the capped solid colour"
                    );
                    assert_ne!(color, n, "{what}: precondition: the cap changed {name}");
                }
                let mut restored = GpuiTheme::global(cx).clone();
                assert!(
                    colors::restore_capped(&capped, &mut restored),
                    "{what}: the cap is recognised"
                );
                for ((name, color, token), n) in two(&restored).into_iter().zip(native) {
                    assert_eq!(color, n, "{what}: {name} is not restored");
                    assert_eq!(
                        token,
                        ThemeToken::from(n),
                        "{what}: the token of {name} is not restored"
                    );
                }
            });
        }
        Ok(())
    }
}

/// Sequence (a): a switch either way leaves the two native, with their
/// tokens, in two deliveries, and `selection` the native colour with
/// gpui-base's copies.
#[gpui::test]
fn a_mode_switch_restores_the_two_capped_colours(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (light, dark) = tahoe()?;
        let (native_light, native_dark) = (two_natives(&light)?, two_natives(&dark)?);
        let (selection_light, selection_dark) = (selection_of(&light)?, selection_of(&dark)?);
        cx.update(|cx| apply_both(&light, &dark, cx))?;
        cx.update(|cx| {
            assert_two(cx, native_dark, "after both applys");
            assert_selection(cx, selection_dark, "after both applys");
        });
        let count = cx.update(count_deliveries);
        cx.update(|cx| {
            count.set(0);
            GpuiTheme::change(ThemeMode::Light, None, cx);
        });
        cx.update(|cx| {
            assert!(!GpuiTheme::global(cx).is_dark());
            assert_two(cx, native_light, "after the switch to light");
            assert_selection(cx, selection_light, "after the switch to light");
            assert_eq!(count.get(), 2, "deliveries of the switch to light");
        });
        cx.update(|cx| {
            count.set(0);
            GpuiTheme::change(ThemeMode::Dark, None, cx);
        });
        cx.update(|cx| {
            assert!(GpuiTheme::global(cx).is_dark());
            assert_two(cx, native_dark, "after the switch back to dark");
            assert_selection(cx, selection_dark, "after the switch back to dark");
            assert_eq!(count.get(), 2, "deliveries of the switch to dark");
        });
        Ok(())
    }
}

/// Sequence (e): a `sync_system_appearance` in the update of the first
/// `apply` is restored by the delivery the deferred re-write causes.
#[gpui::test]
fn sync_system_appearance_in_the_first_applys_update_is_restored(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (light, dark) = tahoe()?;
        let native_light = two_natives(&light)?;
        let selection_light = selection_of(&light)?;
        cx.update(|cx| -> TestResult {
            assert_eq!(
                cx.window_appearance(),
                gpui::WindowAppearance::Light,
                "precondition: the test platform reports a light appearance"
            );
            apply_both(&light, &dark, cx)?;
            GpuiTheme::sync_system_appearance(None, cx);
            Ok(())
        })?;
        cx.update(|cx| {
            assert!(!GpuiTheme::global(cx).is_dark());
            assert_two(cx, native_light, "after the same-update sync");
            assert_selection(cx, selection_light, "after the same-update sync");
        });
        Ok(())
    }
}

/// A rebuild merged into the notification of the observer's own write is
/// restored: the restore runs before the `reapplying` branch.
#[gpui::test]
fn a_rebuild_merged_into_the_observers_own_notification_is_restored(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (light, dark) = tahoe()?;
        let native_light = two_natives(&light)?;
        let selection_light = selection_of(&light)?;
        cx.update(|cx| apply_both(&light, &dark, cx))?;
        cx.update(|cx| {
            let _ = gpui_base::Theme::global_mut(cx);
            cx.defer(|cx| GpuiTheme::change(ThemeMode::Light, None, cx));
        });
        cx.update(|cx| {
            assert_two(cx, native_light, "after the merged rebuild");
            assert_selection(cx, selection_light, "after the merged rebuild");
        });
        Ok(())
    }
}

/// Sequence (b): a value of the application's own stays through the
/// delivery its write causes, is replaced by the next rebuild, and stays
/// when written again in the update of the switch.
#[gpui::test]
fn an_applications_own_value_survives_the_delivery_after_its_write(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (light, dark) = tahoe()?;
        let (native_light, native_dark) = (two_natives(&light)?, two_natives(&dark)?);
        let [dark_list, dark_table] = native_dark;
        let (selection_light, dark_selection) = (selection_of(&light)?, selection_of(&dark)?);
        cx.update(|cx| apply_both(&light, &dark, cx))?;
        let count = cx.update(count_deliveries);
        let own = dark_table.alpha(0.25);
        let assert_own = |cx: &App, what: &str| {
            let styled = GpuiTheme::global(cx);
            assert_eq!(styled.colors.table_active, own, "table_active, {what}");
            assert_eq!(
                styled.tokens.table_active,
                ThemeToken::from(own),
                "the token of table_active, {what}"
            );
            assert_eq!(styled.colors.selection, dark_selection, "selection, {what}");
            assert_eq!(styled.colors.list_active, dark_list, "list_active, {what}");
        };
        cx.update(|cx| {
            count.set(0);
            GpuiTheme::update(cx, |t| t.table_active = t.table_active.alpha(0.25));
        });
        cx.update(|cx| {
            assert_own(cx, "after the application's write");
            assert_eq!(count.get(), 2, "deliveries of the application's write");
        });
        cx.update(|cx| GpuiTheme::change(ThemeMode::Light, None, cx));
        cx.update(|cx| {
            assert_two(cx, native_light, "after the switch to light");
            assert_selection(cx, selection_light, "after the switch to light");
        });
        cx.update(|cx| {
            GpuiTheme::change(ThemeMode::Dark, None, cx);
            GpuiTheme::update(cx, |t| t.table_active = t.table_active.alpha(0.25));
        });
        cx.update(|cx| assert_own(cx, "written again in the update of the switch"));
        Ok(())
    }
}

/// Sequence (c): a value equal to the capped native colour cannot be told
/// from the cap and is replaced.
#[gpui::test]
fn a_value_equal_to_the_cap_is_replaced(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (light, dark) = tahoe()?;
        let native_dark = two_natives(&dark)?;
        cx.update(|cx| apply_both(&light, &dark, cx))?;
        let count = cx.update(count_deliveries);
        cx.update(|cx| {
            count.set(0);
            GpuiTheme::update(cx, |t| {
                t.list_active = t.list_active.alpha(colors::ROW_SELECTION_ALPHA_CAP);
            });
        });
        cx.update(|cx| {
            assert_two(cx, native_dark, "after a write of the capped colour");
            assert_eq!(count.get(), 2, "deliveries of the write");
        });
        Ok(())
    }
}

/// Sequence (d), the dark variant stored: a switch to light shows what
/// upstream's switch makes, and the switch back is restored.
#[gpui::test]
fn a_mode_without_a_stored_variant_keeps_upstreams_colours_dark_stored(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (_, dark) = tahoe()?;
        let native_dark = two_natives(&dark)?;
        let selection_dark = selection_of(&dark)?;
        cx.update(|cx| apply(&dark, cx))?;
        let expected = cx.update(|cx| {
            let mut probe = GpuiTheme::global(cx).clone();
            let cfg = probe.light_theme.clone();
            probe.apply_config(&cfg);
            GpuiTheme::change(ThemeMode::Light, None, cx);
            selection_and_two(&probe)
        });
        let [(_, expected_selection, _), _, _] = expected;
        cx.update(|cx| {
            for ((name, color, token), (_, want, want_token)) in
                selection_and_two(GpuiTheme::global(cx))
                    .into_iter()
                    .zip(expected)
            {
                assert_eq!(color, want, "{name} is not upstream's");
                assert_eq!(token, want_token, "the token of {name} is not upstream's");
            }
            assert_eq!(
                gpui_base::Theme::global(cx).tokens.colors.selection,
                expected_selection,
                "gpui-base's selection token"
            );
            assert_eq!(
                gpui_base::text::editor_host::RenderContext::from_app(cx)
                    .style()
                    .selection(),
                expected_selection,
                "the text view's selection"
            );
        });
        cx.update(|cx| GpuiTheme::change(ThemeMode::Dark, None, cx));
        cx.update(|cx| {
            assert_two(cx, native_dark, "after the switch back to dark");
            assert_selection(cx, selection_dark, "after the switch back to dark");
        });
        Ok(())
    }
}

/// Sequence (d), the light variant stored: a switch to dark installs the
/// empty light config, and `selection` and the two keep upstream's colours.
#[gpui::test]
fn a_mode_without_a_stored_variant_keeps_upstreams_colours_light_stored(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (light, _) = tahoe()?;
        let [list_light, table_light] = two_natives(&light)?;
        let native_light = [selection_of(&light)?, list_light, table_light];
        cx.update(|cx| apply(&light, cx))?;
        let expected = cx.update(|cx| {
            let mut probe = GpuiTheme::global(cx).clone();
            let cfg = probe.dark_theme.clone();
            probe.apply_config(&cfg);
            let expected = selection_and_two(&probe);
            for ((name, color, _), (n, cap)) in expected
                .into_iter()
                .zip(native_light.into_iter().zip([0.3, 0.2, 0.2]))
            {
                assert_ne!(
                    color,
                    n.alpha(cap),
                    "precondition: upstream's {name} is not the light native at its cap"
                );
            }
            GpuiTheme::change(ThemeMode::Dark, None, cx);
            expected
        });
        cx.update(|cx| {
            assert!(
                !GpuiTheme::global(cx).is_dark(),
                "the empty config is a light one"
            );
            for ((name, color, token), (_, want, want_token)) in
                selection_and_two(GpuiTheme::global(cx))
                    .into_iter()
                    .zip(expected)
            {
                assert_eq!(color, want, "{name} is not upstream's");
                assert_eq!(token, want_token, "the token of {name} is not upstream's");
            }
        });
        Ok(())
    }
}

/// The `reapplying` flag cannot tell the observer's own notification from a
/// rebuild another effect performs before that notification is delivered:
/// GPUI merges the two (v0.5.8 spec §3.3, limit). The observer therefore repairs
/// the handle colours when they no longer hold the native values. The
/// deferred rebuild below is a bare `sync_base`, which applies no config
/// and so caps neither `list_active` nor `table_active`: the
/// delivery reaches the `reapplying` branch, and without that repair it
/// would leave upstream's `drag_border` in `active_handle`. (A merged
/// `Theme::change`, which caps them, is answered by the restore before
/// that branch: `a_rebuild_merged_into_the_observers_own_notification_is_restored`.)
#[gpui::test]
fn observer_repairs_a_rebuild_merged_into_its_own_notification(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let r = observer_theme()?;
        let (_, active) = handles(&r)?;
        cx.update(|cx| apply(&r, cx))?; // observer active after this flush
        cx.update(|cx| {
            // Queue: [N_base (this write), Defer(sync_base)]. The observer
            // answers N_base with a marked write whose notification lands after
            // the deferred rebuild; the rebuild's own notification is
            // deduplicated.
            let _ = gpui_base::Theme::global_mut(cx);
            cx.defer(GpuiTheme::sync_base);
        });
        cx.update(|cx| {
            assert_eq!(
                gpui_base::Theme::global(cx).resizable.active_handle,
                Some(active),
                "the observer repaired the rebuild that its own notification had absorbed"
            );
        });
        Ok(())
    }
}

/// §3.3 step 2: with no stored variant for the new mode, colours come from
/// the styled theme (upstream's own projection) and nothing panics.
#[gpui::test]
fn apply_without_stored_variant_falls_back(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let r = observer_theme()?; // stores dark only
        cx.update(|cx| apply(&r, cx))?;
        cx.update(|cx| GpuiTheme::change(ThemeMode::Light, None, cx));
        cx.update(|cx| -> TestResult {
            let nt = cx.native_theme().ok_or("installed by apply")?;
            assert!(nt.resolved(cx).is_none(), "no light variant was stored");
            let styled = GpuiTheme::global(cx);
            let base = gpui_base::Theme::global(cx);
            assert_eq!(base.resizable.handle, Some(styled.border));
            assert_eq!(base.resizable.active_handle, Some(styled.drag_border));
            Ok(())
        })
    }
}

/// A bundled preset whose light and dark schemes resolve to different
/// window fills, each scheme resolved, dark first.
fn preset_with_two_variants() -> TestResult<(ResolvedTheme, ResolvedTheme)> {
    for &preset in Preset::ALL {
        let dark = resolved(preset, &ThemeContext::dark());
        let light = resolved(preset, &ThemeContext::light());
        if window_fill(&dark)? != window_fill(&light)? {
            return Ok((dark, light));
        }
    }
    Err("no preset with distinct light and dark variants".into())
}

/// D34: once both variants are applied, upstream's `Theme::change` reproduces
/// the native palette of either mode through the installed `ThemeConfig`.
#[gpui::test]
fn apply_installs_configs_for_both_variants(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (dark, light) = preset_with_two_variants()?;
        let background = window_fill(&dark)?;
        let primary = fill(
            &dark.button.body(ButtonQuery::primary()),
            "button.body(NONE; variant=Primary).fill",
        )?;
        cx.update(|cx| -> TestResult {
            apply(&dark, cx)?;
            apply(&light, cx)?; // light is current; the dark config must survive
            GpuiTheme::change(ThemeMode::Dark, None, cx);
            Ok(())
        })?;
        cx.update(|cx| {
            let styled = GpuiTheme::global(cx);
            assert!(styled.is_dark());
            // Hex comparison: the config round trip is exact for 8-bit colours.
            assert_eq!(
                colors::hsla_to_hex(styled.background),
                colors::hsla_to_hex(background)
            );
            assert_eq!(
                colors::hsla_to_hex(styled.button_primary),
                colors::hsla_to_hex(primary),
                "button_* fields survive the config round trip"
            );
            // D41: the config carries the mode's default highlighter style, so the
            // switch to dark also switched code highlighting.
            assert_eq!(styled.highlight_theme.appearance, ThemeMode::Dark);
            assert!(cx.native_theme().and_then(|t| t.resolved(cx)).is_some());
        });
        Ok(())
    }
}

/// A runtime preference change after `apply` of a 0.8.0 theme stores the
/// preferences and forwards their reduced motion, and the stored theme
/// survives it.
#[gpui::test]
fn apply_accessibility_keeps_the_stored_next_variant(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let r = mocha();
        cx.update(|cx| apply(&r, cx))?;
        let mut scaled = AccessibilityPreferences::default();
        scaled.text_scaling_factor = 1.5;
        scaled.reduce_motion = true;
        cx.update(|cx| apply_accessibility(&scaled, cx));
        cx.update(|cx| -> TestResult {
            assert!(cx.reduce_motion());
            let nt = cx.native_theme().ok_or("installed")?;
            assert_eq!(nt.accessibility().text_scaling_factor, 1.5);
            assert!(
                nt.resolved(cx).is_some(),
                "the stored variant survives the preference change"
            );
            Ok(())
        })
    }
}

/// kde-breeze, adwaita and macos-monterey, light, the last two without their
/// tool tip's way from control to control, adwaita without the time it stays
/// after the pointer has left and the last without its delay: a theme that
/// states `timings.tooltip_show_ms`, a second that states another
/// and nothing beside it, and one that states none.
fn tooltip_delay_themes() -> [ResolvedTheme; 3] {
    let light = ThemeContext::light();
    let (breeze, mut adwaita, mut monterey) = (
        resolved(Preset::KdeBreeze, &light),
        resolved(Preset::Adwaita, &light),
        resolved(Preset::MacosMonterey, &light),
    );
    assert_eq!(breeze.timings.tooltip_show_ms, Some(700), "precondition");
    assert_eq!(adwaita.timings.tooltip_show_ms, Some(500), "precondition");
    adwaita.tooltip.glides = None;
    adwaita.timings.tooltip_linger_ms = None;
    monterey.timings.tooltip_show_ms = None;
    monterey.tooltip.glides = None;
    [breeze, adwaita, monterey]
}

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// kde-breeze's three values of `TooltipDefaults` (platform-facts, K82, K98
/// and K97): shown after 700 ms, gone 300 ms after the pointer has left, and
/// jumping to the next control.
fn breezes_tooltip() -> gpui_base::TooltipDefaults {
    gpui_base::TooltipDefaults::new()
        .with_show_delay(ms(700))
        .with_grace_period(ms(300))
        .with_move_transition(false)
}

/// GPUI Kit 0.7.3 spec §7.4: the theme's delay becomes the application-wide
/// `TooltipDefaults` show delay; the grace period and the move transition,
/// which the theme here does not state, stay gpui-base's.
#[gpui::test]
fn a_stated_tooltip_delay_is_installed(cx: &mut TestAppContext) {
    let [_, adwaita, _] = tooltip_delay_themes();
    assert_eq!(adwaita.timings.tooltip_linger_ms, None, "precondition");
    assert_eq!(adwaita.tooltip.glides, None, "precondition");
    let ran = cx.update(|cx| -> TestResult {
        gpui_base::TooltipDefaults::new()
            .with_show_delay(ms(250))
            .install(cx);
        apply(&adwaita, cx)?;
        assert_eq!(
            gpui_base::TooltipDefaults::global(cx),
            gpui_base::TooltipDefaults::new().with_show_delay(ms(500))
        );
        Ok(())
    });
    passes(ran);
}

/// G15: a theme that states how long a tooltip lingers and whether it glides
/// installs both beside the delay, and the application's own three come back
/// under a theme that states none of them.
#[gpui::test]
fn the_tooltip_defaults_follow_the_theme_and_come_back(cx: &mut TestAppContext) {
    let [breeze, _, monterey] = tooltip_delay_themes();
    assert_eq!(monterey.timings.tooltip_linger_ms, None, "precondition");
    assert_eq!(monterey.tooltip.glides, None, "precondition");
    let own = gpui_base::TooltipDefaults::new()
        .with_show_delay(ms(250))
        .with_grace_period(ms(80));
    assert!(own.move_transition(), "precondition");
    let ran = cx.update(|cx| -> TestResult {
        own.install(cx);
        apply(&breeze, cx)?;
        assert_eq!(gpui_base::TooltipDefaults::global(cx), breezes_tooltip());
        apply(&monterey, cx)?;
        assert_eq!(gpui_base::TooltipDefaults::global(cx), own);
        Ok(())
    });
    passes(ran);
}

/// Review Focus 2: a theme without the field keeps the toolkit's delay.
#[gpui::test]
fn a_theme_without_a_delay_keeps_the_toolkits(cx: &mut TestAppContext) {
    let [_, _, monterey] = tooltip_delay_themes();
    let ran = cx.update(|cx| -> TestResult {
        apply(&monterey, cx)?;
        assert_eq!(
            gpui_base::TooltipDefaults::global(cx),
            gpui_base::TooltipDefaults::new()
        );
        Ok(())
    });
    passes(ran);
}

/// Review Focus 3: from a theme that states a delay to one that does not,
/// the delay goes back to gpui-base's 500 ms where the application set
/// none.
#[gpui::test]
fn a_switch_to_a_theme_without_a_delay_restores_the_default(cx: &mut TestAppContext) {
    let [breeze, adwaita, monterey] = tooltip_delay_themes();
    let ran = cx.update(|cx| -> TestResult {
        apply(&breeze, cx)?;
        assert_eq!(gpui_base::TooltipDefaults::global(cx).show_delay(), ms(700));
        apply(&monterey, cx)?;
        assert_eq!(gpui_base::TooltipDefaults::global(cx).show_delay(), ms(500));
        apply(&breeze, cx)?;
        apply(&adwaita, cx)?;
        apply(&monterey, cx)?;
        assert_eq!(gpui_base::TooltipDefaults::global(cx).show_delay(), ms(500));
        Ok(())
    });
    passes(ran);
}

/// Review Focus 3 and 6: the delay and grace period the application
/// installed before the first apply. A theme that states only a delay
/// replaces the application's delay and keeps its grace period; a theme
/// without one brings the application's delay back.
#[gpui::test]
fn the_applications_defaults_installed_first_are_kept(cx: &mut TestAppContext) {
    let [_, adwaita, monterey] = tooltip_delay_themes();
    let own = gpui_base::TooltipDefaults::new()
        .with_show_delay(ms(250))
        .with_grace_period(ms(80));
    let ran = cx.update(|cx| -> TestResult {
        own.install(cx);
        apply(&monterey, cx)?;
        assert_eq!(gpui_base::TooltipDefaults::global(cx), own);
        apply(&adwaita, cx)?;
        assert_eq!(
            gpui_base::TooltipDefaults::global(cx),
            own.with_show_delay(ms(500))
        );
        apply(&monterey, cx)?;
        assert_eq!(gpui_base::TooltipDefaults::global(cx), own);
        Ok(())
    });
    passes(ran);
}

/// Review Focus 3 and 6: a delay the application sets between two
/// applies is its own from then on, and outlives a later theme's delay.
#[gpui::test]
fn a_delay_the_application_sets_between_applies_is_kept(cx: &mut TestAppContext) {
    let [breeze, adwaita, monterey] = tooltip_delay_themes();
    let ran = cx.update(|cx| -> TestResult {
        apply(&breeze, cx)?;
        gpui_base::TooltipDefaults::global(cx)
            .with_show_delay(ms(900))
            .with_grace_period(ms(40))
            .install(cx);
        apply(&monterey, cx)?;
        // The move transition was the theme's, so gpui-base's is back.
        let own = gpui_base::TooltipDefaults::new()
            .with_show_delay(ms(900))
            .with_grace_period(ms(40));
        assert_eq!(gpui_base::TooltipDefaults::global(cx), own);
        apply(&adwaita, cx)?;
        assert_eq!(
            gpui_base::TooltipDefaults::global(cx),
            own.with_show_delay(ms(500))
        );
        apply(&monterey, cx)?;
        assert_eq!(gpui_base::TooltipDefaults::global(cx), own);
        Ok(())
    });
    passes(ran);
}

/// kde-breeze's two schemes, dark first.
fn breeze_pair() -> (ResolvedTheme, ResolvedTheme) {
    (
        resolved(Preset::KdeBreeze, &ThemeContext::dark()),
        resolved(Preset::KdeBreeze, &ThemeContext::light()),
    )
}

/// An upstream mode switch (`Theme::change`, which ends in a rebuild of
/// gpui-base's theme) installs the new mode's variant's delay, so a theme
/// whose two variants state different delays does not keep the previous
/// mode's.
#[gpui::test]
fn an_upstream_mode_switch_installs_that_variants_delay(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (dark, mut light) = breeze_pair();
        assert_eq!(dark.timings.tooltip_show_ms, Some(700), "precondition");
        light.timings.tooltip_show_ms = Some(300);
        cx.update(|cx| -> TestResult {
            apply(&dark, cx)?;
            apply(&light, cx)?;
            assert!(!GpuiTheme::global(cx).is_dark());
            assert_eq!(gpui_base::TooltipDefaults::global(cx).show_delay(), ms(300));
            Ok(())
        })?;
        cx.update(|cx| GpuiTheme::change(ThemeMode::Dark, None, cx));
        cx.update(|cx| {
            assert!(GpuiTheme::global(cx).is_dark());
            assert_eq!(
                gpui_base::TooltipDefaults::global(cx).show_delay(),
                ms(700),
                "the dark variant's delay after the switch"
            );
            GpuiTheme::change(ThemeMode::Light, None, cx);
        });
        cx.update(|cx| {
            assert_eq!(
                gpui_base::TooltipDefaults::global(cx).show_delay(),
                ms(300),
                "the light variant's delay after the switch back"
            );
        });
        Ok(())
    }
}

/// An upstream mode switch to a variant that states no delay brings the
/// application's own delay back: a variant of the same theme, and the
/// unstored mode of a theme applied in one variant after another theme
/// (M6-02).
#[gpui::test]
fn the_applications_delay_survives_a_mode_switch_to_a_variant_without_one(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (dark, mut light) = breeze_pair();
        assert_eq!(dark.timings.tooltip_show_ms, Some(700), "precondition");
        light.timings.tooltip_show_ms = None;
        light.timings.tooltip_linger_ms = None;
        light.tooltip.glides = None;
        let [_, _, monterey] = tooltip_delay_themes();
        assert_ne!(monterey.name, dark.name, "precondition: another theme");
        let own = gpui_base::TooltipDefaults::new().with_show_delay(ms(250));
        cx.update(|cx| -> TestResult {
            own.install(cx);
            apply(&dark, cx)?;
            apply(&light, cx)?;
            assert_eq!(gpui_base::TooltipDefaults::global(cx), own);
            Ok(())
        })?;
        cx.update(|cx| GpuiTheme::change(ThemeMode::Dark, None, cx));
        cx.update(|cx| {
            assert_eq!(gpui_base::TooltipDefaults::global(cx), breezes_tooltip());
            GpuiTheme::change(ThemeMode::Light, None, cx);
        });
        cx.update(|cx| {
            assert_eq!(
                gpui_base::TooltipDefaults::global(cx),
                own,
                "the light variant states no delay"
            );
            GpuiTheme::change(ThemeMode::Dark, None, cx);
        });
        cx.update(|cx| -> TestResult {
            apply(&monterey, cx)?;
            assert_eq!(gpui_base::TooltipDefaults::global(cx), own);
            GpuiTheme::change(ThemeMode::Dark, None, cx);
            Ok(())
        })?;
        cx.update(|cx| {
            assert_eq!(
                gpui_base::TooltipDefaults::global(cx),
                own,
                "macOS Monterey stores no dark variant, and KDE Breeze's is gone"
            );
        });
        Ok(())
    }
}

/// The durations of the styled theme's motion the connector writes.
fn durations(cx: &App) -> [Duration; 2] {
    let motion = &GpuiTheme::global(cx).motion;
    [motion.duration_fast, motion.duration_normal]
}

/// G15: `apply` writes two of gpui-component's motion tokens from
/// `motion_tokens` (platform-facts, K49 and K60) and no other, an upstream
/// mode switch installs the other variant's, and a theme that states none
/// brings the application's own back.
#[gpui::test]
fn apply_writes_the_two_durations_and_keeps_components_curves(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (dark, mut light) = breeze_pair();
        let Some(fast) = light.motion_tokens.fast.as_mut() else {
            return Err("precondition: kde-breeze states motion_tokens.fast".into());
        };
        fast.duration_ms = 60;
        light.motion_tokens.standard = None;
        let mut none = light.clone();
        none.motion_tokens.fast = None;
        let own = [ms(90), ms(170)];
        // Everything of the tokens but the two, as their `Debug` writes it:
        // the curves and springs have no equality of their own.
        let others = |cx: &App| {
            let mut motion = GpuiTheme::global(cx).motion.clone();
            motion.duration_fast = Duration::ZERO;
            motion.duration_normal = Duration::ZERO;
            format!("{motion:?}")
        };
        let before = cx.update(|cx| -> TestResult<String> {
            gpui_component::init(cx);
            let motion = &mut GpuiTheme::global_mut(cx).motion;
            [motion.duration_fast, motion.duration_normal] = own;
            motion.duration_slow = ms(310);
            let before = others(cx);
            apply(&light, cx)?;
            assert_eq!(durations(cx), [ms(60), own[1]], "standard is unstated");
            apply(&dark, cx)?;
            assert_eq!(durations(cx), [ms(100), ms(200)]);
            assert_eq!(others(cx), before);
            GpuiTheme::change(ThemeMode::Light, None, cx);
            Ok(before)
        })?;
        cx.update(|cx| {
            assert_eq!(durations(cx), [ms(60), own[1]], "the light variant's");
            GpuiTheme::change(ThemeMode::Dark, None, cx);
        });
        cx.update(|cx| -> TestResult {
            assert_eq!(durations(cx), [ms(100), ms(200)], "the dark variant's");
            apply(&none, cx)?;
            assert_eq!(durations(cx), own, "the application's own");
            GpuiTheme::global_mut(cx).motion.duration_fast = ms(33);
            apply(&dark, cx)?;
            apply(&none, cx)?;
            assert_eq!(durations(cx), [ms(33), own[1]], "set between two applies");
            assert_eq!(others(cx), before);
            Ok(())
        })
    }
}

/// The plot motion gpui-component projects onto gpui-base is made of
/// `duration_fast`, so it follows the theme's after `apply` and after an
/// upstream mode switch, which leaves gpui-base's overrides of the connector
/// in place.
#[gpui::test]
fn the_durations_reach_gpui_base_after_a_mode_switch(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (dark, mut light) = breeze_pair();
        light.motion_tokens.fast = None;
        let plot = |cx: &App| {
            let base = gpui_base::Theme::global(cx);
            format!("{:?}", base.plot.motion().pointer())
        };
        let (of_dark, of_light) = cx.update(|cx| -> TestResult<(String, String)> {
            apply(&light, cx)?;
            let of_light = plot(cx);
            apply(&dark, cx)?;
            Ok((plot(cx), of_light))
        })?;
        assert_ne!(of_dark, of_light, "the plot's motion reads the duration");
        cx.update(|cx| GpuiTheme::change(ThemeMode::Light, None, cx));
        cx.update(|cx| {
            assert_eq!(plot(cx), of_light);
            GpuiTheme::change(ThemeMode::Dark, None, cx);
        });
        cx.update(|cx| -> TestResult {
            assert_eq!(plot(cx), of_dark);
            let (handle, active) = handles(&dark)?;
            let base = gpui_base::Theme::global(cx);
            assert_eq!(
                (base.resizable.handle, base.resizable.active_handle),
                (Some(handle), Some(active))
            );
            Ok(())
        })
    }
}

/// Backlog 5034: the application's own choice of motion, made through the
/// connector, wins over the theme's request, which is heeded again once the
/// choice is handed back.
#[gpui::test]
fn set_motion_preference_allow_wins_over_a_reduce_request(cx: &mut TestAppContext) {
    use gpui_base::ReduceMotionPreference::{Allow, Reduce, System};
    cx.update(|cx| {
        apply_accessibility(&reduced(true), cx);
        assert!(cx.reduce_motion(), "precondition");
        crate::set_motion_preference(Allow, cx);
        assert!(!cx.reduce_motion(), "allowed over the standing request");
        apply_accessibility(&reduced(true), cx);
        assert!(!cx.reduce_motion(), "and over a later one");
        crate::set_motion_preference(Reduce, cx);
        assert!(cx.reduce_motion());
        apply_accessibility(&reduced(false), cx);
        assert!(cx.reduce_motion(), "kept without a request");
        crate::set_motion_preference(Allow, cx);
        assert!(!cx.reduce_motion());
        crate::set_motion_preference(System, cx);
        assert!(!cx.reduce_motion(), "nothing asks for less");
        apply_accessibility(&reduced(true), cx);
        assert!(cx.reduce_motion(), "the request is heeded again");
        crate::set_motion_preference(System, cx);
        apply_accessibility(&reduced(false), cx);
        assert!(!cx.reduce_motion(), "and withdrawn");
    });
}

/// A choice handed back while the theme's preferences ask for less motion:
/// the request stands at once, with no further `apply`.
#[gpui::test]
fn a_choice_handed_back_leaves_the_themes_request(cx: &mut TestAppContext) {
    use gpui_base::ReduceMotionPreference::{Allow, System};
    let r = resolved(
        Preset::KdeBreeze,
        &ThemeContext::dark().with_motion(MotionPreference::Reduced),
    );
    let ran = cx.update(|cx| -> TestResult {
        crate::set_motion_preference(Allow, cx);
        apply(&r, cx)?;
        assert!(!cx.reduce_motion(), "chosen before the first apply");
        crate::set_motion_preference(System, cx);
        assert!(cx.reduce_motion());
        Ok(())
    });
    passes(ran);
}

/// M6-01: `notification`, `list`, `sheet` and `motion` are the
/// application's settings, not theme data, so `apply` and
/// `apply_accessibility` keep the values the application set, as
/// upstream's own `Theme::change` does. Of `motion`, `duration_slow` stands
/// for what the theme does not state
/// ([`apply_writes_the_two_durations_and_keeps_components_curves`]).
#[gpui::test]
fn apply_keeps_the_applications_own_settings(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let r = Theme::preset(Preset::KdeBreeze)
            .with_palette(Palette::nord())
            .resolve(&ThemeContext::dark());
        let theme = to_theme(&r)?;
        assert_ne!(theme.sheet.margin_top, px(40.), "precondition");
        assert_ne!(theme.notification.max_items, 3, "precondition");
        assert!(theme.list.active_highlight, "precondition");
        assert_ne!(theme.motion.duration_slow, Duration::ZERO, "precondition");
        let assert_kept = |cx: &App| {
            let styled = GpuiTheme::global(cx);
            assert_eq!(styled.sheet.margin_top, px(40.));
            assert_eq!(styled.notification.max_items, 3);
            assert!(!styled.list.active_highlight);
            assert_eq!(styled.motion.duration_slow, Duration::ZERO);
        };
        cx.update(|cx| -> TestResult {
            gpui_component::init(cx);
            let styled = GpuiTheme::global_mut(cx);
            styled.sheet.margin_top = px(40.);
            styled.notification.max_items = 3;
            styled.list.active_highlight = false;
            styled.motion.duration_slow = Duration::ZERO;
            apply(&r, cx)?;
            assert_kept(cx);
            let mut scaled = AccessibilityPreferences::default();
            scaled.text_scaling_factor = 1.5;
            apply_accessibility(&scaled, cx);
            assert_kept(cx);
            Ok(())
        })
    }
}

/// adwaita and macos-monterey, light, the second without its caret's blink:
/// a theme that states a blink with a time-out, and one that states none.
fn caret_blink_themes() -> [ResolvedTheme; 2] {
    let light = ThemeContext::light();
    let adwaita = resolved(Preset::Adwaita, &light);
    let mut monterey = resolved(Preset::MacosMonterey, &light);
    monterey.caret.blink_on_ms = None;
    monterey.caret.blink_off_ms = None;
    assert_eq!(adwaita.caret.blink_on_ms, Some(600), "precondition");
    assert_eq!(adwaita.caret.blink_off_ms, Some(600), "precondition");
    assert_eq!(adwaita.caret.blink_timeout_ms, Some(10000), "precondition");
    [adwaita, monterey]
}

fn adwaitas_blink() -> CursorBlink {
    CursorBlink::blinking(ms(600)).with_idle_timeout(ms(10000))
}

/// The styled theme's `cursor_blink` and gpui-base's copy of it, which
/// `sync_base` fills.
fn assert_blink(cx: &App, expected: CursorBlink, context: &str) {
    assert_eq!(
        GpuiTheme::global(cx).cursor_blink,
        expected,
        "the styled theme's blink, {context}"
    );
    assert_eq!(
        gpui_base::Theme::global(cx).cursor_blink,
        expected,
        "gpui-base's blink, {context}"
    );
}

/// The application's own blink, set through `Theme::update`.
fn set_application_blink(blink: CursorBlink, cx: &mut App) {
    if !cx.has_global::<GpuiTheme>() {
        gpui_component::init(cx);
    }
    GpuiTheme::update(cx, |theme| theme.cursor_blink = blink);
}

/// Rationale B5: the theme's caret blink becomes `cursor_blink`.
#[gpui::test]
fn apply_installs_the_themes_caret_blink(cx: &mut TestAppContext) {
    let [adwaita, _] = caret_blink_themes();
    let ran = cx.update(|cx| -> TestResult {
        apply(&adwaita, cx)?;
        assert_blink(cx, adwaitas_blink(), "after adwaita");
        Ok(())
    });
    passes(ran);
}

/// Rationale B5: a theme without a blink brings back the application's,
/// set before the first `apply`, or upstream's default where it set none.
#[gpui::test]
fn a_theme_without_a_blink_brings_back_the_applications(
    cx: &mut TestAppContext,
    fresh: &mut TestAppContext,
) {
    let [adwaita, monterey] = caret_blink_themes();
    let ran = cx.update(|cx| -> TestResult {
        set_application_blink(CursorBlink::steady(), cx);
        apply(&adwaita, cx)?;
        assert_blink(cx, adwaitas_blink(), "after adwaita");
        apply(&monterey, cx)?;
        assert_blink(
            cx,
            CursorBlink::steady(),
            "the application's, after monterey",
        );
        Ok(())
    });
    passes(ran);
    let ran = fresh.update(|cx| -> TestResult {
        apply(&adwaita, cx)?;
        apply(&monterey, cx)?;
        assert_blink(cx, CursorBlink::default(), "upstream's, after monterey");
        Ok(())
    });
    passes(ran);
}

/// Rationale B5: a blink the application sets between two applies is its
/// own from then on, and outlives a later theme's blink.
#[gpui::test]
fn a_blink_the_application_sets_between_applies_is_its_own(cx: &mut TestAppContext) {
    let [adwaita, monterey] = caret_blink_themes();
    let ran = cx.update(|cx| -> TestResult {
        apply(&adwaita, cx)?;
        set_application_blink(CursorBlink::steady(), cx);
        apply(&monterey, cx)?;
        assert_blink(cx, CursorBlink::steady(), "after monterey");
        apply(&adwaita, cx)?;
        assert_blink(cx, adwaitas_blink(), "after adwaita");
        apply(&monterey, cx)?;
        assert_blink(cx, CursorBlink::steady(), "after monterey again");
        Ok(())
    });
    passes(ran);
}

/// The limit the docs state: the blink is told apart by value, so an
/// application blink equal to the one the connector last wrote is taken
/// for the connector's, and a later theme without a blink brings back the
/// application's earlier one.
#[gpui::test]
fn an_application_blink_equal_to_the_connectors_is_taken_for_the_connectors(
    cx: &mut TestAppContext,
) {
    let [adwaita, monterey] = caret_blink_themes();
    let ran = cx.update(|cx| -> TestResult {
        set_application_blink(CursorBlink::steady(), cx);
        apply(&adwaita, cx)?;
        set_application_blink(adwaitas_blink(), cx);
        apply(&monterey, cx)?;
        assert_blink(cx, CursorBlink::steady(), "the application's earlier blink");
        Ok(())
    });
    passes(ran);
}

#[gpui::test]
fn apply_accessibility_leaves_the_caret_blink(cx: &mut TestAppContext) {
    let [adwaita, _] = caret_blink_themes();
    let ran = cx.update(|cx| -> TestResult {
        apply(&adwaita, cx)?;
        set_application_blink(CursorBlink::steady(), cx);
        let mut scaled = AccessibilityPreferences::default();
        scaled.text_scaling_factor = 1.5;
        apply_accessibility(&scaled, cx);
        assert_blink(cx, CursorBlink::steady(), "after apply_accessibility");
        Ok(())
    });
    passes(ran);
}

/// An upstream mode switch keeps the blink of the variant `apply`
/// installed; the next `apply` installs its own variant's.
#[gpui::test]
fn a_mode_switch_keeps_the_applied_variants_blink(cx: &mut TestAppContext) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let (mut dark, mut light) = breeze_pair();
        assert_eq!(dark.caret.blink_on_ms, Some(500), "precondition");
        assert_eq!(dark.caret.blink_off_ms, Some(500), "precondition");
        // The dark variant's blink differs from `CursorBlink::default()`, so
        // the last step fails where `apply` brings the application's back.
        dark.caret.blink_timeout_ms = Some(10000);
        light.caret.blink_off_ms = Some(0);
        cx.update(|cx| -> TestResult {
            apply(&dark, cx)?;
            apply(&light, cx)?;
            assert!(!GpuiTheme::global(cx).is_dark());
            assert_blink(cx, CursorBlink::steady(), "the light variant's");
            Ok(())
        })?;
        cx.update(|cx| GpuiTheme::change(ThemeMode::Dark, None, cx));
        cx.update(|cx| -> TestResult {
            assert!(GpuiTheme::global(cx).is_dark());
            assert_blink(
                cx,
                CursorBlink::steady(),
                "the applied light variant's, after the switch to dark",
            );
            apply(&dark, cx)?;
            assert_blink(
                cx,
                CursorBlink::blinking(ms(500)).with_idle_timeout(ms(10000)),
                "the dark variant's",
            );
            Ok(())
        })
    }
}

/// M6-02: a one-variant `apply` of another theme drops the variant an
/// earlier theme stored for the other mode, so a `Theme::change` to that
/// mode shows upstream's built-in palette, not the earlier theme's. The
/// unstored config is `ThemeConfig::default()`, a light one: a change to
/// an unstored dark mode keeps the window light (gpui-component
/// src/theme/schema.rs:1135), as the `apply` doc says.
#[gpui::test]
fn a_one_variant_apply_of_another_theme_drops_the_earlier_themes_other_mode(
    cx: &mut TestAppContext,
) {
    passes(run(cx));
    fn run(cx: &mut TestAppContext) -> TestResult {
        let breeze = resolved(Preset::KdeBreeze, &ThemeContext::light());
        let mocha = mocha();
        let (breeze_theme, mocha_theme) = (to_theme(&breeze)?, to_theme(&mocha)?);
        assert!(
            !breeze_theme.is_dark() && mocha_theme.is_dark(),
            "precondition"
        );
        assert_ne!(
            breeze_theme.theme_name(),
            mocha_theme.theme_name(),
            "precondition"
        );
        let upstream_light = colors::hsla_to_hex(ThemeColor::light().background);
        for earlier in [&breeze, &mocha] {
            assert_ne!(
                colors::hsla_to_hex(window_fill(earlier)?),
                upstream_light,
                "precondition"
            );
        }
        cx.update(|cx| -> TestResult {
            apply(&breeze, cx)?;
            apply(&mocha, cx)?;
            GpuiTheme::change(ThemeMode::Light, None, cx);
            Ok(())
        })?;
        cx.update(|cx| {
            let styled = GpuiTheme::global(cx);
            assert!(!styled.is_dark());
            assert_eq!(
                colors::hsla_to_hex(styled.background),
                upstream_light,
                "upstream's light palette, not KDE Breeze's"
            );
            assert!(
                cx.native_theme().and_then(|nt| nt.resolved(cx)).is_none(),
                "no light variant of Catppuccin Mocha"
            );
        });
        cx.update(|cx| -> TestResult {
            apply(&breeze, cx)?;
            GpuiTheme::change(ThemeMode::Dark, None, cx);
            Ok(())
        })?;
        cx.update(|cx| {
            let styled = GpuiTheme::global(cx);
            assert!(!styled.is_dark(), "the unstored dark config is a light one");
            assert_eq!(
                colors::hsla_to_hex(styled.background),
                upstream_light,
                "upstream's light palette, not Catppuccin Mocha's"
            );
            assert_eq!(
                styled.theme_name().as_ref(),
                "",
                "the empty config replaced KDE Breeze's light one"
            );
            assert!(
                cx.native_theme().and_then(|nt| nt.resolved(cx)).is_some(),
                "the stored light variant is the current mode's"
            );
            GpuiTheme::change(ThemeMode::Light, None, cx);
        });
        cx.update(|cx| {
            assert_eq!(
                colors::hsla_to_hex(GpuiTheme::global(cx).background),
                upstream_light,
                "a change back to light does not bring KDE Breeze back"
            );
        });
        Ok(())
    }
}

#[test]
fn base_overrides_fallback_takes_geometry_from_the_other_variant_and_colours_from_styled()
-> TestResult {
    let r = mocha();
    let theme = to_theme(&r)?;
    let installed = Installed::of(&r, &theme)?;
    let dark = installed.scrollbar.clone();
    let nt = NativeTheme {
        dark: Some(StoredVariant {
            name: theme.theme_name().clone(),
            installed: Box::new(installed),
        }),
        ..NativeTheme::default()
    };
    let (g, resizable) =
        base_overrides_for(&nt, false, Some(&theme)).ok_or("falls back to the dark variant")?;
    assert_eq!(g.track_width, dark.track_width);
    assert_eq!(g.thumb_inset, dark.thumb_inset);
    assert_eq!(g.track, theme.scrollbar);
    assert_eq!(g.thumb_active, theme.scrollbar_thumb_hover);
    assert_eq!(resizable.handle, Some(theme.border));
    assert!(base_overrides_for(&NativeTheme::default(), false, Some(&theme)).is_none());
    Ok(())
}

/// `TextRendering` of an antialiasing and a subpixel order alone.
fn rendering(aa: Option<Antialiasing>, order: Option<SubpixelOrder>) -> TextRendering {
    TextRendering::new(aa, None, order, None, None)
}

/// G16: each answer of `typography.rendering` and gpui's mode for it: an
/// LCD order or subpixel antialiasing is `Subpixel`, unless antialiasing is
/// off, which is `Grayscale`, as greyscale antialiasing and no LCD order
/// with antialiasing on are; nothing stated is no mode.
#[test]
fn text_rendering_maps_each_answer() {
    use Antialiasing as Aa;
    use SubpixelOrder as Order;
    let cases = [
        (
            Some(Aa::Subpixel),
            Some(Order::Rgb),
            Some(TextRenderingMode::Subpixel),
        ),
        (
            Some(Aa::Grayscale),
            Some(Order::None),
            Some(TextRenderingMode::Grayscale),
        ),
        (
            Some(Aa::None),
            Some(Order::Vbgr),
            Some(TextRenderingMode::Grayscale),
        ),
        (None, None, None),
        (None, Some(Order::Bgr), Some(TextRenderingMode::Subpixel)),
        (Some(Aa::Subpixel), None, Some(TextRenderingMode::Subpixel)),
        (
            Some(Aa::Subpixel),
            Some(Order::None),
            Some(TextRenderingMode::Subpixel),
        ),
        (
            Some(Aa::Grayscale),
            Some(Order::Vrgb),
            Some(TextRenderingMode::Subpixel),
        ),
        (None, Some(Order::None), None),
    ];
    for (aa, order, mode) in cases {
        assert_eq!(
            text_rendering_mode_of(&rendering(aa, order)),
            mode,
            "antialiasing {aa:?}, order {order:?}"
        );
    }
}

/// kde-breeze light with `rendering` as its text rendering.
fn breeze_rendering(rendering: TextRendering) -> ResolvedTheme {
    let mut r = resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.typography.rendering = rendering;
    r
}

/// G16: `apply` installs the mode of the theme's stated rendering.
#[gpui::test]
fn apply_installs_the_themes_text_rendering(cx: &mut TestAppContext) {
    let grey = breeze_rendering(rendering(
        Some(Antialiasing::Grayscale),
        Some(SubpixelOrder::None),
    ));
    let ran = cx.update(|cx| -> TestResult {
        assert_eq!(cx.text_rendering_mode(), TextRenderingMode::PlatformDefault);
        apply(&grey, cx)?;
        assert_eq!(cx.text_rendering_mode(), TextRenderingMode::Grayscale);
        Ok(())
    });
    passes(ran);
}

/// windows-11 states greyscale text (windows-rows.md W-42), so `apply` takes
/// LCD colours away even where the application's own mode asks for them, in
/// either scheme.
#[gpui::test]
fn windows_11s_text_is_greyscale(cx: &mut TestAppContext) {
    let ran = cx.update(|cx| -> TestResult {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            cx.set_text_rendering_mode(TextRenderingMode::Subpixel);
            apply(&resolved(Preset::Windows11, &ctx), cx)?;
            assert_eq!(cx.text_rendering_mode(), TextRenderingMode::Grayscale);
        }
        Ok(())
    });
    passes(ran);
}

/// G16: a theme that states no rendering keeps the application's own mode,
/// set before the first `apply` or between two, and replaces only what an
/// earlier `apply` wrote.
#[gpui::test]
fn an_applications_own_text_rendering_is_kept(cx: &mut TestAppContext) {
    let unstated = breeze_rendering(TextRendering::default());
    let lcd = breeze_rendering(rendering(
        Some(Antialiasing::Subpixel),
        Some(SubpixelOrder::Rgb),
    ));
    let ran = cx.update(|cx| -> TestResult {
        cx.set_text_rendering_mode(TextRenderingMode::Grayscale);
        apply(&unstated, cx)?;
        assert_eq!(cx.text_rendering_mode(), TextRenderingMode::Grayscale);
        apply(&lcd, cx)?;
        assert_eq!(cx.text_rendering_mode(), TextRenderingMode::Subpixel);
        apply(&unstated, cx)?;
        assert_eq!(
            cx.text_rendering_mode(),
            TextRenderingMode::Grayscale,
            "the application's, after a theme that states none"
        );
        apply(&lcd, cx)?;
        cx.set_text_rendering_mode(TextRenderingMode::PlatformDefault);
        apply(&unstated, cx)?;
        assert_eq!(
            cx.text_rendering_mode(),
            TextRenderingMode::PlatformDefault,
            "the mode the application set between two applies"
        );
        Ok(())
    });
    passes(ran);
}
