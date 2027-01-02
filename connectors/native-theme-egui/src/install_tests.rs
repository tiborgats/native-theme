//! §13 T5, T6, T8, T13, T14, T16, T18 and T4 (c), with the atlas's own accessors (T18 (a)
//! among them), the builder's defaults and `role_modifier`'s merge.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use crate::{AccessibilityPreferences, IconSet, Role, RoleVariant, Surface, ThemeAtlas};
use native_theme::{
    Preset, ResolvedTheme as NtResolved, Scheme, Theme as NtTheme, ThemeContext, ThemePatch,
};

mod caret;
mod escape;
mod focus_ring;
mod frames;
mod own_widgets;
mod part_boxes;
mod search_match;
mod side_panel;
mod splitter;
mod splitter_grip;
mod tabs;
mod text;
mod window_title;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// A 0.8.0 theme resolved for each scheme, for an active and an inactive window: light, light
/// inactive, dark, dark inactive, as `to_theme` takes them.
pub(crate) fn schemes(theme: &NtTheme) -> [NtResolved; 4] {
    [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx))
}

/// A bundled preset's atlas on the 0.8.0 model: `to_theme` of the preset resolved for
/// each scheme, for an active and an inactive window.
pub(crate) fn preset_atlas(preset: Preset) -> Result<ThemeAtlas, crate::Unmapped> {
    theme_atlas(&NtTheme::preset(preset))
}

/// [`preset_atlas`] of a theme a test made.
pub(crate) fn theme_atlas(theme: &NtTheme) -> Result<ThemeAtlas, crate::Unmapped> {
    let [light, light_inactive, dark, dark_inactive] = schemes(theme);
    crate::to_theme(&light, &light_inactive, &dark, &dark_inactive)
}

/// A bundled preset's atlas on the 0.8.0 model through the builder, with the OS colour mode
/// `mode` (`Builder::os_mode`, §4.3).
pub(crate) fn atlas_with_os_mode(
    preset: Preset,
    mode: Scheme,
) -> Result<ThemeAtlas, crate::Unmapped> {
    let [light, light_inactive, dark, dark_inactive] = schemes(&NtTheme::preset(preset));
    ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .os_mode(mode)
        .build()
}

/// A bundled preset on the 0.8.0 model with the TOML theme patch `patch` laid over it.
fn patched(preset: Preset, patch: &str) -> Result<NtTheme, Box<dyn std::error::Error>> {
    Ok(NtTheme::preset(preset).with_patch(ThemePatch::from_toml(patch)?))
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
    let breeze = NtTheme::preset(Preset::KdeBreeze);
    let adwaita = NtTheme::preset(Preset::Adwaita);
    let light = breeze.resolve(&scaled(ThemeContext::light()));
    let light_inactive = breeze.resolve(&scaled(ThemeContext::light().with_window_active(false)));
    let dark = adwaita.resolve(&ThemeContext::dark());
    let dark_inactive = adwaita.resolve(&ThemeContext::dark().with_window_active(false));
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .os_mode(Scheme::Dark)
        .build()?;
    assert_ne!(light.name, dark.name, "or the name check proves nothing");
    assert_eq!(atlas.name(), &*light.name);
    assert_eq!(atlas.resolved_for(egui::Theme::Light), Some(&light));
    assert_eq!(atlas.resolved_for(egui::Theme::Dark), Some(&dark));
    let mut prefs = AccessibilityPreferences::default();
    prefs.text_scaling_factor = 1.5;
    assert_eq!(atlas.accessibility(), &prefs);
    let gaps = |r: &NtResolved| {
        (
            r.layout.widget_gap,
            r.layout.container_margin,
            r.layout.window_margin,
            r.layout.section_gap,
        )
    };
    assert_ne!(
        gaps(&light),
        gaps(&dark),
        "or the layout check proves nothing"
    );
    assert_eq!(atlas.layout(), &light.layout);
    assert_eq!(atlas.os_mode(), Some(Scheme::Dark));
    assert_eq!(atlas.icon_set(), light.icons.set);
    let (light_icons, dark_icons) = (light.icons.theme.as_deref(), dark.icons.theme.as_deref());
    assert!(light_icons.is_some() && light_icons != dark_icons);
    assert_eq!(atlas.icon_theme(egui::Theme::Light), light_icons);
    assert_eq!(atlas.icon_theme(egui::Theme::Dark), dark_icons);
    // kde-breeze light's `toolbar.button(CHECKED).fill`, #23262920
    assert_eq!(
        crate::toolbar_button_checked_background(&light),
        Ok(Some(egui::Color32::from_rgba_unmultiplied(
            0x23, 0x26, 0x29, 0x20
        )))
    );
    // and its `toolbar.button(CHECKED).stroke.color`, #d1d1d2 (E9)
    assert_eq!(
        crate::toolbar_button_checked_border_color(&light),
        Ok(Some(egui::Color32::from_rgb(0xd1, 0xd1, 0xd2)))
    );
    // ios-13 states neither for `CHECKED`
    let unstated = NtTheme::preset(Preset::Ios13).resolve(&ThemeContext::light());
    assert_eq!(
        crate::toolbar_button_checked_background(&unstated),
        Ok(None)
    );
    assert_eq!(
        crate::toolbar_button_checked_border_color(&unstated),
        Ok(None)
    );
    Ok(())
}

/// §4.2, §4.3: the documented defaults of every optional input: no OS colour mode, no font
/// plan, and the preferences of a context that asks for none.
#[test]
fn the_builder_defaults_are_the_documented_ones() -> TestResult {
    let [light, light_inactive, dark, dark_inactive] = schemes(&NtTheme::preset(Preset::KdeBreeze));
    let build = || ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive).build();
    let atlas = build()?;
    assert_eq!(atlas.accessibility(), &AccessibilityPreferences::default());
    assert_eq!(atlas.os_mode(), None);
    assert_eq!(atlas.fonts(), None);
    // kde-breeze gives the notes of its own values alone (`known_notes`), each listed there with
    // the unit that takes it off.
    assert!(
        crate::known_notes::are_own(Preset::KdeBreeze, atlas.notes()),
        "{:?}",
        atlas.notes()
    );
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

/// `surface_frame` is total over the thirteen surfaces and both themes, and every frame equals
/// itself (no `NaN`); `style::frames`'s tests and T10 pin the values.
#[test]
fn surface_frame_is_total_over_both_themes() -> TestResult {
    let atlas = preset_atlas(Preset::KdeBreeze)?;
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
    let atlas = preset_atlas(Preset::KdeBreeze)?;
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
    let atlas = preset_atlas(Preset::KdeBreeze)?;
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
/// open one is set apart by a theme patch; a title draws no line in any state where no rule
/// states its line, egui's own menu bar's (`menu_style`), where the cell outlines a hovered item
/// (E1), and a line a rule states (audit row 12). What kde-breeze states nothing of is egui's
/// own menu bar's. adwaita states no look of a title: the modifier gives the cell with egui's
/// own menu bar's lines.
#[test]
fn t18_a_the_menu_bar_modifier_is_the_menu_cell_with_the_bar_fields() -> TestResult {
    use native_theme::WidgetState;
    let rgb = egui::Color32::from_rgb;
    let breeze = rgb(0x3d, 0xae, 0xe9);
    let open = rgb(0xf0, 0xa0, 0x14);
    let stock = NtTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    for state in [WidgetState::HOVER, WidgetState::OPEN] {
        assert_eq!(
            crate::state_fill_of(&stock.menu_bar.item(state), "menu_bar.item.fill"),
            Ok(Some(breeze)),
            "{state:?}"
        );
    }
    let theme = patched(
        Preset::KdeBreeze,
        "[[widgets.menu_bar.rules]]\nstates = [\"open\"]\nitem.fill = \"#f0a014\"\n",
    )?;
    let atlas = theme_atlas(&theme)?;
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
        assert_eq!(e.bg_stroke, egui::Stroke::NONE);
    }
    assert_ne!(
        cell.visuals.widgets.hovered.bg_stroke, w.hovered.bg_stroke,
        "the cell outlines a hovered item, or the stroke check proves nothing"
    );
    assert_eq!(bar.spacing.button_padding, egui::vec2(10.0, 6.0));
    // a title at rest is egui's own menu bar's in the base style, its text
    // `menu_bar.item_label(NONE)`'s and its corners `menu_bar.item(NONE)`'s, both stated
    let own = own_titles(&atlas);
    let mut rest = own.inactive;
    let text = crate::mapping::build::text_color(&stock.menu_bar.item_label(WidgetState::NONE))
        .ok_or("no title colour")?;
    rest.fg_stroke.color = crate::convert::to_color32(text);
    let radius = crate::radius_of(&stock.menu_bar.item(WidgetState::NONE)).ok_or("no corners")?;
    rest.corner_radius = crate::convert::to_corner_radius(own.inactive.corner_radius, radius);
    assert_eq!(w.inactive, rest);
    for e in [&w.hovered, &w.active, &w.open] {
        assert_eq!(e.corner_radius, rest.corner_radius);
    }
    assert_eq!(w.noninteractive, cell.visuals.widgets.noninteractive);
    assert_eq!(bar.text_styles, cell.text_styles);

    // a stated line is the title's: under the pointer and pressed the hovered one's
    let red = rgb(0xff, 0x00, 0x00);
    let lined = patched(
        Preset::KdeBreeze,
        "[[widgets.menu_bar.rules]]\nstates = [\"hover\"]\n\
         item.stroke = { width = 2.0, color = \"#ff0000\" }\n",
    )?;
    let mut bar = egui::Style::default();
    theme_atlas(&lined)?
        .menu_bar_modifier(egui::Theme::Light)
        .apply(&mut bar);
    let w = &bar.visuals.widgets;
    assert_eq!(w.hovered.bg_stroke, egui::Stroke::new(2.0, red));
    assert_eq!(w.active.bg_stroke, egui::Stroke::new(2.0, red));
    assert_eq!(w.open.bg_stroke, egui::Stroke::NONE, "no open line stated");

    // a title's text at rest is `menu_bar.item_label(NONE).color` where a rule states it, not
    // the menu item's label the cell holds
    let rest = patched(
        Preset::Adwaita,
        "[[widgets.menu_bar.rules]]\nitem_label.color = \"#ff0000\"\n",
    )?;
    let atlas = theme_atlas(&rest)?;
    let mut bar = egui::Style::default();
    atlas.menu_bar_modifier(egui::Theme::Light).apply(&mut bar);
    let mut cell = egui::Style::default();
    atlas
        .role_modifier(egui::Theme::Light, Role::Menu, RoleVariant::Normal)
        .apply(&mut cell);
    assert_eq!(bar.visuals.widgets.inactive.fg_stroke.color, red);
    assert_ne!(cell.visuals.widgets.inactive.fg_stroke.color, red);

    let atlas = preset_atlas(Preset::Adwaita)?;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut bar = egui::Style::default();
        atlas.menu_bar_modifier(theme).apply(&mut bar);
        let mut cell = egui::Style::default();
        atlas
            .role_modifier(theme, Role::Menu, RoleVariant::Normal)
            .apply(&mut cell);
        // the cell with egui's own menu bar's lines, none (`menu_style`)
        let w = &mut cell.visuals.widgets;
        for e in [&mut w.hovered, &mut w.active, &mut w.open] {
            e.bg_stroke = egui::Stroke::NONE;
        }
        // and the titles' padding adwaita states (GN-48), left and top
        let context = match theme {
            egui::Theme::Light => ThemeContext::light(),
            egui::Theme::Dark => ThemeContext::dark(),
        };
        let r = NtTheme::preset(Preset::Adwaita).resolve(&context);
        let [top, _, _, left] =
            crate::padding_of(&r.menu_bar.item(native_theme::WidgetState::NONE));
        let stated = left.zip(top).map(|(x, y)| egui::vec2(x, y));
        assert_eq!(Some(bar.spacing.button_padding), stated, "{theme:?}");
        cell.spacing.button_padding = bar.spacing.button_padding;
        assert_eq!(bar, cell, "{theme:?}");
    }
    Ok(())
}

/// The widgets of egui's own menu bar in `atlas`'s light base style.
fn own_titles(atlas: &ThemeAtlas) -> egui::style::Widgets {
    let mut own = egui::Style::clone(&atlas.scheme(egui::Theme::Light).base);
    egui::containers::menu::menu_style(&mut own);
    own.visuals.widgets
}

/// Where the Header set's text is unread (`OsColors::kde_header_unread`), a title's colour
/// kde-breeze then leaves unstated is egui's own, not the menu rows', for the theme states the
/// titles' other looks; a preset that states no look of a title keeps the menu rows' hover fill
/// under the pointer and open, as 0.8.2 drew it.
#[test]
fn a_title_takes_the_menu_rows_look_only_where_the_theme_states_none() -> TestResult {
    use native_theme::{Contrast, OsColors, SystemOverrides, WidgetState};
    let mut colors = OsColors::default();
    colors.kde_header_unread = [false, true];
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colors)];
    let theme = NtTheme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::from_toml(
            "[[widgets.menu.rules]]\nitem_label.color = \"#ff0000\"\n",
        )?)
        .with_system_overrides(system);
    let atlas = theme_atlas(&theme)?;
    let bar_of = |atlas: &ThemeAtlas| {
        let mut bar = egui::Style::default();
        atlas.menu_bar_modifier(egui::Theme::Light).apply(&mut bar);
        bar.visuals.widgets
    };
    let bar = bar_of(&atlas);
    let red = egui::Color32::from_rgb(0xff, 0, 0);
    let own = own_titles(&atlas).inactive.fg_stroke.color;
    assert_ne!(own, red, "or nothing is shown");
    assert_eq!(bar.inactive.fg_stroke.color, own);

    let mut lent = false;
    for &preset in Preset::ALL {
        let r = NtTheme::preset(preset).resolve(&ThemeContext::light());
        if crate::mapping::build::states_title_look(&r) {
            continue;
        }
        let Some(fill) = crate::state_fill_of(&r.menu.item(WidgetState::HOVER), "hover")? else {
            continue;
        };
        let bar = bar_of(&preset_atlas(preset)?);
        for e in [&bar.hovered, &bar.active, &bar.open] {
            assert_eq!(e.weak_bg_fill, fill, "{preset:?}");
        }
        lent = true;
    }
    assert!(lent, "a preset that states no look of a title");
    Ok(())
}

/// A theme that states the title's hover fill and no open fill draws a hovered and a pressed
/// title in the hover fill and an open one in egui's own open fill, not in the hover fill
/// (0.7.2's E3 copied it there) nor the menu rows': ios-13, which states no look of a title,
/// with a rule for the hovered title's fill alone.
#[test]
fn an_unstated_open_title_fill_is_eguis_own() -> TestResult {
    let theme = patched(
        Preset::Ios13,
        "[[widgets.menu_bar.rules]]\nstates = [\"hover\"]\nitem.fill = \"#f0a014\"\n",
    )?;
    let atlas = theme_atlas(&theme)?;
    let mut bar = egui::Style::default();
    atlas.menu_bar_modifier(egui::Theme::Light).apply(&mut bar);
    let mut cell = egui::Style::default();
    atlas
        .role_modifier(egui::Theme::Light, Role::Menu, RoleVariant::Normal)
        .apply(&mut cell);
    let hover = egui::Color32::from_rgb(0xf0, 0xa0, 0x14);
    let own = own_titles(&atlas).open.weak_bg_fill;
    assert_ne!(own, hover);
    assert_ne!(own, cell.visuals.widgets.open.weak_bg_fill);
    let w = &bar.visuals.widgets;
    for e in [&w.hovered, &w.active] {
        assert_eq!(e.weak_bg_fill, hover);
    }
    assert_eq!(w.open.weak_bg_fill, own);
    Ok(())
}

/// §4.5, §7.5: `carry_name_keys` hands the cell's `Arc` over unchanged when the style it
/// merges from holds no `Name` key the cell lacks, and copies only otherwise.
#[test]
fn carry_name_keys_copies_only_when_a_name_key_is_missing() -> TestResult {
    let atlas = preset_atlas(Preset::KdeBreeze)?;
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

/// Review AA, S3: the first install raises `Options::max_passes` to three from any fewer (1 to
/// 3) and keeps more (5); a value the application sets after the first install is never touched
/// again: not by installing the same atlas again, another atlas, or one after
/// `ThemeAtlas::clear`. N1: only an atlas whose theme states Qt's item view raises them.
#[test]
fn the_first_install_alone_raises_the_passes() -> TestResult {
    let passes = |n: usize| std::num::NonZeroUsize::new(n).ok_or("a count of passes");
    let breeze = preset_atlas(Preset::KdeBreeze)?;
    let adwaita = preset_atlas(Preset::Adwaita)?;
    for (own, want) in [(1, 3), (2, 3), (5, 5)] {
        let ctx = bare_context();
        let own = passes(own)?;
        ctx.options_mut(|o| o.max_passes = own);
        breeze.install(&ctx);
        assert_eq!(ctx.options(|o| o.max_passes), passes(want)?, "from {own}");
    }
    let ctx = bare_context();
    breeze.install(&ctx);
    assert_eq!(ctx.options(|o| o.max_passes), passes(3)?, "egui's own 2");
    let one = passes(1)?;
    ctx.options_mut(|o| o.max_passes = one);
    breeze.install(&ctx);
    assert_eq!(ctx.options(|o| o.max_passes), one, "the same atlas again");
    adwaita.install(&ctx);
    assert_eq!(ctx.options(|o| o.max_passes), one, "another atlas");
    ThemeAtlas::clear(&ctx);
    breeze.install(&ctx);
    assert_eq!(ctx.options(|o| o.max_passes), one, "after clear");
    // adwaita states no Qt item view (`list.interaction` `None`): its install leaves the
    // passes, and the first install of one that states it raises them
    let ctx = bare_context();
    ctx.options_mut(|o| o.max_passes = one);
    adwaita.install(&ctx);
    assert_eq!(ctx.options(|o| o.max_passes), one, "adwaita");
    breeze.install(&ctx);
    assert_eq!(
        ctx.options(|o| o.max_passes),
        passes(3)?,
        "kde-breeze after adwaita"
    );
    Ok(())
}

/// T14 (a), less its font-plan clause (`t14_a_an_install_whose_plan_found_no_face_restores_egui_s_chain`)
/// and its raster-icon clause (`install_leaves_no_stored_icon_texture_handle`).
#[test]
fn install_reaches_both_schemes_and_a_second_install_replaces_the_first() -> TestResult {
    let ctx = bare_context();
    let breeze = preset_atlas(Preset::KdeBreeze)?;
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
    let adwaita = preset_atlas(Preset::Adwaita)?;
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
    let atlas = preset_atlas(Preset::KdeBreeze)?;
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
    preset_atlas(Preset::Adwaita)?.install(&ctx);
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
    let [light, light_inactive, dark, dark_inactive] = schemes(&NtTheme::preset(Preset::KdeBreeze));
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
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
    let atlas = preset_atlas(Preset::KdeBreeze)?;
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
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    ThemeAtlas::clear(&ctx);
    check(&ctx);
    Ok(())
}

/// Nested scopes — the inner role inside, the outer role again after.
#[test]
fn a_nested_scope_takes_the_inner_role_and_gives_the_outer_back() -> TestResult {
    let ctx = bare_context();
    let atlas = preset_atlas(Preset::KdeBreeze)?;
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

/// An installed atlas and a probe registered after it, under reduced motion: a ring whose theme
/// fades it in (adwaita) is whole in the first pass it is drawn in.
fn ring_harness(
    preset: Preset,
) -> Result<(egui::Context, ThemeAtlas, LayerProbe), crate::Unmapped> {
    let ctx = bare_context();
    let theme = NtTheme::preset(preset);
    let still = |ctx: ThemeContext| {
        theme.resolve(&ctx.with_motion(native_theme::MotionPreference::Reduced))
    };
    let atlas = crate::to_theme(
        &still(ThemeContext::light()),
        &still(ThemeContext::light().with_window_active(false)),
        &still(ThemeContext::dark()),
        &still(ThemeContext::dark().with_window_active(false)),
    )?;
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

/// The line spacing of `role`'s `cell` that is not the body's: the slider's is none, its number's
/// line being a push button's, and a field's its own line less egui's row, where the theme
/// states one.
fn own_line_spacing(
    ctx: &egui::Context,
    t: &native_theme::ResolvedTheme,
    role: Role,
    cell: &egui::Style,
) -> Option<f32> {
    match role {
        Role::Slider => Some(0.0),
        Role::Input => {
            let text = t.input.text(native_theme::WidgetState::NONE);
            if !text.stated.contains(native_theme::TextStated::LINE_HEIGHT) {
                return None;
            }
            let font = cell.text_styles.get(&egui::TextStyle::Body)?;
            let row = ctx.fonts_mut(|f| f.row_height(font));
            Some(crate::convert::clamp_length(text.line_height - row))
        }
        _ => None,
    }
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
/// field of the input's scope a click focuses, as the field states it for every focus
/// (gnome-rows.md GN-32) where the theme's other rings follow a key alone.
#[test]
fn a_clicked_borderless_text_field_shows_the_focus_ring() -> TestResult {
    let (ctx, atlas, probe) = ring_harness(Preset::Adwaita)?;
    let theme = ctx.theme();
    assert_eq!(
        atlas.resolved_for(theme).and_then(|t| {
            crate::stroke_width_of(&t.input.field(native_theme::WidgetState::NONE))
        }),
        Some(0.0),
        "adwaita's field has no rest line"
    );
    let rings = atlas
        .scheme(theme)
        .part_rings(Role::Input, RoleVariant::Normal);
    let crate::plugin::PartRing::Own(Some(ring)) = rings.pointer else {
        return Err("adwaita's field states a ring".into());
    };
    let mut text = String::new();
    let mut show = |ui: &mut egui::Ui| {
        in_window(ui, |ui| {
            ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                ui.text_edit_singleline(&mut text)
            })
            .inner
        })
    };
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
        .resolved_for(theme)
        .and_then(|t| match t.focus_ring.stroke {
            native_theme::Stroke::Uniform { width, color, .. } => {
                Some((crate::to_color32(color), width, t.focus_ring.offset))
            }
            _ => None,
        });
    assert_eq!(
        stated,
        Some((ring.stroke.color, ring.stroke.width, ring.offset))
    );
    let ring = button_ring(&atlas, theme)?;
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
    assert_eq!(
        painted.corner_radius,
        ring.corners.map_or_else(
            || grown(base_radius, ring.offset),
            |c| crate::plugin::ring_corners(c, painted.rect)
        )
    );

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
        atlas.resolved_for(theme).map(|t| t.focus_ring.trigger),
        Some(Some(native_theme::FocusTrigger::KeyboardOnly)),
        "kde-breeze says keyboard only, or the test proves nothing"
    );
    let ring = atlas
        .focus_ring(theme)
        .ok_or("kde-breeze states a focus ring")?;
    assert!(ring.keyboard_only);
    Ok(ring.stroke)
}

/// The ring the plugin draws round a button in no scope at a focus by key: the button body's
/// own where it states one (kde-breeze's band, N4), else the scheme's.
fn button_ring(
    atlas: &ThemeAtlas,
    theme: egui::Theme,
) -> Result<crate::atlas::FocusRing, Box<dyn std::error::Error>> {
    use crate::plugin::PartRing;
    let ring = match atlas
        .scheme(theme)
        .part_rings(Role::Button, RoleVariant::Normal)
        .keyboard
    {
        PartRing::Own(ring) => ring,
        PartRing::Global => atlas.focus_ring(theme).copied(),
    };
    Ok(ring.ok_or("a ring round a focused button")?)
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
        atlas.resolved_for(theme).map(|t| t.focus_ring.trigger),
        Some(Some(native_theme::FocusTrigger::Always)),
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

/// The window made inactive and active again: under kde-breeze, which states `KeyboardOnly`,
/// the focus it gives back to the button Tab focused follows no key (kde-more.md K949, K1010);
/// under ios-13, which shows its ring at every focus, it keeps its answer (review AM's plugin S2).
#[test]
fn a_window_made_active_again_resets_the_key_focus_only_where_keyboard_only() -> TestResult {
    for (preset, kept) in [(Preset::KdeBreeze, false), (Preset::Ios13, true)] {
        let (ctx, atlas, _probe) = ring_harness(preset)?;
        let trigger = atlas
            .resolved_for(ctx.theme())
            .map(|t| t.focus_ring.trigger);
        let stated = trigger == Some(Some(native_theme::FocusTrigger::KeyboardOnly));
        assert_eq!(
            stated, !kept,
            "{preset:?} states the trigger the test reads"
        );
        let mut show = |ui: &mut egui::Ui| in_window(ui, |ui| ui.button("focus me"));
        let _ = pass_ui(&ctx, egui::RawInput::default(), &mut show);
        let button = pass_ui(&ctx, tab_press(), &mut show);
        assert!(button.has_focus(), "{preset:?}: Tab focuses the button");
        assert!(crate::focus_by_key(&ctx, button.id), "{preset:?}: by key");
        for focused in [false, true] {
            let input = egui::RawInput {
                focused,
                events: vec![egui::Event::WindowFocused(focused)],
                ..Default::default()
            };
            let _ = pass_ui(&ctx, input, &mut show);
        }
        let button = pass_ui(&ctx, egui::RawInput::default(), &mut show);
        assert!(button.has_focus(), "{preset:?}: the focus given back");
        assert_eq!(
            crate::focus_by_key(&ctx, button.id),
            kept,
            "{preset:?}: the answer after the window is active again"
        );
    }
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
    let offset = button_ring(&atlas, theme)?.offset;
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

/// Over every preset whose slider's ring states no corners of its own: the ring round egui's own
/// `Slider` in its scope has the base style's corners, and so has the one round the box of its
/// number, a push button's box, where the scope's style holds the rail's; that one is a text
/// field's, whatever the handle states.
#[test]
fn the_ring_round_eguis_slider_keeps_the_base_styles_corners() -> TestResult {
    let mut ringed = Vec::new();
    for &preset in Preset::ALL {
        let (ctx, atlas, probe) = ring_harness(preset)?;
        let scheme = atlas.scheme(ctx.theme());
        let ring_of = |role| match scheme.part_rings(role, RoleVariant::Normal).get(true) {
            crate::plugin::PartRing::Own(ring) => ring,
            crate::plugin::PartRing::Global => atlas.focus_ring(ctx.theme()).copied(),
        };
        let Some(ring) = ring_of(Role::Slider).filter(|ring| ring.corners.is_none()) else {
            continue;
        };
        let number = ring_of(Role::Input)
            .filter(|ring| ring.corners.is_none())
            .ok_or_else(|| format!("{preset:?}: a number without a ring to measure"))?;
        let corners = |style: &egui::Style| style.visuals.widgets.active.corner_radius;
        let base = corners(&scheme.base);
        let rail = corners(scheme.cell(Role::Slider, RoleVariant::Normal));
        let mut value = 1.0;
        let mut show = |ui: &mut egui::Ui| {
            in_window(ui, |ui| {
                ui.native_scope(Role::Slider, RoleVariant::Normal, |ui| {
                    ui.add(egui::Slider::new(&mut value, 0.0..=9.0))
                })
                .inner
            })
        };
        let first = pass_ui(&ctx, egui::RawInput::default(), &mut show);
        // the slider, then its number
        let radius = base;
        for ring in [ring, number] {
            watch(&probe, &[first.layer_id]);
            let _ = pass_ui(&ctx, tab_press(), &mut show);
            let rings = rings_on(&seen(&probe), first.layer_id, ring.stroke);
            let [shape] = rings.as_slice() else {
                return Err(format!("{preset:?}: {} rings", rings.len()).into());
            };
            let edge = shape.rect.expand(-ring.offset);
            let half = 0.5 * edge.size().min_elem();
            let pill = |c: u8| f32::from(c) + 0.01 >= half;
            let want = if pill(radius.nw) {
                egui::CornerRadius::same(u8::MAX)
            } else {
                grown(radius, ring.offset)
            };
            assert_eq!(shape.corner_radius, want, "{preset:?} {edge:?}");
            if base != rail {
                ringed.push(preset);
            }
        }
    }
    let count = ringed.iter().filter(|p| **p == Preset::Material3).count();
    assert_eq!(count, 2, "material-3: the slider and its number");
    Ok(())
}

/// T14 (b), second half, and the ring in nested scopes: the corners follow the innermost
/// scope, `native_set_style` on a window body, `native_set_style` on the root and a following
/// `reset_style`, and a registered shape. Each case is a fresh harness on `ios-13`, no part of
/// which states a ring of its own.
#[test]
fn the_ring_takes_the_innermost_scope_s_radius() -> TestResult {
    let picker = preset_atlas(Preset::Ios13)?;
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
        .ok_or("ios-13 states a focus ring")?
        .offset;
    let corner = |rings: &[RectShape]| rings.first().map(|r| r.corner_radius);

    // Inside a scope.
    let rings = ring_after_tab(Preset::Ios13, &mut |ui| {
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
    let rings = ring_after_tab(Preset::Ios13, &mut |ui| {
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
    let rings = ring_after_tab(Preset::Ios13, &mut |ui| {
        in_window(ui, |ui| {
            ui.native_set_style(role, RoleVariant::Normal);
            ui.button("b")
        })
    })?;
    assert_eq!(corner(&rings), Some(grown(radius, offset)));

    // The root `Ui`: its record never matches (`egui/src/ui.rs:171`), so the ring reads the
    // root's own style at the end of the pass.
    let rings = ring_after_tab(Preset::Ios13, &mut |ui| {
        ui.native_set_style(role, RoleVariant::Normal);
        ui.button("b")
    })?;
    assert_eq!(
        corner(&rings),
        Some(grown(radius, offset)),
        "a role left on the root"
    );
    let rings = ring_after_tab(Preset::Ios13, &mut |ui| {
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
    let rings = ring_after_tab(Preset::Ios13, &mut |ui| {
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

    // `Rect::NOTHING` is no ring.
    let rings = ring_after_tab(Preset::Ios13, &mut |ui| {
        let response = ui.button("b");
        let (nothing, radius) = (egui::Rect::NOTHING, egui::CornerRadius::ZERO);
        crate::register_focus_shape(ui.ctx(), response.id, nothing, radius);
        response
    })?;
    assert_eq!(rings.first().map(|r| r.rect), None);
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
    atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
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
    atlas_with_os_mode(Preset::KdeBreeze, Scheme::Dark)?.install(&ctx);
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
    atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
    ctx.set_theme(Theme::Dark);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Dark, vec![SystemTheme::Dark]),
        "Dark pinned over a Light OS mode: egui's own command passes through"
    );

    // An integration that reports the scheme: egui's own `SystemDefault` passes through.
    let ctx = bare_context();
    atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(Some(Theme::Dark))),
        (Theme::Dark, vec![SystemTheme::SystemDefault])
    );

    // No OS mode: egui's fallback (`egui/src/memory/mod.rs:331`) and egui's own command.
    let ctx = bare_context();
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    assert_eq!(
        pass_theme(&ctx, with_system_theme(None)),
        (Theme::Dark, vec![SystemTheme::SystemDefault])
    );

    // `Options::sync_window_theme` off: no pass carries a `SetTheme`.
    let ctx = bare_context();
    ctx.options_mut(|o| o.sync_window_theme = false);
    atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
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
    atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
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
/// (a builder atlas without `Builder::os_mode`) or `ThemeAtlas::clear` hands the window back
/// to egui's own `SystemDefault`, once, so the title bar follows the scheme egui draws in.
#[test]
fn an_atlas_without_an_os_mode_restores_egui_s_window_theme() -> TestResult {
    use egui::{SystemTheme, Theme};

    type Leave<'a> = &'a dyn Fn(&egui::Context);
    let plain = preset_atlas(Preset::KdeBreeze)?;
    let leave: [(&str, Leave<'_>); 2] = [
        ("a preset atlas", &|ctx| plain.install(ctx)),
        ("clear", &ThemeAtlas::clear),
    ];
    for (name, leave) in leave {
        let ctx = bare_context();
        atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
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
        atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
        assert_eq!(
            pass_theme(&ctx, with_system_theme(None)),
            (Theme::Light, vec![SystemTheme::Light]),
            "{name}: an atlas with an OS mode again tells the title bar again"
        );
    }

    // A pinned preference: egui's own command reached the window, and the plugin sends none.
    let ctx = bare_context();
    atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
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
    let atlas = atlas_with_os_mode(Preset::Adwaita, Scheme::Light)?;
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
    use native_theme::FontStyle;
    use native_theme::{
        FontStyle as NtSlant, Preset, ResolvedTheme, TextStyle as NtText, Theme, ThemeContext,
        WidgetState,
    };

    use super::{TestResult, own_line_spacing, pass, schemes};
    use crate::convert::clamp_length;
    use egui::epaint::text::{Tag, VariationCoords};

    use crate::font_definitions;
    use crate::fonts::{FontBytes, FontPlan};
    use crate::{Note, Role, RoleVariant, ThemeAtlas};

    /// A bundled preset on the 0.8.0 model resolved for the light scheme.
    fn light(preset: Preset) -> ResolvedTheme {
        Theme::preset(preset).resolve(&ThemeContext::light())
    }

    /// A 0.8.0 slant as the font plan takes it.
    fn slant(style: NtSlant) -> Result<FontStyle, &'static str> {
        match style {
            NtSlant::Normal => Ok(FontStyle::Normal),
            NtSlant::Italic => Ok(FontStyle::Italic),
            NtSlant::Oblique => Ok(FontStyle::Oblique),
            _ => Err("a slant the font plan has no face for"),
        }
    }

    /// `text`'s family, weight and slant set to these.
    fn set_face(text: &mut NtText, family: &str, weight: u16, style: NtSlant) {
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
    fn face_for(plan: FontPlan, text: &NtText, bytes: FontBytes) -> Result<FontPlan, &'static str> {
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
        let [t, t_inactive, dark, dark_inactive] = schemes(&Theme::preset(Preset::KdeBreeze));
        let (defs, notes) = font_definitions(&t, &FontPlan::new());
        assert_eq!(defs, FontDefinitions::default());
        assert!(notes.is_empty());

        let plan = face_for(
            plan_for(&t, hack())?,
            &t.typography.monospace,
            FontBytes::Static(hack()),
        )?;
        let (defs, _) = font_definitions(&t, &plan);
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

        let atlas = ThemeAtlas::builder(&t, &t_inactive, &dark, &dark_inactive)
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
        set_face(&mut t.typography.body, &family, 400, NtSlant::Normal);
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
            let (defs, notes) = font_definitions(&t, &plan);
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
        set_face(&mut t.typography.body, "Probe", 400, NtSlant::Normal);
        set_face(
            &mut t.typography.monospace,
            "Probe Mono",
            400,
            NtSlant::Normal,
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
        let (defs, notes) = font_definitions(&t, &plan);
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
            let (defs, _) = font_definitions(&t, &plan);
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
        let plan = crate::font_plan_from_system(&t);
        let substituted = |text: &NtText| -> Result<_, &'static str> {
            let style = slant(text.style)?;
            Ok(
                native_theme::fonts::substitute_family_cached(&text.family).and_then(
                    |substitute| native_theme::fonts::system_face(&substitute, text.weight, style),
                ),
            )
        };
        let sans_face = substituted(&t.typography.body)?;
        let mono_face = substituted(&t.typography.monospace)?;
        let (defs, notes) = font_definitions(&t, &plan);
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
        set_face(&mut t.typography.body, "Plan Sans", 700, NtSlant::Normal);
        set_face(
            &mut t.typography.monospace,
            "Plan Mono",
            400,
            NtSlant::Normal,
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
        let (defs, notes) = font_definitions(&t, &plan);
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
        let (defs, _) = font_definitions(&t, &plan);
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
                let [light, light_inactive, dark, dark_inactive] = schemes(&Theme::preset(preset));
                let builder = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive);
                let (atlas, defs) = if with_plan {
                    let plan = plan_for(&light, hack())?;
                    let (defs, _) = font_definitions(&light, &plan);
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
                    // the body's own line where stated (0.8.3, S §3.1), else the multiplier's
                    let body = &t.typography.body;
                    let want = if body.stated.contains(native_theme::TextStated::LINE_HEIGHT) {
                        body.line_height
                    } else {
                        t.typography.line_height_multiplier * size
                    };
                    let expected = clamp_length(want - row);
                    let cells = Role::all()
                        .iter()
                        .flat_map(|&role| RoleVariant::all().iter().map(move |&v| (role, v)));
                    assert_eq!(
                        scheme.base.spacing.extra_text_line_spacing, expected,
                        "{preset:?} {theme:?} plan={with_plan}"
                    );
                    for (role, variant) in cells {
                        let style = scheme.cell(role, variant);
                        let expected = own_line_spacing(&ctx, t, role, style).unwrap_or(expected);
                        assert_eq!(
                            style.spacing.extra_text_line_spacing, expected,
                            "{preset:?} {theme:?} {role:?} {variant:?} plan={with_plan}"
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
        let [t, t_inactive, dark, dark_inactive] = schemes(&Theme::preset(Preset::Adwaita));
        let builder = || ThemeAtlas::builder(&t, &t_inactive, &dark, &dark_inactive);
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

    /// E2's themes: kde-breeze's four, each laid over with `patch` (a TOML theme patch, empty
    /// for none).
    fn breeze_with(patch: &str) -> Result<[ResolvedTheme; 4], Box<dyn std::error::Error>> {
        let mut theme = Theme::preset(Preset::KdeBreeze);
        if !patch.is_empty() {
            theme = theme.with_patch(native_theme::ThemePatch::from_toml(patch)?);
        }
        Ok(schemes(&theme))
    }

    /// The patch that sets the menu items' family to `family`, all else the body's.
    fn menu_family(family: &str) -> String {
        format!("[[widgets.menu.rules]]\nstates = []\nitem_label.family = \"{family}\"\n")
    }

    /// E2's plan for `t`: Ubuntu Light for the body text, egui's `Hack` for the family "Hack",
    /// both at the body's weight and slant, on `base` where given.
    fn plan_with_hack(t: &ResolvedTheme) -> Result<FontPlan, &'static str> {
        let body = &t.typography.body;
        Ok(plan_for(t, epaint_default_fonts::UBUNTU_LIGHT)?.face(
            "Hack",
            body.weight,
            slant(body.style)?,
            FontBytes::Static(hack()),
        ))
    }

    /// The atlas of `themes` with `plan`, installed into a new `Context`, two passes run.
    fn installed(
        themes: &[ResolvedTheme; 4],
        plan: FontPlan,
    ) -> Result<(egui::Context, ThemeAtlas), Box<dyn std::error::Error>> {
        let [light, light_inactive, dark, dark_inactive] = themes;
        let atlas = ThemeAtlas::builder(light, light_inactive, dark, dark_inactive)
            .fonts(plan)
            .build()?;
        let ctx = egui::Context::default();
        atlas.install(&ctx);
        for _ in 0..2 {
            let _ = pass(&ctx, egui::RawInput::default(), |_| {});
        }
        Ok((ctx, atlas))
    }

    /// Whether `font` draws as `Hack`, egui's monospace face: an `i` as wide as a `W`, where
    /// Ubuntu Light's `i` is narrower. epaint's glyph names no face; the advances tell them apart.
    fn draws_as_hack(ctx: &egui::Context, font: &FontId) -> bool {
        ctx.fonts_mut(|f| {
            let (i, w) = (f.glyph_width(font, 'i'), f.glyph_width(font, 'W'));
            i > 0.0 && i == w
        })
    }

    /// The `Body` font of `role`'s `Normal` cell of the scheme `theme`.
    fn cell_body(
        atlas: &ThemeAtlas,
        theme: egui::Theme,
        role: Role,
    ) -> Result<FontId, &'static str> {
        atlas
            .scheme(theme)
            .cell(role, RoleVariant::Normal)
            .text_styles
            .get(&TextStyle::Body)
            .cloned()
            .ok_or("a Body slot")
    }

    /// T6 (f), E2:a menu whose items state another family than the body's is drawn in that family's
    /// face, in a `FontFamily::Name` the atlas made, where the body stays in its own.
    #[test]
    fn a_menu_font_of_another_family_is_the_face_the_galley_uses()
    -> Result<(), Box<dyn std::error::Error>> {
        let themes = breeze_with(&menu_family("Hack"))?;
        let (ctx, atlas) = installed(&themes, plan_with_hack(&themes[0])?)?;
        assert!(
            !atlas
                .notes()
                .iter()
                .any(|n| matches!(n, Note::FontFamilyUnavailable { .. })),
            "{:?}",
            atlas.notes()
        );
        let menu = cell_body(&atlas, egui::Theme::Light, Role::Menu)?;
        assert!(matches!(menu.family, FontFamily::Name(_)), "{menu:?}");
        let mut in_scope = None;
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            use crate::NativeThemeUiExt as _;
            ui.native_scope(Role::Menu, RoleVariant::Normal, |ui| {
                in_scope = Some(TextStyle::Body.resolve(ui.style()));
            });
        });
        let in_scope = in_scope.ok_or("the scope ran")?;
        assert_eq!(in_scope.family, menu.family);
        assert!(draws_as_hack(&ctx, &in_scope), "the menu's text is in Hack");
        let body = FontId::new(in_scope.size, FontFamily::Proportional);
        assert!(
            !draws_as_hack(&ctx, &body),
            "the body's text is in Ubuntu Light"
        );
        assert_eq!(
            atlas.font_family(&themes[0].menu.item_label(WidgetState::NONE)),
            menu.family
        );
        assert_eq!(
            atlas.font_family(&themes[0].typography.body),
            FontFamily::Proportional
        );
        Ok(())
    }

    /// An expander's title in the body's face stays in it under a theme whose button label has a
    /// face of its own, though the title is written in the same `TextStyle::Button` slot: without
    /// its chain it was lettered in the button's.
    #[test]
    fn an_expander_title_in_the_bodys_face_is_not_drawn_in_the_buttons()
    -> Result<(), Box<dyn std::error::Error>> {
        let patch = "[[widgets.button.rules]]\nstates = []\nlabel.family = \"Hack\"\n";
        let themes = breeze_with(patch)?;
        let (ctx, atlas) = installed(&themes, plan_with_hack(&themes[0])?)?;
        let scheme = atlas.scheme(egui::Theme::Light);
        let slot = |style: &egui::Style| style.text_styles.get(&TextStyle::Button).cloned();
        let button = slot(&scheme.base).ok_or("a Button slot")?;
        assert!(
            draws_as_hack(&ctx, &button),
            "the button's label: {button:?}"
        );
        let title = slot(scheme.cell(Role::Expander, RoleVariant::Normal)).ok_or("a title")?;
        assert_eq!(title.family, FontFamily::Proportional);
        assert!(!draws_as_hack(&ctx, &title), "the title: {title:?}");
        Ok(())
    }

    /// T6 (f), E2, backlog 5654:a dark theme whose body is of another family than the light one's is
    /// drawn in it.
    #[test]
    fn a_dark_variant_with_another_family_is_drawn_in_it() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut themes = breeze_with("")?;
        for t in &mut themes[2..] {
            t.typography.body.family = Arc::from("Hack");
        }
        let (ctx, atlas) = installed(&themes, plan_with_hack(&themes[0])?)?;
        ctx.set_theme(egui::Theme::Dark);
        let _ = pass(&ctx, egui::RawInput::default(), |_| {});
        let mut body = None;
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            body = Some(TextStyle::Body.resolve(ui.style()));
        });
        let body = body.ok_or("the pass ran")?;
        assert!(matches!(body.family, FontFamily::Name(_)), "{body:?}");
        assert!(draws_as_hack(&ctx, &body), "the dark body is in Hack");
        let light = atlas.scheme(egui::Theme::Light).base.text_styles[&TextStyle::Body].clone();
        assert_eq!(light.family, FontFamily::Proportional);
        assert!(!draws_as_hack(&ctx, &light));
        Ok(())
    }

    /// T6 (f), E2:an atlas that differs from the installed one only in the menu's family shows its
    /// own: the fonts it sets are equal, so nothing reloads, and its name is new.
    #[test]
    fn a_second_atlas_that_differs_only_in_the_menus_family_shows_it()
    -> Result<(), Box<dyn std::error::Error>> {
        let a = breeze_with(&menu_family("Hack"))?;
        let (ctx, first) = installed(&a, plan_with_hack(&a[0])?)?;
        let b = breeze_with(&menu_family("Plan Sans"))?;
        let body = &b[0].typography.body;
        let plan = plan_with_hack(&b[0])?.face(
            "Plan Sans",
            body.weight,
            slant(body.style)?,
            FontBytes::Static(epaint_default_fonts::UBUNTU_LIGHT),
        );
        let [light, light_inactive, dark, dark_inactive] = &b;
        let second = ThemeAtlas::builder(light, light_inactive, dark, dark_inactive)
            .fonts(plan)
            .build()?;
        assert_eq!(first.fonts(), second.fonts(), "the same definitions");
        second.install(&ctx);
        for _ in 0..2 {
            let _ = pass(&ctx, egui::RawInput::default(), |_| {});
        }
        let (was, now) = (
            cell_body(&first, egui::Theme::Light, Role::Menu)?,
            cell_body(&second, egui::Theme::Light, Role::Menu)?,
        );
        assert_ne!(was.family, now.family);
        assert!(
            draws_as_hack(&ctx, &was),
            "the first menu's name still draws"
        );
        assert!(
            !draws_as_hack(&ctx, &now),
            "the second menu is in its own face"
        );
        assert_eq!(crate::fonts::ThemeFonts::of(&ctx).names().len(), 2);
        Ok(())
    }

    /// E2: the monospace text style is drawn in egui's monospace chain, which the atlas builds
    /// from it, and the body in the proportional one, where no other text in the monospace face
    /// made the atlas name it (kde-breeze's monospace face is Hack, which the plan holds).
    #[test]
    fn the_monospace_text_is_in_the_monospace_family() -> Result<(), Box<dyn std::error::Error>> {
        let themes = breeze_with("")?;
        let (_, atlas) = installed(&themes, plan_with_hack(&themes[0])?)?;
        let typography = &themes[0].typography;
        assert_eq!(&*typography.monospace.family, "Hack");
        assert_eq!(
            atlas.font_family(&typography.monospace),
            FontFamily::Monospace
        );
        assert_eq!(
            atlas.font_family(&typography.body),
            FontFamily::Proportional
        );
        Ok(())
    }

    /// E2: after the application resets egui's memory, which holds the provider's map in its
    /// data, an install hands its names to the provider egui asks: the menu's family still
    /// draws in its own face.
    #[test]
    fn a_named_family_draws_after_a_memory_reset_and_an_install()
    -> Result<(), Box<dyn std::error::Error>> {
        let themes = breeze_with(&menu_family("Hack"))?;
        let (ctx, atlas) = installed(&themes, plan_with_hack(&themes[0])?)?;
        ctx.memory_mut(|m| *m = egui::Memory::default());
        atlas.install(&ctx);
        for _ in 0..2 {
            let _ = pass(&ctx, egui::RawInput::default(), |_| {});
        }
        let menu = cell_body(&atlas, egui::Theme::Light, Role::Menu)?;
        assert!(draws_as_hack(&ctx, &menu), "the menu's name");
        Ok(())
    }

    /// T6 (f), E2:fonts the application sets after the install leave the atlas's names drawing, and
    /// the application's own `Name` family too.
    #[test]
    fn the_applications_set_fonts_after_the_install_leaves_both()
    -> Result<(), Box<dyn std::error::Error>> {
        let themes = breeze_with(&menu_family("Hack"))?;
        let (ctx, atlas) = installed(&themes, plan_with_hack(&themes[0])?)?;
        let app = FontFamily::Name("app".into());
        let mut defs = FontDefinitions::default();
        defs.font_data.insert(
            "app-face".to_owned(),
            Arc::new(FontData::from_static(hack())),
        );
        defs.families
            .insert(app.clone(), vec!["app-face".to_owned()]);
        ctx.set_fonts(defs);
        let _ = pass(&ctx, egui::RawInput::default(), |_| {});
        let menu = cell_body(&atlas, egui::Theme::Light, Role::Menu)?;
        assert!(draws_as_hack(&ctx, &menu), "the menu's name");
        assert!(
            draws_as_hack(&ctx, &FontId::new(menu.size, app)),
            "the application's"
        );
        Ok(())
    }

    /// T6 (f), E2, M7-04:the text-size cap counts the faces of the named families: with the menu in
    /// the face whose largest glyph is the larger, the atlas's largest glyph is that face's.
    #[test]
    fn the_cap_follows_a_wide_glyph_of_the_menus_face() -> Result<(), Box<dyn std::error::Error>> {
        let only = |bytes: &'static [u8]| {
            let mut defs = FontDefinitions::empty();
            defs.font_data
                .insert("f".to_owned(), Arc::new(FontData::from_static(bytes)));
            crate::fonts::largest_glyph(&defs)
        };
        let (hack_glyph, ubuntu) = (
            only(hack()).ok_or("Hack's largest glyph")?,
            only(epaint_default_fonts::UBUNTU_LIGHT).ok_or("Ubuntu's largest glyph")?,
        );
        // the wider face for the menu, the other for the body
        let (menu_bytes, body_bytes) = if hack_glyph.width.em > ubuntu.width.em {
            (hack(), epaint_default_fonts::UBUNTU_LIGHT)
        } else {
            (epaint_default_fonts::UBUNTU_LIGHT, hack())
        };
        let (wide, narrow) = (only(menu_bytes), only(body_bytes));
        assert!(
            wide.zip(narrow)
                .is_some_and(|(w, n)| w.width.em > n.width.em),
            "the menu's face is the wider: {wide:?} {narrow:?}"
        );
        let build = |patch: &str| -> Result<ThemeAtlas, Box<dyn std::error::Error>> {
            let themes = breeze_with(patch)?;
            let body = &themes[0].typography.body;
            let plan = plan_for(&themes[0], body_bytes)?
                .face(
                    "Wide",
                    body.weight,
                    slant(body.style)?,
                    FontBytes::Static(menu_bytes),
                )
                .with_base(FontDefinitions::empty());
            let [light, light_inactive, dark, dark_inactive] = &themes;
            Ok(
                ThemeAtlas::builder(light, light_inactive, dark, dark_inactive)
                    .fonts(plan)
                    .build()?,
            )
        };
        let (with_menu, without) = (build(&menu_family("Wide"))?, build("")?);
        let width = |g: Option<crate::fonts::LargestGlyph>| g.map(|g| g.width);
        assert_eq!(width(without.largest_glyph()), width(narrow));
        assert_eq!(width(with_menu.largest_glyph()), width(wide));
        Ok(())
    }

    /// T6 (f), E2:a dark theme whose monospace text is of another family than the light one's is drawn
    /// in it, in the `Monospace` slot, where the light one keeps `FontFamily::Monospace`.
    #[test]
    fn a_dark_monospace_text_of_another_family_is_drawn_in_it() -> TestResult {
        let mut themes = breeze_with("")?;
        for t in &mut themes[2..] {
            t.typography.monospace.family = Arc::from("Plan Sans");
        }
        let mono = &themes[2].typography.monospace;
        let plan = plan_with_hack(&themes[0])?.face(
            "Plan Sans",
            mono.weight,
            slant(mono.style)?,
            FontBytes::Static(epaint_default_fonts::UBUNTU_LIGHT),
        );
        let (ctx, atlas) = installed(&themes, plan)?;
        let slot = |theme| atlas.scheme(theme).base.text_styles[&TextStyle::Monospace].clone();
        let (light, dark) = (slot(egui::Theme::Light), slot(egui::Theme::Dark));
        assert_eq!(light.family, FontFamily::Monospace);
        assert!(matches!(dark.family, FontFamily::Name(_)), "{dark:?}");
        assert!(
            !draws_as_hack(&ctx, &dark),
            "the dark monospace text is in Plan Sans"
        );
        Ok(())
    }

    /// T6 (f), E2:a role drawn in an italic face of its own needs no synthetic slant; where the plan
    /// has no italic face, the upright one the family is drawn in still needs it.
    #[test]
    fn a_role_drawn_in_an_italic_face_of_its_own_needs_no_synthetic_slant() -> TestResult {
        let themes =
            breeze_with("[[widgets.menu.rules]]\nstates = []\nitem_label.style = \"italic\"\n")?;
        let body = &themes[0].typography.body;
        assert_eq!(body.style, NtSlant::Normal, "the body is upright");
        assert!(crate::role_font_is_italic(&themes[0], Role::Menu));
        let italic = plan_for(&themes[0], epaint_default_fonts::UBUNTU_LIGHT)?.face(
            &body.family,
            body.weight,
            FontStyle::Italic,
            FontBytes::Static(hack()),
        );
        let (_, atlas) = installed(&themes, italic)?;
        let menu = cell_body(&atlas, egui::Theme::Light, Role::Menu)?;
        assert!(matches!(menu.family, FontFamily::Name(_)), "{menu:?}");
        assert!(!atlas.role_font_is_italic(egui::Theme::Light, Role::Menu));
        let upright = plan_for(&themes[0], epaint_default_fonts::UBUNTU_LIGHT)?;
        let (_, atlas) = installed(&themes, upright)?;
        assert!(atlas.role_font_is_italic(egui::Theme::Light, Role::Menu));
        Ok(())
    }

    /// T6 (f), E2: a theme with no text style in another family, weight or slant than its chain's
    /// face names nothing: the provider holds no name, and the fonts no `Name` family. kde-breeze
    /// does state texts at 700 (`menu.section_label` among them) over its 400 body; with the
    /// body's face alone in the plan, one without a `wght` axis, each selects the chain's own
    /// head, which would draw it the same, and `fonts::name_faces` keeps such a text in the chain
    /// (its weight noted) rather than naming it.
    #[test]
    fn an_installed_theme_without_other_families_registers_nothing_new() -> TestResult {
        let themes = breeze_with("")?;
        let plan = plan_for(&themes[0], epaint_default_fonts::UBUNTU_LIGHT)?;
        let (ctx, _) = installed(&themes, plan)?;
        assert!(crate::fonts::ThemeFonts::of(&ctx).names().is_empty());
        let families = ctx.fonts(|f| f.families());
        assert!(
            !families.iter().any(|f| matches!(f, FontFamily::Name(_))),
            "{families:?}"
        );
        Ok(())
    }
}

/// §13 T18 (b)–(f), (h) and T4 (c).
mod t18_accessors {
    use std::sync::Arc;

    use egui::FontId;
    use native_theme::{
        Color, Corners, Edges, FontStyle, InputRule, PartPatch, Preset, ResolvedTheme, Stroke,
        TextStated, Theme, ThemeContext, ThemePatch, WidgetState, WindowState,
    };

    use super::{TestResult, pass, schemes, theme_atlas};
    use crate::accessors::{Padded, input_margin_from, text_area_margin_from};
    use crate::to_color32;
    use crate::{NativeThemeUiExt, Note, Role, RoleVariant, TextRole, ThemeAtlas};

    type Res<T> = Result<T, Box<dyn std::error::Error>>;

    /// `preset` with each TOML patch of `patches` laid over it, in order.
    fn with_patches(preset: Preset, patches: &[String]) -> Res<Theme> {
        let mut theme = Theme::preset(preset);
        for patch in patches {
            theme = theme.with_patch(ThemePatch::from_toml(patch)?);
        }
        Ok(theme)
    }

    /// The TOML patch stating `prop = value` on the text `role`'s widget draws, spelled out
    /// here so the test does not read it through the accessor: the label, text or body at
    /// rest; `None` for the eight roles that draw the body text (`typography.body`, which no
    /// patch sets), for `Role::Window`, whose title no patch reaches (`ThemePatch` takes no
    /// `widgets.window` table), and for `Role::ComboBoxList`, whose text is `Role::ComboBox`'s.
    fn role_text_patch(role: Role, prop: &str, value: &str) -> Option<String> {
        let (widget, part, ruled) = match role {
            Role::Button => ("button", "label", true),
            Role::Input => ("input", "text", true),
            Role::Checkbox => ("checkbox", "label", true),
            Role::Radio => ("radio", "label", true),
            Role::Menu => ("menu", "item_label", true),
            Role::Tooltip => ("tooltip", "text", false),
            Role::Tab => ("tab", "label", true),
            Role::Sidebar => ("sidebar", "item_label", true),
            Role::Toolbar => ("toolbar", "button_label", true),
            Role::StatusBar => ("status_bar", "label", false),
            Role::Popover => ("popover", "text", false),
            Role::ComboBox => ("combo_box", "label", true),
            Role::SegmentedControl => ("segmented_control", "label", true),
            Role::Expander => ("expander", "header_label", true),
            Role::Link => ("link", "label", true),
            Role::List => ("list", "item_label", true),
            Role::ComboBoxList => return None,
            Role::Dialog => ("dialog", "body", false),
            Role::Window
            | Role::Scrollbar
            | Role::Slider
            | Role::ProgressBar
            | Role::Splitter
            | Role::Separator
            | Role::Switch
            | Role::Spinner
            | Role::Card => return None,
        };
        Some(if ruled {
            format!("[[widgets.{widget}.rules]]\n{part}.{prop} = {value}\n")
        } else {
            format!("[widgets.{widget}]\n{part}.{prop} = {value}\n")
        })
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

    /// T18 (a): `default_button` is the theme's default button where a rule states its fill
    /// (`button.body(DEFAULT).fill`), and `None` where none does, a stated label colour
    /// without a fill included.
    #[test]
    fn t18_a_default_button_is_the_themes_or_none() -> TestResult {
        let [light, ..] = schemes(&Theme::preset(Preset::KdeBreeze));
        let rgb = egui::Color32::from_rgb;
        // kde-breeze light's default button, as 0.7.2's `[light.button]` states it, at Breeze's
        // `PenWidth::Frame` 1.001 (kde-more.md K215, probe FP: a push button's frame)
        let frame = egui::Stroke::new(1.001, rgb(0x87, 0xc0, 0xdd));
        let highlight = egui::Stroke::new(1.001, rgb(0x3d, 0xae, 0xe9));
        // pressed, the plain button's pressed fill, kde-breeze's pressed rule coming after its
        // default one (audit m3)
        let pressed = crate::state_fill_of(&light.button.body(WidgetState::PRESSED), "pressed")?;
        let pressed_text = crate::state_text_color_of(
            &light
                .button
                .label(WidgetState::DEFAULT | WidgetState::PRESSED),
        );
        assert_eq!(
            crate::default_button(&light)?,
            Some(crate::DefaultButton {
                fill: rgb(0xd6, 0xec, 0xf8),
                text: rgb(0x23, 0x26, 0x29),
                stroke: frame,
                hover_stroke: highlight,
                focus_stroke: highlight,
                pressed_fill: pressed,
                pressed_text,
            })
        );
        let [adwaita, ..] = schemes(&Theme::preset(Preset::Adwaita));
        assert_eq!(crate::default_button(&adwaita)?, None);
        let text_only = "[[widgets.button.rules]]\nstates = [\"default\"]\n\
                         label.color = \"#010203\"\n";
        let [text_only, ..] = schemes(&with_patches(Preset::Adwaita, &[text_only.into()])?);
        assert_eq!(
            crate::text_color_of(&text_only.button.label(WidgetState::DEFAULT)),
            Some(rgb(1, 2, 3))
        );
        assert_eq!(crate::default_button(&text_only)?, None);
        Ok(())
    }

    /// T18 (a): `selection_inactive_background`, `selection_inactive_text_color`,
    /// `list_header_hover_background` and `list_header_active_background` return their
    /// leaves.
    #[test]
    fn t18_a_the_inactive_selection_and_header_accessors_are_their_leaves() -> TestResult {
        let rgb = egui::Color32::from_rgb;
        // kde-breeze's unfocused selection and pressed and hovered header section, as 0.7.2's
        // `[light.defaults]`, `[light.list]`, `[dark.defaults]`, `[dark.list]` state them;
        // adwaita's header sections as gnome-rows.md GN-92.5 has them, over the view
        for (preset, dark, inactive, inactive_text, [hovered, pressed]) in [
            (
                Preset::KdeBreeze,
                false,
                Some(rgb(0xc2, 0xe0, 0xf5)),
                Some(rgb(0x23, 0x26, 0x29)),
                [rgb(0xd6, 0xec, 0xf8); 2],
            ),
            (
                Preset::KdeBreeze,
                true,
                Some(rgb(0x1b, 0x41, 0x55)),
                Some(rgb(0xfc, 0xfc, 0xfc)),
                [rgb(0x2d, 0x46, 0x55); 2],
            ),
            (
                Preset::Adwaita,
                false,
                None,
                None,
                [rgb(0xe0, 0xe0, 0xe1), rgb(0xc2, 0xc2, 0xc3)],
            ),
            (
                Preset::Adwaita,
                true,
                None,
                None,
                [rgb(0x3f, 0x3f, 0x41), rgb(0x61, 0x61, 0x63)],
            ),
        ] {
            let ctx = if dark {
                ThemeContext::dark()
            } else {
                ThemeContext::light()
            };
            let t = Theme::preset(preset).resolve(&ctx);
            let at = format!("{preset:?} dark={dark}");
            let selection = &t.colors.selection;
            assert_eq!(
                crate::selection_inactive_background(&t).ok(),
                selection.unfocused_background.map(to_color32),
                "{at}"
            );
            assert_eq!(
                crate::selection_inactive_text_color(&t).ok(),
                selection.unfocused_foreground.map(to_color32),
                "{at}"
            );
            let section = |state| crate::state_fill_of(&t.list.header(state), "test");
            assert_eq!(
                crate::list_header_hover_background(&t)?,
                section(WidgetState::HOVER)?,
                "{at}"
            );
            assert_eq!(
                crate::list_header_active_background(&t)?,
                section(WidgetState::PRESSED)?,
                "{at}"
            );
            if let Some(want) = inactive {
                assert_eq!(crate::selection_inactive_background(&t)?, want, "{at}");
            }
            if let Some(want) = inactive_text {
                assert_eq!(crate::selection_inactive_text_color(&t)?, want, "{at}");
            }
            assert_eq!(
                crate::list_header_hover_background(&t)?,
                Some(hovered),
                "{at}"
            );
            assert_eq!(
                crate::list_header_active_background(&t)?,
                Some(pressed),
                "{at}"
            );
        }
        Ok(())
    }

    /// T18 (b), the multi-line field: `text_area_margin` is `text_area.field(NONE)`'s padding
    /// as `input_margin` is the input's, an unstated side `input_margin`'s, and
    /// `text_area_frame` strokes the field at its stroke width in its stroke colour at rest,
    /// rounded by its corner radius. A patch states all four sides of a padding, so the
    /// unstated side is given to the margin's own reader (`text_area_margin_from`, which
    /// `text_area_margin` reads through).
    #[test]
    fn t18_b_text_area_margin_and_frame_are_the_text_areas() -> TestResult {
        let colour = egui::Color32::from_rgb(1, 2, 3);
        let field = PartPatch::new()
            .stroke(Stroke::uniform(2.0, Color::from_hex("#010203")?))
            .corners(Corners::uniform(7.0))
            .padding(Edges::all(5.0));
        let theme = Theme::preset(Preset::Adwaita)
            .with_patch(ThemePatch::new().text_area(InputRule::new().field(field)));
        let [t, ..] = schemes(&theme);
        let m = crate::text_area_margin(&t)?;
        assert_eq!(
            (m.left, m.top, m.right, m.bottom),
            (7, 7, 7, 7),
            "5 + the 2px line"
        );
        let input = crate::input_margin(&t)?;
        let one_unstated = text_area_margin_from(
            input,
            &Padded {
                sides: [Some(5.0), None, Some(5.0), Some(5.0)],
                line_width: Some(2.0),
                edges: None,
            },
        );
        assert_eq!(
            (one_unstated.left, one_unstated.top, one_unstated.bottom),
            (7, 7, 7)
        );
        assert_eq!(
            one_unstated.right, input.right,
            "input_margin's where unstated"
        );

        let ctx = egui::Context::default();
        let atlas = theme_atlas(&theme)?;
        atlas.install(&ctx);
        let id = egui::Id::unique("t18b-area");
        let mut text = String::new();
        let mut frame = None;
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                let f = crate::text_area_frame(ui, id, &t).map(|(f, _)| f);
                if let Ok(f) = f {
                    ui.add(egui::TextEdit::multiline(&mut text).id(id).frame(f));
                }
                frame = Some(f);
            });
        });
        let frame = frame.ok_or("the pass ran")??;
        assert_eq!(frame.stroke, egui::Stroke::new(2.0, colour));
        assert_eq!(frame.corner_radius, egui::CornerRadius::same(7));
        Ok(())
    }

    /// T18 (b), the multi-line field's fill: `text_area.field`'s in the scope's state, not the
    /// text field's the scope holds (adwaita's text view is a view in white, its entry a grey
    /// over the window); a fill the application gave the scope stays.
    #[test]
    fn t18_b_text_area_frame_is_filled_as_the_text_area() -> TestResult {
        let disabled = "[[widgets.text_area.rules]]\nstates = [\"disabled\"]\n\
                        field.fill = \"#102030\"\n";
        let theme = with_patches(Preset::Adwaita, &[disabled.into()])?;
        let [t, ..] = schemes(&theme);
        let field = |state| crate::fill_of(&t.text_area.field(state), "text_area.field.fill");
        let (rest, off) = (field(WidgetState::NONE)?, field(WidgetState::DISABLED)?);
        let input = crate::fill_of(&t.input.field(WidgetState::NONE), "input.field.fill")?;
        assert!(rest != input && rest != off, "the premise");
        let given = egui::Color32::from_rgb(1, 2, 3);
        let ctx = egui::Context::default();
        theme_atlas(&theme)?.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        for (variant, app, want) in [
            (RoleVariant::Normal, None, rest),
            (RoleVariant::Disabled, None, off),
            (RoleVariant::Normal, Some(given), Some(given)),
        ] {
            let mut frame = None;
            let _ = pass(&ctx, egui::RawInput::default(), |ui| {
                ui.native_scope(Role::Input, variant, |ui| {
                    if app.is_some() {
                        ui.visuals_mut().text_edit_bg_color = app;
                    }
                    if variant == RoleVariant::Disabled {
                        ui.disable();
                    }
                    let id = egui::Id::unique("t18b-fill");
                    frame = Some(crate::text_area_frame(ui, id, &t).map(|(f, _)| f));
                });
            });
            let frame = frame.ok_or("the pass ran")??;
            assert_eq!(Some(frame.fill), want, "{variant:?}, {app:?}");
        }
        Ok(())
    }

    /// T18 (b), the multi-line field's line: in a `Role::Input` scope, which lays text at the
    /// single-line field's line, `text_area_line` sets `extra_text_line_spacing` to
    /// `text_area.text(NONE).line_height` less epaint's row of the scope's Body font, floored at
    /// 0, where the theme states that line, and to that font's size times
    /// `typography.line_height_multiplier` less the row where it states none (`Typography`'s
    /// documentation: a text whose source states no line takes the multiplier); each case on
    /// some preset.
    #[test]
    fn t18_b_text_area_line_is_the_text_areas() -> TestResult {
        let (mut stated, mut unstated) = (0, 0);
        for &preset in Preset::ALL {
            let theme = Theme::preset(preset);
            let [t, ..] = schemes(&theme);
            let line = t.text_area.text(WidgetState::NONE);
            let ctx = egui::Context::default();
            theme_atlas(&theme)?.install(&ctx);
            let mut got = None;
            let _ = pass(&ctx, egui::RawInput::default(), |ui| {
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    let font = egui::TextStyle::Body.resolve(ui.style());
                    let row = ui.ctx().fonts_mut(|f| f.row_height(&font));
                    let done = crate::text_area_line(ui, &t);
                    got = Some((font.size, row, done, ui.spacing().extra_text_line_spacing));
                });
            });
            let (size, row, done, spacing) = got.ok_or("the pass ran")?;
            done?;
            if line.stated.contains(TextStated::LINE_HEIGHT) {
                stated += 1;
                assert_eq!(
                    spacing,
                    (line.line_height - row).max(0.0),
                    "{preset:?}: line {}, row {row}",
                    line.line_height
                );
            } else {
                unstated += 1;
                let line = size * t.typography.line_height_multiplier;
                assert_eq!(
                    spacing,
                    (line - row).max(0.0),
                    "{preset:?}: the multiplier's line {line}, row {row}"
                );
            }
        }
        assert!(
            stated > 0 && unstated > 0,
            "stated {stated}, unstated {unstated}: the test proves nothing"
        );
        Ok(())
    }

    /// T18 (b): a stated side is the side plus the border's line width; `None` and `NaN` take
    /// the «input» cell's `spacing.button_padding` component as egui narrows it to a `Margin`,
    /// the padding egui's own `TextEdit` frame takes in that scope
    /// (`egui-0.37.0/src/theme/default_style.rs`, `StyleProvider<TextEditStyle>`). A patch
    /// states all four sides of a padding, finite, so the unstated and the `NaN` side are given
    /// to the margin's own reader (`input_margin_from`, which `input_margin` reads
    /// through) over ios-13's button, and the «input» cell those sides make is the one the
    /// atlas writes from them over ios-13's base style (`style::roles`, `input_role`: the
    /// sides `padding_with_line`d under the pair rule, `button_padding_outside`); ios-13's own
    /// input field states no padding, so there every side of `input_margin` is its
    /// built cell's.
    #[test]
    fn t18_b_input_margin_adds_the_line_width_to_stated_sides_only() -> TestResult {
        let field = PartPatch::new()
            .stroke(Stroke::uniform(1.5, Color::from_hex("#010203")?))
            .padding(Edges::new(3.0, 4.0, 5.0, 7.0));
        let theme = Theme::preset(Preset::Adwaita)
            .with_patch(ThemePatch::new().input(InputRule::new().field(field)));
        let [t, ..] = schemes(&theme);
        let m = crate::input_margin(&t)?;
        // 7 + 1.5 = 8.5, 3 + 1.5 = 4.5, 4 + 1.5 = 5.5 and 5 + 1.5 = 6.5, each rounded to a
        // whole point, half away from zero
        assert_eq!((m.left, m.top, m.right, m.bottom), (9, 5, 6, 7));

        let ios = Theme::preset(Preset::Ios13);
        let [t, ..] = schemes(&ios);
        assert_eq!(
            crate::padding_of(&t.input.field(WidgetState::NONE)),
            [None; 4],
            "ios-13 states no input padding"
        );
        let body = t.button.body(WidgetState::NONE);
        let button = Padded {
            sides: crate::padding_of(&body),
            line_width: crate::stroke_width_of(&body),
            edges: None,
        };
        let sides = [Some(3.0), None, Some(f32::NAN), Some(7.0)];
        let m = input_margin_from(
            &button,
            &Padded {
                sides,
                line_width: Some(1.5),
                edges: None,
            },
        );
        assert_eq!((m.left, m.top), (9, 5));
        let atlas = theme_atlas(&ios)?;
        let styles = atlas.scheme(egui::Theme::Light);
        let cell = egui::Margin::from(crate::convert::button_padding_outside(
            styles.base.spacing.button_padding,
            crate::convert::padding_with_line(sides, 1.5),
        ));
        assert_eq!((m.right, m.bottom), (cell.right, cell.bottom));
        let own = styles
            .cell(Role::Input, RoleVariant::Normal)
            .spacing
            .button_padding;
        assert_eq!(
            crate::accessors::in_field_height(crate::input_margin(&t)?, own.y),
            egui::Margin::from(own)
        );
        Ok(())
    }

    /// `t`'s body text (`typography.body`) stated in `style`.
    fn set_body_style(t: &mut ResolvedTheme, style: FontStyle) {
        t.typography.body.style = style;
        t.typography.body.stated |= TextStated::STYLE;
    }

    /// T18 (c): each role's weight is the weight of the text its widget draws — the label, text
    /// or body at rest of the sixteen with a text of their own, the window's title, and the
    /// body text (`typography.body`) for the other eight.
    #[test]
    fn t18_c_role_font_weight_reads_the_roles_own_font() -> TestResult {
        let mut patches = Vec::new();
        let mut expected = Vec::new();
        for (i, role) in Role::all().iter().enumerate() {
            let weight = 100 + u16::try_from(i)?;
            if *role == Role::ComboBoxList {
                // the list's rows draw the drop-down's text, `Role::ComboBox`'s (B3)
                let list = 100 + u16::try_from(Role::ComboBox.index())?;
                expected.push((*role, Some(list)));
            } else if let Some(patch) = role_text_patch(*role, "weight", &weight.to_string()) {
                patches.push(patch);
                expected.push((*role, Some(weight)));
            } else if reads_the_defaults_font(*role) {
                expected.push((*role, Some(900)));
            } else {
                expected.push((*role, None));
            }
        }
        // texts no role reads stay out of the way
        patches.push("[[widgets.list.rules]]\nheader_label.weight = 150\n".into());
        patches.push("[widgets.dialog]\ntitle.weight = 160\n".into());
        let [mut t, ..] = schemes(&with_patches(Preset::Adwaita, &patches)?);
        t.typography.body.weight = 900;
        t.typography.body.stated |= TextStated::WEIGHT;
        let title = t.window.title(WindowState::default());
        assert!(title.stated.contains(TextStated::WEIGHT), "adwaita's title");
        assert_ne!(title.weight, 900, "the title is not the body text");
        for (role, weight) in expected {
            let want = match weight {
                Some(w) => w,
                None => title.weight,
            };
            assert_eq!(crate::role_font_weight(&t, role)?, want, "{role:?}");
        }
        Ok(())
    }

    /// T18 (d): `true` exactly when the role's text is slanted and the body text is upright.
    /// The window's title is not slanted here: no patch reaches it.
    #[test]
    fn t18_d_role_font_is_italic_only_where_the_installed_face_is_upright() -> TestResult {
        let upright: Vec<String> = Role::all()
            .iter()
            .filter_map(|r| role_text_patch(*r, "style", "\"normal\""))
            .collect();
        for role in Role::all() {
            let [mut t, ..] = schemes(&with_patches(Preset::Adwaita, &upright)?);
            set_body_style(&mut t, FontStyle::Normal);
            assert!(
                !crate::role_font_is_italic(&t, *role),
                "{role:?}: every text upright"
            );
            for (slant, name) in [
                (FontStyle::Italic, "\"italic\""),
                (FontStyle::Oblique, "\"oblique\""),
            ] {
                let Some(patch) = role_text_patch(*role, "style", name) else {
                    if reads_the_defaults_font(*role) {
                        // the eight roles whose text is the body text slant the installed face
                        // itself
                        set_body_style(&mut t, slant);
                        assert!(!crate::role_font_is_italic(&t, *role), "{role:?} {slant:?}");
                        set_body_style(&mut t, FontStyle::Normal);
                    }
                    continue;
                };
                let mut patches = upright.clone();
                patches.push(patch);
                let [mut s, ..] = schemes(&with_patches(Preset::Adwaita, &patches)?);
                set_body_style(&mut s, FontStyle::Normal);
                assert!(crate::role_font_is_italic(&s, *role), "{role:?} {slant:?}");
                set_body_style(&mut s, FontStyle::Oblique);
                assert!(
                    !crate::role_font_is_italic(&s, *role),
                    "{role:?}: the body text slanted"
                );
            }
        }
        Ok(())
    }

    /// T18 (e): the text accessors return their leaves, as `Proportional` `FontId`s, at the
    /// text scale the theme was resolved for (`ThemeContext::with_text_scale`), which the theme
    /// applies as its platform does; an inactive window's title colour is read from the theme
    /// resolved for one.
    #[test]
    fn t18_e_the_text_accessors_return_their_leaves_scaled() -> TestResult {
        let theme = Theme::preset(Preset::Windows11);
        let base = theme.resolve(&ThemeContext::dark());
        for factor in [1.0_f32, 2.0] {
            let ctx = ThemeContext::dark().with_text_scale(factor);
            let t = theme.resolve(&ctx);
            let inactive = theme.resolve(&ctx.with_window_active(false));
            let ty = &t.typography;
            let title = t.window.title(WindowState::default());
            let header = t.list.header_label(WidgetState::NONE);
            if factor > 1.0 {
                assert!(ty.body.size_px > base.typography.body.size_px);
            }
            let roles = [
                (TextRole::Caption, ty.over_body(ty.caption.as_ref())),
                (TextRole::SectionHeading, ty.over_body(ty.headline.as_ref())),
                (TextRole::DialogTitle, ty.over_body(ty.title1.as_ref())),
                (TextRole::Display, ty.over_body(ty.display.as_ref())),
            ];
            for (role, entry) in roles {
                assert_eq!(
                    crate::text_role_font(&t, role),
                    FontId::proportional(entry.size_px),
                    "{role:?} at {factor}"
                );
                assert_eq!(
                    crate::text_role_line_height(&t, role),
                    entry.line_height,
                    "{role:?} at {factor}"
                );
                assert_eq!(crate::text_role_weight(&t, role), entry.weight, "{role:?}");
            }
            assert_eq!(
                crate::window_title_bar_font(&t)?,
                FontId::proportional(title.size_px)
            );
            let title_color =
                |r: &ResolvedTheme| to_color32(r.window.title(WindowState::default()).color);
            assert_eq!(crate::window_title_bar_text_color(&t)?, title_color(&base));
            assert_eq!(
                crate::window_title_bar_text_color(&inactive)?,
                title_color(&inactive)
            );
            assert_ne!(
                title_color(&inactive),
                title_color(&base),
                "windows-11 dims an inactive window's title"
            );
            assert_eq!(
                crate::list_header_font(&t)?,
                FontId::proportional(header.size_px)
            );
            assert_eq!(
                crate::dialog_button_order(&t).ok(),
                base.dialog.button_order
            );
            assert_eq!(crate::font_size(&t), ty.body.size_px);
            assert_eq!(crate::mono_font_size(&t), ty.monospace.size_px);
        }
        Ok(())
    }

    /// T18 (e): `tooltip_show_delay` is `timings.tooltip_show_ms` as a `Duration` and
    /// `list_header_height` is `list.header(NONE).min_size[1]`, each `None` where the theme
    /// states none; the values as the presets state them.
    #[test]
    fn t18_e_the_delay_and_header_height_accessors_return_their_leaves() {
        for (preset, delay, header) in [
            (Preset::KdeBreeze, Some(700_u64), None),
            (Preset::Adwaita, Some(500), Some(30.0_f32)),
            (Preset::Material3, Some(0), Some(56.0)),
            (Preset::MacosMonterey, Some(1500), Some(28.0)),
        ] {
            for t in schemes(&Theme::preset(preset)) {
                let at = format!("{preset:?} {:?}", t.scheme());
                assert_eq!(
                    crate::tooltip_show_delay(&t),
                    delay.map(std::time::Duration::from_millis),
                    "{at}"
                );
                assert_eq!(crate::list_header_height(&t), header, "{at}");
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

    /// T18 (f): the closure paints in `expander.arrow(NONE).color` in every state the header
    /// can be in and hands the `Ui` back the `Arc<Style>` it held.
    #[test]
    fn t18_f_expander_icon_paints_the_arrow_colour_and_restores_the_style() -> TestResult {
        let arrow = "[[widgets.expander.rules]]\narrow.color = \"#ff00ff\"\n";
        let [t, ..] = schemes(&with_patches(Preset::Adwaita, &[arrow.into()])?);
        let expected = egui::Color32::from_rgb(0xff, 0, 0xff); // a datum, not a theme value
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

        Ok(())
    }

    /// The closure paints in `expander.arrow`'s colour at the header's state: a colour stated
    /// for `HOVER` under the pointer and pressed, one for `DISABLED` in a disabled `Ui`; and
    /// under every preset the theme's own of each.
    #[test]
    fn the_expander_icon_follows_the_headers_state() -> TestResult {
        let rules = "[[widgets.expander.rules]]\narrow.color = \"#ff00ff\"\n\
                     [[widgets.expander.rules]]\nstates = [\"hover\"]\narrow.color = \"#00ff00\"\n\
                     [[widgets.expander.rules]]\nstates = [\"disabled\"]\narrow.color = \"#0000ff\"\n";
        let mut themes = vec![with_patches(Preset::Adwaita, &[rules.into()])?];
        themes.extend(Preset::ALL.iter().map(|&preset| Theme::preset(preset)));
        let mut moved = 0;
        for (n, theme) in themes.iter().enumerate() {
            for t in schemes(theme) {
                let colour = |state| crate::expander_arrow(&t.expander, state);
                let icon = crate::expander_icon(&t);
                let hover = WidgetState::HOVER;
                for (name, own, fills, _) in expander_states(&icon) {
                    let state = match name {
                        "inactive" => WidgetState::NONE,
                        "hovered" => hover,
                        _ => hover | WidgetState::PRESSED,
                    };
                    let want = colour(state).unwrap_or(own);
                    assert_eq!(fills, vec![want], "{n} {:?} {name}", t.scheme());
                }
                let ctx = egui::Context::default();
                let mut own = None;
                let out = pass(&ctx, egui::RawInput::default(), |ui| {
                    ui.disable();
                    let response =
                        ui.allocate_response(egui::vec2(16.0, 16.0), egui::Sense::click());
                    own = Some(ui.style().interact(&response).fg_stroke.color);
                    // egui's fade of the disabled `Ui` is not the arrow's colour
                    ui.set_opacity(1.0);
                    icon(ui, 1.0, &response);
                });
                let fill = out.shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Path(p) => Some(p.fill),
                    _ => None,
                });
                let off = colour(WidgetState::DISABLED);
                assert_eq!(fill, off.or(own), "{n} {:?} disabled", t.scheme());
                moved += usize::from(off != colour(WidgetState::NONE));
            }
        }
        assert!(moved > 2, "a preset states the disabled arrow's colour");
        Ok(())
    }

    /// One pass with a `TextEdit` of `id` inside the `Role::Input` scope, returning the frame
    /// `input_frame` computed before the field was added.
    fn input_pass(
        ctx: &egui::Context,
        t: &ResolvedTheme,
        id: egui::Id,
        text: &mut String,
    ) -> Res<egui::Frame> {
        let mut frame = None;
        let _ = pass(ctx, egui::RawInput::default(), |ui| {
            ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                let f = crate::input_frame(ui, id, t);
                if let Ok(f) = f {
                    ui.add(egui::TextEdit::singleline(text).id(id).frame(f));
                }
                frame = Some(f);
            });
        });
        Ok(frame.ok_or("the pass ran")??)
    }

    /// T18 (h): unfocused, the state's `bg_stroke`; focused, the stroke colour a rule states
    /// for `input.field(FOCUSED)` at the state's own width; a field focused before its first
    /// pass takes `widgets.active`; with no such rule (the first preset that states none), the
    /// resting stroke.
    #[test]
    fn t18_h_input_frame_follows_focus_and_the_state() -> TestResult {
        let focused_rule = "[[widgets.input.rules]]\nstates = [\"focused\"]\n\
                            field.stroke = { width = 1.0, color = \"#ff00ff\" }\n";
        let theme = with_patches(Preset::Adwaita, &[focused_rule.into()])?;
        let [t, ..] = schemes(&theme);
        let focus = egui::Color32::from_rgb(0xff, 0, 0xff); // a datum, not a theme value
        let ctx = egui::Context::default();
        let atlas = theme_atlas(&theme)?;
        atlas.install(&ctx);
        let cell = Arc::clone(
            atlas
                .scheme(ctx.theme())
                .cell(Role::Input, RoleVariant::Normal),
        );
        let id = egui::Id::unique("t18h-field");
        let mut text = String::new();

        let unfocused = input_pass(&ctx, &t, id, &mut text)?;
        assert_eq!(unfocused.stroke, cell.visuals.widgets.inactive.bg_stroke);
        assert_eq!(unfocused.fill, cell.visuals.text_edit_bg_color());
        assert_eq!(
            unfocused.corner_radius,
            cell.visuals.widgets.inactive.corner_radius
        );

        ctx.memory_mut(|m| m.request_focus(id));
        let focused = input_pass(&ctx, &t, id, &mut text)?;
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
        let first = input_pass(&ctx, &t, first_id, &mut first_text)?;
        assert_eq!(
            first.stroke,
            egui::Stroke::new(active.bg_stroke.width, focus)
        );
        assert_eq!(first.corner_radius, active.corner_radius);

        // no rule for the focused stroke: the resting stroke, focused or not
        let unruled = Preset::ALL
            .iter()
            .map(|&p| Theme::preset(p))
            .find(|theme| {
                let [t, ..] = schemes(theme);
                !t.input
                    .field(WidgetState::FOCUSED)
                    .from_state
                    .contains(native_theme::PartStated::STROKE)
            })
            .ok_or("a preset states no focused input stroke")?;
        let [t_none, ..] = schemes(&unruled);
        let atlas_none = theme_atlas(&unruled)?;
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
        let _ = input_pass(&ctx, &t_none, none_id, &mut none_text)?;
        ctx.memory_mut(|m| m.request_focus(none_id));
        let focused_none = input_pass(&ctx, &t_none, none_id, &mut none_text)?;
        assert_eq!(focused_none.stroke, resting);
        Ok(())
    }

    /// T18 (h), the fill: `input_frame` and `text_area_frame` fill a field as its part states for
    /// the state it is in, at rest, under the pointer, pressed, with the focus and disabled, light
    /// and dark: windows-11's focused field is white on light, its resting one see-through
    /// (windows.md D22), and its hovered one is a third fill. A fill the application gave the
    /// scope stays with the focus.
    #[test]
    fn t18_h_a_fields_frame_is_filled_as_its_state_states() -> TestResult {
        let theme = Theme::preset(Preset::Windows11);
        let atlas = theme_atlas(&theme)?;
        let at = egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(80.0, 30.0));
        let given = egui::Color32::from_rgb(1, 2, 3);
        for (scheme, context) in [
            (egui::Theme::Light, ThemeContext::light()),
            (egui::Theme::Dark, ThemeContext::dark()),
        ] {
            let t = theme.resolve(&context);
            for area in [false, true] {
                let part = |state| match area {
                    true => t.text_area.field(state),
                    false => t.input.field(state),
                };
                // the fill of the frame in `state`, which the passes before put the field in
                let filled = |state: WidgetState, app: Option<egui::Color32>| {
                    let ctx = egui::Context::default();
                    atlas.install(&ctx);
                    ctx.set_theme(scheme);
                    let id = egui::Id::unique("t18h-filled");
                    let mut frame = None;
                    for n in 0..4 {
                        let mut input = egui::RawInput::default();
                        if state.intersects(WidgetState::HOVER | WidgetState::PRESSED) {
                            input.events.push(egui::Event::PointerMoved(at.center()));
                        }
                        if state.contains(WidgetState::PRESSED) && n == 2 {
                            input.events.push(egui::Event::PointerButton {
                                pos: at.center(),
                                button: egui::PointerButton::Primary,
                                pressed: true,
                                modifiers: egui::Modifiers::default(),
                            });
                        }
                        if state.contains(WidgetState::FOCUSED) {
                            ctx.memory_mut(|m| m.request_focus(id));
                        }
                        let off = state.contains(WidgetState::DISABLED);
                        let variant = match off {
                            true => RoleVariant::Disabled,
                            false => RoleVariant::Normal,
                        };
                        let _ = pass(&ctx, input, |ui| {
                            ui.native_scope(Role::Input, variant, |ui| {
                                if off {
                                    ui.disable();
                                }
                                if app.is_some() {
                                    ui.visuals_mut().text_edit_bg_color = app;
                                }
                                frame = Some(match area {
                                    true => crate::text_area_frame(ui, id, &t).map(|(f, _)| f),
                                    false => crate::input_frame(ui, id, &t),
                                });
                                let _ = ui.interact(at, id, egui::Sense::click());
                            });
                        });
                    }
                    let frame = frame.ok_or("the pass ran")??;
                    Ok::<_, Box<dyn std::error::Error>>(frame.fill)
                };
                let stated = |state| crate::fill_of(&part(state), "test");
                let rest = stated(WidgetState::NONE)?;
                for state in [
                    WidgetState::NONE,
                    WidgetState::HOVER,
                    WidgetState::PRESSED,
                    WidgetState::FOCUSED,
                    WidgetState::DISABLED,
                ] {
                    let case = format!("{scheme:?}, a text area: {area}, {state:?}");
                    let want = stated(state)?;
                    assert!(state == WidgetState::NONE || want != rest, "{case}: proves");
                    assert_eq!(Some(filled(state, None)?), want, "{case}");
                }
                let own = filled(WidgetState::FOCUSED, Some(given))?;
                assert_eq!(own, given, "{scheme:?}, a text area: {area}");
            }
        }
        Ok(())
    }

    /// T18 (h), last clause: with the focused stroke colour a rule states equal to the cell's
    /// selection stroke colour, egui's own focused frame's, and a `1.0` stroke width — egui's
    /// selection-stroke width — the field paints exactly the shapes egui's own frame paints for
    /// the same `TextEdit` given `.margin(input_margin(t))`, raised as the cell raises its own.
    #[test]
    fn t18_h_with_egui_s_own_colours_the_frame_is_egui_s_frame() -> TestResult {
        let [rest, ..] = schemes(&Theme::preset(Preset::Adwaita));
        let rest_color = crate::stroke_color_of(&rest.input.field(WidgetState::NONE))
            .ok_or("adwaita's input stroke colour")?;
        let hex = |c: egui::Color32| {
            let [r, g, b, a] = c.to_srgba_unmultiplied();
            format!("\"#{r:02x}{g:02x}{b:02x}{a:02x}\"")
        };
        let width = format!(
            "[[widgets.input.rules]]\nfield.stroke = {{ width = 1.0, color = {} }}\n",
            hex(rest_color)
        );
        let selection = theme_atlas(&with_patches(
            Preset::Adwaita,
            std::slice::from_ref(&width),
        )?)?
        .scheme(egui::Theme::Light)
        .cell(Role::Input, RoleVariant::Normal)
        .visuals
        .selection
        .stroke
        .color;
        let focused = format!(
            "[[widgets.input.rules]]\nstates = [\"focused\"]\n\
             field.stroke = {{ width = 1.0, color = {} }}\n",
            hex(selection)
        );
        let theme = with_patches(Preset::Adwaita, &[width, focused])?;
        let [t, ..] = schemes(&theme);
        let atlas = theme_atlas(&theme)?;
        let cell = atlas
            .scheme(egui::Theme::Light)
            .cell(Role::Input, RoleVariant::Normal);
        let margin = crate::accessors::in_field_height(
            crate::input_margin(&t)?,
            cell.spacing.button_padding.y,
        );
        let id = egui::Id::unique("t18h-equal");
        let with_frame = egui::Context::default();
        let with_margin = egui::Context::default();
        for ctx in [&with_frame, &with_margin] {
            atlas.install(ctx);
            // the scheme `t` and the selection's colour are of
            ctx.set_theme(egui::Theme::Light);
        }
        let mut a = String::new();
        let mut b = String::new();
        let shapes_of = |ctx: &egui::Context, custom: bool, text: &mut String| {
            pass(ctx, egui::RawInput::default(), |ui| {
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    let edit = egui::TextEdit::singleline(text).id(id);
                    let edit = if custom {
                        match crate::input_frame(ui, id, &t) {
                            Ok(frame) => edit.frame(frame),
                            Err(_) => edit,
                        }
                    } else {
                        edit.margin(margin)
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
        Ok(())
    }

    /// T4 (c), with `0.0` and `-12.0` besides: a text size that is not a positive normal `f32`
    /// keeps egui's own size for its slot, is a `Note::ValueSanitised`, lays out without a
    /// panic, and every `FontId` accessor returns a positive normal size. The body text's size
    /// is set on each resolved theme; the button label's and the column header's come through
    /// a patch, which the core does not apply where the size is not finite (`ThemePatch`: "a
    /// value that is not finite is not applied"), so there the size stays the preset's own. The
    /// window's title is the preset's: no patch reaches it, so `window_title_bar_font`'s and
    /// `list_header_font`'s fallback is held on `text_size_or_stock` itself with all five
    /// values.
    #[test]
    fn t4_c_a_degenerate_text_size_is_sanitised_everywhere() -> TestResult {
        use native_theme::{ButtonRule, ListRule, TextPatch};
        let [own, ..] = schemes(&Theme::preset(Preset::KdeBreeze));
        let own_label = own.button.label(WidgetState::NONE).size_px;
        let own_header = own.list.header_label(WidgetState::NONE).size_px;
        let positive_normal = |size: f32| size.is_normal() && size > 0.0;
        assert!(positive_normal(own_label) && positive_normal(own_header));
        for hostile in [f32::NAN, f32::INFINITY, 1e-45_f32, 0.0, -12.0] {
            let theme = Theme::preset(Preset::KdeBreeze).with_patch(
                ThemePatch::new()
                    .button(ButtonRule::new().label(TextPatch::new().size_px(hostile)))
                    .list(ListRule::new().header_label(TextPatch::new().size_px(hostile))),
            );
            let mut schemes = schemes(&theme);
            for t in &mut schemes {
                t.typography.body.size_px = hostile;
            }
            let [t, t_inactive, dark, dark_inactive] = &schemes;
            let label = t.button.label(WidgetState::NONE).size_px;
            if hostile.is_finite() {
                assert_eq!(
                    label.to_bits(),
                    hostile.to_bits(),
                    "{hostile}: the patched label"
                );
            } else {
                assert_eq!(
                    label, own_label,
                    "{hostile}: the core keeps the label's own"
                );
            }
            let atlas = ThemeAtlas::builder(t, t_inactive, dark, dark_inactive).build()?;
            let mut paths = vec!["typography.body.size_px"];
            if hostile.is_finite() {
                paths.push("button.label(NONE).size_px");
            }
            for path in paths {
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
            // Every text a `FontId` accessor reads is made hostile too, on a copy the atlas
            // above never saw, so each accessor's own §8.5 fallback runs (the build's scope
            // stays T4 (c)'s).
            let mut u = t.clone();
            let ty = &mut u.typography;
            for style in [
                &mut ty.caption,
                &mut ty.headline,
                &mut ty.title1,
                &mut ty.display,
            ]
            .into_iter()
            .flatten()
            {
                style.size_px = hostile;
            }
            ty.monospace.size_px = hostile;
            for role in [
                TextRole::Caption,
                TextRole::SectionHeading,
                TextRole::DialogTitle,
                TextRole::Display,
            ] {
                assert!(
                    positive_normal(crate::text_role_font(&u, role).size),
                    "{hostile} {role:?}"
                );
            }
            assert!(
                positive_normal(crate::list_header_font(&u)?.size),
                "{hostile}"
            );
            // The window's title and a non-finite column header are not hostile in `u`, so
            // the §8.5 fallback their two accessors share is held directly, at their slots.
            for slot in [egui::TextStyle::Heading, egui::TextStyle::Body] {
                let stock = egui::style::default_text_styles()
                    .get(&slot)
                    .map(|id| id.size)
                    .ok_or("egui's stock styles hold every stock slot")?;
                assert_eq!(
                    crate::accessors::text_size_or_stock(hostile, &slot).to_bits(),
                    stock.to_bits(),
                    "{hostile} {slot:?}"
                );
            }
            assert!(positive_normal(crate::font_size(&u)), "{hostile}");
            assert!(positive_normal(crate::mono_font_size(&u)), "{hostile}");
        }
        Ok(())
    }
}

/// §13 T18 (g).
mod t18_constructors {
    use native_theme::{Preset, Theme};

    use super::{TestResult, schemes};
    use crate::ThemeAtlas;
    use crate::style_diff::atlas_diff;

    /// Every style of two atlases, compared field by field: both base styles, every cell in
    /// every variant, and every `Surface` frame. Not `==`: `Style`'s `PartialEq` compares
    /// `number_formatter` by `Arc::ptr_eq` (`egui/src/style.rs:57-62`), and each build starts
    /// from a fresh `Style::default()` (`:1435`), so two builds are never `==`.
    fn same_styles(a: &ThemeAtlas, b: &ThemeAtlas) -> bool {
        let changes = atlas_diff(a, b);
        assert!(changes.is_empty(), "the atlases differ at {changes:?}");
        true
    }

    /// T18 (g), last clause: `to_theme(light, light_inactive, dark, dark_inactive)` is
    /// `ThemeAtlas::builder` over the same four themes, built — with feature
    /// `system-fonts` given `font_plan_from_system(light)` — style for style, with
    /// `light`'s name, each scheme's theme and no OS colour mode.
    #[test]
    fn t18_g_to_theme_is_the_builder_over_one_variant() -> TestResult {
        let [light, light_inactive, dark, dark_inactive] =
            schemes(&Theme::preset(Preset::KdeBreeze));
        let atlas = crate::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
        let builder = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive);
        #[cfg(feature = "system-fonts")]
        let builder = builder.fonts(crate::font_plan_from_system(&light));
        let direct = builder.build()?;
        assert_eq!(atlas.name(), &*light.name);
        assert_eq!(atlas.resolved_for(egui::Theme::Light), Some(&light));
        assert_eq!(atlas.resolved_for(egui::Theme::Dark), Some(&dark));
        assert_eq!(atlas.os_mode(), None);
        assert_eq!(atlas.fonts(), direct.fonts());
        assert!(same_styles(&atlas, &direct));
        Ok(())
    }
}

/// T14 (a), the raster-icon clause: an `install` after `to_image_source` stored a raster
/// icon's `TextureHandle` leaves none in `ctx.data` (§10.3 step 5).
#[test]
fn install_leaves_no_stored_icon_texture_handle() -> TestResult {
    use crate::icons::{IconKey, IconRegistry, handles_key, texture_id, to_image_source, uri};
    let ctx = egui::Context::default();
    preset_atlas(Preset::Adwaita)?.install(&ctx);
    let icon = crate::icons::IconData::rgba(4, 4, vec![0; 64]).ok_or("a 4 x 4 image")?;
    let key = IconKey::name("raster", IconSet::Freedesktop);
    let before = ctx.tex_manager().read().num_allocated();
    let _ = to_image_source(&ctx, &key, &icon).ok_or("an image source")?;
    let handle_id = texture_id(&uri(&icon));
    assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(handle_id).is_some()));
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(handle_id).is_none()));
    assert!(ctx.data(|d| d.get_temp::<IconRegistry>(handles_key()).is_none()));
    assert_eq!(ctx.tex_manager().read().num_allocated(), before);
    Ok(())
}

/// M7-14: `clear` forgets the icons this crate cached with the atlas, so a raster icon's
/// stored `TextureHandle` goes and its texture is freed.
#[test]
fn clear_leaves_no_stored_icon_texture_handle() -> TestResult {
    use crate::icons::{IconKey, IconRegistry, handles_key, texture_id, to_image_source, uri};
    let ctx = egui::Context::default();
    preset_atlas(Preset::Adwaita)?.install(&ctx);
    let icon = crate::icons::IconData::rgba(4, 4, vec![0; 64]).ok_or("a 4 x 4 image")?;
    let key = IconKey::name("raster", IconSet::Freedesktop);
    let before = ctx.tex_manager().read().num_allocated();
    let _ = to_image_source(&ctx, &key, &icon).ok_or("an image source")?;
    let handle_id = texture_id(&uri(&icon));
    assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(handle_id).is_some()));
    ThemeAtlas::clear(&ctx);
    assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(handle_id).is_none()));
    assert!(ctx.data(|d| d.get_temp::<IconRegistry>(handles_key()).is_none()));
    assert_eq!(ctx.tex_manager().read().num_allocated(), before);
    Ok(())
}

// ---- T8: the documented limits (spec §13 T8; T8 (c) is `icons::tests`') -------------------

/// T8 (a) — §7.5, §14 item 30: `TextStyle::resolve` panics on a missing key in every build
/// (`egui/src/style.rs:112-120`), and each seam below replaces a whole style, so a seam that
/// forgot the merge would crash an application that names its own text styles.
#[test]
fn t8a_named_text_styles_survive_every_seam() -> TestResult {
    use egui::{FontId, TextStyle, Theme};
    let atlas = preset_atlas(Preset::KdeBreeze)?;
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
    Ok(())
}

/// T8 (b) — §14 item 2b: the handle a `Window` paints is the outer `Ui`'s, so a
/// `Role::Scrollbar` scope as the first statement inside the closure does not reach it. On
/// `kde-breeze` the scrollbar is no overlay (`scrollbar.overlay_mode` false), so egui paints
/// the bar at full opacity (`egui/src/containers/scroll_area.rs:1483-1485`, `:1495-1497`), and
/// only the corner radius can tell the base style from the cell (§6.8). kde-breeze's thumb is
/// rounded 4.5005 (kde-more.md K215, probe FP2), which egui's whole-point radius takes as the
/// base's 5, so the thumb is given corners of 2 here.
#[test]
fn t8b_a_window_scrollbar_keeps_the_base_radius() -> TestResult {
    use egui::Shape;
    let atlas = theme_atlas(&patched(
        Preset::KdeBreeze,
        "[[widgets.scrollbar.rules]]\nstates = []\nthumb.corners.radius = 2.0\n",
    )?)?;
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let t = atlas.resolved_for(scheme).ok_or("a 0.8.0 atlas")?;
        assert!(!t.scrollbar.overlay_mode, "{scheme:?}");
    }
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
    let thumb = base.visuals.widgets.inactive.bg_fill; // scrollbar.thumb(UNFOCUSED_VIEW).fill
    let home = "scrollbar.thumb(UNFOCUSED_VIEW).fill";
    assert_eq!(
        atlas.resolved_for(scheme).map(|t| crate::fill_of(
            &t.scrollbar.thumb(native_theme::WidgetState::UNFOCUSED_VIEW),
            home
        )),
        Some(Ok(Some(thumb)))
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
    Ok(())
}

/// §13 T13, T16 and T5 at a factor of 2.0 (spec §4.3, §6.6, §6.15).
mod t13_accessibility {
    use egui::{FontId, TextStyle};
    use native_theme::{MotionPreference, Preset, ResolvedTheme, Theme, ThemeContext, WidgetState};

    use super::{TestResult, own_line_spacing, pass};
    use crate::convert::clamp_length;
    use crate::fonts::{FontBytes, FontPlan};
    use crate::style_diff::{Change, Location, all_styles, atlas_diff, style_diff};
    use crate::{Note, Role, RoleVariant, ThemeAtlas};

    /// The text scale the scaled atlases are built at, T13's factor.
    const SCALE: f32 = 2.0;

    /// `theme` resolved for each scheme, for an active and an inactive window, each context
    /// the default one of its scheme and window state under `ctx`.
    fn schemes(theme: &Theme, ctx: impl Fn(ThemeContext) -> ThemeContext) -> [ResolvedTheme; 4] {
        [
            ThemeContext::light(),
            ThemeContext::light().with_window_active(false),
            ThemeContext::dark(),
            ThemeContext::dark().with_window_active(false),
        ]
        .map(|c| theme.resolve(&ctx(c)))
    }

    /// The atlas `ThemeAtlas::builder` builds from [`schemes`].
    fn atlas(
        theme: &Theme,
        ctx: impl Fn(ThemeContext) -> ThemeContext,
    ) -> Result<ThemeAtlas, crate::Unmapped> {
        let [light, light_inactive, dark, dark_inactive] = schemes(theme, ctx);
        ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive).build()
    }

    /// The context unchanged: the text at its theme's size, full motion.
    fn plain(ctx: ThemeContext) -> ThemeContext {
        ctx
    }

    /// The context with the text at [`SCALE`] and reduced motion.
    fn scaled(ctx: ThemeContext) -> ThemeContext {
        ctx.with_text_scale(SCALE)
            .with_motion(MotionPreference::Reduced)
    }

    fn scheme_of(loc: &Location) -> egui::Theme {
        match loc {
            Location::Base(t) | Location::Cell(t, _, _) | Location::Frame(t, _) => *t,
        }
    }

    /// T13 (a): every text size the atlas writes is scaled, and once. The core scales the
    /// theme's text sizes (`ThemeContext::text_scale`) by each platform's own rule — KDE rounds
    /// to whole pixels, iOS takes the nearest content size category — so the scaled atlas is not
    /// the unscaled one's image under the factor: every size it writes is larger than the
    /// unscaled atlas's, and the base style's five are exactly the scaled theme's own (`mapping::
    /// build::base_source`: `typography.caption`, `.body`, `.monospace`, `button.label(NONE)`,
    /// `typography.headline`, the last two over the body), so the connector scales nothing again.
    /// `all_styles` lists both atlases in one order: the base and the 27 × 3 cells per scheme.
    #[test]
    fn t13a_every_text_size_is_scaled() -> TestResult {
        for &preset in Preset::ALL {
            let theme = Theme::preset(preset);
            let unscaled = atlas(&theme, plain)?;
            let twice = atlas(&theme, scaled)?;
            for ((loc, a), (_, b)) in all_styles(&unscaled).into_iter().zip(all_styles(&twice)) {
                for (slot, font) in &a.text_styles {
                    let got = b
                        .text_styles
                        .get(slot)
                        .ok_or(format!("{preset:?} {loc:?}: {slot:?} missing"))?
                        .size;
                    assert!(
                        got > font.size,
                        "{preset:?} {loc:?} {slot:?}: {got} at the scale, {} at 1",
                        font.size
                    );
                }
                match (&a.override_font_id, &b.override_font_id) {
                    (Some(fa), Some(fb)) => {
                        assert!(fb.size > fa.size, "{preset:?} {loc:?} override_font_id")
                    }
                    (None, None) => {}
                    _ => {
                        return Err(format!(
                            "{preset:?} {loc:?}: scaling added or removed override_font_id"
                        )
                        .into());
                    }
                }
            }
            // And the theme's own sizes once, directly, in the base style (§8.5, §8.6).
            for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                let t = twice
                    .resolved_for(scheme)
                    .ok_or("an atlas of the 0.8.0 model")?;
                assert_eq!(t.context.text_scale, SCALE);
                let ty = &t.typography;
                let base = &twice.scheme(scheme).base.text_styles;
                for (slot, want) in [
                    (TextStyle::Small, ty.over_body(ty.caption.as_ref()).size_px),
                    (TextStyle::Body, ty.body.size_px),
                    (TextStyle::Monospace, ty.monospace.size_px),
                    (TextStyle::Button, t.button.label(WidgetState::NONE).size_px),
                    (
                        TextStyle::Heading,
                        ty.over_body(ty.headline.as_ref()).size_px,
                    ),
                ] {
                    assert_eq!(
                        base.get(&slot).map(|f| f.size),
                        Some(want),
                        "{preset:?} {scheme:?} {slot:?}"
                    );
                }
            }
        }
        Ok(())
    }

    /// Where a role's cell writes its text size: `override_font_id`, or one `text_styles` slot.
    #[derive(Clone, Debug)]
    enum SizeSink {
        Override,
        Slot(TextStyle),
    }

    /// The text sizes each role's cell writes, with the text it reads them from at rest
    /// (`mapping::build::cell_source`'s homes; `style::roles`' `override_font` and `slot_size`).
    fn cell_sizes(t: &ResolvedTheme, role: Role) -> Vec<(SizeSink, native_theme::TextStyle)> {
        use SizeSink::{Override, Slot};
        let none = WidgetState::NONE;
        match role {
            Role::Button => vec![(Override, t.button.label(none))],
            Role::Input => vec![(Slot(TextStyle::Body), t.input.text(none))],
            Role::Checkbox => vec![(Override, t.checkbox.label(none))],
            Role::Radio => vec![(Override, t.radio.label(none))],
            Role::Menu => vec![(Slot(TextStyle::Body), t.menu.item_label(none))],
            Role::Tooltip => vec![(Slot(TextStyle::Body), t.tooltip.text.clone())],
            Role::Popover => vec![(Slot(TextStyle::Body), t.popover.text.clone())],
            Role::Dialog => vec![
                (Slot(TextStyle::Body), t.dialog.body.clone()),
                (Slot(TextStyle::Heading), t.dialog.title.clone()),
            ],
            Role::Tab => vec![(Slot(TextStyle::Body), t.tab.label(none))],
            Role::Sidebar => vec![(Slot(TextStyle::Body), t.sidebar.item_label(none))],
            Role::Toolbar => vec![(Slot(TextStyle::Body), t.toolbar.button_label(none))],
            Role::StatusBar => vec![(Slot(TextStyle::Body), t.status_bar.label.clone())],
            Role::List => vec![(Slot(TextStyle::Body), t.list.item_label(none))],
            Role::ComboBox | Role::ComboBoxList => vec![(Override, t.combo_box.label(none))],
            Role::SegmentedControl => vec![(Override, t.segmented_control.label(none))],
            Role::Expander => vec![(Slot(TextStyle::Button), t.expander.header_label(none))],
            Role::Link => vec![(Override, t.link.label(none))],
            _ => Vec::new(),
        }
    }

    /// T13 (a), the cells: every text size a role's cell writes is the scaled theme's own at
    /// the home the cell reads ([`cell_sizes`]), so the cells scale it once, as the base style
    /// does; a size the theme leaves unstated keeps the base style's. Every slot and override
    /// of every cell, in every variant, both schemes, every bundled preset.
    #[test]
    fn t13a_every_cell_text_size_is_the_scaled_themes() -> TestResult {
        use native_theme::TextStated;
        for &preset in Preset::ALL {
            let twice = atlas(&Theme::preset(preset), scaled)?;
            for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                let t = twice
                    .resolved_for(scheme)
                    .ok_or("an atlas of the 0.8.0 model")?;
                assert_eq!(t.context.text_scale, SCALE);
                let styles = twice.scheme(scheme);
                let base = &styles.base;
                for &role in Role::all() {
                    let mut override_size = base.override_font_id.as_ref().map(|f| f.size);
                    let mut slots: Vec<(TextStyle, f32)> = base
                        .text_styles
                        .iter()
                        .map(|(slot, f)| (slot.clone(), f.size))
                        .collect();
                    for (sink, text) in cell_sizes(t, role) {
                        if !text.stated.contains(TextStated::SIZE_PX) {
                            continue;
                        }
                        match sink {
                            SizeSink::Override => override_size = Some(text.size_px),
                            SizeSink::Slot(slot) => {
                                for (s, size) in &mut slots {
                                    if *s == slot {
                                        *size = text.size_px;
                                    }
                                }
                            }
                        }
                    }
                    for &variant in RoleVariant::all() {
                        let cell = styles.cell(role, variant);
                        let at = format!("{preset:?} {scheme:?} {role:?} {variant:?}");
                        assert_eq!(
                            cell.override_font_id.as_ref().map(|f| f.size),
                            override_size,
                            "{at}: override_font_id"
                        );
                        for (slot, want) in &slots {
                            assert_eq!(
                                cell.text_styles.get(slot).map(|f| f.size),
                                Some(*want),
                                "{at}: {slot:?}"
                            );
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// T13 (b): `style_diff` between the two atlases reports the text sizes, `animation_time`,
    /// `scroll_animation`, the scroll areas' coasting and springing back and — where their values move — the two values that follow the Body row
    /// height, `spacing.extra_text_line_spacing` (§6.15) and the `Role::Slider` cells' `expansion`
    /// (§6.6), and the `Role::Menu`, `Role::List` and `Role::Expander` cells' vertical
    /// `button_padding`, which a stated row or header height narrows at a text scale of 1 or
    /// less and leaves the theme's above it (`style::roles::fit_row_padding`), the `Role::Tab`
    /// cells' vertical `button_padding` and `interact_size.y`, which kde-breeze states as the
    /// room round the label's text line in a tab max(30, F + 8) high and that height
    /// (kde-more.md K252; `style::roles::tab_height`), the `Role::Expander` cells'
    /// `interact_size.y`, which kde-breeze states as the title's line with its padding above and
    /// below, at least 20 (kde.md D24; kde-more.md K201), the `Role::Checkbox` and `Role::Radio`
    /// cells' `interact_size.y`, which kde-breeze states as the label's line with the container's
    /// padding above and below, at least 20 (kde-more.md K824; `style::roles::check_row`), the
    /// `Role::ComboBox` cells' `combo_height` and the `Role::ComboBoxList` cells'
    /// `interact_size.y`, which count a list's rows of Body text (`style::roles::list_row`), the
    /// `Role::Input` cells' vertical `button_padding`, at least half of what the text's line
    /// leaves of the field's least height, and their `interact_size.y`, at least a spaced line
    /// and that padding (`style::roles::field_height`), the `Role::Slider` cells' vertical
    /// `button_padding`, which gives the box of the slider's number the push button's least
    /// height round its text (`style::roles::slider`), the
    /// width of the lines under composed text, which is the field's text's underline
    /// (`style::base::compose_lines`), a tooltip's greatest width, which adwaita states in digits
    /// of its text, the caret's width, which adwaita counts from the line's height
    /// (gnome-rows.md GN-34), the `Role::Scrollbar` cells' `hover_highlight.delay`, the wait before
    /// windows-11's handle narrows (windows-rows.md W-55), which the scaled atlas's reduced motion
    /// takes away as it takes each duration, and nothing else — in the base styles, the 78 cells and the 11 surface frames (`atlas_diff`), none of
    /// whose fields may move: scaling never turns into a zoom of every length.
    #[test]
    fn t13b_scaling_moves_only_text_sizes_and_what_follows_them() -> TestResult {
        for &preset in Preset::ALL {
            let theme = Theme::preset(preset);
            let key = format!("{preset:?}");
            for Change { location, path } in
                atlas_diff(&atlas(&theme, plain)?, &atlas(&theme, scaled)?)
            {
                let is_slider = matches!(location, Location::Cell(_, Role::Slider, _));
                // a tab's padding above and below is what its height leaves of the text line
                // (kde-more.md K182, K252), so it follows the text's size where the theme says so
                let is_row = matches!(
                    location,
                    Location::Cell(_, Role::Menu | Role::List | Role::Expander | Role::Tab, _)
                );
                // the padding fills a least height the theme states round the text's own line
                let is_field = matches!(location, Location::Cell(_, Role::Input | Role::Slider, _));
                let is_frame = matches!(location, Location::Frame(..));
                let is_bar = matches!(location, Location::Cell(_, Role::Scrollbar, _));
                let is_list_rows = match location {
                    Location::Cell(_, Role::ComboBox, _) => path == "spacing.combo_height",
                    Location::Cell(_, Role::ComboBoxList, _) => path == "spacing.interact_size.y",
                    Location::Cell(
                        _,
                        Role::Tab | Role::Expander | Role::Checkbox | Role::Radio | Role::Input,
                        _,
                    ) => path == "spacing.interact_size.y",
                    _ => false,
                };
                let allowed = is_list_rows
                    || !is_frame
                        && ((path.starts_with("text_styles[") && path.ends_with(".size"))
                            || path == "override_font_id.size"
                            || path == "animation_time"
                            || path == "spacing.tooltip_width"
                            || path.starts_with("scroll_animation.")
                            || path == "spacing.scroll.kinetic.decay_time"
                            || path == "spacing.scroll.kinetic.rubber_band"
                            || path == "spacing.extra_text_line_spacing"
                            || path == "visuals.text_cursor.stroke.width"
                            || (path.starts_with("visuals.ime_composition.")
                                && path.ends_with("_underline_stroke.width"))
                            || (is_slider
                                && path.starts_with("visuals.widgets.")
                                && path.ends_with(".expansion"))
                            || (is_bar && path == "hover_highlight.delay")
                            || ((is_row || is_field) && path == "spacing.button_padding.y"));
                assert!(allowed, "{key} {location:?}: scaling moved `{path}`");
            }
        }
        Ok(())
    }

    /// T13 (c): with a motion other than `Full` (`ThemeContext::motion`, 0.7.2's
    /// `reduce_motion`), every style — role styles included, because `scroll_animation` is read
    /// from the `Ui`'s own style (`egui/src/ui.rs:1401`) — has `animation_time == 0.0` and
    /// `scroll_animation == ScrollAnimation::none()`; with full motion the first is
    /// `motion_tokens.fast`'s duration where stated, else egui's, and the second keeps egui's
    /// default (`egui/src/style.rs:1440`; `ScrollAnimation::default`).
    #[test]
    fn t13c_reduced_motion_stops_every_animation() -> TestResult {
        for &preset in Preset::ALL {
            let theme = Theme::preset(preset);
            for motion in [MotionPreference::Reduced, MotionPreference::None] {
                let still = atlas(&theme, |c| c.with_motion(motion))?;
                for (loc, s) in all_styles(&still) {
                    assert_eq!(s.animation_time, 0.0, "{preset:?} {motion:?} {loc:?}");
                    assert_eq!(
                        s.scroll_animation,
                        egui::style::ScrollAnimation::none(),
                        "{preset:?} {motion:?} {loc:?}"
                    );
                }
            }
            let full = atlas(&theme, plain)?;
            for (loc, s) in all_styles(&full) {
                let egui_own = scheme_of(&loc).default_style();
                let fast = full
                    .resolved_for(scheme_of(&loc))
                    .and_then(|r| r.motion_tokens.fast);
                assert_eq!(
                    s.animation_time,
                    fast.map_or(egui_own.animation_time, |t| t.duration_ms as f32 / 1000.0),
                    "{preset:?} {loc:?}"
                );
                assert_eq!(
                    s.scroll_animation, egui_own.scroll_animation,
                    "{preset:?} {loc:?}"
                );
            }
        }
        Ok(())
    }

    /// `theme` resolved in the light scheme with `ThemeContext::text_scale` set to `factor`
    /// as it is, past `with_text_scale`'s clamp.
    fn at_raw_scale(theme: &Theme, factor: f32) -> ResolvedTheme {
        let mut ctx = ThemeContext::light();
        ctx.text_scale = factor;
        theme.resolve(&ctx)
    }

    /// T13 (d): a degenerate factor is sanitised, now by the core (0.8.0 spec §3,
    /// `ThemeContext::text_scale`: clamped to `0.5..=4.0`, 1.0 where it is not finite): the
    /// theme is the one resolved at the sanitised scale, and the Body size egui gets is its
    /// body text's; a factor of 0 or below gives the smallest scale, which moves the size, and
    /// a factor that is not finite leaves it.
    #[test]
    fn t13d_a_degenerate_factor_is_sanitised_by_the_core() {
        let theme = Theme::preset(Preset::KdeBreeze);
        let at_one = theme.resolve(&ThemeContext::light());
        for (factor, sanitised) in [
            (0.0, 0.5),
            (-1.5, 0.5),
            (f32::NAN, 1.0),
            (f32::INFINITY, 1.0),
            (1.5, 1.5),
        ] {
            let want = theme.resolve(&ThemeContext::light().with_text_scale(sanitised));
            assert_eq!(want.context.text_scale, sanitised, "factor {factor}");
            let t = at_raw_scale(&theme, factor);
            assert_eq!(t, want, "factor {factor}");
            assert_eq!(
                crate::font_size(&t),
                want.typography.body.size_px,
                "factor {factor}"
            );
            assert_eq!(
                t.typography.body.size_px == at_one.typography.body.size_px,
                sanitised == 1.0,
                "factor {factor}"
            );
        }
    }

    /// T13 (d), the other end: a finite factor whose product overflows `f32` is clamped by the
    /// core to its largest text scale, 4.0 (0.8.0 spec §3, `ThemeContext::text_scale`), so the Body
    /// size is the theme's at that scale, finite, and no size is sanitised.
    #[test]
    fn t13d_an_overflowing_factor_is_clamped_to_the_largest_scale() -> TestResult {
        let theme = Theme::preset(Preset::KdeBreeze);
        let base = theme
            .resolve(&ThemeContext::light())
            .typography
            .body
            .size_px;
        assert!((base * f32::MAX).is_infinite());
        let largest = 4.0_f32;
        let want = theme.resolve(&ThemeContext::light().with_text_scale(largest));
        assert_eq!(at_raw_scale(&theme, f32::MAX), want);
        let atlas = atlas(&theme, |mut c| {
            c.text_scale = f32::MAX;
            c
        })?;
        assert!(
            !atlas.notes().contains(&Note::ValueSanitised {
                path: "typography.body.size_px"
            }),
            "{:?}",
            atlas.notes()
        );
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let t = atlas.resolved_for(scheme).ok_or("a 0.8.0 atlas")?;
            assert_eq!(t.context.text_scale, largest, "{scheme:?}");
            let body = atlas
                .scheme(scheme)
                .base
                .text_styles
                .get(&TextStyle::Body)
                .map(|f| f.size);
            assert_eq!(body, Some(t.typography.body.size_px), "{scheme:?}");
            assert!(body.is_some_and(f32::is_finite), "{scheme:?}");
            assert_eq!(Some(crate::font_size(t)), body, "{scheme:?}");
        }
        Ok(())
    }

    /// T16: the patch is applied last, to every style (§4.3). The first half proves "every" with a
    /// field the atlas never writes (§5.10) — the two builds differ there and nowhere else, which
    /// `style_diff` states (two builds' styles are never `==`: `number_formatter` compares by
    /// `Arc::ptr_eq`, `egui/src/style.rs:57-62`); the second proves "last" with one it does write.
    #[test]
    fn t16_the_patch_is_applied_last_to_every_style() -> TestResult {
        let colour = egui::Color32::from_rgb(1, 2, 3); // a datum, not a theme value
        for &preset in Preset::ALL {
            let [light, light_inactive, dark, dark_inactive] =
                schemes(&Theme::preset(preset), plain);
            let builder = || ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive);
            let unpatched = builder().build()?;
            let patched = builder()
                .style_patch(|s| s.explanation_tooltips = true)
                .build()?;
            let over = builder()
                .style_patch(move |s| s.visuals.hyperlink_color = colour)
                .build()?;
            for ((loc, a), (_, b)) in all_styles(&unpatched).into_iter().zip(all_styles(&patched)) {
                assert!(b.explanation_tooltips, "{preset:?} {loc:?}");
                assert_eq!(
                    style_diff(&a, &b),
                    vec!["explanation_tooltips".to_owned()],
                    "{preset:?} {loc:?}"
                );
            }
            for (loc, s) in all_styles(&over) {
                assert_eq!(
                    s.visuals.hyperlink_color, colour,
                    "the patch runs last: {preset:?} {loc:?}"
                );
            }
        }
        Ok(())
    }

    /// T5 at a text scale of [`SCALE`], with no plan and with a plan whose face is egui's
    /// bundled `Hack` (`epaint_default_fonts-0.37.0/src/lib.rs:20`): the line spacing of §6.15 and
    /// the slider `expansion` of §6.6, with the Body row height taken from egui itself
    /// (`epaint/src/text/fonts.rs:865-875`) on a `Context` given the definitions the atlas
    /// installs, at the Body size the atlas writes (the core's scaled `typography.body.size_px`).
    #[test]
    fn t5_line_spacing_and_slider_expansion_at_factor_two() -> TestResult {
        use native_theme::FontStyle as NtSlant;
        use native_theme::FontStyle;
        let hack = epaint_default_fonts::HACK_REGULAR;
        for &preset in Preset::ALL {
            let [light, light_inactive, dark, dark_inactive] =
                schemes(&Theme::preset(preset), |c| c.with_text_scale(SCALE));
            let key = format!("{preset:?}");
            for with_plan in [false, true] {
                let mut builder =
                    ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive);
                if with_plan {
                    let body = &light.typography.body;
                    let style = match body.style {
                        NtSlant::Normal => FontStyle::Normal,
                        NtSlant::Italic => FontStyle::Italic,
                        NtSlant::Oblique => FontStyle::Oblique,
                        _ => return Err("a slant the font plan has no face for".into()),
                    };
                    let plan = FontPlan::new().face(
                        &body.family,
                        body.weight,
                        style,
                        FontBytes::Static(hack),
                    );
                    builder = builder.fonts(plan);
                }
                let atlas = builder.build()?;
                // §6.15: the plan's definitions, else egui's default.
                let defs = atlas.fonts().cloned().unwrap_or_default();
                for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                    let t = atlas
                        .resolved_for(scheme)
                        .ok_or("an atlas of the 0.8.0 model")?;
                    let size = atlas
                        .scheme(scheme)
                        .base
                        .text_styles
                        .get(&TextStyle::Body)
                        .ok_or("a Body size")?
                        .size;
                    let ctx = egui::Context::default();
                    ctx.set_fonts(defs.clone());
                    let _ = pass(&ctx, egui::RawInput::default(), |_| {});
                    let row = ctx.fonts_mut(|f| f.row_height(&FontId::proportional(size))); // egui/src/context.rs:1114
                    let multiplier = t.typography.line_height_multiplier;
                    // the body's own line where stated (0.8.3, S §3.1), else the multiplier's
                    let body = &t.typography.body;
                    let stated = body.stated.contains(native_theme::TextStated::LINE_HEIGHT);
                    let want = if stated {
                        body.line_height
                    } else {
                        multiplier * size
                    };
                    let expected = if stated || multiplier.is_finite() {
                        clamp_length(want - row)
                    } else {
                        0.0
                    };
                    for (loc, s) in all_styles(&atlas)
                        .into_iter()
                        .filter(|(loc, _)| scheme_of(loc) == scheme)
                    {
                        let own = match loc {
                            Location::Cell(_, role, _) => own_line_spacing(&ctx, t, role, &s),
                            _ => None,
                        };
                        assert_eq!(
                            s.spacing.extra_text_line_spacing,
                            own.unwrap_or(expected),
                            "{key} plan={with_plan} {loc:?}"
                        );
                    }
                    // §6.6 in the Role::Slider cells, with the same row height.
                    for &variant in RoleVariant::all() {
                        let cell = atlas.scheme(scheme).cell(Role::Slider, variant);
                        let d = t.slider.thumb(WidgetState::NONE).min_size[0]
                            .ok_or("the preset states the slider thumb's diameter")?;
                        // less each state's own outline width (`style::derived`, `slider_geometry`)
                        let expansion = if d.is_finite() {
                            let thickness = row.max(cell.spacing.interact_size.y); // egui/src/widgets/slider.rs:957-959
                            ((clamp_length(d) - 0.8 * thickness) * 0.5).min(0.0)
                        } else {
                            0.0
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
                                expansion - entry.fg_stroke.width,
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

/// M7-04: kde-breeze on the 0.8.0 model with its body text (`typography.body.size_px`, set on
/// each resolved theme) and its button label (a rule's `label.size_px`) at 30000 px in both
/// schemes, which a patch accepts (it rejects only a negative size), built with no font plan.
fn huge_text_atlas() -> Result<ThemeAtlas, crate::Unmapped> {
    use native_theme::{ButtonRule, TextPatch};
    let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(
        ThemePatch::new().button(ButtonRule::new().label(TextPatch::new().size_px(30000.0))),
    );
    let mut schemes = schemes(&theme);
    for t in &mut schemes {
        t.typography.body.size_px = 30000.0;
    }
    let [light, light_inactive, dark, dark_inactive] = &schemes;
    ThemeAtlas::builder(light, light_inactive, dark, dark_inactive).build()
}

/// M7-04's gate: a pass drawing `"W"` at a stated 30000 px completes, and the Body size is
/// lowered to the cap before it. epaint skips a glyph larger than 1024 px
/// (`epaint-0.38.0/src/text/glyph_atlas.rs:392-394`), which a 30000 px `W` is, and asserts
/// that a glyph fits the font atlas's width (`epaint-0.38.0/src/texture_atlas.rs:226-231`).
#[test]
fn a_huge_stated_text_size_draws() -> TestResult {
    let atlas = huge_text_atlas()?;
    assert_eq!(
        atlas
            .resolved_for(egui::Theme::Light)
            .map(|t| t.typography.body.size_px),
        Some(30000.0)
    );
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
    Ok(())
}

/// M7-04: the role styles handed over by `native_scope`, `native_set_style` and
/// `role_modifier` are capped too — the button label's 30000 px (`override_font_id`, B3), and
/// the cell's `text_styles`.
#[test]
fn a_huge_stated_text_size_draws_in_a_role_scope() -> TestResult {
    use crate::NativeThemeUiExt as _;
    let atlas = huge_text_atlas()?;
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
    Ok(())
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
fn a_doubled_pixels_per_point_halves_the_cap() -> TestResult {
    let atlas = huge_text_atlas()?;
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
    Ok(())
}

/// Whether each glyph of `text` laid out at `size` points, in the pass in progress, has a place
/// in the font atlas: a glyph epaint skips has an empty `UvRect`
/// (`epaint-0.38.0/src/text/glyph_atlas.rs:392-394`).
fn glyphs_placed(ctx: &egui::Context, text: &str, size: f32) -> Vec<bool> {
    let galley = ctx.fonts_mut(|f| {
        f.layout_no_wrap(
            text.to_owned(),
            egui::FontId::proportional(size),
            egui::Color32::WHITE,
        )
    });
    galley
        .rows
        .iter()
        .flat_map(|placed| &placed.row.glyphs)
        .map(|glyph| !glyph.uv_rect.is_nothing())
        .collect()
}

/// E1 (the egui part of the 0.8.3 spec): with no font plan the cap is derived from egui's own
/// faces, whose `head` boxes the test reads from the table itself: at 1 and 2 pixels per
/// point it is `floor((1024 − 2 − (1/2 + 1/128) × u) / (pixels_per_point × e))`, `e` the
/// widest box in em of the size and `u` the same before `FontTweak::scale`, and the same of
/// the tallest box, the lower of the two. A `W` at the cap has its pixels in the font atlas;
/// at 2048 px per em, where it is wider than the 1024 px epaint draws, it has none, so the
/// check tells the two apart.
#[test]
fn text_at_the_cap_has_pixels_at_one_and_two_pixels_per_point() -> TestResult {
    use skrifa::raw::TableProvider as _;
    let defs = egui::FontDefinitions::default();
    let [mut wide, mut wide_unscaled, mut tall, mut tall_unscaled] = [0.0_f32; 4];
    for data in defs.font_data.values() {
        let head = skrifa::FontRef::from_index(data.bytes(), data.index)?.head()?;
        let upem = f32::from(head.units_per_em());
        let width = f32::from(head.x_max() - head.x_min()) / upem;
        let height = f32::from(head.y_max() - head.y_min()) / upem;
        wide = wide.max(width * data.tweak.scale);
        wide_unscaled = wide_unscaled.max(width);
        tall = tall.max(height * data.tweak.scale);
        tall_unscaled = tall_unscaled.max(height);
    }
    let cap_of = |ppp: f32, em: f32, unscaled: f32| {
        ((1024.0 - 2.0 - (0.5 + 1.0 / 128.0) * unscaled) / (ppp * em)).floor()
    };
    let atlas = huge_text_atlas()?;
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    for ppp in [1.0_f32, 2.0] {
        let want = cap_of(ppp, wide, wide_unscaled).min(cap_of(ppp, tall, tall_unscaled));
        let (mut cap, mut at_cap, mut past) = (None, Vec::new(), Vec::new());
        let _ = pass(&ctx, input_at(ppp), |ui| {
            cap = atlas.text_size_cap();
            if let Some(cap) = cap {
                at_cap = glyphs_placed(ui.ctx(), "W", cap);
                past = glyphs_placed(ui.ctx(), "W", 2048.0 / ppp);
            }
        });
        assert_eq!(cap, Some(want), "{ppp} pixels per point");
        assert_eq!(at_cap, vec![true], "at the cap, {ppp} pixels per point");
        assert_eq!(past, vec![false], "past 1024 px, {ppp} pixels per point");
    }
    Ok(())
}

/// M7-04: a zoom set in one pass takes effect inside the next pass's `begin_pass`
/// (`egui/src/context.rs:438-441`), after `input_hook`; the plugin's `on_begin_pass` derives
/// the cap again from the pass's own `pixels_per_point`, and that pass draws.
#[test]
fn a_zoom_change_is_capped_in_its_own_pass() -> TestResult {
    let atlas = huge_text_atlas()?;
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    let _ = pass(&ctx, input_at(1.0), |ui| {
        ui.label("W");
    });
    let one = atlas.text_size_cap().expect("derived at zoom 1");
    // At 8× the zoom-1 cap, a `W` (measured: 0.849 em in egui's Ubuntu-Light, whose `head`
    // box is 3.678 em wide) is wider than the 1024 px epaint draws
    // (`egui::epaint::text::MAX_GLYPH_SIZE`).
    ctx.set_zoom_factor(8.0);
    let _ = pass(&ctx, input_at(1.0), |ui| {
        ui.label("W");
    });
    let eight = atlas.text_size_cap().ok_or("derived at zoom 8")?;
    assert!(eight <= one / 8.0, "{one} -> {eight}");
    Ok(())
}

/// M7-04: an `install` inside a pass writes the new atlas's uncapped base styles; a `Window`
/// opened later in that pass builds its `Ui` from the `Context`'s style
/// (`egui/src/ui.rs:136`), so `install` lowers the sizes itself, from the pass's input.
#[test]
fn an_install_inside_a_pass_is_capped_in_that_pass() -> TestResult {
    let body = |c: &egui::Context| {
        c.style_of(egui::Theme::Light)
            .text_styles
            .get(&egui::TextStyle::Body)
            .unwrap()
            .size
    };
    // The first install inside a pass, the plugin not yet registered: from the last pass's
    // input.
    let atlas = huge_text_atlas()?;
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
    let other = huge_text_atlas()?;
    let mut capped = None;
    let _ = pass(&ctx, input_at(2.0), |ui| {
        other.install(ui.ctx());
        capped = Some(body(ui.ctx()));
        egui::Window::new("w").show(ui.ctx(), |ui| {
            ui.label("W");
        });
    });
    assert_eq!(capped, other.text_size_cap());
    assert!(other.text_size_cap().ok_or("derived at install")? < first);
    Ok(())
}

/// M7-04: an install before the first pass — eframe's creation closure — lowers nothing: the
/// input holds only egui's defaults then (`egui/src/input_state/mod.rs:348-349`), and a cap
/// from them would hold the sizes down on a wider GPU. The first pass's `input_hook` lowers
/// them, from the pass's own input.
#[test]
fn an_install_before_the_first_pass_leaves_the_sizes_alone() -> TestResult {
    let atlas = huge_text_atlas()?;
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
        style
            .text_styles
            .get(&egui::TextStyle::Body)
            .ok_or("a Body size")?
            .size,
        cap
    );
    Ok(())
}

/// M7-04: an immediate viewport runs its whole pass inside its parent's
/// (`egui/src/context.rs:4116-4160`); on a monitor of fewer pixels per point it derives a
/// larger cap, and the parent's role scopes after it in the same pass must use the parent's:
/// at 8× the parent's density a `W` (0.849 em in egui's Ubuntu-Light, measured) drawn at the
/// child's cap is wider than the 2048 px atlas.
#[test]
fn an_immediate_viewport_leaves_its_parent_the_parents_cap() -> TestResult {
    use crate::NativeThemeUiExt as _;
    let atlas = huge_text_atlas()?;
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
    let child = child.ok_or("derived at 0.25")?;
    assert!(child > parent, "{child} > {parent}");
    assert_eq!(after, Some(parent));
    Ok(())
}

/// docs/archive/todo_closed.md, *Closed items from M7 close (2026-10-16): items carried to M8,
/// M9a and the presets*, 'For M7's follow-up in M8: the egui plugin's per-viewport focus entry':
/// the focus entry of an immediate viewport egui has closed is let go with it, as egui drops its
/// own state of a closed viewport (`egui/src/context.rs:2756-2790`, `:2829-2835`), and so is the
/// clock of its text field's caret; the root's entry stays.
#[test]
fn a_closed_viewport_s_focus_entry_is_let_go() -> TestResult {
    use crate::NativeThemeUiExt as _;
    let ctx = bare_context();
    ctx.set_embed_viewports(false);
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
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
                        ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                            ui.text_edit_singleline(&mut String::from("words"))
                                .request_focus();
                        });
                    },
                );
            }
        });
    };
    let entries = |ctx: &egui::Context| ctx.data(|d| d.count::<crate::plugin::FocusEntry>());
    let clocks = |ctx: &egui::Context| ctx.data(|d| d.count::<crate::caret_typing::Clock>());
    // the caret has a clock from the pass on that begins with the field focused
    for _ in 0..3 {
        root(&ctx, true);
    }
    assert_eq!(entries(&ctx), 2, "the root's and the child's");
    assert_eq!(clocks(&ctx), 1, "the child's");
    root(&ctx, false);
    root(&ctx, false);
    assert_eq!(
        ctx.cumulative_pass_nr_for(child),
        0,
        "egui closed the child"
    );
    assert_eq!(entries(&ctx), 1, "the root's");
    assert_eq!(clocks(&ctx), 0);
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
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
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
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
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
    atlas_with_os_mode(Preset::KdeBreeze, Scheme::Light)?.install(&ctx);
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
fn a_pass_under_the_cap_writes_no_style() -> TestResult {
    let atlas = preset_atlas(Preset::KdeBreeze)?;
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    let _ = pass(&ctx, input_at(1.0), |_| {});
    let cap = atlas.text_size_cap().ok_or("derived")?;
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
    Ok(())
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

/// 0.8.3 (S §3.1, the text line): under kde-breeze a body text's line is its stated 18, so a
/// body label of three lines is 54 high at one pixel per point. egui adds one spacing in points
/// to the face's row, which epaint measures at each scale on its own whole physical pixels, and
/// the atlas knows no scale: measured 2026-12-16, three lines are 52.78 high at 1.25, 54 at 1.5
/// and 52.5 at 2 (the 0.8.3 spec's E20, trial O6), so only 1 is asserted. Without `system-fonts`
/// `to_theme` gives the atlas no faces, so no row to measure, and the lines stay egui's.
/// egui 0.38.1's `Label` lays a plain text out with no line height (`WidgetText::into_layout_job`;
/// only `into_galley_impl` and `TextEdit` add `extra_text_line_spacing`), so a label's line is
/// the face's own row: the stated line shows only where that row is it, as kde-breeze's Noto
/// Sans gives it, and the test checks only there, printing "skipped: the body face's own row"
/// elsewhere (CI's runner draws DejaVu Sans; docs/todo.md, the `[error 0.8.4]` entry on egui
/// labels' line height). `check_release.sh` fails on that line.
#[cfg(feature = "system-fonts")]
#[test]
fn a_kde_body_label_is_three_stated_lines_high() -> TestResult {
    let atlas = preset_atlas(Preset::KdeBreeze)?;
    let t = atlas
        .resolved_for(egui::Theme::Light)
        .cloned()
        .ok_or("no 0.8.0 theme")?;
    let line = t.typography.body.line_height;
    assert_eq!(line, 18.0, "kde-breeze's body line (K173)");
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let mut label = 0.0;
    let mut row = 0.0;
    for _ in 0..3 {
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            let font = egui::TextStyle::Body.resolve(ui.style());
            row = ui.fonts_mut(|f| f.row_height(&font));
            label = ui.label("one\ntwo\nthree").rect.height();
        });
    }
    // epaint lays a row on whole physical pixels, here one pixel per point.
    let laid = row.round();
    if (laid - line).abs() > 0.0 {
        println!(
            "skipped: the body face's own row is {row}, laid at {laid}, not the stated {line}, \
             and egui's Label lays its lines at the face's row"
        );
        return Ok(());
    }
    assert_eq!(label, 3.0 * line, "three body lines");
    Ok(())
}

/// A stated `menu.item(NONE).max_size[1]` and `list.row(NONE).min_size[1]` are the drawn height
/// of a `Button` row in their scope at a text scale of 1 or less, as gpui (`geometry::with_height_rule`'s fixed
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
fn a_stated_row_height_is_the_drawn_row_at_a_text_scale_of_one() -> TestResult {
    use native_theme::WidgetState;
    let mut faults = Vec::new();
    let mut checked = 0;
    for &preset in Preset::ALL {
        let name = format!("{preset:?}");
        let atlas = preset_atlas(preset)?;
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let Some(t) = atlas.resolved_for(scheme).cloned() else {
                faults.push(format!("{name} {scheme:?}: no 0.8.0 theme"));
                continue;
            };
            // `menu.row_height`'s home is `menu.item(NONE).max_size[1]`, `list.row_height`'s
            // `list.row(NONE).min_size[1]` (the table of homes,
            // native-theme/tests/next_homes.toml until the 0.8.0 cut)
            for (role, stated) in [
                (Role::Menu, t.menu.item(WidgetState::NONE).max_size[1]),
                (Role::List, t.list.row(WidgetState::NONE).min_size[1]),
            ] {
                let Some(stated) = stated else { continue };
                checked += 1;
                let (drawn, label) = drawn_row_height(&atlas, role, scheme);
                if label > stated {
                    eprintln!(
                        "{name} {scheme:?} {role:?}: the label alone is {label} of the stated \
                         {stated}; drawn {drawn}"
                    );
                    if (drawn - label.round()).abs() > 0.01 {
                        faults.push(format!(
                            "{name} {scheme:?} {role:?}: drawn {drawn}, its label {label}"
                        ));
                    }
                } else if (drawn - stated).abs() > 0.01 {
                    faults.push(format!(
                        "{name} {scheme:?} {role:?}: drawn {drawn}, stated {stated}"
                    ));
                }
            }
        }
    }
    assert!(checked > 0, "no bundled preset states a row height");
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// Above a text scale of 1 the menu cell's vertical padding is the theme's, unfitted (the
/// pair rule, `button_padding_outside`, over egui's `menu_style` padding, of
/// `menu.item(NONE)`'s padding outside its stroke), so a row grown to hold its scaled text
/// keeps the stated padding round it: macos-monterey's 3.
#[test]
fn above_a_text_scale_of_one_the_row_padding_is_the_themes() -> TestResult {
    use native_theme::WidgetState;
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|c| NtTheme::preset(Preset::MacosMonterey).resolve(&c.with_text_scale(1.5)));
    let atlas = crate::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
    let mut own = egui::Style::default();
    egui::containers::menu::menu_style(&mut own);
    let item = light.menu.item(WidgetState::NONE);
    let sides = crate::padding_of(&item);
    // a stroke the theme states none of adds no width, as `accessors::Padded` measures it
    let outside = match crate::stroke_width_of(&item) {
        Some(w) => crate::convert::padding_with_line(sides, w),
        None => crate::convert::padding_with_line(sides, 0.0),
    };
    let want = crate::convert::button_padding_outside(own.spacing.button_padding, outside).y;
    assert_eq!(want, 3.0, "macos-monterey's stated menu padding");
    let cell = atlas
        .scheme(egui::Theme::Light)
        .cell(Role::Menu, RoleVariant::Normal);
    assert_eq!(cell.spacing.button_padding.y, want);
    Ok(())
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

/// A stated `expander.header(NONE).min_size[1]` is the drawn height of egui's own `CollapsingHeader` in
/// the expander's scope at a text scale of 1 or less, by the rule every stated row height
/// takes (M9-150), as gpui draws its accordion header (`geometry::accordion_title`'s fixed
/// `h`): egui takes `interact_size.y` as the header's least height and grows it to its title
/// and vertical padding (`egui/src/containers/collapsing_header.rs:531-532`), so the cell's
/// vertical padding is narrowed to fit (`style::roles::fit_row_padding`). Every bundled preset
/// in both modes, and material-3 with its 48 px header lowered to 24, under its 10 px padding
/// above and below its title. Where the title alone is taller than the stated height the
/// padding has nothing left to give, and the header is the title's height.
#[test]
fn a_stated_header_height_is_the_drawn_header_at_a_text_scale_of_one() -> TestResult {
    use native_theme::WidgetState;
    let header = |t: &NtResolved| t.expander.header(WidgetState::NONE).min_size[1];
    let mut atlases = Vec::new();
    for &preset in Preset::ALL {
        let atlas = preset_atlas(preset)?;
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            atlases.push((format!("{preset:?}"), scheme, atlas.clone()));
        }
    }
    let [m3, ..] = schemes(&NtTheme::preset(Preset::Material3));
    assert_eq!(header(&m3), Some(48.0), "material-3's stated header");
    let low = NtTheme::preset(Preset::Material3).with_patch(ThemePatch::from_toml(
        "[[widgets.expander.rules]]\nheader.min_size = [\"none\", 24.0]\n",
    )?);
    let [low_light, ..] = schemes(&low);
    assert_eq!(header(&low_light), Some(24.0), "material-3 at 24");
    atlases.push((
        "material-3 at 24".to_string(),
        egui::Theme::Light,
        theme_atlas(&low)?,
    ));
    let mut faults = Vec::new();
    for (name, scheme, atlas) in &atlases {
        let Some(stated) = atlas.resolved_for(*scheme).and_then(header) else {
            faults.push(format!("{name} {scheme:?}: no stated header height"));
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
    Ok(())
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
/// `input_frame`, after the passes that load its fonts; drawn plain where `input_frame`
/// is `Unmapped`, which the caller checks first.
fn field_insets(
    atlas: &ThemeAtlas,
    t: &NtResolved,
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
                let edit = match crate::input_frame(ui, id, t) {
                    Ok(frame) if framed => edit.frame(frame),
                    _ => edit,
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
/// inside its border, drawn plain or with `input_frame`. With w = `input.field(NONE)`'s stroke
/// width (0 where it states no stroke), a side the theme states is w + that side's padding with
/// `input_frame`; drawn plain, an axis with both sides stated is w + their mean, the pair rule
/// (`convert::button_padding_outside`), so the two ways agree on every preset but windows-11,
/// whose sides differ. Where that padding leaves the text above the middle of the least height
/// (`interact_size.y`), both ways have the half, in whole points, of what the text leaves of it
/// above and below. Where the field's lines differ from side to side (macos-monterey's dark one),
/// which the caller paints, `input_frame` adds each side its own. On an unstated side the two ways
/// agree, and the cell's `button_padding` component is the base style's, or that half. The bottom is
/// asserted through the height: the larger of `interact_size.y` and the top, the text's row
/// and the expected bottom. Every expected value passes through egui's own rounding
/// (`Frame::apply_stroke_and_expansion_without_layout_shift`, `Frame::total_margin`,
/// `egui-0.37.0/src/containers/frame.rs`), as egui's `TextEdit` frame does
/// (`egui-0.37.0/src/theme/default_style.rs`, `StyleProvider<TextEditStyle>`), and the height
/// through the GUI rounding of the rect egui allocates.
#[test]
fn e6_a_resting_field_keeps_the_platform_padding_either_way() -> TestResult {
    use egui::emath::GuiRounding as _;
    use native_theme::WidgetState;
    const SIDES_DIFFER: &[Preset] = &[Preset::Windows11];
    let mut faults = Vec::new();
    let mut differ = Vec::new();
    for &preset in Preset::ALL {
        let atlas = preset_atlas(preset)?;
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let Some(t) = atlas.resolved_for(scheme) else {
                faults.push(format!("{preset:?} {scheme:?}: no 0.8.0 theme"));
                continue;
            };
            let field = t.input.field(WidgetState::NONE);
            if let Err(e) = crate::input_margin(t) {
                faults.push(format!("{preset:?} {scheme:?}: {e}"));
                continue;
            }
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
            let p = crate::padding_of(&field);
            let w = crate::stroke_width_of(&field);
            // each stated, finite side plus the stroke width, none where no stroke is stated
            let [top, right, bottom, left] = match w {
                Some(w) => crate::convert::padding_with_line(p, w),
                None => crate::convert::padding_with_line(p, 0.0),
            };
            let pair = |a: Option<f32>, b: Option<f32>| a.zip(b).map(|(a, b)| f32::midpoint(a, b));
            let base = styles.base.spacing.button_padding;
            let unstated = through_egui(egui::Margin::from(base));
            let one = |v: f32| through_egui(egui::Margin::from(v));
            let two = |v: egui::Vec2| through_egui(egui::Margin::from(v));
            let plain = field_insets(&atlas, t, scheme, false);
            let framed = field_insets(&atlas, t, scheme, true);
            let x = pair(left, right);
            let y = pair(top, bottom);
            // half of what the text leaves of the least height, and by how much it is more than
            // the padding
            let room = ((cell.spacing.interact_size.y - plain.row) / 2.0).floor();
            let raise = y.map(|v| (room - v).floor().max(0.0)).unwrap_or_default();
            // the accessor way: each stated side its own, with its own line where the lines
            // differ from side to side
            let own = if w.is_none() {
                crate::edge_strokes_of(&field).map(|line| line.unwrap_or_default().width)
            } else {
                [0.0; 4]
            };
            let accessor_want = [
                left.map(|v| one(v + own[3]).left),
                right.map(|v| one(v + own[1]).right),
                top.map(|v| one(v + own[0] + raise).top),
                bottom.map(|v| one(v + own[2] + raise).bottom),
            ];
            // the plain way: an axis with both sides stated takes their mean
            let y = y.map(|v| v.max(room));
            let plain_want = [
                x.map(|v| two(egui::vec2(v, 0.0)).left),
                x.map(|v| two(egui::vec2(v, 0.0)).right),
                y.map(|v| two(egui::vec2(0.0, v)).top),
                y.map(|v| two(egui::vec2(0.0, v)).bottom),
            ];
            let tag = format!("{preset:?} {scheme:?}");
            if left.is_some() != right.is_some() || top.is_some() != bottom.is_some() {
                faults.push(format!(
                    "{tag}: an axis states one side only: {p:?}, stroke width {w:?}"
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
                let unstated_bottom = unstated.bottom.max(one(room).bottom);
                let want_bottom = want[3].unwrap_or(unstated_bottom);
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
            if (top.is_none() || bottom.is_none())
                && cell.spacing.button_padding.y != base.y.max(room)
            {
                faults.push(format!(
                    "{tag}: the cell's button_padding.y {}, the base style's {}, the room {room}",
                    cell.spacing.button_padding.y, base.y
                ));
            }
            if accessor_want != plain_want && scheme == egui::Theme::Light {
                differ.push(preset);
            }
        }
    }
    assert_eq!(differ, SIDES_DIFFER, "the presets whose two ways differ");
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// E6: on every bundled preset in both modes, a side [`crate::input_margin`] or
/// [`crate::text_area_margin`] takes from no stated padding is the «input» cell's
/// `spacing.button_padding` component as egui's own `TextEdit` frame narrows it to a `Margin`
/// (`Margin::from(Vec2)`, `egui-0.37.0/src/theme/default_style.rs`,
/// `StyleProvider<TextEditStyle>`); an unstated `text_area` side is `input_margin`'s; and the
/// mean of a stated pair of `input_margin`'s sides is the cell's component, spec §5's pair rule
/// (`convert::button_padding_outside`), each narrowed to a whole point as egui narrows a margin
/// (`Margin::from(f32)`, `epaint-0.37.0/src/margin.rs`): windows-11's top and bottom, 6 / 7
/// with the stroke, leave their mean on a half point. Two cells differ from the accessor: where the theme's lines differ from side
/// to side (macos-monterey's dark field) the accessor has each side's own and the cell none; and
/// the cell's vertical padding is the larger where the theme's is less than half of what the text
/// leaves of the least height, by which [`crate::input_frame`] raises the accessor's.
#[test]
fn the_field_accessors_take_the_input_cell_s_padding_where_none_is_stated() -> TestResult {
    use native_theme::WidgetState;
    let mut faults = Vec::new();
    for &preset in Preset::ALL {
        let atlas = preset_atlas(preset)?;
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let Some(t) = atlas.resolved_for(scheme) else {
                faults.push(format!("{preset:?} {scheme:?}: no 0.8.0 theme"));
                continue;
            };
            let padding = atlas
                .scheme(scheme)
                .cell(Role::Input, RoleVariant::Normal)
                .spacing
                .button_padding;
            let cell = egui::Margin::from(padding);
            let field = t.input.field(WidgetState::NONE);
            let input = crate::input_margin(t)?;
            let framed = crate::accessors::in_field_height(input, padding.y);
            let area = crate::text_area_margin(t)?;
            // the mean of the two lines of an axis that the cell leaves out
            let lines = |a: usize, b: usize| match crate::stroke_width_of(&field) {
                Some(_) => 0.0,
                None => {
                    let sides = crate::edge_strokes_of(&field);
                    f32::midpoint(
                        sides[a].unwrap_or_default().width,
                        sides[b].unwrap_or_default().width,
                    )
                }
            };
            let stated = |v: Option<f32>| v.is_some_and(f32::is_finite);
            let [ip_top, ip_right, ip_bottom, ip_left] =
                crate::padding_of(&t.input.field(WidgetState::NONE));
            let [ap_top, ap_right, ap_bottom, ap_left] =
                crate::padding_of(&t.text_area.field(WidgetState::NONE));
            let tag = format!("{preset:?} {scheme:?}");
            type Side = fn(&egui::Margin) -> i8;
            let sides: [(&str, Option<f32>, Option<f32>, Side); 4] = [
                ("left", ip_left, ap_left, |m: &egui::Margin| m.left),
                ("right", ip_right, ap_right, |m: &egui::Margin| m.right),
                ("top", ip_top, ap_top, |m: &egui::Margin| m.top),
                ("bottom", ip_bottom, ap_bottom, |m: &egui::Margin| m.bottom),
            ];
            for (label, own, area_own, side) in sides {
                let (got, want) = (side(&framed), side(&cell));
                if !stated(own) && got != want {
                    faults.push(format!(
                        "{tag}: input_margin's unstated {label}, raised, {got}, the cell's {want}"
                    ));
                }
                let (area_got, area_want) = (side(&area), side(&input));
                if !stated(area_own) && area_got != area_want {
                    faults.push(format!(
                        "{tag}: text_area_margin's unstated {label} {area_got}, expected {area_want}"
                    ));
                }
            }
            let pairs = [
                (
                    "x",
                    ip_left,
                    ip_right,
                    input.leftf(),
                    input.rightf(),
                    egui::Margin::from(padding.x + lines(3, 1)).left,
                ),
                (
                    "y",
                    ip_top,
                    ip_bottom,
                    framed.topf(),
                    framed.bottomf(),
                    egui::Margin::from(padding.y + lines(0, 2)).top,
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
    Ok(())
}

/// egui's own `button_padding` stands in the base style on an axis exactly where the theme
/// states neither side of `button.body(NONE)`'s padding on it (`egui-0.37.0/src/style.rs:1568`;
/// a stated side moves the axis by the pair rule, `convert::button_padding_outside`), read from
/// the built styles of every bundled preset in both schemes against `egui::Style::default()`;
/// the presets give both kinds (ios-13 states none).
#[test]
fn egui_s_own_button_padding_stands_where_the_theme_states_none() -> TestResult {
    use native_theme::WidgetState;
    let own = egui::Style::default().spacing.button_padding;
    let (mut own_seen, mut stated_seen) = (false, false);
    for &preset in Preset::ALL {
        let atlas = preset_atlas(preset)?;
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let t = atlas.resolved_for(scheme).ok_or("a 0.8.0 atlas")?;
            let [top, right, bottom, left] = crate::padding_of(&t.button.body(WidgetState::NONE));
            let base = atlas.scheme(scheme).base.spacing.button_padding;
            let at = format!("{preset:?} {scheme:?}");
            let (x_unstated, y_unstated) = (
                left.is_none() && right.is_none(),
                top.is_none() && bottom.is_none(),
            );
            // a stated side can give egui's own value too (macos-monterey's 8)
            let body = t.button.body(WidgetState::NONE);
            let line = crate::stroke_width_of(&body).unwrap_or_default();
            let want = crate::convert::button_padding_outside(
                own,
                crate::convert::padding_with_line([top, right, bottom, left], line),
            );
            assert_eq!(base, want, "{at}");
            assert!(!x_unstated || base.x == own.x, "{at}: x");
            assert!(!y_unstated || base.y == own.y, "{at}: y");
            own_seen |= x_unstated && y_unstated;
            stated_seen |= !x_unstated && !y_unstated;
        }
    }
    assert!(own_seen && stated_seen, "the presets give both kinds");
    Ok(())
}

/// A «menu», «list» or «toolbar» cell's `interact_size.y` is egui's own
/// (`egui-0.37.0/src/style.rs:1570`) exactly where the theme leaves its row height unstated
/// there (`style::roles::row_height`): the menu's `menu.item(NONE).max_size[1]` and
/// `min_size[1]`, the list's `list.row(NONE).min_size[1]`, the toolbar's
/// `toolbar.bar(NONE).min_size[1]`; read from the built styles of every bundled preset in both
/// schemes against `egui::Style::default()`, the presets giving both kinds for each role.
#[test]
fn egui_s_own_row_height_stands_where_the_theme_states_none() -> TestResult {
    use native_theme::WidgetState;
    let own = egui::Style::default().spacing.interact_size.y;
    let mut seen = [(false, false); 3];
    for &preset in Preset::ALL {
        let atlas = preset_atlas(preset)?;
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let t = atlas.resolved_for(scheme).ok_or("a 0.8.0 atlas")?;
            let none = WidgetState::NONE;
            let item = t.menu.item(none);
            let unstated = [
                (
                    Role::Menu,
                    item.max_size[1].is_none() && item.min_size[1].is_none(),
                ),
                (Role::List, t.list.row(none).min_size[1].is_none()),
                (Role::Toolbar, t.toolbar.bar(none).min_size[1].is_none()),
            ];
            for ((role, unstated), seen) in unstated.into_iter().zip(&mut seen) {
                let drawn = atlas
                    .scheme(scheme)
                    .cell(role, RoleVariant::Normal)
                    .spacing
                    .interact_size
                    .y;
                assert_eq!(drawn == own, unstated, "{preset:?} {scheme:?} {role:?}");
                seen.0 |= unstated;
                seen.1 |= !unstated;
            }
        }
    }
    assert_eq!(seen, [(true, true); 3], "the presets give both kinds");
    Ok(())
}

/// The 0.8.0 kde-breeze with `patch` laid over it, its atlas installed with a probe after it.
fn patched_ring_harness(
    patch: native_theme::ThemePatch,
) -> Result<(egui::Context, ThemeAtlas, LayerProbe), Box<dyn std::error::Error>> {
    ring_harness_on(native_theme::Preset::KdeBreeze, patch)
}

/// [`patched_ring_harness`] on `preset`.
fn ring_harness_on(
    preset: native_theme::Preset,
    patch: native_theme::ThemePatch,
) -> Result<(egui::Context, ThemeAtlas, LayerProbe), Box<dyn std::error::Error>> {
    use native_theme::ThemeContext;
    let theme = native_theme::Theme::preset(preset).with_patch(patch);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let atlas = crate::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
    let ctx = bare_context();
    atlas.install(&ctx);
    let probe = LayerProbe::default();
    ctx.add_plugin(probe.clone());
    Ok((ctx, atlas, probe))
}

/// A ring of `width` in magenta at `offset`, of `kind`.
fn magenta_ring(
    kind: native_theme::FocusKind,
    width: f32,
    offset: f32,
) -> Option<Arc<native_theme::FocusIndicator>> {
    triggered_ring(kind, width, offset, None)
}

/// [`magenta_ring`] shown as `trigger` says.
fn triggered_ring(
    kind: native_theme::FocusKind,
    width: f32,
    offset: f32,
    trigger: Option<native_theme::FocusTrigger>,
) -> Option<Arc<native_theme::FocusIndicator>> {
    use native_theme::{Color, FocusIndicator, Stroke};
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
/// same geometry (the widget's rect grown by the ring's offset); a role whose part states none,
/// or one the ring cannot draw (the tab's line, K164), paints none; a role whose part states
/// nothing of a focus (the tool bar's button) keeps the global ring; a widget in no scope takes
/// the button body's ring, as it takes its look.
#[test]
fn a_parts_own_ring_is_drawn_in_place_of_the_global_one() -> Result<(), Box<dyn std::error::Error>>
{
    use crate::plugin::PartRing;
    use native_theme::{ButtonRule, CheckboxRule, FocusKind, PartPatch, ThemePatch, WidgetState};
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
        Some(Role::Toolbar),
        Some(Role::Checkbox),
        None,
    ] {
        let (ctx, atlas, probe) = patched_ring_harness(patch())?;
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
                // the tab's own focus is a line under its label (kde-more.md K164), which the
                // ring cannot draw: noted, and in place of the global ring
                assert_eq!(owns.len(), 0, "the tab's line is no ring");
                assert_eq!(globals.len(), 0, "the global ring");
            }
            Some(Role::Toolbar) => {
                assert_eq!(
                    owns.len(),
                    0,
                    "the tool bar's button states no ring of its own"
                );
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

/// K948: a field in a `Role::Input` scope whose `Ui` is passed to `ring_as_editable_combo_box`
/// is ringed with `combo_box.edit_focus` where the theme states it, in place of `input.field`'s
/// ring, which a field without the call keeps; where the theme states none, as adwaita, the
/// field's rings are the plain combo box's part's (`combo_box.field`'s focus).
#[test]
fn an_editable_combo_box_s_field_takes_the_edit_focus_ring()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::plugin::PartRing;
    use native_theme::{Color, ComboBoxPatch, FocusIndicator, FocusKind, Stroke, WidgetPatchMap};
    let patch = || {
        let ring = FocusIndicator::new(
            FocusKind::Ring,
            Stroke::uniform(3.0, Color::new(1.0, 0.0, 1.0, 1.0)),
            Stroke::None,
            1.0,
            None,
            None,
        );
        ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().combo_box(ComboBoxPatch::new().edit_focus(ring)))
    };
    for editable in [true, false] {
        let (ctx, atlas, probe) = patched_ring_harness(patch())?;
        let theme = ctx.theme();
        let PartRing::Own(Some(own)) = atlas.scheme(theme).edit_rings.keyboard else {
            return Err("the patched edit_focus gives no ring".into());
        };
        assert_eq!((own.stroke.width, own.offset), (3.0, 1.0));
        let mut text = String::from("text");
        let mut show = |ui: &mut egui::Ui| {
            in_window(ui, |ui| {
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    if editable {
                        crate::ring_as_editable_combo_box(ui);
                    }
                    ui.text_edit_singleline(&mut text)
                })
                .inner
            })
        };
        let first = pass_ui(&ctx, egui::RawInput::default(), &mut show);
        watch(&probe, &[first.layer_id]);
        let focused = pass_ui(&ctx, tab_press(), &mut show);
        assert!(focused.has_focus(), "Tab focuses the field");
        let owns = rings_on(&seen(&probe), first.layer_id, own.stroke);
        assert_eq!(
            owns.len(),
            usize::from(editable),
            "editable {editable}: the edit_focus ring"
        );
    }
    let atlas = preset_atlas(Preset::Windows11)?;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let scheme = atlas.scheme(theme);
        assert_eq!(
            scheme.edit_rings,
            scheme.part_rings(Role::ComboBox, RoleVariant::Normal),
            "{theme:?}: windows-11 states no combo_box.edit_focus"
        );
    }
    Ok(())
}

/// GN-92.28: under adwaita what is focused in an editable combo box's scope and is no text field,
/// its arrow, has `combo_box.edit_arrow_focus`'s ring after a key alone, round the shape
/// registered for it, and the field `combo_box.edit_focus`'s; kde-breeze states none for the
/// arrow.
#[test]
fn an_editable_combo_box_s_arrow_takes_the_edit_arrow_focus_ring()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::plugin::PartRing;
    let kde = preset_atlas(Preset::KdeBreeze)?;
    assert_eq!(kde.scheme(egui::Theme::Light).edit_arrow_rings, None);
    let (ctx, atlas, probe) = ring_harness(Preset::Adwaita)?;
    let own = atlas.scheme(ctx.theme()).edit_arrow_rings;
    let Some(PartRing::Own(Some(own))) = own.map(|rings| rings.keyboard) else {
        return Err("adwaita's edit_arrow_focus gives no ring".into());
    };
    assert!(own.keyboard_only, "GN-92.28: after a key alone");
    for by_key in [true, false] {
        let mut part = egui::Rect::NOTHING;
        let mut text = String::from("text");
        let mut show = |ui: &mut egui::Ui| {
            in_window(ui, |ui| {
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    crate::ring_as_editable_combo_box(ui);
                    let field = ui.text_edit_singleline(&mut text);
                    part = field.rect.with_min_x(field.rect.right() - 36.0);
                    let id = field.id.with("arrow");
                    let arrow = ui.interact(part, id, egui::Sense::click());
                    let square = egui::CornerRadius::ZERO;
                    crate::register_focus_shape(ui.ctx(), id, part, square);
                    arrow
                })
                .inner
            })
        };
        let first = pass_ui(&ctx, egui::RawInput::default(), &mut show);
        watch(&probe, &[first.layer_id]);
        let input = if by_key {
            tab_press()
        } else {
            primary(first.rect.center(), true)
        };
        let _ = pass_ui(&ctx, input, &mut show);
        ctx.memory_mut(|m| m.request_focus(first.id));
        let _ = pass_ui(&ctx, egui::RawInput::default(), &mut show);
        let rings = rings_on(&seen(&probe), first.layer_id, own.stroke);
        let round: Vec<egui::Rect> = rings.iter().map(|ring| ring.rect).collect();
        let stated = if by_key {
            vec![part.expand(own.offset)]
        } else {
            vec![]
        };
        assert_eq!(round, stated, "by a key: {by_key}");
    }
    Ok(())
}

/// FR4: a part's own ring is asked at `FOCUS_VISIBLE` for a focus that followed a key press
/// and at `FOCUSED` for another (which `FOCUS_VISIBLE` holds too), a checked check box's with
/// `CHECKED`; one egui cannot draw (a fill) is none, noted unmapped at its home.
#[test]
fn a_parts_own_ring_is_read_at_the_focus_s_state() -> Result<(), Box<dyn std::error::Error>> {
    use crate::plugin::PartRing;
    use native_theme::{ButtonRule, CheckboxRule, FocusKind, PartPatch, ThemePatch, WidgetState};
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
            native_theme::TabRule::new()
                .states(WidgetState::FOCUSED)
                .tab(ring(FocusKind::Fill)),
        );
    let (ctx, atlas, _) = patched_ring_harness(patch)?;
    let (_, bare, _) = patched_ring_harness(ThemePatch::new())?;
    let rings = |role, variant| atlas.scheme(ctx.theme()).part_rings(role, variant);
    let bare_rings = |role, variant| bare.scheme(ctx.theme()).part_rings(role, variant);
    let magenta = |ring: PartRing| matches!(ring, PartRing::Own(Some(ring)) if ring.stroke.color == egui::Color32::from_rgb(255, 0, 255));
    let button = rings(Role::Button, RoleVariant::Normal);
    assert_eq!(
        button.pointer,
        bare_rings(Role::Button, RoleVariant::Normal).pointer,
        "a pointer focus asks at FOCUSED, which the rule leaves kde-breeze's"
    );
    assert!(
        magenta(button.keyboard),
        "a keyboard focus asks at FOCUS_VISIBLE"
    );
    let checked = rings(Role::Checkbox, RoleVariant::Selected);
    assert!(
        magenta(checked.pointer) && magenta(checked.keyboard),
        "the checked box's"
    );
    assert_eq!(
        rings(Role::Checkbox, RoleVariant::Normal),
        bare_rings(Role::Checkbox, RoleVariant::Normal),
        "the unchecked box keeps kde-breeze's"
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

/// FR4: the radio's scope reads the ring `radio.indicator` states of its own, at the state it is
/// stated for: a rule for `FOCUS_VISIBLE` gives a keyboard focus that ring over ios-13, which
/// states none, and leaves a pointer's the scheme's; kde-breeze states both (N4), and neither is
/// noted unmapped.
#[test]
fn a_radios_own_ring_is_its_scope_s() -> Result<(), Box<dyn std::error::Error>> {
    use crate::plugin::PartRing;
    use native_theme::{FocusKind, PartPatch, RadioRule, ThemePatch, WidgetState};
    let rings = |ctx: &egui::Context, atlas: &ThemeAtlas| {
        atlas
            .scheme(ctx.theme())
            .part_rings(Role::Radio, RoleVariant::Normal)
    };
    let (ctx, kde, _) = patched_ring_harness(ThemePatch::new())?;
    let both = rings(&ctx, &kde);
    assert!(
        matches!(both.pointer, PartRing::Own(Some(_)))
            && matches!(both.keyboard, PartRing::Own(Some(_))),
        "kde-breeze's radio ring, both states"
    );
    assert!(
        !kde.notes().iter().any(
            |note| matches!(note, crate::Note::Unmapped { path } if path.starts_with("radio."))
        ),
        "{:?}",
        kde.notes()
    );
    let patch = ThemePatch::new().radio(
        RadioRule::new()
            .states(WidgetState::FOCUS_VISIBLE)
            .indicator(PartPatch::new().focus(magenta_ring(FocusKind::Ring, 2.0, 0.0))),
    );
    let (ctx, atlas, _) = ring_harness_on(Preset::Ios13, patch)?;
    let ruled = rings(&ctx, &atlas);
    assert_eq!(ruled.pointer, PartRing::Global, "stated for no pointer");
    assert!(
        matches!(ruled.keyboard, PartRing::Own(Some(ring)) if ring.stroke.width == 2.0),
        "{:?}",
        ruled.keyboard
    );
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
    use native_theme::{FocusKind, FocusTrigger, InputRule, PartPatch, ThemePatch, WidgetState};
    for (trigger, drawn) in [(FocusTrigger::KeyboardOnly, 0), (FocusTrigger::Always, 1)] {
        let patch = ThemePatch::new().input(InputRule::new().states(WidgetState::FOCUSED).field(
            PartPatch::new().focus(triggered_ring(FocusKind::Ring, 3.0, 1.0, Some(trigger))),
        ));
        let (ctx, atlas, probe) = patched_ring_harness(patch)?;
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

/// The selected tab, a `Button::selected` in the `Role::Tab` scope, is drawn with the upper
/// radius kde-breeze states for `tab.tab(SELECTED)`, whose lower corners are square (K249), in
/// both schemes; the unselected one beside it too, its corners being the scope's.
#[test]
fn the_selected_tab_takes_its_stated_corners() -> TestResult {
    use native_theme::WidgetState;
    let atlas = preset_atlas(Preset::KdeBreeze)?;
    for (theme, ctx_of) in [
        (egui::Theme::Light, ThemeContext::light()),
        (egui::Theme::Dark, ThemeContext::dark()),
    ] {
        let r = NtTheme::preset(Preset::KdeBreeze).resolve(&ctx_of);
        let selected = r.tab.tab(WidgetState::SELECTED);
        let radius = crate::radius_of(&crate::mapping::build::drawn_tab(&selected))
            .ok_or("kde-breeze states the tab's corners")?;
        let fill = crate::fill_of(&selected, "tab.tab(SELECTED).fill")?
            .ok_or("kde-breeze states the selected tab's fill")?;
        let want = crate::convert::to_corner_radius(egui::CornerRadius::ZERO, radius);
        assert_ne!(want, egui::CornerRadius::ZERO, "the test proves nothing");
        let ctx = bare_context();
        ctx.set_theme(theme);
        atlas.install(&ctx);
        let out = pass(&ctx, egui::RawInput::default(), |ui| {
            ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
                let _ = ui.add(egui::Button::new("Tab").selected(true));
            });
        });
        let drawn: Vec<&RectShape> = out
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == fill => Some(rect),
                _ => None,
            })
            .collect();
        assert_eq!(drawn.len(), 1, "{theme:?}: {drawn:?}");
        assert_eq!(drawn[0].corner_radius, want, "{theme:?}");
    }
    Ok(())
}

/// E9: what the inactive themes of [`background_atlas`] state over kde-breeze: the selection,
/// the tool bar's fill, the button's fill and the default button's.
const BACKGROUND_PATCH: &str = r##"
[colors.selection]
background = "#123456"

[[widgets.toolbar.rules]]
bar.fill = "#234567"

[[widgets.button.rules]]
body.fill = "#345678"

[[widgets.button.rules]]
states = ["default"]
body.fill = "#456789"
"##;

/// Light, light in the background, dark and dark in the background.
type BoxedThemes = [Box<NtResolved>; 4];

/// E9: kde-breeze for an active window, and for an inactive one kde-breeze with
/// [`BACKGROUND_PATCH`], with the four themes it was built from, which are boxed: in a build
/// without optimisation a test's thread has no room for many of them.
fn background_atlas() -> Result<(ThemeAtlas, BoxedThemes), Box<dyn std::error::Error>> {
    let [light, _, dark, _] = schemes(&NtTheme::preset(Preset::KdeBreeze));
    let [_, light_inactive, _, dark_inactive] =
        schemes(&patched(Preset::KdeBreeze, BACKGROUND_PATCH)?);
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive).build()?;
    let themes = [light, light_inactive, dark, dark_inactive].map(Box::new);
    Ok((atlas, themes))
}

/// What a pass reads of the atlas in one `Ui`: the top panel's frame, the button cell's
/// resting fill and the theme `resolved` gives.
fn read_in(ui: &mut egui::Ui) -> (egui::Frame, egui::Color32, Option<Box<NtResolved>>) {
    let frame = ui.native_frame(Surface::Panel(crate::PanelSide::Top));
    let fill = ui
        .native_scope(Role::Button, RoleVariant::Normal, |ui| {
            ui.visuals().widgets.inactive.weak_bg_fill
        })
        .inner;
    let resolved = ThemeAtlas::from_ctx(ui.ctx())
        .and_then(|a| a.resolved(ui.ctx()).map(|r| Box::new(r.clone())));
    (frame, fill, resolved)
}

/// What [`read_in`] reads of one pair of the atlas.
fn read_of(
    atlas: &ThemeAtlas,
    theme: egui::Theme,
    active: bool,
    resolved: &NtResolved,
) -> (egui::Frame, egui::Color32, Option<Box<NtResolved>>) {
    let styles = atlas.scheme_in(theme, active);
    (
        styles.frame(Surface::Panel(crate::PanelSide::Top)),
        styles
            .cell(Role::Button, RoleVariant::Normal)
            .visuals
            .widgets
            .inactive
            .weak_bg_fill,
        Some(Box::new(resolved.clone())),
    )
}

/// E9: a pass of a window without the focus draws in the inactive pair: the base style egui
/// builds the root `Ui` from, a surface's frame, a role's cell and `resolved`; the default
/// button and the selection of `resolved` are the inactive theme's. A focused pass draws in
/// the active pair again.
#[test]
fn the_unfocused_viewport_draws_the_inactive_pair() -> TestResult {
    let (atlas, [light, light_inactive, ..]) = background_atlas()?;
    let theme = egui::Theme::Light;
    assert_ne!(
        read_of(&atlas, theme, true, &light),
        read_of(&atlas, theme, false, &light_inactive),
        "the test proves nothing"
    );
    let ctx = bare_context();
    ctx.set_theme(theme);
    atlas.install(&ctx);
    for focused in [false, true, false] {
        let (resolved, want) = if focused {
            (&light, &atlas.scheme_in(theme, true).base)
        } else {
            (&light_inactive, &atlas.scheme_in(theme, false).base)
        };
        let mut seen = None;
        let _ = pass(&ctx, window_focus(focused), |ui| seen = Some(read_in(ui)));
        assert_eq!(
            seen.ok_or("the pass ran")?,
            read_of(&atlas, theme, focused, resolved),
            "focused {focused}"
        );
        assert!(Arc::ptr_eq(&ctx.style_of(theme), want), "focused {focused}");
        let default = crate::default_button(resolved)?.ok_or("a default button")?;
        let shown = atlas.resolved(&ctx).ok_or("an atlas")?;
        assert_eq!(crate::default_button(shown)?, Some(default));
        assert_eq!(
            shown.colors.selection.background,
            resolved.colors.selection.background
        );
    }
    Ok(())
}

/// E9: an immediate viewport without the focus inside a focused root: what is read inside the
/// child is the inactive pair's, and what the root reads after the child's pass the active
/// pair's again.
#[test]
fn one_focused_one_unfocused_viewport_in_one_pass() -> TestResult {
    let (atlas, [light, light_inactive, ..]) = background_atlas()?;
    let theme = egui::Theme::Light;
    let ctx = bare_context();
    ctx.set_theme(theme);
    ctx.set_embed_viewports(false);
    egui::Context::set_immediate_viewport_renderer(|ctx, viewport| {
        let mut input = egui::RawInput {
            viewport_id: viewport.ids.this,
            focused: false,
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
    atlas.install(&ctx);
    let (mut child, mut child_style, mut after, mut after_style) = (None, None, None, None);
    let _ = pass(&ctx, window_focus(true), |ui| {
        ui.ctx().show_viewport_immediate(
            egui::ViewportId::from_hash_of("background child"),
            egui::ViewportBuilder::default(),
            |ui, _| {
                child = Some(read_in(ui));
                child_style = Some(ui.ctx().style_of(theme));
            },
        );
        after = Some(read_in(ui));
        after_style = Some(ui.ctx().style_of(theme));
    });
    assert_eq!(
        child.ok_or("the child's pass ran")?,
        read_of(&atlas, theme, false, &light_inactive)
    );
    assert!(Arc::ptr_eq(
        &child_style.ok_or("the child's pass ran")?,
        &atlas.scheme_in(theme, false).base
    ));
    assert_eq!(
        after.ok_or("the pass ran")?,
        read_of(&atlas, theme, true, &light)
    );
    assert!(Arc::ptr_eq(
        &after_style.ok_or("the pass ran")?,
        &atlas.scheme_in(theme, true).base
    ));
    Ok(())
}

/// E9: an application's `TextStyle::Name` key, set before the install or after it, is in the
/// style of every pass through a loss of the focus and its return, and resolves there and in
/// a role's scope.
#[test]
fn a_name_key_resolves_across_a_focus_loss() -> TestResult {
    let (atlas, _) = background_atlas()?;
    let key = egui::TextStyle::Name("app-caption".into());
    let font = egui::FontId::proportional(11.0);
    let add = |ctx: &egui::Context| {
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            ctx.style_mut_of(theme, |style| {
                style.text_styles.insert(key.clone(), font.clone());
            });
        }
    };
    for before_install in [true, false] {
        let ctx = bare_context();
        ctx.set_theme(egui::Theme::Light);
        if before_install {
            add(&ctx);
            atlas.install(&ctx);
        } else {
            atlas.install(&ctx);
            add(&ctx);
        }
        for focused in [true, false, true, false, true] {
            let mut held = (false, false);
            let _ = pass(&ctx, window_focus(focused), |ui| {
                let root = ui.style().text_styles.contains_key(&key);
                let scoped = ui
                    .native_scope(Role::Button, RoleVariant::Normal, |ui| {
                        ui.style().text_styles.contains_key(&key)
                    })
                    .inner;
                if root && scoped {
                    let _ = key.resolve(ui.style());
                }
                held = (root, scoped);
            });
            assert_eq!(held, (true, true), "before {before_install}, {focused}");
            let style = ctx.style_of(egui::Theme::Light);
            assert_eq!(
                style.text_styles.get(&key),
                Some(&font),
                "before {before_install}, {focused}"
            );
        }
    }
    Ok(())
}

/// E9: a spacing the application changed after the install stays through a loss of the focus
/// and its return: its style is never replaced.
#[test]
fn a_spacing_the_application_changed_survives_both_states() -> TestResult {
    let (atlas, _) = background_atlas()?;
    let theme = egui::Theme::Light;
    let ctx = bare_context();
    ctx.set_theme(theme);
    atlas.install(&ctx);
    let _ = pass(&ctx, window_focus(true), |_| {});
    let spacing = egui::vec2(31.0, 17.0);
    ctx.style_mut_of(theme, |style| style.spacing.item_spacing = spacing);
    let mine = ctx.style_of(theme);
    for focused in [false, true, false, true] {
        let _ = pass(&ctx, window_focus(focused), |_| {});
        let style = ctx.style_of(theme);
        assert!(Arc::ptr_eq(&style, &mine), "focused {focused}");
        assert_eq!(style.spacing.item_spacing, spacing, "focused {focused}");
    }
    Ok(())
}

/// E9: a text size above the cap is lowered in the inactive pair's style too, which a swap
/// sets.
#[test]
fn a_size_above_the_cap_stays_lowered_after_a_swap() -> TestResult {
    use native_theme::{ButtonRule, TextPatch};
    let huge = NtTheme::preset(Preset::KdeBreeze).with_patch(
        ThemePatch::new().button(ButtonRule::new().label(TextPatch::new().size_px(30000.0))),
    );
    let [mut light, _, mut dark, _] = schemes(&huge);
    let [_, mut light_inactive, _, mut dark_inactive] = schemes(
        &huge
            .clone()
            .with_patch(ThemePatch::from_toml(BACKGROUND_PATCH)?),
    );
    for t in [
        &mut light,
        &mut light_inactive,
        &mut dark,
        &mut dark_inactive,
    ] {
        t.typography.body.size_px = 30000.0;
    }
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive).build()?;
    let theme = egui::Theme::Light;
    let ctx = egui::Context::default();
    ctx.set_theme(theme);
    atlas.install(&ctx);
    for focused in [true, false, true, false] {
        let mut body = None;
        let _ = pass(&ctx, window_focus(focused), |ui| {
            body = ui
                .style()
                .text_styles
                .get(&egui::TextStyle::Body)
                .map(|f| f.size);
        });
        let cap = atlas.text_size_cap().ok_or("derived in the pass")?;
        assert!(cap < 30000.0, "{cap}");
        assert_eq!(body, Some(cap), "focused {focused}: the root Ui's");
        let style = ctx.style_of(theme);
        let size = style
            .text_styles
            .get(&egui::TextStyle::Body)
            .ok_or("a Body size")?
            .size;
        assert_eq!(size, cap, "focused {focused}: the context's");
    }
    Ok(())
}

/// E9: no base style is set while the window's state stays: two passes in each state leave
/// the context's style the same `Arc`.
#[test]
fn no_style_is_set_while_the_state_stays() -> TestResult {
    let (atlas, _) = background_atlas()?;
    let ctx = bare_context();
    atlas.install(&ctx);
    for focused in [false, true] {
        let _ = pass(&ctx, window_focus(focused), |_| {});
        let first = [egui::Theme::Dark, egui::Theme::Light].map(|t| ctx.style_of(t));
        let _ = pass(&ctx, window_focus(focused), |_| {});
        let second = [egui::Theme::Dark, egui::Theme::Light].map(|t| ctx.style_of(t));
        for (a, b) in first.iter().zip(&second) {
            assert!(Arc::ptr_eq(a, b), "focused {focused}");
        }
    }
    Ok(())
}

/// E9: where a theme for an inactive window equals the active one but for its context, one
/// compilation serves both; where they differ, each has its own.
#[test]
fn equal_themes_share_one_compilation() -> TestResult {
    let [light, _, dark, _] = schemes(&NtTheme::preset(Preset::KdeBreeze)).map(Box::new);
    let inactive = |r: &NtResolved| {
        let mut r = Box::new(r.clone());
        r.context = r.context.clone().with_window_active(false);
        r
    };
    let (light_inactive, dark_inactive) = (inactive(&light), inactive(&dark));
    assert_ne!(light, light_inactive, "the contexts differ");
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive).build()?;
    let (patched, _) = background_atlas()?;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        assert!(std::ptr::eq(
            atlas.scheme_in(theme, true),
            atlas.scheme_in(theme, false)
        ));
        assert!(!std::ptr::eq(
            patched.scheme_in(theme, true),
            patched.scheme_in(theme, false)
        ));
    }
    Ok(())
}

// ---- E10: the carriers and the plugin's shadows (the 0.8.3 spec) ----------------------------

/// Every output a pass hands the plugins after the install plugin's, kept in order.
#[derive(Clone, Default)]
struct Outputs(std::sync::Arc<std::sync::Mutex<Vec<Vec<egui::epaint::ClippedShape>>>>);

impl egui::Plugin for Outputs {
    fn debug_name(&self) -> &'static str {
        "the E10 tests' recorder"
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        if let Ok(mut kept) = self.0.lock() {
            kept.push(output.shapes.clone());
        }
    }
}

impl Outputs {
    /// The outputs kept since the last call.
    fn take(&self) -> Vec<Vec<egui::epaint::ClippedShape>> {
        self.0
            .lock()
            .map(|mut kept| std::mem::take(&mut *kept))
            .unwrap_or_default()
    }
}

/// `theme` installed on a bare context, with a recorder after it.
fn shadow_harness_of(
    theme: &NtTheme,
) -> Result<(egui::Context, ThemeAtlas, Outputs), crate::Unmapped> {
    let ctx = bare_context();
    let atlas = theme_atlas(theme)?;
    atlas.install(&ctx);
    let outputs = Outputs::default();
    ctx.add_plugin(outputs.clone());
    Ok((ctx, atlas, outputs))
}

/// kde-breeze installed on a bare context, with a recorder after it.
fn shadow_harness() -> Result<(egui::Context, ThemeAtlas, Outputs), crate::Unmapped> {
    shadow_harness_of(&NtTheme::preset(Preset::KdeBreeze))
}

/// One pass at `time` on 800 by 600 points.
fn at_time(time: f64) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, 600.0),
        )),
        time: Some(time),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    }
}

/// The frames the plugin drew our layers for: `[mesh, box, ..]`, with the mesh's largest
/// alpha.
fn drawn_frames(shapes: &[egui::epaint::ClippedShape]) -> Vec<(egui::epaint::RectShape, u8)> {
    shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(v) => match v.as_slice() {
                [egui::Shape::Mesh(mesh), egui::Shape::Rect(frame), ..] => {
                    let alpha = mesh.vertices.iter().map(|v| v.color.a()).max()?;
                    Some((frame.clone(), alpha))
                }
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// The pairs `Frame::paint` wrote that are still in the output: `[shadow, box]`.
fn left_pairs(shapes: &[egui::epaint::ClippedShape]) -> usize {
    shapes
        .iter()
        .filter(|clipped| {
            matches!(&clipped.shape, egui::Shape::Vec(v)
                if matches!(v.as_slice(), [egui::Shape::Rect(_), egui::Shape::Rect(_)]))
        })
        .count()
}

/// E10: no style and no frame of any preset's atlas holds `Shadow::NONE`, which `Frame::paint`
/// would draw without its carrier: the base styles, every cell and every frame, in both schemes
/// and both window states.
#[test]
fn no_style_and_no_frame_of_the_atlas_has_shadow_none() -> TestResult {
    let none = egui::Shadow::NONE;
    for preset in Preset::ALL {
        let atlas = preset_atlas(*preset)?;
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            for active in [true, false] {
                let s = atlas.scheme_in(theme, active);
                let at = format!("{preset:?} {theme:?} active {active}");
                let styles = std::iter::once(&s.base).chain(s.cells.iter().flatten());
                for style in styles {
                    assert_ne!(style.visuals.window_shadow, none, "{at}");
                    assert_ne!(style.visuals.popup_shadow, none, "{at}");
                }
                for surface in Surface::all() {
                    assert_ne!(s.frame(*surface).shadow, none, "{at} {surface:?}");
                }
            }
        }
    }
    Ok(())
}

/// E10: kde-breeze's window, menu, tool tip and drop-down list are drawn with their layers in
/// the carrier's place, once each, the box kept: a `Window`, a `Popup` frame in the menu's cell,
/// a `Tooltip` and a `Popup` frame in the list's cell; no pair is left.
#[test]
fn the_carrier_is_replaced_in_a_window_a_menu_a_tooltip_and_a_list() -> TestResult {
    use crate::NativeThemeUiExt as _;
    type Show = fn(&mut egui::Ui);
    let shows: [(&str, Show); 4] = [
        ("window", |ui| {
            egui::Window::new("window")
                .default_pos([100.0, 100.0])
                .show(ui.ctx(), |ui| ui.label("in a window"));
        }),
        ("menu", |ui| {
            ui.native_scope(Role::Menu, RoleVariant::Normal, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| ui.label("in a menu"));
            });
        }),
        ("tooltip", |ui| {
            egui::Tooltip::always_open(
                ui.ctx().clone(),
                egui::LayerId::background(),
                egui::Id::unique("tooltip owner"),
                egui::PopupAnchor::Position(egui::pos2(300.0, 300.0)),
            )
            .show(|ui| ui.label("in a tooltip"));
        }),
        ("list", |ui| {
            ui.native_scope(Role::ComboBoxList, RoleVariant::Normal, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| ui.label("in a list"));
            });
        }),
    ];
    for (name, show) in shows {
        let (ctx, _, outputs) = shadow_harness()?;
        let mut time = 0.0;
        for _ in 0..12 {
            let _ = pass(&ctx, at_time(time), show);
            time += 1.0;
        }
        let kept = outputs.take();
        let last = kept.last().ok_or("a pass")?;
        let drawn = drawn_frames(last);
        assert_eq!(drawn.len(), 1, "{name}: one frame drawn with its layers");
        assert!(drawn.iter().all(|(_, alpha)| *alpha > 0), "{name}");
        assert_eq!(left_pairs(last), 0, "{name}: no carrier left");
    }
    Ok(())
}

/// E10: a frame shown at half opacity has its layers at half their alpha, as the pair was
/// faded: kde-breeze's tool tip frame at rest and under `Ui::multiply_opacity(0.5)`.
#[test]
fn the_layers_fade_as_the_pair_does() -> TestResult {
    let mut alphas = Vec::new();
    for opacity in [1.0, 0.5] {
        let (ctx, atlas, outputs) = shadow_harness()?;
        let frame = atlas.surface_frame(egui::Theme::Light, Surface::Tooltip);
        let _ = pass(&ctx, at_time(0.0), |ui| {
            ui.scope(|ui| {
                ui.multiply_opacity(opacity);
                frame.show(ui, |ui| ui.label("faded"));
            });
        });
        let kept = outputs.take();
        let last = kept.last().ok_or("a pass")?;
        let [(_, alpha)] = drawn_frames(last)[..] else {
            return Err(format!("opacity {opacity}: one frame drawn").into());
        };
        alphas.push(f32::from(alpha));
    }
    let [rest, half] = alphas[..] else {
        return Err("two passes".into());
    };
    assert!((half - 0.5 * rest).abs() <= 1.0, "{half} against {rest}");
    Ok(())
}

/// E10: in an immediate viewport nested in the root one, the child's window is drawn with its
/// layers in the child's output, from the child's own pass.
#[test]
fn the_carrier_is_replaced_in_a_nested_viewport() -> TestResult {
    let (ctx, _, outputs) = shadow_harness()?;
    ctx.set_embed_viewports(false);
    let child = egui::ViewportId::from_hash_of("E10 child");
    egui::Context::set_immediate_viewport_renderer(move |ctx, viewport| {
        let mut input = at_time(ctx.input(|i| i.time));
        input.viewport_id = viewport.ids.this;
        input
            .viewports
            .insert(viewport.ids.this, egui::ViewportInfo::default());
        let mut show = viewport.viewport_ui_cb;
        ctx.run_ui(input, |ui| show(ui)).textures_delta.clear();
    });
    let mut time = 0.0;
    for _ in 0..6 {
        let _ = pass(&ctx, at_time(time), |ui| {
            ui.ctx()
                .show_viewport_immediate(child, egui::ViewportBuilder::default(), |ui, _| {
                    egui::Window::new("nested")
                        .default_pos([50.0, 50.0])
                        .show(ui.ctx(), |ui| ui.label("in a nested window"));
                });
        });
        time += 1.0;
    }
    let kept = outputs.take();
    let [.., child_out, root_out] = kept.as_slice() else {
        return Err(format!("{} outputs", kept.len()).into());
    };
    assert_eq!(drawn_frames(child_out).len(), 1, "the child's window");
    assert_eq!(left_pairs(child_out), 0, "no carrier left in the child");
    assert!(drawn_frames(root_out).is_empty(), "nothing in the root");
    Ok(())
}

/// E10: a transparent carrier paints nothing and changes no size: every frame of every preset
/// whose carrier is transparent has the margins it would have with `Shadow::NONE`, and the
/// carrier's own rectangle is transparent.
#[test]
fn the_transparent_carrier_changes_no_pixel_and_no_size() -> TestResult {
    let rect = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(50.0, 20.0));
    for preset in Preset::ALL {
        let atlas = preset_atlas(*preset)?;
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            for surface in Surface::all() {
                let frame = atlas.surface_frame(theme, *surface);
                if frame.shadow.color.a() != 0 {
                    continue;
                }
                let none = egui::Frame {
                    shadow: egui::Shadow::NONE,
                    ..frame
                };
                let at = format!("{preset:?} {theme:?} {surface:?}");
                assert_eq!(frame.total_margin(), none.total_margin(), "{at}");
                let shape = frame.shadow.as_shape(rect, frame.corner_radius);
                assert_eq!(shape.fill.a(), 0, "{at}");
            }
        }
    }
    Ok(())
}

/// E10: a frame whose part states a line on one side and no shadow gets that one line from the
/// plugin, faded as the frame is: kde-breeze's popover panel patched to a 2 px line inside its
/// top, square corners and no shadows; its frame strokes nothing, holds the line in its inner
/// margin and notes nothing, and its line is drawn on the box's top, at rest and at half
/// opacity. Test data, no platform's value.
#[test]
fn a_frame_without_a_shadow_gets_its_one_line() -> TestResult {
    use native_theme::{
        Color, Corners, Paint, PartStated, Stroke as NtStroke, StrokeAlign, StrokeSide,
    };
    const LINE: Color = Color::rgb(0.5, 0.25, 0.75);
    const WIDTH: f32 = 2.0;
    let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(|r| {
        let none = StrokeSide::default;
        let top = StrokeSide {
            width: WIDTH,
            paint: Paint::Solid(LINE),
        };
        let panel = &mut r.popover.panel;
        panel.stroke = NtStroke::sides(top, none(), none(), none(), StrokeAlign::Inside);
        panel.corners = Corners::uniform(0.0);
        panel.shadows = Some(std::sync::Arc::from([]));
        panel.stated |= PartStated::STROKE | PartStated::CORNERS | PartStated::SHADOWS;
    });
    let plain = theme_atlas(&NtTheme::preset(Preset::KdeBreeze))?;
    let mut lines = Vec::new();
    for opacity in [1.0, 0.5] {
        let (ctx, atlas, outputs) = shadow_harness_of(&theme)?;
        assert!(
            !atlas.notes().iter().any(|n| matches!(n,
                crate::Note::Unmapped { path } if path.starts_with("popover.panel"))),
            "{:?}",
            atlas.notes()
        );
        let frame = atlas.surface_frame(egui::Theme::Light, Surface::Popover);
        let own = plain.surface_frame(egui::Theme::Light, Surface::Popover);
        assert_eq!(frame.stroke, egui::Stroke::NONE);
        assert_eq!(
            f32::from(frame.inner_margin.top),
            (f32::from(own.inner_margin.top) + WIDTH).round()
        );
        let _ = pass(&ctx, at_time(0.0), |ui| {
            ui.scope(|ui| {
                ui.multiply_opacity(opacity);
                frame.show(ui, |ui| ui.label("one line"));
            });
        });
        let kept = outputs.take();
        let last = kept.last().ok_or("a pass")?;
        let drawn: Vec<(egui::Rect, egui::Rect, egui::Color32)> = last
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Vec(v) => match v.as_slice() {
                    // no layer stated, so the transparent carrier goes: the box and its line
                    [egui::Shape::Rect(frame), egui::Shape::Rect(line)] => {
                        Some((frame.rect, line.rect, line.fill))
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect();
        let [(frame_rect, line, colour)] = drawn[..] else {
            return Err(format!("opacity {opacity}: one frame and its line: {drawn:?}").into());
        };
        // on the box as the tessellator rounds it to pixels, at 1 pixel per point
        let frame_rect = egui::emath::GuiRounding::round_to_pixels(frame_rect, 1.0);
        assert_eq!(line.min, frame_rect.min, "opacity {opacity}");
        assert_eq!(line.max.x, frame_rect.max.x, "opacity {opacity}");
        assert_eq!(line.height(), WIDTH, "opacity {opacity}");
        lines.push(colour);
    }
    let [rest, half] = lines[..] else {
        return Err("two passes".into());
    };
    assert_eq!(rest, crate::to_color32(LINE));
    assert_eq!(half, rest.gamma_multiply(0.5));
    Ok(())
}

/// E10: a frame of the application's own whose shadow no table holds is left as `Frame::paint`
/// wrote it.
#[test]
fn an_applications_own_frame_with_another_shadow_is_left_alone() -> TestResult {
    let (ctx, _, outputs) = shadow_harness()?;
    let own = egui::Shadow {
        offset: [3, 3],
        blur: 7,
        spread: 0,
        color: egui::Color32::RED,
    };
    let _ = pass(&ctx, at_time(0.0), |ui| {
        egui::Frame::NONE
            .fill(egui::Color32::WHITE)
            .shadow(own)
            .show(ui, |ui| ui.label("its own"));
    });
    let kept = outputs.take();
    let last = kept.last().ok_or("a pass")?;
    assert!(drawn_frames(last).is_empty());
    assert_eq!(left_pairs(last), 1);
    Ok(())
}

/// E10, Q8: an inner layer of the push button's body, the drop-down's field or the expander's
/// header, whose label egui draws with the fill, is noted `Unmapped` at its home when the atlas
/// is built, at the state that states it; an outer one is not, and kde-breeze states none.
/// Test data, no platform's value.
#[test]
fn an_inner_layer_under_a_label_is_noted() -> TestResult {
    let unmapped = |atlas: &ThemeAtlas| -> Vec<&'static str> {
        atlas
            .notes()
            .iter()
            .filter_map(|n| match n {
                crate::Note::Unmapped { path } if path.ends_with(".shadows") => Some(*path),
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        unmapped(&theme_atlas(&NtTheme::preset(Preset::KdeBreeze))?),
        Vec::<&str>::new()
    );
    let layer = "[{ offset_y = 1.0, blur = 2.0, inset = true, color = \"#000000\" }]";
    for (patch, home) in [
        (
            format!("[[widgets.button.rules]]\nstates = []\nbody.shadows = {layer}\n"),
            "button.body(NONE).shadows",
        ),
        (
            format!("[[widgets.combo_box.rules]]\nstates = [\"hover\"]\nfield.shadows = {layer}\n"),
            "combo_box.field(HOVER).shadows",
        ),
        (
            format!("[[widgets.expander.rules]]\nstates = []\nheader.shadows = {layer}\n"),
            "expander.header(NONE).shadows",
        ),
    ] {
        let notes = theme_atlas(&patched(Preset::KdeBreeze, &patch)?)?;
        assert!(
            unmapped(&notes).contains(&home),
            "{home}: {:?}",
            unmapped(&notes)
        );
    }
    let outer = "[[widgets.button.rules]]\nstates = []\n\
                 body.shadows = [{ offset_y = 1.0, blur = 2.0, color = \"#000000\" }]\n";
    assert_eq!(
        unmapped(&theme_atlas(&patched(Preset::KdeBreeze, outer)?)?),
        Vec::<&str>::new()
    );
    Ok(())
}

/// What presses the long-press tests give: the mouse's or a finger's.
#[derive(Clone, Copy)]
enum PressBy {
    Mouse,
    Touch,
}

/// The events egui-winit sends for a press (`down`) or a release at `at` (egui-winit 0.38.0
/// `src/lib.rs`, `State::on_touch`): the mouse's move and button; a finger's touch, then the
/// pointer it moves and presses, and at its end the pointer's release and `PointerGone`.
fn press_events(by: PressBy, at: egui::Pos2, down: bool) -> Vec<egui::Event> {
    let button = egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: down,
        modifiers: egui::Modifiers::NONE,
    };
    let touch = egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(0),
        phase: if down {
            egui::TouchPhase::Start
        } else {
            egui::TouchPhase::End
        },
        pos: at,
        force: None,
    };
    match (by, down) {
        (PressBy::Mouse, _) => vec![egui::Event::PointerMoved(at), button],
        (PressBy::Touch, true) => vec![touch, egui::Event::PointerMoved(at), button],
        (PressBy::Touch, false) => vec![touch, button, egui::Event::PointerGone],
    }
}

/// One pass of a button on `ctx`, in `viewport`, at `time`, with `events`: the button's
/// response.
fn press_pass(
    ctx: &egui::Context,
    viewport: egui::ViewportId,
    time: f64,
    events: Vec<egui::Event>,
) -> Result<egui::Response, &'static str> {
    let mut input = egui::RawInput {
        events,
        viewport_id: viewport,
        ..at_time(time)
    };
    input
        .viewports
        .insert(viewport, egui::ViewportInfo::default());
    let mut shown = None;
    let _ = pass(ctx, input, |ui| {
        shown = Some(ui.add(egui::Button::new("Press")));
    });
    shown.ok_or("the pass ran")
}

/// What one press of a button in the root viewport gave.
struct Held {
    /// Per look, whether the button was long-touched.
    long_touched: Vec<bool>,
    /// Whether it was pressed at the last look.
    pressed: bool,
    /// Whether it was dragged at any look.
    dragged: bool,
    /// Whether its release clicked.
    clicked: bool,
    /// `InputOptions::max_click_duration` after each pass, as the application reads it.
    limits: Vec<f64>,
}

/// A button pressed at `start` + 0.1 s by `by`, looked at `looks` seconds after the press and
/// released `held` seconds after it; before each look a pass of viewport `between`, where one is
/// given, with no input.
fn hold(
    ctx: &egui::Context,
    by: PressBy,
    start: f64,
    (looks, held): (&[f64], f64),
    between: Option<egui::ViewportId>,
) -> Result<Held, &'static str> {
    let root = egui::ViewportId::ROOT;
    let limit = || ctx.options(|o| o.input_options.max_click_duration);
    let middle = press_pass(ctx, root, start, Vec::new())?.rect.center();
    let mut limits = vec![limit()];
    let pressed_at = start + 0.1;
    let _ = press_pass(ctx, root, pressed_at, press_events(by, middle, true))?;
    limits.push(limit());
    let (mut long_touched, mut pressed, mut dragged) = (Vec::new(), false, false);
    for look in looks {
        if let Some(other) = between {
            let _ = press_pass(ctx, other, pressed_at + look, Vec::new())?;
            limits.push(limit());
        }
        let seen = press_pass(ctx, root, pressed_at + look, Vec::new())?;
        limits.push(limit());
        long_touched.push(seen.long_touched());
        pressed = seen.is_pointer_button_down_on();
        dragged |= seen.dragged();
    }
    let released = press_pass(
        ctx,
        root,
        pressed_at + held,
        press_events(by, middle, false),
    )?;
    limits.push(limit());
    Ok(Held {
        long_touched,
        pressed,
        dragged,
        clicked: released.clicked(),
        limits,
    })
}

/// The hold the second comparison with Breeze found no click after (its report, row 5: a tab
/// held 1.2 s did not switch), longer than egui's own `InputOptions::max_click_duration`.
const LONG_HOLD: f64 = 1.2;

/// A press held still clicks at its release however long it was held, as Qt's buttons do
/// (K759; K474 a view's row), where the theme states `timings.long_press_clicks` (kde-breeze),
/// and the button stays pressed while it is held (K193); the limit is set aside inside each
/// pass only, so the application reads egui's own between passes.
#[test]
fn a_long_mouse_press_clicks_and_stays_pressed() -> TestResult {
    let ctx = egui::Context::default();
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    let own = egui::InputOptions::default().max_click_duration;
    let held = hold(
        &ctx,
        PressBy::Mouse,
        0.0,
        (&[LONG_HOLD], LONG_HOLD + 0.1),
        None,
    )?;
    assert!(held.pressed, "pressed while held");
    assert!(!held.dragged, "a press held still is no drag");
    assert!(held.clicked, "the release clicks");
    assert!(held.limits.iter().all(|l| *l == own), "{:?}", held.limits);
    Ok(())
}

/// K252's thin pen is the theme's `layout.raster_rule`: under adwaita a line half a point wide
/// at scale 0.8 leaves the pass as egui's own stroke; with `qt_raster` stated by a patch the
/// install plugin lays it as Qt's thin drawer does, so the pass's shapes differ.
#[test]
fn a_thin_line_is_qts_where_the_theme_states_the_raster_rule() -> TestResult {
    let line = [egui::pos2(10.3, 20.4), egui::pos2(60.3, 20.4)];
    let stroke = egui::Stroke::new(0.5, egui::Color32::BLACK);
    for stated in [false, true] {
        let theme = if stated {
            patched(Preset::Adwaita, "[layout]\nraster_rule = \"qt_raster\"\n")?
        } else {
            NtTheme::preset(Preset::Adwaita)
        };
        let ctx = bare_context();
        theme_atlas(&theme)?.install(&ctx);
        let shapes = pass(&ctx, input_at(0.8), |ui| {
            ui.painter().line_segment(line, stroke);
        })
        .shapes;
        let own = shapes.iter().any(|clipped| {
            clipped.shape
                == egui::Shape::LineSegment {
                    points: line,
                    stroke,
                }
        });
        assert_eq!(own, !stated, "stated {stated}: {shapes:?}");
    }
    Ok(())
}

/// Where the theme states no `timings.long_press_clicks` (material-3), egui's own limit stays: a
/// mouse press held past it is no click; with `true` stated by a patch, it clicks.
#[test]
fn a_long_mouse_press_clicks_where_the_theme_states_it() -> TestResult {
    for stated in [false, true] {
        let ctx = egui::Context::default();
        let toml = if stated {
            "[timings]\nlong_press_clicks = true\n"
        } else {
            "[timings]\n"
        };
        let theme = patched(Preset::Material3, toml)?;
        theme_atlas(&theme)?.install(&ctx);
        let held = hold(
            &ctx,
            PressBy::Mouse,
            0.0,
            (&[LONG_HOLD], LONG_HOLD + 0.1),
            None,
        )?;
        assert_eq!(held.clicked, stated, "stated {stated}: the release clicks");
    }
    Ok(())
}

/// A finger keeps egui's limit: held still past it, it is egui's long touch (a context menu)
/// and its release no click; a tap clicks; the mouse's long press after it still clicks.
#[test]
fn a_long_touch_stays_egui_s() -> TestResult {
    let ctx = egui::Context::default();
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    let own = egui::InputOptions::default().max_click_duration;
    let touch = hold(
        &ctx,
        PressBy::Touch,
        0.0,
        (&[own - 0.3, own + 0.1], own + 0.2),
        None,
    )?;
    assert_eq!(touch.long_touched, vec![false, true]);
    assert!(!touch.clicked, "a long touch's release is no click");
    let tap = hold(&ctx, PressBy::Touch, 2.0, (&[], own - 0.5), None)?;
    assert!(tap.clicked, "a tap clicks");
    let mouse = hold(
        &ctx,
        PressBy::Mouse,
        4.0,
        (&[LONG_HOLD], LONG_HOLD + 0.1),
        None,
    )?;
    assert!(mouse.clicked, "the mouse's long press after a touch clicks");
    for limits in [&touch.limits, &tap.limits, &mouse.limits] {
        assert!(limits.iter().all(|l| *l == own), "{limits:?}");
    }
    Ok(())
}

/// An atlas built with `Builder::keep_click_limit` keeps egui's limit for the mouse too, with
/// the limit set before the installs or after them, and through a second install: a limit of
/// 1 s, not egui's own, so a press held longer is no click.
#[test]
fn a_kept_click_limit_holds_for_the_mouse() -> TestResult {
    let own = 1.0;
    assert_ne!(own, egui::InputOptions::default().max_click_duration);
    assert!(own < LONG_HOLD, "or the hold is a click");
    let [light, light_inactive, dark, dark_inactive] = schemes(&NtTheme::preset(Preset::KdeBreeze));
    let keeping = || {
        ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
            .keep_click_limit()
            .build()
    };
    for set_before in [true, false] {
        let ctx = egui::Context::default();
        let set = || ctx.options_mut(|o| o.input_options.max_click_duration = own);
        if set_before {
            set();
        }
        keeping()?.install(&ctx);
        keeping()?.install(&ctx);
        if !set_before {
            set();
        }
        let held = hold(
            &ctx,
            PressBy::Mouse,
            0.0,
            (&[LONG_HOLD], LONG_HOLD + 0.1),
            None,
        )?;
        assert!(!held.clicked, "set before: {set_before}");
        assert!(held.limits.iter().all(|l| *l == own), "{:?}", held.limits);
    }
    Ok(())
}

/// A limit the application set is the one a finger keeps.
#[test]
fn a_long_touch_keeps_the_application_s_limit() -> TestResult {
    let ctx = egui::Context::default();
    let set = LONG_HOLD + 0.3;
    ctx.options_mut(|o| o.input_options.max_click_duration = set);
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    let touch = hold(
        &ctx,
        PressBy::Touch,
        0.0,
        (&[set - 0.5, set + 0.1], set + 0.2),
        None,
    )?;
    assert_eq!(touch.long_touched, vec![false, true]);
    assert!(touch.limits.iter().all(|l| *l == set), "{:?}", touch.limits);
    Ok(())
}

/// A mouse press held past egui's limit, then a finger's touch in the same window: with the
/// touch's event alone the press stays the mouse's, so it is no long touch and its release
/// clicks; with the press egui-winit makes of the touch (`press_events`) the press is the
/// finger's, egui's long touch once held past the limit.
#[test]
fn a_touch_during_a_long_mouse_press() -> TestResult {
    let own = egui::InputOptions::default().max_click_duration;
    let root = egui::ViewportId::ROOT;
    for emulated in [false, true] {
        let ctx = egui::Context::default();
        preset_atlas(Preset::KdeBreeze)?.install(&ctx);
        let limit = || ctx.options(|o| o.input_options.max_click_duration);
        let middle = press_pass(&ctx, root, 0.0, Vec::new())?.rect.center();
        let _ = press_pass(&ctx, root, 0.1, press_events(PressBy::Mouse, middle, true))?;
        let touched_at = 0.1 + LONG_HOLD;
        let touch = if emulated {
            press_events(PressBy::Touch, middle, true)
        } else {
            press_events(PressBy::Touch, middle, true)
                .into_iter()
                .filter(|event| matches!(event, egui::Event::Touch { .. }))
                .collect()
        };
        let mut limits = vec![limit()];
        let mut long_touched = Vec::new();
        for (time, events) in [
            (touched_at, touch),
            (touched_at + own - 0.3, Vec::new()),
            (touched_at + own + 0.1, Vec::new()),
        ] {
            long_touched.push(press_pass(&ctx, root, time, events)?.long_touched());
            limits.push(limit());
        }
        let released = press_pass(
            &ctx,
            root,
            touched_at + own + 0.2,
            vec![egui::Event::PointerButton {
                pos: middle,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        )?;
        limits.push(limit());
        assert_eq!(
            long_touched,
            vec![false, false, emulated],
            "emulated: {emulated}"
        );
        assert_eq!(released.clicked(), !emulated, "emulated: {emulated}");
        assert!(limits.iter().all(|l| *l == own), "{limits:?}");
    }
    Ok(())
}

/// A limit the application writes during a pass is the one put back, written in the root's
/// pass alone or before an immediate viewport's pass nested in it, whose `input_hook` finds it
/// in the option while the root's set-aside one is still held.
#[test]
fn a_limit_written_during_a_pass_is_put_back() -> TestResult {
    let own = egui::InputOptions::default().max_click_duration;
    let written = LONG_HOLD + 0.3;
    assert_ne!(written, own, "or the test proves nothing");
    for nested in [false, true] {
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
                    ..egui::ViewportInfo::default()
                },
            );
            let mut show = viewport.viewport_ui_cb;
            let _ = pass(ctx, input, |ui| show(ui));
        });
        preset_atlas(Preset::KdeBreeze)?.install(&ctx);
        let mut lifted = None;
        let _ = pass(&ctx, at_time(0.0), |ui| {
            lifted = Some(ui.ctx().options(|o| o.input_options.max_click_duration));
            ui.ctx()
                .options_mut(|o| o.input_options.max_click_duration = written);
            if nested {
                ui.ctx().show_viewport_immediate(
                    egui::ViewportId::from_hash_of("child"),
                    egui::ViewportBuilder::default(),
                    |_, _| {},
                );
            }
        });
        assert_eq!(lifted, Some(f64::INFINITY), "nested: {nested}");
        let after = ctx.options(|o| o.input_options.max_click_duration);
        assert_eq!(after, written, "nested: {nested}");
        let _ = pass(&ctx, at_time(1.0), |_| {});
        let next = ctx.options(|o| o.input_options.max_click_duration);
        assert_eq!(next, written, "the next pass, nested: {nested}");
    }
    Ok(())
}

/// Once the atlas is cleared, egui's limit holds for the mouse again.
#[test]
fn a_cleared_atlas_gives_the_click_limit_back() -> TestResult {
    let ctx = egui::Context::default();
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    let long = (&[LONG_HOLD][..], LONG_HOLD + 0.1);
    assert!(hold(&ctx, PressBy::Mouse, 0.0, long, None)?.clicked);
    ThemeAtlas::clear(&ctx);
    let after = hold(&ctx, PressBy::Mouse, 2.0, long, None)?;
    assert!(!after.clicked, "a press held past egui's limit is no click");
    let own = egui::InputOptions::default().max_click_duration;
    assert!(after.limits.iter().all(|l| *l == own), "{:?}", after.limits);
    Ok(())
}

/// What a press moved `by` points across before its release gave a widget that senses clicks
/// and drags, the press at `start` + 0.1 s: whether it was dragged and whether it clicked, and
/// `InputOptions::max_click_dist` inside the moving pass and after each pass.
fn moved(ctx: &egui::Context, start: f64, by: f32) -> (bool, bool, f32, Vec<f32>) {
    moved_by(ctx, start, egui::vec2(by, 0.0))
}

/// [`moved`] by `by` across and down.
fn moved_by(ctx: &egui::Context, start: f64, by: egui::Vec2) -> (bool, bool, f32, Vec<f32>) {
    /// One pass of the widget at `time` with `events`: its response and the pass's distance.
    fn run(
        ctx: &egui::Context,
        time: f64,
        events: Vec<egui::Event>,
    ) -> (Option<egui::Response>, f32) {
        let (mut seen, mut inside) = (None, f32::NAN);
        let input = egui::RawInput {
            events,
            ..at_time(time)
        };
        let _ = pass(ctx, input, |ui| {
            inside = ui.ctx().options(|o| o.input_options.max_click_dist);
            let size = egui::vec2(200.0, 40.0);
            seen = Some(ui.allocate_response(size, egui::Sense::click_and_drag()));
        });
        (seen, inside)
    }
    let distance = || ctx.options(|o| o.input_options.max_click_dist);
    let (first, inside) = run(ctx, start, Vec::new());
    let Some(from) = first.map(|r| r.rect.center()) else {
        return (false, false, inside, Vec::new());
    };
    let mut after = vec![distance()];
    let to = from + by;
    let (mut dragged, mut clicked, mut during) = (false, false, inside);
    let presses = [
        press_events(PressBy::Mouse, from, true),
        vec![egui::Event::PointerMoved(to)],
        press_events(PressBy::Mouse, to, false),
    ];
    for (step, events) in presses.into_iter().enumerate() {
        let time = start + 0.1 + 0.05 * step as f64;
        let (response, inside) = run(ctx, time, events);
        if let Some(response) = response {
            dragged |= response.dragged();
            clicked |= response.clicked();
        }
        if step == 1 {
            during = inside;
        }
        after.push(distance());
    }
    (dragged, clicked, during, after)
}

/// K544: KDE's view starts a drag at a move greater than `[KDE] StartDragDist` (10 by default,
/// K83), not at one equal to it, and with no drag the release clicks. While an atlas is
/// installed the install plugin sets the theme's `timings.drag_threshold_px` as egui's click
/// distance inside each pass, so a press moved 10 points still clicks and one moved 11 is a
/// drag (egui's own 6 makes a move of 10 a drag); between passes the application reads its own
/// distance, and one it wrote is put back. A theme that states none leaves the application's.
#[test]
fn a_drag_starts_past_the_themes_distance() -> TestResult {
    let ctx = egui::Context::default();
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    let own = egui::InputOptions::default().max_click_dist;
    let stated = crate::plugin::drag_distance(&schemes(&NtTheme::preset(Preset::KdeBreeze))[0]);
    assert_eq!(stated, Some(10.0), "kde-breeze's distance (K83)");
    let (dragged, clicked, during, after) = moved(&ctx, 0.0, 10.0);
    assert!(
        !dragged && clicked,
        "a move of 10 clicks: {dragged} {clicked}"
    );
    assert_eq!(during, 10.0, "the pass's distance");
    assert!(after.iter().all(|d| *d == own), "{after:?}");
    let (dragged, clicked, _, _) = moved(&ctx, 1.0, 11.0);
    assert!(
        dragged && !clicked,
        "a move of 11 drags: {dragged} {clicked}"
    );
    // the application's own distance, written between passes, read back after each
    ctx.options_mut(|o| o.input_options.max_click_dist = 3.0);
    let (dragged, clicked, during, after) = moved(&ctx, 2.0, 10.0);
    assert!(
        !dragged && clicked,
        "the theme's in the pass: {dragged} {clicked}"
    );
    assert_eq!(during, 10.0);
    assert!(after.iter().all(|d| *d == 3.0), "{after:?}");
    // a theme that states no distance: the application's own governs the pass
    ctx.options_mut(|o| o.input_options.max_click_dist = own);
    let mut unstated = schemes(&NtTheme::preset(Preset::KdeBreeze));
    for t in &mut unstated {
        t.timings.drag_threshold_px = None;
    }
    let [t, t_inactive, dark, dark_inactive] = &unstated;
    ThemeAtlas::builder(t, t_inactive, dark, dark_inactive)
        .build()?
        .install(&ctx);
    let (dragged, clicked, during, _) = moved(&ctx, 3.0, 10.0);
    assert!(dragged && !clicked, "egui's own 6: {dragged} {clicked}");
    assert_eq!(during, own);
    Ok(())
}

/// K565, K566: KDE starts a drag where the move from the press, across plus down, is greater
/// than the distance: at kde-breeze's 10, (6, 6), 8.49 as a straight line, and (5, 6) drag,
/// (5, 5), (3, 7) and (10, 0) click; every sign the same (review Z, S4).
#[test]
fn a_drag_starts_past_the_distance_across_plus_down() -> TestResult {
    let ctx = egui::Context::default();
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    let own = egui::InputOptions::default().max_click_dist;
    let mut start = 0.0;
    for (by, drags) in [
        (egui::vec2(6.0, 6.0), true),
        (egui::vec2(5.0, 6.0), true),
        (egui::vec2(3.0, 8.0), true),
        (egui::vec2(5.0, 5.0), false),
        (egui::vec2(3.0, 7.0), false),
        (egui::vec2(10.0, 0.0), false),
        (egui::vec2(11.0, 0.0), true),
    ] {
        for sign in [
            egui::vec2(1.0, 1.0),
            egui::vec2(-1.0, 1.0),
            egui::vec2(1.0, -1.0),
        ] {
            let by = by * sign;
            let (dragged, clicked, _, after) = moved_by(&ctx, start, by);
            start += 1.0;
            assert_eq!((dragged, clicked), (drags, !drags), "{by:?}");
            assert!(after.iter().all(|d| *d == own), "{by:?}: {after:?}");
        }
    }
    Ok(())
}

/// Review AA, minor 2: in one pass a press moved within the distance across plus down ((3, 7)
/// at kde-breeze's 10, 7.62 as a straight line) and released, then a press moved past it: the
/// first press keeps its click, the pass's distance the theme's.
#[test]
fn a_press_released_before_a_drag_in_its_pass_keeps_its_click() -> TestResult {
    let ctx = egui::Context::default();
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    let run = |time: f64, events: Vec<egui::Event>| {
        let (mut seen, mut inside) = (None, f32::NAN);
        let input = egui::RawInput {
            events,
            ..at_time(time)
        };
        let _ = pass(&ctx, input, |ui| {
            inside = ui.ctx().options(|o| o.input_options.max_click_dist);
            let size = egui::vec2(200.0, 40.0);
            seen = Some(ui.allocate_response(size, egui::Sense::click_and_drag()));
        });
        (seen, inside)
    };
    let (first, _) = run(0.0, Vec::new());
    let from = first.ok_or("the widget laid")?.rect.center();
    let within = from + egui::vec2(3.0, 7.0);
    let mut events = press_events(PressBy::Mouse, from, true);
    events.push(egui::Event::PointerMoved(within));
    events.extend(press_events(PressBy::Mouse, within, false));
    events.extend(press_events(PressBy::Mouse, from, true));
    events.push(egui::Event::PointerMoved(from + egui::vec2(12.0, 0.0)));
    let (response, inside) = run(0.1, events);
    assert!(
        response.ok_or("the widget laid")?.clicked(),
        "the first press clicks"
    );
    assert_eq!(inside, 10.0, "the theme's distance");
    Ok(())
}

/// A drag distance that is negative or not finite is none: the application's own governs the
/// pass, and the atlas reports it (`Note::ValueSanitised`).
#[test]
fn a_drag_distance_that_is_negative_or_not_finite_is_reported() -> TestResult {
    let own = egui::InputOptions::default().max_click_dist;
    for hostile in [f32::NAN, f32::INFINITY, -3.0] {
        let mut hostile_schemes = schemes(&NtTheme::preset(Preset::KdeBreeze));
        for t in &mut hostile_schemes {
            t.timings.drag_threshold_px = Some(hostile);
        }
        let [t, t_inactive, dark, dark_inactive] = &hostile_schemes;
        let atlas = ThemeAtlas::builder(t, t_inactive, dark, dark_inactive).build()?;
        let path = "timings.drag_threshold_px";
        assert!(
            atlas
                .notes()
                .contains(&crate::Note::ValueSanitised { path }),
            "{hostile}: {:?}",
            atlas.notes()
        );
        let ctx = egui::Context::default();
        atlas.install(&ctx);
        let (_, _, during, after) = moved(&ctx, 0.0, 10.0);
        assert_eq!(during, own, "{hostile}");
        assert!(after.iter().all(|d| *d == own), "{hostile}: {after:?}");
    }
    Ok(())
}

/// A double-click distance that is negative or not finite is reported
/// (`Note::ValueSanitised`); the views of the widgets crate then pair presses by egui's own
/// rule (review Z, S2).
#[test]
fn a_double_click_distance_that_is_negative_or_not_finite_is_reported() -> TestResult {
    for hostile in [f32::NAN, f32::INFINITY, -3.0] {
        let mut hostile_schemes = schemes(&NtTheme::preset(Preset::KdeBreeze));
        for t in &mut hostile_schemes {
            t.timings.double_click_distance_px = Some(hostile);
        }
        let [t, t_inactive, dark, dark_inactive] = &hostile_schemes;
        let atlas = ThemeAtlas::builder(t, t_inactive, dark, dark_inactive).build()?;
        let path = "timings.double_click_distance_px";
        assert!(
            atlas
                .notes()
                .contains(&crate::Note::ValueSanitised { path }),
            "{hostile}: {:?}",
            atlas.notes()
        );
    }
    Ok(())
}

/// The touch is each viewport's own: a pass of another viewport between two of the touched
/// one's leaves the touched one its long touch.
#[test]
fn a_long_touch_survives_another_viewport_s_pass() -> TestResult {
    let ctx = egui::Context::default();
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    let own = egui::InputOptions::default().max_click_duration;
    let other = egui::ViewportId::from_hash_of("untouched viewport");
    let touch = hold(
        &ctx,
        PressBy::Touch,
        0.0,
        (&[own - 0.3, own + 0.1], own + 0.2),
        Some(other),
    )?;
    assert_eq!(touch.long_touched, vec![false, true]);
    assert!(!touch.clicked);
    assert!(touch.limits.iter().all(|l| *l == own), "{:?}", touch.limits);
    Ok(())
}

/// kde-more.md K132: the chosen row of a drop-down's open list in egui's own `ComboBox`, a
/// selected `selectable_label` in `Role::ComboBoxList`, is lettered in
/// `combo_box.item_label(SELECTED)`'s colour, #232629 on #bcdff1 in light, where egui letters a
/// selected row in `visuals.selection.stroke` (`Style::interact_selectable`); the base's
/// selected text stays the selection's foreground.
#[test]
fn a_chosen_row_of_an_open_list_is_lettered_as_the_list_states() -> TestResult {
    use native_theme::WidgetState;
    let [light, ..] = schemes(&NtTheme::preset(Preset::KdeBreeze));
    let stated = crate::state_text_color_of(&light.combo_box.item_label(WidgetState::SELECTED))
        .ok_or("kde-breeze states no chosen row's text")?;
    let ctx = egui::Context::default();
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let mut seen = None;
    let _ = pass(&ctx, egui::RawInput::default(), |ui| {
        let base = ui.visuals().selection.stroke.color;
        ui.native_scope(Role::ComboBoxList, RoleVariant::Normal, |ui| {
            let row = ui.selectable_label(true, "row");
            let lettered = ui.style().interact_selectable(&row, true).fg_stroke.color;
            seen = Some((base, lettered));
        });
    });
    let (base, lettered) = seen.ok_or("the pass ran")?;
    assert_eq!(lettered, stated);
    assert_eq!(lettered, egui::Color32::from_rgb(0x23, 0x26, 0x29));
    assert_ne!(base, lettered, "the base's selected text is not the list's");
    Ok(())
}

/// The chosen row of an open list in egui's own `ComboBox` is filled in
/// `combo_box.item(SELECTED)`'s fill where a rule states one apart from the hovered row's, as
/// windows-11 does under this patch (its own two are one colour), and in the hovered row's where
/// none does (adwaita); its text is the row's own, not the base's text on a selection. Without the
/// code it is the hovered row's fill in both, and adwaita's text the base's.
#[test]
fn a_chosen_row_of_an_open_list_is_filled_as_the_list_states() -> TestResult {
    use native_theme::WidgetState as S;
    let own = "[[widgets.combo_box.rules]]\n\
               states = [\"selected\"]\n\
               item.fill = \"#336699\"\n\
               item_label.color = \"#fedcba\"\n";
    for (preset, patch) in [
        (Preset::Windows11, ""),
        (Preset::Windows11, own),
        (Preset::Adwaita, ""),
        (Preset::KdeBreeze, ""),
    ] {
        let theme = patched(preset, patch)?;
        let atlas = theme_atlas(&theme)?;
        let [light, _, dark, _] = schemes(&theme);
        for (scheme, r) in [(egui::Theme::Light, light), (egui::Theme::Dark, dark)] {
            let at = format!("{preset:?} {scheme:?} {patch:?}");
            let fill = |state| {
                crate::state_fill_of(&r.combo_box.item(state), "combo_box.item.fill")
                    .ok()
                    .flatten()
            };
            let hovered = fill(S::HOVER).ok_or(format!("{at}: no hovered row's fill"))?;
            let want = match fill(S::SELECTED) {
                Some(selected) => selected,
                None => {
                    assert_eq!(preset, Preset::Adwaita, "{at}");
                    hovered
                }
            };
            let text = crate::text_color_of(&r.combo_box.item_label(S::SELECTED))
                .ok_or(format!("{at}: no chosen row's text"))?;
            if patch == own {
                assert_eq!(want, egui::Color32::from_rgb(0x33, 0x66, 0x99), "{at}");
                assert_eq!(text, egui::Color32::from_rgb(0xfe, 0xdc, 0xba), "{at}");
                assert_ne!(want, hovered, "{at}");
            }
            let cell = atlas
                .scheme(scheme)
                .cell(Role::ComboBoxList, RoleVariant::Normal);
            assert_eq!(cell.visuals.selection.bg_fill, want, "{at}");
            assert_eq!(cell.visuals.selection.stroke.color, text, "{at}");
            assert_eq!(cell.visuals.widgets.hovered.weak_bg_fill, hovered, "{at}");
        }
    }
    Ok(())
}

/// The trial the fill-extent `[toolkit]` entry names (limits, design run 13; review S, should
/// 6): a plugin's output hook after the install plugin's splits each rectangle drawn with
/// `StrokeKind::Inside`, a fill and a line, into a fill out to the line's centre and the line
/// alone, as Breeze fills (K215). On one widget, egui's own `Button` under kde-breeze, the fill
/// then reaches the line's centre; but a rectangle the application paints with the same
/// corners, fill and line is the same `RectShape` but for its place, and the hook splits it
/// too: the shapes a pass hands the hook carry no mark of the widget that drew them.
#[test]
fn an_output_hook_split_of_the_fill_reaches_the_applications_rectangles_too() -> TestResult {
    use egui::epaint::StrokeKind;
    struct Split;
    impl egui::Plugin for Split {
        fn debug_name(&self) -> &'static str {
            "the fill-extent trial"
        }

        fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
            fn split(shape: &mut egui::Shape) {
                match shape {
                    egui::Shape::Vec(inner) => inner.iter_mut().for_each(split),
                    egui::Shape::Rect(drawn)
                        if drawn.stroke_kind == StrokeKind::Inside
                            && drawn.stroke.width > 0.0
                            && drawn.fill.a() > 0 =>
                    {
                        let half = drawn.stroke.width / 2.0;
                        let mut fill = drawn.clone();
                        fill.rect = drawn.rect.shrink(half);
                        fill.stroke = egui::Stroke::NONE;
                        let mut line = drawn.clone();
                        line.fill = egui::Color32::TRANSPARENT;
                        *shape = egui::Shape::Vec(vec![fill.into(), line.into()]);
                    }
                    _ => {}
                }
            }
            for clipped in &mut output.shapes {
                split(&mut clipped.shape);
            }
        }
    }
    fn rects(shape: &egui::Shape, out: &mut Vec<RectShape>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| rects(s, out)),
            egui::Shape::Rect(drawn) => out.push(drawn.clone()),
            _ => {}
        }
    }
    let shown = |outputs: &Outputs| {
        let mut out = Vec::new();
        for shapes in outputs.take() {
            for clipped in shapes {
                rects(&clipped.shape, &mut out);
            }
        }
        out
    };
    // the button's own rectangle, as egui draws it
    let (ctx, _atlas, outputs) = shadow_harness()?;
    let mut place = None;
    let _ = pass(&ctx, at_time(0.0), |ui| {
        place = Some(ui.button("OK").rect);
    });
    let place = place.ok_or("the pass ran")?;
    // egui's rectangle lies within a hundredth of a point of the button's place (its width a
    // sum of the theme's paddings and the label's)
    let near = |a: egui::Rect, b: egui::Rect| a.min.distance(b.min) + a.max.distance(b.max) < 0.01;
    let button = shown(&outputs)
        .into_iter()
        .find(|r| near(r.rect, place) && r.stroke.width > 0.0)
        .ok_or("no rectangle of the button's")?;
    let place = button.rect;
    assert_eq!(
        button.stroke_kind,
        StrokeKind::Inside,
        "egui draws it inside"
    );
    // the same pass with the split, and the application's rectangle of the button's look below
    let ctx = bare_context();
    preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    ctx.add_plugin(Split);
    let after = Outputs::default();
    ctx.add_plugin(after.clone());
    let below = egui::vec2(0.0, 100.0);
    let _ = pass(&ctx, at_time(0.0), |ui| {
        let _ = ui.button("OK");
        let mut own = button.clone();
        own.rect = own.rect.translate(below);
        let _ = ui.painter().add(own);
    });
    let seen = shown(&after);
    let half = button.stroke.width / 2.0;
    for (whose, rect) in [
        ("the button", place),
        ("the application", place.translate(below)),
    ] {
        assert!(
            seen.iter().any(|r| r.rect == rect.shrink(half)
                && r.stroke.width == 0.0
                && r.fill == button.fill),
            "{whose}: the fill to the line's centre"
        );
        assert!(
            !seen.iter().any(|r| r.rect == rect && r.fill.a() > 0),
            "{whose}: no fill left inside the line"
        );
    }
    Ok(())
}

/// K239, K951: where a bar's frame draws its stated stroke (a line all round the toolbar,
/// patched over adwaita) and the theme states `toolbar.separator`'s fill (patched too), the
/// separator takes the toolbar scope's line, its fill the colour and its least width the width,
/// though the bar states a line of its own (`mapping::build::separator_takes`).
#[test]
fn a_framed_bar_with_a_stated_separator_gives_its_scope_the_separators_line() -> TestResult {
    let theme = patched(
        Preset::Adwaita,
        "[[widgets.toolbar.rules]]\nstates = []\nbar.stroke = { width = 1.0, color = \"#ff00ff\" }\n\
         separator.fill = \"#00ff00\"\nseparator.min_size = [3.0, \"none\"]\n",
    )?;
    let r = theme.resolve(&ThemeContext::light());
    let none = native_theme::WidgetState::NONE;
    assert!(crate::mapping::build::separator_takes(
        &r.toolbar.bar(none),
        &r.toolbar.separator(none)
    ));
    let atlas = theme_atlas(&theme)?;
    let cell = atlas
        .scheme_in(egui::Theme::Light, true)
        .cell(Role::Toolbar, RoleVariant::Normal);
    assert_eq!(
        cell.visuals.widgets.noninteractive.bg_stroke,
        egui::Stroke::new(3.0, egui::Color32::from_rgb(0x00, 0xff, 0x00))
    );
    Ok(())
}

/// Datums-decision §15: where a bar's frame draws its stated stroke (a line all round the
/// toolbar, patched over ios-13, which states no separator of a tool bar), the panel shows no
/// separator line
/// (`native_separator_line` false) and the toolbar's scope keeps the base style's
/// `noninteractive.bg_stroke`, so an application's `Separator` in the bar keeps its line and the
/// one line segment drawn is that separator's, the bar's outline the frame's alone; kde-breeze's
/// toolbar, which states no line, shows its separator line, as egui's own does.
#[test]
fn a_bar_whose_frame_draws_its_stroke_draws_its_line_once() -> TestResult {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            other => out.push(other.clone()),
        }
    }
    let line = egui::Color32::from_rgb(0xff, 0x00, 0xff);
    let theme = patched(
        Preset::Ios13,
        "[[widgets.toolbar.rules]]\nstates = []\nbar.stroke = { width = 1.0, color = \"#ff00ff\" }\n",
    )?;
    let bar = Surface::Panel(crate::PanelSide::Top);
    let ctx = bare_context();
    theme_atlas(&theme)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let mut shown = None;
    let mut inside = None;
    let out = pass(&ctx, egui::RawInput::default(), |ui| {
        ui.native_set_style(Role::Toolbar, RoleVariant::Normal);
        let separator = ui.native_separator_line(bar);
        shown = Some(separator);
        egui::Panel::top("bar")
            .frame(ui.native_frame(bar))
            .show_separator_line(separator)
            .show(ui, |ui| {
                inside = Some(ui.visuals().widgets.noninteractive.bg_stroke);
                ui.separator();
            });
    });
    let mut shapes = Vec::new();
    out.shapes.iter().for_each(|s| walk(&s.shape, &mut shapes));
    assert_eq!(shown, Some(false), "the panel's separator line");
    let base = ctx
        .style_of(egui::Theme::Light)
        .visuals
        .widgets
        .noninteractive
        .bg_stroke;
    assert!(base.width > 0.0, "the base style's line");
    assert_eq!(
        inside,
        Some(base),
        "the bar's scope keeps the base style's line"
    );
    let segments: Vec<egui::Stroke> = shapes
        .iter()
        .filter_map(|s| match s {
            egui::Shape::LineSegment { stroke, .. } => Some(*stroke),
            _ => None,
        })
        .collect();
    assert_eq!(segments, [base], "the application's separator alone");
    let outlines = shapes
        .iter()
        .filter(
            |s| matches!(s, egui::Shape::Rect(r) if r.stroke.color == line && r.stroke.width > 0.0),
        )
        .count();
    assert_eq!(outlines, 1, "the bar's outline, the frame's");
    // kde-breeze's toolbar states no line (core round 68) and a separator, whose line the
    // scope holds, the panel showing none (K239, K951); with no atlas egui's own
    for (atlas, want) in [
        (Some(preset_atlas(Preset::KdeBreeze)?), false),
        (None, true),
    ] {
        let plain = bare_context();
        if let Some(atlas) = &atlas {
            atlas.install(&plain);
        }
        let mut plain_shown = None;
        let _ = pass(&plain, egui::RawInput::default(), |ui| {
            plain_shown = Some(ui.native_separator_line(bar));
        });
        assert_eq!(plain_shown, Some(want), "{}", atlas.is_some());
    }
    // the status bar: a line all round, which its frame draws, shows no separator line;
    // kde-breeze's line above it alone is the panel's separator, which shows
    let status = Surface::Panel(crate::PanelSide::Bottom);
    let framed = patched(
        Preset::Adwaita,
        "[widgets.status_bar]\nbar = { stroke = { width = 1.0, color = \"#ff00ff\" } }\n",
    )?;
    for (atlas, want) in [
        (theme_atlas(&framed)?, false),
        (preset_atlas(Preset::KdeBreeze)?, true),
    ] {
        let ctx = bare_context();
        atlas.install(&ctx);
        let mut status_shown = None;
        let _ = pass(&ctx, egui::RawInput::default(), |ui| {
            status_shown = Some(ui.native_separator_line(status));
        });
        assert_eq!(status_shown, Some(want), "the status bar's separator line");
    }
    Ok(())
}

/// Datums-decision §16.4 (K950, K971): kde-breeze's tool bar states `Paint::None`, and egui shows
/// eframe's clear colour through a transparent panel, so the top panel's frame
/// (`Surface::Panel(Top)`) takes the colour of what lies under it, light and dark, active and
/// inactive, with no line at its edge: under `window.tools_area_placement` `QtMainWindow`
/// `window.tools_area`'s fill; with no such placement the window's fill, #eff0f1 / #202326,
/// active and inactive (K971's bottom bar's ground).
#[test]
fn a_tool_bar_that_paints_no_fill_takes_the_colour_under_it() -> TestResult {
    let bar = Surface::Panel(crate::PanelSide::Top);
    let normal = native_theme::WindowState::default();
    let [light, light_inactive, dark, dark_inactive] = schemes(&NtTheme::preset(Preset::KdeBreeze));
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive).build()?;
    let mut plain = [light, light_inactive, dark, dark_inactive];
    for r in &mut plain {
        r.window.tools_area_placement = None;
    }
    let [pl, pli, pd, pdi] = &plain;
    let unplaced = ThemeAtlas::builder(pl, pli, pd, pdi).build()?;
    let light_ground = egui::Color32::from_rgb(0xef, 0xf0, 0xf1);
    let dark_ground = egui::Color32::from_rgb(0x20, 0x23, 0x26);
    for (theme, active, ground, slot) in [
        (egui::Theme::Light, true, light_ground, 0),
        (egui::Theme::Light, false, light_ground, 1),
        (egui::Theme::Dark, true, dark_ground, 2),
        (egui::Theme::Dark, false, dark_ground, 3),
    ] {
        let at = format!("{theme:?}, active {active}");
        let r = plain.get(slot).ok_or("a scheme")?;
        let block = crate::fill_color(&r.window.tools_area(normal)).ok_or("the block's fill")?;
        if active {
            assert_ne!(block, ground, "{at}: or the two cases prove nothing");
        }
        let scheme = atlas.scheme_in(theme, active);
        let frame = scheme.frame(bar);
        assert_eq!(frame.fill, block, "{at}: the tools area's fill");
        assert_eq!(frame.stroke.width, 0.0, "{at}: no outline");
        assert!(
            !scheme.separator_line(bar),
            "{at}: no separator line at its edge"
        );
        let scheme = unplaced.scheme_in(theme, active);
        assert_eq!(scheme.frame(bar).fill, ground, "{at}: the window's fill");
    }
    Ok(())
}

/// K971: a tool bar at the window's foot under kde-breeze, the preset as shipped (its tools
/// area placed), shows the window's colour, #eff0f1 light and #202326 dark, active and inactive,
/// with no line at its edge (`Surface::ToolbarAtFoot`), where the top panel shows the tools
/// area's (K950).
#[test]
fn a_tool_bar_at_the_foot_shows_the_windows_colour() -> TestResult {
    let foot = Surface::ToolbarAtFoot;
    let top = Surface::Panel(crate::PanelSide::Top);
    let atlas = preset_atlas(Preset::KdeBreeze)?;
    let light = egui::Color32::from_rgb(0xef, 0xf0, 0xf1);
    let dark = egui::Color32::from_rgb(0x20, 0x23, 0x26);
    for (theme, active, ground) in [
        (egui::Theme::Light, true, light),
        (egui::Theme::Light, false, light),
        (egui::Theme::Dark, true, dark),
        (egui::Theme::Dark, false, dark),
    ] {
        let at = format!("{theme:?}, active {active}");
        let scheme = atlas.scheme_in(theme, active);
        let frame = scheme.frame(foot);
        assert_eq!(frame.fill, ground, "{at}: the window's colour");
        assert_eq!(frame.stroke.width, 0.0, "{at}: no outline");
        assert!(
            !scheme.separator_line(foot),
            "{at}: no separator line at its edge"
        );
        if active {
            assert_ne!(
                scheme.frame(top).fill,
                ground,
                "{at}: the top bar's is another"
            );
        }
    }
    Ok(())
}

/// The other side of [`a_tool_bar_at_the_foot_shows_the_windows_colour`]: a tool bar that
/// states a fill of its own keeps it at the window's foot, not the window's. kde-breeze's bar
/// states `Paint::None` (the case K971 reads); patched with a colour of its own, the foot bar
/// takes that colour.
#[test]
fn a_tool_bar_with_its_own_fill_keeps_it_at_the_foot() -> TestResult {
    use native_theme::{Color, Paint, PartPatch, ThemePatch, ToolbarRule};
    let own = Color::from_hex("#123456")?;
    let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(
        ThemePatch::new().toolbar(ToolbarRule::new().bar(PartPatch::new().fill(Paint::Solid(own)))),
    );
    let atlas = theme_atlas(&theme)?;
    let plain = preset_atlas(Preset::KdeBreeze)?;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let window = plain.scheme(theme).frame(Surface::ToolbarAtFoot).fill;
        let frame = atlas.scheme(theme).frame(Surface::ToolbarAtFoot);
        assert_eq!(frame.fill, crate::to_color32(own), "{theme:?}: its own");
        assert_ne!(frame.fill, window, "{theme:?}: not the window's");
    }
    Ok(())
}

/// K239, K951: kde-breeze's tool bar draws no line of its own (K951) and states
/// `toolbar.separator` (K239), so the toolbar scope's `noninteractive.bg_stroke` is that
/// separator's, its fill and its width 1, and an application's `Separator` in the bar draws it,
/// the panel showing no separator line; material-3 states no tool bar separator, and its scope's
/// line stays the bar's.
#[test]
fn a_separator_in_a_kde_tool_bar_draws_the_tool_bar_separators_line() -> TestResult {
    use native_theme::WidgetState as S;
    let bar = Surface::Panel(crate::PanelSide::Top);
    for (theme, context) in [
        (egui::Theme::Light, ThemeContext::light()),
        (egui::Theme::Dark, ThemeContext::dark()),
    ] {
        let r = NtTheme::preset(Preset::KdeBreeze).resolve(&context);
        let separator = r.toolbar.separator(S::NONE);
        let colour =
            crate::fill_color(&separator).ok_or("kde-breeze states the separator's fill")?;
        let width = separator.min_size[0].ok_or("kde-breeze states the separator's width")?;
        let atlas = preset_atlas(Preset::KdeBreeze)?;
        let scheme = atlas.scheme_in(theme, true);
        let cell = scheme.cell(Role::Toolbar, RoleVariant::Normal);
        assert_eq!(
            cell.visuals.widgets.noninteractive.bg_stroke,
            egui::Stroke::new(width, colour),
            "{theme:?}"
        );
        assert!(!scheme.separator_line(bar), "{theme:?}: no panel line");
    }
    let r = NtTheme::preset(Preset::Material3).resolve(&ThemeContext::light());
    assert!(
        crate::fill_color(&r.toolbar.separator(S::NONE)).is_none(),
        "material-3 states no tool bar separator"
    );
    assert!(
        !crate::mapping::build::separator_takes(
            &r.toolbar.bar(S::NONE),
            &r.toolbar.separator(S::NONE)
        ),
        "material-3's scope keeps the bar's line"
    );
    Ok(())
}
