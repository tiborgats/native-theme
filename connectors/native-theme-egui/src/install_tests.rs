//! §13 T5, T6, T8, T13, T14, T16, T18 and T4 (c), with the atlas's own accessors (T18 (a)
//! among them), the builder's defaults and `role_modifier`'s merge.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use crate::{
    AccessibilityPreferences, ColorMode, IconSet, LayoutTheme, ResolvedTheme, Role, RoleVariant,
    Surface, ThemeAtlas,
};
use native_theme::next::{
    Preset, ResolvedTheme as NextResolved, Scheme, Theme as NextTheme, ThemeContext, ThemePatch,
};
use native_theme::theme::Theme;

/// A bundled preset resolved for one mode, by the route the iced connector's `from_preset`
/// takes (`connectors/native-theme-iced/src/lib.rs:566-585`).
pub(crate) fn resolved(name: &str, mode: ColorMode) -> ResolvedTheme {
    Theme::preset(name)
        .unwrap()
        .into_variant(mode)
        .unwrap()
        .resolve_system()
        .unwrap()
}

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// A 0.8.0 theme resolved for each scheme, for an active and an inactive window: light, light
/// inactive, dark, dark inactive, as `next::to_theme` takes them.
pub(crate) fn next_schemes(theme: &NextTheme) -> [NextResolved; 4] {
    [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx))
}

/// A bundled preset's atlas on the 0.8.0 model: `next::to_theme` of the preset resolved for
/// each scheme, for an active and an inactive window.
pub(crate) fn next_atlas(preset: Preset) -> Result<ThemeAtlas, crate::next::Unmapped> {
    next_theme_atlas(&NextTheme::preset(preset))
}

/// [`next_atlas`] of a theme a test made.
pub(crate) fn next_theme_atlas(theme: &NextTheme) -> Result<ThemeAtlas, crate::next::Unmapped> {
    let [light, light_inactive, dark, dark_inactive] = next_schemes(theme);
    crate::next::to_theme(&light, &light_inactive, &dark, &dark_inactive)
}

/// A bundled preset's atlas on the 0.8.0 model through the builder, with the OS colour mode
/// `mode` (`NextBuilder::os_mode`, §4.3).
pub(crate) fn next_atlas_with_os_mode(
    preset: Preset,
    mode: Scheme,
) -> Result<ThemeAtlas, crate::next::Unmapped> {
    let [light, light_inactive, dark, dark_inactive] = next_schemes(&NextTheme::preset(preset));
    ThemeAtlas::next_builder(&light, &light_inactive, &dark, &dark_inactive)
        .os_mode(mode)
        .build()
}

/// A bundled preset on the 0.8.0 model with the TOML theme patch `patch` laid over it.
fn patched(preset: Preset, patch: &str) -> Result<NextTheme, Box<dyn std::error::Error>> {
    Ok(NextTheme::preset(preset).with_patch(ThemePatch::from_toml(patch)?))
}

/// One pass of `f` on `ctx`; the texture delta is dropped unapplied, as egui's own tests do
/// (`egui/src/data/output.rs:74`), so a dropped `FullOutput` never trips epaint's debug assert.
pub(crate) fn pass(
    ctx: &egui::Context,
    input: egui::RawInput,
    f: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    let mut out = ctx.run_ui(input, f);
    out.textures_delta.clear();
    out
}

/// T18 (a), and every other accessor: the atlas reports what the builder was given, per theme.
#[test]
fn the_atlas_reports_what_the_builder_was_given() -> TestResult {
    let scaled = |ctx: ThemeContext| ctx.with_text_scale(1.5);
    let breeze = NextTheme::preset(Preset::KdeBreeze);
    let adwaita = NextTheme::preset(Preset::Adwaita);
    let light = breeze.resolve(&scaled(ThemeContext::light()));
    let light_inactive = breeze.resolve(&scaled(ThemeContext::light().with_window_active(false)));
    let dark = adwaita.resolve(&ThemeContext::dark());
    let dark_inactive = adwaita.resolve(&ThemeContext::dark().with_window_active(false));
    let atlas = ThemeAtlas::next_builder(&light, &light_inactive, &dark, &dark_inactive)
        .os_mode(Scheme::Dark)
        .build()?;
    assert_ne!(light.name, dark.name, "or the name check proves nothing");
    assert_eq!(atlas.name(), &*light.name);
    assert_eq!(atlas.next_resolved_for(egui::Theme::Light), Some(&light));
    assert_eq!(atlas.next_resolved_for(egui::Theme::Dark), Some(&dark));
    assert!(atlas.resolved_for(egui::Theme::Light).is_none());
    let mut prefs = AccessibilityPreferences::default();
    prefs.text_scaling_factor = 1.5;
    assert_eq!(atlas.accessibility(), &prefs);
    let gaps = |r: &NextResolved| LayoutTheme {
        widget_gap: r.layout.widget_gap,
        container_margin: r.layout.container_margin,
        window_margin: r.layout.window_margin,
        section_gap: r.layout.section_gap,
    };
    assert_ne!(
        gaps(&light),
        gaps(&dark),
        "or the layout check proves nothing"
    );
    assert_eq!(atlas.layout(), &gaps(&light));
    assert_eq!(atlas.os_mode(), Some(Scheme::Dark));
    assert_eq!(atlas.icon_set(), light.icons.set);
    let (light_icons, dark_icons) = (light.icons.theme.as_deref(), dark.icons.theme.as_deref());
    assert!(light_icons.is_some() && light_icons != dark_icons);
    assert_eq!(atlas.icon_theme(egui::Theme::Light), light_icons);
    assert_eq!(atlas.icon_theme(egui::Theme::Dark), dark_icons);
    // kde-breeze light's `toolbar.button(CHECKED).fill`, #23262920
    assert_eq!(
        crate::next::toolbar_button_checked_background(&light),
        Ok(Some(egui::Color32::from_rgba_unmultiplied(
            0x23, 0x26, 0x29, 0x20
        )))
    );
    // and its `toolbar.button(CHECKED).stroke.color`, #d1d1d2 (E9)
    assert_eq!(
        crate::next::toolbar_button_checked_border_color(&light),
        Ok(Some(egui::Color32::from_rgb(0xd1, 0xd1, 0xd2)))
    );
    // ios-13 states neither for `CHECKED`
    let unstated = NextTheme::preset(Preset::Ios13).resolve(&ThemeContext::light());
    assert_eq!(
        crate::next::toolbar_button_checked_background(&unstated),
        Ok(None)
    );
    assert_eq!(
        crate::next::toolbar_button_checked_border_color(&unstated),
        Ok(None)
    );
    Ok(())
}

/// §4.2, §4.3: the documented defaults of every optional input: no OS colour mode, no font
/// plan, and the preferences of a context that asks for none.
#[test]
fn the_builder_defaults_are_the_documented_ones() -> TestResult {
    let [light, light_inactive, dark, dark_inactive] =
        next_schemes(&NextTheme::preset(Preset::KdeBreeze));
    let build = || ThemeAtlas::next_builder(&light, &light_inactive, &dark, &dark_inactive).build();
    let atlas = build()?;
    assert_eq!(atlas.accessibility(), &AccessibilityPreferences::default());
    assert_eq!(atlas.os_mode(), None);
    assert_eq!(atlas.fonts(), None);
    // No conversion runs on kde-breeze that emits a note; a later task that makes one emit
    // here changes this line with its reason.
    assert!(atlas.notes().is_empty(), "{:?}", atlas.notes());
    let again = build()?;
    assert_eq!(atlas.notes(), again.notes());
    assert_eq!(atlas.clone().name(), atlas.name());
    Ok(())
}

/// §4.2's auto-trait claim: the atlas can be built on a watcher thread and published into
/// `Context::data_mut`.
#[test]
fn the_atlas_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<ThemeAtlas>();
}

/// `surface_frame` is total over the eleven surfaces and both themes, and every frame equals
/// itself (no `NaN`); `style::frames`'s tests and T10 pin the values.
#[test]
fn surface_frame_is_total_over_both_themes() -> TestResult {
    let atlas = next_atlas(Preset::KdeBreeze)?;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        for surface in Surface::all() {
            let frame = atlas.surface_frame(theme, *surface);
            assert_eq!(frame, frame, "{theme:?} {surface:?}");
        }
    }
    Ok(())
}

/// §4.2 (`role_modifier`), §7.5: the modifier replaces the whole style and carries the
/// application's `TextStyle::Name` keys into the replacement.
#[test]
fn role_modifier_replaces_the_style_and_carries_the_applications_name_keys() -> TestResult {
    let atlas = next_atlas(Preset::KdeBreeze)?;
    let key = egui::TextStyle::Name("app-caption".into());
    let font = egui::FontId::proportional(11.0);
    let mut style = egui::Style::default();
    style.text_styles.insert(key.clone(), font.clone());
    style.explanation_tooltips = true; // a field the atlas never writes (§5.10)
    atlas
        .role_modifier(egui::Theme::Light, Role::Button, RoleVariant::Normal)
        .apply(&mut style);
    assert_eq!(
        style.text_styles.get(&key),
        Some(&font),
        "the Name key survived"
    );
    assert!(!style.explanation_tooltips, "the whole style was replaced");
    // With no Name key the replacement is the cell as it is: the five stock keys and no other.
    let mut plain = egui::Style::default();
    atlas
        .role_modifier(egui::Theme::Light, Role::Button, RoleVariant::Normal)
        .apply(&mut plain);
    assert_eq!(plain.text_styles.len(), 5);
    Ok(())
}

/// docs/archive/todo_closed.md, *Closed items from M7 close (2026-10-16): items carried to M8,
/// M9a and the presets*, 'For M8's API batch: a `Ui` form of `role_modifier`' (M7-28): the free
/// `role_modifier` is the installed atlas's `ThemeAtlas::role_modifier` in the scheme the `Ui`'s
/// `Context` reports, and `None` with no atlas installed and after `clear`, so that an acceptor
/// keeps egui's own style (a menu's `menu_style`, `egui/src/containers/menu.rs:83`).
#[test]
fn the_free_role_modifier_is_the_installed_atlas_s_and_none_without_one() -> TestResult {
    let ctx = bare_context();
    let free = |ctx: &egui::Context| {
        let mut out = None;
        let _ = pass(ctx, egui::RawInput::default(), |ui| {
            out = Some(
                crate::role_modifier(ui, Role::Menu, RoleVariant::Normal).map(|modifier| {
                    let mut style = egui::Style::default();
                    modifier.apply(&mut style);
                    style
                }),
            );
        });
        out.expect("the pass ran")
    };
    assert_eq!(free(&ctx), None, "nothing installed");
    let atlas = next_atlas(Preset::KdeBreeze)?;
    atlas.install(&ctx);
    let mut styles = Vec::new();
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.set_theme(theme);
        let got = free(&ctx);
        let mut want = egui::Style::default();
        atlas
            .role_modifier(theme, Role::Menu, RoleVariant::Normal)
            .apply(&mut want);
        assert_eq!(got.as_ref(), Some(&want), "{theme:?}");
        styles.push(want);
    }
    assert_ne!(
        styles[0], styles[1],
        "the two schemes differ, or the test proves nothing"
    );
    ThemeAtlas::clear(&ctx);
    assert_eq!(free(&ctx), None, "after clear");
    Ok(())
}

/// T18 (a): `menu_bar_modifier` is the `Role::Menu` cell with the menu bar's title fields.
/// kde-breeze states both title fills as Breeze's #3daee9 (docs/platform-facts.md §2.6), so the
/// open one is set apart by a theme patch; a title draws the cell's resting stroke in every
/// state, where the cell outlines a hovered item (E1). adwaita states no title field: the
/// modifier gives the cell as it is.
#[test]
fn t18_a_the_menu_bar_modifier_is_the_menu_cell_with_the_bar_fields() -> TestResult {
    use native_theme::next::WidgetState;
    let rgb = egui::Color32::from_rgb;
    let breeze = rgb(0x3d, 0xae, 0xe9);
    let open = rgb(0xf0, 0xa0, 0x14);
    let stock = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    for state in [WidgetState::HOVER, WidgetState::OPEN] {
        assert_eq!(
            crate::next::state_fill_of(&stock.menu_bar.item(state), "menu_bar.item.fill"),
            Ok(Some(breeze)),
            "{state:?}"
        );
    }
    let theme = patched(
        Preset::KdeBreeze,
        "[[widgets.menu_bar.rules]]\nstates = [\"open\"]\nitem.fill = \"#f0a014\"\n",
    )?;
    let atlas = next_theme_atlas(&theme)?;
    let mut bar = egui::Style::default();
    atlas.menu_bar_modifier(egui::Theme::Light).apply(&mut bar);
    let mut cell = egui::Style::default();
    atlas
        .role_modifier(egui::Theme::Light, Role::Menu, RoleVariant::Normal)
        .apply(&mut cell);
    let w = &bar.visuals.widgets;
    assert_eq!(w.hovered.weak_bg_fill, breeze);
    assert_eq!(w.active.weak_bg_fill, breeze);
    assert_eq!(w.open.weak_bg_fill, open);
    for e in [&w.hovered, &w.active, &w.open] {
        assert_eq!(e.fg_stroke.color, egui::Color32::WHITE);
        assert_eq!(e.bg_stroke, w.inactive.bg_stroke);
    }
    assert_ne!(
        cell.visuals.widgets.hovered.bg_stroke, w.hovered.bg_stroke,
        "the cell outlines a hovered item, or the stroke check proves nothing"
    );
    assert_eq!(bar.spacing.button_padding, egui::vec2(10.0, 6.0));
    assert_eq!(w.inactive, cell.visuals.widgets.inactive);
    assert_eq!(w.noninteractive, cell.visuals.widgets.noninteractive);
    assert_eq!(bar.text_styles, cell.text_styles);

    let atlas = next_atlas(Preset::Adwaita)?;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut bar = egui::Style::default();
        atlas.menu_bar_modifier(theme).apply(&mut bar);
        let mut cell = egui::Style::default();
        atlas
            .role_modifier(theme, Role::Menu, RoleVariant::Normal)
            .apply(&mut cell);
        assert_eq!(bar, cell, "{theme:?}");
    }
    Ok(())
}

/// A theme that states the title's hover fill and no open fill draws a hovered and a pressed
/// title in the hover fill and an open one in the cell's own open fill (spec §10, rule 0; 0.7.2's
/// E3 copied the hover fill there): adwaita, which states no title field, with a rule for the
/// hovered title's fill alone.
#[test]
fn an_unstated_open_title_fill_is_the_cells_own() -> TestResult {
    let theme = patched(
        Preset::Adwaita,
        "[[widgets.menu_bar.rules]]\nstates = [\"hover\"]\nitem.fill = \"#f0a014\"\n",
    )?;
    let atlas = next_theme_atlas(&theme)?;
    let mut bar = egui::Style::default();
    atlas.menu_bar_modifier(egui::Theme::Light).apply(&mut bar);
    let mut cell = egui::Style::default();
    atlas
        .role_modifier(egui::Theme::Light, Role::Menu, RoleVariant::Normal)
        .apply(&mut cell);
    let hover = egui::Color32::from_rgb(0xf0, 0xa0, 0x14);
    assert_ne!(cell.visuals.widgets.open.weak_bg_fill, hover);
    let w = &bar.visuals.widgets;
    for e in [&w.hovered, &w.active] {
        assert_eq!(e.weak_bg_fill, hover);
    }
    assert_eq!(w.open.weak_bg_fill, cell.visuals.widgets.open.weak_bg_fill);
    Ok(())
}

/// §4.5, §7.5: `carry_name_keys` hands the cell's `Arc` over unchanged when the style it
/// merges from holds no `Name` key the cell lacks, and copies only otherwise.
#[test]
fn carry_name_keys_copies_only_when_a_name_key_is_missing() -> TestResult {
    let atlas = next_atlas(Preset::KdeBreeze)?;
    let cell = atlas
        .scheme(egui::Theme::Light)
        .cell(Role::Button, RoleVariant::Normal);
    let plain = egui::Style::default();
    assert!(std::sync::Arc::ptr_eq(
        &crate::atlas::carry_name_keys(&plain, cell),
        cell
    ));
    let key = egui::TextStyle::Name("app-caption".into());
    let mut named = egui::Style::default();
    named
        .text_styles
        .insert(key.clone(), egui::FontId::proportional(11.0));
    let merged = crate::atlas::carry_name_keys(&named, cell);
    assert!(!std::sync::Arc::ptr_eq(&merged, cell));
    assert_eq!(
        merged.text_styles.get(&key),
        Some(&egui::FontId::proportional(11.0))
    );
    assert_eq!(merged.text_styles.len(), 6);
    Ok(())
}

use std::sync::Arc;

use crate::NativeThemeUiExt;

/// T14's `Context`: empty font definitions, so no face is parsed and no glyph laid out
/// (`epaint/src/text/fonts.rs:561-570`, `:640-648`).
pub(crate) fn bare_context() -> egui::Context {
    let ctx = egui::Context::default();
    ctx.set_fonts(egui::FontDefinitions::empty());
    ctx
}

/// T14 (a), less its font-plan clause (`t14_a_an_install_whose_plan_found_no_face_restores_egui_s_chain`)
/// and its raster-icon clause (`install_leaves_no_stored_icon_texture_handle`).
#[test]
fn install_reaches_both_schemes_and_a_second_install_replaces_the_first() -> TestResult {
    let ctx = bare_context();
    let breeze = next_atlas(Preset::KdeBreeze)?;
    breeze.install(&ctx);
    for n in 0..3 {
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            ui.label("pass");
        });
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            // A fresh `Context` holds no `TextStyle::Name` key, so the atlas's own `Arc` is
            // published unchanged (§10.3 step 2).
            assert!(
                Arc::ptr_eq(&ctx.style_of(theme), &breeze.scheme(theme).base),
                "{theme:?} base style is not the atlas's after pass {n}"
            );
        }
    }
    let adwaita = next_atlas(Preset::Adwaita)?;
    adwaita.install(&ctx);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        assert!(Arc::ptr_eq(
            &ctx.style_of(theme),
            &adwaita.scheme(theme).base
        ));
        assert!(!Arc::ptr_eq(
            &ctx.style_of(theme),
            &breeze.scheme(theme).base
        ));
    }
    let found = ThemeAtlas::from_ctx(&ctx).ok_or("an atlas is installed")?;
    assert_eq!(found.name(), adwaita.name());
    ThemeAtlas::clear(&ctx);
    assert!(ThemeAtlas::from_ctx(&ctx).is_none());
    Ok(())
}

/// T14 (d). A zero-delay request is served over two passes (`egui/src/context.rs:110-115`,
/// `:138-141`), so the loop runs until egui reports none outstanding.
#[test]
fn install_requests_a_repaint() -> TestResult {
    let ctx = bare_context();
    let atlas = next_atlas(Preset::KdeBreeze)?;
    atlas.install(&ctx);
    let mut settled = false;
    for _ in 0..10 {
        let _ = pass(&ctx, egui::RawInput::default(), |_ui| {});
        if !ctx.has_requested_repaint() {
            settled = true;
            break;
        }
    }
    assert!(
        settled,
        "a pass that shows nothing must stop asking for repaints"
    );
    next_atlas(Preset::Adwaita)?.install(&ctx);
    assert!(
        ctx.has_requested_repaint(),
        "install ends with a repaint request (§10.3 step 6)"
    );
    Ok(())
}

/// M7-01: an `install` of the atlas already installed requests no repaint, frees no texture
/// and leaves the fonts the application set since alone, so an application that installs in
/// every pass still lets egui idle and keeps its own fonts. The atlas carries a font plan, so
/// a full install would set its fonts back (§10.3 step 1). Repaints are counted by egui's callback (`egui/src/context.rs:1961`), which fires
/// only when a request lowers the pending delay (`:157-168`), so the passes between the two
/// installs serve the first one's request (`:110-123`); frees are the texture delta's `free`
/// list (`epaint/src/textures.rs:72-80`, taken at `:102`).
#[test]
fn a_second_install_of_the_installed_atlas_repaints_and_frees_nothing() -> TestResult {
    use crate::icons::{IconKey, texture_id, to_image_source, uri};
    use std::sync::atomic::{AtomicUsize, Ordering};
    let ctx = bare_context();
    let repaints = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&repaints);
    ctx.set_request_repaint_callback(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    let icon = crate::icons::IconData::rgba(4, 4, vec![0; 64]).ok_or("a 4 x 4 image")?;
    let key = IconKey::name("raster", IconSet::Freedesktop);
    let handle_id = texture_id(&uri(&icon));
    let [light, light_inactive, dark, dark_inactive] =
        next_schemes(&NextTheme::preset(Preset::KdeBreeze));
    let atlas = ThemeAtlas::next_builder(&light, &light_inactive, &dark, &dark_inactive)
        .fonts(crate::fonts::FontPlan::new().with_base(egui::FontDefinitions::empty()))
        .build()?;
    // The application's own fonts, set after the first install: a family and no face, so no
    // face is parsed (`bare_context`'s shape).
    let mut own = egui::FontDefinitions::empty();
    own.families
        .insert(egui::FontFamily::Name("app-own".into()), Vec::new());
    assert!(atlas.fonts().is_some_and(|defs| *defs != own));
    // The delta's frees, and the delta cleared unapplied as `pass` does.
    let take_frees = |ctx: &egui::Context| {
        let mut delta = ctx.tex_manager().write().take_delta();
        let frees = delta.free.len();
        delta.clear();
        frees
    };
    let (mut requested, mut freed) = (0, 0);
    for n in 0..2 {
        let _ = to_image_source(&ctx, &key, &icon).unwrap();
        let _ = take_frees(&ctx);
        let before = repaints.load(Ordering::Relaxed);
        atlas.install(&ctx);
        requested += repaints.load(Ordering::Relaxed) - before;
        freed += take_frees(&ctx);
        for _ in 0..10 {
            let _ = pass(&ctx, egui::RawInput::default(), |_ui| {});
            if !ctx.has_requested_repaint() {
                break;
            }
        }
        assert!(
            !ctx.has_requested_repaint(),
            "install {n}: the passes after it must stop asking for repaints"
        );
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            assert!(Arc::ptr_eq(&ctx.style_of(theme), &atlas.scheme(theme).base));
        }
        if n == 0 {
            ctx.set_fonts(own.clone());
            let _ = pass(&ctx, egui::RawInput::default(), |_ui| {});
        }
    }
    assert!(
        ctx.fonts(|f| f.definitions() == &own),
        "the second install must leave the application's fonts as it set them"
    );
    assert_eq!(
        (requested, freed),
        (1, 1),
        "(repaint requests, texture frees): only the first install makes either"
    );
    assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(handle_id).is_some()));
    Ok(())
}

/// M7-01: the same-atlas install still restores both base styles (§10.3 step 2), so a style
/// the application reset between two installs is the atlas's again, its `Name` keys kept.
#[test]
fn a_second_install_of_the_installed_atlas_restores_a_reset_style() -> TestResult {
    let ctx = bare_context();
    let atlas = next_atlas(Preset::KdeBreeze)?;
    atlas.install(&ctx);
    let key = egui::TextStyle::Name("app-caption".into());
    let font = egui::FontId::proportional(11.0);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let mut style = theme.default_style(); // egui/src/memory/theme.rs:24-29
        style.text_styles.insert(key.clone(), font.clone());
        ctx.set_style_of(theme, style);
    }
    atlas.install(&ctx);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let style = ctx.style_of(theme);
        assert_eq!(style.visuals, atlas.scheme(theme).base.visuals, "{theme:?}");
        assert_eq!(style.text_styles.get(&key), Some(&font), "{theme:?}");
    }
    Ok(())
}

/// With no atlas, and again after `clear`, every seam is egui's own and nothing
/// panics (§4.5). `ThemeAtlas::role_modifier` needs an atlas to be called on; the free
/// `role_modifier`'s `None` without one is
/// `the_free_role_modifier_is_the_installed_atlas_s_and_none_without_one`'s.
#[test]
fn without_an_atlas_every_seam_is_egui_s_own() -> TestResult {
    let ctx = bare_context();
    let check = |ctx: &egui::Context| {
        assert!(ThemeAtlas::from_ctx(ctx).is_none());
        let _ = pass(ctx, egui::RawInput::default(), |ui| {
            let parent = Arc::clone(ui.style());
            let same = ui
                .native_scope(Role::Button, RoleVariant::Normal, |child| {
                    Arc::ptr_eq(child.style(), &parent)
                })
                .inner;
            assert!(same, "native_scope without an atlas is a plain scope");
            ui.native_set_style(Role::Sidebar, RoleVariant::Normal);
            assert!(
                Arc::ptr_eq(ui.style(), &parent),
                "native_set_style without an atlas is a no-op"
            );
            assert_eq!(
                ui.native_frame(Surface::Window),
                egui::Frame::window(ui.style())
            );
            assert_eq!(
                ui.native_frame(Surface::Card),
                egui::Frame::group(ui.style())
            );
            assert_eq!(
                ui.native_frame(Surface::CentralPanel),
                egui::Frame::central_panel(ui.style())
            );
        });
    };
    check(&ctx);
    next_atlas(Preset::KdeBreeze)?.install(&ctx);
    ThemeAtlas::clear(&ctx);
    check(&ctx);
    Ok(())
}

/// Nested scopes — the inner role inside, the outer role again after.
#[test]
fn a_nested_scope_takes_the_inner_role_and_gives_the_outer_back() -> TestResult {
    let ctx = bare_context();
    let atlas = next_atlas(Preset::KdeBreeze)?;
    atlas.install(&ctx);
    let _ = pass(&ctx, egui::RawInput::default(), |ui| {
        let theme = ui.ctx().theme();
        let sidebar = atlas.scheme(theme).cell(Role::Sidebar, RoleVariant::Normal);
        let button = atlas.scheme(theme).cell(Role::Button, RoleVariant::Normal);
        assert!(
            !Arc::ptr_eq(sidebar, button),
            "the two cells differ, or the test proves nothing"
        );
        ui.native_scope(Role::Sidebar, RoleVariant::Normal, |outer| {
            assert!(
                Arc::ptr_eq(outer.style(), sidebar),
                "the outer scope holds the Sidebar cell"
            );
            outer.native_scope(Role::Button, RoleVariant::Normal, |inner| {
                assert!(
                    Arc::ptr_eq(inner.style(), button),
                    "the inner scope holds the Button cell"
                );
            });
            assert!(
                Arc::ptr_eq(outer.style(), sidebar),
                "the outer Ui keeps its cell after the inner scope"
            );
        });
    });
    Ok(())
}

use egui::epaint::RectShape;

/// Copies, at the end of each pass, the shapes of the layers the test names. Plugins run in
/// the order they were added (`egui/src/context.rs:2043`), so a probe added after `install`
/// runs after the install plugin and sees its ring; `end_pass` drains the layers only
/// afterwards (`egui/src/layers.rs:213`).
#[derive(Default)]
struct ProbeState {
    layers: Vec<egui::LayerId>,
    seen: Vec<(egui::LayerId, egui::Shape)>,
}

#[derive(Clone, Default)]
struct LayerProbe(Arc<std::sync::Mutex<ProbeState>>);

impl egui::plugin::Plugin for LayerProbe {
    fn debug_name(&self) -> &'static str {
        "native-theme-egui test layer probe"
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let mut state = self.0.lock().expect("the probe's lock");
        let layers = state.layers.clone();
        state.seen = ui.ctx().graphics(|graphics| {
            let mut seen = Vec::new();
            for layer in layers {
                if let Some(list) = graphics.get(layer) {
                    seen.extend(
                        list.all_entries()
                            .map(|clipped| (layer, clipped.shape.clone())),
                    );
                }
            }
            seen
        });
    }
}

fn watch(probe: &LayerProbe, layers: &[egui::LayerId]) {
    probe.0.lock().expect("the probe's lock").layers = layers.to_vec();
}

fn seen(probe: &LayerProbe) -> Vec<(egui::LayerId, egui::Shape)> {
    probe.0.lock().expect("the probe's lock").seen.clone()
}

/// The ring shapes among `seen` on `layer`: rect strokes in the ring's stroke, unfilled and
/// painted outside their rect (`epaint/src/shapes/rect_shape.rs:114-122`).
fn rings_on(
    seen: &[(egui::LayerId, egui::Shape)],
    layer: egui::LayerId,
    stroke: egui::Stroke,
) -> Vec<RectShape> {
    seen.iter()
        .filter(|(on, _)| *on == layer)
        .filter_map(|(_, shape)| match shape {
            egui::Shape::Rect(rect)
                if rect.stroke == stroke
                    && rect.fill == egui::Color32::TRANSPARENT
                    && rect.stroke_kind == egui::StrokeKind::Outside =>
            {
                Some(rect.clone())
            }
            _ => None,
        })
        .collect()
}

/// A widget's radius grown by the ring's offset — the concentric inner edge §6.18 states,
/// recomputed here from the leaves so the test does not lean on the plugin's own helper.
fn grown(radius: egui::CornerRadius, by: f32) -> egui::CornerRadius {
    let g = |c: u8| crate::convert::u8_from_f32_saturating(f32::from(c) + by);
    egui::CornerRadius {
        nw: g(radius.nw),
        ne: g(radius.ne),
        sw: g(radius.sw),
        se: g(radius.se),
    }
}

fn tab_press() -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..Default::default()
    }
}

fn primary(pos: egui::Pos2, pressed: bool) -> egui::RawInput {
    egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        ..Default::default()
    }
}

fn window_focus(focused: bool) -> egui::RawInput {
    egui::RawInput {
        focused,
        ..Default::default()
    }
}

fn with_system_theme(theme: Option<egui::Theme>) -> egui::RawInput {
    egui::RawInput {
        system_theme: theme,
        ..Default::default()
    }
}

/// One pass through `pass`; `show` runs on the root `Ui` and returns the widget
/// under test.
fn pass_ui(
    ctx: &egui::Context,
    input: egui::RawInput,
    show: &mut dyn FnMut(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    let mut response = None;
    let _ = pass(ctx, input, |ui| response = Some(show(ui)));
    response.expect("the pass ran the closure")
}

/// `body` inside a window with no title bar — the title bar's collapse button would take the
/// `Tab` first (`egui/src/containers/window.rs:1377-1388`) — and no resize handles.
fn in_window(
    ui: &mut egui::Ui,
    body: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    egui::Window::new("ring")
        .title_bar(false)
        .resizable(false)
        .show(ui.ctx(), body)
        .and_then(|shown| shown.inner)
        .expect("the window shows its widget")
}

/// An installed atlas and a probe registered after it.
fn ring_harness(
    preset: Preset,
) -> Result<(egui::Context, ThemeAtlas, LayerProbe), crate::next::Unmapped> {
    let ctx = bare_context();
    let atlas = next_atlas(preset)?;
    atlas.install(&ctx);
    let probe = LayerProbe::default();
    ctx.add_plugin(probe.clone());
    Ok((ctx, atlas, probe))
}

/// A fresh harness, one pass at rest and one with `Tab`: the ring shapes on the focused
/// widget's layer after the second pass.
fn ring_after_tab(
    preset: Preset,
    show: &mut dyn FnMut(&mut egui::Ui) -> egui::Response,
) -> Result<Vec<RectShape>, Box<dyn std::error::Error>> {
    let (ctx, atlas, probe) = ring_harness(preset)?;
    let stroke = atlas
        .focus_ring(ctx.theme())
        .ok_or("the preset states a focus ring")?
        .stroke;
    let first = pass_ui(&ctx, egui::RawInput::default(), show);
    watch(&probe, &[first.layer_id]);
    let _ = pass_ui(&ctx, tab_press(), show);
    Ok(rings_on(&seen(&probe), first.layer_id, stroke))
}

/// The first role whose `Normal` cell's active corner radius is not `not`, asserted to exist.
fn role_with_radius_other_than(
    atlas: &ThemeAtlas,
    theme: egui::Theme,
    not: egui::CornerRadius,
) -> (Role, egui::CornerRadius) {
    Role::all()
        .iter()
        .copied()
        .find_map(|role| {
            let radius = atlas
                .scheme(theme)
                .cell(role, RoleVariant::Normal)
                .visuals
                .widgets
                .active
                .corner_radius;
            (radius != not).then_some((role, radius))
        })
        .expect("a role whose active corner radius differs")
}

/// adwaita's text field has no line at rest (`input.field(NONE).stroke` none,
/// `docs/platform-facts.md` §2.4), so the stroke its focused frame takes is 0 wide; the focus
/// edge is the theme's inset ring (2 px at offset -2, §2.1.5), which the plugin paints round a
/// field a click focuses.
#[test]
fn a_clicked_borderless_text_field_shows_the_focus_ring() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::Adwaita)?;
    let theme = ctx.theme();
    assert_eq!(
        atlas.next_resolved_for(theme).and_then(|t| {
            crate::next::stroke_width_of(&t.input.field(native_theme::next::WidgetState::NONE))
        }),
        Some(0.0),
        "adwaita's field has no rest line"
    );
    let ring = atlas
        .focus_ring(theme)
        .ok_or("adwaita states a focus ring")?;
    let mut text = String::new();
    let mut show = |ui: &mut egui::Ui| in_window(ui, |ui| ui.text_edit_singleline(&mut text));
    let field = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let layer = field.layer_id;
    watch(&probe, &[layer]);
    let field = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let centre = field.rect.center();
    let _ = pass_ui(&ctx, primary(centre, true), &mut show);
    let field = pass_ui(&ctx, primary(centre, false), &mut show);
    assert!(field.has_focus(), "the click focuses the field");
    let rings = rings_on(&seen(&probe), layer, ring.stroke);
    assert_eq!(
        rings.len(),
        1,
        "a focused borderless field has no visible focus edge"
    );
    let painted = rings.first().ok_or("the one ring")?;
    assert_eq!(
        painted.rect,
        field.rect.expand(ring.offset),
        "the ring lies inside the edge"
    );
    Ok(())
}

/// T14 (b), first half: rest, a click, `Tab`, the OS focus lost and regained.
#[test]
fn the_ring_marks_keyboard_focus_only_while_the_window_has_it() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::KdeBreeze)?;
    let theme = ctx.theme();
    let ring = atlas
        .focus_ring(theme)
        .ok_or("kde-breeze states a focus ring")?;
    let stated = atlas
        .next_resolved_for(theme)
        .and_then(|t| match t.focus_ring.stroke {
            native_theme::next::Stroke::Uniform { width, color, .. } => {
                Some((crate::next::to_color32(color), width, t.focus_ring.offset))
            }
            _ => None,
        });
    assert_eq!(
        stated,
        Some((ring.stroke.color, ring.stroke.width, ring.offset))
    );
    let base_radius = atlas
        .scheme(theme)
        .base
        .visuals
        .widgets
        .active
        .corner_radius;
    let mut show = |ui: &mut egui::Ui| in_window(ui, |ui| ui.button("focus me"));

    // At rest.
    let button = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let layer = button.layer_id;
    assert_ne!(
        layer,
        egui::LayerId::background(),
        "a Window paints on a layer of its own"
    );
    watch(&probe, &[layer, egui::LayerId::background()]);
    let button = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    assert!(
        rings_on(&seen(&probe), layer, ring.stroke).is_empty(),
        "no ring at rest"
    );

    // A primary click: pressed in one pass, released in the next.
    let centre = button.rect.center();
    let _ = pass_ui(&ctx, primary(centre, true), &mut show);
    assert!(
        rings_on(&seen(&probe), layer, ring.stroke).is_empty(),
        "no ring while pressed"
    );
    let button = pass_ui(&ctx, primary(centre, false), &mut show);
    assert!(button.clicked(), "the release lands on the button");
    assert!(
        rings_on(&seen(&probe), layer, ring.stroke).is_empty(),
        "no ring after a click"
    );
    let _ = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    assert!(
        rings_on(&seen(&probe), layer, ring.stroke).is_empty(),
        "and none a pass later"
    );

    // Tab: nothing has focus, so the first widget that wants it takes it in this pass
    // (`egui/src/memory/mod.rs:672-678`), and the plugin paints the ring at the pass's end.
    let button = pass_ui(&ctx, tab_press(), &mut show);
    let rings = rings_on(&seen(&probe), layer, ring.stroke);
    assert_eq!(
        rings.len(),
        1,
        "exactly one ring after Tab, on the button's layer"
    );
    assert!(
        rings_on(&seen(&probe), egui::LayerId::background(), ring.stroke).is_empty(),
        "none on the background"
    );
    let painted = rings.first().ok_or("the one ring")?;
    assert_eq!(painted.rect, button.rect.expand(ring.offset));
    assert_eq!(painted.corner_radius, grown(base_radius, ring.offset));

    // The window loses the OS keyboard focus: egui keeps the focused widget, the ring goes.
    let button = pass_ui(&ctx, window_focus(false), &mut show);
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(button.id),
        "egui still reports the button focused"
    );
    assert!(
        rings_on(&seen(&probe), layer, ring.stroke).is_empty(),
        "no ring without the OS focus"
    );
    let _ = pass_ui(&ctx, window_focus(true), &mut show);
    assert_eq!(
        rings_on(&seen(&probe), layer, ring.stroke).len(),
        1,
        "the ring is back with the focus"
    );
    Ok(())
}

/// A press of `key` with `modifiers` held, as `tab_press` gives `Tab`.
fn key_event(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn pointer_moved(pos: egui::Pos2) -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::PointerMoved(pos)],
        ..Default::default()
    }
}

/// kde-breeze's ring stroke, asserted to be keyboard only: the harness of the tests below.
fn keyboard_only_ring(
    atlas: &ThemeAtlas,
    theme: egui::Theme,
) -> Result<egui::Stroke, Box<dyn std::error::Error>> {
    assert_eq!(
        atlas.next_resolved_for(theme).map(|t| t.focus_ring.trigger),
        Some(Some(native_theme::next::FocusTrigger::KeyboardOnly)),
        "kde-breeze says keyboard only, or the test proves nothing"
    );
    let ring = atlas
        .focus_ring(theme)
        .ok_or("kde-breeze states a focus ring")?;
    assert!(ring.keyboard_only);
    Ok(ring.stroke)
}

/// T14 (b), D4: under a theme that says keyboard only, a text edit a click focuses (press,
/// then release) draws no ring; under adwaita, which does not say it, the same sequence draws
/// one (`a_clicked_borderless_text_field_shows_the_focus_ring`).
#[test]
fn a_click_into_a_text_edit_draws_no_ring_where_keyboard_only() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::KdeBreeze)?;
    let stroke = keyboard_only_ring(&atlas, ctx.theme())?;
    let mut text = String::new();
    let mut show = |ui: &mut egui::Ui| in_window(ui, |ui| ui.text_edit_singleline(&mut text));
    let field = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let layer = field.layer_id;
    watch(&probe, &[layer]);
    let field = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let centre = field.rect.center();
    let _ = pass_ui(&ctx, primary(centre, true), &mut show);
    let field = pass_ui(&ctx, primary(centre, false), &mut show);
    assert!(field.has_focus(), "the click focuses the field");
    assert!(
        rings_on(&seen(&probe), layer, stroke).is_empty(),
        "no ring after a click"
    );
    Ok(())
}

/// T14 (b), D4: a theme that says the ring shows on any focus (ios-13,
/// `focus_ring_keyboard_only = false`) rings a text edit a click focuses, as one that says
/// nothing does: only `Some(true)` is keyboard only.
#[test]
fn a_click_into_a_text_edit_draws_the_ring_where_not_keyboard_only() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::Ios13)?;
    let theme = ctx.theme();
    assert_eq!(
        atlas.next_resolved_for(theme).map(|t| t.focus_ring.trigger),
        Some(Some(native_theme::next::FocusTrigger::Always)),
        "ios-13 says any focus, or the test proves nothing"
    );
    let ring = atlas
        .focus_ring(theme)
        .ok_or("ios-13 states a focus ring")?;
    let mut text = String::new();
    let mut show = |ui: &mut egui::Ui| in_window(ui, |ui| ui.text_edit_singleline(&mut text));
    let field = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let layer = field.layer_id;
    watch(&probe, &[layer]);
    let field = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let centre = field.rect.center();
    let _ = pass_ui(&ctx, primary(centre, true), &mut show);
    let field = pass_ui(&ctx, primary(centre, false), &mut show);
    assert!(field.has_focus(), "the click focuses the field");
    assert_eq!(
        rings_on(&seen(&probe), layer, ring.stroke).len(),
        1,
        "a ring after a click"
    );
    Ok(())
}

/// T14 (b), D4: the ring `Tab` gave stays through a pass whose input is a pointer move.
#[test]
fn the_ring_after_tab_outlasts_a_pointer_move() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::KdeBreeze)?;
    let stroke = keyboard_only_ring(&atlas, ctx.theme())?;
    let mut show = |ui: &mut egui::Ui| in_window(ui, |ui| ui.button("focus me"));
    let button = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let layer = button.layer_id;
    watch(&probe, &[layer]);
    let button = pass_ui(&ctx, tab_press(), &mut show);
    assert!(button.has_focus(), "Tab focuses the button");
    assert_eq!(rings_on(&seen(&probe), layer, stroke).len(), 1, "after Tab");
    let button = pass_ui(&ctx, pointer_moved(button.rect.center()), &mut show);
    assert!(button.has_focus());
    assert_eq!(
        rings_on(&seen(&probe), layer, stroke).len(),
        1,
        "after the pointer move"
    );
    Ok(())
}

/// T14 (b), D4: a drag value takes the focus at the release of a click (egui 0.37.0
/// `src/widgets/drag_value.rs:641-643`), with no key: no ring where the theme says keyboard
/// only.
#[test]
fn a_drag_value_focused_by_a_click_draws_no_ring_where_keyboard_only() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::KdeBreeze)?;
    let stroke = keyboard_only_ring(&atlas, ctx.theme())?;
    let mut value = 1.0_f64;
    let mut show = |ui: &mut egui::Ui| in_window(ui, |ui| ui.add(egui::DragValue::new(&mut value)));
    let drag = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let layer = drag.layer_id;
    watch(&probe, &[layer]);
    let drag = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let centre = drag.rect.center();
    let _ = pass_ui(&ctx, primary(centre, true), &mut show);
    let _ = pass_ui(&ctx, primary(centre, false), &mut show);
    let _ = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    assert!(
        ctx.memory(|m| m.focused()).is_some(),
        "the click focuses the drag value"
    );
    assert!(
        rings_on(&seen(&probe), layer, stroke).is_empty(),
        "no ring after a click"
    );
    Ok(())
}

/// T14 (b), D4: a widget the program focuses (`Response::request_focus`), with no key: no ring
/// where the theme says keyboard only.
#[test]
fn a_widget_focused_by_the_program_draws_no_ring_where_keyboard_only() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::KdeBreeze)?;
    let stroke = keyboard_only_ring(&atlas, ctx.theme())?;
    let mut asked = false;
    let mut show = |ui: &mut egui::Ui| {
        in_window(ui, |ui| {
            let button = ui.button("focus me");
            if !asked {
                button.request_focus();
                asked = true;
            }
            button
        })
    };
    let button = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let layer = button.layer_id;
    watch(&probe, &[layer]);
    let button = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    assert!(button.has_focus(), "the program focuses the button");
    assert!(
        rings_on(&seen(&probe), layer, stroke).is_empty(),
        "no ring without a key"
    );
    Ok(())
}

/// T14 (b), D4 and decision 14: Shift+Tab from a focused widget moves the focus at the next
/// pass's start (egui 0.37.0 `src/memory/mod.rs:674`, `:572-574`); that pass's input is a
/// pointer move, and the ring is painted round the widget the focus moved to.
#[test]
fn shift_tab_rings_a_pass_late_through_a_pointer_move() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::KdeBreeze)?;
    let theme = ctx.theme();
    let stroke = keyboard_only_ring(&atlas, theme)?;
    let offset = atlas.focus_ring(theme).ok_or("a ring")?.offset;
    let mut show = |ui: &mut egui::Ui| {
        in_window(ui, |ui| {
            let first = ui.button("first");
            let _ = ui.button("second");
            first
        })
    };
    let first = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let layer = first.layer_id;
    watch(&probe, &[layer]);
    let _ = pass_ui(&ctx, tab_press(), &mut show);
    let first = pass_ui(&ctx, tab_press(), &mut show);
    let second = ctx.memory(|m| m.focused());
    assert!(
        second.is_some() && second != Some(first.id),
        "the second Tab focuses the second button"
    );
    let shift_tab = egui::RawInput {
        events: vec![key_event(egui::Key::Tab, egui::Modifiers::SHIFT)],
        ..Default::default()
    };
    let _ = pass_ui(&ctx, shift_tab, &mut show);
    assert_eq!(
        ctx.memory(|m| m.focused()),
        second,
        "Shift+Tab moves the focus a pass late, or the test proves nothing"
    );
    let first = pass_ui(&ctx, pointer_moved(egui::Pos2::ZERO), &mut show);
    assert!(first.has_focus(), "Shift+Tab focuses the first button");
    let rings = rings_on(&seen(&probe), layer, stroke);
    assert_eq!(rings.len(), 1, "one ring");
    assert_eq!(
        rings.first().map(|r| r.rect),
        Some(first.rect.expand(offset)),
        "round the first button"
    );
    Ok(())
}

/// T14 (b), D4: one pass whose input is a press on a text edit and then a key press: egui gives
/// a text edit the focus in the pass of the press, and the press decides: no ring.
#[test]
fn a_press_then_a_key_in_one_pass_draws_no_ring() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::KdeBreeze)?;
    let stroke = keyboard_only_ring(&atlas, ctx.theme())?;
    let mut text = String::new();
    let mut show = |ui: &mut egui::Ui| in_window(ui, |ui| ui.text_edit_singleline(&mut text));
    let field = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let layer = field.layer_id;
    watch(&probe, &[layer]);
    let field = pass_ui(&ctx, egui::RawInput::default(), &mut show);
    let mut input = primary(field.rect.center(), true);
    input
        .events
        .push(key_event(egui::Key::A, egui::Modifiers::NONE));
    let field = pass_ui(&ctx, input, &mut show);
    assert!(field.has_focus(), "the press focuses the field in its pass");
    assert!(
        rings_on(&seen(&probe), layer, stroke).is_empty(),
        "no ring after a press and a key"
    );
    Ok(())
}

/// T14 (b), second half, and the ring in nested scopes: the corners follow the innermost
/// scope, `native_set_style` on a window body, `native_set_style` on the root and a following
/// `reset_style`, and a registered shape. Each case is a fresh harness on `adwaita`.
#[test]
fn the_ring_takes_the_innermost_scope_s_radius() -> TestResult {
    let picker = next_atlas(Preset::Adwaita)?;
    let theme = bare_context().theme();
    let base = picker
        .scheme(theme)
        .base
        .visuals
        .widgets
        .active
        .corner_radius;
    let (role, radius) = role_with_radius_other_than(&picker, theme, base);
    let (outer, outer_radius) = role_with_radius_other_than(&picker, theme, radius);
    assert_ne!(outer_radius, radius);
    let offset = picker
        .focus_ring(theme)
        .ok_or("adwaita states a focus ring")?
        .offset;
    let corner = |rings: &[RectShape]| rings.first().map(|r| r.corner_radius);

    // Inside a scope.
    let rings = ring_after_tab(Preset::Adwaita, &mut |ui| {
        in_window(ui, |ui| {
            ui.native_scope(role, RoleVariant::Normal, |ui| ui.button("b"))
                .inner
        })
    })?;
    assert_eq!(rings.len(), 1);
    assert_eq!(
        corner(&rings),
        Some(grown(radius, offset)),
        "the scope's corners, not the base's"
    );

    // Nested: the inner scope wins.
    let rings = ring_after_tab(Preset::Adwaita, &mut |ui| {
        in_window(ui, |ui| {
            ui.native_scope(outer, RoleVariant::Normal, |ui| {
                ui.native_scope(role, RoleVariant::Normal, |ui| ui.button("b"))
                    .inner
            })
            .inner
        })
    })?;
    assert_eq!(
        corner(&rings),
        Some(grown(radius, offset)),
        "the innermost scope's corners"
    );

    // A window body that took the role with `native_set_style`.
    let rings = ring_after_tab(Preset::Adwaita, &mut |ui| {
        in_window(ui, |ui| {
            ui.native_set_style(role, RoleVariant::Normal);
            ui.button("b")
        })
    })?;
    assert_eq!(corner(&rings), Some(grown(radius, offset)));

    // The root `Ui`: its record never matches (`egui/src/ui.rs:171`), so the ring reads the
    // root's own style at the end of the pass.
    let rings = ring_after_tab(Preset::Adwaita, &mut |ui| {
        ui.native_set_style(role, RoleVariant::Normal);
        ui.button("b")
    })?;
    assert_eq!(
        corner(&rings),
        Some(grown(radius, offset)),
        "a role left on the root"
    );
    let rings = ring_after_tab(Preset::Adwaita, &mut |ui| {
        ui.native_set_style(role, RoleVariant::Normal);
        ui.reset_style();
        ui.button("b")
    })?;
    assert_eq!(
        corner(&rings),
        Some(grown(base, offset)),
        "the base style after reset_style"
    );

    // A registered shape takes precedence over the widget's rect and the scope's radius.
    let custom_rect = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(40.0, 20.0));
    let custom_radius = egui::CornerRadius {
        nw: 3,
        ne: 3,
        sw: 3,
        se: 3,
    };
    let rings = ring_after_tab(Preset::Adwaita, &mut |ui| {
        ui.native_scope(role, RoleVariant::Normal, |ui| {
            let response = ui.button("b");
            crate::register_focus_shape(ui.ctx(), response.id, custom_rect, custom_radius);
            response
        })
        .inner
    })?;
    assert_eq!(
        rings.first().map(|r| r.rect),
        Some(custom_rect.expand(offset))
    );
    assert_eq!(corner(&rings), Some(grown(custom_radius, offset)));
    Ok(())
}

fn set_theme_commands(out: &egui::FullOutput) -> Vec<egui::SystemTheme> {
    out.viewport_output
        .get(&egui::ViewportId::ROOT)
        .map(|vo| {
            vo.commands
                .iter()
                .filter_map(|c| match c {
                    egui::ViewportCommand::SetTheme(theme) => Some(*theme),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// One pass: the theme egui drew in, and the `SetTheme` commands the root viewport carries.
fn pass_theme(ctx: &egui::Context, input: egui::RawInput) -> (egui::Theme, Vec<egui::SystemTheme>) {
    let mut drawn = None;
    let out = pass(ctx, input, |ui| drawn = Some(ui.ctx().theme()));
    (drawn.expect("the pass ran"), set_theme_commands(&out))
}

/// T14 (c).
#[test]
fn the_os_mode_fills_a_missing_system_theme_and_the_title_bar_follows() -> TestResult {
    use egui::{SystemTheme, Theme, ThemePreference};

    // A Linux-shaped integration: `system_theme: None` every pass.
    let ctx = bare_context();
    next_atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Light, vec![SystemTheme::Light]),
        "first pass: the OS mode, and the title bar told once"
    );
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Light, vec![]),
        "second pass: nothing to send"
    );
    assert_eq!(
        pass_theme(&ctx, with_system_theme(Some(Theme::Dark))),
        (Theme::Dark, vec![]),
        "a scheme the integration reports is left alone"
    );
    next_atlas_with_os_mode(Preset::KdeBreeze, Scheme::Dark)?.install(&ctx);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Dark, vec![SystemTheme::Dark]),
        "an atlas with the other mode: sent once"
    );
    // A pinned preference is checked against an OS mode of the other scheme, both ways: against
    // the same scheme, a hook that rewrote egui's command to the OS mode would send the same one.
    ctx.set_theme(Theme::Light);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Light, vec![SystemTheme::Light]),
        "Light pinned over a Dark OS mode: egui's own command passes through"
    );
    ctx.set_theme(ThemePreference::System);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Dark, vec![SystemTheme::Dark]),
        "System again: the OS mode, never SystemDefault"
    );
    next_atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
    ctx.set_theme(Theme::Dark);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Dark, vec![SystemTheme::Dark]),
        "Dark pinned over a Light OS mode: egui's own command passes through"
    );

    // An integration that reports the scheme: egui's own `SystemDefault` passes through.
    let ctx = bare_context();
    next_atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(Some(Theme::Dark))),
        (Theme::Dark, vec![SystemTheme::SystemDefault])
    );

    // No OS mode: egui's fallback (`egui/src/memory/mod.rs:331`) and egui's own command.
    let ctx = bare_context();
    next_atlas(Preset::KdeBreeze)?.install(&ctx);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Dark, vec![SystemTheme::SystemDefault])
    );

    // `Options::sync_window_theme` off: no pass carries a `SetTheme`.
    let ctx = bare_context();
    ctx.options_mut(|o| o.sync_window_theme = false);
    next_atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
    for _ in 0..2 {
        assert_eq!(
            pass_theme(&ctx, with_system_theme(None)),
            (Theme::Light, vec![])
        );
    }

    // An immediate viewport runs its whole pass, hooks included, inside the root's
    // (`egui/src/context.rs:3988-3995` registers the renderer eframe calls); egui drains every
    // viewport's commands only at the end of the outermost pass (`:2799-2811`), so the root's
    // output hook must still know that the root's input was filled.
    let ctx = bare_context();
    ctx.set_embed_viewports(false);
    next_atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
    egui::Context::set_immediate_viewport_renderer(|ctx, viewport| {
        let mut input = with_system_theme(None);
        input.viewport_id = viewport.ids.this;
        input
            .viewports
            .insert(viewport.ids.this, egui::ViewportInfo::default());
        let mut show = viewport.viewport_ui_cb;
        let _ = pass(ctx, input, |ui| show(ui));
    });
    let child = egui::ViewportId::from_hash_of("immediate child");
    for n in 0..2 {
        let out = pass(&ctx, with_system_theme(None), |ui| {
            ui.ctx()
                .show_viewport_immediate(child, egui::ViewportBuilder::default(), |_, _| {});
        });
        for (viewport, vo) in &out.viewport_output {
            assert!(
                !vo.commands
                    .contains(&egui::ViewportCommand::SetTheme(SystemTheme::SystemDefault)),
                "pass {n}, {viewport:?}: {:?}",
                vo.commands
            );
        }
        if n == 0 {
            assert_eq!(
                set_theme_commands(&out),
                vec![SystemTheme::Light],
                "the root's title bar follows the OS mode with an immediate viewport open"
            );
        }
    }
    Ok(())
}

/// M7-02: once an atlas with an OS mode has told the title bar its scheme, an atlas with none
/// (a builder atlas without `NextBuilder::os_mode`) or `ThemeAtlas::clear` hands the window back
/// to egui's own `SystemDefault`, once, so the title bar follows the scheme egui draws in.
#[test]
fn an_atlas_without_an_os_mode_restores_egui_s_window_theme() -> TestResult {
    use egui::{SystemTheme, Theme};

    type Leave<'a> = &'a dyn Fn(&egui::Context);
    let plain = next_atlas(Preset::KdeBreeze)?;
    let leave: [(&str, Leave<'_>); 2] = [
        ("a preset atlas", &|ctx| plain.install(ctx)),
        ("clear", &ThemeAtlas::clear),
    ];
    for (name, leave) in leave {
        let ctx = bare_context();
        next_atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
        assert_eq!(
            pass_theme(&ctx, with_system_theme(None)),
            (Theme::Light, vec![SystemTheme::Light]),
            "{name}: the OS mode told the title bar"
        );
        leave(&ctx);
        assert_eq!(
            pass_theme(&ctx, with_system_theme(None)),
            (Theme::Dark, vec![SystemTheme::SystemDefault]),
            "{name}: egui's fallback theme, and the window back on egui's own command"
        );
        assert_eq!(
            pass_theme(&ctx, with_system_theme(None)),
            (Theme::Dark, vec![]),
            "{name}: sent once"
        );
        next_atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
        assert_eq!(
            pass_theme(&ctx, with_system_theme(None)),
            (Theme::Light, vec![SystemTheme::Light]),
            "{name}: an atlas with an OS mode again tells the title bar again"
        );
    }

    // A pinned preference: egui's own command reached the window, and the plugin sends none.
    let ctx = bare_context();
    next_atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
    let _ = pass_theme(&ctx, with_system_theme(None));
    ctx.set_theme(Theme::Dark);
    plain.install(&ctx);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Dark, vec![SystemTheme::Dark]),
        "pinned: egui's command alone"
    );
    // Back to `System`: egui sends `SystemDefault` itself, and the plugin adds no second one.
    ctx.set_theme(egui::ThemePreference::System);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Dark, vec![SystemTheme::SystemDefault]),
        "System again: egui's own command, once"
    );
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Dark, vec![])
    );
    Ok(())
}

/// After `ThemeAtlas::clear` the install plugin is inert: it fills no colour scheme, rewrites
/// no title-bar command and paints no focus ring.
#[test]
fn after_clear_the_plugin_is_inert() -> TestResult {
    let (ctx, _, probe) = ring_harness(Preset::Adwaita)?;
    let atlas = next_atlas_with_os_mode(Preset::Adwaita, Scheme::Light)?;
    atlas.install(&ctx);
    let stroke = atlas
        .focus_ring(ctx.theme())
        .ok_or("the preset states a focus ring")?
        .stroke;
    ThemeAtlas::clear(&ctx);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (egui::Theme::Dark, vec![egui::SystemTheme::SystemDefault]),
        "egui's fallback theme and egui's own command"
    );
    let show = &mut |ui: &mut egui::Ui| ui.button("b");
    let first = pass_ui(&ctx, egui::RawInput::default(), show);
    watch(&probe, &[first.layer_id]);
    let focused = pass_ui(&ctx, tab_press(), show);
    assert!(focused.has_focus(), "the button took the focus");
    assert_eq!(rings_on(&seen(&probe), first.layer_id, stroke), vec![]);
    Ok(())
}

/// §13 T6 (a)–(e), T5 at a factor of `1.0` and T14 (a)'s font-plan clause.
mod t6_fonts {
    use std::sync::Arc;

    use egui::{FontData, FontDefinitions, FontFamily, FontId, TextStyle};
    use native_theme::next::{
        FontStyle as NextSlant, Preset, ResolvedTheme, TextStyle as NextText, Theme, ThemeContext,
        WidgetState,
    };
    use native_theme::theme::FontStyle;

    use super::{TestResult, next_schemes, pass};
    use crate::convert::clamp_length;
    use egui::epaint::text::{Tag, VariationCoords};

    use crate::fonts::{FontBytes, FontPlan};
    use crate::next::font_definitions;
    use crate::{Note, Role, RoleVariant, ThemeAtlas};

    /// A bundled preset on the 0.8.0 model resolved for the light scheme.
    fn light(preset: Preset) -> ResolvedTheme {
        Theme::preset(preset).resolve(&ThemeContext::light())
    }

    /// A 0.8.0 slant as the font plan takes it.
    fn slant(style: NextSlant) -> Result<FontStyle, &'static str> {
        match style {
            NextSlant::Normal => Ok(FontStyle::Normal),
            NextSlant::Italic => Ok(FontStyle::Italic),
            NextSlant::Oblique => Ok(FontStyle::Oblique),
            _ => Err("a slant the font plan has no face for"),
        }
    }

    /// `text`'s family, weight and slant set to these.
    fn set_face(text: &mut NextText, family: &str, weight: u16, style: NextSlant) {
        text.family = Arc::from(family);
        text.weight = weight;
        text.style = style;
    }

    /// egui's bundled `Hack`, `&'static` (`epaint_default_fonts-0.37.0/src/lib.rs:20`).
    fn hack() -> &'static [u8] {
        epaint_default_fonts::HACK_REGULAR
    }

    /// `bytes` with the `head` table's `unitsPerEm` overwritten with `0`. OpenType's table
    /// directory holds `numTables` at offset 4 and 16-byte records from offset 12 (`tag`,
    /// `checksum`, `offset`, `length`); in `head`, `unitsPerEm` sits at offset 18, after
    /// `majorVersion`, `minorVersion`, `fontRevision`, `checksumAdjustment`, `magicNumber`
    /// and `flags`. read-fonts checks no checksum, so the patched file still parses.
    fn with_zero_units_per_em(bytes: &[u8]) -> Vec<u8> {
        let mut out = bytes.to_vec();
        let u16_at = |b: &[u8], at: usize| {
            u16::from_be_bytes([*b.get(at).unwrap(), *b.get(at + 1).unwrap()])
        };
        let u32_at = |b: &[u8], at: usize| {
            u32::from_be_bytes([
                *b.get(at).unwrap(),
                *b.get(at + 1).unwrap(),
                *b.get(at + 2).unwrap(),
                *b.get(at + 3).unwrap(),
            ])
        };
        let num_tables = usize::from(u16_at(&out, 4));
        let head = (0..num_tables)
            .map(|i| 12 + 16 * i)
            .find(|&record| out.get(record..record + 4) == Some(b"head"))
            .map(|record| u32_at(&out, record + 8) as usize)
            .unwrap();
        out.get_mut(head + 18..head + 20)
            .unwrap()
            .copy_from_slice(&[0, 0]);
        out
    }

    /// `plan` with a face of `bytes` for `text`'s family, weight and slant.
    fn face_for(
        plan: FontPlan,
        text: &NextText,
        bytes: FontBytes,
    ) -> Result<FontPlan, &'static str> {
        Ok(plan.face(&text.family, text.weight, slant(text.style)?, bytes))
    }

    /// A plan with a face of `bytes` for `t`'s body text.
    fn plan_for(t: &ResolvedTheme, bytes: &'static [u8]) -> Result<FontPlan, &'static str> {
        face_for(
            FontPlan::new(),
            &t.typography.body,
            FontBytes::Static(bytes),
        )
    }

    /// T6 (a): never a `FontFamily::Name`; the emoji tail survives; an empty plan is a no-op.
    #[test]
    fn t6_a_never_a_name_family_and_an_empty_plan_is_a_no_op() -> TestResult {
        let [t, t_inactive, dark, dark_inactive] = next_schemes(&Theme::preset(Preset::KdeBreeze));
        let (defs, notes) = font_definitions(&t, &FontPlan::new())?;
        assert_eq!(defs, FontDefinitions::default());
        assert!(notes.is_empty());

        let plan = face_for(
            plan_for(&t, hack())?,
            &t.typography.monospace,
            FontBytes::Static(hack()),
        )?;
        let (defs, _) = font_definitions(&t, &plan)?;
        assert!(
            defs.families
                .keys()
                .all(|f| matches!(f, FontFamily::Proportional | FontFamily::Monospace))
        );
        let stock = FontDefinitions::default();
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let chain = defs.families.get(&family).ok_or("a bound family")?;
            let stock_chain = stock.families.get(&family).ok_or("a stock family")?;
            assert_eq!(
                chain.get(1..),
                Some(stock_chain.as_slice()),
                "{family}: the head is the plan's face and the rest egui's own chain, emoji tail included"
            );
        }

        let atlas = ThemeAtlas::next_builder(&t, &t_inactive, &dark, &dark_inactive)
            .fonts(plan)
            .build()?;
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let scheme = atlas.scheme(theme);
            for style in std::iter::once(&scheme.base).chain(scheme.cells.iter().flatten()) {
                for id in style
                    .text_styles
                    .values()
                    .chain(style.override_font_id.iter())
                {
                    assert!(
                        matches!(id.family, FontFamily::Proportional | FontFamily::Monospace),
                        "{theme:?}: {id:?}"
                    );
                }
            }
        }
        Ok(())
    }

    /// T6 (b): a face epaint would panic on, or divide by zero on, is dropped before epaint
    /// sees it. The cut-short face ends inside its table directory: read-fonts reads only the
    /// directory when it opens a face (`FontRef::new`, read-fonts 0.41.0 `src/lib.rs` lines 349–351)
    /// and never checks a table's range, and Hack's 17 records end at byte 284 with `head` at
    /// 284..338, so a cut after the directory would still parse.
    #[test]
    fn t6_b_an_invalid_face_is_dropped_with_a_note() -> TestResult {
        let mut t = light(Preset::Adwaita);
        let family: Arc<str> = Arc::clone(&t.typography.body.family);
        set_face(&mut t.typography.body, &family, 400, NextSlant::Normal);
        let short: Arc<[u8]> = Arc::from(hack().get(..200).ok_or("Hack's first 200 bytes")?);
        let cases: Vec<(&str, FontPlan)> = vec![
            (
                "garbage bytes",
                FontPlan::new().face(
                    &family,
                    400,
                    FontStyle::Normal,
                    FontBytes::Static(b"this is not a font file"),
                ),
            ),
            (
                "a face cut short",
                FontPlan::new().face(&family, 400, FontStyle::Normal, FontBytes::Shared(short)),
            ),
            (
                "collection index 1 of a single face",
                FontPlan::new().face_at(
                    &family,
                    Some(400),
                    FontStyle::Normal,
                    FontBytes::Static(hack()),
                    1,
                ),
            ),
            (
                "unitsPerEm 0",
                FontPlan::new().face(
                    &family,
                    400,
                    FontStyle::Normal,
                    FontBytes::Shared(Arc::from(with_zero_units_per_em(hack()))),
                ),
            ),
        ];
        let stock = FontDefinitions::default();
        for (label, plan) in cases {
            let (defs, notes) = font_definitions(&t, &plan)?;
            assert_eq!(
                defs.families.get(&FontFamily::Proportional),
                stock.families.get(&FontFamily::Proportional),
                "{label}: the family keeps egui's own faces"
            );
            assert!(
                !defs
                    .font_data
                    .contains_key("native-theme-egui/proportional"),
                "{label}"
            );
            let invalid: Vec<&Note> = notes
                .iter()
                .filter(|n| matches!(n, Note::FontDataInvalid { .. }))
                .collect();
            assert_eq!(
                invalid,
                vec![&Note::FontDataInvalid {
                    family: Arc::clone(&family)
                }],
                "{label}"
            );
            let ctx = egui::Context::default();
            ctx.set_fonts(defs);
            let _ = pass(&ctx, egui::RawInput::default(), |ui| {
                ui.label("laid out with the plan's definitions");
            });
        }
        Ok(())
    }

    /// T6 (b): every face of the plan is validated before one is chosen (§8.2), so a broken
    /// best match does not hide a valid face of its family, and a broken face the theme never
    /// asks for still gets its note.
    #[test]
    fn t6_b_every_face_is_validated_before_one_is_chosen() -> TestResult {
        let mut t = light(Preset::Adwaita);
        set_face(&mut t.typography.body, "Probe", 400, NextSlant::Normal);
        set_face(
            &mut t.typography.monospace,
            "Probe Mono",
            400,
            NextSlant::Normal,
        );
        let garbage = FontBytes::Static(b"this is not a font file");
        let plan = FontPlan::new()
            .face("Probe", 400, FontStyle::Normal, garbage.clone())
            .face("Probe", 700, FontStyle::Normal, FontBytes::Static(hack()))
            .face("Other", 400, FontStyle::Normal, garbage)
            .face(
                "Probe Mono",
                400,
                FontStyle::Normal,
                FontBytes::Static(hack()),
            );
        let (defs, notes) = font_definitions(&t, &plan)?;
        let head = defs
            .families
            .get(&FontFamily::Proportional)
            .and_then(|chain| chain.first())
            .and_then(|name| defs.font_data.get(name))
            .ok_or("a face heads the chain")?;
        assert!(head.bytes() == hack(), "the valid 700 face heads the chain");
        assert_eq!(
            notes,
            vec![
                Note::FontDataInvalid {
                    family: Arc::from("Probe")
                },
                Note::FontDataInvalid {
                    family: Arc::from("Other")
                },
                Note::FontWeightAxisUnsupported {
                    family: Arc::from("Probe")
                },
            ]
        );
        Ok(())
    }

    /// T6 (b): a base that binds neither family still gives definitions that bind both, however
    /// few of the plan's faces survive, so the unbound-family panic
    /// (`epaint/src/text/fonts.rs:1025`) stays unreachable; an empty chain lays text out.
    #[test]
    fn t6_b_both_families_are_bound_whatever_the_base_binds() -> TestResult {
        let t = light(Preset::Adwaita);
        let mut base = FontDefinitions::default();
        base.families.clear();
        let garbage = FontBytes::Static(b"this is not a font file");
        let cases: Vec<(&str, FontPlan)> = vec![
            ("an empty plan", FontPlan::new().with_base(base.clone())),
            (
                "a plan whose faces all fail the parse",
                face_for(
                    face_for(FontPlan::new(), &t.typography.body, garbage.clone())?,
                    &t.typography.monospace,
                    garbage,
                )?
                .with_base(base.clone()),
            ),
            (
                "a plan with no face of either family",
                FontPlan::new()
                    .face(
                        "native-theme-egui no such family",
                        400,
                        FontStyle::Normal,
                        FontBytes::Static(hack()),
                    )
                    .with_base(base),
            ),
        ];
        for (label, plan) in cases {
            let (defs, _) = font_definitions(&t, &plan)?;
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                assert!(defs.families.contains_key(&family), "{label}: {family}");
            }
            let ctx = egui::Context::default();
            ctx.set_fonts(defs);
            for _ in 0..2 {
                let _ = pass(&ctx, egui::RawInput::default(), |ui| {
                    ui.label("proportional");
                    ui.monospace("monospace");
                    ui.heading("heading");
                });
            }
        }
        Ok(())
    }

    /// T6 (c): a family the OS has no face of is reported, and drawn in the family the
    /// platform draws in its place — `native_theme::fonts::substitute_family_cached`,
    /// fontconfig's best match — whose face heads the chain; where the platform gives no
    /// substitute, egui's own face stays in that family's place: where `fc-match` cannot be run,
    /// on macOS and Windows, and where `fc-match` does not answer within its bound (2 s,
    /// `SUBPROCESS_TIMEOUT` in native-theme's `src/detect.rs`), as under a heavy load. The
    /// answers are read from the cache the plan asked, after it, so the test checks the drawing
    /// of the answer the plan had, not of a second ask that load can time out differently.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn t6_c_a_family_no_system_has_is_reported_and_drawn_in_the_platform_substitute() -> TestResult
    {
        let mut t = light(Preset::Adwaita);
        let pid = std::process::id();
        let sans: Arc<str> = Arc::from(format!("native-theme-egui-no-such-sans-{pid}"));
        let mono: Arc<str> = Arc::from(format!("native-theme-egui-no-such-mono-{pid}"));
        t.typography.body.family = Arc::clone(&sans);
        t.typography.monospace.family = Arc::clone(&mono);
        let plan = crate::next::font_plan_from_system(&t)?;
        let substituted = |text: &NextText| -> Result<_, &'static str> {
            let style = slant(text.style)?;
            Ok(
                native_theme::fonts::substitute_family_cached(&text.family).and_then(
                    |substitute| native_theme::fonts::system_face(&substitute, text.weight, style),
                ),
            )
        };
        let sans_face = substituted(&t.typography.body)?;
        let mono_face = substituted(&t.typography.monospace)?;
        let (defs, notes) = font_definitions(&t, &plan)?;
        let unavailable: Vec<&Note> = notes
            .iter()
            .filter(|n| matches!(n, Note::FontFamilyUnavailable { .. }))
            .collect();
        assert_eq!(
            unavailable,
            vec![
                &Note::FontFamilyUnavailable {
                    family: sans,
                    substitute: sans_face.as_ref().map(|face| Arc::clone(&face.family)),
                },
                &Note::FontFamilyUnavailable {
                    family: mono,
                    substitute: mono_face.as_ref().map(|face| Arc::clone(&face.family)),
                },
            ]
        );
        let fontconfig_platform = cfg!(all(
            unix,
            not(target_os = "macos"),
            not(target_os = "ios"),
            not(target_os = "android")
        ));
        let fc_match_runs = std::process::Command::new("fc-match")
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success());
        if !(fontconfig_platform && fc_match_runs) {
            println!("t6_c: fc-match not run here; egui's own faces stay");
            assert_eq!(plan.face_count(), 0);
            assert_eq!(notes.len(), 2);
            assert_eq!(defs, FontDefinitions::default());
            return Ok(());
        }
        let own = FontDefinitions::default();
        assert_eq!(
            plan.face_count(),
            [&sans_face, &mono_face].into_iter().flatten().count()
        );
        for (family, key, face) in [
            (
                FontFamily::Proportional,
                "native-theme-egui/proportional",
                &sans_face,
            ),
            (
                FontFamily::Monospace,
                "native-theme-egui/monospace",
                &mono_face,
            ),
        ] {
            let head = defs
                .families
                .get(&family)
                .and_then(|chain| chain.first())
                .map(String::as_str);
            let Some(face) = face else {
                println!("t6_c: {family}: no substitute from fc-match; egui's own face stays");
                assert!(!defs.font_data.contains_key(key), "{family}");
                assert_eq!(
                    head,
                    own.families
                        .get(&family)
                        .and_then(|chain| chain.first())
                        .map(String::as_str),
                    "{family}: egui's own face heads the chain"
                );
                continue;
            };
            let data = defs
                .font_data
                .get(key)
                .ok_or_else(|| format!("{family}: the substitute's face is not registered"))?;
            assert_eq!(data.bytes(), face.data.as_ref(), "{family}");
            assert_eq!(data.index, face.index, "{family}");
            assert_eq!(
                head,
                Some(key),
                "{family}: the substitute's face heads the chain"
            );
        }
        Ok(())
    }

    /// T6 (d): the face `select_face` picks heads its chain, at the theme's `wght`.
    #[test]
    fn t6_d_the_chosen_faces_head_the_chains_at_the_asked_weight() -> TestResult {
        let mut t = light(Preset::Adwaita);
        set_face(&mut t.typography.body, "Plan Sans", 700, NextSlant::Normal);
        set_face(
            &mut t.typography.monospace,
            "Plan Mono",
            400,
            NextSlant::Normal,
        );
        let plan = FontPlan::new()
            .face(
                "Plan Sans",
                400,
                FontStyle::Normal,
                FontBytes::Static(hack()),
            )
            .face(
                "Plan Sans",
                700,
                FontStyle::Normal,
                FontBytes::Static(epaint_default_fonts::UBUNTU_LIGHT),
            )
            .face(
                "Plan Sans",
                400,
                FontStyle::Italic,
                FontBytes::Static(epaint_default_fonts::NOTO_EMOJI_REGULAR),
            )
            // lower case on purpose: CSS Fonts 4 §5.1 caseless family matching (§8.2)
            .face(
                "plan mono",
                400,
                FontStyle::Normal,
                FontBytes::Static(epaint_default_fonts::EMOJI_ICON),
            );
        let (defs, notes) = font_definitions(&t, &plan)?;
        assert!(notes.is_empty(), "{notes:?}");
        let head = |family: FontFamily| {
            defs.families
                .get(&family)
                .and_then(|chain| chain.first())
                .and_then(|name| defs.font_data.get(name))
                .map(Arc::clone)
                .ok_or("a face heads the chain")
        };
        let sans = head(FontFamily::Proportional)?;
        assert_eq!(sans.bytes(), epaint_default_fonts::UBUNTU_LIGHT);
        assert_eq!(
            sans.tweak.coords,
            VariationCoords::new([(Tag::new(b"wght"), 700.0)])
        );
        let mono = head(FontFamily::Monospace)?;
        assert_eq!(mono.bytes(), epaint_default_fonts::EMOJI_ICON);
        assert_eq!(
            mono.tweak.coords,
            VariationCoords::new([(Tag::new(b"wght"), 400.0)])
        );
        Ok(())
    }

    /// T6 (e): a `FontFamily::Name` family of the plan's base survives, chain and data intact.
    #[test]
    fn t6_e_a_name_family_of_the_base_survives() -> TestResult {
        let t = light(Preset::Adwaita);
        let app = FontFamily::Name("app".into());
        let mut base = FontDefinitions::default();
        base.font_data.insert(
            "app-face".to_owned(),
            Arc::new(FontData::from_static(hack())),
        );
        base.families
            .insert(app.clone(), vec!["app-face".to_owned()]);
        let plan = plan_for(&t, hack())?.with_base(base.clone());
        let (defs, _) = font_definitions(&t, &plan)?;
        assert_eq!(defs.families.get(&app), base.families.get(&app));
        assert_eq!(
            defs.font_data.get("app-face"),
            base.font_data.get("app-face")
        );
        Ok(())
    }

    /// T5 at a text-scaling factor of `1.0`, once with no plan — egui's default faces, the
    /// default install — and once with egui's bundled `Hack` as the Body face: §6.15 with
    /// egui's own `row_height` as the oracle, and §6.6's slider `expansion`.
    #[test]
    fn t5_line_spacing_matches_egui_row_height_with_and_without_a_plan() -> TestResult {
        for &preset in Preset::ALL {
            for with_plan in [false, true] {
                let [light, light_inactive, dark, dark_inactive] =
                    next_schemes(&Theme::preset(preset));
                let builder =
                    ThemeAtlas::next_builder(&light, &light_inactive, &dark, &dark_inactive);
                let (atlas, defs) = if with_plan {
                    let plan = plan_for(&light, hack())?;
                    let (defs, _) = font_definitions(&light, &plan)?;
                    (builder.fonts(plan).build()?, defs)
                } else {
                    (builder.build()?, FontDefinitions::default())
                };
                let ctx = egui::Context::default();
                ctx.set_fonts(defs);
                let _ = pass(&ctx, egui::RawInput::default(), |_| {});
                for (theme, t) in [(egui::Theme::Light, &light), (egui::Theme::Dark, &dark)] {
                    let scheme = atlas.scheme(theme);
                    let size = scheme
                        .base
                        .text_styles
                        .get(&TextStyle::Body)
                        .ok_or("a Body size")?
                        .size;
                    let row = ctx.fonts_mut(|f| f.row_height(&FontId::proportional(size)));
                    let want = t.typography.line_height_multiplier * size;
                    let expected = clamp_length(want - row);
                    for style in std::iter::once(&scheme.base).chain(scheme.cells.iter().flatten())
                    {
                        assert_eq!(
                            style.spacing.extra_text_line_spacing, expected,
                            "{preset:?} {theme:?} plan={with_plan}"
                        );
                    }
                    // Every `Role::Slider` cell, in every variant (spec §13 T5).
                    let d = t.slider.thumb(WidgetState::NONE).min_size[0]
                        .ok_or("the preset states the slider thumb's diameter")?;
                    for variant in RoleVariant::all() {
                        let slider = scheme.cell(Role::Slider, *variant);
                        let widgets = &slider.visuals.widgets;
                        for state in [
                            &widgets.noninteractive,
                            &widgets.inactive,
                            &widgets.hovered,
                            &widgets.active,
                            &widgets.open,
                        ] {
                            let w = state.fg_stroke.width;
                            let expected_e = if d.is_finite() {
                                let thickness = row.max(slider.spacing.interact_size.y);
                                ((clamp_length(d) - 0.8 * thickness) * 0.5).min(0.0) - w
                            } else {
                                -w
                            };
                            assert_eq!(
                                state.expansion, expected_e,
                                "{preset:?} {theme:?} {variant:?} plan={with_plan}"
                            );
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// T14 (a)'s font-plan clause: an install whose plan found no face restores egui's chain.
    #[test]
    fn t14_a_an_install_whose_plan_found_no_face_restores_egui_s_chain() -> TestResult {
        let [t, t_inactive, dark, dark_inactive] = next_schemes(&Theme::preset(Preset::Adwaita));
        let builder = || ThemeAtlas::next_builder(&t, &t_inactive, &dark, &dark_inactive);
        let ctx = egui::Context::default();
        ctx.set_fonts(FontDefinitions::empty());
        let with_face = builder().fonts(plan_for(&t, hack())?).build()?;
        with_face.install(&ctx);
        let _ = pass(&ctx, egui::RawInput::default(), |_| {});
        let head = ctx.fonts(|f| {
            f.definitions()
                .families
                .get(&FontFamily::Proportional)
                .and_then(|chain| chain.first().cloned())
        });
        assert_eq!(head.as_deref(), Some("native-theme-egui/proportional"));

        let unrelated = FontPlan::new().face(
            "Unrelated",
            400,
            FontStyle::Normal,
            FontBytes::Static(hack()),
        );
        let none_found = builder().fonts(unrelated).build()?;
        none_found.install(&ctx);
        let _ = pass(&ctx, egui::RawInput::default(), |_| {});
        let chain = ctx.fonts(|f| {
            f.definitions()
                .families
                .get(&FontFamily::Proportional)
                .cloned()
        });
        assert_eq!(
            chain,
            FontDefinitions::default()
                .families
                .get(&FontFamily::Proportional)
                .cloned()
        );
        Ok(())
    }
}

/// §13 T18 (b)–(f), (h) and T4 (c).
mod t18_accessors {
    use std::sync::Arc;

    use egui::FontId;
    use native_theme::AccessibilityPreferences;
    use native_theme::theme::{
        ColorMode, FontStyle, ResolvedFontSpec, ResolvedPadding, ResolvedTheme,
    };

    use super::{pass, resolved};
    use crate::convert::to_color32;
    use crate::{
        NativeThemeUiExt, Note, Role, RoleVariant, TextRole, ThemeAtlas, scaled_text_size,
    };

    /// §4.7's table, spelled out here so the test does not read it through the accessor.
    fn role_font_mut(t: &mut ResolvedTheme, role: Role) -> &mut ResolvedFontSpec {
        match role {
            Role::Button => &mut t.button.font,
            Role::Input => &mut t.input.font,
            Role::Checkbox => &mut t.checkbox.font,
            Role::Menu => &mut t.menu.font,
            Role::Tooltip => &mut t.tooltip.font,
            Role::Tab => &mut t.tab.font,
            Role::Sidebar => &mut t.sidebar.font,
            Role::Toolbar => &mut t.toolbar.font,
            Role::StatusBar => &mut t.status_bar.font,
            Role::Popover => &mut t.popover.font,
            Role::ComboBox => &mut t.combo_box.font,
            Role::SegmentedControl => &mut t.segmented_control.font,
            Role::Expander => &mut t.expander.font,
            Role::Link => &mut t.link.font,
            Role::List => &mut t.list.item_font,
            Role::Dialog => &mut t.dialog.body_font,
            Role::Window => &mut t.window.title_bar_font,
            Role::Scrollbar
            | Role::Slider
            | Role::ProgressBar
            | Role::Splitter
            | Role::Separator
            | Role::Switch
            | Role::Spinner
            | Role::Card => &mut t.defaults.font,
        }
    }

    fn reads_the_defaults_font(role: Role) -> bool {
        matches!(
            role,
            Role::Scrollbar
                | Role::Slider
                | Role::ProgressBar
                | Role::Splitter
                | Role::Separator
                | Role::Switch
                | Role::Spinner
                | Role::Card
        )
    }

    /// T18 (a): `default_button` is the theme's default button where it states a fill, and `None`
    /// where it does not.
    #[test]
    fn t18_a_default_button_is_the_themes_or_none() {
        let light = resolved("kde-breeze", ColorMode::Light);
        let rgb = egui::Color32::from_rgb;
        // kde-breeze light's `[light.button]`, at `[light.defaults.border]`'s `line_width_px`, 1
        let frame = egui::Stroke::new(1.0, rgb(0x87, 0xc0, 0xdd));
        let highlight = egui::Stroke::new(1.0, rgb(0x3d, 0xae, 0xe9));
        assert_eq!(
            crate::default_button(&light),
            Some(crate::DefaultButton {
                fill: rgb(0xd6, 0xec, 0xf8),
                text: rgb(0x23, 0x26, 0x29),
                stroke: frame,
                hover_stroke: highlight,
                focus_stroke: highlight,
            })
        );
        assert_eq!(
            crate::default_button(&resolved("adwaita", ColorMode::Light)),
            None
        );
        let mut text_only = light.clone();
        text_only.button.default_button_background = None;
        text_only.button.default_button_border_color = None;
        assert!(text_only.button.default_button_text_color.is_some());
        assert_eq!(crate::default_button(&text_only), None);

        // No frame colour of its own: the button's border colour, at the border's width.
        let mut unframed = light.clone();
        unframed.button.default_button_border_color = None;
        let border = egui::Stroke::new(
            light.button.border.line_width,
            to_color32(light.button.border.color),
        );
        assert_ne!(border, frame);
        assert_eq!(
            crate::default_button(&unframed).map(|d| d.stroke),
            Some(border)
        );
        // No label colour of its own: the button's. kde-breeze states the two alike, so the
        // button's is set apart for the test.
        let mut unlettered = light.clone();
        unlettered.button.default_button_text_color = None;
        unlettered.button.font.color = native_theme::color::Rgba::rgb(1, 2, 3);
        assert_eq!(
            crate::default_button(&unlettered).map(|d| d.text),
            Some(to_color32(unlettered.button.font.color))
        );

        let mut unfocused = light.clone();
        unfocused.button.focus_border_color = None;
        let strokes = |t: &ResolvedTheme| {
            crate::default_button(t).map(|d| (d.stroke, d.hover_stroke, d.focus_stroke))
        };
        assert_eq!(strokes(&unfocused), Some((frame, highlight, highlight)));
        unfocused.button.hover_border_color = None;
        assert_eq!(strokes(&unfocused), Some((frame, frame, frame)));
    }

    /// T18 (a): `selection_inactive_background`, `selection_inactive_text_color`,
    /// `list_header_hover_background` and `list_header_active_background` return their
    /// leaves.
    #[test]
    fn t18_a_the_inactive_selection_and_header_accessors_are_their_leaves() {
        let rgb = egui::Color32::from_rgb;
        // kde-breeze's `[light.defaults]`, `[light.list]`, `[dark.defaults]`, `[dark.list]`;
        // adwaita states no header section fill
        for (preset, mode, inactive, inactive_text, header) in [
            (
                "kde-breeze",
                ColorMode::Light,
                Some(rgb(0xc2, 0xe0, 0xf5)),
                Some(rgb(0x23, 0x26, 0x29)),
                Some(rgb(0xd6, 0xec, 0xf8)),
            ),
            (
                "kde-breeze",
                ColorMode::Dark,
                Some(rgb(0x1b, 0x41, 0x55)),
                Some(rgb(0xfc, 0xfc, 0xfc)),
                Some(rgb(0x2d, 0x46, 0x55)),
            ),
            ("adwaita", ColorMode::Light, None, None, None),
            ("adwaita", ColorMode::Dark, None, None, None),
        ] {
            let t = resolved(preset, mode);
            let at = format!("{preset} {mode:?}");
            assert_eq!(
                crate::selection_inactive_background(&t),
                to_color32(t.defaults.selection_inactive_background),
                "{at}"
            );
            assert_eq!(
                crate::selection_inactive_text_color(&t),
                to_color32(t.defaults.selection_inactive_text_color),
                "{at}"
            );
            assert_eq!(
                crate::list_header_hover_background(&t),
                t.list.header_hover_background.map(to_color32),
                "{at}"
            );
            assert_eq!(
                crate::list_header_active_background(&t),
                t.list.header_active_background.map(to_color32),
                "{at}"
            );
            if let Some(want) = inactive {
                assert_eq!(crate::selection_inactive_background(&t), want, "{at}");
            }
            if let Some(want) = inactive_text {
                assert_eq!(crate::selection_inactive_text_color(&t), want, "{at}");
            }
            assert_eq!(crate::list_header_hover_background(&t), header, "{at}");
            assert_eq!(crate::list_header_active_background(&t), header, "{at}");
        }
    }

    /// T18 (b), the multi-line field: `text_area_margin` is `text_area.border`'s padding as
    /// `input_margin` is the input's, and `text_area_frame` strokes the field at
    /// `text_area.border.line_width` in `text_area.border.color` at rest, rounded
    /// `text_area.border.corner_radius`.
    #[test]
    fn t18_b_text_area_margin_and_frame_are_the_text_areas() {
        let mut t = resolved("adwaita", ColorMode::Light);
        let colour = native_theme::color::Rgba::rgb(1, 2, 3);
        t.text_area.border.line_width = 2.0;
        t.text_area.border.corner_radius = 7.0;
        t.text_area.border.color = colour;
        t.text_area.border.padding = ResolvedPadding {
            top: Some(5.0),
            right: None,
            bottom: Some(5.0),
            left: Some(5.0),
        };
        let m = crate::text_area_margin(&t);
        assert_eq!((m.left, m.top, m.bottom), (7, 7, 7), "5 + the 2px line");
        assert_eq!(
            m.right,
            crate::input_margin(&t).right,
            "input_margin's where unstated"
        );

        let ctx = egui::Context::default();
        let atlas = ThemeAtlas::builder("t18b-area", &t, &t).build();
        atlas.install(&ctx);
        let id = egui::Id::unique("t18b-area");
        let mut text = String::new();
        let mut frame = None;
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                let f = crate::text_area_frame(ui, id, &t);
                frame = Some(f);
                ui.add(egui::TextEdit::multiline(&mut text).id(id).frame(f));
            });
        });
        assert_eq!(
            frame.map(|f| f.stroke),
            Some(egui::Stroke::new(2.0, to_color32(colour)))
        );
        assert_eq!(
            frame.map(|f| f.corner_radius),
            Some(egui::CornerRadius::same(7))
        );
    }

    /// T18 (b): a stated side is the side plus the border's line width; `None` and `NaN` take
    /// the «input» cell's `spacing.button_padding` component as egui narrows it to a `Margin`,
    /// the padding egui's own `TextEdit` frame takes in that scope
    /// (`egui-0.37.0/src/theme/default_style.rs`, `StyleProvider<TextEditStyle>`).
    #[test]
    fn t18_b_input_margin_adds_the_line_width_to_stated_sides_only() {
        let mut t = resolved("adwaita", ColorMode::Light);
        t.input.border.line_width = 1.5;
        t.input.border.padding = ResolvedPadding {
            top: Some(3.0),
            right: None,
            bottom: Some(f32::NAN),
            left: Some(7.0),
        };
        let m = crate::input_margin(&t);
        // 7 + 1.5 = 8.5 and 3 + 1.5 = 4.5, each rounded to a whole point, half away from zero
        assert_eq!((m.left, m.top), (9, 5));
        let cell = egui::Margin::from(
            ThemeAtlas::builder("t18b-input", &t, &t)
                .build()
                .scheme(egui::Theme::Light)
                .cell(Role::Input, RoleVariant::Normal)
                .spacing
                .button_padding,
        );
        assert_eq!((m.right, m.bottom), (cell.right, cell.bottom));
    }

    /// T18 (c): each role's weight is its own font's — `font` for the fourteen, `list.item_font`,
    /// `dialog.body_font`, `window.title_bar_font`, and `defaults.font` for the other eight.
    #[test]
    fn t18_c_role_font_weight_reads_the_roles_own_font() {
        let mut t = resolved("adwaita", ColorMode::Light);
        let mut expected = Vec::new();
        for (i, role) in Role::all().iter().enumerate() {
            let weight = if reads_the_defaults_font(*role) {
                900
            } else {
                100 + u16::try_from(i).unwrap()
            };
            role_font_mut(&mut t, *role).weight = weight;
            expected.push((*role, weight));
        }
        // fonts no role reads stay out of the way
        t.list.header_font.weight = 150;
        t.dialog.title_font.weight = 160;
        for (role, weight) in expected {
            assert_eq!(crate::role_font_weight(&t, role), weight, "{role:?}");
        }
    }

    /// T18 (d): `true` exactly when the role's font is slanted and `defaults.font` is upright.
    #[test]
    fn t18_d_role_font_is_italic_only_where_the_installed_face_is_upright() {
        for role in Role::all() {
            let mut t = resolved("adwaita", ColorMode::Light);
            for r in Role::all() {
                role_font_mut(&mut t, *r).style = FontStyle::Normal;
            }
            t.defaults.font.style = FontStyle::Normal;
            assert!(
                !crate::role_font_is_italic(&t, *role),
                "{role:?}: every font upright"
            );
            for slant in [FontStyle::Italic, FontStyle::Oblique] {
                role_font_mut(&mut t, *role).style = slant;
                // the eight roles whose font is `defaults.font` slant the installed face itself
                assert_eq!(
                    crate::role_font_is_italic(&t, *role),
                    !reads_the_defaults_font(*role),
                    "{role:?} {slant:?}"
                );
                t.defaults.font.style = FontStyle::Oblique;
                assert!(
                    !crate::role_font_is_italic(&t, *role),
                    "{role:?}: defaults.font slanted"
                );
                t.defaults.font.style = FontStyle::Normal;
                role_font_mut(&mut t, *role).style = FontStyle::Normal;
            }
        }
    }

    /// T18 (e): the text accessors return their leaves, `scaled_text_size`d, as `Proportional`
    /// `FontId`s.
    #[test]
    fn t18_e_the_text_accessors_return_their_leaves_scaled() {
        let t = resolved("windows-11", ColorMode::Dark);
        for factor in [1.0_f32, 2.0] {
            let mut prefs = AccessibilityPreferences::default();
            prefs.text_scaling_factor = factor;
            let s = |size: f32| scaled_text_size(size, &prefs);
            let roles = [
                (TextRole::Caption, &t.text_scale.caption),
                (TextRole::SectionHeading, &t.text_scale.section_heading),
                (TextRole::DialogTitle, &t.text_scale.dialog_title),
                (TextRole::Display, &t.text_scale.display),
            ];
            for (role, entry) in roles {
                assert_eq!(
                    crate::text_role_font(&t, role, &prefs),
                    FontId::proportional(s(entry.size)),
                    "{role:?} at {factor}"
                );
                assert_eq!(
                    crate::text_role_line_height(&t, role, &prefs),
                    s(entry.line_height),
                    "{role:?} at {factor}"
                );
                assert_eq!(crate::text_role_weight(&t, role), entry.weight, "{role:?}");
            }
            assert_eq!(
                crate::window_title_bar_font(&t, &prefs),
                FontId::proportional(s(t.window.title_bar_font.size))
            );
            assert_eq!(
                crate::window_title_bar_text_color(&t, true),
                to_color32(t.window.title_bar_font.color)
            );
            assert_eq!(
                crate::window_title_bar_text_color(&t, false),
                to_color32(t.window.inactive_title_bar_text_color)
            );
            assert_eq!(
                crate::list_header_font(&t, &prefs),
                FontId::proportional(s(t.list.header_font.size))
            );
            assert_eq!(crate::dialog_button_order(&t), t.dialog.button_order);
            assert_eq!(crate::font_size(&t, &prefs), s(t.defaults.font.size));
            assert_eq!(
                crate::mono_font_size(&t, &prefs),
                s(t.defaults.mono_font.size)
            );
        }
    }

    /// T18 (e): `tooltip_show_delay` is `tooltip.show_delay` as a `Duration` and
    /// `list_header_height` is `list.header_height`, each `None` where the theme states none.
    #[test]
    fn t18_e_the_delay_and_header_height_accessors_return_their_leaves() {
        for (preset, delay, header) in [
            ("kde-breeze", Some(700_u64), None),
            ("adwaita", Some(500), Some(30.0_f32)),
            ("material-3", Some(0), Some(56.0)),
            ("macos-monterey", None, Some(28.0)),
        ] {
            for mode in [ColorMode::Light, ColorMode::Dark] {
                let t = resolved(preset, mode);
                assert_eq!(
                    crate::tooltip_show_delay(&t),
                    delay.map(std::time::Duration::from_millis),
                    "{preset} {mode:?}"
                );
                assert_eq!(crate::list_header_height(&t), header, "{preset} {mode:?}");
            }
        }
    }

    /// One arrow painted by `icon` in each state a `CollapsingHeader`'s click-sensed header
    /// response (`egui/src/containers/collapsing_header.rs:535`) can be in — at rest, hovered
    /// and pressed — which `paint_default_icon` reads through `Style::interact` (`:337`):
    /// `(state, that state's own fg_stroke colour, the fills of the pass's `Shape::Path`s,
    /// whether the `Ui` got its `Arc<Style>` back)`. egui's `convex_polygon`
    /// (`epaint/src/shapes/shape.rs:251-257`) is a `Shape::Path` whose `fill` is the colour.
    fn expander_states(
        icon: &dyn Fn(&mut egui::Ui, f32, &egui::Response),
    ) -> Vec<(&'static str, egui::Color32, Vec<egui::Color32>, bool)> {
        let ctx = egui::Context::default();
        let size = egui::vec2(16.0, 16.0);
        let mut rect = egui::Rect::NOTHING;
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            rect = ui.allocate_response(size, egui::Sense::click()).rect;
        });
        let at = rect.center();
        let hover = egui::RawInput {
            events: vec![egui::Event::PointerMoved(at)],
            ..Default::default()
        };
        let press = super::primary(at, true);
        let mut out = Vec::new();
        for (state, input) in [
            ("inactive", egui::RawInput::default()),
            ("hovered", hover),
            ("active", press),
        ] {
            let mut seen = None;
            let full = pass(&ctx, input, |ui| {
                let before = Arc::clone(ui.style());
                let response = ui.allocate_response(size, egui::Sense::click());
                let w = &before.visuals.widgets;
                let reads = before.interact(&response);
                let in_state = [
                    ("inactive", &w.inactive),
                    ("hovered", &w.hovered),
                    ("active", &w.active),
                ]
                .into_iter()
                .find(|(_, e)| std::ptr::eq(*e, reads))
                .map(|(name, _)| name);
                assert_eq!(in_state, Some(state), "the header response is {state}");
                let own = reads.fg_stroke.color;
                icon(ui, 1.0, &response);
                seen = Some((own, Arc::ptr_eq(ui.style(), &before)));
            });
            let (own, restored) = seen.expect("the pass ran");
            let fills = full
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Path(p) => Some(p.fill),
                    _ => None,
                })
                .collect();
            out.push((state, own, fills, restored));
        }
        out
    }

    /// T18 (f): the closure paints in `expander.arrow_color` in every state the header can be
    /// in and hands the `Ui` back the `Arc<Style>` it held; with no stated colour it is egui's
    /// own arrow, in each state's own colour.
    #[test]
    fn t18_f_expander_icon_paints_the_arrow_colour_and_restores_the_style() {
        let mut t = resolved("adwaita", ColorMode::Light);
        t.expander.arrow_color = Some(t.defaults.accent_color);
        let expected = to_color32(t.defaults.accent_color);
        for (state, own, fills, restored) in expander_states(&crate::expander_icon(&t)) {
            assert!(restored, "{state}: the style is restored");
            assert_ne!(
                own, expected,
                "{state}: egui's own colour differs from the arrow's"
            );
            assert_eq!(
                fills,
                vec![expected],
                "{state}: one arrow, in the arrow colour"
            );
        }

        t.expander.arrow_color = None;
        for (state, own, fills, restored) in expander_states(&crate::expander_icon(&t)) {
            assert!(restored, "{state}: the style is untouched");
            assert_eq!(
                fills,
                vec![own],
                "{state}: egui's own arrow, in the state's colour"
            );
        }
    }

    /// One pass with a `TextEdit` of `id` inside the `Role::Input` scope, returning the frame
    /// `input_frame` computed before the field was added.
    fn input_pass(
        ctx: &egui::Context,
        t: &ResolvedTheme,
        id: egui::Id,
        text: &mut String,
    ) -> egui::Frame {
        let mut frame = None;
        let _ = pass(ctx, egui::RawInput::default(), |ui| {
            ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                let f = crate::input_frame(ui, id, t);
                frame = Some(f);
                ui.add(egui::TextEdit::singleline(text).id(id).frame(f));
            });
        });
        frame.unwrap()
    }

    /// T18 (h): unfocused, the state's `bg_stroke`; focused, `input.focus_border_color` at the
    /// state's own width; a field focused before its first pass takes `widgets.active`; with
    /// the leaf `None`, the resting stroke.
    #[test]
    fn t18_h_input_frame_follows_focus_and_the_state() {
        let mut t = resolved("adwaita", ColorMode::Light);
        t.input.focus_border_color = Some(t.defaults.accent_color);
        let focus = to_color32(t.defaults.accent_color);
        let ctx = egui::Context::default();
        let atlas = ThemeAtlas::builder("t18h", &t, &t).build();
        atlas.install(&ctx);
        let cell = Arc::clone(
            atlas
                .scheme(ctx.theme())
                .cell(Role::Input, RoleVariant::Normal),
        );
        let id = egui::Id::unique("t18h-field");
        let mut text = String::new();

        let unfocused = input_pass(&ctx, &t, id, &mut text);
        assert_eq!(unfocused.stroke, cell.visuals.widgets.inactive.bg_stroke);
        assert_eq!(unfocused.fill, cell.visuals.text_edit_bg_color());
        assert_eq!(
            unfocused.corner_radius,
            cell.visuals.widgets.inactive.corner_radius
        );

        ctx.memory_mut(|m| m.request_focus(id));
        let focused = input_pass(&ctx, &t, id, &mut text);
        let active = &cell.visuals.widgets.active;
        assert_eq!(
            focused.stroke,
            egui::Stroke::new(active.bg_stroke.width, focus)
        );
        assert_eq!(focused.corner_radius, active.corner_radius);

        // focused before its first pass: `widgets.active` (`egui/src/style.rs:1276-1278`)
        let first_id = egui::Id::unique("t18h-focused-first");
        ctx.memory_mut(|m| m.request_focus(first_id));
        let mut first_text = String::new();
        let first = input_pass(&ctx, &t, first_id, &mut first_text);
        assert_eq!(
            first.stroke,
            egui::Stroke::new(active.bg_stroke.width, focus)
        );
        assert_eq!(first.corner_radius, active.corner_radius);

        // the soft option `None`: the resting stroke, focused or not
        let mut t_none = t.clone();
        t_none.input.focus_border_color = None;
        let atlas_none = ThemeAtlas::builder("t18h-none", &t_none, &t_none).build();
        atlas_none.install(&ctx);
        let resting = atlas_none
            .scheme(ctx.theme())
            .cell(Role::Input, RoleVariant::Normal)
            .visuals
            .widgets
            .inactive
            .bg_stroke;
        let none_id = egui::Id::unique("t18h-none");
        let mut none_text = String::new();
        let _ = input_pass(&ctx, &t_none, none_id, &mut none_text);
        ctx.memory_mut(|m| m.request_focus(none_id));
        let focused_none = input_pass(&ctx, &t_none, none_id, &mut none_text);
        assert_eq!(focused_none.stroke, resting);
    }

    /// T18 (h), last clause: with `input.focus_border_color` equal to `input.selection_text_color`
    /// and a `1.0` line width — egui's selection-stroke width — the field paints exactly the
    /// shapes egui's own frame paints for the same `TextEdit` given `.margin(input_margin(t))`.
    #[test]
    fn t18_h_with_egui_s_own_colours_the_frame_is_egui_s_frame() {
        let mut t = resolved("adwaita", ColorMode::Light);
        t.input.focus_border_color = Some(t.input.selection_text_color);
        t.input.border.line_width = 1.0;
        let atlas = ThemeAtlas::builder("t18h-eq", &t, &t).build();
        let id = egui::Id::unique("t18h-equal");
        let with_frame = egui::Context::default();
        let with_margin = egui::Context::default();
        atlas.install(&with_frame);
        atlas.install(&with_margin);
        let mut a = String::new();
        let mut b = String::new();
        let shapes_of = |ctx: &egui::Context, custom: bool, text: &mut String| {
            pass(ctx, egui::RawInput::default(), |ui| {
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    let edit = egui::TextEdit::singleline(text).id(id);
                    let edit = if custom {
                        edit.frame(crate::input_frame(ui, id, &t))
                    } else {
                        edit.margin(crate::input_margin(&t))
                    };
                    ui.add(edit);
                });
            })
            .shapes
        };
        for focused in [false, true] {
            if focused {
                with_frame.memory_mut(|m| m.request_focus(id));
                with_margin.memory_mut(|m| m.request_focus(id));
            }
            assert_eq!(
                shapes_of(&with_frame, true, &mut a),
                shapes_of(&with_margin, false, &mut b),
                "focused = {focused}"
            );
        }
    }

    /// T4 (c), with `0.0` and `-12.0` besides: a text size that is not a positive
    /// normal `f32` keeps egui's own size for its slot, is a `Note::ValueSanitised`, lays out
    /// without a panic, and every `FontId` accessor returns a positive normal size.
    #[test]
    fn t4_c_a_degenerate_text_size_is_sanitised_everywhere() {
        let prefs = AccessibilityPreferences::default();
        for hostile in [f32::NAN, f32::INFINITY, 1e-45_f32, 0.0, -12.0] {
            let mut t = resolved("kde-breeze", ColorMode::Light);
            t.defaults.font.size = hostile;
            t.button.font.size = hostile;
            let atlas = ThemeAtlas::builder("t4c", &t, &t).build();
            for path in ["defaults.font.size", "button.font.size"] {
                assert!(
                    atlas.notes().contains(&Note::ValueSanitised { path }),
                    "{hostile}: no note for {path}: {:?}",
                    atlas.notes()
                );
            }
            let ctx = egui::Context::default(); // egui's default fonts: text is laid out
            atlas.install(&ctx);
            let _ = pass(&ctx, egui::RawInput::default(), |ui| {
                ui.label("a label in Body");
                ui.native_scope(Role::Button, RoleVariant::Normal, |ui| {
                    let _ = ui.button("a button in its scope");
                });
            });
            // Every leaf a `FontId` accessor reads is made hostile too, on a copy the atlas above
            // never saw, so each accessor's own §8.5 fallback runs (the build's scope stays T4 (c)'s).
            let mut u = t.clone();
            for entry in [
                &mut u.text_scale.caption,
                &mut u.text_scale.section_heading,
                &mut u.text_scale.dialog_title,
                &mut u.text_scale.display,
            ] {
                entry.size = hostile;
            }
            u.window.title_bar_font.size = hostile;
            u.list.header_font.size = hostile;
            u.defaults.mono_font.size = hostile;
            let positive_normal = |size: f32| size.is_normal() && size > 0.0;
            for role in [
                TextRole::Caption,
                TextRole::SectionHeading,
                TextRole::DialogTitle,
                TextRole::Display,
            ] {
                assert!(
                    positive_normal(crate::text_role_font(&u, role, &prefs).size),
                    "{hostile} {role:?}"
                );
            }
            assert!(
                positive_normal(crate::window_title_bar_font(&u, &prefs).size),
                "{hostile}"
            );
            assert!(
                positive_normal(crate::list_header_font(&u, &prefs).size),
                "{hostile}"
            );
            assert!(positive_normal(crate::font_size(&u, &prefs)), "{hostile}");
            assert!(
                positive_normal(crate::mono_font_size(&u, &prefs)),
                "{hostile}"
            );
        }
    }
}

/// §13 T18 (g), T18 (a)'s `from_preset` clause and an unknown preset.
mod t18_constructors {
    use native_theme::theme::{ColorMode, Theme};
    use native_theme::{AccessibilityPreferences, SystemTheme};

    use super::resolved;
    use crate::style_diff::atlas_diff;
    use crate::{Error, SystemThemeExt, ThemeAtlas, from_preset, from_system, to_theme};

    /// Every style of two atlases, compared field by field: both base styles, every cell in
    /// every variant, and every `Surface` frame. Not `==`: `Style`'s `PartialEq` compares
    /// `number_formatter` by `Arc::ptr_eq` (`egui/src/style.rs:57-62`), and each build starts
    /// from a fresh `Style::default()` (`:1435`), so two builds are never `==`.
    fn same_styles(a: &ThemeAtlas, b: &ThemeAtlas) -> bool {
        let changes = atlas_diff(a, b);
        assert!(changes.is_empty(), "the atlases differ at {changes:?}");
        true
    }

    /// The OS theme, for a test that reads it. On Linux it is never an error: a desktop with
    /// no reader falls back to the platform preset (native-theme `pipeline.rs`,
    /// `linux_fallback`), so an error there fails the test rather than skip it. Off Linux a
    /// build without a reader feature has no OS theme.
    fn system_theme() -> native_theme::Result<SystemTheme> {
        let sys = SystemTheme::from_system();
        if cfg!(target_os = "linux") {
            return Ok(sys.expect("Linux falls back to the platform preset"));
        }
        sys
    }

    /// T18 (a), `from_preset` clause: its `name()` is the preset's
    /// `Theme::name` (`native-theme/src/model/mod.rs:267`), and the atlas carries both variants, each
    /// variant's icon theme, the requested variant as the returned `ResolvedTheme`, and the OS's
    /// colour mode as `native_theme::detect::system_is_dark()` reads it (M9-113).
    #[test]
    fn t18_a_from_preset_carries_the_presets_name_and_both_variants() {
        let prefs = AccessibilityPreferences::default();
        let os_mode = if native_theme::detect::system_is_dark() {
            native_theme::next::Scheme::Dark
        } else {
            native_theme::next::Scheme::Light
        };
        for preset in Theme::list_presets() {
            let spec = Theme::preset(preset.key).unwrap();
            let light = spec.resolve(ColorMode::Light).unwrap();
            let dark = spec.resolve(ColorMode::Dark).unwrap();
            for is_dark in [false, true] {
                let (atlas, chosen) = from_preset(preset.key, is_dark, &prefs).unwrap();
                assert_eq!(atlas.name(), spec.name, "{}", preset.key);
                assert_eq!(
                    atlas.resolved_for(egui::Theme::Light),
                    Some(&light.variant),
                    "{}",
                    preset.key
                );
                assert_eq!(
                    atlas.resolved_for(egui::Theme::Dark),
                    Some(&dark.variant),
                    "{}",
                    preset.key
                );
                assert_eq!(
                    &chosen,
                    if is_dark {
                        &dark.variant
                    } else {
                        &light.variant
                    },
                    "{}",
                    preset.key
                );
                assert_eq!(
                    atlas.icon_theme(egui::Theme::Light),
                    light.icon_theme.as_deref(),
                    "{}",
                    preset.key
                );
                assert_eq!(
                    atlas.icon_theme(egui::Theme::Dark),
                    dark.icon_theme.as_deref(),
                    "{}",
                    preset.key
                );
                assert_eq!(atlas.icon_set(), light.icon_set, "{}", preset.key);
                assert_eq!(atlas.os_mode(), Some(os_mode), "{}", preset.key);
                assert_eq!(atlas.accessibility(), &prefs, "{}", preset.key);
                assert_eq!(atlas.layout(), &spec.layout, "{}", preset.key);
            }
        }
    }

    /// An unknown preset is an `Err`, never a panic.
    #[test]
    fn from_preset_of_an_unknown_name_is_an_error() {
        let prefs = AccessibilityPreferences::default();
        assert!(matches!(
            from_preset("no-such-preset", false, &prefs),
            Err(Error::UnknownPreset { .. })
        ));
    }

    /// T18 (g), last clause: `to_theme(r, n)` is `ThemeAtlas::builder(n, r, r).build()`, style
    /// for style.
    #[test]
    fn t18_g_to_theme_is_the_builder_over_one_variant() {
        let r = resolved("gruvbox", ColorMode::Dark);
        let atlas = to_theme(&r, "gruvbox twice");
        let direct = ThemeAtlas::builder("gruvbox twice", &r, &r).build();
        assert_eq!(atlas.name(), "gruvbox twice");
        assert_eq!(atlas.resolved_for(egui::Theme::Light), Some(&r));
        assert_eq!(atlas.resolved_for(egui::Theme::Dark), Some(&r));
        assert_eq!(atlas.os_mode(), None);
        assert!(same_styles(&atlas, &direct));
    }

    /// T18 (g): `to_egui_atlas` reports every input it was given, and `from_system` is exactly
    /// that over `SystemTheme::from_system()`, or an error exactly when that is one.
    #[test]
    fn t18_g_to_egui_atlas_reports_what_it_was_given() {
        // Off Linux, without a reader, there is nothing to compare.
        let Ok(mut sys) = system_theme() else {
            assert!(
                from_system().is_err(),
                "from_system must fail exactly when SystemTheme::from_system does"
            );
            return;
        };
        // Values the detection did not return, so a field read from the wrong place shows.
        let detected = sys.clone();
        let factor = if detected.accessibility.text_scaling_factor == 1.5 {
            1.75
        } else {
            1.5
        };
        let gap = if detected.layout.widget_gap == Some(11.0) {
            12.0
        } else {
            11.0
        };
        sys.mode = if sys.mode.is_dark() {
            ColorMode::Light
        } else {
            ColorMode::Dark
        };
        sys.accessibility.text_scaling_factor = factor;
        sys.accessibility.reduce_motion = !sys.accessibility.reduce_motion;
        sys.layout.widget_gap = Some(gap);
        sys.icon_set = match sys.icon_set {
            native_theme::icons::IconSet::Lucide => native_theme::icons::IconSet::Material,
            _ => native_theme::icons::IconSet::Lucide,
        };
        assert_ne!(sys.mode, detected.mode);
        assert_ne!(
            sys.accessibility.text_scaling_factor,
            detected.accessibility.text_scaling_factor
        );
        assert_ne!(
            sys.accessibility.reduce_motion,
            detected.accessibility.reduce_motion
        );
        assert_ne!(sys.layout.widget_gap, detected.layout.widget_gap);
        assert_ne!(sys.icon_set, detected.icon_set);

        let atlas = sys.to_egui_atlas();
        assert_eq!(atlas.name(), sys.name);
        assert_eq!(
            atlas
                .os_mode()
                .map(|m| m == native_theme::next::Scheme::Dark),
            Some(sys.mode.is_dark())
        );
        assert_eq!(atlas.accessibility(), &sys.accessibility);
        assert_eq!(atlas.layout(), &sys.layout);
        assert_eq!(atlas.icon_set(), sys.icon_set);
        assert_eq!(atlas.resolved_for(egui::Theme::Light), Some(&sys.light));
        assert_eq!(atlas.resolved_for(egui::Theme::Dark), Some(&sys.dark));
        assert_eq!(
            atlas.icon_theme(egui::Theme::Light),
            sys.icon_theme_for(ColorMode::Light)
        );
        assert_eq!(
            atlas.icon_theme(egui::Theme::Dark),
            sys.icon_theme_for(ColorMode::Dark)
        );
        // §6.16: `layout.widget_gap` is `spacing.item_spacing`, both axes, in the base style.
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            assert_eq!(
                atlas.scheme(theme).base.spacing.item_spacing,
                egui::vec2(gap, gap)
            );
        }
        #[cfg(feature = "system-fonts")]
        {
            let plan = crate::fonts::FontPlan::from_system(&sys.light);
            let (_, notes) = crate::fonts::font_definitions(&sys.light, &plan);
            for note in &notes {
                assert!(
                    atlas.notes().contains(note),
                    "missing {note:?} in {:?}",
                    atlas.notes()
                );
            }
        }

        let loaded = from_system().unwrap();
        let fresh = SystemTheme::from_system().unwrap();
        let again = &loaded.atlas;
        assert_eq!(again.name(), fresh.name);
        assert_eq!(
            again
                .os_mode()
                .map(|m| m == native_theme::next::Scheme::Dark),
            Some(fresh.mode.is_dark())
        );
        assert_eq!(loaded.mode, fresh.mode);
        assert_eq!(again.resolved_for(egui::Theme::Light), Some(&fresh.light));
        assert_eq!(again.resolved_for(egui::Theme::Dark), Some(&fresh.dark));
        assert_eq!(&loaded.resolved, fresh.pick(fresh.mode));
        assert_eq!(loaded.accessibility, fresh.accessibility);
        assert_eq!(loaded.icon_set, fresh.icon_set);
        assert_eq!(
            loaded.icon_theme.as_deref(),
            fresh.icon_theme_for(fresh.mode)
        );
        assert!(same_styles(again, &fresh.to_egui_atlas()));
    }

    /// M7-29: `to_egui_builder` is the builder `to_egui_atlas` builds, so its `build()` is
    /// `to_egui_atlas`, style for style and input for input, and a style patch and a font plan
    /// of the application's own go on top of it with every OS input kept.
    #[test]
    fn t18_g_to_egui_builder_is_to_egui_atlas_before_build() {
        // As in `t18_g_to_egui_atlas_reports_what_it_was_given`: off Linux, without a reader,
        // nothing to build.
        let Ok(sys) = system_theme() else {
            return;
        };
        let plain = sys.to_egui_atlas();
        let built = sys.to_egui_builder().build();
        assert!(same_styles(&built, &plain));
        assert_eq!(built.fonts(), plain.fonts());

        let base = plain
            .scheme(egui::Theme::Light)
            .base
            .visuals
            .hyperlink_color;
        let marker = if base == egui::Color32::RED {
            egui::Color32::BLUE
        } else {
            egui::Color32::RED
        };
        let family = egui::FontFamily::Name("application".into());
        let mut defs = egui::FontDefinitions::default();
        defs.families.insert(family.clone(), Vec::new());
        let own = sys
            .to_egui_builder()
            .style_patch(move |s| s.visuals.hyperlink_color = marker)
            .fonts(crate::fonts::FontPlan::new().with_base(defs))
            .build();
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            assert_eq!(own.scheme(theme).base.visuals.hyperlink_color, marker);
        }
        assert!(own.fonts().unwrap().families.contains_key(&family));
        assert!(
            plain
                .fonts()
                .is_none_or(|defs| !defs.families.contains_key(&family))
        );
        assert_eq!(own.name(), plain.name());
        assert_eq!(own.os_mode(), plain.os_mode());
        assert_eq!(own.accessibility(), plain.accessibility());
        assert_eq!(own.layout(), plain.layout());
        assert_eq!(own.icon_set(), plain.icon_set());
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            assert_eq!(own.resolved_for(theme), plain.resolved_for(theme));
            assert_eq!(own.icon_theme(theme), plain.icon_theme(theme));
        }
    }
}

/// T14 (a), the raster-icon clause: an `install` after `to_image_source` stored a raster
/// icon's `TextureHandle` leaves none in `ctx.data` (§10.3 step 5).
#[test]
fn install_leaves_no_stored_icon_texture_handle() {
    use crate::icons::{IconKey, IconRegistry, handles_key, texture_id, to_image_source, uri};
    let ctx = egui::Context::default();
    let (atlas, _) =
        crate::from_preset("adwaita", false, &AccessibilityPreferences::default()).unwrap();
    atlas.install(&ctx);
    let icon = crate::icons::IconData::rgba(4, 4, vec![0; 64]).unwrap();
    let key = IconKey::name("raster", IconSet::Freedesktop);
    let before = ctx.tex_manager().read().num_allocated();
    let _ = to_image_source(&ctx, &key, &icon).unwrap();
    let handle_id = texture_id(&uri(&icon));
    assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(handle_id).is_some()));
    let (other, _) =
        crate::from_preset("kde-breeze", false, &AccessibilityPreferences::default()).unwrap();
    other.install(&ctx);
    assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(handle_id).is_none()));
    assert!(ctx.data(|d| d.get_temp::<IconRegistry>(handles_key()).is_none()));
    assert_eq!(ctx.tex_manager().read().num_allocated(), before);
}

/// M7-14: `clear` forgets the icons this crate cached with the atlas, so a raster icon's
/// stored `TextureHandle` goes and its texture is freed.
#[test]
fn clear_leaves_no_stored_icon_texture_handle() {
    use crate::icons::{IconKey, IconRegistry, handles_key, texture_id, to_image_source, uri};
    let ctx = egui::Context::default();
    let (atlas, _) =
        crate::from_preset("adwaita", false, &AccessibilityPreferences::default()).unwrap();
    atlas.install(&ctx);
    let icon = crate::icons::IconData::rgba(4, 4, vec![0; 64]).unwrap();
    let key = IconKey::name("raster", IconSet::Freedesktop);
    let before = ctx.tex_manager().read().num_allocated();
    let _ = to_image_source(&ctx, &key, &icon).unwrap();
    let handle_id = texture_id(&uri(&icon));
    assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(handle_id).is_some()));
    ThemeAtlas::clear(&ctx);
    assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(handle_id).is_none()));
    assert!(ctx.data(|d| d.get_temp::<IconRegistry>(handles_key()).is_none()));
    assert_eq!(ctx.tex_manager().read().num_allocated(), before);
}

// ---- T8: the documented limits (spec §13 T8; T8 (c) is `icons::tests`') -------------------

fn kde_breeze() -> (ResolvedTheme, ResolvedTheme) {
    let theme = Theme::preset("kde-breeze").expect("bundled preset");
    let light = theme.resolve(ColorMode::Light).expect("resolves").variant;
    let dark = theme.resolve(ColorMode::Dark).expect("resolves").variant;
    (light, dark)
}

/// T8 (a) — §7.5, §14 item 30: `TextStyle::resolve` panics on a missing key in every build
/// (`egui/src/style.rs:112-120`), and each seam below replaces a whole style, so a seam that
/// forgot the merge would crash an application that names its own text styles.
#[test]
fn t8a_named_text_styles_survive_every_seam() {
    use egui::{FontId, TextStyle, Theme};
    let (light, dark) = kde_breeze();
    let atlas = ThemeAtlas::builder("t8a", &light, &dark).build();
    let key = TextStyle::Name("app-caption".into());
    let font = FontId::proportional(11.0);

    let ctx = egui::Context::default();
    ctx.set_fonts(egui::FontDefinitions::empty()); // no glyph is laid out (§13 T14's shape)
    for theme in [Theme::Dark, Theme::Light] {
        let (key, font) = (key.clone(), font.clone());
        ctx.style_mut_of(theme, move |s| {
            s.text_styles.insert(key, font); // egui/src/context.rs:2237
        });
    }
    atlas.install(&ctx);
    for theme in [Theme::Dark, Theme::Light] {
        let style = ctx.style_of(theme); // egui/src/context.rs:2221
        assert_eq!(
            style.text_styles.get(&key),
            Some(&font),
            "{theme:?}: install dropped the application's key (§10.3 step 2)"
        );
    }

    let _ = pass(&ctx, egui::RawInput::default(), |ui| {
        let inside_scope = ui
            .native_scope(Role::Button, RoleVariant::Normal, |ui| {
                ui.style().text_styles.get(&key).cloned()
            })
            .inner;
        assert_eq!(
            inside_scope,
            Some(font.clone()),
            "native_scope lost the key (§4.5)"
        );

        ui.native_set_style(Role::Sidebar, RoleVariant::Normal);
        assert_eq!(
            ui.style().text_styles.get(&key),
            Some(&font),
            "native_set_style lost the key (§4.5)"
        );
        // The documented failure path, once: resolve would panic on a missing key.
        assert_eq!(key.resolve(ui.style()), font);

        let modifier = ThemeAtlas::from_ctx(ui.ctx())
            .expect("installed")
            .role_modifier(ui.ctx().theme(), Role::Popover, RoleVariant::Normal);
        let in_popup = egui::Popup::new(
            egui::Id::unique("t8a-popup"),
            ui.ctx().clone(),
            egui::PopupAnchor::Position(egui::pos2(20.0, 20.0)), // egui/src/containers/popup.rs:35
            ui.layer_id(),
        )
        .open(true) // :296
        .style(modifier) // :417
        .show(|ui| ui.style().text_styles.get(&key).cloned()) // :508
        .expect("an open popup shows its contents")
        .inner;
        assert_eq!(
            in_popup,
            Some(font.clone()),
            "role_modifier lost the key (§4.2)"
        );
    });
}

/// T8 (b) — §14 item 2b: the handle a `Window` paints is the outer `Ui`'s, so a
/// `Role::Scrollbar` scope as the first statement inside the closure does not reach it. On
/// `kde-breeze` the scrollbar is no overlay (`native-theme/src/presets/kde-breeze.toml:238`),
/// so egui paints the bar at full opacity (`egui/src/containers/scroll_area.rs:1483-1485`,
/// `:1495-1497`), and only the corner radius can tell the base style from the cell (§6.8).
#[test]
fn t8b_a_window_scrollbar_keeps_the_base_radius() {
    use egui::Shape;
    let (mut light, mut dark) = kde_breeze();
    assert!(!light.scrollbar.overlay_mode && !dark.scrollbar.overlay_mode);
    for r in [&mut light, &mut dark] {
        // The fields are public (T4): set the two radii apart first.
        r.button.border.corner_radius = r.defaults.border.corner_radius + 4.0;
    }
    let atlas = ThemeAtlas::builder("t8b", &light, &dark).build();
    let ctx = egui::Context::default();
    ctx.set_fonts(egui::FontDefinitions::empty());
    atlas.install(&ctx);

    let scheme = ctx.theme();
    let styles = atlas.scheme(scheme);
    let base = &styles.base;
    let cell = styles.cell(Role::Scrollbar, RoleVariant::Normal);
    let base_radius = base.visuals.widgets.inactive.corner_radius;
    assert_ne!(
        base_radius, cell.visuals.widgets.inactive.corner_radius,
        "the base and the Role::Scrollbar radii must differ for this test to discriminate"
    );
    let thumb = base.visuals.widgets.inactive.bg_fill; // scrollbar.thumb_color (§5.9)
    assert_eq!(
        Some(thumb),
        atlas
            .resolved_for(scheme)
            .map(|t| crate::convert::to_color32(t.scrollbar.thumb_color))
    );
    assert_ne!(
        thumb, base.visuals.extreme_bg_color,
        "the track must not share the thumb's colour"
    );

    // The bar appears once the content size is known from a previous pass: run three.
    let mut handles = Vec::new();
    for _ in 0..3 {
        handles.clear();
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            let ctx = ui.ctx().clone();
            let shown = egui::Window::new("t8b")
                .fixed_size([200.0, 100.0]) // egui/src/containers/window.rs:437
                // A new window fades in, multiplying every fill's alpha (`:227-234`).
                .fade_in(false)
                .vscroll(true) // :512; the ScrollArea branch, :738
                .show(&ctx, |ui| {
                    ui.native_set_style(Role::Scrollbar, RoleVariant::Normal);
                    for i in 0..50 {
                        ui.label(format!("row {i}"));
                    }
                })
                .expect("the window is open");
            let layer = shown.response.layer_id;
            ctx.graphics(|g| {
                // egui/src/context.rs:1045; egui/src/layers.rs:204, :186
                if let Some(list) = g.get(layer) {
                    for entry in list.all_entries() {
                        if let Shape::Rect(rect) = &entry.shape
                            && rect.fill == thumb
                        {
                            handles.push(rect.clone());
                        }
                    }
                }
            });
        });
    }
    assert_eq!(
        handles.len(),
        1,
        "exactly one handle in the window's layer (egui/src/containers/scroll_area.rs:1515-1519)"
    );
    assert_eq!(
        handles[0].corner_radius, base_radius,
        "the handle is painted from the outer Ui's style, the base style's (§14 item 2b)"
    );
}

/// §13 T13, T16 and T5 at a factor of 2.0 (spec §4.3, §6.6, §6.15).
mod t13_accessibility {
    use egui::{FontId, TextStyle};
    use native_theme::theme::{ColorMode, Theme as NativeTheme};

    use super::{pass, resolved};
    use crate::convert::clamp_length;
    use crate::fonts::{FontBytes, FontPlan};
    use crate::style_diff::{Change, Location, all_styles, atlas_diff, style_diff};
    use crate::{
        AccessibilityPreferences, ResolvedTheme, Role, RoleVariant, ThemeAtlas, scaled_text_size,
    };

    /// Every bundled preset (`native-theme/src/model/mod.rs:689`), both variants resolved.
    fn presets() -> Vec<(&'static str, ResolvedTheme, ResolvedTheme)> {
        NativeTheme::list_presets()
            .iter()
            .map(|info| {
                (
                    info.key,
                    resolved(info.key, ColorMode::Light),
                    resolved(info.key, ColorMode::Dark),
                )
            })
            .collect()
    }

    fn scheme_of(loc: &Location) -> egui::Theme {
        match loc {
            Location::Base(t) | Location::Cell(t, _, _) | Location::Frame(t, _) => *t,
        }
    }

    fn scaled_prefs() -> AccessibilityPreferences {
        let mut prefs = AccessibilityPreferences::default();
        prefs.text_scaling_factor = 2.0;
        prefs.reduce_motion = true;
        prefs
    }

    /// T13 (a): every text size the atlas writes is `scaled_text_size` of the theme's size — the
    /// unscaled atlas holds the theme's sizes, so the scaled one is its image under the factor.
    /// `all_styles` lists both atlases in one order: the base and the 25 × 3 cells per scheme.
    #[test]
    fn t13a_every_text_size_is_scaled() {
        let prefs = scaled_prefs();
        for (key, light, dark) in presets() {
            let plain = ThemeAtlas::builder(key, &light, &dark).build();
            let scaled = ThemeAtlas::builder(key, &light, &dark)
                .accessibility(&prefs)
                .build();
            for ((loc, a), (_, b)) in all_styles(&plain).into_iter().zip(all_styles(&scaled)) {
                for (slot, font) in &a.text_styles {
                    let got = b
                        .text_styles
                        .get(slot)
                        .unwrap_or_else(|| panic!("{key} {loc:?}: {slot:?} missing"))
                        .size;
                    assert_eq!(
                        got,
                        scaled_text_size(font.size, &prefs),
                        "{key} {loc:?} {slot:?}"
                    );
                }
                match (&a.override_font_id, &b.override_font_id) {
                    (Some(fa), Some(fb)) => assert_eq!(
                        fb.size,
                        scaled_text_size(fa.size, &prefs),
                        "{key} {loc:?} override_font_id"
                    ),
                    (None, None) => {}
                    _ => panic!("{key} {loc:?}: scaling added or removed override_font_id"),
                }
            }
            // And the theme's own size once, directly: Body is defaults.font.size scaled (§8.5, §8.6).
            for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                let body = scaled
                    .scheme(scheme)
                    .base
                    .text_styles
                    .get(&TextStyle::Body)
                    .expect("Body")
                    .size;
                assert_eq!(
                    Some(body),
                    scaled
                        .resolved_for(scheme)
                        .map(|t| scaled_text_size(t.defaults.font.size, &prefs)),
                    "{key} {scheme:?}"
                );
            }
        }
    }

    /// T13 (b): `style_diff` between the two atlases reports the text sizes, `animation_time`,
    /// `scroll_animation` and — where their values move — the two values that follow the Body row
    /// height, `spacing.extra_text_line_spacing` (§6.15) and the `Role::Slider` cells' `expansion`
    /// (§6.6), and the `Role::Menu`, `Role::List` and `Role::Expander` cells' vertical
    /// `button_padding`, which a stated row or header height narrows at a text scale of 1 or
    /// less and leaves the theme's above it (`style::roles::fit_row_padding`), and nothing
    /// else — in the base styles, the 75 cells and the 11 surface frames (`atlas_diff`), none of
    /// whose fields may move: scaling never turns into a zoom of every length.
    #[test]
    fn t13b_scaling_moves_only_text_sizes_and_what_follows_them() {
        let prefs = scaled_prefs();
        for (key, light, dark) in presets() {
            let plain = ThemeAtlas::builder(key, &light, &dark).build();
            let scaled = ThemeAtlas::builder(key, &light, &dark)
                .accessibility(&prefs)
                .build();
            for Change { location, path } in atlas_diff(&plain, &scaled) {
                let is_slider = matches!(location, Location::Cell(_, Role::Slider, _));
                let is_row = matches!(
                    location,
                    Location::Cell(_, Role::Menu | Role::List | Role::Expander, _)
                );
                let is_frame = matches!(location, Location::Frame(..));
                let allowed = !is_frame
                    && ((path.starts_with("text_styles[") && path.ends_with(".size"))
                        || path == "override_font_id.size"
                        || path == "animation_time"
                        || path.starts_with("scroll_animation.")
                        || path == "spacing.extra_text_line_spacing"
                        || (is_slider
                            && path.starts_with("visuals.widgets.")
                            && path.ends_with(".expansion"))
                        || (is_row && path == "spacing.button_padding.y"));
                assert!(allowed, "{key} {location:?}: scaling moved `{path}`");
            }
        }
    }

    /// T13 (c): with `reduce_motion`, every style — role styles included, because
    /// `scroll_animation` is read from the `Ui`'s own style (`egui/src/ui.rs:1401`) — has
    /// `animation_time == 0.0` and `scroll_animation == ScrollAnimation::none()`; without it both
    /// keep egui's defaults (`egui/src/style.rs:1440`; `ScrollAnimation::default`).
    #[test]
    fn t13c_reduced_motion_stops_every_animation() {
        let mut reduced = AccessibilityPreferences::default();
        reduced.reduce_motion = true;
        for (key, light, dark) in presets() {
            let plain = ThemeAtlas::builder(key, &light, &dark).build();
            let still = ThemeAtlas::builder(key, &light, &dark)
                .accessibility(&reduced)
                .build();
            for (loc, s) in all_styles(&still) {
                assert_eq!(s.animation_time, 0.0, "{key} {loc:?}");
                assert_eq!(
                    s.scroll_animation,
                    egui::style::ScrollAnimation::none(),
                    "{key} {loc:?}"
                );
            }
            for (loc, s) in all_styles(&plain) {
                let egui_own = scheme_of(&loc).default_style();
                assert_eq!(s.animation_time, egui_own.animation_time, "{key} {loc:?}");
                assert_eq!(
                    s.scroll_animation, egui_own.scroll_animation,
                    "{key} {loc:?}"
                );
            }
        }
    }

    /// T13 (d): the three connectors' `scaled_text_size` agree on a degenerate factor (§4.7);
    /// the iced connector pins its own the same way (`connectors/native-theme-iced/src/lib.rs:3197-3209`).
    #[test]
    fn t13d_a_degenerate_factor_leaves_the_size() {
        for factor in [0.0, -1.5, f32::NAN, f32::INFINITY] {
            let mut prefs = AccessibilityPreferences::default();
            prefs.text_scaling_factor = factor;
            assert_eq!(scaled_text_size(13.0, &prefs), 13.0, "factor {factor}");
        }
        let mut prefs = AccessibilityPreferences::default();
        prefs.text_scaling_factor = 1.5;
        assert_eq!(scaled_text_size(12.0, &prefs), 18.0);
    }

    /// T13 (d), the other end: a finite factor whose product overflows `f32` is §8.6's product,
    /// so §8.5's rule gives the slot egui's own size and reports the leaf.
    #[test]
    fn t13d_an_overflowing_factor_gives_egui_its_own_size_with_a_note() {
        let t = resolved("kde-breeze", ColorMode::Light);
        let mut prefs = AccessibilityPreferences::default();
        prefs.text_scaling_factor = f32::MAX;
        assert!((t.defaults.font.size * f32::MAX).is_infinite());
        let atlas = ThemeAtlas::builder("t13d", &t, &t)
            .accessibility(&prefs)
            .build();
        assert!(
            atlas.notes().contains(&crate::Note::ValueSanitised {
                path: "defaults.font.size"
            }),
            "{:?}",
            atlas.notes()
        );
        let stock = egui::Style::default()
            .text_styles
            .get(&TextStyle::Body)
            .map(|f| f.size);
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let body = atlas
                .scheme(theme)
                .base
                .text_styles
                .get(&TextStyle::Body)
                .map(|f| f.size);
            assert_eq!(body, stock, "{theme:?}");
        }
        assert_eq!(Some(crate::font_size(&t, &prefs)), stock);
        assert!(scaled_text_size(t.defaults.font.size, &prefs).is_infinite());
    }

    /// T16: the patch is applied last, to every style (§4.3). The first half proves "every" with a
    /// field the atlas never writes (§5.10) — the two builds differ there and nowhere else, which
    /// `style_diff` states (two builds' styles are never `==`: `number_formatter` compares by
    /// `Arc::ptr_eq`, `egui/src/style.rs:57-62`); the second proves "last" with one it does write.
    #[test]
    fn t16_the_patch_is_applied_last_to_every_style() {
        let colour = egui::Color32::from_rgb(1, 2, 3); // a datum, not a theme value
        for (key, light, dark) in presets() {
            let plain = ThemeAtlas::builder(key, &light, &dark).build();
            let patched = ThemeAtlas::builder(key, &light, &dark)
                .style_patch(|s| s.explanation_tooltips = true)
                .build();
            let over = ThemeAtlas::builder(key, &light, &dark)
                .style_patch(move |s| s.visuals.hyperlink_color = colour)
                .build();
            for ((loc, a), (_, b)) in all_styles(&plain).into_iter().zip(all_styles(&patched)) {
                assert!(b.explanation_tooltips, "{key} {loc:?}");
                assert_eq!(
                    style_diff(&a, &b),
                    vec!["explanation_tooltips".to_owned()],
                    "{key} {loc:?}"
                );
            }
            for (loc, s) in all_styles(&over) {
                assert_eq!(
                    s.visuals.hyperlink_color, colour,
                    "the patch runs last: {key} {loc:?}"
                );
            }
        }
    }

    /// T5 at a text-scaling factor of `2.0`, with no plan and with a plan whose face is egui's
    /// bundled `Hack` (`epaint_default_fonts-0.37.0/src/lib.rs:20`): the line spacing of §6.15 and
    /// the slider `expansion` of §6.6, with the Body row height taken from egui itself
    /// (`epaint/src/text/fonts.rs:865-875`) on a `Context` given the definitions the atlas installs.
    #[test]
    fn t5_line_spacing_and_slider_expansion_at_factor_two() -> Result<(), &'static str> {
        let mut prefs = AccessibilityPreferences::default();
        prefs.text_scaling_factor = 2.0;
        let hack = epaint_default_fonts::HACK_REGULAR;
        for (key, light, dark) in presets() {
            for with_plan in [false, true] {
                let mut builder = ThemeAtlas::builder(key, &light, &dark).accessibility(&prefs);
                if with_plan {
                    let plan = FontPlan::new().face(
                        &light.defaults.font.family,
                        light.defaults.font.weight,
                        light.defaults.font.style,
                        FontBytes::Static(hack),
                    );
                    builder = builder.fonts(plan);
                }
                let atlas = builder.build();
                // §6.15: the plan's definitions, else egui's default.
                let defs = atlas.fonts().cloned().unwrap_or_default();
                for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                    let t = atlas
                        .resolved_for(scheme)
                        .ok_or("an atlas of the 0.7.2 model")?;
                    let size = scaled_text_size(t.defaults.font.size, &prefs);
                    let ctx = egui::Context::default();
                    ctx.set_fonts(defs.clone());
                    let _ = pass(&ctx, egui::RawInput::default(), |_| {});
                    let row = ctx.fonts_mut(|f| f.row_height(&FontId::proportional(size))); // egui/src/context.rs:1114
                    let want = t.defaults.line_height * size;
                    let expected = if t.defaults.line_height.is_finite() {
                        clamp_length(want - row)
                    } else {
                        0.0
                    };
                    for (loc, s) in all_styles(&atlas)
                        .into_iter()
                        .filter(|(loc, _)| scheme_of(loc) == scheme)
                    {
                        assert_eq!(
                            s.spacing.extra_text_line_spacing, expected,
                            "{key} plan={with_plan} {loc:?}"
                        );
                    }
                    // §6.6 in the Role::Slider cells, with the same row height.
                    for &variant in RoleVariant::all() {
                        let cell = atlas.scheme(scheme).cell(Role::Slider, variant);
                        let w = cell.visuals.widgets.inactive.fg_stroke.width;
                        // `thumb_diameter` is a required size — `f32` on the resolved theme (§6.6).
                        let d = t.slider.thumb_diameter;
                        let expansion = if d.is_finite() {
                            let thickness = row.max(cell.spacing.interact_size.y); // egui/src/widgets/slider.rs:957-959
                            ((clamp_length(d) - 0.8 * thickness) * 0.5).min(0.0) - w
                        } else {
                            -w
                        };
                        let widgets = &cell.visuals.widgets;
                        for (state, entry) in [
                            ("noninteractive", &widgets.noninteractive),
                            ("inactive", &widgets.inactive),
                            ("hovered", &widgets.hovered),
                            ("active", &widgets.active),
                            ("open", &widgets.open),
                        ] {
                            assert_eq!(
                                entry.expansion,
                                expansion,
                                "{key} {scheme:?} plan={with_plan} slider:{} {state}",
                                variant.key()
                            );
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// M7-04: kde-breeze under a theme file stating `defaults.font.size` 30000 px in both
/// variants, which core accepts (`native-theme/src/resolve/validate_helpers.rs:491` rejects
/// only a size that is not finite and positive).
fn huge_text_theme() -> ResolvedTheme {
    let mut theme = Theme::preset("kde-breeze").unwrap();
    let overlay = Theme::from_toml(
        "name = \"huge\"\n\
         [light.defaults.font]\nsize_px = 30000.0\n\
         [dark.defaults.font]\nsize_px = 30000.0\n",
    )
    .unwrap();
    theme.merge(&overlay);
    theme
        .into_variant(ColorMode::Light)
        .unwrap()
        .resolve_system()
        .unwrap()
}

/// M7-04's gate: a pass drawing `"W"` at a stated 30000 px completes. epaint rasterises a
/// glyph at its full size and asserts it fits the font atlas's width
/// (`epaint/src/texture_atlas.rs:226-231`), which a 30000 px `W` never does; the install
/// plugin lowers the Body size to the cap before the pass.
#[test]
fn a_huge_stated_text_size_draws() {
    let t = huge_text_theme();
    assert_eq!(t.defaults.font.size, 30000.0);
    let atlas = ThemeAtlas::builder("huge", &t, &t).build();
    let mut harness = egui_kittest::Harness::new_ui(|ui| {
        ui.label("W");
    });
    atlas.install(&harness.ctx);
    harness.step();
    let cap = atlas.text_size_cap().expect("derived in the pass");
    assert!(cap < 30000.0, "{cap}");
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let style = harness.ctx.style_of(theme);
        let body = style.text_styles.get(&egui::TextStyle::Body).unwrap();
        assert_eq!(body.size, cap, "{theme:?}");
    }
}

/// M7-04: the role styles handed over by `native_scope`, `native_set_style` and
/// `role_modifier` are capped too — kde-breeze's button font states no size, so it inherits
/// the 30000 px (`override_font_id`, B3), as do the cell's `text_styles`.
#[test]
fn a_huge_stated_text_size_draws_in_a_role_scope() {
    use crate::NativeThemeUiExt as _;
    let t = huge_text_theme();
    let atlas = ThemeAtlas::builder("huge", &t, &t).build();
    let cell = atlas
        .scheme(egui::Theme::Light)
        .cell(Role::Button, RoleVariant::Normal);
    assert_eq!(
        cell.override_font_id.as_ref().map(|f| f.size),
        Some(30000.0)
    );
    let mut harness = egui_kittest::Harness::new_ui(|ui| {
        ui.native_scope(Role::Button, RoleVariant::Normal, |ui| {
            let _ = ui.button("W");
            ui.label("W");
        });
        ui.native_set_style(Role::Button, RoleVariant::Normal);
        let _ = ui.button("W");
    });
    atlas.install(&harness.ctx);
    harness.step();
    let cap = atlas.text_size_cap().expect("derived in the pass");
    let mut style = egui::Style::default();
    atlas
        .role_modifier(egui::Theme::Light, Role::Button, RoleVariant::Normal)
        .apply(&mut style);
    assert_eq!(style.override_font_id.map(|f| f.size), Some(cap));
    assert!(style.text_styles.values().all(|f| f.size <= cap));
}

/// The pass's `pixels_per_point` as `RawInput` states it.
fn input_at(native_pixels_per_point: f32) -> egui::RawInput {
    let mut input = egui::RawInput::default();
    if let Some(viewport) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
        viewport.native_pixels_per_point = Some(native_pixels_per_point);
    }
    input
}

/// M7-04: a pass whose `native_pixels_per_point` doubles re-derives the cap, which halves (to
/// within the floor), and lowers the base styles to the new one.
#[test]
fn a_doubled_pixels_per_point_halves_the_cap() {
    let t = huge_text_theme();
    let atlas = ThemeAtlas::builder("huge", &t, &t).build();
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    let _ = pass(&ctx, input_at(1.0), |ui| {
        ui.label("W");
    });
    let one = atlas.text_size_cap().expect("derived at 1.0");
    let _ = pass(&ctx, input_at(2.0), |ui| {
        ui.label("W");
    });
    let two = atlas.text_size_cap().expect("derived at 2.0");
    assert!(two <= one / 2.0 && two > one / 2.0 - 1.0, "{one} -> {two}");
    let body = |c: &egui::Context| {
        c.style_of(egui::Theme::Light)
            .text_styles
            .get(&egui::TextStyle::Body)
            .unwrap()
            .size
    };
    assert_eq!(body(&ctx), two);
}

/// M7-04: a zoom set in one pass takes effect inside the next pass's `begin_pass`
/// (`egui/src/context.rs:438-441`), after `input_hook`; the plugin's `on_begin_pass` derives
/// the cap again from the pass's own `pixels_per_point`, and that pass draws.
#[test]
fn a_zoom_change_is_capped_in_its_own_pass() {
    let t = huge_text_theme();
    let atlas = ThemeAtlas::builder("huge", &t, &t).build();
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    let _ = pass(&ctx, input_at(1.0), |ui| {
        ui.label("W");
    });
    let one = atlas.text_size_cap().expect("derived at zoom 1");
    // At 8× the zoom-1 cap, a `W` (measured: 0.849 em in egui's Ubuntu-Light, whose `head`
    // box is 3.678 em wide) is wider than the 2048 px atlas egui's default `max_texture_side`
    // gives (`egui/src/input_state/mod.rs:349`).
    ctx.set_zoom_factor(8.0);
    let _ = pass(&ctx, input_at(1.0), |ui| {
        ui.label("W");
    });
    let eight = atlas.text_size_cap().expect("derived at zoom 8");
    assert!(eight <= one / 8.0, "{one} -> {eight}");
}

/// M7-04: an `install` inside a pass writes the new atlas's uncapped base styles; a `Window`
/// opened later in that pass builds its `Ui` from the `Context`'s style
/// (`egui/src/ui.rs:136`), so `install` lowers the sizes itself, from the pass's input.
#[test]
fn an_install_inside_a_pass_is_capped_in_that_pass() {
    let t = huge_text_theme();
    let body = |c: &egui::Context| {
        c.style_of(egui::Theme::Light)
            .text_styles
            .get(&egui::TextStyle::Body)
            .unwrap()
            .size
    };
    // The first install inside a pass, the plugin not yet registered: from the last pass's
    // input.
    let atlas = ThemeAtlas::builder("huge", &t, &t).build();
    let ctx = egui::Context::default();
    let _ = pass(&ctx, input_at(1.0), |_| {});
    let mut capped = None;
    let _ = pass(&ctx, input_at(1.0), |ui| {
        atlas.install(ui.ctx());
        capped = Some(body(ui.ctx()));
        egui::Window::new("w").show(ui.ctx(), |ui| {
            ui.label("W");
        });
    });
    assert_eq!(capped, atlas.text_size_cap());
    let first = atlas.text_size_cap().expect("derived at install");
    // A re-install inside a pass the plugin saw begin: from that pass's own input, here twice
    // the last pass's pixels per point.
    let other = ThemeAtlas::builder("huge too", &t, &t).build();
    let mut capped = None;
    let _ = pass(&ctx, input_at(2.0), |ui| {
        other.install(ui.ctx());
        capped = Some(body(ui.ctx()));
        egui::Window::new("w").show(ui.ctx(), |ui| {
            ui.label("W");
        });
    });
    assert_eq!(capped, other.text_size_cap());
    assert!(other.text_size_cap().expect("derived at install") < first);
}

/// M7-04: an install before the first pass — eframe's creation closure — lowers nothing: the
/// input holds only egui's defaults then (`egui/src/input_state/mod.rs:348-349`), and a cap
/// from them would hold the sizes down on a wider GPU. The first pass's `input_hook` lowers
/// them, from the pass's own input.
#[test]
fn an_install_before_the_first_pass_leaves_the_sizes_alone() {
    let t = huge_text_theme();
    let atlas = ThemeAtlas::builder("huge", &t, &t).build();
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    assert_eq!(atlas.text_size_cap(), None);
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let style = ctx.style_of(theme);
        let body = style.text_styles.get(&egui::TextStyle::Body).unwrap();
        assert_eq!(body.size, 30000.0, "{theme:?}");
    }
    let mut input = input_at(1.0);
    input.max_texture_side = Some(8192);
    let _ = pass(&ctx, input, |ui| {
        ui.label("W");
    });
    let cap = atlas.text_size_cap().expect("derived in the first pass");
    let style = ctx.style_of(egui::Theme::Light);
    assert_eq!(
        style.text_styles.get(&egui::TextStyle::Body).unwrap().size,
        cap
    );
}

/// M7-04: an immediate viewport runs its whole pass inside its parent's
/// (`egui/src/context.rs:4116-4160`); on a monitor of fewer pixels per point it derives a
/// larger cap, and the parent's role scopes after it in the same pass must use the parent's:
/// at 8× the parent's density a `W` (0.849 em in egui's Ubuntu-Light, measured) drawn at the
/// child's cap is wider than the 2048 px atlas.
#[test]
fn an_immediate_viewport_leaves_its_parent_the_parents_cap() {
    use crate::NativeThemeUiExt as _;
    let t = huge_text_theme();
    let atlas = ThemeAtlas::builder("huge", &t, &t).build();
    let ctx = egui::Context::default();
    ctx.set_embed_viewports(false);
    egui::Context::set_immediate_viewport_renderer(|ctx, viewport| {
        let mut input = egui::RawInput {
            viewport_id: viewport.ids.this,
            ..egui::RawInput::default()
        };
        input.viewports.insert(
            viewport.ids.this,
            egui::ViewportInfo {
                parent: Some(viewport.ids.parent),
                native_pixels_per_point: Some(0.25),
                ..egui::ViewportInfo::default()
            },
        );
        let mut show = viewport.viewport_ui_cb;
        let _ = pass(ctx, input, |ui| show(ui));
    });
    atlas.install(&ctx);
    let _ = pass(&ctx, input_at(2.0), |_| {});
    let parent = atlas.text_size_cap().expect("derived at 2.0");
    let mut child = None;
    let mut after = None;
    let _ = pass(&ctx, input_at(2.0), |ui| {
        ui.ctx().show_viewport_immediate(
            egui::ViewportId::from_hash_of("child"),
            egui::ViewportBuilder::default(),
            |ui, _| {
                child = atlas.text_size_cap();
                ui.label("W");
            },
        );
        after = atlas.text_size_cap();
        ui.native_scope(Role::Button, RoleVariant::Normal, |ui| {
            let _ = ui.button("W");
        });
    });
    let child = child.expect("derived at 0.25");
    assert!(child > parent, "{child} > {parent}");
    assert_eq!(after, Some(parent));
}

/// docs/archive/todo_closed.md, *Closed items from M7 close (2026-10-16): items carried to M8,
/// M9a and the presets*, 'For M7's follow-up in M8: the egui plugin's per-viewport focus entry':
/// the focus entry of an immediate viewport egui has closed is let go with it, as egui drops its
/// own state of a closed viewport (`egui/src/context.rs:2756-2790`, `:2829-2835`); the root's
/// stays.
#[test]
fn a_closed_viewport_s_focus_entry_is_let_go() -> TestResult {
    use crate::NativeThemeUiExt as _;
    let ctx = bare_context();
    ctx.set_embed_viewports(false);
    next_atlas(Preset::KdeBreeze)?.install(&ctx);
    egui::Context::set_immediate_viewport_renderer(|ctx, viewport| {
        let mut input = egui::RawInput {
            viewport_id: viewport.ids.this,
            ..egui::RawInput::default()
        };
        input.viewports.insert(
            viewport.ids.this,
            egui::ViewportInfo {
                parent: Some(viewport.ids.parent),
                ..egui::ViewportInfo::default()
            },
        );
        let mut show = viewport.viewport_ui_cb;
        let _ = pass(ctx, input, |ui| show(ui));
    });
    let child = egui::ViewportId::from_hash_of("closed child");
    let root = |ctx: &egui::Context, open: bool| {
        let _ = pass(ctx, egui::RawInput::default(), |ui| {
            ui.native_scope(Role::Button, RoleVariant::Normal, |_| ());
            if open {
                ui.ctx().show_viewport_immediate(
                    child,
                    egui::ViewportBuilder::default(),
                    |ui, _| {
                        ui.native_scope(Role::Button, RoleVariant::Normal, |_| ());
                    },
                );
            }
        });
    };
    let entries = |ctx: &egui::Context| ctx.data(|d| d.count::<crate::plugin::FocusEntry>());
    root(&ctx, true);
    assert_eq!(entries(&ctx), 2, "the root's and the child's");
    root(&ctx, false);
    root(&ctx, false);
    assert_eq!(
        ctx.cumulative_pass_nr_for(child),
        0,
        "egui closed the child"
    );
    assert_eq!(entries(&ctx), 1, "the root's");
    Ok(())
}

/// M8 T6 review: an immediate viewport that opens its own immediate child in its very first
/// pass keeps its focus entry: egui counts it as having completed no pass while its child's
/// input arrives, and only its pass in progress tells it from a closed one.
#[test]
fn a_parent_in_its_first_pass_keeps_its_focus_entry() -> TestResult {
    use crate::NativeThemeUiExt as _;
    let ctx = bare_context();
    ctx.set_embed_viewports(false);
    next_atlas(Preset::KdeBreeze)?.install(&ctx);
    egui::Context::set_immediate_viewport_renderer(|ctx, viewport| {
        let mut input = egui::RawInput {
            viewport_id: viewport.ids.this,
            ..egui::RawInput::default()
        };
        input.viewports.insert(
            viewport.ids.this,
            egui::ViewportInfo {
                parent: Some(viewport.ids.parent),
                ..egui::ViewportInfo::default()
            },
        );
        let mut show = viewport.viewport_ui_cb;
        let _ = pass(ctx, input, |ui| show(ui));
    });
    let parent = egui::ViewportId::from_hash_of("first-pass parent");
    let child = egui::ViewportId::from_hash_of("first-pass child");
    let mut parent_passes = None;
    let _ = pass(&ctx, egui::RawInput::default(), |ui| {
        ui.native_scope(Role::Button, RoleVariant::Normal, |_| ());
        ui.ctx()
            .show_viewport_immediate(parent, egui::ViewportBuilder::default(), |ui, _| {
                ui.native_scope(Role::Button, RoleVariant::Normal, |_| ());
                ui.ctx().show_viewport_immediate(
                    child,
                    egui::ViewportBuilder::default(),
                    |ui, _| {
                        parent_passes = Some(ui.ctx().cumulative_pass_nr_for(parent));
                        ui.native_scope(Role::Button, RoleVariant::Normal, |_| ());
                    },
                );
            });
    });
    assert_eq!(
        parent_passes,
        Some(0),
        "the parent had completed no pass while its child ran, or the test proves nothing"
    );
    assert_eq!(
        ctx.data(|d| d.count::<crate::plugin::FocusEntry>()),
        3,
        "the root's, the parent's and the child's"
    );
    Ok(())
}

/// M8 T6 review: a focus entry `register_focus_shape` wrote before any install, so before the
/// plugin saw its viewport's input, is let go too once egui has closed the viewport.
#[test]
fn a_focus_entry_written_before_the_install_is_let_go() -> TestResult {
    let ctx = bare_context();
    ctx.set_embed_viewports(false);
    egui::Context::set_immediate_viewport_renderer(|ctx, viewport| {
        let mut input = egui::RawInput {
            viewport_id: viewport.ids.this,
            ..egui::RawInput::default()
        };
        input.viewports.insert(
            viewport.ids.this,
            egui::ViewportInfo {
                parent: Some(viewport.ids.parent),
                ..egui::ViewportInfo::default()
            },
        );
        let mut show = viewport.viewport_ui_cb;
        let _ = pass(ctx, input, |ui| show(ui));
    });
    let child = egui::ViewportId::from_hash_of("uninstalled child");
    let root = |ctx: &egui::Context, open: bool| {
        let _ = pass(ctx, egui::RawInput::default(), |ui| {
            if open {
                ui.ctx().show_viewport_immediate(
                    child,
                    egui::ViewportBuilder::default(),
                    |ui, _| {
                        let rect =
                            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(8.0, 8.0));
                        crate::register_focus_shape(
                            ui.ctx(),
                            egui::Id::unique("shape"),
                            rect,
                            egui::CornerRadius::ZERO,
                        );
                    },
                );
            }
        });
    };
    let entries = |ctx: &egui::Context| ctx.data(|d| d.count::<crate::plugin::FocusEntry>());
    root(&ctx, true);
    assert_eq!(entries(&ctx), 1, "the child's, written with no plugin");
    root(&ctx, false);
    root(&ctx, false);
    assert_eq!(
        ctx.cumulative_pass_nr_for(child),
        0,
        "egui closed the child"
    );
    next_atlas(Preset::KdeBreeze)?.install(&ctx);
    root(&ctx, false);
    assert_eq!(entries(&ctx), 0);
    Ok(())
}

/// M8 T6 review: the window theme the plugin last told a closed immediate viewport is let go
/// with its focus entry.
#[test]
fn a_closed_viewport_s_last_sent_theme_is_let_go() -> TestResult {
    let ctx = bare_context();
    ctx.set_embed_viewports(false);
    next_atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
    egui::Context::set_immediate_viewport_renderer(|ctx, viewport| {
        let mut input = with_system_theme(None);
        input.viewport_id = viewport.ids.this;
        input.viewports.insert(
            viewport.ids.this,
            egui::ViewportInfo {
                parent: Some(viewport.ids.parent),
                ..egui::ViewportInfo::default()
            },
        );
        let mut show = viewport.viewport_ui_cb;
        let _ = pass(ctx, input, |ui| show(ui));
    });
    let child = egui::ViewportId::from_hash_of("told child");
    let root = |ctx: &egui::Context, open: bool| {
        let _ = pass(ctx, with_system_theme(None), |ui| {
            if open {
                ui.ctx().show_viewport_immediate(
                    child,
                    egui::ViewportBuilder::default(),
                    |_, _| (),
                );
            }
        });
    };
    root(&ctx, true);
    assert!(
        crate::plugin::last_sent_viewports(&ctx).contains(&child),
        "the plugin told the child its theme, or the test proves nothing"
    );
    root(&ctx, false);
    root(&ctx, false);
    assert_eq!(
        ctx.cumulative_pass_nr_for(child),
        0,
        "egui closed the child"
    );
    assert!(!crate::plugin::last_sent_viewports(&ctx).contains(&child));
    Ok(())
}

/// T14 (b), D4 and decision 6: each viewport keeps its own focus origin. An immediate viewport
/// runs its pass inside its parent's (egui 0.37.0 `src/context.rs:4676-4711`); the child's
/// input holds a key press and the root's a pointer move, so the two entries differ, and a
/// focus the program gives in the root afterwards is not ringed. Once egui has closed the
/// child, its entry is gone, as its `last_sent` theme is
/// (`a_closed_viewport_s_last_sent_theme_is_let_go`).
#[test]
fn the_focus_origin_is_kept_per_viewport() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::KdeBreeze)?;
    let stroke = keyboard_only_ring(&atlas, ctx.theme())?;
    ctx.set_embed_viewports(false);
    egui::Context::set_immediate_viewport_renderer(|ctx, viewport| {
        let mut input = tab_press();
        input.viewport_id = viewport.ids.this;
        input.viewports.insert(
            viewport.ids.this,
            egui::ViewportInfo {
                parent: Some(viewport.ids.parent),
                ..egui::ViewportInfo::default()
            },
        );
        let mut show = viewport.viewport_ui_cb;
        let _ = pass(ctx, input, |ui| show(ui));
    });
    let child = egui::ViewportId::from_hash_of("keyed child");
    let mut asked = false;
    let mut show = |ui: &mut egui::Ui, open: bool, ask: bool| {
        let button = in_window(ui, |ui| ui.button("root"));
        if ask && !asked {
            button.request_focus();
            asked = true;
        }
        if open {
            ui.ctx()
                .show_viewport_immediate(child, egui::ViewportBuilder::default(), |_, _| ());
        }
        button
    };
    let origin = |ctx: &egui::Context, viewport: egui::ViewportId| {
        crate::plugin::focus_origins(ctx)
            .into_iter()
            .find(|(v, _)| *v == viewport)
            .map(|(_, o)| o)
    };

    let button = pass_ui(&ctx, egui::RawInput::default(), &mut |ui| {
        show(ui, false, false)
    });
    let layer = button.layer_id;
    watch(&probe, &[layer]);
    let _ = pass_ui(&ctx, pointer_moved(egui::Pos2::ZERO), &mut |ui| {
        show(ui, true, false)
    });
    let (root_origin, child_origin) = (origin(&ctx, egui::ViewportId::ROOT), origin(&ctx, child));
    assert!(
        root_origin.is_some() && child_origin.is_some(),
        "both entries"
    );
    assert_ne!(
        root_origin, child_origin,
        "the two viewports' entries differ"
    );

    let button = pass_ui(&ctx, egui::RawInput::default(), &mut |ui| {
        show(ui, true, true)
    });
    assert!(button.has_focus(), "the program focuses the root's button");
    assert!(
        rings_on(&seen(&probe), layer, stroke).is_empty(),
        "the child's key counts for no focus change in the root"
    );

    let _ = pass_ui(&ctx, egui::RawInput::default(), &mut |ui| {
        show(ui, false, false)
    });
    let _ = pass_ui(&ctx, egui::RawInput::default(), &mut |ui| {
        show(ui, false, false)
    });
    assert_eq!(
        ctx.cumulative_pass_nr_for(child),
        0,
        "egui closed the child"
    );
    assert!(origin(&ctx, child).is_none(), "the child's entry is gone");
    assert!(
        origin(&ctx, egui::ViewportId::ROOT).is_some(),
        "the root's stays"
    );
    Ok(())
}

/// M7-04: a pass whose sizes all lie under the cap writes no style: both base styles are the
/// same `Arc` before and after it.
#[test]
fn a_pass_under_the_cap_writes_no_style() {
    let t = resolved("kde-breeze", ColorMode::Light);
    let atlas = ThemeAtlas::builder("breeze", &t, &t).build();
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    let _ = pass(&ctx, input_at(1.0), |_| {});
    let cap = atlas.text_size_cap().expect("derived");
    let before = [egui::Theme::Light, egui::Theme::Dark].map(|t| ctx.style_of(t));
    for style in &before {
        assert!(style.text_styles.values().all(|f| f.size <= cap));
    }
    let _ = pass(&ctx, input_at(1.0), |ui| {
        ui.label("W");
    });
    for (theme, before) in [egui::Theme::Light, egui::Theme::Dark]
        .into_iter()
        .zip(&before)
    {
        assert!(
            std::sync::Arc::ptr_eq(&ctx.style_of(theme), before),
            "{theme:?}"
        );
    }
}

/// The height a one-line `Button` is drawn at in `role`'s scope (`native_scope`), under
/// `atlas` installed on a fresh context in `scheme`, after the passes that load its fonts, and
/// the height of its label as egui lays it out there (`egui/src/widget_text.rs:775-776`).
fn drawn_row_height(atlas: &ThemeAtlas, role: Role, scheme: egui::Theme) -> (f32, f32) {
    use crate::NativeThemeUiExt as _;
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    ctx.set_theme(scheme);
    let (mut height, mut label) = (0.0, 0.0);
    for _ in 0..3 {
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            ui.native_scope(role, RoleVariant::Normal, |ui| {
                height = ui.button("Row").rect.height();
                let font = egui::TextStyle::Body.resolve(ui.style());
                label =
                    ui.fonts_mut(|f| f.row_height(&font)) + ui.spacing().extra_text_line_spacing;
            });
        });
    }
    (height, label)
}

/// A stated `menu.row_height` and `list.row_height` are the drawn height of a `Button` row in
/// their scope at a text scale of 1 or less, as gpui (`geometry::with_height_rule`'s fixed
/// `h`) and iced (`Length::Fixed`) draw them: egui takes `interact_size.y` as a row's least
/// height and grows the row to its label and vertical padding, so the cell's vertical padding
/// is narrowed to fit (`style::roles::fit_row_padding`). Under macos-monterey the 17.33 px
/// menu font's line box is 20.63 of the 22 px row, which egui drew taller with the stated
/// 3 + 3 padding. Every bundled preset in both modes that states either height is checked.
/// Where egui's label alone is taller than the stated height (the system face's own row past
/// the theme's line box, which the connector never shortens, §6.15) the padding has nothing
/// left to give: the row is the label's height, and the case is printed, since it depends on
/// the faces the host has. Above 1 the theme's padding stands, for the application's own
/// growth of the row.
#[test]
fn a_stated_row_height_is_the_drawn_row_at_a_text_scale_of_one() {
    let mut faults = Vec::new();
    let mut checked = 0;
    for name in Theme::list_presets() {
        for (scheme, is_dark) in [(egui::Theme::Light, false), (egui::Theme::Dark, true)] {
            let prefs = AccessibilityPreferences::default();
            let (atlas, _) = crate::from_preset(name.key, is_dark, &prefs).unwrap();
            let Some(t) = atlas.resolved_for(scheme).cloned() else {
                faults.push(format!("{} {scheme:?}: no 0.7.2 theme", name.key));
                continue;
            };
            for (role, stated) in [
                (Role::Menu, t.menu.row_height),
                (Role::List, t.list.row_height),
            ] {
                let Some(stated) = stated else { continue };
                checked += 1;
                let (drawn, label) = drawn_row_height(&atlas, role, scheme);
                if label > stated {
                    eprintln!(
                        "{} {scheme:?} {role:?}: the label alone is {label} of the stated \
                         {stated}; drawn {drawn}",
                        name.key
                    );
                    if (drawn - label.round()).abs() > 0.01 {
                        faults.push(format!(
                            "{} {scheme:?} {role:?}: drawn {drawn}, its label {label}",
                            name.key
                        ));
                    }
                } else if (drawn - stated).abs() > 0.01 {
                    faults.push(format!(
                        "{} {scheme:?} {role:?}: drawn {drawn}, stated {stated}",
                        name.key
                    ));
                }
            }
        }
    }
    assert!(checked > 0, "no bundled preset states a row height");
    assert!(faults.is_empty(), "{faults:#?}");
}

/// Above a text scale of 1 the menu cell's vertical padding is the theme's, unfitted
/// (`to_button_padding` over egui's `menu_style` padding), so a row grown to hold its scaled
/// text keeps the stated padding round it: macos-monterey's 3.
#[test]
fn above_a_text_scale_of_one_the_row_padding_is_the_themes() {
    let mut prefs = AccessibilityPreferences::default();
    prefs.text_scaling_factor = 1.5;
    let (atlas, _) = crate::from_preset("macos-monterey", false, &prefs).unwrap();
    let mut own = egui::Style::default();
    egui::containers::menu::menu_style(&mut own);
    let want = atlas
        .resolved_for(egui::Theme::Light)
        .map(|t| crate::convert::to_button_padding(own.spacing.button_padding, &t.menu.border).y);
    assert_eq!(want, Some(3.0), "macos-monterey's stated menu padding");
    let cell = atlas
        .scheme(egui::Theme::Light)
        .cell(Role::Menu, RoleVariant::Normal);
    assert_eq!(Some(cell.spacing.button_padding.y), want);
}

/// The height egui's own `CollapsingHeader` is drawn at in the `Role::Expander` scope
/// (`native_scope`), under `atlas` installed on a fresh context in `scheme`, after the passes
/// that load its fonts, and the height of its title as egui lays it out there, in the Button
/// font (`egui/src/containers/collapsing_header.rs:518-523`, `egui/src/widget_text.rs:775-776`).
fn drawn_header_height(atlas: &ThemeAtlas, scheme: egui::Theme) -> (f32, f32) {
    use crate::NativeThemeUiExt as _;
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    ctx.set_theme(scheme);
    let (mut height, mut title) = (0.0, 0.0);
    for _ in 0..3 {
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            ui.native_scope(Role::Expander, RoleVariant::Normal, |ui| {
                height = egui::CollapsingHeader::new("Header")
                    .show(ui, |_| ())
                    .header_response
                    .rect
                    .height();
                let font = egui::TextStyle::Button.resolve(ui.style());
                title =
                    ui.fonts_mut(|f| f.row_height(&font)) + ui.spacing().extra_text_line_spacing;
            });
        });
    }
    (height, title)
}

/// A stated `expander.header_height` is the drawn height of egui's own `CollapsingHeader` in
/// the expander's scope at a text scale of 1 or less, by the rule every stated row height
/// takes (M9-150), as gpui draws its accordion header (`geometry::accordion_title`'s fixed
/// `h`): egui takes `interact_size.y` as the header's least height and grows it to its title
/// and vertical padding (`egui/src/containers/collapsing_header.rs:531-532`), so the cell's
/// vertical padding is narrowed to fit (`style::roles::fit_row_padding`). Every bundled preset
/// in both modes, and material-3 with its 48 px header lowered to 24, under its 10 px padding
/// above and below its title. Where the title alone is taller than the stated height the
/// padding has nothing left to give, and the header is the title's height.
#[test]
fn a_stated_header_height_is_the_drawn_header_at_a_text_scale_of_one() {
    let prefs = AccessibilityPreferences::default();
    let mut atlases = Vec::new();
    for name in Theme::list_presets() {
        for (scheme, is_dark) in [(egui::Theme::Light, false), (egui::Theme::Dark, true)] {
            let (atlas, _) = crate::from_preset(name.key, is_dark, &prefs).unwrap();
            atlases.push((name.key.to_string(), scheme, atlas));
        }
    }
    let mut low = resolved("material-3", ColorMode::Light);
    assert_eq!(
        low.expander.header_height, 48.0,
        "material-3's stated header"
    );
    low.expander.header_height = 24.0;
    let atlas = ThemeAtlas::builder("low", &low, &low)
        .accessibility(&prefs)
        .build();
    atlases.push(("material-3 at 24".to_string(), egui::Theme::Light, atlas));
    let mut faults = Vec::new();
    for (name, scheme, atlas) in &atlases {
        let Some(stated) = atlas
            .resolved_for(*scheme)
            .map(|t| t.expander.header_height)
        else {
            faults.push(format!("{name} {scheme:?}: no 0.7.2 theme"));
            continue;
        };
        let (drawn, title) = drawn_header_height(atlas, *scheme);
        let want = if title > stated {
            title.round()
        } else {
            stated
        };
        if (drawn - want).abs() > 0.01 {
            faults.push(format!(
                "{name} {scheme:?}: drawn {drawn}, stated {stated}, its title {title}"
            ));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// What a single-line field at rest in the `Role::Input` scope measures from
/// `TextEdit::show`: the insets of its `text_clip_rect` within `response.rect` (left, right,
/// top), its height, and its text's row, the clip's height. Its text runs past the field, so
/// the clip spans the room inside the frame: a shorter text's atom is only as wide as the text
/// (`egui-0.37.0/src/atomics/container_atom.rs`, `item_rect`).
struct FieldInsets {
    left: f32,
    right: f32,
    top: f32,
    height: f32,
    row: f32,
}

/// The field of [`FieldInsets`] under `atlas` in `scheme`, drawn plain (`framed` false) or with
/// `input_frame`, after the passes that load its fonts.
fn field_insets(
    atlas: &ThemeAtlas,
    t: &ResolvedTheme,
    scheme: egui::Theme,
    framed: bool,
) -> FieldInsets {
    use crate::NativeThemeUiExt as _;
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    ctx.set_theme(scheme);
    let id = egui::Id::unique("e6-field");
    let mut text = "a field whose text runs past its right edge ".repeat(8);
    let mut measured = None;
    for _ in 0..3 {
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                let edit = egui::TextEdit::singleline(&mut text).id(id);
                let edit = if framed {
                    edit.frame(crate::input_frame(ui, id, t))
                } else {
                    edit
                };
                let out = edit.show(ui);
                let rect = out.response.response.rect;
                let clip = out.text_clip_rect;
                measured = Some(FieldInsets {
                    left: clip.left() - rect.left(),
                    right: rect.right() - clip.right(),
                    top: clip.top() - rect.top(),
                    height: rect.height(),
                    row: clip.height(),
                });
            });
        });
    }
    measured.expect("the pass ran")
}

/// E6: a single-line field at rest in the `Role::Input` scope keeps the platform's padding
/// inside its border, drawn plain or with `input_frame`. With w = `input.border.line_width`,
/// a side the theme states is w + that side's padding with `input_frame`; drawn plain, an axis
/// with both sides stated is w + their mean, `to_button_padding`'s pair rule, so the two ways
/// agree on every preset but windows-11, whose sides differ. On an unstated side the two ways
/// agree, and the cell's `button_padding` component is the base style's. The bottom is
/// asserted through the height: the larger of `interact_size.y` and the top, the text's row
/// and the expected bottom. Every expected value passes through egui's own rounding
/// (`Frame::apply_stroke_and_expansion_without_layout_shift`, `Frame::total_margin`,
/// `egui-0.37.0/src/containers/frame.rs`), as egui's `TextEdit` frame does
/// (`egui-0.37.0/src/theme/default_style.rs`, `StyleProvider<TextEditStyle>`), and the height
/// through the GUI rounding of the rect egui allocates.
#[test]
fn e6_a_resting_field_keeps_the_platform_padding_either_way() {
    use egui::emath::GuiRounding as _;
    const SIDES_DIFFER: &[&str] = &["windows-11"];
    let mut faults = Vec::new();
    let mut differ = Vec::new();
    for name in Theme::list_presets() {
        let light = resolved(name.key, ColorMode::Light);
        let dark = resolved(name.key, ColorMode::Dark);
        let atlas = ThemeAtlas::builder(name.key, &light, &dark).build();
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let Some(t) = atlas.resolved_for(scheme) else {
                faults.push(format!("{} {scheme:?}: no 0.7.2 theme", name.key));
                continue;
            };
            let styles = atlas.scheme(scheme);
            let cell = styles.cell(Role::Input, RoleVariant::Normal);
            let state = cell.visuals.widgets.inactive;
            let through_egui = |inner: egui::Margin| {
                egui::Frame {
                    inner_margin: inner,
                    ..Default::default()
                }
                .apply_stroke_and_expansion_without_layout_shift(state.bg_stroke, state.expansion)
                .total_margin()
            };
            let w = t.input.border.line_width;
            let p = &t.input.border.padding;
            let side = |v: Option<f32>| v.filter(|v| v.is_finite()).map(|v| w + v);
            let (left, right, top, bottom) =
                (side(p.left), side(p.right), side(p.top), side(p.bottom));
            let pair = |a: Option<f32>, b: Option<f32>| a.zip(b).map(|(a, b)| f32::midpoint(a, b));
            let base = styles.base.spacing.button_padding;
            let unstated = through_egui(egui::Margin::from(base));
            let one = |v: f32| through_egui(egui::Margin::from(v));
            let two = |v: egui::Vec2| through_egui(egui::Margin::from(v));
            // the accessor way: each stated side its own
            let accessor_want = [
                left.map(|v| one(v).left),
                right.map(|v| one(v).right),
                top.map(|v| one(v).top),
                bottom.map(|v| one(v).bottom),
            ];
            // the plain way: an axis with both sides stated takes their mean
            let x = pair(left, right);
            let y = pair(top, bottom);
            let plain_want = [
                x.map(|v| two(egui::vec2(v, 0.0)).left),
                x.map(|v| two(egui::vec2(v, 0.0)).right),
                y.map(|v| two(egui::vec2(0.0, v)).top),
                y.map(|v| two(egui::vec2(0.0, v)).bottom),
            ];
            let plain = field_insets(&atlas, t, scheme, false);
            let framed = field_insets(&atlas, t, scheme, true);
            let tag = format!("{} {scheme:?}", name.key);
            if left.is_some() != right.is_some() || top.is_some() != bottom.is_some() {
                faults.push(format!(
                    "{tag}: an axis states one side only: {p:?}, line width {w}"
                ));
            }
            for (way, got, want) in [
                ("plain", &plain, plain_want),
                ("input_frame", &framed, accessor_want),
            ] {
                let measured = [got.left, got.right, got.top];
                for (i, label) in ["left", "right", "top"].into_iter().enumerate() {
                    if let Some(want) = want[i]
                        && measured[i] != want
                    {
                        faults.push(format!(
                            "{tag} {way}: {label} {}, expected {want}",
                            measured[i]
                        ));
                    }
                }
                let want_bottom = want[3].unwrap_or(unstated.bottom);
                // the allocated rect at egui's GUI rounding (`egui-0.37.0/src/layout.rs`,
                // `GuiRounding::round_ui`, `emath-0.37.0/src/gui_rounding.rs`)
                let want_height = cell
                    .spacing
                    .interact_size
                    .y
                    .max(got.top + got.row + want_bottom)
                    .round_ui();
                if got.height != want_height {
                    faults.push(format!(
                        "{tag} {way}: height {}, expected {want_height} (top {}, row {}, bottom {want_bottom})",
                        got.height, got.top, got.row
                    ));
                }
            }
            let unstated_sides = [
                ("left", left.is_none(), plain.left, framed.left),
                ("right", right.is_none(), plain.right, framed.right),
                ("top", top.is_none(), plain.top, framed.top),
            ];
            for (label, is_unstated, a, b) in unstated_sides {
                if is_unstated && a != b {
                    faults.push(format!(
                        "{tag}: unstated {label}: plain {a}, input_frame {b}"
                    ));
                }
            }
            if (left.is_none() || right.is_none()) && cell.spacing.button_padding.x != base.x {
                faults.push(format!(
                    "{tag}: the cell's button_padding.x {}, the base style's {}",
                    cell.spacing.button_padding.x, base.x
                ));
            }
            if (top.is_none() || bottom.is_none()) && cell.spacing.button_padding.y != base.y {
                faults.push(format!(
                    "{tag}: the cell's button_padding.y {}, the base style's {}",
                    cell.spacing.button_padding.y, base.y
                ));
            }
            if accessor_want != plain_want && scheme == egui::Theme::Light {
                differ.push(name.key);
            }
        }
    }
    assert_eq!(differ, SIDES_DIFFER, "the presets whose two ways differ");
    assert!(faults.is_empty(), "{faults:#?}");
}

/// E6: on every bundled preset in both modes, a side [`crate::input_margin`] or
/// [`crate::text_area_margin`] takes from no stated padding is the «input» cell's
/// `spacing.button_padding` component as egui's own `TextEdit` frame narrows it to a `Margin`
/// (`Margin::from(Vec2)`, `egui-0.37.0/src/theme/default_style.rs`,
/// `StyleProvider<TextEditStyle>`); an unstated `text_area` side is `input_margin`'s; and the
/// mean of a stated pair of `input_margin`'s sides is the cell's component, spec §5's pair rule
/// (`convert::to_button_padding`), each narrowed to a whole point as egui narrows a margin
/// (`Margin::from(f32)`, `epaint-0.37.0/src/margin.rs`): a half-point line width beside a
/// stated side (macos-monterey, macos-tahoe; ios-13's, the third, has none) leaves the
/// component on a half point, and windows-11's sides 6 / 7 leave their mean there.
#[test]
fn the_field_accessors_take_the_input_cell_s_padding_where_none_is_stated() {
    let mut faults = Vec::new();
    for name in Theme::list_presets() {
        let light = resolved(name.key, ColorMode::Light);
        let dark = resolved(name.key, ColorMode::Dark);
        let atlas = ThemeAtlas::builder(name.key, &light, &dark).build();
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let Some(t) = atlas.resolved_for(scheme) else {
                faults.push(format!("{} {scheme:?}: no 0.7.2 theme", name.key));
                continue;
            };
            let cell = egui::Margin::from(
                atlas
                    .scheme(scheme)
                    .cell(Role::Input, RoleVariant::Normal)
                    .spacing
                    .button_padding,
            );
            let input = crate::input_margin(t);
            let area = crate::text_area_margin(t);
            let stated = |v: Option<f32>| v.is_some_and(f32::is_finite);
            let (ip, ap) = (&t.input.border.padding, &t.text_area.border.padding);
            let tag = format!("{} {scheme:?}", name.key);
            let sides = [
                ("left", ip.left, ap.left, input.left, area.left, cell.left),
                (
                    "right",
                    ip.right,
                    ap.right,
                    input.right,
                    area.right,
                    cell.right,
                ),
                ("top", ip.top, ap.top, input.top, area.top, cell.top),
                (
                    "bottom",
                    ip.bottom,
                    ap.bottom,
                    input.bottom,
                    area.bottom,
                    cell.bottom,
                ),
            ];
            for (label, own, area_own, got, area_got, want) in sides {
                if !stated(own) && got != want {
                    faults.push(format!(
                        "{tag}: input_margin's unstated {label} {got}, the cell's {want}"
                    ));
                }
                let area_want = if stated(own) { got } else { want };
                if !stated(area_own) && area_got != area_want {
                    faults.push(format!(
                        "{tag}: text_area_margin's unstated {label} {area_got}, expected {area_want}"
                    ));
                }
            }
            let pairs = [
                (
                    "x",
                    ip.left,
                    ip.right,
                    input.leftf(),
                    input.rightf(),
                    cell.left,
                ),
                (
                    "y",
                    ip.top,
                    ip.bottom,
                    input.topf(),
                    input.bottomf(),
                    cell.top,
                ),
            ];
            for (axis, a, b, got_a, got_b, want) in pairs {
                if stated(a)
                    && stated(b)
                    && egui::Margin::from(f32::midpoint(got_a, got_b)).left != want
                {
                    faults.push(format!(
                        "{tag}: input_margin's {axis} pair {got_a} / {got_b}, the cell's {want}"
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// The bundled presets in both modes, in `Theme::list_presets`' order, whose built style
/// satisfies `keeps`.
fn presets_where(keeps: impl Fn(&crate::atlas::SchemeStyles) -> bool) -> [Vec<&'static str>; 2] {
    [egui::Theme::Light, egui::Theme::Dark].map(|scheme| {
        Theme::list_presets()
            .iter()
            .filter(|name| {
                let light = resolved(name.key, ColorMode::Light);
                let dark = resolved(name.key, ColorMode::Dark);
                keeps(
                    ThemeAtlas::builder(name.key, &light, &dark)
                        .build()
                        .scheme(scheme),
                )
            })
            .map(|name| name.key)
            .collect()
    })
}

/// The presets on which egui's own `button_padding` stands in the base style, because the
/// theme states no `button.border.padding` (`egui-0.37.0/src/style.rs:1568`): the ten community
/// presets and ios-13, read from the built styles against `egui::Style::default()`.
#[test]
fn egui_s_own_button_padding_stands_on_the_eleven() {
    const ELEVEN: &[&str] = &[
        "ios-13",
        "catppuccin-latte",
        "catppuccin-frappe",
        "catppuccin-macchiato",
        "catppuccin-mocha",
        "nord",
        "dracula",
        "gruvbox",
        "solarized",
        "tokyo-night",
        "one-dark",
    ];
    let own = egui::Style::default().spacing.button_padding;
    for got in presets_where(|s| s.base.spacing.button_padding == own) {
        assert_eq!(got, ELEVEN);
    }
}

/// The presets with a «menu», «list» or «toolbar» cell whose `interact_size.y` is egui's own
/// (`egui-0.37.0/src/style.rs:1570`), the row height the theme leaves unstated there
/// (`style::roles::row_height`): all but macos-monterey, read from the built styles against
/// `egui::Style::default()`.
#[test]
fn egui_s_own_row_height_stands_on_all_but_macos_monterey() {
    let own = egui::Style::default().spacing.interact_size.y;
    let want: Vec<&str> = Theme::list_presets()
        .iter()
        .map(|name| name.key)
        .filter(|key| *key != "macos-monterey")
        .collect();
    for got in presets_where(|s| {
        [Role::Menu, Role::List, Role::Toolbar]
            .into_iter()
            .any(|role| s.cell(role, RoleVariant::Normal).spacing.interact_size.y == own)
    }) {
        assert_eq!(got, want);
    }
}

/// The 0.8.0 kde-breeze with `patch` laid over it, its atlas installed with a probe after it.
fn next_ring_harness(
    patch: native_theme::next::ThemePatch,
) -> Result<(egui::Context, ThemeAtlas, LayerProbe), Box<dyn std::error::Error>> {
    use native_theme::next::{Preset, ThemeContext};
    let theme = native_theme::next::Theme::preset(Preset::KdeBreeze).with_patch(patch);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let atlas = crate::next::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
    let ctx = bare_context();
    atlas.install(&ctx);
    let probe = LayerProbe::default();
    ctx.add_plugin(probe.clone());
    Ok((ctx, atlas, probe))
}

/// A ring of `width` in magenta at `offset`, of `kind`.
fn magenta_ring(
    kind: native_theme::next::FocusKind,
    width: f32,
    offset: f32,
) -> Option<Arc<native_theme::next::FocusIndicator>> {
    triggered_ring(kind, width, offset, None)
}

/// [`magenta_ring`] shown as `trigger` says.
fn triggered_ring(
    kind: native_theme::next::FocusKind,
    width: f32,
    offset: f32,
    trigger: Option<native_theme::next::FocusTrigger>,
) -> Option<Arc<native_theme::next::FocusIndicator>> {
    use native_theme::next::{Color, FocusIndicator, Stroke};
    Some(Arc::new(FocusIndicator::new(
        kind,
        Stroke::uniform(width, Color::new(1.0, 0.0, 1.0, 1.0)),
        Stroke::None,
        offset,
        None,
        trigger,
    )))
}

/// FR4: where the part a role's cell reads states a ring of its own at the focused state, the
/// plugin paints it round a widget in that role's scope in place of the global ring, on the
/// same geometry (the widget's rect grown by the ring's offset); a role whose part states none
/// paints none; another role keeps the global ring; a widget in no scope takes the button body's
/// ring, as it takes its look.
#[test]
fn a_parts_own_ring_is_drawn_in_place_of_the_global_one() -> Result<(), Box<dyn std::error::Error>>
{
    use crate::plugin::PartRing;
    use native_theme::next::{
        ButtonRule, CheckboxRule, FocusKind, PartPatch, ThemePatch, WidgetState,
    };
    let patch = || {
        ThemePatch::new()
            .button(
                ButtonRule::new()
                    .states(WidgetState::FOCUSED)
                    .body(PartPatch::new().focus(magenta_ring(FocusKind::Ring, 3.0, 1.0))),
            )
            .checkbox(
                CheckboxRule::new()
                    .states(WidgetState::FOCUSED)
                    .indicator(PartPatch::new().focus(None)),
            )
    };
    for role in [
        Some(Role::Button),
        Some(Role::Tab),
        Some(Role::Checkbox),
        None,
    ] {
        let (ctx, atlas, probe) = next_ring_harness(patch())?;
        let theme = ctx.theme();
        let global = *atlas
            .focus_ring(theme)
            .ok_or("kde-breeze states no focus ring")?;
        let PartRing::Own(Some(own)) = atlas
            .scheme(theme)
            .part_rings(Role::Button, RoleVariant::Normal)
            .keyboard
        else {
            return Err("the button's body states no ring of its own".into());
        };
        assert_eq!((own.stroke.width, own.offset), (3.0, 1.0));
        assert_ne!(
            own.stroke, global.stroke,
            "the test could not tell the rings apart"
        );
        let mut show = |ui: &mut egui::Ui| {
            in_window(ui, |ui| match role {
                Some(role) => {
                    ui.native_scope(role, RoleVariant::Normal, |ui| ui.button("b"))
                        .inner
                }
                None => ui.button("b"),
            })
        };
        let first = pass_ui(&ctx, egui::RawInput::default(), &mut show);
        watch(&probe, &[first.layer_id]);
        let focused = pass_ui(&ctx, tab_press(), &mut show);
        assert!(focused.has_focus(), "{role:?}: Tab focuses the button");
        let seen = seen(&probe);
        let (owns, globals) = (
            rings_on(&seen, first.layer_id, own.stroke),
            rings_on(&seen, first.layer_id, global.stroke),
        );
        match role {
            Some(Role::Button) | None => {
                assert_eq!(globals.len(), 0, "{role:?}: the global ring is not drawn");
                assert_eq!(
                    owns.iter().map(|r| r.rect).collect::<Vec<_>>(),
                    [focused.rect.expand(own.offset)],
                    "{role:?}: the body's own ring, on the ring's geometry"
                );
            }
            Some(Role::Tab) => {
                assert_eq!(owns.len(), 0, "the tab states no ring of its own");
                assert_eq!(globals.len(), 1, "the global ring");
            }
            _ => assert_eq!(
                (owns.len(), globals.len()),
                (0, 0),
                "the indicator states none"
            ),
        }
    }
    Ok(())
}

/// FR4: a part's own ring is asked at `FOCUS_VISIBLE` for a focus that followed a key press
/// and at `FOCUSED` for another (which `FOCUS_VISIBLE` holds too), a checked check box's with
/// `CHECKED`; one egui cannot draw (a fill) is none, noted unmapped at its home.
#[test]
fn a_parts_own_ring_is_read_at_the_focus_s_state() -> Result<(), Box<dyn std::error::Error>> {
    use crate::plugin::PartRing;
    use native_theme::next::{
        ButtonRule, CheckboxRule, FocusKind, PartPatch, ThemePatch, WidgetState,
    };
    let ring = |kind| PartPatch::new().focus(magenta_ring(kind, 2.0, 0.0));
    let patch = ThemePatch::new()
        .button(
            ButtonRule::new()
                .states(WidgetState::FOCUS_VISIBLE)
                .body(ring(FocusKind::Ring)),
        )
        .checkbox(
            CheckboxRule::new()
                .states(WidgetState::FOCUSED | WidgetState::CHECKED)
                .indicator(ring(FocusKind::Ring)),
        )
        .tab(
            native_theme::next::TabRule::new()
                .states(WidgetState::FOCUSED)
                .tab(ring(FocusKind::Fill)),
        );
    let (ctx, atlas, _) = next_ring_harness(patch)?;
    let rings = |role, variant| atlas.scheme(ctx.theme()).part_rings(role, variant);
    let own = |ring: PartRing| matches!(ring, PartRing::Own(Some(_)));
    let button = rings(Role::Button, RoleVariant::Normal);
    assert_eq!(
        button.pointer,
        PartRing::Global,
        "a pointer focus asks at FOCUSED"
    );
    assert!(
        own(button.keyboard),
        "a keyboard focus asks at FOCUS_VISIBLE"
    );
    let checked = rings(Role::Checkbox, RoleVariant::Selected);
    assert!(
        own(checked.pointer) && own(checked.keyboard),
        "the checked box's"
    );
    assert_eq!(
        rings(Role::Checkbox, RoleVariant::Normal),
        crate::plugin::PartRings::default(),
        "the unchecked box states none"
    );
    let tab = rings(Role::Tab, RoleVariant::Normal);
    assert_eq!(
        (tab.pointer, tab.keyboard),
        (PartRing::Own(None), PartRing::Own(None))
    );
    for at in ["FOCUSED", "FOCUS_VISIBLE"] {
        let path = format!("tab.tab({at}).focus.kind");
        assert!(
            atlas
                .notes()
                .iter()
                .any(|note| matches!(note, crate::Note::Unmapped { path: p } if *p == path)),
            "{path} noted unmapped"
        );
    }
    Ok(())
}

/// FR4: egui has no radio role, so a ring `radio.indicator` states of its own is not drawn and
/// is noted unmapped at its home, at the state it is stated for: a rule for `FOCUS_VISIBLE`
/// notes `radio.indicator(FOCUS_VISIBLE).focus` and not the `FOCUSED` one, which the unpatched
/// kde-breeze notes neither of.
#[test]
fn a_radios_own_ring_is_noted_unmapped() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::next::{FocusKind, PartPatch, RadioRule, ThemePatch, WidgetState};
    let noted = |atlas: &ThemeAtlas, path: &str| {
        atlas
            .notes()
            .iter()
            .any(|note| matches!(note, crate::Note::Unmapped { path: p } if *p == path))
    };
    let [pointer, keyboard] = [
        "radio.indicator(FOCUSED).focus",
        "radio.indicator(FOCUS_VISIBLE).focus",
    ];
    let (_, bare, _) = next_ring_harness(ThemePatch::new())?;
    assert!(
        !noted(&bare, pointer) && !noted(&bare, keyboard),
        "the unpatched kde-breeze states no radio ring"
    );
    let patch = ThemePatch::new().radio(
        RadioRule::new()
            .states(WidgetState::FOCUS_VISIBLE)
            .indicator(PartPatch::new().focus(magenta_ring(FocusKind::Ring, 2.0, 0.0))),
    );
    let (_, atlas, _) = next_ring_harness(patch)?;
    assert!(noted(&atlas, keyboard), "{keyboard} noted unmapped");
    assert!(!noted(&atlas, pointer), "{pointer} is not stated");
    Ok(())
}

/// The pass that clicks into a single-line text edit in a `Role::Input` scope of `ctx`, a focus
/// that follows no key, with the layer it is drawn on watched by `probe`.
fn click_into_input(ctx: &egui::Context, probe: &LayerProbe) -> egui::Response {
    let mut text = String::new();
    let mut show = |ui: &mut egui::Ui| {
        in_window(ui, |ui| {
            ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                ui.text_edit_singleline(&mut text)
            })
            .inner
        })
    };
    let field = pass_ui(ctx, egui::RawInput::default(), &mut show);
    watch(probe, &[field.layer_id]);
    let field = pass_ui(ctx, egui::RawInput::default(), &mut show);
    let centre = field.rect.center();
    let _ = pass_ui(ctx, primary(centre, true), &mut show);
    pass_ui(ctx, primary(centre, false), &mut show)
}

/// FR4: a part's own ring is shown as its own trigger says, not as the global ring's: stated
/// `KeyboardOnly`, a text field a click focuses draws none; stated `Always`, under kde-breeze's
/// keyboard-only global ring, the same click draws the field's own ring.
#[test]
fn a_parts_own_ring_is_shown_as_its_trigger_says() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::next::{
        FocusKind, FocusTrigger, InputRule, PartPatch, ThemePatch, WidgetState,
    };
    for (trigger, drawn) in [(FocusTrigger::KeyboardOnly, 0), (FocusTrigger::Always, 1)] {
        let patch = ThemePatch::new().input(InputRule::new().states(WidgetState::FOCUSED).field(
            PartPatch::new().focus(triggered_ring(FocusKind::Ring, 3.0, 1.0, Some(trigger))),
        ));
        let (ctx, atlas, probe) = next_ring_harness(patch)?;
        let theme = ctx.theme();
        let global = atlas
            .focus_ring(theme)
            .ok_or("kde-breeze states no focus ring")?;
        if !global.keyboard_only {
            return Err(
                "kde-breeze's global ring is not keyboard only: the test proves nothing".into(),
            );
        }
        let crate::plugin::PartRing::Own(Some(own)) = atlas
            .scheme(theme)
            .part_rings(Role::Input, RoleVariant::Normal)
            .pointer
        else {
            return Err(format!("{trigger:?}: the field states no ring of its own").into());
        };
        let field = click_into_input(&ctx, &probe);
        if !field.has_focus() {
            return Err("the click does not focus the field".into());
        }
        let seen = seen(&probe);
        assert_eq!(
            rings_on(&seen, field.layer_id, own.stroke).len(),
            drawn,
            "{trigger:?}: the field's own ring after a click"
        );
        assert!(
            rings_on(&seen, field.layer_id, global.stroke).is_empty(),
            "{trigger:?}: the global ring is not drawn"
        );
    }
    Ok(())
}
