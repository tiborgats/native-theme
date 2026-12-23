#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
//! The showcase's self-tests (spec §13 T11): the real `eframe::App`, driven headlessly.

use egui_kittest::Harness;
use native_theme::AccessibilityPreferences;
use native_theme::icons::{IconSetChoice, default_icon_choice};
use native_theme_showcase_support::{Kind, capture};

use crate::{
    CliArgs,
    app::{App, ModeChoice, Page, Settings, ThemeChoice, effective_preferences},
    apply_cli_args,
};

/// A platform preset every platform offers (`native-theme/src/presets.rs`, `PRESET_INFOS`: it
/// names no platform), which the 0.8.0 model has a `Preset` of, so the Theme row and `--theme`
/// take it (`cli::theme_key`): the community presets of the 0.7.2 model are palettes in the
/// 0.8.0 one.
pub(crate) const TEST_PRESET: &str = "material-3";

/// The showcase under a named preset, never the desktop's theme (§13 T11), in a window of the
/// size `main` opens (the harness's own default is 800 × 600, `egui_kittest/src/builder.rs:34`).
pub(crate) fn open(theme: egui::Theme, cli: CliArgs) -> Harness<'static, App> {
    open_at(theme, cli, 1.0)
}

/// [`open`] at `pixels_per_point` physical pixels per point (the harness's own is 1,
/// `egui_kittest/src/builder.rs:35`).
fn open_at(theme: egui::Theme, cli: CliArgs, pixels_per_point: f32) -> Harness<'static, App> {
    Harness::builder()
        .with_context_setup(emoji_fallbacks)
        .with_theme(theme)
        .with_size(crate::WINDOW_SIZE)
        .with_pixels_per_point(pixels_per_point)
        .build_eframe(move |cc| {
            App::new(cc, &cli).expect("the showcase starts under a bundled preset")
        })
}

/// egui's two monochrome emoji faces, `NotoEmoji-Regular` and `emoji-icon-font`
/// (`epaint_default_fonts`'s `monochrome_emoji_fonts`), each with the tweak egui's own
/// `FontDefinitions::default` gives it (`epaint-0.37.0/src/text/font_definitions.rs`), asked in
/// that order for a character no installed face has: font providers, which an atlas's
/// `Context::set_fonts` keeps, and whose faces follow every installed face of the chain
/// (`epaint-0.37.0/src/text/font_provider.rs`, `FontProvider::font_for`). Test setup only: the
/// harness panics on a missing glyph (`egui_kittest-0.37.0/src/builder.rs`,
/// `missing_glyph_policy`), and the showcase itself keeps eframe's system font fallback.
fn emoji_fallbacks(ctx: &egui::Context) {
    for (name, bytes, scale) in [
        (
            "NotoEmoji-Regular",
            epaint_default_fonts::NOTO_EMOJI_REGULAR,
            0.81,
        ),
        ("emoji-icon-font", epaint_default_fonts::EMOJI_ICON, 0.90),
    ] {
        let data = egui::FontData::from_static(bytes).tweak(egui::FontTweak {
            scale,
            ..Default::default()
        });
        ctx.add_font_provider(std::sync::Arc::new(move |_: &egui::FallbackRequest<'_>| {
            Some(egui::FontInsert::new(name, data.clone(), Vec::new()))
        }));
    }
}

pub(crate) fn cli(pairs: &[(&str, &str)]) -> CliArgs {
    let mut cli = CliArgs::default();
    for (flag, value) in pairs {
        let value = Some((*value).to_string());
        match *flag {
            "--theme" => cli.theme = value,
            "--variant" => cli.variant = value,
            "--tab" => cli.tab = value,
            "--icon-set" => cli.icon_set = value,
            "--screenshot" => cli.screenshot = value,
            "--open-menu" => cli.open_menu = value,
            "--palette" => cli.palette = value,
            other => panic!("the tests do not pass {other}"),
        }
    }
    cli
}

/// Kinds only `page` records, one of which it always draws: seen, the page itself was drawn,
/// not only the chrome around it.
fn page_kinds(page: Page) -> &'static [&'static str] {
    match page {
        Page::Basic => &["Label (typography)"],
        Page::Buttons => &["button (enabled)"],
        Page::Selection => &["checkbox (unchecked)"],
        Page::Inputs => &["TextEdit (single line)"],
        Page::Range => &["Slider (horizontal)"],
        Page::Text => &["Label (wrapped)"],
        Page::Colour => &["ui.color_edit_button_srgba"],
        Page::Containers => &["card"],
        Page::Data => &["Table"],
        Page::Overlays => &["open window button"],
        // An icon the chosen set lacks is shown as absent (§10.4).
        Page::Icons => &["Image", "Image (absent)"],
        Page::ThemeMap => &["verdict filter"],
    }
}

/// Widget Info matches `mapping.toml`'s per-preset `exceptions` by preset key, so the key it is
/// handed is the preset's key — never the atlas's display name — and `default`'s the preset it
/// builds on.
///
/// No bundled row states an exception, so one is added to every row for the test preset: the
/// Widget tab of a hovered checkbox prints it only if the inspector is handed the key.
#[test]
fn widget_info_is_handed_the_preset_key() {
    let mut harness = open(egui::Theme::Light, cli(&[("--theme", TEST_PRESET)]));
    assert_eq!(harness.state().preset_key(), TEST_PRESET);
    assert_ne!(harness.state().preset_key(), harness.state().atlas.name());

    const WHY: &str = "an exception the test adds";
    let line = format!("on {TEST_PRESET}: {WHY}");
    if let Ok(manifest) = harness.state_mut().manifest.as_mut() {
        for row in &mut manifest.rows {
            row.exceptions
                .push((TEST_PRESET.to_string(), WHY.to_string()));
        }
    }
    harness.run_steps(4);
    let pos = centre_of(&harness, "checkbox (unchecked)");
    hover_and_settle(&mut harness, pos);
    assert_eq!(shown_kind(&harness), Some("checkbox (unchecked)"));
    assert!(
        harness.query_all_by_label_contains(&line).next().is_some(),
        "the Widget tab does not print {line:?}"
    );

    harness.state_mut().settings.theme = ThemeChoice::Default;
    let app = harness.state();
    assert_eq!(app.preset_key(), app.default_preset);
}

/// T11 (a): every page in both schemes lays out, paints shapes and tessellates, and what it
/// drew is that page's own content. `run_steps`, not `run`: the Range and Icons pages animate
/// and would exceed `run`'s step limit (`egui_kittest/src/lib.rs:356`, `:451`).
#[test]
fn every_page_renders() {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut harness = open(theme, cli(&[("--theme", TEST_PRESET)]));
        for page in Page::ALL {
            harness.state_mut().settings.page = page;
            harness.run_steps(4);
            let kinds = page_kinds(page);
            assert!(
                harness
                    .state()
                    .registry
                    .records()
                    .iter()
                    .any(|r| kinds.contains(&r.info.kind)),
                "{page:?} under {theme:?} drew none of {kinds:?}"
            );
            let shapes = harness.output().shapes.clone();
            assert!(
                !shapes.is_empty(),
                "{page:?} under {theme:?} painted nothing"
            );
            let ppp = harness.ctx.pixels_per_point();
            let primitives = harness.ctx.tessellate(shapes, ppp);
            assert!(
                !primitives.is_empty(),
                "{page:?} under {theme:?} tessellated to nothing"
            );
        }
    }
}

/// T11 (c), first rule of §10.4: a flag value the pickers do not offer is
/// reported and ignored (the iced showcase's `the_command_line_rejects_what_it_cannot_honour`,
/// `connectors/native-theme-iced/examples/showcase-iced.rs:20373`).
#[test]
fn the_command_line_rejects_what_it_cannot_honour() {
    let mut settings = Settings::for_tests();
    let before = settings.clone();
    apply_cli_args(&mut settings, &cli(&[("--variant", "sideways")]));
    assert_eq!(settings, before, "--variant sideways changed the settings");
    apply_cli_args(&mut settings, &cli(&[("--variant", "dark")]));
    assert_eq!(settings.mode, ModeChoice::Dark);
    apply_cli_args(&mut settings, &cli(&[("--variant", "system")]));
    assert_eq!(settings.mode, ModeChoice::System);

    let offered = native_theme::Preset::list_for_platform();
    let foreign = native_theme::Preset::ALL
        .iter()
        .map(|preset| preset.as_str())
        .find(|key| !offered.iter().any(|o| o.as_str() == *key))
        .expect("every bundled preset is offered on this platform");
    let before = settings.clone();
    apply_cli_args(&mut settings, &cli(&[("--theme", foreign)]));
    assert_eq!(
        settings, before,
        "--theme {foreign}, another platform's, changed the settings"
    );
    apply_cli_args(&mut settings, &cli(&[("--theme", "no-such-preset")]));
    assert_eq!(settings, before);
    apply_cli_args(&mut settings, &cli(&[("--theme", TEST_PRESET)]));
    assert_eq!(settings.theme, ThemeChoice::Preset(TEST_PRESET.to_string()));

    let before = settings.clone();
    apply_cli_args(&mut settings, &cli(&[("--icon-set", "no-such-icon-theme")]));
    assert_eq!(
        settings, before,
        "an icon theme that is not installed was accepted"
    );
    apply_cli_args(&mut settings, &cli(&[("--icon-set", "material")]));
    assert_eq!(settings.icon, IconSetChoice::Material);
    assert!(
        !settings.icon_follows_theme,
        "a command-line icon set is a pick"
    );
    apply_cli_args(&mut settings, &cli(&[("--icon-set", "default")]));
    assert!(
        settings.icon_follows_theme,
        "`--icon-set default` follows the theme again"
    );

    let before = settings.clone();
    apply_cli_args(&mut settings, &cli(&[("--tab", "no-such-page")]));
    assert_eq!(settings, before);
    apply_cli_args(&mut settings, &cli(&[("--tab", "icons")]));
    assert_eq!(settings.page, Page::Icons);
    apply_cli_args(&mut settings, &cli(&[("--tab", "basic")]));
    assert_eq!(settings.page, Page::Basic);
}

/// The Basic page is the first page and the one the showcase opens on, with no `--tab`: the
/// page the three showcases' captures are compared on.
#[test]
fn the_showcase_opens_on_the_basic_page() {
    assert_eq!(Page::ALL.first(), Some(&Page::Basic));
    assert_eq!(Page::from_key("basic"), Ok(Page::Basic));
    let mut settings = Settings::for_tests();
    assert_eq!(settings.page, Page::Basic);
    apply_cli_args(&mut settings, &cli(&[("--theme", TEST_PRESET)]));
    assert_eq!(
        settings.page,
        Page::Basic,
        "a flag other than --tab kept the page"
    );
    let harness = open_default();
    assert_eq!(harness.state().settings.page, Page::Basic);
}

/// The pages are in the order of the counterpart table in `docs/showcase-elements.toml`'s
/// header, under the labels its egui column gives them, and so are the View menu's page items;
/// each page's `--tab` key is its label as the header says: lower case, each space a `-`.
#[test]
fn the_pages_follow_the_counterpart_table() {
    let table = crate::elements::page_order(Kind::Egui).expect("the counterpart table reads");
    let labels: Vec<&str> = Page::ALL.iter().map(|page| page.label()).collect();
    assert_eq!(labels, table, "the page tabs against the counterpart table");
    for page in Page::ALL {
        assert_eq!(
            page.key(),
            page.label().to_lowercase().replace(' ', "-"),
            "{page:?}'s --tab key"
        );
    }
    let view: Vec<Page> = Action::MENUS
        .iter()
        .filter(|(menu, _)| *menu == "View")
        .flat_map(|(_, items)| items.iter().flatten())
        .filter_map(|action| match action {
            Action::ShowPage(page) => Some(*page),
            _ => None,
        })
        .collect();
    assert_eq!(
        view,
        Page::ALL,
        "the View menu's pages against the page tabs"
    );
}

/// T11 (c), second rule of §10.4: the icon choice follows the theme until the
/// user picks one, and again after a pick of `default` (the iced showcase's
/// `an_icon_choice_that_followed_the_preset_keeps_following_it`,
/// `connectors/native-theme-iced/examples/showcase-iced.rs:20316`). Following is
/// `default_icon_choice` of what the atlas reports per scheme — `breeze`, then
/// `breeze-dark`, where that theme is installed, else `system`
/// (`native-theme/src/icons.rs:1439-1458`), which then keeps following.
#[test]
fn an_icon_choice_that_followed_the_preset_keeps_following_it() -> Result<(), String> {
    let breeze = preset_atlas_on("kde-breeze", &Err("not read by the test".to_owned()))
        .map_err(|e| e.to_string())?;
    let follows = |scheme| default_icon_choice(breeze.icon_set(), breeze.icon_theme(scheme));
    let mut settings = Settings::for_tests();
    assert!(settings.icon_follows_theme);

    settings.theme_installed(&breeze, egui::Theme::Light);
    assert_eq!(settings.icon, follows(egui::Theme::Light));
    settings.theme_installed(&breeze, egui::Theme::Dark);
    assert_eq!(settings.icon, follows(egui::Theme::Dark));

    settings.pick_icon(Some(IconSetChoice::Material));
    settings.theme_installed(&breeze, egui::Theme::Light);
    assert_eq!(
        settings.icon,
        IconSetChoice::Material,
        "a pick stays chosen"
    );
    settings.pick_icon(Some(IconSetChoice::System));
    settings.theme_installed(&breeze, egui::Theme::Dark);
    assert_eq!(
        settings.icon,
        IconSetChoice::System,
        "a pick of system stays chosen"
    );

    settings.pick_icon(None);
    assert!(
        settings.icon_follows_theme,
        "a pick of default follows again"
    );
    settings.theme_installed(&breeze, egui::Theme::Light);
    assert_eq!(settings.icon, follows(egui::Theme::Light));
    Ok(())
}

/// The Step 4 ruling on Reduce motion: Preferences' switch off is no request, so an OS request
/// still stops the animations, as the gpui showcase's switch (native-theme-gpui
/// `forward_reduce_motion`) and the iced showcase's `motion_reduced` read it; the scale and the
/// two other flags are the user's where the user set them, and the OS's where not.
#[test]
fn reduce_motion_off_is_no_request() {
    let prefs = |scale, reduce_motion, high_contrast, reduce_transparency| {
        let mut prefs = AccessibilityPreferences::default();
        prefs.text_scaling_factor = scale;
        prefs.reduce_motion = reduce_motion;
        prefs.high_contrast = high_contrast;
        prefs.reduce_transparency = reduce_transparency;
        prefs
    };
    let os_on = prefs(1.25, true, true, true);
    let os_off = prefs(1.0, false, false, false);
    let user_off = prefs(1.5, false, false, false);
    let user_on = prefs(2.0, true, true, true);

    assert_eq!(
        effective_preferences(&os_on, Some(&user_off)),
        prefs(1.5, true, false, false),
        "the switch off keeps the OS's request; the rest is the user's"
    );
    assert_eq!(
        effective_preferences(&os_off, Some(&user_on)),
        prefs(2.0, true, true, true),
        "the switch on is a request; the rest is the user's"
    );
    assert_eq!(
        effective_preferences(&os_off, Some(&user_off)),
        prefs(1.5, false, false, false),
        "neither asks"
    );
    assert_eq!(effective_preferences(&os_on, None), os_on, "no override");
    assert_eq!(effective_preferences(&os_off, None), os_off, "no override");
}

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::{WINDOW_TITLE, chrome::Action, native_options};

/// The passes a test runs after an input: `Harness::run`'s own limit
/// (`egui_kittest/src/builder.rs:38`). The Basic page, the default one, shows a spinner, which
/// repaints on every pass (`egui/src/widgets/spinner.rs:39`), so `Harness::run`, which runs
/// until nothing asks for a repaint, never settles there.
const SETTLE: usize = 4;

fn open_default() -> Harness<'static, App> {
    open(egui::Theme::Light, cli(&[("--theme", TEST_PRESET)]))
}

/// A menu item's AccessKit label is its text and its shortcut text joined by a
/// space (`egui/src/atomics/atoms.rs:51-62`).
fn menu_item_label(ctx: &egui::Context, action: Action) -> String {
    match action.shortcut() {
        Some(shortcut) => format!(
            "{} {}",
            action.label(),
            crate::chrome::shortcut_text(ctx, &shortcut)
        ),
        None => action.label().to_string(),
    }
}

/// The Mode row's `ComboBox` opened and its row `mode` clicked.
fn pick_mode(harness: &mut Harness<'_, App>, mode: &str) {
    harness
        .get_by_role_and_label(Role::ComboBox, "Mode")
        .click();
    harness.run_steps(SETTLE);
    harness.get_by_label(mode).click();
    harness.run_steps(SETTLE);
}

/// T11 (b): the theme, mode and icon pickers install what they name.
#[test]
fn interactive_controls_respond() -> Result<(), String> {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let (other, other_name) = native_theme::Preset::list_for_platform()
        .into_iter()
        .map(|preset| (preset.as_str(), preset.display_name()))
        .find(|(key, _)| *key != TEST_PRESET)
        .ok_or("no second preset is offered on this platform")?;

    // The rows are the presets' display names, as the gpui showcase's (§10.4, parity item 1).
    harness
        .get_by_role_and_label(Role::ComboBox, "Theme")
        .click();
    harness.run_steps(SETTLE);
    harness.get_by_label(other_name).click();
    harness.run_steps(SETTLE);
    assert_eq!(
        harness.state().settings.theme,
        ThemeChoice::Preset(other.to_string())
    );
    assert_eq!(harness.state().atlas.name(), preset_name(other)?);

    pick_mode(&mut harness, "Dark");
    assert_eq!(harness.state().settings.mode, ModeChoice::Dark);
    assert_eq!(harness.ctx.theme(), egui::Theme::Dark);

    harness
        .get_by_role_and_label(Role::ComboBox, "Icon theme")
        .click();
    harness.run_steps(SETTLE);
    // A row's label is `IconSetChoice`'s `Display` (`native-theme/src/icons.rs:1355-1365`).
    // The list holds every installed freedesktop theme before the bundled sets, so the row may
    // lie below the popup's fold: scroll it into view first (`egui_kittest/src/node.rs:152`).
    harness.get_by_label("Material (bundled)").scroll_to_me();
    harness.run_steps(SETTLE);
    harness.get_by_label("Material (bundled)").click();
    harness.run_steps(SETTLE);
    assert_eq!(harness.state().settings.icon, IconSetChoice::Material);
    assert!(
        !harness.state().settings.icon_follows_theme,
        "a pick in the picker stays chosen"
    );
    Ok(())
}

/// §13.2: the OS draws the frame; the title carries the version.
#[test]
fn the_window_asks_for_the_os_frame() {
    let options = native_options(false);
    assert_eq!(options.viewport.decorations, Some(true));
    assert_eq!(options.viewport.title.as_deref(), Some(WINDOW_TITLE));
    assert!(WINDOW_TITLE.contains(env!("CARGO_PKG_VERSION")));
}

/// A capture opens at the default size and keeps none an earlier run stored: no persisted
/// window, and an app id no desktop stored a geometry for. A normal run asks for the same size.
#[test]
fn a_capture_opens_at_the_default_size() {
    for capturing in [false, true] {
        let options = native_options(capturing);
        assert_eq!(
            options.viewport.inner_size,
            Some(crate::WINDOW_SIZE),
            "capturing: {capturing}"
        );
        assert_eq!(options.persist_window, !capturing, "capturing: {capturing}");
        assert_eq!(
            options.viewport.app_id,
            capturing.then(|| capture::app_id(Kind::Egui)),
            "capturing: {capturing}"
        );
    }
    let args = |argv: &[&str]| CliArgs::parse(argv.iter().map(|a| (*a).to_string()));
    assert!(!args(&["--tab", "buttons"]).capturing());
    assert!(args(&["--capture", "--tab", "buttons"]).capturing());
    assert_eq!(
        args(&["--capture", "--tab", "buttons"]).tab.as_deref(),
        Some("buttons")
    );
    assert!(args(&["--screenshot", "out.png"]).capturing());
}

/// The showcase follows the OS theme in an interactive run only: a capture (`--capture`,
/// `--screenshot`) and a layout dump (`--dump-layout`) show the theme the run started with.
#[test]
fn only_an_interactive_run_follows_the_os() {
    let args = |argv: &[&str]| CliArgs::parse(argv.iter().map(|a| (*a).to_string()));
    assert!(
        args(&[]).follows_os(),
        "a run without flags does not follow the OS"
    );
    for argv in [
        &["--capture"][..],
        &["--screenshot", "p"],
        &["--dump-layout", "f"],
    ] {
        assert!(!args(argv).follows_os(), "{argv:?} follows the OS");
    }
}

/// §13.2: menu row above the toolbar; the side panel's rows, a separator, the
/// inspector's tabs; the status bar at the bottom; the page tabs above the page.
#[test]
fn the_chrome_is_where_the_layout_puts_it() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let menu_row = harness.get_by_role_and_label(Role::Button, "File").rect();
    let toolbar = harness
        .get_by_role_and_label(Role::Button, "Command Palette")
        .rect();
    assert!(
        menu_row.bottom() <= toolbar.top(),
        "the toolbar is not below the menu row"
    );

    let theme = harness
        .get_by_role_and_label(Role::ComboBox, "Theme")
        .rect();
    let palette = harness
        .get_by_role_and_label(Role::ComboBox, "Palette")
        .rect();
    let mode = harness.get_by_role_and_label(Role::ComboBox, "Mode").rect();
    let icon = harness
        .get_by_role_and_label(Role::ComboBox, "Icon theme")
        .rect();
    let widget_tab = harness.get_by_role_and_label(Role::Button, "Widget").rect();
    // The Theme menu's button carries the same label: the inspector's tab is the one recorded
    // as an inspector tab (`Id::accesskit_id`, `egui/src/id.rs:103`).
    let inspector_tabs: Vec<egui::accesskit::NodeId> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "Tab · Inspector")
        .map(|r| r.id.accesskit_id())
        .collect();
    let theme_tab = harness
        .query_all_by_role_and_label(Role::Button, "Theme")
        .find(|n| inspector_tabs.contains(&n.accesskit_node().locate().0))
        .expect("the inspector's Theme tab")
        .rect();
    // The Palette row between Theme and Mode, as the gpui showcase's.
    assert!(
        theme.bottom() <= palette.top()
            && palette.bottom() <= mode.top()
            && mode.bottom() <= icon.top()
    );
    // Each label sits above its control, as wide as its text, at the control's left edge; the
    // controls are as wide as the panel's content (parity item 1).
    let labels: Vec<egui::Rect> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "Label · theme setting")
        .map(|r| r.rect)
        .collect();
    assert_eq!(labels.len(), 4, "four setting labels: {labels:?}");
    let panel = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "Side panel")
        .map(|r| r.rect)
        .expect("the side panel records itself");
    for (label, control) in labels.iter().zip([theme, palette, mode, icon]) {
        assert!(
            label.bottom() <= control.top() && (label.left() - control.left()).abs() < 1.0,
            "label {label:?} is not above its control {control:?}"
        );
        assert!(
            label.width() < control.width() && control.width() > panel.width() * 0.8,
            "control {control:?} is not as wide as the panel {panel:?}"
        );
    }
    assert!(icon.bottom() <= widget_tab.top() && (widget_tab.top() - theme_tab.top()).abs() < 1.0);
    let separator = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "Separator · side panel")
        .map(|r| r.rect)
        .expect("the side panel records its separator");
    assert!(icon.bottom() <= separator.top() && separator.bottom() <= widget_tab.top());

    let window = harness.ctx.viewport_rect(); // `egui/src/context.rs:2921`
    let status = harness
        .get_by_role_and_label(Role::Button, "Toggle Side Panel")
        .rect();
    assert!(
        (status.bottom() - window.bottom()).abs() <= status.height(),
        "the status bar is not the window's bottom"
    );

    let tab = harness.get_by_role_and_label(Role::Button, "Icons").rect();
    let page_top = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "Central panel")
        .map(|r| r.rect.top())
        .expect("the central panel records itself");
    let first_item = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "button (enabled)")
        .map(|r| r.rect.top())
        .expect("the Buttons page records its first button");
    assert!(
        tab.top() >= page_top && tab.bottom() <= first_item,
        "the page tabs are not above the page"
    );
    // A tab in view: under TEST_PRESET the row of tabs runs past the panel, the Icons tab
    // behind the row's Pages button.
    harness
        .get_by_role_and_label(Role::Button, "Buttons")
        .click();
    harness.run_steps(2);
    assert_eq!(harness.state().settings.page, Page::Buttons);
}

/// The Basic page's column rule of the 0.8.0 theme `harness` installed in `theme`'s slot, with
/// egui's style of that scheme (`pages::basic::ColumnRule::of`).
fn column_rule(harness: &Harness<'_, App>, theme: egui::Theme) -> crate::pages::basic::ColumnRule {
    crate::pages::basic::ColumnRule::of(
        harness.state().atlas.resolved(theme),
        &harness.ctx.style_of(theme),
    )
}

/// M9x CI item 9, the controller's rulings (M9-166, and item 15(1) of the round 2-3 review):
/// the Basic page's column count holds the Segmented control's own width as egui laid it out,
/// so the control may reach into the section gap but keeps `layout.widget_gap` from the next
/// column's left edge, and in the last column may reach into the page's right margin but keeps
/// `layout.widget_gap` from the content panel's edge, under every bundled
/// preset at a text scale of 1 and of 2.25, the largest, where three columns, the old floor,
/// left it past the window under macos-monterey, macos-tahoe and ios-13; and the three Linux
/// platform presets, installed through the Theme row's path ([`open_page_under`]), keep their
/// columns at a text scale of 1: kde-breeze
/// and adwaita five, material-3 four (the window's own content width). It prints each preset's
/// count.
#[test]
fn the_column_count_holds_the_segmented_control() {
    let mut faults = Vec::new();
    for preset in native_theme::Preset::ALL.iter().map(|p| p.as_str()) {
        for scale in [1.0, 2.25] {
            let harness = open_page_scaled(Page::Basic, preset, scale);
            let rule = column_rule(&harness, egui::Theme::Light);
            let gap = rule.widget_gap;
            let places = harness.state().registry.places();
            let columns: Vec<egui::Rect> = places
                .iter()
                .filter(|(id, _)| id.starts_with("basic.column_"))
                .map(|(_, r)| *r)
                .collect();
            println!("egui {preset} at {scale}: {} columns", columns.len());
            let (Some(control), Some(page)) = (
                places.get("basic.segmented.control").copied(),
                places.get("basic.page").copied(),
            ) else {
                faults.push(format!("{preset} at {scale}: no segmented control or page"));
                continue;
            };
            let next = columns
                .iter()
                .map(|c| c.left())
                .filter(|x| *x > control.left() + 0.5)
                .fold(f32::INFINITY, f32::min);
            if next.is_finite() && control.right() > next - gap + 0.01 {
                faults.push(format!(
                    "{preset} at {scale}: the control's right edge {} is within \
                     layout.widget_gap {gap} of the next column at {next}",
                    control.right()
                ));
            }
            let margin = rule.margin;
            // A floating bar is drawn over the right margin, its groove wide.
            let floating = if rule.overlay { rule.groove } else { 0.0 };
            // Half a pixel: the page puts each column's left edge on a whole pixel
            // (`pages::basic::show`), the count's columns being exact.
            if !next.is_finite() && control.right() > page.right() + margin - floating - gap + 0.5 {
                faults.push(format!(
                    "{preset} at {scale}: the control in the last column ends at {}, within \
                     layout.widget_gap {gap} of the panel's edge or a floating bar {floating} \
                     wide, the page's {} and its {margin} margin",
                    control.right(),
                    page.right()
                ));
            }
        }
    }
    for (preset, want) in [("kde-breeze", 5), ("adwaita", 5), ("material-3", 4)] {
        let harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let laid = harness
            .state()
            .registry
            .places()
            .keys()
            .filter(|id| id.starts_with("basic.column_"))
            .count();
        if laid != want {
            faults.push(format!("{preset} at 1: {laid} columns, not {want}"));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// Each of the Basic page's arrangements, five columns to one, as the gpui and iced pages',
/// holds every group once, a column's groups in reading order (item 15(1) of the round 2-3
/// review: two and one columns where three do not hold the page's widest control).
#[test]
fn every_arrangement_holds_every_group_once_in_reading_order() {
    use crate::pages::basic::{FIVE, FOUR, GROUPS, ONE, THREE, TWO, arrangement};
    for (count, want) in [
        (5, &FIVE[..]),
        (4, &FOUR[..]),
        (3, &THREE[..]),
        (2, &TWO[..]),
        (1, &ONE[..]),
    ] {
        let laid = arrangement(count);
        assert_eq!(laid, want, "{count} columns");
        assert_eq!(laid.len(), count);
        for column in laid {
            assert!(
                column.windows(2).all(|w| w.first() < w.get(1)),
                "{count} columns: {column:?} is not in reading order"
            );
        }
        let mut all: Vec<usize> = laid.iter().flat_map(|c| c.iter().copied()).collect();
        all.sort_unstable();
        assert_eq!(
            all,
            (0..GROUPS.len()).collect::<Vec<_>>(),
            "{count} columns"
        );
    }
}

/// M9x CI item 9 (M9-166): the Basic Segmented control keeps its segments on one row, as the
/// platforms' segmented controls do, where its column is narrower than they are: under
/// macos-monterey at the largest text scale the showcase offers, 2.25, Day, Week and Month lie
/// at one y.
#[test]
fn the_segmented_control_keeps_its_segments_on_one_row() {
    let harness = open_scaled("macos-monterey", "basic", 2.25);
    let places = harness.state().registry.places();
    let ys: Vec<Option<f32>> = [
        "basic.segmented.day",
        "basic.segmented.week",
        "basic.segmented.month",
    ]
    .into_iter()
    .map(|id| places.get(id).map(|r| r.top()))
    .collect();
    assert!(
        ys.iter().all(|y| y.is_some() && *y == ys[0]),
        "the segments are not on one row: {ys:?}"
    );
}

/// M9x CI item E1 (M9-173): under a theme that states no `tab.tab(NONE).padding` across
/// (macos-tahoe's 0.8.0 theme), a page tab keeps egui's own button padding from each of its edges to its
/// label, as the connector's pair rule gives a side the theme leaves unstated
/// (native-theme-egui `src/convert.rs`, `to_button_padding`; `egui-0.37.0/src/style.rs:1568`), where
/// the showcase set the padding to the tab's line width and "Containers", about as wide as
/// `tab.tab(NONE).min_size[0]` 64, nearly touched its neighbours. Its galley lies at least that padding
/// inside the tab on both sides.
#[test]
fn a_page_tab_keeps_eguis_padding_where_the_theme_states_none() {
    use native_theme::{PartStated, WidgetState};
    let harness = open_scaled("macos-tahoe", "basic", 1.0);
    let stated = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .map(|r| r.tab.tab(WidgetState::NONE).stated);
    assert!(
        stated.is_some_and(|s| !s.intersects(PartStated::PADDING_LEFT | PartStated::PADDING_RIGHT)),
        "macos-tahoe states a tab padding across ({stated:?}), so this test proves nothing"
    );
    let own = egui::Style::default().spacing.button_padding.x;
    let label = "Containers";
    let tab = harness.get_by_role_and_label(Role::Button, label).rect();
    let galley = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == label && tab.contains(text.pos) => {
                // The glyphs' extent: a button's galley can be laid out the button's width.
                Some(text.visual_bounding_rect())
            }
            _ => None,
        })
        .expect("the tab paints its label");
    let (left, right) = (galley.left() - tab.left(), tab.right() - galley.right());
    assert!(
        left + 0.01 >= own && right + 0.01 >= own,
        "{label}: its label {galley:?} is {left} and {right} from the edges of its tab {tab:?}, \
         under egui's padding {own}"
    );
}

/// Parity items 14 to 16: the status bar is the toggle, the environment as one line joined by
/// " · " naming the preset by its key, and the shown info's title flush right.
#[test]
fn the_status_bar_reads_as_the_gpui_showcases() {
    // A `Label`'s text is its AccessKit value (`egui/src/response.rs:962-964`).
    let environment_line = |harness: &Harness<'_, App>| {
        harness
            .query_all(By::new().predicate(|n| {
                n.value()
                    .is_some_and(|v| v.contains(" · ") && v.contains(TEST_PRESET))
            }))
            .filter_map(|n| n.accesskit_node().value())
            .next()
            .expect("one environment line")
    };
    let mut harness = open_page(Page::Buttons, egui::Theme::Light);
    let pos = centre_of(&harness, "button (enabled)");
    hover_and_settle(&mut harness, pos);
    let records = harness.state().registry.records();
    let rect_of = |kind: &str| {
        records
            .iter()
            .find(|r| r.info.kind == kind)
            .map(|r| r.rect)
            .unwrap_or_else(|| panic!("no {kind} record"))
    };
    // Selected while the panel shows; with its icon, or labelled where the set has none.
    let toggle_kind = [
        "Button · Ghost, icon, selected",
        "Button · Ghost, labelled, selected",
    ]
    .into_iter()
    .find(|kind| records.iter().any(|r| r.info.kind == *kind))
    .unwrap_or("a selected side-panel toggle");
    let (bar, toggle, environment, title) = (
        rect_of("Status bar"),
        rect_of(toggle_kind),
        rect_of("Label · environment"),
        rect_of("Label · shown info"),
    );
    assert!(toggle.right() <= environment.left() && environment.right() <= title.left());
    assert!(
        (bar.right() - title.right()).abs() <= bar.height(),
        "the title {title:?} is not flush right in {bar:?}"
    );
    let line = environment_line(&harness);
    assert!(
        line.contains(&format!("{TEST_PRESET} light")),
        "the preset is not named by its key: {line}"
    );
}

/// Parity item 9: the page tabs' menu lists every page, the current one selected, and its item
/// shows the page it names, as gpui-component's tab-bar menu does.
#[test]
fn the_page_menu_lists_and_shows_every_page() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    harness.get_by_role_and_label(Role::Button, "Pages").click();
    harness.run_steps(SETTLE);
    let ids: Vec<egui::accesskit::NodeId> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "Menu item · Pages")
        .map(|r| r.id.accesskit_id())
        .collect();
    assert_eq!(ids.len(), Page::ALL.len(), "the menu lists every page");
    let selected: Vec<String> = harness
        // egui gives a selected button AccessKit's `toggled` (`egui/src/response.rs:975-976`).
        .query_all(By::new().predicate(|n| n.toggled() == Some(egui::accesskit::Toggled::True)))
        .filter(|n| ids.contains(&n.accesskit_node().locate().0))
        .filter_map(|n| n.accesskit_node().label())
        .collect();
    assert_eq!(selected, vec![Page::Basic.label().to_string()]);
    let item = harness
        .query_all_by_label(Page::ThemeMap.label())
        .find(|n| ids.contains(&n.accesskit_node().locate().0))
        .expect("the menu's Theme Map item");
    item.click();
    harness.run_steps(2);
    assert_eq!(harness.state().settings.page, Page::ThemeMap);
}

/// The Containers page's `ui.place` and `ui.put` labels each stand in a room as wide as they
/// are: their texts do not overlap.
#[test]
fn the_placed_and_the_put_labels_do_not_overlap() -> Result<(), String> {
    let mut harness = open_page_under(Page::Containers, egui::Theme::Light, "kde-breeze");
    // a window tall enough to show the page's layouts
    harness.set_size(egui::vec2(crate::WINDOW_SIZE.x, 4.0 * crate::WINDOW_SIZE.y));
    harness.run_steps(4);
    let text_at = |words: &str| -> Result<egui::Rect, String> {
        harness
            .output()
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.job.text == words => {
                    Some(egui::Rect::from_min_size(text.pos, text.galley.size()))
                }
                _ => None,
            })
            .ok_or_else(|| format!("no {words} painted"))
    };
    let (placed, put) = (text_at("ui.place")?, text_at("ui.put")?);
    assert!(
        !placed.intersects(put),
        "ui.place {placed:?} overlaps ui.put {put:?}"
    );
    Ok(())
}

/// The Containers page's side bar, shorter than its rows, opened under kde-breeze light, whose
/// scroll bar handle is another in a view without the focus, and the centre of its `Documents`
/// row's words (its node has no place of its own) and the side bar's width. At a text-scaling
/// factor of 1.5 the rows' text is what makes them taller than the side bar's 128 points
/// (egui's `Resize` default height), whatever icons the host has: without them, at 1, the rows
/// fit it.
fn side_bar_harness() -> Result<(Harness<'static, App>, egui::Pos2, f32), String> {
    let mut harness = open_page_scaled(Page::Containers, "kde-breeze", 1.5);
    // a window tall enough to show the page's layouts
    harness.set_size(egui::vec2(crate::WINDOW_SIZE.x, 4.0 * crate::WINDOW_SIZE.y));
    harness.run_steps(SETTLE);
    let row = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.job.text == "Documents" => {
                Some(egui::Rect::from_min_size(text.pos, text.galley.size()).center())
            }
            _ => None,
        })
        .ok_or("no Documents painted")?;
    let width = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .and_then(|r| r.sidebar.width)
        .ok_or("kde-breeze states no side bar width")?;
    Ok((harness, row, width))
}

/// The side bar's scroll bar as drawn: the groove and the handle `native_scroll` paints in the
/// side bar, beside `row` and less than `width` right of it, and the handle's fill.
fn side_bar_scroll_bar(
    harness: &Harness<'_, App>,
    row: egui::Pos2,
    width: f32,
) -> Result<(egui::Rect, egui::Color32), String> {
    let found: Vec<(egui::Rect, egui::Color32)> = box_pairs(harness)
        .filter(|[(groove, _), (thumb, _)]| {
            groove.left() > row.x
                && groove.left() < row.x + width
                && groove.y_range().contains(row.y)
                && groove.contains_rect(*thumb)
                && thumb.height() < groove.height()
        })
        .map(|[(groove, _), (_, fill)]| (groove, fill))
        .collect();
    match found.as_slice() {
        [one] => Ok(*one),
        _ => {
            let records = harness.state().registry.records();
            let rect = |kind: &str| records.iter().find(|r| r.info.kind == kind).map(|r| r.rect);
            Err(format!(
                "the side bar's scroll bars are {found:?}: its rows {:?} in a panel {:?}",
                rect("Sidebar"),
                rect("side bar panel")
            ))
        }
    }
}

/// The Containers page's side bar has its scroll bar drawn focused while it has the focus: its
/// handle is drawn in `scrollbar.thumb`'s fill of a view without the focus at the start, in
/// that of a view with it after a click on a row gives the side bar the focus, and without it
/// again after a Tab on takes it away.
#[test]
fn the_side_bars_scroll_bar_follows_its_focus() -> Result<(), String> {
    use native_theme::WidgetState;
    let (mut harness, row, width) = side_bar_harness()?;
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?;
    let thumb = |state| {
        let query =
            native_theme::StyleQuery::new(state).orientation(native_theme::Orientation::Vertical);
        crate::demo::drawn_fill(&r.scrollbar.thumb(query))
            .ok_or_else(|| format!("no thumb fill in {state:?}"))
    };
    let (focused, unfocused) = (
        thumb(WidgetState::NONE)?,
        thumb(WidgetState::UNFOCUSED_VIEW)?,
    );
    assert_ne!(focused, unfocused, "or the test proves nothing");
    // the handle's colours fade as the theme states
    const FADED: usize = 60;
    assert!(!harness.state().demo_state.sidebar_focused, "at the start");
    assert_eq!(
        side_bar_scroll_bar(&harness, row, width)?.1,
        unfocused,
        "at the start"
    );
    harness.hover_at(row);
    harness.step();
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: row,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
    harness.run_steps(FADED);
    let state = &harness.state().demo_state;
    assert_eq!(state.sidebar_page, 1, "the row clicked is not chosen");
    assert!(state.sidebar_focused, "after a click on a row");
    assert_eq!(
        side_bar_scroll_bar(&harness, row, width)?.1,
        focused,
        "after a click on a row"
    );
    harness.key_press(egui::Key::Tab);
    harness.run_steps(FADED);
    assert!(
        !harness.state().demo_state.sidebar_focused,
        "after a Tab on"
    );
    assert_eq!(
        side_bar_scroll_bar(&harness, row, width)?.1,
        unfocused,
        "after a Tab on"
    );
    Ok(())
}

/// A press on the Containers page side bar's scroll bar gives the side bar the focus, as one on
/// the Basic list's does (`native_theme_egui::scroll_bar_focuses_view`, kde-more.md K212), and
/// the side bar keeps it through the release; the page shown stays the first.
#[test]
fn a_press_on_the_side_bars_scroll_bar_focuses_it() -> Result<(), String> {
    let (mut harness, row, width) = side_bar_harness()?;
    let (groove, _) = side_bar_scroll_bar(&harness, row, width)?;
    let at = egui::pos2(groove.center().x, groove.bottom() - 1.0);
    harness.hover_at(at);
    harness.step();
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
        assert!(
            harness.state().demo_state.sidebar_focused,
            "pressed {pressed}"
        );
    }
    harness.run_steps(SETTLE);
    let state = &harness.state().demo_state;
    assert!(state.sidebar_focused, "after the release");
    assert_eq!(state.sidebar_page, 0, "a press on the bar chooses no row");
    Ok(())
}

/// The showcase's toolbar buttons (`demo::toolbar_button`, `demo::disabled_toolbar_button`) in
/// `in_tool_margin` keep the height `in_tool_margin` leaves them, each as tall as the widgets
/// crate's tool button beside it, an icon of `toolbar.button_icon(NONE).size` in each, in a
/// `Role::Toolbar` row that makes a button 48 tall, more than an icon and its padding need: under
/// kde-breeze, which states a tool button margin, its frame 32 high round the 22 px icon, its box
/// 34 (kde-more.md K149), centred in the row, not stretched to it (K266), 8 below the row's top
/// and 8 above its bottom, the 7 the box leaves and the margin's 1; under windows-11,
/// material-3 and macos-monterey, which state none, its own height, the icon, the scope's
/// `button_padding.y` and its resting border at each side, as egui frames a button, centred in the
/// row, the odd point below as under kde-breeze (K266; the same rule as gpui's tool bar now
/// centres by, for every preset until 0.8.4 measures the other platforms), not the row's height.
#[test]
fn a_showcase_toolbar_button_keeps_its_tool_margins_height() -> Result<(), String> {
    use native_theme_egui::{Role, RoleVariant};
    use native_theme_egui_widgets::button::{Button, ButtonKind, in_tool_margin};
    for preset in ["kde-breeze", "windows-11", "material-3", "macos-monterey"] {
        let harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let atlas = harness.state().atlas.clone();
        let r = atlas
            .resolved(egui::Theme::Light)
            .ok_or("no 0.8.0 theme installed")?;
        let size = crate::demo::tool_icon_size(Some(r)).ok_or("no toolbar icon size")?;
        let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [size, size]);
        let icon = || egui::Image::from_texture(sized);
        let ctx = egui::Context::default();
        atlas.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        let row = 48.0;
        let mut got = Vec::new();
        let mut framed = 0.0;
        let mut reg = crate::demo::Registry::default();
        // the second pass, whose layout the first settled
        for _ in 0..2 {
            got.clear();
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                for variant in [RoleVariant::Normal, RoleVariant::Disabled] {
                    let mut rects = None;
                    crate::demo::scoped(&mut reg, ui, Role::Toolbar, variant, "bar", |ui| {
                        let padding = ui.spacing().button_padding.y;
                        let border = ui.visuals().widgets.inactive.bg_stroke.width;
                        framed = size + 2.0 * (padding.round() + (-border).round() + border);
                        ui.spacing_mut().interact_size.y = row;
                        let bar = ui.horizontal(|ui| {
                            let own = in_tool_margin(ui, |ui| {
                                if variant == RoleVariant::Normal {
                                    crate::demo::toolbar_button(ui, Some(r));
                                } else {
                                    crate::demo::disabled_toolbar_button(ui, Some(r));
                                }
                                ui.add(egui::Button::new(icon()).frame_when_inactive(false))
                            });
                            let tool = ui.add(Button::new(icon()).kind(ButtonKind::Tool));
                            (own.rect, tool.rect)
                        });
                        rects = Some((bar.response.rect, bar.inner));
                        bar.response
                    });
                    if let Some((bar, inner)) = rects {
                        got.push((variant, bar, inner));
                    }
                }
            });
            out.textures_delta.clear();
        }
        assert_eq!(got.len(), 2, "{preset}: both rows drawn");
        for (variant, bar, (own, tool)) in got {
            let at = format!("{preset}, {variant:?}: {own:?} {tool:?} {bar:?}");
            assert_eq!(own.height(), tool.height(), "{at}");
            assert_eq!(bar.height(), row, "{at}");
            if preset == "kde-breeze" {
                let (above, below) = (own.top() - bar.top(), bar.bottom() - own.bottom());
                assert_eq!(size, 22.0, "{at}");
                assert_eq!(own.height() + 2.0, 34.0, "{at}");
                assert_eq!((above, below), (8.0, 8.0), "{at}");
            } else {
                assert_eq!(own.height(), framed, "{at}: icon {size}");
                assert!(
                    (own.center().y - bar.center().y).abs() <= 0.5,
                    "{at}: centred"
                );
            }
        }
    }
    Ok(())
}

/// The page tabs' menu marks the page shown as a menu marks a checked item, by its check box,
/// not by a fill (the comparison with Breeze, its layout part): under kde-breeze the current
/// page's item is filled as another page's, every item is a check box item, and the page shown
/// is the one checked.
#[test]
fn the_page_menu_checks_the_page_shown() -> Result<(), String> {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    harness.run_steps(SETTLE);
    harness.get_by_role_and_label(Role::Button, "Pages").click();
    harness.run_steps(SETTLE);
    // the items in `Page::ALL`'s order
    let item_rect = |page: Page| -> Result<egui::Rect, String> {
        let at = Page::ALL.iter().position(|p| *p == page).ok_or("no page")?;
        harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == "Menu item · Pages")
            .nth(at)
            .map(|r| r.rect)
            .ok_or_else(|| format!("no item {}", page.label()))
    };
    let fills = |rect: egui::Rect| -> Vec<egui::Color32> {
        harness
            .output()
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Rect(r) if near_rect(r.rect, rect) => Some(r.fill),
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        fills(item_rect(Page::Basic)?),
        fills(item_rect(Page::Buttons)?),
        "the page shown is filled as another"
    );
    // each item a check box item, the page shown the one checked
    let checked: Vec<(String, bool)> = harness
        .query_all(By::new().role(egui::accesskit::Role::MenuItemCheckBox))
        .filter_map(|n| {
            let node = n.accesskit_node();
            let on = node.toggled() == Some(egui::accesskit::Toggled::True);
            node.label().map(|label| (label, on))
        })
        .collect();
    assert_eq!(checked.len(), Page::ALL.len(), "{checked:?}");
    assert_eq!(
        checked
            .iter()
            .filter(|(_, on)| *on)
            .map(|(label, _)| label.as_str())
            .collect::<Vec<_>>(),
        [Page::Basic.label()],
        "{checked:?}"
    );
    Ok(())
}

/// The side-panel toggle while the panel is open is checked (0.8.0 spec §10, rule 0a): under
/// kde-breeze, which states the flat button's checked fill, it is painted in
/// `button.body(CHECKED; variant=Flat).fill`, not in the flat button's pressed fill, and its
/// Widget Info routes that home to the call that paints it.
#[test]
fn the_open_side_panels_toggle_is_painted_checked() -> Result<(), String> {
    use native_theme::{ButtonQuery, WidgetState};
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    harness.run_steps(SETTLE);
    assert!(
        harness.state().side_panel_visible,
        "the side panel opens shown"
    );
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme is installed")?;
    let flat = |state| ButtonQuery::flat().with_state(state);
    let checked = crate::demo::drawn_state_fill(&r.button.body(flat(WidgetState::CHECKED)))
        .ok_or("kde-breeze states no checked flat fill")?;
    let pressed = crate::demo::drawn_state_fill(&r.button.body(flat(WidgetState::PRESSED)));
    assert_ne!(
        Some(checked),
        pressed,
        "the two fills are one, so this proves nothing"
    );
    let rect = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|record| record.info.element.as_deref() == Some("chrome.status_bar.toggle"))
        .map(|record| record.rect)
        .ok_or("the toggle records nothing")?;
    let fills: Vec<egui::Color32> = harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) if shape.rect == rect => Some(shape.fill),
            _ => None,
        })
        .collect();
    assert_eq!(fills, [checked], "the toggle's frame at {rect:?}");
    let manifest = Manifest::parse(MANIFEST)?;
    let how = crate::info::listed_how(
        &manifest,
        "chrome.status_bar.toggle",
        "button.body(CHECKED).fill",
        &[],
    );
    assert!(how.contains("Button::ui"), "{how}");
    Ok(())
}

/// The open side panel's toggle names the checked fill it is drawn in at its own home: under
/// kde-breeze light its Widget Info row `button.body(CHECKED).fill` shows the push button's
/// checked fill, which differs from the flat button's it is painted in, so a line names
/// `button.body(CHECKED; variant=Flat).fill` with the theme's value, as the gpui showcase's does.
#[test]
fn the_open_toggle_names_the_checked_fill_it_is_drawn_in() -> Result<(), String> {
    use native_theme::{ButtonQuery, Paint, WidgetState};
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    harness.run_steps(SETTLE);
    assert!(
        harness.state().side_panel_visible,
        "the side panel opens shown"
    );
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme is installed")?
        .clone();
    let flat = r
        .button
        .body(ButtonQuery::flat().with_state(WidgetState::CHECKED))
        .fill;
    let push = r.button.body(WidgetState::CHECKED).fill;
    let Paint::Solid(colour) = flat else {
        return Err(format!(
            "kde-breeze states no solid checked flat fill: {flat:?}"
        ));
    };
    assert_ne!(
        push, flat,
        "the push and the flat checked fills are one, so this proves nothing"
    );
    let named = format!("button.body(CHECKED; variant=Flat).fill {colour}");
    assert!(
        every_record_notes(&harness, "chrome.status_bar.toggle", &[&named]),
        "no line of the toggle's info names {named:?}: {:?}",
        element_notes(&harness, "chrome.status_bar.toggle")
    );
    Ok(())
}

/// The flat buttons' push button's hovered and pressed outlines (the side-panel toggle, the Pages
/// menu button) are routed not drawn, naming the flat button's homes drawn in their place, not
/// the push button's row of `mapping.toml`: the ones `native_theme_egui::flat_button` lays over
/// the menu button's scope per call, and the ones the widgets crate's flat button draws the
/// toggle in.
#[test]
fn the_flat_buttons_outlines_route_to_the_flat_button() -> Result<(), String> {
    let manifest = Manifest::parse(MANIFEST)?;
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::Button,
        RoleVariant::Normal,
    )];
    for (element, by) in [
        ("chrome.status_bar.toggle", "button.rs, Button::ui"),
        ("chrome.page_tabs.menu", "flat_button"),
    ] {
        for (home, drawn) in [
            (
                "button.body(HOVER).stroke.color",
                "button.body(HOVER; variant=Flat).stroke.color",
            ),
            (
                "button.body(PRESSED).stroke.color",
                "button.body(PRESSED; variant=Flat).stroke.color",
            ),
        ] {
            let how = crate::info::listed_how(&manifest, element, home, &seams);
            assert!(
                how.starts_with("not drawn") && how.contains(drawn) && how.contains(by),
                "{element} {home}: {how}"
            );
        }
    }
    Ok(())
}

/// The push button's checked fill and label on the side-panel toggle are routed not drawn, naming
/// the flat button's checked homes the widgets crate's flat button draws in their place, and that
/// holds: on every preset in both schemes, each stated for the push button alone (`variant =
/// "standard"`) in two colours in turn moves none of the open toggle's colours in any state the
/// widget asks (`pages::basic::toggle_on_at` on the flat query, as `Look::of` reads it).
#[test]
fn the_toggles_push_checked_homes_move_nothing_it_draws() -> Result<(), String> {
    use native_theme::{Preset, Theme, ThemeContext, ThemePatch, WidgetState};
    use native_theme_showcase_support::patch::home_patch_toml;
    let manifest = Manifest::parse(MANIFEST)?;
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::Button,
        RoleVariant::Normal,
    )];
    let homes = [
        (
            "button.body(CHECKED).fill",
            "button.body(CHECKED; variant=Flat).fill",
        ),
        (
            "button.label(CHECKED).color",
            "button.label(CHECKED; variant=Flat).color",
        ),
    ];
    for (home, drawn) in homes {
        let how = crate::info::listed_how(&manifest, "chrome.status_bar.toggle", home, &seams);
        assert!(
            how.starts_with("not drawn") && how.contains(drawn),
            "{home}: {how}"
        );
    }
    let patched = |r: &native_theme::ResolvedTheme, home: &str, colour: &str| {
        let toml = home_patch_toml(home, colour).ok_or(format!("no patch states {home}"))?;
        let patch = ThemePatch::from_toml(&toml).map_err(|e| format!("{home}: {e}"))?;
        let mut r = r.clone();
        r.apply_patch(&patch);
        Ok::<_, String>(r)
    };
    let mut faults = Vec::new();
    for &preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(preset).resolve(&context);
            for (home, _) in homes {
                let standard = home.replacen(").", "; variant=Standard).", 1);
                let one = patched(&r, &standard, "#13579b")?;
                let other = patched(&r, &standard, "#2468ac")?;
                for state in [
                    WidgetState::NONE,
                    WidgetState::HOVER,
                    WidgetState::HOVER | WidgetState::PRESSED,
                    WidgetState::FOCUS_VISIBLE,
                    WidgetState::FOCUSED,
                ] {
                    let query =
                        native_theme::ButtonQuery::flat().with_state(state | WidgetState::CHECKED);
                    if crate::pages::basic::toggle_on_at(Some(&one), query)
                        != crate::pages::basic::toggle_on_at(Some(&other), query)
                    {
                        faults.push(format!(
                            "{preset:?} {context:?} {state:?}: {standard} moves it"
                        ));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// What the routes of the push button's hovered and pressed fill, label and outline on a flat
/// button claim, "not drawn" ([`crate::info::FLAT_PUSH_FILL`], [`crate::info::FLAT_PUSH_LABEL`],
/// [`crate::info::FLAT_PUSH_EDGE`]), holds: `native_theme_egui::flat_button` gives the hovered and active
/// entries the same values whatever the scope held there before, and on every preset in both
/// schemes, each of those homes stated for the push button alone (`variant = "standard"`, as a
/// rule naming no variant answers the flat button's query too) in two colours in turn moves
/// neither entry; each flat button's own home, stated so, moves one on some preset.
#[test]
fn a_flat_button_reads_none_of_the_push_buttons_states() -> Result<(), String> {
    use native_theme::{Preset, Theme, ThemeContext, ThemePatch};
    use native_theme_showcase_support::patch::home_patch_toml;
    let homes = [
        "button.body(HOVER).fill",
        "button.body(PRESSED).fill",
        "button.label(HOVER).color",
        "button.label(PRESSED).color",
        "button.body(HOVER).stroke.color",
        "button.body(PRESSED).stroke.color",
    ];
    let entries = |r: &native_theme::ResolvedTheme, dark: bool, seed: egui::Color32| {
        let (mut visuals, scheme) = if dark {
            (egui::Visuals::dark(), egui::Theme::Dark)
        } else {
            (egui::Visuals::light(), egui::Theme::Light)
        };
        for entry in [&mut visuals.widgets.hovered, &mut visuals.widgets.active] {
            entry.weak_bg_fill = seed;
            entry.fg_stroke.color = seed;
            entry.bg_stroke = egui::Stroke::new(1.0, seed);
        }
        let _notes = native_theme_egui::flat_button(r, scheme, &mut visuals);
        (visuals.widgets.hovered, visuals.widgets.active)
    };
    let patched = |r: &native_theme::ResolvedTheme, home: &str, colour: &str| {
        let toml = home_patch_toml(home, colour).ok_or(format!("no patch states {home}"))?;
        let patch = ThemePatch::from_toml(&toml).map_err(|e| format!("{home}: {e}"))?;
        let mut r = r.clone();
        r.apply_patch(&patch);
        Ok::<_, String>(r)
    };
    let mut faults = Vec::new();
    let mut flat_moved = BTreeSet::new();
    for &preset in Preset::ALL {
        for (dark, context) in [(false, ThemeContext::light()), (true, ThemeContext::dark())] {
            let r = Theme::preset(preset).resolve(&context);
            let red = entries(&r, dark, egui::Color32::RED);
            if red != entries(&r, dark, egui::Color32::BLUE) {
                faults.push(format!(
                    "{preset:?} (dark: {dark}): the scope's state entries show"
                ));
            }
            for home in homes {
                let moves = |at: &str| -> Result<bool, String> {
                    let one = entries(&patched(&r, at, "#13579b")?, dark, egui::Color32::RED);
                    let other = entries(&patched(&r, at, "#2468ac")?, dark, egui::Color32::RED);
                    Ok(one != other)
                };
                let standard = home.replacen(").", "; variant=Standard).", 1);
                if moves(&standard)? {
                    faults.push(format!(
                        "{preset:?} (dark: {dark}): {standard} moves the drawing"
                    ));
                }
                if moves(&home.replacen(").", "; variant=Flat).", 1))? {
                    flat_moved.insert(home);
                }
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    // The flat homes move the entries somewhere, so the test can see a move.
    assert_eq!(flat_moved.len(), homes.len(), "only {flat_moved:?} moved");
    Ok(())
}

/// The `mapping.toml` rows of one 0.7.2 leaf whose homes egui draws in different
/// `visuals.widgets` entries route each home to its own entry's sink: `button.hover_border_color`'s
/// pressed home to the `active` stroke, its hovered one to the `hovered` stroke, in Widget Info's
/// listed rows as in its route line.
#[test]
fn a_rows_route_is_the_sink_of_the_home_asked() -> Result<(), String> {
    let manifest = Manifest::parse(MANIFEST)?;
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::Button,
        RoleVariant::Normal,
    )];
    for (home, sink) in [
        (
            "button.body(HOVER).stroke.color",
            "visuals.widgets.hovered.bg_stroke.color",
        ),
        (
            "button.body(PRESSED).stroke.color",
            "visuals.widgets.active.bg_stroke.color",
        ),
    ] {
        let row = manifest
            .rows
            .iter()
            .find(|r| r.home == home)
            .ok_or(format!("mapping.toml has no {home} row"))?;
        assert!(
            row.leaves.iter().any(|l| l == "button.hover_border_color"),
            "{home}: {:?}",
            row.leaves
        );
        let how = crate::info::how_line(&manifest, home, &seams);
        assert!(how.contains(sink), "{home}: {how}");
        let listed = crate::info::manifest_rows(
            row,
            (
                &crate::info::InfoTheme::new(
                    native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
                        .resolve(&native_theme::ThemeContext::light()),
                )?,
                "kde-breeze",
            ),
            &crate::info::as_stated,
            &seams,
        );
        let line = listed
            .iter()
            .find(|r| r.leaf == home)
            .map(|r| r.how.clone())
            .ok_or_else(|| format!("{home} is not listed"))?;
        assert!(line.contains(sink), "{home}: {line}");
    }
    Ok(())
}

/// The fills of the frames painted on the side-panel toggle's rect.
fn toggle_frame_fills(harness: &Harness<'_, App>) -> Result<Vec<egui::Color32>, String> {
    let rect = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|record| record.info.element.as_deref() == Some("chrome.status_bar.toggle"))
        .map(|record| record.rect)
        .ok_or("the toggle records nothing")?;
    Ok(harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) if shape.rect == rect => Some(shape.fill),
            _ => None,
        })
        .collect())
}

/// The open side panel's toggle under kde-breeze light, which states the flat button's checked
/// outline (`button.body(CHECKED; variant=Flat).stroke`, ButtonText's frame pen), is outlined
/// in it, not left unframed as the flat button at rest.
#[test]
fn the_open_toggle_is_outlined_in_the_checked_flat_pen() -> Result<(), String> {
    use native_theme::{ButtonQuery, WidgetState};
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    harness.run_steps(SETTLE);
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme is installed")?;
    let pen = crate::demo::state_pen(
        &r.button
            .body(ButtonQuery::flat().with_state(WidgetState::CHECKED)),
    )
    .ok_or("kde-breeze states no checked flat outline")?;
    assert!(pen.width > 0.0 && pen.color.a() > 0, "{pen:?}");
    let rect = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|record| record.info.element.as_deref() == Some("chrome.status_bar.toggle"))
        .map(|record| record.rect)
        .ok_or("the toggle records nothing")?;
    let strokes: Vec<egui::Stroke> = harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) if shape.rect == rect => Some(shape.stroke),
            _ => None,
        })
        .collect();
    assert_eq!(strokes, [pen], "the toggle's frame at {rect:?}");
    Ok(())
}

/// The Basic page's primary button is outlined at rest in the pen the theme states for the
/// primary variant, `button.body(NONE; variant=Primary).stroke`, not in the push button's, and
/// its Widget Info routes that home to the call that draws it.
#[test]
fn the_primary_button_is_outlined_in_its_own_pen() -> Result<(), String> {
    use native_theme::{
        ButtonRule, ButtonVariant, Color, PartPatch, Stroke, ThemePatch, WidgetState,
    };
    let magenta = Color::new(1.0, 0.0, 1.0, 1.0);
    let patch = |_: &native_theme::ResolvedTheme| {
        Some(
            ThemePatch::new().button(
                ButtonRule::new()
                    .variant(ButtonVariant::Primary)
                    .states(WidgetState::NONE)
                    .body(PartPatch::new().stroke(Stroke::uniform(1.0, magenta))),
            ),
        )
    };
    let (mut harness, _) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", patch)?;
    harness.run_steps(SETTLE);
    let rect = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|record| record.info.element.as_deref() == Some("basic.buttons.primary"))
        .map(|record| record.rect)
        .ok_or("the primary button records nothing")?;
    let pen = egui::Stroke::new(1.0, native_theme_egui::to_color32(magenta));
    let strokes: Vec<egui::Stroke> = harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) if shape.rect == rect => Some(shape.stroke),
            _ => None,
        })
        .collect();
    assert_eq!(strokes, [pen], "the primary button's frame at {rect:?}");
    let manifest = Manifest::parse(MANIFEST)?;
    let how = crate::info::listed_how(
        &manifest,
        "basic.buttons.primary",
        "button.body(NONE; variant=Primary).stroke.color",
        &[],
    );
    assert!(
        how.contains("ButtonKind::Primary") && how.contains("this home's at rest"),
        "{how}"
    );
    Ok(())
}

/// The side-panel toggle's icon takes the colour the theme states for the flat button's icon
/// in the state it is in, `button.icon(CHECKED; variant=Flat).color` while on and
/// `button.icon(NONE; variant=Flat).color` while off; kde-breeze states none, and the icon is
/// not lettered in the checked label's colour. While on and pressed or hovered, where a rule
/// states the checked colour, the theme's answer for `(CHECKED | PRESSED)` or `(CHECKED |
/// HOVER)` (N26); where only the resting one is stated, it holds in every state.
#[test]
fn the_toggles_icon_takes_the_stated_flat_icon_colour() {
    use native_theme::{
        ButtonRule, ButtonVariant, Color, IconPatch, Preset, Theme, ThemeContext, ThemePatch,
        WidgetState,
    };
    use native_theme_egui::to_color32;
    const REST: (bool, bool) = (false, false);
    const HOVERED: (bool, bool) = (true, false);
    const PRESSED: (bool, bool) = (true, true);
    let colour = |r, open, was| crate::chrome::toggle_icon_colour(Some(r), open, was);
    let stock = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    for was in [REST, HOVERED, PRESSED] {
        assert_eq!(colour(&stock, true, was), None, "{was:?}");
        assert_eq!(colour(&stock, false, was), None, "{was:?}");
        assert_eq!(crate::chrome::toggle_icon_colour(None, true, was), None);
    }
    let [on, off, hover, press] = [
        Color::new(1.0, 0.0, 1.0, 1.0),
        Color::new(0.0, 1.0, 0.0, 1.0),
        Color::new(0.0, 0.0, 1.0, 1.0),
        Color::new(1.0, 1.0, 0.0, 1.0),
    ];
    let rule = |state: WidgetState, colour: Color| {
        ButtonRule::new()
            .variant(ButtonVariant::Flat)
            .states(state)
            .icon(IconPatch::new().color(colour))
    };
    let rest_only = Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().button(rule(WidgetState::NONE, off)))
        .resolve(&ThemeContext::light());
    for was in [REST, HOVERED, PRESSED] {
        assert_eq!(
            colour(&rest_only, true, was),
            Some(to_color32(off)),
            "{was:?}"
        );
    }
    let patch = ThemePatch::new()
        .button(rule(WidgetState::NONE, off))
        .button(rule(WidgetState::CHECKED, on))
        .button(rule(WidgetState::CHECKED | WidgetState::HOVER, hover))
        .button(rule(WidgetState::CHECKED | WidgetState::PRESSED, press));
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    assert_eq!(colour(&r, true, REST), Some(to_color32(on)));
    assert_eq!(colour(&r, true, HOVERED), Some(to_color32(hover)));
    assert_eq!(colour(&r, true, PRESSED), Some(to_color32(press)));
    for was in [REST, HOVERED, PRESSED] {
        assert_eq!(colour(&r, false, was), Some(to_color32(off)), "{was:?}");
    }
}

/// The two switches' icons by rule 0 as each loads (N33): egui draws a button's image as it is
/// loaded in every state, selected or not (`Button::image_tint_follows_text_color` off), so a
/// colour stated at rest holds while on, for the edit switch (`demo::tool_icon_color`) as for the
/// side-panel toggle; and the toggle's icon asks the flat button's `HOVER` and `PRESSED`
/// colours in those states, as the tool buttons ask theirs, a colour stated at rest holding
/// where no rule states one for the state. egui having no treatment of `CHECKED` for an image,
/// a rule for `HOVER` alone colours the hovered icon while on too, of the open toggle and of the
/// edit switch. Over kde-breeze light patched, which states none.
#[test]
fn the_switches_icons_keep_a_colour_stated_at_rest() {
    use native_theme::{
        ButtonRule, ButtonVariant, Color, IconPatch, Preset, Theme, ThemeContext, ThemePatch,
        ToolbarRule, WidgetState,
    };
    use native_theme_egui::to_color32;
    let [rest, hover, press] = [
        Color::new(0.0, 1.0, 0.0, 1.0),
        Color::new(0.0, 0.0, 1.0, 1.0),
        Color::new(1.0, 1.0, 0.0, 1.0),
    ];
    let ctx = ThemeContext::light();
    let tool = Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new().toolbar(ToolbarRule::new().button_icon(IconPatch::new().color(rest))),
        )
        .resolve(&ctx);
    for was in [(false, false), (true, false), (true, true)] {
        assert_eq!(
            crate::demo::tool_icon_color(Some(&tool), was, true),
            Some(to_color32(rest)),
            "the edit switch's icon while on {was:?}"
        );
    }
    let flat = |state: WidgetState, colour: Color| {
        ButtonRule::new()
            .variant(ButtonVariant::Flat)
            .states(state)
            .icon(IconPatch::new().color(colour))
    };
    let toggle = Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new()
                .button(flat(WidgetState::NONE, rest))
                .button(flat(WidgetState::HOVER, hover))
                .button(flat(WidgetState::PRESSED, press)),
        )
        .resolve(&ctx);
    let closed = |was| crate::chrome::toggle_icon_colour(Some(&toggle), false, was);
    assert_eq!(closed((false, false)), Some(to_color32(rest)));
    assert_eq!(closed((true, false)), Some(to_color32(hover)));
    assert_eq!(closed((true, true)), Some(to_color32(press)));
    let open = |was| crate::chrome::toggle_icon_colour(Some(&toggle), true, was);
    assert_eq!(open((false, false)), Some(to_color32(rest)));
    assert_eq!(
        open((true, false)),
        Some(to_color32(hover)),
        "the open toggle hovered"
    );
    assert_eq!(
        open((true, true)),
        Some(to_color32(press)),
        "the open toggle pressed"
    );
    let tool_hover = Theme::preset(Preset::KdeBreeze)
        .with_patch(
            ThemePatch::new()
                .toolbar(ToolbarRule::new().button_icon(IconPatch::new().color(rest)))
                .toolbar(
                    ToolbarRule::new()
                        .states(WidgetState::HOVER)
                        .button_icon(IconPatch::new().color(hover)),
                ),
        )
        .resolve(&ctx);
    let edit = |was| crate::demo::tool_icon_color(Some(&tool_hover), was, true);
    assert_eq!(edit((false, false)), Some(to_color32(rest)));
    assert_eq!(
        edit((true, false)),
        Some(to_color32(hover)),
        "the edit switch hovered while on"
    );
    let rest_only = Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().button(flat(WidgetState::NONE, rest)))
        .resolve(&ctx);
    for was in [(false, false), (true, false), (true, true)] {
        assert_eq!(
            crate::chrome::toggle_icon_colour(Some(&rest_only), false, was),
            Some(to_color32(rest)),
            "the closed toggle's icon {was:?}"
        );
    }
}

/// The side-panel toggle while the panel is open, under a theme that states no checked flat
/// fill or label (macos-monterey light states neither), is egui's own selected button
/// (`Button::selected`, 0.8.0 spec §10, rule 0a): its frame is filled as the suggested-action
/// button beside the Basic page's toggle, egui's selected one too, not in the flat button's pressed
/// fill, and its Widget Info names egui's own under *Not themeable*.
#[test]
fn an_unstated_checked_toggle_is_egui_s_selected_button_not_the_pressed_one() -> Result<(), String>
{
    use crate::pages::basic::{ToggleOn, toggle_on_at};
    use native_theme::{ButtonQuery, WidgetState};
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "macos-monterey");
    harness.run_steps(SETTLE);
    assert!(
        harness.state().side_panel_visible,
        "the side panel opens shown"
    );
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme is installed")?
        .clone();
    let flat = |state| ButtonQuery::flat().with_state(state);
    assert_eq!(
        toggle_on_at(Some(&r), flat(WidgetState::CHECKED)),
        ToggleOn {
            fill: None,
            text: None
        },
        "macos-monterey light states a checked flat colour, so this proves nothing"
    );
    let (selected, _) = button_paint(
        &harness,
        "button (suggested action)",
        "Primary",
        "basic.buttons.primary",
    )?;
    let pressed = crate::demo::drawn_state_fill(&r.button.body(flat(WidgetState::PRESSED)));
    assert_ne!(
        pressed,
        Some(selected),
        "the flat button's pressed fill is the selected button's, so this proves nothing"
    );
    assert_eq!(
        toggle_frame_fills(&harness)?,
        [selected],
        "the open side panel's toggle is not egui's selected button"
    );
    assert!(
        every_record_notes(
            &harness,
            "chrome.status_bar.toggle",
            &[
                "button.body(CHECKED; variant=Flat).fill",
                ToggleOn::OWN_FILL
            ]
        ),
        "the toggle's info does not name egui's own selected fill: {:?}",
        element_notes(&harness, "chrome.status_bar.toggle")
    );
    Ok(())
}

/// The Basic page's toggle while on, under windows-11 light and dark, is outlined in the checked
/// stroke the preset states (`button.body(CHECKED)`, ToggleButtonBorderBrushChecked's three
/// sides, ControlStrokeColorOnAccentDefault #14FFFFFF inside the edge, `Stroke::prevailing`'s:
/// the bottom edge is not drawn), laid over the fill egui
/// paints, not in the pen egui keeps for a selected button, the widget state's
/// `visuals.widgets.*.bg_stroke` (egui 0.37.0 `src/style.rs`, `Style::interact_selectable`);
/// the widgets crate's button asks the theme under the pointer for `CHECKED | HOVER`, the same
/// colour, and pressed for `CHECKED | HOVER | PRESSED`, none (`Look::of`).
#[test]
fn a_windows_toggle_that_is_on_takes_the_stated_checked_outline() -> Result<(), String> {
    use native_theme::{ButtonQuery, Color, Stroke, WidgetState};
    use native_theme_egui::{stroke_color_over, stroke_width_of, to_color32};
    let on_accent = Color::from_srgb8(0xff, 0xff, 0xff, 0x14);
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut harness = open_page_under(Page::Basic, theme, "windows-11");
        harness.run_steps(SETTLE);
        let r = harness
            .state()
            .atlas
            .resolved(theme)
            .ok_or("no 0.8.0 theme is installed")?
            .clone();
        let on = ButtonQuery::new(WidgetState::CHECKED);
        let checked = r.button.body(on);
        assert_eq!(
            checked.stroke.prevailing(),
            Stroke::uniform(1.0, on_accent),
            "{theme:?}"
        );
        let (fill, _) = button_paint(
            &harness,
            "toggle button (on)",
            "On",
            "basic.buttons.toggle_on",
        )?;
        let want = egui::Stroke::new(
            1.0,
            stroke_color_over(&checked, to_color32(on_accent), Some(fill)),
        );
        let rect = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == "toggle button (on)")
            .map(|r| r.rect)
            .ok_or("no toggle button (on) record")?;
        let frame = |harness: &Harness<'static, App>| {
            harness
                .output()
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(s)
                        if s.rect.center().distance(rect.center()) < 0.5
                            && rect.expand(2.0).contains_rect(s.rect) =>
                    {
                        Some((s.fill, s.stroke))
                    }
                    _ => None,
                })
        };
        let (_, drawn) = frame(&harness).ok_or("no frame painted at the toggle's place")?;
        assert_eq!(drawn, want, "{theme:?}");
        assert_eq!(
            stroke_width_of(&r.button.body(on.with_state(WidgetState::HOVER))),
            Some(1.0),
            "{theme:?}: windows-11 states another hovered checked width, so this proves nothing"
        );
        harness.hover_at(rect.center());
        harness.run_steps(3);
        let (fill, drawn) = frame(&harness).ok_or("no frame painted under the pointer")?;
        let hovered = r.button.body(on.with_state(WidgetState::HOVER));
        assert_eq!(
            drawn,
            egui::Stroke::new(
                1.0,
                stroke_color_over(&hovered, to_color32(on_accent), Some(fill))
            ),
            "{theme:?} hovered"
        );
        harness.drag_at(rect.center());
        harness.run_steps(3);
        let (_, drawn) = frame(&harness).ok_or("no frame painted pressed")?;
        assert!(
            drawn.width <= 0.0 || drawn.color.a() == 0,
            "{theme:?} pressed: {drawn:?}"
        );
    }
    Ok(())
}

/// A toggle that is on takes no other state's pen where the theme states the stroke for its
/// state in a form egui cannot draw: windows-11 light, its `CHECKED | HOVER` stroke patched to
/// sides of two widths, is drawn under the pointer in the selected button scope's own hovered
/// pen, not in the checked pen it is drawn in at rest (0.8.0 spec §10, rule 0a; the widgets
/// crate's `Look::of`).
#[test]
fn a_toggle_that_is_on_takes_no_other_states_pen() -> Result<(), String> {
    use native_theme::{
        ButtonRule, Color, Paint, PartPatch, Stroke, StrokeAlign, StrokeSide, ThemePatch,
        WidgetState,
    };
    let side = |width| StrokeSide {
        width,
        paint: Paint::Solid(Color::new(1.0, 0.0, 0.0, 1.0)),
    };
    let patch = ThemePatch::new().button(
        ButtonRule::new()
            .states(WidgetState::CHECKED | WidgetState::HOVER)
            .body(PartPatch::new().stroke(Stroke::sides(
                side(1.0),
                side(2.0),
                side(1.0),
                side(2.0),
                StrokeAlign::Inside,
            ))),
    );
    let (mut harness, _) = open_patched(Page::Basic, egui::Theme::Light, "windows-11", |_| {
        Some(patch)
    })?;
    harness.run_steps(SETTLE);
    let rect = place_of(&harness, "basic.buttons.toggle_on");
    let pen = |harness: &Harness<'static, App>| {
        harness
            .output()
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(s)
                    if s.rect.center().distance(rect.center()) < 0.5
                        && rect.expand(2.0).contains_rect(s.rect) =>
                {
                    Some(s.stroke)
                }
                _ => None,
            })
    };
    let rest = pen(&harness).ok_or("no frame painted at the toggle's place")?;
    let own = scope_style_in(
        &harness,
        native_theme_egui::Role::Button,
        RoleVariant::Selected,
    )?
    .visuals
    .widgets
    .hovered
    .bg_stroke;
    assert_ne!(
        rest, own,
        "the checked pen at rest is the scope's own hovered one, so this proves nothing"
    );
    harness.hover_at(rect.center());
    harness.run_steps(3);
    assert_eq!(pen(&harness), Some(own), "the hovered toggle's pen");
    Ok(())
}

/// The side-panel toggle while the panel is open letters its label in
/// `button.label(CHECKED; variant=Flat).color` where a rule states it, and in egui's own selected
/// button's text colour, the suggested-action button's, where none does, never the flat button's
/// pressed label (0.8.0 spec §10, rule 0a): on macos-monterey light, which states no checked flat
/// colour, unpatched and with that label patched to the theme's `colors.window.border`. A
/// freedesktop icon theme no host has ([`ABSENT_ICON_THEME`]) has the toggle show its label.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_open_toggle_letters_its_label_in_the_checked_or_the_selected_colour() -> Result<(), String> {
    use crate::pages::basic::toggle_on_at;
    use native_theme::{
        ButtonQuery, ButtonRule, ButtonVariant, TextPatch, ThemePatch, WidgetState,
    };
    const LABEL: &str = "Toggle Side Panel";
    const ID: &str = "chrome.status_bar.toggle";
    let flat = |state| ButtonQuery::flat().with_state(state);
    let labelled = |harness: &mut Harness<'static, App>| {
        harness.state_mut().settings.icon =
            IconSetChoice::Freedesktop(ABSENT_ICON_THEME.to_owned());
        harness.run_steps(SETTLE);
        assert!(
            harness.state().side_panel_visible,
            "the side panel opens shown"
        );
    };
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "macos-monterey");
    labelled(&mut harness);
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme is installed")?
        .clone();
    assert_eq!(
        toggle_on_at(Some(&r), flat(WidgetState::CHECKED)).text,
        None,
        "macos-monterey light states a checked flat label, so this proves nothing"
    );
    let (_, selected) = button_paint(
        &harness,
        "button (suggested action)",
        "Primary",
        "basic.buttons.primary",
    )?;
    let pressed =
        native_theme_egui::state_text_color_of(&r.button.label(flat(WidgetState::PRESSED)));
    assert_ne!(
        pressed,
        Some(selected),
        "the flat button's pressed label is the selected button's, so this proves nothing"
    );
    assert_eq!(
        painted_label_colour(&harness, LABEL, ID),
        Some(selected),
        "unstated, the open toggle's label is not egui's selected button's"
    );
    let (mut harness, r) = open_patched(Page::Basic, egui::Theme::Light, "macos-monterey", |r| {
        Some(
            ThemePatch::new().button(
                ButtonRule::new()
                    .variant(ButtonVariant::Flat)
                    .states(WidgetState::CHECKED)
                    .label(TextPatch::new().color(r.colors.window.border?)),
            ),
        )
    })?;
    labelled(&mut harness);
    let stated = toggle_on_at(Some(&r), flat(WidgetState::CHECKED)).text;
    assert!(
        stated.is_some_and(|stated| stated != selected),
        "the patched checked flat label {stated:?} is the selected button's, so this proves nothing"
    );
    assert_eq!(
        painted_label_colour(&harness, LABEL, ID),
        stated,
        "the open toggle's label is not button.label(CHECKED; variant=Flat).color"
    );
    Ok(())
}

/// §13.2: three ways to hide and show the side panel; the dragged width survives.
#[test]
fn the_side_panel_toggle_hides_and_shows_it() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let width_of = |h: &Harness<'_, App>| {
        h.state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == "Side panel")
            .map(|r| r.rect.width())
    };
    let initial = width_of(&harness).expect("the side panel is shown at start");

    harness
        .get_by_role_and_label(Role::Button, "Toggle Side Panel")
        .click();
    harness.run_steps(SETTLE);
    assert!(!harness.state().side_panel_visible && width_of(&harness).is_none());
    harness
        .get_by_role_and_label(Role::Button, "Toggle Side Panel")
        .click();
    harness.run_steps(SETTLE);
    assert!(harness.state().side_panel_visible);

    harness.get_by_role_and_label(Role::Button, "View").click();
    harness.run_steps(SETTLE);
    harness
        .get_by_label(&menu_item_label(&harness.ctx, Action::ToggleSidePanel))
        .click();
    harness.run_steps(SETTLE);
    assert!(!harness.state().side_panel_visible);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::B);
    harness.run_steps(SETTLE);
    assert!(harness.state().side_panel_visible);

    // Drag the panel's edge 40 points right, then hide and show it.
    let edge = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "Side panel")
        .map(|r| egui::pos2(r.rect.right(), r.rect.center().y))
        .expect("shown");
    harness.hover_at(edge);
    harness.step();
    harness.drag_at(edge);
    harness.step();
    harness.hover_at(edge + egui::vec2(40.0, 0.0));
    harness.step();
    harness.drop_at(edge + egui::vec2(40.0, 0.0));
    harness.run_steps(SETTLE);
    let dragged = width_of(&harness).expect("shown");
    assert!(
        (dragged - (initial + 40.0)).abs() < 2.0,
        "dragged {initial} -> {dragged}"
    );
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::B);
    harness.run_steps(SETTLE);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::B);
    harness.run_steps(SETTLE);
    assert_eq!(
        width_of(&harness),
        Some(dragged),
        "the dragged width did not survive hiding"
    );
}

/// The menu bar's button `menu`, clicked: the one the menu bar recorded, since the inspector's
/// Theme tab carries the Theme menu's label.
fn click_menu(harness: &mut Harness<'_, App>, menu: &str) {
    let buttons: Vec<egui::accesskit::NodeId> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "Menu button")
        .map(|r| r.id.accesskit_id())
        .collect();
    harness
        .query_all_by_role_and_label(Role::Button, menu)
        .find(|n| buttons.contains(&n.accesskit_node().locate().0))
        .unwrap_or_else(|| panic!("no {menu} button in the menu bar"))
        .click();
}

/// §13.2: every item acts on the app, and every shortcut label is egui's own spelling. Each
/// item's effect is absent before its click — the app starts on the Text page in Dark mode, so
/// View > Buttons and Theme > System change something, and Reload finds a selection changed
/// behind the app's back that only an install shows — so an item wired to another's action,
/// or to none, fails. The window is twice the showcase's height: material-3 states no margin of
/// a menu item, so its 48-point rows stand egui's own `item_spacing.y` apart, and the View
/// menu's last row ends below the showcase's own window (the clicks are what is tested here).
#[test]
fn the_menus_run_their_actions() -> Result<(), String> {
    let cli = cli(&[
        ("--theme", TEST_PRESET),
        ("--tab", Page::Text.key()),
        ("--variant", "dark"),
    ]);
    let mut harness = Harness::builder()
        .with_context_setup(emoji_fallbacks)
        .with_theme(egui::Theme::Dark)
        .with_size(egui::vec2(crate::WINDOW_SIZE.x, 2.0 * crate::WINDOW_SIZE.y))
        .build_eframe(move |cc| {
            App::new(cc, &cli).expect("the showcase starts under a bundled preset")
        });
    harness.run_steps(2);
    let other = native_theme::Preset::list_for_platform()
        .into_iter()
        .map(|preset| preset.as_str())
        .find(|key| *key != TEST_PRESET)
        .ok_or("no second preset is offered on this platform")?;
    let reloaded = preset_name(other)?;
    // `run_steps`, not `run`: View > Range shows a page that repaints every pass (§13 T11).
    for (menu, items) in Action::MENUS {
        for action in items.iter().flatten() {
            let acted = |app: &App| match action {
                Action::ShowPage(page) => app.settings.page == *page,
                Action::ToggleSidePanel => !app.side_panel_visible,
                Action::OpenCommandPalette => app.palette.is_some(),
                Action::ReloadTheme => app.atlas.name() == reloaded,
                Action::SetMode(mode) => app.settings.mode == *mode,
                Action::OpenPreferences => app.preferences_open,
                Action::OpenAbout => app.about_open,
                Action::Quit => app.quit_requested,
            };
            if *action == Action::ReloadTheme {
                harness.state_mut().settings.theme = ThemeChoice::Preset(other.to_string());
            }
            assert!(
                !acted(harness.state()),
                "{menu} > {action:?} holds before its click, so the click proves nothing"
            );
            click_menu(&mut harness, menu);
            harness.run_steps(2);
            let label = menu_item_label(&harness.ctx, *action);
            // The item inside the open menu: a page tab carries the same text ("Icons"), so the
            // label alone is not unique (`kittest/src/query.rs:65-70`): the node is the one the
            // menu recorded as its item (`Id::accesskit_id`, `egui/src/id.rs:103`).
            let items: Vec<egui::accesskit::NodeId> = harness
                .state()
                .registry
                .records()
                .iter()
                .filter(|r| r.info.kind == "Menu item")
                .map(|r| r.id.accesskit_id())
                .collect();
            let item = harness
                .query_all_by_label(&label)
                .find(|n| items.contains(&n.accesskit_node().locate().0))
                .unwrap_or_else(|| panic!("{menu} > {label} is not in the open menu"));
            assert_eq!(
                item.accesskit_node().label().as_deref(),
                Some(label.as_str())
            );
            item.click();
            harness.run_steps(2);
            assert!(acted(harness.state()), "{menu} > {label} did not act");
            // Put the app back so the next item starts from the same state.
            let app = harness.state_mut();
            app.palette = None;
            app.preferences_open = false;
            app.about_open = false;
            app.side_panel_visible = true;
            app.quit_requested = false;
            harness.run_steps(2);
        }
    }
    Ok(())
}

/// M9-117: the macOS menu bar is Apple's HIG list (*The menu bar*), under the titles the shared
/// crate gives the three showcases: the app menu, holding the showcase's own About and
/// Settings… and AppKit's Services, Hide, Hide Others, Show All and Quit, with the HIG's
/// separators; File, holding Close; View, holding the in-window View menu's rows; Theme,
/// holding the in-window Theme menu's rows less Preferences…, which is the app menu's
/// Settings…; Window, holding Minimize, Zoom and Bring All to Front; and no Help menu. The
/// list is built on every host; the menu bar itself only on macOS.
#[test]
fn the_macos_menus_are_the_hig_list() {
    use crate::chrome::system_menu::{APP_NAME, Row, SystemItem, menus};
    use native_theme_showcase_support::menu::macos_menu_titles;

    let own = |label: &str, action| Row::Own {
        label: label.to_string(),
        action,
    };
    let in_window = |title: &str| -> Vec<Row> {
        Action::MENUS
            .iter()
            .filter(|(menu, _)| *menu == title)
            .flat_map(|(_, items)| items.iter())
            .map(|item| match item {
                Some(action) => own(action.label(), *action),
                None => Row::Separator,
            })
            .collect()
    };
    let built = menus();
    let titles: Vec<&str> = built.iter().map(|(title, _)| title.as_str()).collect();
    assert_eq!(titles, macos_menu_titles(APP_NAME), "the menu bar's titles");
    let rows = |at: usize| &built[at].1;
    assert_eq!(
        rows(0),
        &[
            own(&format!("About {APP_NAME}"), Action::OpenAbout),
            Row::Separator,
            own("Settings…", Action::OpenPreferences),
            Row::Separator,
            Row::System(SystemItem::Services),
            Row::Separator,
            Row::System(SystemItem::Hide),
            Row::System(SystemItem::HideOthers),
            Row::System(SystemItem::ShowAll),
            Row::Separator,
            Row::System(SystemItem::Quit),
        ],
        "the app menu"
    );
    assert_eq!(rows(1), &[Row::System(SystemItem::Close)], "File");
    assert_eq!(rows(2), &in_window("View"), "View");
    let theme = in_window("Theme");
    assert_eq!(
        theme[theme.len().saturating_sub(2)..],
        [Row::Separator, own("Preferences…", Action::OpenPreferences)],
        "the in-window Theme menu no longer ends with Preferences…"
    );
    assert_eq!(rows(3), &theme[..theme.len() - 2], "Theme");
    assert_eq!(
        rows(4),
        &[
            Row::System(SystemItem::Minimize),
            Row::System(SystemItem::Zoom),
            Row::Separator,
            Row::System(SystemItem::BringAllToFront),
        ],
        "Window"
    );
    assert_eq!(
        Action::OpenPreferences.shortcut(),
        Some(egui::KeyboardShortcut::new(
            egui::Modifiers::COMMAND,
            egui::Key::Comma
        )),
        "Settings… is not ⌘,"
    );
}

/// The muda predefined items take the three showcases' one wording where muda's own differs:
/// muda names Hide and Quit after the running application's `localizedName` and Close
/// "Close Window"; the rest keep muda's.
#[test]
fn the_macos_system_items_take_the_showcases_wording() {
    use crate::chrome::system_menu::{APP_NAME, SystemItem};

    let wording = |item: SystemItem| item.wording();
    assert_eq!(wording(SystemItem::Hide), Some(format!("Hide {APP_NAME}")));
    assert_eq!(wording(SystemItem::Quit), Some(format!("Quit {APP_NAME}")));
    assert_eq!(wording(SystemItem::Close), Some("Close".to_string()));
    for item in [
        SystemItem::Services,
        SystemItem::HideOthers,
        SystemItem::ShowAll,
        SystemItem::Minimize,
        SystemItem::Zoom,
        SystemItem::BringAllToFront,
    ] {
        assert_eq!(wording(item), None, "{item:?}");
    }
}

/// §13.2: Ctrl+K opens the palette, typing filters, a row acts, Escape clears then closes.
#[test]
fn the_command_palette_runs_what_it_lists() -> Result<(), String> {
    // The rows the palette shows, by their labels: the page tabs carry the page names too, so a
    // row is the node the palette recorded as its row (`Id::accesskit_id`, `egui/src/id.rs:103`).
    fn rows(harness: &Harness<'_, App>) -> Vec<(egui::accesskit::NodeId, String)> {
        let ids: Vec<egui::accesskit::NodeId> = harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == "palette row")
            .map(|r| r.id.accesskit_id())
            .collect();
        ids.into_iter()
            .filter_map(|id| {
                harness
                    .query_all(By::new().predicate(move |n| n.locate().0 == id))
                    .next()
                    .and_then(|n| n.accesskit_node().label())
                    .map(|label| (id, label))
            })
            .collect()
    }
    fn click_row(harness: &mut Harness<'_, App>, label: &str) {
        let id = rows(harness)
            .into_iter()
            .find(|(_, l)| l == label)
            .map(|(id, _)| id)
            .unwrap_or_else(|| panic!("no palette row {label}"));
        harness
            .query_all(By::new().predicate(move |n| n.locate().0 == id))
            .next()
            .expect("the row's node")
            .click();
    }
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    harness.run_steps(SETTLE);
    assert!(harness.state().palette.is_some());
    let field = harness
        .query_all_by_role(Role::TextInput)
        .find(|n| n.is_focused())
        .expect("the palette's field has focus");
    field.type_text("Ico");
    harness.run_steps(SETTLE);
    let labels: Vec<String> = rows(&harness).into_iter().map(|(_, l)| l).collect();
    assert_eq!(
        labels,
        vec!["Icons".to_string()],
        "typing did not filter the rows"
    );
    click_row(&mut harness, "Icons");
    harness.run_steps(2);
    assert_eq!(harness.state().settings.page, Page::Icons);
    assert!(
        harness.state().palette.is_none(),
        "a row that acted did not close the palette"
    );

    // A preset row, found by its key, is named by its display name and installs the preset; a
    // mode row sets the mode it names (the gpui showcase's palette, parity item 19).
    let (other, other_name) = native_theme::Preset::list_for_platform()
        .into_iter()
        .map(|preset| (preset.as_str(), preset.display_name()))
        .find(|(key, _)| *key != TEST_PRESET)
        .ok_or("no second preset is offered on this platform")?;
    for (typed, row) in [(other, other_name), ("Dark", "Dark")] {
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
        harness.run_steps(2);
        harness
            .query_all_by_role(Role::TextInput)
            .find(|n| n.is_focused())
            .expect("focus")
            .type_text(typed);
        harness.run_steps(2);
        click_row(&mut harness, row);
        harness.run_steps(2);
        assert!(
            harness.state().palette.is_none(),
            "{row} did not close the palette"
        );
    }
    assert_eq!(
        harness.state().settings.theme,
        ThemeChoice::Preset(other.to_string())
    );
    assert_eq!(
        harness.state().atlas.name(),
        preset_name(other)?,
        "the preset row did not install it"
    );
    assert_eq!(harness.state().settings.mode, ModeChoice::Dark);
    assert_eq!(harness.ctx.theme(), egui::Theme::Dark);

    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    harness.run_steps(2);
    harness
        .query_all_by_role(Role::TextInput)
        .find(|n| n.is_focused())
        .expect("focus")
        .type_text("x");
    harness.run_steps(2);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert_eq!(
        harness.state().palette.as_ref().map(|p| p.query.as_str()),
        Some(""),
        "the first Escape clears"
    );
    harness.event(egui::Event::Text("y".to_owned()));
    harness.run_steps(2);
    assert_eq!(
        harness.state().palette.as_ref().map(|p| p.query.as_str()),
        Some("y"),
        "and the field still takes the keys"
    );
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert!(
        harness.state().palette.is_none(),
        "the second Escape closes"
    );
    Ok(())
}

/// The palette's rows in order, each with its node's toggled state.
fn palette_rows(harness: &Harness<'_, App>) -> Vec<(String, Option<egui::accesskit::Toggled>)> {
    let ids: Vec<egui::accesskit::NodeId> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "palette row")
        .map(|r| r.id.accesskit_id())
        .collect();
    ids.into_iter()
        .filter_map(|id| {
            harness
                .query_all(By::new().predicate(move |n| n.locate().0 == id))
                .next()
                .and_then(|n| {
                    let toggled = n.accesskit_node().toggled();
                    n.accesskit_node().label().map(|l| (l, toggled))
                })
        })
        .collect()
}
/// The highlighted rows' places, every other row's node checked to be `Toggled::False`.
fn palette_selected(harness: &Harness<'_, App>) -> Vec<usize> {
    use egui::accesskit::Toggled;
    let rows = palette_rows(harness);
    for (label, toggled) in &rows {
        assert!(
            matches!(toggled, Some(Toggled::True | Toggled::False)),
            "the row {label} is {toggled:?}, neither selected nor unselected"
        );
    }
    rows.iter()
        .enumerate()
        .filter(|(_, (_, toggled))| *toggled == Some(Toggled::True))
        .map(|(i, _)| i)
        .collect()
}
/// Whether the palette's `i`th row is in view: the registry records a row's `interact_rect`, its
/// rect clipped to the list's viewport (`egui/src/response.rs:36-43`), empty for a row scrolled
/// out.
fn palette_row_in_view(harness: &Harness<'_, App>, i: usize) -> bool {
    harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "palette row")
        .nth(i)
        .is_some_and(|r| r.rect.is_positive())
}
/// Ctrl+K: the palette opens with its field focused.
fn open_palette(harness: &mut Harness<'_, App>) {
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    harness.run_steps(SETTLE);
    assert!(harness.state().palette.is_some());
    assert!(
        harness
            .query_all_by_role(Role::TextInput)
            .any(|n| n.is_focused()),
        "the palette's field has no focus"
    );
}

/// The palette's keys, as gpui-component 0.9.1's `Command` binds them
/// (`src/command/state.rs:65-68`): the first row is highlighted when the palette opens and again
/// whenever the query changes (`reset_selection`, `:441-450`), Up and Down move the highlight,
/// wrapping at either end (`select_by`, `:553-579`), and Enter runs the highlighted row
/// (`on_action_confirm`, `:594-598`). The highlighted row's AccessKit node is the one selected:
/// a `selectable_label` drawn selected is `Toggled::True`, the others `Toggled::False`
/// (`egui/src/response.rs:975-980`).
#[test]
fn the_palettes_keys_highlight_and_run_a_row() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);

    // Typing filters to one row, which Enter runs.
    open_palette(&mut harness);
    harness
        .query_all_by_role(Role::TextInput)
        .find(|n| n.is_focused())
        .expect("the palette's field has focus")
        .type_text("Ico");
    harness.run_steps(SETTLE);
    let labels: Vec<String> = palette_rows(&harness).into_iter().map(|(l, _)| l).collect();
    assert_eq!(labels, ["Icons"], "typing did not filter the rows");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().settings.page, Page::Icons);
    assert!(
        harness.state().palette.is_none(),
        "Enter on a row did not close the palette"
    );

    // Down twice highlights the third row, which Enter runs.
    open_palette(&mut harness);
    assert_eq!(
        palette_selected(&harness),
        [0],
        "the first row is not highlighted"
    );
    let third = palette_rows(&harness)
        .get(2)
        .map(|(label, _)| label.clone())
        .expect("the palette lists three rows");
    assert_eq!(third, Page::ALL[2].label(), "the third row is not a page");
    assert_ne!(Page::ALL[2], harness.state().settings.page);
    for _ in 0..2 {
        harness.key_press(egui::Key::ArrowDown);
        harness.run_steps(2);
    }
    assert_eq!(
        palette_selected(&harness),
        [2],
        "Down twice did not reach the third row"
    );
    assert!(
        harness
            .query_all_by_role(Role::TextInput)
            .any(|n| n.is_focused()),
        "the arrow keys took the focus from the field"
    );
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().settings.page, Page::ALL[2]);
    assert!(
        harness.state().palette.is_none(),
        "Enter on the third row did not close the palette"
    );

    // Up from the first row wraps to the last; a changed query highlights the first again.
    open_palette(&mut harness);
    harness.key_press(egui::Key::ArrowUp);
    harness.run_steps(2);
    let last = palette_rows(&harness).len().checked_sub(1).expect("rows");
    assert_eq!(
        palette_selected(&harness),
        [last],
        "Up did not wrap to the last row"
    );
    harness
        .query_all_by_role(Role::TextInput)
        .find(|n| n.is_focused())
        .expect("the palette's field keeps the focus")
        .type_text("a");
    harness.run_steps(2);
    assert_eq!(
        palette_selected(&harness),
        [0],
        "a changed query left the highlight where it was"
    );
}

/// The palette's highlight as gpui-component 0.9.1's `Command` moves it: Down from the last row
/// and Up from the first wrap (`select_by`, `src/command/state.rs:553-579`), presses in one pass
/// add up, a changed query starts again from the first row (`reset_selection`, `:441-450`), and
/// with no row there is none.
#[test]
fn the_palette_highlight_wraps_resets_and_needs_a_row() {
    use crate::chrome::palette_highlight;
    // (selected, query changed, Down presses, Up presses, rows)
    assert_eq!(
        palette_highlight(4, false, 1, 0, 5),
        Some(0),
        "Down from the last"
    );
    assert_eq!(
        palette_highlight(0, false, 0, 1, 5),
        Some(4),
        "Up from the first"
    );
    assert_eq!(
        palette_highlight(1, false, 7, 2, 5),
        Some(1),
        "presses in one pass"
    );
    assert_eq!(
        palette_highlight(3, true, 0, 0, 5),
        Some(0),
        "a changed query"
    );
    assert_eq!(
        palette_highlight(3, true, 2, 0, 5),
        Some(2),
        "Down after a change"
    );
    assert_eq!(
        palette_highlight(7, false, 0, 0, 5),
        Some(2),
        "a place past the rows"
    );
    assert_eq!(palette_highlight(2, false, 1, 0, 0), None, "no row");
}

/// A changed query highlights the first row it keeps and scrolls the list to it, as
/// gpui-component 0.9.1's `reset_selection` scrolls to it (`src/command/state.rs:441-450`, its
/// `pending_scroll`). At a text-scaling factor of 2.25 the rows an "a" keeps (six pages, the modes
/// that name "Dark", and the presets of this platform whose name or key holds one) are more than the list shows,
/// so the list stays scrolled where the query changes; a space keeps this platform's presets,
/// "Theme Map" and "System (…)" alone, which CI's runner, with fewer presets, fits in the list.
#[test]
fn a_changed_query_scrolls_the_palette_to_its_first_row() {
    let mut harness = open_scaled(TEST_PRESET, "basic", 2.25);
    open_palette(&mut harness);
    harness.key_press(egui::Key::ArrowUp);
    harness.run_steps(SETTLE);
    assert!(
        !palette_row_in_view(&harness, 0),
        "Up to the last row did not scroll the first out of view, so this test shows nothing"
    );
    harness
        .query_all_by_role(Role::TextInput)
        .find(|n| n.is_focused())
        .expect("the palette's field keeps the focus")
        .type_text("a");
    harness.run_steps(SETTLE);
    let last = palette_rows(&harness).len().checked_sub(1).expect("rows");
    assert!(
        (0..=last).any(|i| !palette_row_in_view(&harness, i)),
        "the rows an \"a\" keeps fit the list, so this test shows nothing"
    );
    assert_eq!(palette_selected(&harness), [0]);
    assert!(
        palette_row_in_view(&harness, 0),
        "a changed query left the highlighted first row scrolled out of view"
    );
}

use std::collections::BTreeSet;
use std::path::Path;

use egui_kittest::kittest::By;
use native_theme_egui::{RoleVariant, Surface};

use crate::{
    INFO_SETTLE,
    demo::Seam,
    info::{Manifest, Verdict},
};

const MANIFEST: &str = include_str!("../../mapping.toml");

/// Three default steps of a quarter second each pass `INFO_SETTLE`
/// (`egui_kittest/src/builder.rs:40`).
fn hover_and_settle(harness: &mut Harness<'_, App>, pos: egui::Pos2) {
    harness.hover_at(pos);
    harness.run_steps(3);
    assert_no_id_twice(harness);
}

fn assert_no_id_twice(harness: &Harness<'_, App>) {
    let twice = &harness.state().registry.recorded_twice;
    assert!(
        twice.is_empty(),
        "ids recorded twice in one pass: {twice:?}"
    );
}

fn shown_id(harness: &Harness<'_, App>) -> Option<egui::Id> {
    harness.state().registry.shown().map(|s| s.id)
}

fn shown_kind(harness: &Harness<'_, App>) -> Option<&'static str> {
    harness.state().registry.shown().map(|s| s.info.kind)
}

/// The centre of the first record whose kind is `kind`, in global coordinates.
fn centre_of(harness: &Harness<'_, App>, kind: &str) -> egui::Pos2 {
    let record = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == kind)
        .unwrap_or_else(|| panic!("no record of kind {kind}"));
    let rect = harness
        .ctx
        .layer_transform_to_global(record.layer)
        .map_or(record.rect, |t| t.mul_rect(record.rect));
    rect.center()
}

/// `run_steps`, not `run`: the Range page repaints every pass (§13 T11).
fn open_page(page: Page, theme: egui::Theme) -> Harness<'static, App> {
    let mut harness = open(
        theme,
        cli(&[("--theme", TEST_PRESET), ("--tab", page.key())]),
    );
    harness.run_steps(4);
    harness
}

/// A platform preset that states what the community presets of the 0.7.2 model left unstated
/// (no `button.border.padding`, `dialog.border.padding` or `list.header_height`,
/// `native-theme/src/presets/ios-13.toml`), for the tests of what the showcase draws in their
/// place. A preset of another platform but iOS, so [`open_page_under`] installs it.
const UNSTATED_PRESET: &str = "ios-13";

/// K267, K271: under kde-breeze dark the Basic list's current item, unselected, in a list that
/// holds the focus in an active window, is ringed in `list.item_focus`'s 1 px #23262a line in
/// the row less the part's margin (2 at the sides, 1 above and below), whatever gave the
/// focus: a click makes a row current and selected, a Ctrl+click on it or the application
/// clearing the selection keeps it current; the keys choose the row they move to (Up, Down,
/// PageDown a view of rows, Home, End, Space), at an edge nothing, and Ctrl+Space turns the
/// current row's selection over, keeping it current (K273 (4)); Tab out and Shift+Tab back
/// with none current makes the first row current, unselected, and with one keeps it; the
/// program's focus with none current the first row too; a press on the scroll bar leaves none,
/// where Space does nothing and Down chooses the first row.
#[test]
fn the_lists_current_unselected_row_is_ringed() -> Result<(), String> {
    use crate::pages::basic::{LIST_DISABLED, LIST_ROWS, LIST_VISIBLE};
    use native_theme::WidgetState;
    let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Dark)
        .cloned()
        .ok_or("kde-breeze's 0.8.0 theme is installed")?;
    let current = WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE);
    let part = r.list.item_focus(crate::pages::basic::list_query(
        native_theme::ListVariant::Plain,
        current,
    ));
    let pen = crate::demo::stated_pen(&part).ok_or("no item_focus line")?;
    assert_eq!(
        pen,
        egui::Stroke::new(1.0, egui::Color32::from_rgb(0x23, 0x26, 0x2a)),
        "K267"
    );
    harness.state_mut().demo_state.basic_list = Some(1);
    harness.run_steps(SETTLE);
    let click = |harness: &mut Harness<'static, App>, at: egui::Pos2, held: egui::Modifiers| {
        harness.hover_at(at);
        harness.step();
        harness.event(egui::Event::ModifiersChanged(held));
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: held,
            });
            harness.step();
        }
        harness.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        harness.run_steps(SETTLE);
    };
    // the rows ringed, by their places' names
    let ringed = |harness: &Harness<'static, App>| -> Vec<String> {
        let places = harness.state().registry.places();
        (1..=3)
            .filter_map(|n| {
                let id = format!("basic.list.row_{n}");
                let row = *places.get(&id)?;
                let ring = egui::Rect::from_min_max(
                    row.min + egui::vec2(2.0, 1.0),
                    row.max - egui::vec2(2.0, 1.0),
                );
                // any line there: the window's inactive look may state another
                harness
                    .output()
                    .shapes
                    .iter()
                    .any(|s| {
                        matches!(&s.shape, egui::Shape::Rect(r)
                            if !r.stroke.is_empty() && (r.rect.min - ring.min).length() < 0.01
                                && (r.rect.max - ring.max).length() < 0.01)
                    })
                    .then_some(id)
            })
            .collect()
    };
    let place = |harness: &Harness<'static, App>, n: usize| {
        harness.state().registry.places()[format!("basic.list.row_{n}").as_str()].center()
    };
    let selected = |harness: &Harness<'static, App>| harness.state().demo_state.basic_list;
    let key = |harness: &mut Harness<'static, App>, key: egui::Key| {
        harness.key_press(key);
        harness.run_steps(SETTLE);
    };
    // a click on the second row: current and selected, no ring
    let at = place(&harness, 2);
    click(&mut harness, at, egui::Modifiers::NONE);
    assert_eq!(selected(&harness), Some(1), "the second row chosen");
    assert!(
        ringed(&harness).is_empty(),
        "a click: {:?}",
        ringed(&harness)
    );
    let second = harness
        .ctx
        .memory(egui::Memory::focused)
        .ok_or("the row has the focus")?;
    // a Ctrl+click on it takes the selection and keeps it current, ringed: a click gave the focus
    let at = place(&harness, 2);
    click(&mut harness, at, egui::Modifiers::CTRL);
    assert_eq!(selected(&harness), None, "the Ctrl+click");
    assert_eq!(ringed(&harness), ["basic.list.row_2"], "kept current");
    let lines: Vec<egui::Stroke> = harness
        .output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Rect(r) if !r.stroke.is_empty() => Some(r.stroke),
            _ => None,
        })
        .collect();
    assert!(lines.contains(&pen), "the ring in K267's line: {lines:?}");
    // the window inactive: no ring; active again: the ring back
    harness.input_mut().focused = false;
    harness.run_steps(SETTLE);
    assert!(ringed(&harness).is_empty(), "the window inactive");
    harness.input_mut().focused = true;
    harness.run_steps(SETTLE);
    assert_eq!(ringed(&harness), ["basic.list.row_2"], "the window back");
    // the keys from it: Up selects the first row; Up again changes nothing
    key(&mut harness, egui::Key::ArrowUp);
    assert_eq!(selected(&harness), Some(0), "Up");
    key(&mut harness, egui::Key::ArrowUp);
    assert_eq!(selected(&harness), Some(0), "Up at the first row");
    // a page is the rows wholly in view less one (kde-more.md K275 (3)); the row it aims at is
    // the disabled third, so it stops short of it
    assert_eq!(
        LIST_VISIBLE - 1,
        LIST_DISABLED,
        "PageDown aims at the disabled row"
    );
    key(&mut harness, egui::Key::PageDown);
    assert_eq!(
        selected(&harness),
        Some(LIST_DISABLED - 1),
        "PageDown short of the disabled row"
    );
    key(&mut harness, egui::Key::End);
    assert_eq!(selected(&harness), Some(LIST_ROWS - 1), "End");
    key(&mut harness, egui::Key::Home);
    assert_eq!(selected(&harness), Some(0), "Home");
    key(&mut harness, egui::Key::ArrowDown);
    assert_eq!(selected(&harness), Some(1), "Down");
    assert!(
        ringed(&harness).is_empty(),
        "a selected row: {:?}",
        ringed(&harness)
    );
    harness.state_mut().demo_state.basic_list = None;
    harness.run_steps(SETTLE);
    assert_eq!(
        ringed(&harness),
        ["basic.list.row_2"],
        "cleared by the application"
    );
    key(&mut harness, egui::Key::Space);
    assert_eq!(selected(&harness), Some(1), "Space");
    // Ctrl+Space turns the current row's selection over, the row kept current
    harness.key_press_modifiers(egui::Modifiers::CTRL, egui::Key::Space);
    harness.run_steps(SETTLE);
    assert_eq!(selected(&harness), None, "Ctrl+Space deselects");
    assert_eq!(ringed(&harness), ["basic.list.row_2"], "kept current");
    harness.key_press_modifiers(egui::Modifiers::CTRL, egui::Key::Space);
    harness.run_steps(SETTLE);
    assert_eq!(selected(&harness), Some(1), "Ctrl+Space selects");
    // the focus out of the list by Tab, and back by Shift+Tab with no current item: the first
    // row current, unselected and ringed, not the last row Shift+Tab lands on
    for _ in 0..LIST_ROWS * 2 {
        if !harness.state().demo_state.basic_list_focused {
            break;
        }
        key(&mut harness, egui::Key::Tab);
    }
    assert!(!harness.state().demo_state.basic_list_focused, "Tab leaves");
    harness.state_mut().demo_state.basic_list = None;
    harness.state_mut().demo_state.basic_list_current = None;
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
    harness.run_steps(SETTLE);
    assert_eq!(ringed(&harness), ["basic.list.row_1"], "Shift+Tab");
    assert_eq!(selected(&harness), None, "Shift+Tab selects nothing");
    key(&mut harness, egui::Key::ArrowDown);
    assert_eq!(selected(&harness), Some(1), "Down from the first row");
    // the focus out by Tab and back by Shift+Tab keeps the current item
    for _ in 0..LIST_ROWS * 2 {
        if !harness.state().demo_state.basic_list_focused {
            break;
        }
        key(&mut harness, egui::Key::Tab);
    }
    harness.state_mut().demo_state.basic_list = None;
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
    harness.run_steps(SETTLE);
    assert_eq!(
        ringed(&harness),
        ["basic.list.row_2"],
        "kept through the focus out"
    );
    // the program's focus with no current item: the first row
    harness.ctx.memory_mut(|m| m.surrender_focus(second));
    harness.run_steps(SETTLE);
    harness.state_mut().demo_state.basic_list_current = None;
    harness.ctx.memory_mut(|m| m.request_focus(second));
    harness.run_steps(SETTLE);
    assert_eq!(ringed(&harness), ["basic.list.row_1"], "the program");
    // a press on the scroll bar: the focus with no current item; Down chooses the first row,
    // Space with none does nothing
    harness.ctx.memory_mut(|m| m.surrender_focus(second));
    harness.run_steps(SETTLE);
    harness.state_mut().demo_state.basic_list_current = None;
    let bar = harness.state().registry.places()["basic.list.scrollbar"];
    let at = egui::pos2(bar.center().x, bar.bottom() - 2.0);
    click(&mut harness, at, egui::Modifiers::NONE);
    assert!(
        harness.state().demo_state.basic_list_focused,
        "the bar focuses the list"
    );
    assert!(ringed(&harness).is_empty(), "none current");
    key(&mut harness, egui::Key::Space);
    assert_eq!(selected(&harness), None, "Space with none current");
    harness.key_press_modifiers(egui::Modifiers::CTRL, egui::Key::Space);
    harness.run_steps(SETTLE);
    assert_eq!(selected(&harness), None, "Ctrl+Space with none current");
    key(&mut harness, egui::Key::ArrowDown);
    assert_eq!(selected(&harness), Some(0), "Down with none current");
    Ok(())
}

/// Review N, minors 1 and 2: the Basic list leaves a key with Alt held to the application, and
/// acts on the keys of one pass in the order they were pressed.
#[test]
fn the_lists_keys_skip_alt_and_keep_their_order() -> Result<(), String> {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
    let at = harness.state().registry.places()["basic.list.row_2"].center();
    harness.hover_at(at);
    harness.step();
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
    harness.run_steps(SETTLE);
    let selected = |harness: &Harness<'static, App>| harness.state().demo_state.basic_list;
    assert_eq!(selected(&harness), Some(1), "the click");
    for key in [egui::Key::ArrowDown, egui::Key::End, egui::Key::Space] {
        harness.key_press_modifiers(egui::Modifiers::ALT, key);
        harness.run_steps(SETTLE);
        assert_eq!(selected(&harness), Some(1), "Alt+{key:?}");
    }
    // both in one pass: `Harness::event` gives each key a pass of its own
    for key in [egui::Key::End, egui::Key::Home] {
        harness.input_mut().events.push(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
    }
    harness.step();
    harness.run_steps(SETTLE);
    assert_eq!(selected(&harness), Some(0), "End, then Home");
    Ok(())
}

/// Review P, should 2, the ruling's L4 and T6: in the Basic list Ctrl with Home, End, PageDown and
/// PageUp (not measured in a list) reaches the row the key reaches without it and turns that row
/// over: another row is selected, the selected row deselected; at an edge nothing changes.
#[test]
fn the_lists_control_keys_turn_the_target_row_over() -> Result<(), String> {
    use crate::pages::basic::LIST_ROWS;
    use egui::Key;
    let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
    let at = harness.state().registry.places()["basic.list.row_2"].center();
    harness.hover_at(at);
    harness.step();
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
    harness.run_steps(SETTLE);
    let selected = |harness: &Harness<'static, App>| harness.state().demo_state.basic_list;
    let current = |harness: &Harness<'static, App>| harness.state().demo_state.basic_list_current;
    assert_eq!(selected(&harness), Some(1), "the click");
    let last = LIST_ROWS - 1;
    // three rows in view: a page is two; row 2 is disabled
    for (key, row) in [
        (Key::End, last),
        (Key::End, last),
        (Key::Home, 0),
        (Key::PageDown, 1),
        (Key::PageUp, 0),
        (Key::PageDown, 1),
    ] {
        harness.key_press_modifiers(egui::Modifiers::CTRL, key);
        harness.run_steps(SETTLE);
        assert_eq!(selected(&harness), Some(row), "Ctrl+{key:?}");
        assert_eq!(current(&harness), Some(row), "Ctrl+{key:?}");
    }
    harness.state_mut().demo_state.basic_list = Some(0);
    harness.run_steps(SETTLE);
    harness.key_press_modifiers(egui::Modifiers::CTRL, Key::Home);
    harness.run_steps(SETTLE);
    assert_eq!(selected(&harness), None, "Ctrl+Home onto the selected row");
    assert_eq!(current(&harness), Some(0), "Ctrl+Home");
    Ok(())
}

/// The Basic list's disabled third row (the ruling on disabled rows, B1, B3, B9, F1, L4;
/// kde-more.md K275, K276, K277): drawn in `list.highlight(DISABLED | HOVER)` under the pointer
/// and never selected, though the application names it; Down and Up pass over it, Ctrl+Down and
/// Ctrl+Up too, choosing the row reached; a press on it or on the scroll bar keeps the current
/// item and the selection, and with none current a press on it makes none current.
#[test]
fn the_lists_disabled_row_is_passed_over_and_kept_out() -> Result<(), String> {
    use crate::pages::basic::{LIST_DISABLED, list_query};
    use native_theme::{ListVariant, WidgetState};
    let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Dark)
        .cloned()
        .ok_or("kde-breeze's 0.8.0 theme is installed")?;
    let place = |harness: &Harness<'static, App>, n: usize| {
        harness.state().registry.places()[format!("basic.list.row_{n}").as_str()]
    };
    let dead = place(&harness, LIST_DISABLED + 1);
    let click = |harness: &mut Harness<'static, App>, at: egui::Pos2, held: egui::Modifiers| {
        harness.hover_at(at);
        harness.step();
        harness.event(egui::Event::ModifiersChanged(held));
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: held,
            });
            harness.step();
        }
        harness.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        harness.run_steps(SETTLE);
    };
    let fills_in = |harness: &Harness<'static, App>, row: egui::Rect| -> Vec<egui::Color32> {
        harness
            .output()
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if row.expand(0.5).contains_rect(r.rect) => Some(r.fill),
                _ => None,
            })
            .collect()
    };
    let fill_of = |state: WidgetState| {
        crate::demo::drawn_state_fill(&r.list.highlight(list_query(ListVariant::Plain, state)))
    };
    // named selected by the application: not drawn so
    harness.state_mut().demo_state.basic_list = Some(LIST_DISABLED);
    harness.run_steps(SETTLE);
    let selected_fills = [
        WidgetState::SELECTED,
        WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW),
    ]
    .map(fill_of);
    for fill in selected_fills.into_iter().flatten() {
        assert!(
            !fills_in(&harness, dead).contains(&fill),
            "not selected: {fill:?}"
        );
    }
    // under the pointer: the disabled hover
    let hover = fill_of(WidgetState::DISABLED.union(WidgetState::HOVER)).ok_or("a hover fill")?;
    harness.hover_at(dead.center());
    harness.run_steps(SETTLE);
    assert!(
        fills_in(&harness, dead).contains(&hover),
        "the disabled hover {hover:?}"
    );
    let selected = |harness: &Harness<'static, App>| harness.state().demo_state.basic_list;
    let current = |harness: &Harness<'static, App>| harness.state().demo_state.basic_list_current;
    let key = |harness: &mut Harness<'static, App>, held: egui::Modifiers, key: egui::Key| {
        harness.key_press_modifiers(held, key);
        harness.run_steps(SETTLE);
    };
    let none = egui::Modifiers::NONE;
    let at = place(&harness, LIST_DISABLED).center();
    click(&mut harness, at, none);
    assert_eq!(selected(&harness), Some(LIST_DISABLED - 1), "the click");
    key(&mut harness, none, egui::Key::ArrowDown);
    assert_eq!(
        selected(&harness),
        Some(LIST_DISABLED + 1),
        "Down passes it"
    );
    key(&mut harness, none, egui::Key::ArrowUp);
    assert_eq!(selected(&harness), Some(LIST_DISABLED - 1), "Up passes it");
    key(&mut harness, egui::Modifiers::CTRL, egui::Key::ArrowDown);
    assert_eq!(selected(&harness), Some(LIST_DISABLED + 1), "Ctrl+Down");
    key(&mut harness, egui::Modifiers::CTRL, egui::Key::ArrowUp);
    assert_eq!(selected(&harness), Some(LIST_DISABLED - 1), "Ctrl+Up");
    // a press on the disabled row, then on the bar, the row before it current: kept
    let row_before = LIST_DISABLED - 1;
    for selected_before in [true, false] {
        let at = place(&harness, LIST_DISABLED).center();
        click(&mut harness, at, none);
        if !selected_before {
            click(&mut harness, at, egui::Modifiers::CTRL);
        }
        let held = selected_before.then_some(row_before);
        assert_eq!(
            selected(&harness),
            held,
            "set up, selected {selected_before}"
        );
        let dead = place(&harness, LIST_DISABLED + 1);
        click(&mut harness, dead.center(), none);
        assert!(
            harness.state().demo_state.basic_list_focused,
            "the press focuses"
        );
        assert_eq!(
            selected(&harness),
            held,
            "the press on it, {selected_before}"
        );
        assert_eq!(current(&harness), Some(row_before), "the press on it");
        let bar = harness.state().registry.places()["basic.list.scrollbar"];
        click(
            &mut harness,
            egui::pos2(bar.center().x, bar.top() + 2.0),
            none,
        );
        assert_eq!(selected(&harness), held, "the bar, {selected_before}");
        assert_eq!(current(&harness), Some(row_before), "the bar");
    }
    // none current: a press on it gives the focus alone; Down then chooses the first row
    let focused = harness.ctx.memory(egui::Memory::focused);
    if let Some(focused) = focused {
        harness.ctx.memory_mut(|m| m.surrender_focus(focused));
    }
    harness.run_steps(SETTLE);
    harness.state_mut().demo_state.basic_list = None;
    harness.state_mut().demo_state.basic_list_current = None;
    harness.run_steps(SETTLE);
    let dead = place(&harness, LIST_DISABLED + 1);
    click(&mut harness, dead.center(), none);
    assert!(harness.state().demo_state.basic_list_focused, "focused");
    assert_eq!(current(&harness), None, "none current");
    key(&mut harness, none, egui::Key::ArrowDown);
    assert_eq!(selected(&harness), Some(0), "Down chooses the first row");
    Ok(())
}

/// kde-more.md K293, K300 (the design triage's M20): with no current item in the Basic list, Left and
/// Right, with Ctrl and without, make the first row current and select it; a right or a middle
/// press on a row makes it current and selects it, as a left one does.
#[test]
fn the_lists_left_right_and_other_presses_act_as_measured() -> Result<(), String> {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
    let place = |harness: &Harness<'static, App>, n: usize| {
        harness.state().registry.places()[format!("basic.list.row_{n}").as_str()]
    };
    let selected = |harness: &Harness<'static, App>| harness.state().demo_state.basic_list;
    let current = |harness: &Harness<'static, App>| harness.state().demo_state.basic_list_current;
    let press = |harness: &mut Harness<'static, App>, at: egui::Pos2, button| {
        harness.hover_at(at);
        harness.step();
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            harness.step();
        }
        harness.run_steps(SETTLE);
    };
    for button in [egui::PointerButton::Secondary, egui::PointerButton::Middle] {
        harness.state_mut().demo_state.basic_list = None;
        harness.state_mut().demo_state.basic_list_current = None;
        harness.run_steps(SETTLE);
        let at = place(&harness, 2).center();
        press(&mut harness, at, button);
        assert!(
            harness.state().demo_state.basic_list_focused,
            "{button:?}: focused"
        );
        assert_eq!(current(&harness), Some(1), "{button:?}: current");
        assert_eq!(selected(&harness), Some(1), "{button:?}: selected");
    }
    for held in [egui::Modifiers::NONE, egui::Modifiers::CTRL] {
        for key in [egui::Key::ArrowLeft, egui::Key::ArrowRight] {
            harness.state_mut().demo_state.basic_list = None;
            harness.state_mut().demo_state.basic_list_current = None;
            harness.run_steps(SETTLE);
            assert!(
                harness.state().demo_state.basic_list_focused,
                "{held:?} {key:?}: the list keeps the focus"
            );
            harness.key_press_modifiers(held, key);
            harness.run_steps(SETTLE);
            assert_eq!(current(&harness), Some(0), "{held:?} {key:?}: current");
            assert_eq!(selected(&harness), Some(0), "{held:?} {key:?}: selected");
        }
    }
    Ok(())
}

/// kde-more.md K282: with a current item the Basic list's Left and Right, with Ctrl and
/// without, do nothing: the current item, the selection and egui's focus stay.
#[test]
fn the_lists_left_and_right_with_a_current_item_do_nothing() -> Result<(), String> {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
    let at = harness.state().registry.places()["basic.list.row_2"].center();
    harness.hover_at(at);
    harness.step();
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
    harness.run_steps(SETTLE);
    let held = harness.ctx.memory(|m| m.focused());
    assert!(held.is_some(), "the click focuses the list");
    for modifiers in [egui::Modifiers::NONE, egui::Modifiers::CTRL] {
        for key in [egui::Key::ArrowLeft, egui::Key::ArrowRight] {
            harness.key_press_modifiers(modifiers, key);
            harness.run_steps(SETTLE);
            let state = &harness.state().demo_state;
            assert_eq!(
                state.basic_list_current,
                Some(1),
                "{modifiers:?} {key:?}: current"
            );
            assert_eq!(state.basic_list, Some(1), "{modifiers:?} {key:?}: selected");
            assert_eq!(
                harness.ctx.memory(|m| m.focused()),
                held,
                "{modifiers:?} {key:?}: the focus stays"
            );
        }
    }
    Ok(())
}

/// The design ruling on probes P1 to P8, P2 (the probe row KP-2): with no current item, Left,
/// Right, Ctrl+PageUp, Ctrl+PageDown, PageUp, PageDown, Down and Ctrl+Down each make the first row
/// that is not disabled current and choose it, row 0 where it is enabled, row 1 where it is the
/// disabled one, Ctrl reported with the Ctrl keys (the showcase's own list has its third row
/// disabled, so `list_keys` is run with the first disabled too).
#[test]
fn the_lists_eight_keys_with_no_current_item_choose_the_first_enabled_row() {
    use egui::{Key, Modifiers};
    let ctx = egui::Context::default();
    for (dead, first) in [(crate::pages::basic::LIST_DISABLED, 0), (0, 1)] {
        assert_ne!(dead, first, "the first enabled row is not the disabled one");
        for (held, key) in [
            (Modifiers::NONE, Key::ArrowLeft),
            (Modifiers::NONE, Key::ArrowRight),
            (Modifiers::CTRL, Key::PageUp),
            (Modifiers::CTRL, Key::PageDown),
            (Modifiers::NONE, Key::PageUp),
            (Modifiers::NONE, Key::PageDown),
            (Modifiers::NONE, Key::ArrowDown),
            (Modifiers::CTRL, Key::ArrowDown),
        ] {
            let mut input = egui::RawInput::default();
            input.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: held,
            });
            let mut current = None;
            let mut chosen = None;
            let mut out = ctx.run_ui(input, |ui| {
                chosen = crate::pages::basic::list_keys(ui, &mut current, 2, dead);
            });
            out.textures_delta.clear();
            assert_eq!(
                (current, chosen),
                (Some(first), Some((first, held.ctrl))),
                "row {dead} disabled, {held:?} {key:?}"
            );
        }
    }
}

/// [`open_page`], then `preset` installed through the Theme row's path (`App::install`), on any
/// platform: `--theme` takes this platform's presets alone (`cli::theme_key`). The mode is
/// `theme`'s first, as the side panel's mode row sets it: an install sets the mode's theme
/// preference (`App::apply`), and under `System` egui draws the scheme the integration reports,
/// which the harness reports none of, so egui's fallback, dark (`egui::Options::fallback_theme`).
fn open_page_under(page: Page, theme: egui::Theme, preset: &str) -> Harness<'static, App> {
    open_page_under_at(page, theme, preset, None)
}

/// [`open_page_under`] in light at a text-scaling factor of `factor`, the Preferences dialog's
/// override over the preferences the showcase opened with (`Settings::prefs`), so both models'
/// themes of the choice are built at it (`App::rebuild_atlas`).
fn open_page_scaled(page: Page, preset: &str, factor: f32) -> Harness<'static, App> {
    open_page_under_at(page, egui::Theme::Light, preset, Some(factor))
}

fn open_page_under_at(
    page: Page,
    theme: egui::Theme,
    preset: &str,
    factor: Option<f32>,
) -> Harness<'static, App> {
    let mut harness = open_page(page, theme);
    if let Some(factor) = factor {
        let mut prefs = harness.state().atlas.asked().clone();
        prefs.text_scaling_factor = factor;
        harness.state_mut().settings.prefs = Some(prefs);
    }
    install_under(&mut harness, theme, preset);
    harness
}

/// `preset` installed into `harness` through the Theme row's path, in `theme`'s mode, as
/// [`open_page_under`] installs it; the installed atlas is named as the unpatched preset
/// resolves (`preset_name`), so a test checks the theme it runs under.
fn install_under(harness: &mut Harness<'static, App>, theme: egui::Theme, preset: &str) {
    let ctx = harness.ctx.clone();
    let mode = match theme {
        egui::Theme::Light => ModeChoice::Light,
        egui::Theme::Dark => ModeChoice::Dark,
    };
    harness.state_mut().set_mode(mode, &ctx);
    harness.state_mut().settings.theme = ThemeChoice::Preset(preset.to_owned());
    harness.state_mut().install(&ctx);
    harness.run_steps(4);
    assert_eq!(harness.state().theme_error, None, "{preset} installs");
    assert_eq!(harness.ctx.theme(), theme, "{preset} is drawn in {theme:?}");
    assert_eq!(
        Ok(harness.state().atlas.name()),
        preset_name(preset).as_deref(),
        "the installed atlas is {preset}'s"
    );
}

/// [`open_page_under`], then the patch `patch` makes of the installed 0.8.0 theme of `theme`'s
/// slot applied onto the four 0.8.0 themes of the showcase's atlas and installed as an install
/// keeps it (`OldAtlas::patched`, `App::adopt_pair`), as the gpui showcase's
/// `install_patched_breeze`: a test can make the installed values differ from the unpatched
/// preset's and so prove what it reads. The patched theme of `theme`'s
/// slot comes back with the harness; `patch` gives `None` where `preset` states nothing the
/// patch is made of.
fn open_patched(
    page: Page,
    theme: egui::Theme,
    preset: &str,
    patch: impl FnOnce(&native_theme::ResolvedTheme) -> Option<native_theme::ThemePatch>,
) -> Result<(Harness<'static, App>, native_theme::ResolvedTheme), String> {
    let mut harness = open_page_under(page, theme, preset);
    let atlas = harness.state().atlas.clone();
    let r = atlas
        .resolved(theme)
        .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?;
    let patch = patch(r).ok_or_else(|| format!("{preset} states nothing the patch is made of"))?;
    let patched = atlas.patched(&patch)?;
    let ctx = harness.ctx.clone();
    harness.state_mut().adopt_pair(&ctx, patched);
    harness.run_steps(4);
    let r = harness
        .state()
        .atlas
        .resolved(harness.ctx.theme())
        .ok_or("the patched atlas holds no 0.8.0 theme")?
        .clone();
    Ok((harness, r))
}

/// The AccessKit roles egui gives a widget: from egui 0.37.0 on a widget names its `Role` itself
/// in its `WidgetInfo`, and `WidgetType`, which egui 0.36.2 mapped to a role, is that `Role`
/// under its old name, the variants egui renamed tabled at `egui-0.37.0/src/lib.rs:642-659`
/// (`Label`, `Link`, `TextInput`, `Button`, `Image`, `CheckBox`, `RadioButton`, `ComboBox`,
/// `Slider`, `SpinButton`, `ColorWell`, `ProgressIndicator`, `Splitter`, `ScrollBar`, and
/// `DisclosureTriangle`, which a `CollapsingHeader` reports,
/// `egui-0.37.0/src/containers/collapsing_header.rs:589`, where 0.36.2 gave it `Button`), less
/// `Pane`, `Window`, `RadioGroup` and `Unknown`.
const WIDGET_ROLES: &[Role] = &[
    Role::Label,
    Role::Link,
    Role::TextInput,
    Role::Button,
    Role::Image,
    Role::CheckBox,
    Role::RadioButton,
    Role::ComboBox,
    Role::Slider,
    Role::SpinButton,
    Role::ColorWell,
    Role::ProgressIndicator,
    Role::Splitter,
    Role::ScrollBar,
    Role::DisclosureTriangle,
];

/// A test per page of [`Page::ALL`], named after the page, each `$run(page, $arg...)`, so that
/// nextest runs the pages in parallel. The `match` names every page: a page added to [`Page`]
/// and not here fails to compile.
macro_rules! per_page {
    ($run:ident $(, $arg:expr)*) => {
        const _: fn(Page) = |page| match page {
            Page::Basic
            | Page::Buttons
            | Page::Inputs
            | Page::Selection
            | Page::Range
            | Page::Data
            | Page::Text
            | Page::Containers
            | Page::Overlays
            | Page::Colour
            | Page::Icons
            | Page::ThemeMap => {}
        };
        #[test]
        fn basic() -> Result<(), String> {
            $run(Page::Basic $(, $arg)*)
        }
        #[test]
        fn buttons() -> Result<(), String> {
            $run(Page::Buttons $(, $arg)*)
        }
        #[test]
        fn inputs() -> Result<(), String> {
            $run(Page::Inputs $(, $arg)*)
        }
        #[test]
        fn selection() -> Result<(), String> {
            $run(Page::Selection $(, $arg)*)
        }
        #[test]
        fn range() -> Result<(), String> {
            $run(Page::Range $(, $arg)*)
        }
        #[test]
        fn data() -> Result<(), String> {
            $run(Page::Data $(, $arg)*)
        }
        #[test]
        fn text() -> Result<(), String> {
            $run(Page::Text $(, $arg)*)
        }
        #[test]
        fn containers() -> Result<(), String> {
            $run(Page::Containers $(, $arg)*)
        }
        #[test]
        fn overlays() -> Result<(), String> {
            $run(Page::Overlays $(, $arg)*)
        }
        #[test]
        fn colour() -> Result<(), String> {
            $run(Page::Colour $(, $arg)*)
        }
        #[test]
        fn icons() -> Result<(), String> {
            $run(Page::Icons $(, $arg)*)
        }
        #[test]
        fn theme_map() -> Result<(), String> {
            $run(Page::ThemeMap $(, $arg)*)
        }
    };
}

/// A test per preset of the 0.8.0 model ([`native_theme::Preset::ALL`]), named after the
/// preset, each `$run(preset, $arg…)`, so that nextest runs the presets in parallel, and a test
/// that the tests name every preset.
macro_rules! per_preset {
    ($run:ident $(, $arg:expr)*) => {
        const PRESETS: &[native_theme::Preset] = &[
            native_theme::Preset::Adwaita,
            native_theme::Preset::KdeBreeze,
            native_theme::Preset::MacosMonterey,
            native_theme::Preset::MacosTahoe,
            native_theme::Preset::Windows11,
            native_theme::Preset::Material3,
            native_theme::Preset::Ios13,
        ];
        #[test]
        fn every_preset_has_its_test() {
            assert_eq!(PRESETS, native_theme::Preset::ALL);
        }
        #[test]
        fn adwaita() -> Result<(), String> {
            $run(native_theme::Preset::Adwaita $(, $arg)*)
        }
        #[test]
        fn kde_breeze() -> Result<(), String> {
            $run(native_theme::Preset::KdeBreeze $(, $arg)*)
        }
        #[test]
        fn macos_monterey() -> Result<(), String> {
            $run(native_theme::Preset::MacosMonterey $(, $arg)*)
        }
        #[test]
        fn macos_tahoe() -> Result<(), String> {
            $run(native_theme::Preset::MacosTahoe $(, $arg)*)
        }
        #[test]
        fn windows_11() -> Result<(), String> {
            $run(native_theme::Preset::Windows11 $(, $arg)*)
        }
        #[test]
        fn material_3() -> Result<(), String> {
            $run(native_theme::Preset::Material3 $(, $arg)*)
        }
        #[test]
        fn ios_13() -> Result<(), String> {
            $run(native_theme::Preset::Ios13 $(, $arg)*)
        }
    };
}

/// [`every_widget_reports_itself_on`] each page under the test preset in light and in dark: one
/// test per mode and page.
mod every_widget_reports_itself {
    mod light {
        use super::super::*;
        per_page!(every_widget_reports_itself_on, egui::Theme::Light);
    }
    mod dark {
        use super::super::*;
        per_page!(every_widget_reports_itself_on, egui::Theme::Dark);
    }
}

fn every_widget_reports_itself_on(page: Page, theme: egui::Theme) -> Result<(), String> {
    let mut harness = open_page_under(page, theme, TEST_PRESET);
    let hold = harness
        .state()
        .hold_zone
        .ok_or("the inspector reports its content rect")?;
    // egui's own node id (`Id::accesskit_id`, `egui/src/id.rs:103`): accesskit_consumer's
    // `Node::id` is a type of its own, `locate().0` the id egui gave the node.
    let ids: Vec<egui::accesskit::NodeId> = harness
        .query_all(By::new().predicate(|n| WIDGET_ROLES.contains(&n.role())))
        .filter(|n| !hold.intersects(n.rect()))
        .map(|n| n.accesskit_node().locate().0)
        .collect();
    assert!(!ids.is_empty(), "{page:?} has no widget node");
    for id in ids {
        let Some(node) = harness
            .query_all(By::new().predicate(move |n| n.locate().0 == id))
            .next()
        else {
            continue;
        };
        node.scroll_to_me();
        // The scroll lands on the third pass after the request (measured on the Text page), two
        // passes later in a scroll area nested in the page's that lay outside its view, which
        // `demo::nested_scroll` hands the request again `demo::REPLAY_PASSES` passes on.
        harness.run_steps(3 + usize::from(crate::demo::REPLAY_PASSES));
        // A node egui creates itself, whose id no helper sees (§13.2): a scroll bar
        // (`egui-0.37.0/src/containers/scroll_area.rs:1473`), a window's resize handle or a
        // panel's (`Role::Splitter`: `egui-0.37.0/src/containers/window.rs:1087`,
        // `containers/panel.rs:1202`), or a node inside a `Window`'s AccessKit node — its
        // title bar's collapse and close buttons (`window.rs:1396-1410`, `:1488-1491`).
        let Some((rect, egui_own)) = harness
            .query_all(By::new().predicate(move |n| n.locate().0 == id))
            .next()
            .map(|n| {
                let node = n.accesskit_node();
                let mut in_window = false;
                let mut parent = node.parent();
                while let Some(p) = parent {
                    // The tree's root is the viewport's own `Window` node: not an egui
                    // `Window`.
                    in_window |= p.role() == Role::Window && p.parent().is_some();
                    parent = p.parent();
                }
                let own = matches!(node.role(), Role::ScrollBar | Role::Splitter) || in_window;
                (n.rect(), own)
            })
        else {
            continue;
        };
        // `Node::rect` is the untransformed rect (`egui/src/response.rs:912-917`): a node
        // in a transformed layer — the `Scene`'s — is hovered through its layer's
        // transform, as `centre_of` does, where a record gives the layer.
        let layer = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.id.accesskit_id() == id)
            .map(|r| r.layer);
        let global = layer
            .and_then(|l| harness.ctx.layer_transform_to_global(l))
            .map_or(rect, |t| t.mul_rect(rect));
        hover_and_settle(&mut harness, global.center());
        let app = harness.state();
        let records = app.registry.records();
        // A node only a layout box holds — the page's own scroll bar in the central
        // panel — is no Widget Info target (R11): hovering it keeps what is shown.
        if !records
            .iter()
            .any(|r| r.target && r.contains_pointer && r.rect.contains(global.center()))
        {
            continue;
        }
        let shown = app
            .registry
            .shown()
            .ok_or_else(|| format!("{page:?} {theme:?}: nothing shown for node {id:?}"))?;
        let node_recorded = records.iter().any(|r| r.id.accesskit_id() == id);
        let own = shown.id.accesskit_id() == id;
        // A recorded node scrolled to is shown its whole height, which a hover at its centre
        // alone does not prove: a row a nested scroll area left 2 points in view, its centre
        // over the area above it. Not its whole width: a row wider than its area, the
        // Containers page's "ScrollArea (both)", reaches past it on the right.
        for r in records.iter().filter(|r| r.id.accesskit_id() == id) {
            let shown_rows = r.rect.y_range().expand(0.5);
            assert!(
                shown_rows.contains(rect.top()) && shown_rows.contains(rect.bottom()),
                "{page:?} {theme:?}: node {id:?} at {rect:?} is shown at {:?} alone",
                r.rect
            );
        }
        // Else the info of a non-container widget whose rect contains the node's; for a
        // node egui creates itself (and no helper records), the innermost record's,
        // container or not (§13.2), which holds the node's centre where the node reaches
        // past it, as a panel's resize handle (`Role::Splitter`) straddles its panel's
        // edge. A record is clipped to what is shown and the node is
        // not: the last node of a page scrolled to its end may reach a fraction of a
        // pixel past the page's clip, so the rects compare within half a pixel.
        let by_record = records.iter().any(|r| {
            r.id == shown.id
                && (r.rect.expand(0.5).contains_rect(rect)
                    || (egui_own && !node_recorded && r.rect.contains(global.center())))
                && (!r.container || (egui_own && !node_recorded))
        });
        assert!(
            own || by_record,
            "{page:?} {theme:?}: node {id:?} at {rect:?} shows {} ({:?})",
            shown.info.kind,
            shown.id
        );
    }
    Ok(())
}

/// Every input on every page has an accessible name (`Harness::unnamed_widgets`,
/// `egui_kittest-0.37.0/src/accessibility.rs`). kittest checks it itself only where a run settles
/// (`Harness::try_run`, `egui_kittest-0.37.0/src/lib.rs`), which a visible spinner keeps the
/// Range page from doing, so each page is checked here once it is open.
#[test]
fn every_page_names_its_inputs() {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        for page in Page::ALL {
            let harness = open_page(page, theme);
            let unnamed = harness.unnamed_widgets();
            assert!(
                unnamed.is_empty(),
                "{page:?} {theme:?}: inputs with no accessible name: {unnamed:#?}"
            );
        }
    }
}

/// Widget Info states what egui draws where a `mapping.toml` row records it in its `note` (E5,
/// E7): under TEST_PRESET, which states no `button.body(NONE).padding` and a check box radius
/// above egui's cap, a button's padding and least-height rows and a checked box's radius row carry
/// their row's note after the route: under [`UNSTATED_PRESET`], which states no
/// `button.body(NONE).padding`, and whose check box radius is its `layout.corner_radius`.
#[test]
fn widget_info_carries_the_mapping_notes() -> Result<(), String> {
    let note = |manifest: &Manifest, home: &str| {
        manifest
            .rows
            .iter()
            .find(|r| r.home == home)
            .and_then(|r| r.note.clone())
            .ok_or(format!("mapping.toml's {home} row has no note"))
    };
    let elements = crate::elements::showcase_elements().unwrap_or_default();
    for (page, kind, homes) in [
        (
            Page::Buttons,
            "button (enabled)",
            &[
                "button.body(NONE).padding.left",
                "button.body(NONE).min_size[1]",
            ][..],
        ),
        (
            Page::Selection,
            "checkbox (checked)",
            &[
                "checkbox.indicator(NONE).corners",
                "checkbox.indicator(NONE).min_size[0]",
            ][..],
        ),
    ] {
        let mut harness = open_page_under(page, egui::Theme::Light, UNSTATED_PRESET);
        let pos = centre_of(&harness, kind);
        hover_and_settle(&mut harness, pos);
        let shown = harness.state().registry.shown().cloned().expect("shown");
        assert_eq!(shown.info.kind, kind);
        let (manifest, json) = manifest_and_json(&harness)?;
        let [_, right, _, left] =
            native_theme_egui::padding_of(&json.theme.button.body(native_theme::WidgetState::NONE));
        assert!(
            left.is_none() && right.is_none(),
            "{UNSTATED_PRESET} states a button padding across, so the padding note shows no \
             default"
        );
        let view = crate::info::InfoView::of(
            &shown,
            &elements,
            &manifest,
            (&json, UNSTATED_PRESET),
            (&harness.state().atlas, &harness.ctx),
        );
        for home in homes {
            let row = view
                .rows
                .iter()
                .find(|r| r.leaf == *home)
                .ok_or(format!("{kind}: no {home} row"))?;
            let note = note(&manifest, home)?;
            assert!(
                row.how.ends_with(&format!("; {note}")),
                "{kind}: {home}'s route {:?} does not end in its note {note:?}",
                row.how
            );
        }
    }
    Ok(())
}

/// E10: the Inputs page's `CompletionPopup` offers the bundled presets whose key begins with the
/// word typed into its field, and Enter takes the selected one.
#[test]
fn the_completion_popup_completes_a_presets_key() {
    let mut harness = open_page(Page::Inputs, egui::Theme::Light);
    harness
        .get_by_role_and_label(Role::TextInput, "CompletionPopup")
        .click();
    harness.run_steps(SETTLE);
    harness
        .get_by_role_and_label(Role::TextInput, "CompletionPopup")
        .type_text("adw");
    harness.run_steps(SETTLE);
    assert!(
        harness.query_by_label("adwaita").is_some(),
        "the popup offers no adwaita row"
    );
    harness.key_press(egui::Key::Enter);
    harness.run_steps(SETTLE);
    assert_eq!(harness.state().demo_state.completion, "adwaita");
}

/// K224: under kde-breeze the disabled button with an icon and the disabled menu item with one
/// draw the greys of the icon's colours (`icons::custom_icon_to_gray_image`): egui loads those
/// bytes only where the picture is painted.
#[cfg(feature = "material-icons")]
#[test]
fn a_disabled_icon_is_drawn_in_its_greys() {
    use native_theme::icons::{IconRole, IconSet};
    use native_theme_egui::icons::{
        IconContext, IconKey, custom_icon_to_gray_image, custom_icon_to_image,
    };
    for page in [Page::Buttons, Page::Overlays] {
        let mut harness = open_page_under(page, egui::Theme::Light, "kde-breeze");
        harness.state_mut().settings.icon = IconSetChoice::Material;
        harness.run_steps(SETTLE);
        let r = harness.state().atlas.shown(&harness.ctx).expect("a theme");
        let size = match page {
            Page::Buttons => native_theme_egui::icon_size(r, IconContext::Small).ok(),
            _ => crate::pages::overlays::menu_icon_size(Some(r)),
        };
        let key = IconKey::role(IconRole::ActionSave, IconSet::Material)
            .size(size.expect("a stated size"))
            .tint(harness.ctx.global_style().visuals.text_color());
        let uri = |image: Option<egui::Image<'static>>| {
            let image = image.expect("the set's Save icon");
            image.uri().expect("a URI").to_owned()
        };
        let role = IconRole::ActionSave;
        let grey = uri(custom_icon_to_gray_image(&harness.ctx, &role, &key));
        let own = uri(custom_icon_to_image(&harness.ctx, &role, &key));
        assert_ne!(grey, own, "the premise");
        if page == Page::Overlays {
            assert!(
                harness.ctx.try_load_bytes(&grey).is_err(),
                "before the menu"
            );
            harness.get_by_label("With icon").click();
            harness.run_steps(SETTLE);
        }
        assert!(harness.ctx.try_load_bytes(&grey).is_ok(), "{page:?}");
    }
}

#[test]
fn no_id_is_recorded_twice() {
    for page in Page::ALL {
        let harness = open_page(page, egui::Theme::Light);
        assert_no_id_twice(&harness);
    }
}

#[test]
fn the_innermost_hovered_target_wins() {
    let mut harness = open_page(Page::Overlays, egui::Theme::Light);
    harness.get_by_label("Open modal").click();
    harness.run_steps(SETTLE);
    let pos = centre_of(&harness, "modal buttons");
    hover_and_settle(&mut harness, pos);
    assert_eq!(shown_kind(&harness), Some("modal buttons"));
    let frame = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "modal")
        .map(|r| r.rect)
        .expect("modal record");
    hover_and_settle(&mut harness, frame.left_top() + egui::vec2(2.0, 2.0));
    assert!(
        harness
            .state()
            .registry
            .shown()
            .is_some_and(|s| s.info.seams.contains(&Seam::Surface(Surface::Dialog))),
        "beside the button the dialog surface wins"
    );
    harness.key_press(egui::Key::Escape);
    harness.run_steps(SETTLE);

    let mut harness = open_page(Page::Containers, egui::Theme::Light);
    let pos = centre_of(&harness, "card checkbox");
    hover_and_settle(&mut harness, pos);
    assert_eq!(shown_kind(&harness), Some("card checkbox"));
    // The Scene lies below the 720-point window as the page opens (its button's centre measured
    // at y 937.5 under TEST_PRESET), where no pointer reaches it: `ui.columns`' first column,
    // under the Scene, is scrolled into view, which brings the Scene into the window with it.
    harness.get_by_label("ui.columns: column 0").scroll_to_me();
    harness.run_steps(3);
    let pos = centre_of(&harness, "scene button");
    hover_and_settle(&mut harness, pos);
    assert_eq!(
        shown_kind(&harness),
        Some("scene button"),
        "a widget inside the Scene, hovered through its layer transform"
    );
}

#[test]
fn instances_are_distinct() {
    let mut harness = open_page(Page::Selection, egui::Theme::Light);
    let pos = centre_of(&harness, "checkbox (unchecked)");
    hover_and_settle(&mut harness, pos);
    let unchecked = harness.state().registry.shown().cloned().expect("shown");
    let pos = centre_of(&harness, "checkbox (checked)");
    hover_and_settle(&mut harness, pos);
    let checked = harness.state().registry.shown().cloned().expect("shown");
    assert!(unchecked.info.seams.contains(&Seam::Role(
        native_theme_egui::Role::Checkbox,
        RoleVariant::Normal
    )));
    assert!(checked.info.seams.contains(&Seam::Role(
        native_theme_egui::Role::Checkbox,
        RoleVariant::Selected
    )));
    let read = manifest_and_json(&harness);
    assert!(read.is_ok(), "{read:?}");
    let Ok((manifest, json)) = read else { return };
    let elements = crate::elements::showcase_elements().unwrap_or_default();
    assert!(!elements.is_empty(), "the element list parses");
    let scheme = (&harness.state().atlas, &harness.ctx);
    let text = |shown| {
        crate::info::InfoView::of(shown, &elements, &manifest, (&json, TEST_PRESET), scheme).text()
    };
    let (a, b) = (text(&unchecked), text(&checked));
    assert_ne!(
        a, b,
        "the unchecked and checked infos list the same rows and values"
    );

    let mut harness = open_page(Page::Buttons, egui::Theme::Light);
    let pos = centre_of(&harness, "button (enabled)");
    hover_and_settle(&mut harness, pos);
    let enabled = harness.state().registry.shown().cloned().expect("shown");
    let pos = centre_of(&harness, "button (disabled)");
    hover_and_settle(&mut harness, pos);
    let disabled = harness.state().registry.shown().cloned().expect("shown");
    assert!(enabled.info.seams.contains(&Seam::Role(
        native_theme_egui::Role::Button,
        RoleVariant::Normal
    )));
    assert!(disabled.info.seams.contains(&Seam::Role(
        native_theme_egui::Role::Button,
        RoleVariant::Disabled
    )));
}

/// §10.4: the Overlays page's context-menu target is a label drawn in the base style, so its
/// info names the base style alone and lists no row the `Role::Menu` seam adds; the menu it
/// opens is the instance drawn in `Role::Menu`, and its record says so (M9-109).
#[test]
fn the_context_menus_target_is_the_base_style_and_its_menu_the_menu_role() {
    const TARGET: &str = "Right-click here for a context menu";
    let menu = Seam::Role(native_theme_egui::Role::Menu, RoleVariant::Normal);
    let mut harness = open_page(Page::Overlays, egui::Theme::Light);
    let pos = harness.get_by_label(TARGET).rect().center();
    hover_and_settle(&mut harness, pos);
    let shown = harness
        .state()
        .registry
        .shown()
        .cloned()
        .expect("hovering the target shows its info");
    assert_eq!(
        shown.info.seams,
        vec![Seam::Base],
        "{}: the target is drawn in the base style",
        shown.info.kind
    );
    let read = manifest_and_json(&harness);
    assert!(read.is_ok(), "{read:?}");
    let Ok((manifest, json)) = read else { return };
    // By home, as Widget Info lists an unlisted instance's rows.
    let base: BTreeSet<&str> = manifest
        .rows_for(&Seam::Base)
        .into_iter()
        .flat_map(|r| r.homes_on(TEST_PRESET).iter().map(String::as_str))
        .collect();
    let menu_only: BTreeSet<&str> = manifest
        .rows_for(&menu)
        .into_iter()
        .flat_map(|r| r.homes_on(TEST_PRESET).iter().map(String::as_str))
        .filter(|home| !base.contains(home))
        .collect();
    assert!(!menu_only.is_empty(), "Role::Menu adds no row to the base");
    let elements = listed_elements();
    let scheme = (&harness.state().atlas, &harness.ctx);
    let view =
        crate::info::InfoView::of(&shown, &elements, &manifest, (&json, TEST_PRESET), scheme);
    let menu_rows: Vec<&str> = view
        .rows
        .iter()
        .map(|r| r.leaf.as_str())
        .filter(|leaf| menu_only.contains(leaf))
        .collect();
    assert!(
        menu_rows.is_empty(),
        "the base-style target lists Role::Menu rows: {menu_rows:?}"
    );

    harness.get_by_label(TARGET).click_secondary();
    harness.run_steps(2);
    let open: Vec<&Vec<Seam>> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "context menu (open)")
        .map(|r| &r.info.seams)
        .collect();
    assert!(
        !open.is_empty() && open.iter().all(|seams| seams.contains(&menu)),
        "the open context menu's records: {open:?}"
    );
}

/// The fill and the label colour egui painted the Basic page's button of kind `kind`, lettered
/// `text`, in this pass: the `Shape::Rect` at its record's place, and its label's galley.
fn button_paint(
    harness: &Harness<'_, App>,
    kind: &str,
    text: &str,
    id: &str,
) -> Result<(egui::Color32, egui::Color32), String> {
    let rect = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == kind)
        .map(|r| r.rect)
        .ok_or_else(|| format!("no {kind} record"))?;
    let fill = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(r) if r.rect == rect => Some(r.fill),
            _ => None,
        })
        .ok_or_else(|| format!("no frame painted at the {kind}'s place {rect:?}"))?;
    let label = painted_label_colour(harness, text, id)
        .ok_or_else(|| format!("no label {text:?} painted in {id}"))?;
    Ok((fill, label))
}

/// The Basic page's toggle's colours while on under `r` (`pages::basic::toggle_on_at`, asked
/// with the checked flag alone).
fn toggle_on(r: Option<&native_theme::ResolvedTheme>) -> crate::pages::basic::ToggleOn {
    use native_theme::{ButtonQuery, WidgetState};
    crate::pages::basic::toggle_on_at(r, ButtonQuery::new(WidgetState::CHECKED))
}

/// The first bundled preset whose 0.8.0 theme, light, states neither checked colour of the
/// toggle (`pages::basic::toggle_on_at`), with that theme.
fn unchecked_preset() -> Result<(&'static str, native_theme::ResolvedTheme), String> {
    use crate::pages::basic::ToggleOn;
    use native_theme::{Preset, Theme, ThemeContext};
    let none = ToggleOn {
        fill: None,
        text: None,
    };
    Preset::ALL
        .iter()
        .find_map(|preset| {
            let r = Theme::preset(*preset).resolve(&ThemeContext::light());
            (toggle_on(Some(&r)) == none).then_some((preset.as_str(), r))
        })
        .ok_or_else(|| "every preset offered here states a checked fill or label colour".to_owned())
}

/// Under a preset whose 0.8.0 theme states no checked colours (`button.body(CHECKED).fill`,
/// `button.label(CHECKED).color`), the Basic page's "On" toggle is egui's own selected button
/// (`pages::basic::toggle_on_at`, 0.8.0 spec §10 rules 0 and 0a): painted in the fill and the label
/// colour of the suggested-action button beside it, egui's selected one too, not in another
/// state's colours, and its Widget Info names egui's own under *Not themeable* (M9-111).
#[test]
fn the_toggle_that_is_on_names_the_home_its_fill_is_drawn_in() -> Result<(), String> {
    use crate::pages::basic::ToggleOn;
    use native_theme::WidgetState;
    let (key, r) = unchecked_preset()?;
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, key);
    let installed = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .map(|r| toggle_on(Some(r)));
    assert_eq!(
        installed,
        Some(ToggleOn {
            fill: None,
            text: None
        }),
        "{key}: the installed theme's toggle"
    );
    let on = button_paint(
        &harness,
        "toggle button (on)",
        "On",
        "basic.buttons.toggle_on",
    )?;
    let primary = button_paint(
        &harness,
        "button (suggested action)",
        "Primary",
        "basic.buttons.primary",
    )?;
    assert_eq!(
        on, primary,
        "{key}: the toggle while on is the selected button"
    );
    let pressed = crate::demo::drawn_state_fill(&r.button.body(WidgetState::PRESSED));
    let hovered = crate::demo::drawn_state_fill(&r.button.body(WidgetState::HOVER));
    assert!(
        pressed != Some(on.0) && hovered != Some(on.0),
        "{key}: the toggle while on takes another state's fill: {on:?}"
    );
    let fill = ToggleOn::OWN_FILL;
    let text = ToggleOn::OWN_TEXT;
    let pos = centre_of(&harness, "toggle button (on)");
    hover_and_settle(&mut harness, pos);
    let shown = harness
        .state()
        .registry
        .shown()
        .cloned()
        .expect("hovering the toggle shows its info");
    assert_eq!(
        shown.info.element.as_deref(),
        Some("basic.buttons.toggle_on")
    );
    let lines: Vec<String> = shown
        .info
        .not_themeable
        .iter()
        .map(|(what, note)| format!("{what}: {note}"))
        .collect();
    let names = |unstated: &str, drawn: &str| {
        lines
            .iter()
            .any(|line| line.contains(unstated) && line.contains(drawn))
    };
    assert!(
        names("button.body(CHECKED).fill", fill),
        "{key}: no Not themeable line says the fill is {fill}: {lines:?}"
    );
    assert!(
        names("button.label(CHECKED).color", text),
        "{key}: no Not themeable line says the text colour is {text}: {lines:?}"
    );
    Ok(())
}

/// `toggle_on_at` asks each home with the checked flag alone and takes no other state's colours:
/// without a 0.8.0 theme, and under a theme stating no checked colour, nothing (egui's own
/// selected button); under a patched `button.body(CHECKED).fill` and `button.label(CHECKED)
/// .color`, magenta, on a preset stating no checked colour, the Basic page's "On" toggle is
/// painted in them and its Widget Info names no fallback; with the fill alone patched, the fill is the
/// patched one and the label egui's selected button's, the suggested-action button's beside it.
#[test]
fn the_toggle_takes_the_checked_colours_alone() -> Result<(), String> {
    use crate::pages::basic::ToggleOn;
    use native_theme::{ButtonRule, Paint, PartPatch, TextPatch, ThemePatch, WidgetState};
    assert_eq!(
        toggle_on(None),
        ToggleOn {
            fill: None,
            text: None
        }
    );
    let magenta = native_theme::Color::from_srgb8(255, 0, 255, 255);
    let want = egui::Color32::from_rgb(255, 0, 255);
    let both = |_: &native_theme::ResolvedTheme| {
        Some(
            ThemePatch::new().button(
                ButtonRule::new()
                    .states(WidgetState::CHECKED)
                    .body(PartPatch::new().fill(Paint::Solid(magenta)))
                    .label(TextPatch::new().color(magenta)),
            ),
        )
    };
    let (key, _) = unchecked_preset()?;
    let (harness, r) = open_patched(Page::Basic, egui::Theme::Light, key, both)?;
    assert_eq!(
        toggle_on(Some(&r)),
        ToggleOn {
            fill: Some(want),
            text: Some(want)
        }
    );
    let on = button_paint(
        &harness,
        "toggle button (on)",
        "On",
        "basic.buttons.toggle_on",
    )?;
    assert_eq!(on, (want, want), "the patched checked fill and label");
    let notes = element_notes(&harness, "basic.buttons.toggle_on");
    assert!(
        notes
            .iter()
            .flatten()
            .all(|line| !line.contains("(CHECKED)")),
        "a stated checked colour is named as unstated: {notes:?}"
    );

    let fill_only = |_: &native_theme::ResolvedTheme| {
        Some(
            ThemePatch::new().button(
                ButtonRule::new()
                    .states(WidgetState::CHECKED)
                    .body(PartPatch::new().fill(Paint::Solid(magenta))),
            ),
        )
    };
    let (harness, r) = open_patched(Page::Basic, egui::Theme::Light, key, fill_only)?;
    let stated = toggle_on(Some(&r));
    assert_eq!(stated.fill, Some(want), "the patched checked fill");
    let on = button_paint(
        &harness,
        "toggle button (on)",
        "On",
        "basic.buttons.toggle_on",
    )?;
    let primary = button_paint(
        &harness,
        "button (suggested action)",
        "Primary",
        "basic.buttons.primary",
    )?;
    assert_eq!(on.0, want, "the patched checked fill is painted");
    assert_eq!(
        stated.text, None,
        "{key}: a checked label colour beside the patched fill"
    );
    assert_eq!(
        on.1, primary.1,
        "an unstated checked label is egui's selected button's"
    );
    Ok(())
}

/// The mixed check box reads the mixed state from the 0.8.0 model (`native_theme_egui::mixed_checkbox`,
/// 0.8.0 spec §2 `from_state`): on kde-breeze with a rule for `INDETERMINATE` stating the box's
/// fill and outline and the mark's colour, the box is painted in that fill and outline and its dash
/// in that colour, and its label keeps the unchecked box's colour.
#[test]
fn the_mixed_box_reads_the_mixed_state() -> Result<(), String> {
    let rule = "[[widgets.checkbox.rules]]\nstates = [\"indeterminate\"]\n\
                indicator.fill = \"#ff00ff\"\n\
                indicator.stroke = { width = 3.0, color = \"#00ff00\" }\n\
                checkmark.color = \"#0000ff\"\n";
    let (harness, r) = open_patched(Page::Selection, egui::Theme::Light, "kde-breeze", |_| {
        native_theme::ThemePatch::from_toml(rule).ok()
    })?;
    let [magenta, green, blue] = [[0xff, 0, 0xff], [0, 0xff, 0], [0, 0, 0xff]]
        .map(|[r, g, b]| egui::Color32::from_rgb(r, g, b));
    let mut visuals = egui::Visuals::light();
    let notes = native_theme_egui::mixed_checkbox(&r, egui::Theme::Light, &mut visuals);
    let rest = visuals.widgets.inactive;
    assert_eq!(
        (
            rest.bg_fill,
            rest.bg_stroke,
            rest.fg_stroke.color,
            notes.len()
        ),
        (magenta, egui::Stroke::new(3.0, green), blue, 0),
        "the mixed state's stated values"
    );
    let rect = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "checkbox (indeterminate)")
        .map(|r| r.rect)
        .ok_or("no mixed box recorded")?;
    let shapes = &harness.output().shapes;
    let boxed = shapes.iter().any(|c| {
        matches!(&c.shape, egui::Shape::Rect(s)
            if rect.intersects(s.rect) && s.fill == magenta
                && s.stroke == egui::Stroke::new(3.0, green))
    });
    let dash = shapes.iter().any(|c| {
        matches!(&c.shape, egui::Shape::LineSegment { points, stroke }
            if rect.contains(points[0]) && stroke.color == blue)
    });
    assert!(boxed, "the mixed box is not in the stated fill and outline");
    assert!(
        dash,
        "the mixed box's dash is not in the stated mark colour"
    );
    let label = shapes.iter().find_map(|c| match &c.shape {
        egui::Shape::Text(s) if s.galley.job.text == "Indeterminate" => {
            s.galley.job.sections.first().map(|s| s.format.color)
        }
        _ => None,
    });
    assert_ne!(label, Some(blue), "the label takes the mark's colour");
    Ok(())
}

/// A radio button and a check box take no selected flag of their own: the checked look is
/// `RoleVariant::Selected` (§4.4), picked per instance from its state; the mixed box is the
/// unchecked one with what the theme states for the mixed state (`native_theme_egui::mixed_checkbox`).
#[test]
fn a_checked_radio_or_box_is_drawn_selected() {
    use native_theme_egui::Role;
    let variant_of = |harness: &Harness<'_, App>, kind: &str, role: Role| {
        let seams: Vec<Seam> = harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == kind)
            .flat_map(|r| r.info.seams.clone())
            .collect();
        match seams.as_slice() {
            [Seam::Role(of, variant)] if *of == role => *variant,
            other => panic!("{kind} recorded {other:?}"),
        }
    };
    let mut harness = open_page(Page::Selection, egui::Theme::Light);
    assert_eq!(
        variant_of(&harness, "checkbox (indeterminate)", Role::Checkbox),
        RoleVariant::Normal
    );
    for (kind, variant) in [
        ("RadioButton", RoleVariant::Selected),
        ("ui.radio", RoleVariant::Normal),
        ("ui.radio_value", RoleVariant::Normal),
    ] {
        let at_start = variant_of(&harness, kind, Role::Radio);
        assert_eq!(at_start, variant, "{kind} at start");
    }
    harness.get_by_label("ui.radio_value").click();
    harness.run_steps(2);
    for (kind, variant) in [
        ("RadioButton", RoleVariant::Normal),
        ("ui.radio", RoleVariant::Normal),
        ("ui.radio_value", RoleVariant::Selected),
    ] {
        let clicked = variant_of(&harness, kind, Role::Radio);
        assert_eq!(clicked, variant, "{kind} after a click");
    }
}

/// §10.4: no widget is drawn with a seam its info does not name. A widget recorded with the
/// base style is drawn on a `Ui` holding the base style, never inside a role's body (a status
/// bar, a dialog, a window, a card), where its info would list the base style's rows while it
/// is painted with the role's.
#[test]
fn a_base_widget_is_drawn_in_the_base_style() {
    for page in Page::ALL {
        let mut harness = open_page(page, egui::Theme::Light);
        for label in ["Open window", "Open modal"] {
            if harness.query_all_by_label(label).next().is_some() {
                harness.get_by_label(label).click();
                harness.run_steps(2);
            }
        }
        let ctx = harness.ctx.clone();
        harness.state_mut().run_action(Action::OpenAbout, &ctx);
        harness.run_steps(2);
        let off = &harness.state().registry.base_off_base;
        assert!(
            off.is_empty(),
            "{page:?}: recorded as the base style, drawn in another: {off:?}"
        );
    }
}

/// A rebuild that fails keeps the installed atlas and its fonts as they were: installing it
/// again does not register the semibold faces a second time beside the first ones.
#[test]
fn a_failed_rebuild_keeps_the_installed_fonts() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let faces = |h: &Harness<'_, App>| h.ctx.fonts(|f| f.definitions().font_data.len());
    let before = faces(&harness);
    let ctx = harness.ctx.clone();
    harness.state_mut().settings.theme = ThemeChoice::Preset("no-such-preset".to_string());
    harness.state_mut().install(&ctx);
    harness.run_steps(SETTLE);
    assert!(
        harness.state().theme_error.is_some(),
        "the rebuild must fail"
    );
    assert_eq!(faces(&harness), before);
}

/// A platform preset other than [`TEST_PRESET`], installed through `App::install` on any
/// platform, and its atlas: the watcher's rebuilt atlas in the hand-off tests, told from the
/// installed one by its name.
#[cfg(feature = "watch")]
const OTHER_PRESET: &str = "windows-11";

/// The atlas `App::rebuild_atlas` builds of the preset `name` alone, no palette over it and none
/// of the user's preferences, its context's source the desktop's settings `system` (an error:
/// none read), as an install or the watcher's rebuild builds it.
fn preset_atlas_on(
    name: &str,
    system: &crate::app::System,
) -> Result<crate::app::OldAtlas, crate::app::BuildError> {
    let mut settings = Settings::for_tests();
    settings.theme = ThemeChoice::Preset(name.to_owned());
    App::rebuild_atlas(&settings, system).map(|(atlas, _)| atlas)
}

/// [`preset_atlas_on`] with no desktop settings read, as the watcher's record holds a rebuild.
#[cfg(feature = "watch")]
fn rebuilt(name: &str) -> Result<crate::app::OldAtlas, crate::app::BuildError> {
    preset_atlas_on(name, &Err("not read by the test".to_owned()))
}

/// The name the unpatched 0.8.0 preset `name` resolves to, the atlas's name
/// (`ThemeAtlas::name`) of an install of it.
fn preset_name(name: &str) -> Result<String, String> {
    use native_theme::{Preset, Theme as NtTheme, ThemeContext};
    let preset = Preset::from_name(name).ok_or_else(|| format!("no 0.8.0 preset {name}"))?;
    Ok(NtTheme::preset(preset)
        .resolve(&ThemeContext::light())
        .name
        .to_string())
}

#[cfg(feature = "watch")]
fn watch_failure() -> native_theme::Error {
    native_theme::Error::WatchUnavailable {
        reason: "the showcase's test".to_owned(),
    }
}

/// M9-115: a rebuild the watcher started before the user picked a theme, and that returned after
/// the pick's install, was built for the selection before it. Its hand-off installs the current
/// selection rebuilt, by `install`'s own result, and not the stale atlas over the pick.
#[cfg(feature = "watch")]
#[test]
fn a_hand_off_built_for_an_earlier_selection_installs_the_current_one() -> Result<(), String> {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let ctx = harness.ctx.clone();
    let app = harness.state_mut();
    let read = app.generation();
    app.settings.theme = ThemeChoice::Preset(OTHER_PRESET.to_string());
    app.install(&ctx);
    assert_ne!(
        app.generation(),
        read,
        "the install published a new selection"
    );
    let installed = app.atlas.name().to_owned();
    App::record_rebuild(&app.rebuilt, read, rebuilt(TEST_PRESET)).map_err(|e| e.to_string())?;
    app.theme_error = Some("an earlier failure".to_string());
    app.take_rebuilt(&ctx);
    assert_eq!(app.atlas.name(), installed);
    assert_ne!(app.atlas.name(), preset_name(TEST_PRESET)?);
    assert_eq!(
        app.theme_error, None,
        "the current selection's install succeeded"
    );
    Ok(())
}

/// M9-115: a rebuild that returned before the user's install read the record is covered by that
/// install: its hand-off installs nothing.
#[cfg(feature = "watch")]
#[test]
fn a_hand_off_an_install_has_covered_installs_nothing() -> Result<(), String> {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let ctx = harness.ctx.clone();
    let app = harness.state_mut();
    let read = app.generation();
    App::record_rebuild(&app.rebuilt, read, rebuilt(TEST_PRESET)).map_err(|e| e.to_string())?;
    app.settings.theme = ThemeChoice::Preset(OTHER_PRESET.to_string());
    app.install(&ctx);
    let installed = app.atlas.name().to_owned();
    app.theme_error = Some("an earlier failure".to_string());
    app.take_rebuilt(&ctx);
    assert_eq!(app.atlas.name(), installed);
    assert_ne!(app.atlas.name(), preset_name(TEST_PRESET)?);
    assert_eq!(app.theme_error.as_deref(), Some("an earlier failure"));
    Ok(())
}

/// M9-114, M9-115: the watcher's `rebuild` records the generation of the selection it read; a
/// hand-off built for the current selection is installed and clears an earlier theme error.
#[cfg(feature = "watch")]
#[test]
fn a_hand_off_built_for_the_current_selection_installs_it_and_clears_the_theme_error()
-> Result<(), String> {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let ctx = harness.ctx.clone();
    let app = harness.state_mut();
    App::rebuild_selected(&app.selection, &app.rebuilt).unwrap();
    let recorded = app
        .rebuilt
        .lock()
        .unwrap()
        .built
        .as_ref()
        .map(|(number, generation, _)| (*number, *generation));
    assert_eq!(recorded, Some((1, app.generation())));
    let current = app.generation();
    assert!(App::record_rebuild(&app.rebuilt, current, rebuilt(OTHER_PRESET)).is_ok());
    app.theme_error = Some("an earlier failure".to_string());
    app.take_rebuilt(&ctx);
    assert_eq!(app.atlas.name(), preset_name(OTHER_PRESET)?);
    assert_eq!(app.theme_error, None);
    Ok(())
}

/// M9-114: a failed watcher rebuild is shown in the banner as `theme watcher: …` until a later
/// rebuild is installed, or an install covers it, though the error's text stays the same.
#[cfg(feature = "watch")]
#[test]
fn the_watchers_rebuild_error_is_shown_until_a_later_install() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let ctx = harness.ctx.clone();
    let line = format!("theme watcher: {}", watch_failure());
    let shown = |h: &Harness<'_, App>| h.query_by_label(&line).is_some();
    let fail = |h: &mut Harness<'_, App>| {
        let app = h.state_mut();
        let current = app.generation();
        assert!(
            App::record_rebuild(
                &app.rebuilt,
                current,
                Err(crate::app::BuildError(watch_failure().to_string()))
            )
            .is_err()
        );
        app.watcher_last_error = Some(watch_failure().to_string());
        h.run_steps(SETTLE);
    };
    assert!(!shown(&harness));
    fail(&mut harness);
    assert!(shown(&harness), "a failed rebuild is shown");
    let app = harness.state_mut();
    let current = app.generation();
    assert!(App::record_rebuild(&app.rebuilt, current, rebuilt(OTHER_PRESET)).is_ok());
    app.take_rebuilt(&ctx);
    harness.run_steps(SETTLE);
    assert!(!shown(&harness), "the next rebuild was installed");
    fail(&mut harness);
    assert!(
        shown(&harness),
        "a repeat of the same failure is shown again"
    );
    harness.state_mut().install(&ctx);
    harness.run_steps(SETTLE);
    assert!(!shown(&harness), "an install covers the failed rebuild");
}

/// M9-114: the watcher's start error is a note, not a theme error, and stays after an install,
/// since the OS's changes are still not followed.
#[cfg(feature = "watch")]
#[test]
fn the_watchers_start_error_is_a_note_an_install_keeps() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let ctx = harness.ctx.clone();
    harness.state_mut().watcher_started(Err(watch_failure()));
    harness.state_mut().install(&ctx);
    harness.run_steps(SETTLE);
    assert!(harness.state().theme_errors().is_empty());
    let note = format!("OS theme changes are not followed: {}", watch_failure());
    assert!(harness.query_by_label(&note).is_some(), "the note is shown");
    let visuals = harness.ctx.global_style().visuals.clone();
    let colours: Vec<egui::Color32> = harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.job.text == note => {
                text.galley.job.sections.first().map(|s| {
                    if s.format.color == egui::Color32::PLACEHOLDER {
                        text.fallback_color
                    } else {
                        s.format.color
                    }
                })
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        colours,
        vec![visuals.text_color()],
        "the note is drawn in the body text's colour, not as an error ({:?})",
        visuals.error_fg_color
    );
}

/// M9-114, M9-115: a failed pick is published, so the selection the watcher rebuilds is the one
/// the Theme row names. A rebuild of the theme still drawn is then stale: it reinstalls the pick,
/// which fails again, and the pick's error stays. A rebuild of the pick fails too and installs
/// nothing.
#[cfg(feature = "watch")]
#[test]
fn a_failed_picks_error_stays_through_the_watchers_rebuilds() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let ctx = harness.ctx.clone();
    let app = harness.state_mut();
    let drawn = app.atlas.name().to_string();
    let read = app.generation();
    app.settings.theme = ThemeChoice::Preset("no-such-preset".to_string());
    app.install(&ctx);
    let error = app.theme_error.clone();
    assert!(error.is_some(), "the pick must fail");
    assert!(App::record_rebuild(&app.rebuilt, read, rebuilt(TEST_PRESET)).is_ok());
    app.take_rebuilt(&ctx);
    assert_eq!(app.atlas.name(), drawn);
    assert_eq!(app.theme_error, error, "a rebuild of the theme drawn");
    App::rebuild_selected(&app.selection, &app.rebuilt).unwrap_err();
    app.take_rebuilt(&ctx);
    assert_eq!(app.atlas.name(), drawn);
    assert_eq!(app.theme_error, error, "a rebuild of the failed pick");
}

/// The watcher's rebuild reads no mode (`App::rebuild_atlas`), so a mode switch publishes nothing:
/// a rebuild in flight across it is current and is installed, not dropped for a rebuild of the
/// same selection.
#[cfg(feature = "watch")]
#[test]
fn a_mode_switch_leaves_a_rebuild_in_flight_current() -> Result<(), String> {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let ctx = harness.ctx.clone();
    let app = harness.state_mut();
    let read = app.generation();
    app.set_mode(ModeChoice::Dark, &ctx);
    assert!(App::record_rebuild(&app.rebuilt, read, rebuilt(OTHER_PRESET)).is_ok());
    app.take_rebuilt(&ctx);
    assert_eq!(app.atlas.name(), preset_name(OTHER_PRESET)?);
    Ok(())
}

/// Both schemes' themes are resolved at the scale of the window's display
/// (`ThemeContext::display_scale`): the one the window opens with, and the new one once it
/// changes, as where the window is moved to another display. The watcher's rebuild has it too.
#[test]
fn the_themes_are_resolved_at_the_window_s_scale() {
    fn scales(atlas: &native_theme_egui::ThemeAtlas) -> [Option<f32>; 2] {
        [egui::Theme::Light, egui::Theme::Dark].map(|theme| {
            let resolved = atlas.resolved_for(theme);
            resolved.and_then(|resolved| resolved.context.display_scale)
        })
    }
    let cli = cli(&[("--theme", TEST_PRESET)]);
    let mut harness = Harness::builder()
        .with_context_setup(emoji_fallbacks)
        .with_theme(egui::Theme::Light)
        .with_size(crate::WINDOW_SIZE)
        .with_pixels_per_point(1.25)
        .build_eframe(move |cc| {
            App::new(cc, &cli).expect("the showcase starts under a bundled preset")
        });
    harness.run_steps(SETTLE);
    assert_eq!(scales(&harness.state().atlas), [Some(1.25); 2]);
    harness.set_pixels_per_point(2.0);
    harness.run_steps(SETTLE);
    let app = harness.state();
    assert_eq!(scales(&app.atlas), [Some(2.0); 2]);
    #[cfg(feature = "watch")]
    {
        let built =
            App::rebuild_selected(&app.selection, &app.rebuilt).expect("the bundled preset builds");
        assert_eq!(scales(&built), [Some(2.0); 2]);
    }
}

/// Preferences' text-scaling field is the gpui showcase's: 1.0 to 2.25 in steps of 0.25; a drag
/// installs once, when it ends, not on every pass it moves the value.
#[test]
fn the_text_scaling_field_steps_in_its_range_and_installs_on_release() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let ctx = harness.ctx.clone();
    // A known start, not the desktop's own factor.
    harness.state_mut().settings.prefs = Some(AccessibilityPreferences::default());
    harness.state_mut().install(&ctx);
    harness
        .state_mut()
        .run_action(Action::OpenPreferences, &ctx);
    harness.run_steps(SETTLE);
    let installed = |h: &Harness<'_, App>| h.state().atlas.accessibility().text_scaling_factor;
    let chosen = |h: &Harness<'_, App>| {
        h.state()
            .settings
            .prefs
            .as_ref()
            .map(|p| p.text_scaling_factor)
    };
    let before = installed(&harness);
    assert_eq!(before, 1.0);
    let at = centre_of(&harness, "text scaling factor");
    harness.hover_at(at);
    harness.step();
    harness.drag_at(at);
    harness.run_steps(4);
    // A press held still is no drag however long it is held (the install plugin sets
    // `InputOptions::max_click_duration` aside for the mouse): it is one once the pointer moves farther than a
    // click may (`InputOptions::max_click_dist`), here as far right as down, which a
    // `DragValue` reads as no change (`egui/src/widgets/drag_value.rs`: `x - y`).
    let click_dist = ctx.options(|o| o.input_options.max_click_dist);
    let from = at + egui::vec2(click_dist, click_dist);
    harness.hover_at(from);
    harness.step();
    assert_eq!(
        chosen(&harness).unwrap_or(before),
        before,
        "a drag of no change"
    );
    let mut seen = Vec::new();
    for dx in [1.0, 2.0, 3.0, 400.0] {
        harness.hover_at(from + egui::vec2(dx, 0.0));
        harness.step();
        let factor = chosen(&harness).unwrap_or(before);
        assert!(
            (1.0..=2.25).contains(&factor) && (factor * 4.0).fract() == 0.0,
            "{factor} after {dx} points: not a step of 0.25 in 1.0..=2.25"
        );
        assert_eq!(installed(&harness), before, "installed during the drag");
        seen.push(factor);
    }
    assert!(
        seen.iter().any(|f| *f > before && *f < 2.25),
        "no step between the ends: {seen:?}"
    );
    assert_eq!(chosen(&harness), Some(2.25), "the range's end: {seen:?}");
    harness.drop_at(at + egui::vec2(400.0, 0.0));
    harness.run_steps(SETTLE);
    assert_eq!(installed(&harness), 2.25, "the release installed nothing");
}

/// §10.4's palette row: only Escape is two-step; a click on the backdrop closes the palette
/// whatever its query holds (`ModalResponse::should_close`, `egui/src/containers/modal.rs:151`).
#[test]
fn a_click_on_the_palette_backdrop_closes_it() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    harness.run_steps(SETTLE);
    harness
        .query_all_by_role(Role::TextInput)
        .find(|n| n.is_focused())
        .expect("the palette's field has focus")
        .type_text("Pa");
    harness.run_steps(SETTLE);
    assert_eq!(
        harness.state().palette.as_ref().map(|p| p.query.as_str()),
        Some("Pa")
    );
    // A corner of the window: the backdrop, outside the dialog's frame.
    let corner = harness.ctx.viewport_rect().left_bottom() + egui::vec2(2.0, -2.0);
    harness.hover_at(corner);
    harness.step();
    harness.drag_at(corner);
    harness.step();
    harness.drop_at(corner);
    harness.run_steps(SETTLE);
    assert!(
        harness.state().palette.is_none(),
        "a backdrop click left the palette open while its query was not empty"
    );
}

/// §10.4's side-panel row: a mode is egui's own theme call. The atlas carries both schemes, so
/// a switch neither rebuilds nor reinstalls it — seen here as a selection changed behind the
/// app's back that the switch does not install — from the Mode row as from the Theme menu.
#[test]
fn a_mode_switch_installs_nothing() -> Result<(), String> {
    let other = native_theme::Preset::list_for_platform()
        .into_iter()
        .map(|preset| preset.as_str())
        .find(|key| *key != TEST_PRESET)
        .ok_or("no second preset is offered on this platform")?;
    let installed = preset_name(TEST_PRESET)?;
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    harness.state_mut().settings.theme = ThemeChoice::Preset(other.to_string());
    pick_mode(&mut harness, "Dark");
    assert_eq!(harness.state().settings.mode, ModeChoice::Dark);
    assert_eq!(harness.ctx.theme(), egui::Theme::Dark);
    assert_eq!(
        harness.state().atlas.name(),
        installed,
        "the Mode row rebuilt the atlas"
    );
    let ctx = harness.ctx.clone();
    harness
        .state_mut()
        .run_action(Action::SetMode(ModeChoice::Light), &ctx);
    harness.run_steps(SETTLE);
    assert_eq!(harness.state().settings.mode, ModeChoice::Light);
    assert_eq!(harness.ctx.theme(), egui::Theme::Light);
    assert_eq!(
        harness.state().atlas.name(),
        installed,
        "Theme > Light rebuilt the atlas"
    );
    Ok(())
}

/// M9-113: under a preset with Mode = System the atlas carries the OS's colour mode
/// (`native_theme::detect::system_is_dark()`), so where the integration reports no scheme
/// (Linux; the harness reports none either) egui draws the desktop's, not its
/// `Options::fallback_theme`, once an install hands the choice back to `ThemePreference::System`.
#[test]
fn a_preset_under_the_system_mode_follows_the_os() {
    let (os_mode, drawn) = if native_theme::detect::system_is_dark() {
        (native_theme::Scheme::Dark, egui::Theme::Dark)
    } else {
        (native_theme::Scheme::Light, egui::Theme::Light)
    };
    let mut harness = open(
        egui::Theme::Light,
        cli(&[("--theme", TEST_PRESET), ("--variant", "system")]),
    );
    harness.run_steps(SETTLE);
    assert_eq!(harness.state().settings.mode, ModeChoice::System);
    assert_eq!(harness.state().atlas.os_mode(), Some(os_mode));

    let ctx = harness.ctx.clone();
    harness.state_mut().install(&ctx);
    harness.run_steps(SETTLE);
    assert_eq!(harness.state().atlas.os_mode(), Some(os_mode));
    assert_eq!(
        harness.ctx.theme(),
        drawn,
        "Mode = System drew another scheme than the OS's"
    );
}

/// §10.4's Text row: the code view's colours are egui_extras's own for the scheme shown, and
/// its font is the base style's `Monospace` slot, after a mode switch or an install as before.
#[test]
fn the_code_view_follows_the_scheme() -> Result<(), String> {
    let mut harness = open_page(Page::Text, egui::Theme::Light);
    let is_dark = |h: &Harness<'_, App>| {
        h.state()
            .demo_state
            .code_theme
            .as_ref()
            .map(|(_, t)| t.is_dark())
    };
    let font = |h: &Harness<'_, App>| {
        h.state()
            .demo_state
            .code_theme
            .as_ref()
            .map(|((_, font), _)| font.clone())
    };
    let monospace =
        |h: &Harness<'_, App>| egui::TextStyle::Monospace.resolve(&h.ctx.global_style());
    assert_eq!(is_dark(&harness), Some(false));
    let ctx = harness.ctx.clone();
    harness
        .state_mut()
        .run_action(Action::SetMode(ModeChoice::Dark), &ctx);
    harness.run_steps(3);
    assert_eq!(harness.ctx.theme(), egui::Theme::Dark);
    assert_eq!(
        is_dark(&harness),
        Some(true),
        "the code view kept the light scheme's colours"
    );

    // A preset whose `Monospace` slot differs from the test preset's, installed on any platform:
    // the presets one platform offers need not hold one.
    let before = monospace(&harness);
    let system = &Err("not read by the test".to_owned());
    let other = native_theme::Preset::ALL
        .iter()
        .map(|preset| preset.as_str())
        .find(|key| {
            preset_atlas_on(key, system).is_ok_and(|atlas| {
                let probe = egui::Context::default();
                atlas.install(&probe);
                probe.set_theme(egui::Theme::Dark);
                egui::TextStyle::Monospace.resolve(&probe.global_style()) != before
            })
        })
        .ok_or("no bundled preset has another monospace font")?;
    install_under(&mut harness, egui::Theme::Dark, other);
    assert_ne!(monospace(&harness), before);
    assert_eq!(
        font(&harness),
        Some(monospace(&harness)),
        "the code view kept the previous preset's monospace font"
    );
    Ok(())
}

/// The Text page's `ui.code` is the monospace text on the ground and nothing else, as Breeze's
/// rich text draws code (kde-more.md K192): under kde-breeze light and dark every vertex of its
/// galley is a glyph's (`RowVisuals::glyph_vertex_range`), where egui's own `visuals.code` adds
/// a grey fill, rounded, before the glyphs.
#[test]
fn ui_code_draws_its_text_alone() -> Result<(), String> {
    const KIND: &str = "ui.code";
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut harness = open_page_under(Page::Text, theme, "kde-breeze");
        harness.run_steps(4);
        let rect = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == KIND)
            .map(|r| r.rect)
            .ok_or_else(|| format!("{theme:?}: no {KIND} record"))?;
        let galleys: Vec<std::sync::Arc<egui::Galley>> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                // a label in a wrapping row is placed at the row's start, its text indented
                // in the galley (`egui/src/widgets/label.rs`, `Label::layout_in_ui`)
                egui::Shape::Text(t)
                    if t.galley.text() == KIND && rect.intersects(t.visual_bounding_rect()) =>
                {
                    Some(t.galley.clone())
                }
                _ => None,
            })
            .collect();
        let [galley] = galleys.as_slice() else {
            return Err(format!(
                "{theme:?}: {} texts {KIND:?} at {rect:?}, not one",
                galleys.len()
            ));
        };
        for row in &galley.rows {
            let visuals = &row.row.visuals;
            assert_eq!(
                visuals.glyph_vertex_range,
                0..visuals.mesh.vertices.len(),
                "{theme:?}: {KIND} paints more than its glyphs"
            );
        }
    }
    Ok(())
}

/// The Containers page's nested `Panel::right` and `CentralPanel` set their own clip rects
/// (`egui/src/containers/panel.rs:824`, `:1241`), so they must never lie where the page is not
/// shown: at the window size `main` opens, and with the page scrolled to its end, they stay
/// below the page tabs, above the status bar and inside the content.
#[test]
fn the_nested_panels_stay_inside_the_page() {
    fn check(harness: &Harness<'_, App>, when: &str) {
        let records = harness.state().registry.records();
        let rect_of = |kind: &str| {
            records
                .iter()
                .find(|r| r.info.kind == kind)
                .map(|r| r.rect)
                .unwrap_or_else(|| panic!("{when}: no {kind} record"))
        };
        let (content, tabs, status) = (
            rect_of("Central panel"),
            rect_of("TabBar · Pages"),
            rect_of("Status bar"),
        );
        for kind in ["right panel", "CentralPanel (nested)"] {
            let rect = rect_of(kind);
            assert!(
                content.contains_rect(rect)
                    && rect.top() >= tabs.bottom()
                    && rect.bottom() <= status.top(),
                "{when}: {kind} at {rect:?}, the content {content:?}, the tabs' bottom {}, \
                 the status bar's top {}",
                tabs.bottom(),
                status.top()
            );
        }
    }
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut harness = open_page(Page::Containers, theme);
        check(&harness, &format!("{theme:?}, at the top"));
        let last = harness
            .state()
            .registry
            .records()
            .iter()
            .rev()
            .find(|r| r.info.kind == "ui.centered_and_justified")
            .map(|r| r.id.accesskit_id())
            .expect("the page's last item");
        harness
            .query_all(By::new().predicate(move |n| n.locate().0 == last))
            .next()
            .expect("its node")
            .scroll_to_me();
        harness.run_steps(3);
        check(&harness, &format!("{theme:?}, scrolled to the end"));
    }
}

/// The status bar is as tall as its content — one line of `status_bar.label` — and its padding,
/// `status_bar.bar.padding` of the installed 0.8.0 theme, as the model states no status-bar
/// height: not a push button's least height, which the base style's `interact_size.y` carries
/// (kde-breeze: a 3 + 18 + 2 bar under a 32 button).
#[test]
fn the_status_bar_is_one_line_and_its_padding_tall() -> Result<(), String> {
    let harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    let Some(r) = harness.state().atlas.resolved(egui::Theme::Light).cloned() else {
        return Err("no 0.8.0 theme installed".into());
    };
    // `status_bar.label`'s size, which the theme's resolve has scaled already.
    let size = r.status_bar.label.size_px;
    let line = harness
        .ctx
        .fonts_mut(|f| f.row_height(&egui::FontId::proportional(size)));
    let [top, _, bottom, _] = native_theme_egui::padding_of(&r.status_bar.bar);
    let (Some(top), Some(bottom)) = (top, bottom) else {
        return Err("kde-breeze states no status_bar.bar padding above and below".into());
    };
    let bar = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "Status bar")
        .map(|r| r.rect)
        .unwrap_or_else(|| panic!("no Status bar record"));
    // The side-panel toggle is content too: without an icon (no icon feature) it is a labelled
    // button, taller than a line of text.
    let toggle = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind.starts_with("Button · Ghost") && bar.contains_rect(r.rect))
        .map(|r| r.rect.height())
        .fold(0.0, f32::max);
    // And the separator line above it, which the panel keeps room for outside its frame
    // (`egui/src/containers/panel.rs:950-966`), in `status_bar.bar.stroke.width`: kde-breeze's
    // is a line on the top side alone (E8).
    let rule = match &r.status_bar.bar.stroke {
        native_theme::Stroke::Complex(sides) => Some(sides.top.width),
        _ => native_theme_egui::stroke_width_of(&r.status_bar.bar),
    }
    .ok_or("kde-breeze states no status_bar.bar stroke width")?;
    // The toggle's frame stands inside its box by the flat button's margin (K180, K262).
    let margin = r.button.body(native_theme::ButtonQuery::flat()).margin;
    let toggle = toggle + margin.top + margin.bottom;
    let content = line.max(toggle);
    let expected = rule + top + content + bottom;
    assert!(
        (bar.height() - expected).abs() < 0.5,
        "the status bar is {} tall, a {rule} line + {top} + {content} of content (a {line} text \
         line, a {toggle} toggle) + {bottom} is {expected}",
        bar.height()
    );
    Ok(())
}

/// The status bar's padding on a side the theme leaves unstated, `(vertical, horizontal)`, as
/// the gpui showcase's bar draws it at a scale of 1: gpui-component's `py_1`/`px_2`, a quarter
/// and a half of the installed 0.8.0 theme's `typography.body.size_px`, which its resolve has
/// scaled already, each rounded to a whole pixel with a half toward zero, as gpui rounds a
/// padding before layout (gpui-pre 0.3.12 `src/taffy.rs:534-538`, `round_to_device_pixel`;
/// `src/util.rs:130-133`, `round_half_toward_zero`).
fn gpui_status_bar_padding(harness: &Harness<'_, App>) -> Result<(f32, f32), String> {
    let rem = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?
        .typography
        .body
        .size_px;
    let whole = |length: f32| (length.abs() - 0.5).ceil().copysign(length);
    Ok((whole(rem / 4.0), whole(rem / 2.0)))
}

/// The status bar is padded as the gpui showcase's on a side the theme leaves unstated, a half
/// pixel rounded toward zero as gpui rounds it, where egui rounded it away from zero: under
/// material-3 and windows-11 (a 14 px font, a quarter of it 3.5) 3 px above and below, where 4.
/// The expectation is read from each installed 0.8.0 theme at test time.
#[test]
fn the_status_bar_padding_rounds_a_half_as_gpuis_does() -> Result<(), String> {
    for preset in ["material-3", "windows-11"] {
        let harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or("no 0.8.0 theme installed")?;
        assert!(
            native_theme_egui::padding_of(&r.status_bar.bar)
                .iter()
                .all(Option::is_none),
            "{preset} states a status-bar padding"
        );
        assert_eq!(
            r.typography.body.size_px, 14.0,
            "{preset}'s body text is not 14 px, so no half is rounded"
        );
        let (vertical, horizontal) = gpui_status_bar_padding(&harness)?;
        let status = place_of(&harness, "chrome.status_bar");
        let toggle = place_of(&harness, "chrome.status_bar.toggle");
        assert!(
            (toggle.left() - status.left() - horizontal).abs() < 0.25,
            "{preset}: the status bar's toggle is {} from the bar's left, not {horizontal}",
            toggle.left() - status.left()
        );
        let size = r.status_bar.label.size_px;
        let line = harness
            .ctx
            .fonts_mut(|f| f.row_height(&egui::FontId::proportional(size)));
        // The panel keeps room for its line, rounded to a whole point, outside its frame
        // (`egui/src/containers/panel.rs:961-965`).
        let rule = native_theme_egui::stroke_width_of(&r.status_bar.bar)
            .ok_or_else(|| format!("{preset} states no status_bar.bar stroke width"))?
            .round();
        let expected = rule + vertical + line.max(toggle.height()) + vertical;
        assert!(
            (status.height() - expected).abs() < 0.25,
            "{preset}: the status bar is {} tall, a {rule} line + {vertical} + its content + \
             {vertical} is {expected}",
            status.height()
        );
    }
    Ok(())
}

/// The status bar keeps the shown Widget Info's title and cuts the environment short in the
/// room the title leaves, as the gpui showcase's does (`demo::status_bar`, `truncate` on the
/// environment), its whole text on hover (egui 0.36.2 `widgets/label.rs:284-293`): under
/// windows-11 at a text scale of 1.5, with the window narrowed until that room is half the
/// width the whole environment line takes laid out on one line, as its hover text is, so the
/// measured text and not the host's fonts sets the width, the environment's painted galley is
/// cut short, both lie inside the bar and the environment ends before the title begins; the
/// galley's text is the whole line, `chrome::environment`'s items joined. Hovered there, the
/// environment shows its own title, and with the window narrowed again for it, its whole line
/// is painted a second time, uncut, in its tooltip. The places are the widgets' whole
/// rectangles, not the parts the bar's clip leaves in view.
#[test]
fn the_status_bar_keeps_the_title_and_cuts_the_environment_short() {
    // Whether each painted galley of `whole` is cut short, in paint order.
    fn painted(harness: &Harness<'_, App>, whole: &str) -> Vec<bool> {
        harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(s) if s.galley.text() == whole => Some(s.galley.elided),
                _ => None,
            })
            .collect()
    }
    // The window narrowed until the room the shown title leaves the environment is half the
    // width its whole line takes, and the pointer rested at `at` of the page laid out again,
    // which moves with the width, past the tooltip delay, in the harness's quarter-second steps
    // (`egui_kittest/src/builder.rs:40`).
    fn narrow(
        harness: &mut Harness<'_, App>,
        whole: &str,
        at: impl Fn(&Harness<'_, App>) -> egui::Pos2,
    ) {
        let job = harness
            .output()
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(s) if s.galley.text() == whole => Some(s.galley.job.clone()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("the environment {whole:?} is not painted"));
        let needed = harness
            .ctx
            .fonts_mut(|fonts| {
                fonts.layout_job(egui::text::LayoutJob {
                    sections: job.sections.clone(),
                    text: job.text.clone(),
                    ..Default::default()
                })
            })
            .size()
            .x;
        let environment = place_of(harness, "chrome.status_bar.environment");
        let title = place_of(harness, "chrome.status_bar.shown");
        let window = harness.ctx.viewport_rect().size(); // `egui/src/context.rs:2921`
        let narrower = title.left() - environment.left() - needed / 2.0;
        harness.set_size(egui::vec2(window.x - narrower, window.y));
        harness.run_steps(4);
        let delay = harness.ctx.global_style().interaction.tooltip_delay;
        let pos = at(harness);
        harness.hover_at(pos);
        harness.run_steps(4 + (delay / 0.25).ceil() as usize);
    }
    let on_toggle = |harness: &Harness<'_, App>| centre_of(harness, "toggle button (on)");
    let on_environment = |harness: &Harness<'_, App>| {
        let environment = place_of(harness, "chrome.status_bar.environment");
        egui::pos2(environment.left() + 4.0, environment.center().y)
    };

    let mut harness = open_scaled("windows-11", "basic", 1.5);
    let pos = on_toggle(&harness);
    hover_and_settle(&mut harness, pos);
    let toggle_title = harness.state().status_title();
    assert!(
        !toggle_title.is_empty(),
        "hovering the toggle shows its title in the status bar"
    );
    let whole = crate::chrome::environment(harness.state(), &harness.ctx).join(" · ");
    narrow(&mut harness, &whole, on_toggle);
    assert_eq!(
        harness.state().status_title(),
        toggle_title,
        "the toggle's title is not shown in the narrowed window"
    );
    assert_eq!(
        painted(&harness, &whole),
        vec![true],
        "{whole:?}: the environment is not painted once, cut short, in half its room"
    );
    // An egui panel grows with what it holds, so the bar is bounded by the window too.
    let window = harness.ctx.viewport_rect();
    let bar = place_of(&harness, "chrome.status_bar");
    assert!(
        bar.right() <= window.right() + 0.5,
        "the status bar {bar:?} runs past the window {window:?}"
    );
    let environment = place_of(&harness, "chrome.status_bar.environment");
    let title = place_of(&harness, "chrome.status_bar.shown");
    for (what, rect) in [("environment", environment), ("title", title)] {
        assert!(
            bar.x_range().contains(rect.left()) && rect.right() <= bar.right() + 0.5,
            "the status bar's {what} {rect:?} is not inside the bar {bar:?}"
        );
    }
    assert!(
        environment.right() <= title.left() + 0.5,
        "the environment {environment:?} runs into the title {title:?}"
    );

    let pos = on_environment(&harness);
    hover_and_settle(&mut harness, pos);
    narrow(&mut harness, &whole, on_environment);
    assert_ne!(
        harness.state().status_title(),
        toggle_title,
        "hovering the environment does not show its own title"
    );
    assert_eq!(
        painted(&harness, &whole),
        vec![true, false],
        "{whole:?}: the environment cut short and its whole line in its tooltip"
    );
}

/// The element `id`'s place this pass.
fn place_of(harness: &Harness<'_, App>, id: &str) -> egui::Rect {
    harness
        .state()
        .registry
        .places()
        .get(id)
        .copied()
        .unwrap_or_else(|| panic!("no {id} placed"))
}

/// Clicks the table row at `place` beside its labels, which focuses its table, the pointer gone
/// after.
fn click_row(harness: &mut Harness<'_, App>, place: egui::Rect) {
    let at = place.right_center() - egui::vec2(4.0, 0.0);
    harness.drag_at(at);
    harness.run_steps(1);
    harness.drop_at(at);
    harness.run_steps(1);
    harness.remove_cursor();
    harness.run_steps(3);
}

/// The *Not themeable* lines of every record this pass names the element `id`, as Widget Info
/// shows them (`what: note`), one list per record; at least one record.
fn element_notes(harness: &Harness<'_, App>, id: &str) -> Vec<Vec<String>> {
    let notes: Vec<Vec<String>> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.element.as_deref() == Some(id))
        .map(|r| {
            r.info
                .not_themeable
                .iter()
                .map(|(what, note)| format!("{what}: {note}"))
                .collect()
        })
        .collect();
    assert!(!notes.is_empty(), "no record is the element {id}");
    notes
}

/// Whether every record of the element `id` notes a line holding each of `parts`.
fn every_record_notes(harness: &Harness<'_, App>, id: &str, parts: &[&str]) -> bool {
    element_notes(harness, id)
        .iter()
        .all(|lines| lines.iter().any(|l| parts.iter().all(|p| l.contains(p))))
}

/// F rows 3, 4, 6 and 7 (M9-134's egui half): under macos-tahoe, which states no toolbar or
/// status-bar padding, no toolbar item gap and no `layout.container_margin`, the chrome bars are
/// padded as the gpui showcase's are, and Widget Info says so: the toolbar's first button
/// `TOOLBAR_PADDING` in from the bar's left and top, the menu bar's first title
/// `MENU_BAR_PADDING` from its left, the status bar gpui-component's `py_1`/`px_2` at the
/// installed 0.8.0 theme's `typography.body.size_px` (a quarter of it above and below, a half
/// at the sides, each rounded to a whole point a half toward zero,
/// [`gpui_status_bar_padding`]), where egui's own panel margin stood; the paddings
/// `toolbar.bar(NONE).padding` and `status_bar.bar.padding`. macos-tahoe is a preset of
/// another platform here, so it is installed directly. Under [`TEST_PRESET`], which states
/// `container_margin` but no toolbar padding, the toolbar's unstated sides are noted as that
/// margin (I m3, J m3 (a)); kde-breeze states every side of both bars and notes none.
#[test]
fn the_chrome_bars_take_the_gpui_showcases_padding_where_the_theme_states_none()
-> Result<(), String> {
    use crate::chrome::{MENU_BAR_PADDING, TOOLBAR_PADDING};
    use native_theme::WidgetState;
    use native_theme_egui::padding_of;
    let harness = open_page_under(Page::Basic, egui::Theme::Light, "macos-tahoe");
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?
        .clone();
    assert_eq!(r.layout.container_margin, None);
    let unstated = |p: [Option<f32>; 4]| p.iter().all(Option::is_none);
    assert!(
        unstated(padding_of(&r.toolbar.bar(WidgetState::NONE)))
            && unstated(padding_of(&r.status_bar.bar))
    );
    assert_eq!(r.toolbar.item_gap, None);

    let bar = place_of(&harness, "chrome.toolbar");
    let first = place_of(&harness, "chrome.toolbar.command_palette");
    assert!(
        (first.left() - bar.left() - TOOLBAR_PADDING).abs() < 0.5
            && (first.top() - bar.top() - TOOLBAR_PADDING).abs() < 0.5,
        "the toolbar's first button is {} in from the bar's left and {} from its top",
        first.left() - bar.left(),
        first.top() - bar.top()
    );
    assert!(
        every_record_notes(
            &harness,
            "chrome.toolbar",
            &[
                "not stated by the theme on top, right, bottom, left",
                "TOOLBAR_PADDING"
            ]
        ),
        "the toolbar's info: {:?}",
        element_notes(&harness, "chrome.toolbar")
    );

    let menu = place_of(&harness, "chrome.menu_bar");
    let file = place_of(&harness, "chrome.menu_bar.file");
    assert!(
        (file.left() - menu.left() - MENU_BAR_PADDING).abs() < 0.5,
        "the menu bar's first title is {} from the bar's left",
        file.left() - menu.left()
    );
    assert!(
        every_record_notes(
            &harness,
            "chrome.menu_bar",
            &["not stated by the theme on left, right", "MENU_BAR_PADDING"]
        ),
        "the menu bar's info: {:?}",
        element_notes(&harness, "chrome.menu_bar")
    );

    let (vertical, horizontal) = gpui_status_bar_padding(&harness)?;
    let status = place_of(&harness, "chrome.status_bar");
    let toggle = place_of(&harness, "chrome.status_bar.toggle");
    assert!(
        (toggle.left() - status.left() - horizontal).abs() < 0.5,
        "the status bar's toggle is {} from the bar's left, not {horizontal}",
        toggle.left() - status.left()
    );
    let size = r.status_bar.label.size_px;
    let line = harness
        .ctx
        .fonts_mut(|f| f.row_height(&egui::FontId::proportional(size)));
    // The panel keeps room for its line, rounded to a whole point, outside its frame
    // (`egui/src/containers/panel.rs:961-965`): macos-tahoe's line is half a pixel.
    let rule = native_theme_egui::stroke_width_of(&r.status_bar.bar)
        .ok_or("macos-tahoe states no status_bar.bar stroke width")?
        .round();
    let expected = rule + vertical + line.max(toggle.height()) + vertical;
    assert!(
        (status.height() - expected).abs() < 0.5,
        "the status bar is {} tall, a {rule} line + {vertical} + its content + {vertical} is \
         {expected}",
        status.height()
    );
    assert!(
        every_record_notes(
            &harness,
            "chrome.status_bar",
            &[
                "not stated by the theme on top, right, bottom, left",
                "gpui-component's StatusBar padding"
            ]
        ),
        "the status bar's info: {:?}",
        element_notes(&harness, "chrome.status_bar")
    );

    let mut harness = open(
        egui::Theme::Light,
        cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]),
    );
    harness.run_steps(4);
    assert!(
        every_record_notes(
            &harness,
            "chrome.toolbar",
            &[
                "not stated by the theme on top, right, bottom, left",
                "layout.container_margin"
            ]
        ),
        "{TEST_PRESET}: the toolbar's info: {:?}",
        element_notes(&harness, "chrome.toolbar")
    );

    let harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    for id in ["chrome.toolbar", "chrome.status_bar", "chrome.menu_bar"] {
        assert!(
            element_notes(&harness, id)
                .iter()
                .flatten()
                .all(|l| !l.contains("not stated by the theme on")),
            "kde-breeze states every side of {id}: {:?}",
            element_notes(&harness, id)
        );
    }
    Ok(())
}

/// The macos-tahoe atlas the showcase installs, with its 0.8.0 themes' `layout.widget_gap` and
/// `toolbar.item_gap` unstated, as no bundled preset leaves both (`OldAtlas::edited`), installed
/// into `harness`: the case where the chrome's own constants for that role stand.
fn install_tahoe_without_widget_gap(harness: &mut Harness<'static, App>) -> Result<(), String> {
    install_under(harness, egui::Theme::Light, "macos-tahoe");
    let atlas = harness.state().atlas.edited(|r| {
        r.layout.widget_gap = None;
        r.toolbar.item_gap = None;
    })?;
    let ctx = harness.ctx.clone();
    harness.state_mut().adopt_pair(&ctx, atlas);
    harness.run_steps(4);
    Ok(())
}

/// F rows 4 and 5 (pass 6 m2): where the theme states no `layout.widget_gap` and no
/// `toolbar.item_gap`, the theme settings' rows, and each label and its control, are
/// `THEME_SETTINGS_GAP` apart and the toolbar's items `TOOLBAR_GAP` apart, the gpui showcase's
/// constants, which the settings' and the toolbar's Widget Info name.
#[test]
fn without_a_widget_gap_the_settings_and_the_toolbar_take_the_gpui_showcases_gaps()
-> Result<(), String> {
    use crate::chrome::{THEME_SETTINGS_GAP, TOOLBAR_GAP};
    let mut harness = open(
        egui::Theme::Light,
        cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]),
    );
    harness.run_steps(4);
    install_tahoe_without_widget_gap(&mut harness)?;
    let gaps = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .map(|r| (r.layout.widget_gap, r.toolbar.item_gap));
    assert_eq!(gaps, Some((None, None)));
    let placed = |id: &str| Some((id.to_owned(), place_of(&harness, id)));
    let stack = [
        placed("chrome.side_panel.settings.theme_label"),
        placed("chrome.side_panel.settings.theme"),
        placed("chrome.side_panel.settings.palette_label"),
        placed("chrome.side_panel.settings.palette"),
        placed("chrome.side_panel.settings.mode_label"),
        placed("chrome.side_panel.settings.mode"),
        placed("chrome.side_panel.settings.icon_theme_label"),
        placed("chrome.side_panel.settings.icon_theme"),
    ];
    let stack: Option<Vec<(String, egui::Rect)>> = stack.into_iter().collect();
    let stack = stack.ok_or("a settings row is not placed")?;
    for pair in stack.windows(2) {
        let [(above_id, above), (below_id, below)] = pair else {
            continue;
        };
        assert!(
            (below.top() - above.bottom() - THEME_SETTINGS_GAP).abs() < 0.5,
            "{below_id} is {} below {above_id}",
            below.top() - above.bottom(),
        );
    }
    assert!(
        every_record_notes(
            &harness,
            "chrome.side_panel.settings",
            &["not stated by the theme", "THEME_SETTINGS_GAP"]
        ),
        "the settings' info: {:?}",
        element_notes(&harness, "chrome.side_panel.settings")
    );
    let first = place_of(&harness, "chrome.toolbar.command_palette");
    let second = place_of(&harness, "chrome.toolbar.reload_theme");
    assert!(
        (second.left() - first.right() - TOOLBAR_GAP).abs() < 0.5,
        "the toolbar's first two items are {} apart",
        second.left() - first.right()
    );
    assert!(
        every_record_notes(&harness, "chrome.toolbar", &["TOOLBAR_GAP"]),
        "the toolbar's info: {:?}",
        element_notes(&harness, "chrome.toolbar")
    );
    Ok(())
}

/// F row 5: where `sidebar.container(NONE).padding` of the installed 0.8.0 theme states some
/// sides, the side panel keeps them, and a side it leaves unstated takes
/// `layout.container_margin`, as the gpui showcase's panel does, where egui's own panel margin
/// stood: windows-11 states the horizontal sides alone, so the panel's top and bottom are the
/// margin, and Widget Info says so (I m3, J m3 (a)); adwaita states all four, and the panel
/// keeps them. No platform offers both presets, so each is installed directly.
#[test]
fn a_side_panel_side_the_theme_leaves_unstated_takes_the_container_margin() -> Result<(), String> {
    use native_theme::WidgetState;
    let sides = |harness: &Harness<'_, App>| {
        harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .map(|r| {
                (
                    native_theme_egui::padding_of(&r.sidebar.container(WidgetState::NONE)),
                    r.layout.container_margin,
                )
            })
            .ok_or("the showcase installs no 0.8.0 theme")
    };
    let harness = open_page_under(Page::Basic, egui::Theme::Light, "windows-11");
    let ([top, _, bottom, left], margin) = sides(&harness)?;
    let margin = margin.ok_or("windows-11 states no layout.container_margin")?;
    let (Some(left), None, None) = (left, top, bottom) else {
        return Err("windows-11 states sidebar.container(NONE).padding not across alone".into());
    };
    let panel = place_of(&harness, "chrome.side_panel");
    let settings = place_of(&harness, "chrome.side_panel.settings");
    let inspector = place_of(&harness, "chrome.side_panel.inspector");
    for (what, distance, expected) in [
        ("top", settings.top() - panel.top(), margin),
        ("bottom", panel.bottom() - inspector.bottom(), margin),
        ("left", settings.left() - panel.left(), left),
    ] {
        assert!(
            (distance - expected).abs() < 0.5,
            "windows-11: the side panel's {what} padding is {distance}, not {expected}"
        );
    }
    assert!(
        every_record_notes(
            &harness,
            "chrome.side_panel",
            &[
                "not stated by the theme on top, bottom",
                "layout.container_margin"
            ]
        ),
        "windows-11: the side panel's info: {:?}",
        element_notes(&harness, "chrome.side_panel")
    );

    let harness = open_page_under(Page::Basic, egui::Theme::Light, "adwaita");
    let ([top, _, bottom, left], _) = sides(&harness)?;
    let (Some(top), Some(bottom), Some(left)) = (top, bottom, left) else {
        return Err("adwaita does not state every side of sidebar.container(NONE).padding".into());
    };
    let panel = place_of(&harness, "chrome.side_panel");
    let settings = place_of(&harness, "chrome.side_panel.settings");
    let inspector = place_of(&harness, "chrome.side_panel.inspector");
    for (what, distance, expected) in [
        ("top", settings.top() - panel.top(), top),
        ("bottom", panel.bottom() - inspector.bottom(), bottom),
        ("left", settings.left() - panel.left(), left),
    ] {
        assert!(
            (distance - expected).abs() < 0.5,
            "adwaita: the side panel's {what} padding is {distance}, not {expected}"
        );
    }
    Ok(())
}

/// G, H and I: each side of a dialog takes the installed 0.8.0 theme's stated
/// `dialog.panel.padding` side, else gpui-component's 16 px (`DIALOG_PADDING_PX`) inside the
/// panel's line, as the gpui showcase's `Dialog` draws, where egui's popup margin stood: the
/// Overlays page's modal under [`UNSTATED_PRESET`], which states no dialog padding, and under
/// kde-breeze, which states every side, each installed through the Theme row's path on any
/// platform; under kde-breeze, whose header and footer have paddings of their own and count them
/// from the panel's outer edge (kde-more.md K255), the body at the sides, and from that edge the
/// buttons at the end and the bottom, the title at the header's start and the close button's
/// box, its frame in the tool button's margin, at its top and end. Under the first Widget Info
/// names the padding on the modal's frame; under kde-breeze it does not. Under [`UNSTATED_PRESET`] with the padding patched to twice
/// gpui-component's on every side, which the unpatched preset leaves unstated, the body lies the
/// patched padding inside the line and the info names no padding.
#[test]
fn a_dialog_side_the_theme_leaves_unstated_is_gpui_components_padding() -> Result<(), String> {
    use native_theme::{DialogPatch, Edges, PartPatch, ThemePatch, WidgetPatchMap};
    use native_theme_egui::{padding_of, stroke_width_of};
    use native_theme_showcase_support::DIALOG_PADDING_PX;
    fn check(
        harness: &mut Harness<'static, App>,
        r: &native_theme::ResolvedTheme,
        preset: &str,
    ) -> Result<(), String> {
        harness.get_by_label("Open modal").click();
        harness.run_steps(SETTLE);
        let rect = |kind: &str| {
            harness
                .state()
                .registry
                .records()
                .iter()
                .find(|r| r.info.kind == kind)
                .map(|r| r.rect)
                .ok_or(format!("{preset}: no {kind} record"))
        };
        let frame = rect("modal")?;
        let title = harness
            .get_by_role_and_label(Role::Label, "A dialog")
            .rect();
        // the close button, where the theme's dialogs have one, is higher than the title
        let header = harness
            .query_all_by_role_and_label(Role::Button, "Close")
            .fold(title, |header, close| header.union(close.rect()));
        // where the header and the footer have paddings of their own, they count from the
        // panel's outer edge (kde-more.md K255, which native-theme-egui-widgets' dialog tests
        // hold): the body's sides are what the panel's padding sets
        let split = r.dialog.header_padding.zip(r.dialog.footer_padding);
        let (body, buttons) = (rect("modal body")?, rect("modal buttons")?);
        let body = if split.is_some() {
            body
        } else {
            header.union(body).union(buttons)
        };
        let beside = ["right", "left"];
        let line = stroke_width_of(&r.dialog.panel)
            .ok_or(format!("{preset} states no dialog.panel stroke width"))?;
        let padding = padding_of(&r.dialog.panel);
        let [top, right, bottom, left] =
            padding.map(|stated| stated.unwrap_or(DIALOG_PADDING_PX) + line);
        // a panel as wide as its content is whole points wide (K189), so the widest content, its
        // text's width a part of a point, ends that part short of the room it is laid in
        let laid = if r.dialog.width_from_content == Some(true) {
            egui::emath::GuiRounding::round_ui(body.width()).ceil()
        } else {
            body.width()
        };
        let sides = [
            ("top", body.top() - frame.top(), top),
            ("right", frame.right() - (body.left() + laid), right),
            ("bottom", frame.bottom() - body.bottom(), bottom),
            ("left", body.left() - frame.left(), left),
        ];
        let measured = sides
            .into_iter()
            .filter(|s| split.is_none() || beside.contains(&s.0));
        for (what, distance, expected) in measured {
            assert!(
                (distance - expected).abs() < 0.5,
                "{preset}: the modal's content, its title to its buttons, is {distance} inside \
                 its frame at the {what}, not {expected}"
            );
        }
        if let Some((own, foot)) = split {
            // from the outer edge where the theme says so, else from the line's inner edge
            let inside = if r.dialog.header_footer_from_outer_edge == Some(true) {
                0.0
            } else {
                line
            };
            let footer = [
                ("end", frame.right() - buttons.right(), foot.right + inside),
                (
                    "bottom",
                    frame.bottom() - buttons.bottom(),
                    foot.bottom + inside,
                ),
            ];
            for (what, distance, expected) in footer {
                assert!(
                    (distance - expected).abs() < 0.5,
                    "{preset}: the modal's buttons are {distance} inside its outer edge at the \
                     {what}, not {expected}"
                );
            }
            // the header from the same edge (K255): the title at its start, and the close
            // button's box, its frame inside `toolbar.button(NONE).margin` (K149)
            let tool = r.toolbar.button(native_theme::WidgetState::NONE);
            let stated = [
                native_theme::PartStated::MARGIN_TOP,
                native_theme::PartStated::MARGIN_RIGHT,
            ];
            if !stated.into_iter().all(|side| tool.stated.contains(side)) {
                return Err(format!("{preset} states no tool button margin"));
            }
            let close = harness
                .query_all_by_role_and_label(Role::Button, "Close")
                .next()
                .map(|close| close.rect())
                .ok_or(format!("{preset}: no close button"))?;
            let header = [
                (
                    "the title's start",
                    title.left() - frame.left(),
                    own.left + inside,
                ),
                (
                    "the close button's top",
                    close.top() - frame.top(),
                    own.top + inside + tool.margin.top,
                ),
                (
                    "the close button's end",
                    frame.right() - close.right(),
                    own.right + inside + tool.margin.right,
                ),
            ];
            for (what, distance, expected) in header {
                assert!(
                    (distance - expected).abs() < 0.5,
                    "{preset}: {what} is {distance} inside the modal's outer edge, not {expected}"
                );
            }
        }
        hover_and_settle(harness, frame.left_top() + egui::vec2(2.0, 2.0));
        let shown = harness
            .state()
            .registry
            .shown()
            .cloned()
            .ok_or(format!("{preset}: nothing shown over the modal's frame"))?;
        assert!(shown.info.seams.contains(&Seam::Surface(Surface::Dialog)));
        let noted = shown
            .info
            .not_themeable
            .iter()
            .any(|(_, note)| note.contains("DIALOG_PADDING_PX"));
        assert_eq!(
            noted,
            padding.iter().any(Option::is_none),
            "{preset}: the modal's info: {:?}",
            shown.info.not_themeable
        );
        Ok(())
    }
    for preset in [UNSTATED_PRESET, "kde-breeze"] {
        let mut harness = open_page_under(Page::Overlays, egui::Theme::Light, preset);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or(format!("{preset}: no 0.8.0 theme installed"))?
            .clone();
        let stated = padding_of(&r.dialog.panel).map(|side| side.is_some());
        let want = [preset == "kde-breeze"; 4];
        assert_eq!(
            stated, want,
            "{preset}: the dialog.panel.padding sides stated"
        );
        check(&mut harness, &r, preset)?;
    }
    let (mut harness, r) =
        open_patched(Page::Overlays, egui::Theme::Light, UNSTATED_PRESET, |_| {
            Some(
                ThemePatch::new().widget_rules(
                    WidgetPatchMap::new().dialog(
                        DialogPatch::new()
                            .panel(PartPatch::new().padding(Edges::all(2.0 * DIALOG_PADDING_PX))),
                    ),
                ),
            )
        })?;
    let plain = open_page_under(Page::Overlays, egui::Theme::Light, UNSTATED_PRESET);
    let unpatched = plain
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .map(|r| padding_of(&r.dialog.panel))
        .ok_or("no 0.8.0 theme installed")?;
    assert_eq!(
        unpatched, [None; 4],
        "the unpatched {UNSTATED_PRESET} states a dialog padding, so the patch proves nothing"
    );
    assert_eq!(
        padding_of(&r.dialog.panel),
        [Some(2.0 * DIALOG_PADDING_PX); 4],
        "the patched dialog.panel.padding"
    );
    check(&mut harness, &r, "patched ios-13")
}

/// The Overlays page's `Area` floats beside its anchor label; scrolled with the page in a
/// window too short for it, it never lies over the page tabs or the status bar. The window is
/// short enough that the page can scroll its anchor, near the page's end, under the tabs.
#[test]
fn the_area_stays_inside_the_page() {
    let mut harness = Harness::builder()
        .with_context_setup(emoji_fallbacks)
        .with_theme(egui::Theme::Light)
        .with_size(egui::vec2(crate::WINDOW_SIZE.x, crate::WINDOW_SIZE.y / 4.0))
        .build_eframe(|cc| {
            App::new(cc, &cli(&[("--theme", TEST_PRESET), ("--tab", "overlays")]))
                .expect("the showcase starts under a bundled preset")
        });
    harness.run_steps(4);
    // kde-breeze, on any platform: TEST_PRESET's bars leave the short window no room to scroll
    // the page in.
    let ctx = harness.ctx.clone();
    harness.state_mut().settings.theme = ThemeChoice::Preset("kde-breeze".to_owned());
    harness.state_mut().install(&ctx);
    harness.run_steps(4);
    assert_eq!(harness.state().theme_error, None);
    let rect_of = |harness: &Harness<'_, App>, kind: &str| {
        harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == kind)
            .map(|r| r.rect)
            .unwrap_or_else(|| panic!("no {kind} record"))
    };
    // The anchor's own rect, unclipped: its AccessKit node's (`egui/src/response.rs:912-917`).
    let anchor_id = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "area anchor")
        .map(|r| r.id.accesskit_id())
        .expect("the anchor");
    harness.hover_at(rect_of(&harness, "Central panel").center());
    let mut passed_the_tabs = false;
    for _ in 0..20 {
        // The page's content moved up, a wheel notch at a time.
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -40.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run_steps(2);
        let chrome = [
            rect_of(&harness, "Toolbar"),
            rect_of(&harness, "TabBar · Pages"),
            rect_of(&harness, "Status bar"),
        ];
        let anchor = harness
            .query_all(By::new().predicate(move |n| n.locate().0 == anchor_id))
            .next()
            .map(|n| n.rect())
            .expect("the anchor's node");
        passed_the_tabs |= anchor.top() < chrome[1].bottom();
        // What the Area paints: its label's rect as egui clips it (inverted once clipped away).
        let area = rect_of(&harness, "area label");
        let over = |c: &egui::Rect| {
            let common = c.intersect(area);
            common.width() > 0.0 && common.height() > 0.0
        };
        assert!(
            !chrome.iter().any(over),
            "the Area at {area:?} lies over the chrome {chrome:?}"
        );
    }
    assert!(
        passed_the_tabs,
        "the page never scrolled its anchor under the tabs"
    );
}

/// At the window size `main` opens, under every preset this platform offers, the page tabs and
/// the Text page's link row lie inside the content: the link row wraps where it is too wide,
/// and the tab row scrolls, its page menu at its right end inside the content, as the gpui
/// showcase's page `TabBar` does (parity item 9).
#[test]
fn the_rows_fit_the_content() -> Result<(), String> {
    for preset in native_theme::Preset::list_for_platform() {
        let key = preset.as_str();
        let mut harness = open(
            egui::Theme::Light,
            cli(&[("--theme", key), ("--tab", Page::Text.key())]),
        );
        harness.run_steps(4);
        let records = harness.state().registry.records();
        let rect_of = |kind: &str| {
            records
                .iter()
                .find(|r| r.info.kind == kind)
                .map(|r| r.rect)
                .ok_or_else(|| format!("{key}: no {kind} record"))
        };
        let right_of = |kind: &str| rect_of(kind).map(|rect| rect.right());
        let (content, bar, menu) = (
            rect_of("Central panel")?,
            rect_of("TabBar · Pages")?,
            rect_of("Menu button · Pages")?,
        );
        assert!(
            content.contains_rect(bar) && bar.contains_rect(menu),
            "{key}: the tab row {bar:?} or its menu {menu:?} is outside the content {content:?}"
        );
        // A horizontal separator spans the page's width, less a scroll bar where the page
        // scrolls.
        let rows = [(
            right_of("Separator (horizontal)")?,
            &[
                "Hyperlink",
                "Link",
                "Link (disabled)",
                "ui.link",
                "ui.hyperlink",
                "ui.hyperlink_to",
            ][..],
        )];
        for (edge, kinds) in rows {
            // By their records; a node's AccessKit bounds are the widget's own rect, not
            // clipped as a record's `interact_rect` is (`egui/src/response.rs:912-917`).
            let ids: Vec<egui::accesskit::NodeId> = records
                .iter()
                .filter(|r| kinds.contains(&r.info.kind))
                .map(|r| r.id.accesskit_id())
                .collect();
            assert!(ids.len() >= kinds.len(), "{key}: {kinds:?}");
            let cut: Vec<(String, egui::Rect)> = harness
                .query_all(By::new().predicate(move |n| ids.contains(&n.locate().0)))
                .filter(|n| n.rect().right() > edge)
                .map(|n| (n.accesskit_node().label().unwrap_or_default(), n.rect()))
                .collect();
            assert!(cut.is_empty(), "{key}: past the right edge {edge}: {cut:?}");
        }
    }
    Ok(())
}

/// `demo::wrap_before` wraps a row only: from right to left too, an item that does not fit
/// beside what its line holds starts the next line, the same from one pass to the next, while a
/// column that wraps, which egui's labels wrapped into a second one, is left as egui lays it and
/// its `Ui` stays finite.
#[test]
fn wrap_before_wraps_rows_only() {
    let ctx = egui::Context::default();
    let item = |ui: &mut egui::Ui, id: egui::Id, width: f32| {
        crate::demo::wrap_before(ui, id);
        let rect = ui
            .scope(|ui| ui.allocate_exact_size(egui::vec2(width, 20.0), egui::Sense::hover()))
            .inner
            .0;
        crate::demo::remember_width(ui, id, rect);
        rect
    };
    for dir in [egui::Direction::LeftToRight, egui::Direction::RightToLeft] {
        let mut seen = Vec::new();
        let mut before = Vec::new();
        let mut room = egui::Rect::NOTHING;
        for _ in 0..4 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.set_max_width(220.0);
                room = ui.max_rect();
                let layout = egui::Layout::from_main_dir_and_cross_align(dir, egui::Align::Center)
                    .with_main_wrap(true);
                let row = ui.with_layout(layout, |ui| {
                    [90.0, 50.0, 120.0, 40.0]
                        .into_iter()
                        .enumerate()
                        .map(|(i, width)| item(ui, egui::Id::unique(("wrap", i)), width))
                        .collect::<Vec<_>>()
                });
                before = std::mem::replace(&mut seen, row.inner);
            });
            out.textures_delta.clear();
        }
        assert_eq!(seen, before, "{dir:?}: from one pass to the next");
        assert!(
            seen.iter()
                .all(|r| r.left() >= room.left() - 0.5 && r.right() <= room.right() + 0.5),
            "{dir:?}: {seen:?} past {room:?}"
        );
        let tops = seen.iter().map(|r| r.top().round() as i32);
        let lines: std::collections::BTreeSet<i32> = tops.collect();
        assert!(lines.len() > 1, "{dir:?}: one line {seen:?}");
    }
    let mut size = egui::Vec2::ZERO;
    let mut wide = egui::Rect::NOTHING;
    for _ in 0..3 {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.set_max_size(egui::vec2(120.0, 80.0));
            let layout = egui::Layout::top_down(egui::Align::Min).with_main_wrap(true);
            let column = ui.with_layout(layout, |ui| {
                for text in ["one", "two", "three", "four", "five", "six"] {
                    let _ = ui.label(text);
                }
                wide = item(ui, egui::Id::unique("wide"), 200.0);
            });
            size = column.response.rect.size();
        });
        out.textures_delta.clear();
    }
    assert!(wide.left() > 0.5, "the premise: a second column, {wide:?}");
    assert!(size.is_finite(), "{size:?}");
}

/// `demo::in_row` lays an item in the row's width, as egui's own widgets measure in a wrapping
/// row, so a label the line leaves more room than its widest word but less than its whole text
/// is not wrapped to that room but starts the next line on one line, both ways, from the first
/// frame shown: its first pass is discarded.
#[test]
fn an_item_in_a_row_is_laid_in_the_row_s_width() {
    let text = "Close the window";
    let measured = |text: &str| {
        let ctx = egui::Context::default();
        let mut size = egui::Vec2::ZERO;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let layout = egui::Layout::left_to_right(egui::Align::Min);
            size = ui
                .with_layout(layout, |ui| ui.label(text))
                .inner
                .rect
                .size();
        });
        out.textures_delta.clear();
        size
    };
    let line = measured(text);
    let widest = text
        .split(' ')
        .map(|word| measured(word).x)
        .fold(0.0, f32::max);
    let mut wrong = Vec::new();
    for dir in [egui::Direction::LeftToRight, egui::Direction::RightToLeft] {
        let ctx = egui::Context::default();
        let mut seen = Vec::new();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let first = 60.0;
            let spacing = ui.spacing().item_spacing.x;
            ui.set_max_width(first + spacing + 0.5 * (widest + line.x));
            let layout = egui::Layout::from_main_dir_and_cross_align(dir, egui::Align::Min)
                .with_main_wrap(true);
            seen = ui
                .with_layout(layout, |ui| {
                    // a line as tall as `Ui::horizontal_wrapped` opens it
                    ui.set_row_height(ui.spacing().interact_size.y);
                    let first =
                        ui.allocate_exact_size(egui::vec2(first, 10.0), egui::Sense::hover());
                    let id = egui::Id::unique("label");
                    let label = crate::demo::in_row(ui, id, |ui| ui.scope(|ui| ui.label(text)));
                    [first.0, label.inner.rect]
                })
                .inner
                .to_vec();
        });
        out.textures_delta.clear();
        let [first, label] = [seen[0], seen[1]];
        // on the next line and on one line: as wide as its whole text, each edge on egui's
        // rounding
        if label.top() <= first.bottom() || (label.width() - line.x).abs() >= 1.0 {
            wrong.push(format!("{dir:?}: {seen:?}, its text {line:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// At the window size `main` opens, under every preset this platform offers, without the
/// system's fonts, no push button of a wrapping row runs past the page's right edge, nor the box
/// of a tool button of the Basic tool bar, its frame and `toolbar.button(NONE).margin` round it,
/// more than the half physical pixel a row lets a box overrun (`scope::wrap_before` in the
/// widgets crate, whose `a_tool_button_wraps_by_its_box` reproduces a row that wraps by the frame
/// alone): a row wraps before a button that does not fit beside what its line holds, at the same
/// place from one pass to the next.
#[test]
fn the_wrapping_rows_wrap_before_a_button() -> Result<(), String> {
    use native_theme::{PartStated, WidgetState};
    let wraps = |kind: &str| kind.starts_with("button") || kind.starts_with("icon button");
    for preset in native_theme::Preset::list_for_platform() {
        let key = preset.as_str();
        let r = native_theme::Theme::preset(preset).resolve(&native_theme::ThemeContext::light());
        let part = r.toolbar.button(WidgetState::NONE);
        let side = |bit: PartStated, v: f32| if part.stated.contains(bit) { v } else { 0.0 };
        let (left, right) = (
            side(PartStated::MARGIN_LEFT, part.margin.left),
            side(PartStated::MARGIN_RIGHT, part.margin.right),
        );
        let boxed = |kind: &str, frame: egui::Rect| {
            if kind.starts_with("icon button") {
                egui::Rect::from_x_y_ranges(
                    frame.left() - left..=frame.right() + right,
                    frame.y_range(),
                )
            } else {
                frame
            }
        };
        for page in [Page::Basic, Page::Buttons] {
            let mut harness = open(
                egui::Theme::Light,
                cli(&[("--theme", key), ("--tab", page.key())]),
            );
            let slack = 0.5 / harness.ctx.pixels_per_point();
            for share in [1.0, 0.85, 0.7, 0.6] {
                let window = crate::WINDOW_SIZE;
                harness.set_size(egui::vec2(window.x * share, window.y));
                harness.run_steps(6);
                let buttons = |harness: &Harness<'_, App>| -> Vec<egui::Rect> {
                    let records = harness.state().registry.records();
                    let buttons = records.iter().filter(|r| wraps(r.info.kind));
                    buttons.map(|r| r.whole).collect()
                };
                let settled = buttons(&harness);
                harness.run_steps(1);
                assert_eq!(
                    buttons(&harness),
                    settled,
                    "{key}, {page:?}, {share}: from one pass to the next"
                );
                let records = harness.state().registry.records();
                let content = records
                    .iter()
                    .find(|r| r.info.kind == "Central panel")
                    .map(|r| r.rect)
                    .ok_or_else(|| format!("{key}: no central panel"))?;
                let edge = content.right();
                let cut: Vec<(&str, egui::Rect)> = records
                    .iter()
                    .filter(|r| wraps(r.info.kind) && !r.container)
                    .filter(|r| content.y_range().contains(r.whole.center().y))
                    .map(|r| (r.info.kind, boxed(r.info.kind, r.whole)))
                    .filter(|(_, rect)| rect.right() > edge + slack)
                    .collect();
                let tools = records
                    .iter()
                    .filter(|r| r.info.kind.starts_with("icon button"));
                if page == Page::Basic && tools.count() < 5 {
                    return Err(format!("{key}, {share}: the premise: the tool bar's five"));
                }
                assert!(
                    cut.is_empty(),
                    "{key}, {page:?}, {share}: past {edge}: {cut:?}"
                );
            }
        }
    }
    Ok(())
}

/// Parity item 23: the Icons page's sections are the gpui showcase's, the Icon Sizes cells in
/// its order with their names on one line, every role's cell named by the role.
#[test]
fn the_icons_page_has_the_gpui_showcases_sections() {
    let harness = open_page(Page::Icons, egui::Theme::Light);
    let records = harness.state().registry.records();
    let sizes: Vec<egui::Rect> = records
        .iter()
        .filter(|r| r.info.kind == "Label · icon size")
        .map(|r| r.rect)
        .collect();
    assert_eq!(sizes.len(), 5, "five Icon Sizes cells");
    assert!(
        sizes
            .windows(2)
            .all(|w| w[0].right() <= w[1].left() && (w[0].bottom() - w[1].bottom()).abs() < 1.0),
        "the Icon Sizes names are not on one line, left to right: {sizes:?}"
    );
    let names = records
        .iter()
        .filter(|r| r.info.kind == "Label · icon name")
        .count();
    assert_eq!(
        names,
        native_theme::icons::IconRole::ALL.len(),
        "a named cell per role"
    );
    let headings: Vec<egui::accesskit::NodeId> = records
        .iter()
        .filter(|r| r.info.kind == "heading")
        .map(|r| r.id.accesskit_id())
        .collect();
    let shown: Vec<String> = harness
        .query_all(By::new().predicate(move |n| headings.contains(&n.locate().0)))
        .filter_map(|n| n.accesskit_node().value())
        .collect();
    for heading in ["Icon Sizes", "Animated Icons", "Native Theme Icons: "] {
        assert!(
            shown.iter().any(|s| s.starts_with(heading)),
            "no {heading} heading in {shown:?}"
        );
    }
}

/// A freedesktop icon theme name no icon theme is installed under, so the Icons page draws its
/// placeholders.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
const ABSENT_ICON_THEME: &str = "native-theme-test-no-such-icon-theme";

/// The Icons page's placeholder for an icon the set lacks is filled with the installed 0.8.0
/// theme's `button.body(NONE).fill`, as gpui's skeleton is: under [`TEST_PRESET`] with a
/// freedesktop icon theme no host has ([`ABSENT_ICON_THEME`]), whose roles are absent, and that
/// fill patched to `colors.window.border`, a colour of the same theme its unpatched
/// `button.body(NONE).fill` is not, every `Image (absent)` square is filled with it.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_icons_placeholder_takes_the_08_button_fill() -> Result<(), String> {
    use native_theme::{ButtonRule, Paint, PartPatch, ThemePatch, WidgetState};
    let (mut harness, r) = open_patched(Page::Icons, egui::Theme::Light, TEST_PRESET, |r| {
        Some(ThemePatch::new().button(
            ButtonRule::new().body(PartPatch::new().fill(Paint::Solid(r.colors.window.border?))),
        ))
    })?;
    harness.state_mut().settings.icon = IconSetChoice::Freedesktop(ABSENT_ICON_THEME.to_owned());
    harness.run_steps(SETTLE);
    let fill = crate::demo::drawn_fill(&r.button.body(WidgetState::NONE))
        .ok_or("the patch states no button.body(NONE).fill")?;
    let unpatched = open_page_under(Page::Icons, egui::Theme::Light, TEST_PRESET)
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .map(|r| crate::demo::drawn_fill(&r.button.body(WidgetState::NONE)))
        .ok_or("no 0.8.0 theme installed")?;
    assert_ne!(
        Some(fill),
        unpatched,
        "the patched fill is the unpatched button.body(NONE).fill, so the patch proves nothing"
    );
    let absent: Vec<egui::Rect> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "Image (absent)")
        .map(|r| r.rect)
        .collect();
    if absent.is_empty() {
        return Err(
            "the preset's icon choice lacks no role, so no placeholder is drawn".to_owned(),
        );
    }
    let shapes = harness.output().shapes.clone();
    for rect in absent {
        let filled = shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) => shape.fill == fill && rect.contains_rect(shape.rect),
            _ => false,
        });
        assert!(
            filled,
            "the placeholder at {rect:?} is not filled with {fill:?}"
        );
    }
    Ok(())
}

/// Parity items 19 and 21: the command palette and About are the widgets crate's `Dialog`s,
/// titled, in the theme's scrim; under kde-breeze, whose dialogs state one, the title row's close
/// button closes them, and they leave over `dialog.exit_transition`.
#[test]
fn the_palette_and_about_are_dialogs() -> Result<(), String> {
    for (action, title) in [
        (Action::OpenCommandPalette, "Command Palette"),
        (Action::OpenAbout, "About"),
    ] {
        // installed through the Theme row's path, as `--theme` takes no other platform's preset
        let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
        harness.run_steps(SETTLE);
        let scrim = {
            let r = harness.state().atlas.resolved(egui::Theme::Light);
            let r = r.ok_or("no theme")?;
            let exit = r.dialog.exit_transition.ok_or("no exit")?;
            assert!((1..250).contains(&exit.duration_ms), "{exit:?}");
            native_theme_egui::convert::to_color32(r.colors.scrim.ok_or("no scrim")?.into())
        };
        let ctx = harness.ctx.clone();
        let screen = ctx.content_rect();
        let scrims = |harness: &Harness<'_, App>| -> Vec<egui::Color32> {
            let shapes = harness.output().shapes.iter();
            shapes
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(r) if r.rect == screen && r.fill.a() < 255 => Some(r.fill),
                    _ => None,
                })
                .filter(|fill| fill.a() > 0)
                .collect()
        };
        let open = |harness: &Harness<'_, App>| {
            let app = harness.state();
            app.palette.is_some() || app.about_open
        };
        harness.state_mut().run_action(action, &ctx);
        harness.run_steps(SETTLE);
        assert!(open(&harness), "{title}");
        assert!(
            harness
                .query_by_role_and_label(Role::Dialog, title)
                .is_some(),
            "{title}: the dialog's name"
        );
        assert_eq!(scrims(&harness), [scrim], "{title}: the theme's scrim");
        // About's own Close stands after the title row's
        harness
            .query_all_by_role_and_label(Role::Button, "Close")
            .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
            .ok_or("no close button")?
            .click();
        harness.step();
        assert!(!open(&harness), "{title}: the close button left it open");
        // the first frame of its way out, which takes less than the harness's next step
        harness.step();
        assert_eq!(scrims(&harness), [scrim], "{title}: it leaves");
        harness.step();
        assert_eq!(scrims(&harness), [], "{title}: gone");
    }
    Ok(())
}

/// Where a Ghost button is found: the `n`th record of a kind, or the first button of an
/// AccessKit label, for one no record names alone or one the content draws unrecorded.
#[derive(Clone, Copy, Debug)]
enum GhostAt {
    Kind(&'static str, usize),
    Label(&'static str),
}

/// A Ghost button's global rect, and its record's `not_themeable` lines where it is recorded.
fn ghost_at(
    harness: &Harness<'_, App>,
    at: GhostAt,
) -> (egui::Rect, Option<Vec<(&'static str, String)>>) {
    let records = harness.state().registry.records();
    match at {
        GhostAt::Kind(kind, n) => {
            let record = records
                .iter()
                .filter(|r| r.info.kind == kind)
                .nth(n)
                .unwrap_or_else(|| panic!("no record {n} of kind {kind}"));
            let rect = harness
                .ctx
                .layer_transform_to_global(record.layer)
                .map_or(record.rect, |t| t.mul_rect(record.rect));
            (rect, Some(record.info.not_themeable.clone()))
        }
        GhostAt::Label(label) => {
            let node = harness
                .query_all_by_role_and_label(Role::Button, label)
                .next()
                .unwrap_or_else(|| panic!("no {label} button"));
            let id = node.accesskit_node().locate().0;
            let not_themeable = records
                .iter()
                .find(|r| r.id.accesskit_id() == id)
                .map(|r| r.info.not_themeable.clone());
            (node.rect(), not_themeable)
        }
    }
}

/// A Ghost button keeps its size in every state. egui lays a `frame_when_inactive(false)`
/// button out at rest without its frame and hovered or pressed with it, whose stroke adds to
/// its size (`egui/src/widgets/button.rs:364-368`), so each Ghost button is drawn in a Ghost
/// scope instead (`demo::ghost`), its record noting it: the rect with the pointer off it is the
/// rect with the pointer on it and pressing it, for each kind, on the screen that draws it.
#[test]
fn a_ghost_button_keeps_its_size_when_hovered_and_pressed() {
    type Setup = fn(&mut Harness<'static, App>);
    let none: Setup = |_| {};
    let panel_hidden: Setup = |h| h.state_mut().side_panel_visible = false;
    let info_shown: Setup = |h| {
        let pos = centre_of(h, "Label (typography)");
        hover_and_settle(h, pos);
        assert!(shown_id(h).is_some(), "Widget Info shows nothing to copy");
    };
    // The last field: whether the button is Ghost there; the side-panel toggle that is on is the
    // widgets crate's checked button, framed at rest, and keeps its size as egui lays it.
    let cases: [(&str, Setup, GhostAt, bool); 5] = [
        ("toolbar", none, GhostAt::Label("Command Palette"), true),
        (
            "side panel toggle, panel shown",
            none,
            GhostAt::Label("Toggle Side Panel"),
            false,
        ),
        (
            "side panel toggle, panel hidden",
            panel_hidden,
            GhostAt::Label("Toggle Side Panel"),
            true,
        ),
        (
            "Pages menu button",
            none,
            GhostAt::Kind("Menu button · Pages", 0),
            true,
        ),
        (
            "Widget Info's Copy",
            info_shown,
            GhostAt::Label("Copy"),
            true,
        ),
    ];
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        for (what, setup, at, ghost) in cases {
            let mut harness = open(theme, cli(&[("--theme", TEST_PRESET)]));
            harness.run_steps(4);
            setup(&mut harness);
            harness.run_steps(4);
            harness.remove_cursor();
            harness.run_steps(2);
            let (rest, not_themeable) = ghost_at(&harness, at);
            harness.hover_at(rest.center());
            harness.run_steps(2);
            let (hovered, _) = ghost_at(&harness, at);
            harness.drag_at(rest.center());
            harness.run_steps(2);
            let (pressed, _) = ghost_at(&harness, at);
            assert_eq!(
                (hovered, pressed),
                (rest, rest),
                "{what} under {theme:?}: hovered and pressed, not its resting rect"
            );
            if let Some(not_themeable) = not_themeable {
                assert_eq!(
                    not_themeable
                        .iter()
                        .any(|(k, _)| *k == crate::demo::GHOST_NOTE.0),
                    ghost,
                    "{what} under {theme:?}: its record notes it Ghost: {not_themeable:?}"
                );
            }
        }
    }
}

/// The Basic page's check boxes and radio buttons, and the rows they sit in, are as tall as the
/// indicator the theme states or their label, not a push button's height: the model states no
/// row height for either (kde-breeze light: a 20 `checkbox.indicator(NONE).min_size` beside a
/// push button drawn 32 tall, whose `button.body(NONE).min_size[1]` is unstated; material-3
/// light: 18 under a stated 40).
#[test]
fn basic_checkbox_and_radio_rows_fit_the_indicator() -> Result<(), String> {
    use native_theme::WidgetState;
    for preset in ["kde-breeze", "material-3"] {
        let harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .cloned()
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?;
        let indicator = r.checkbox.indicator(WidgetState::NONE).min_size[0]
            .ok_or_else(|| format!("{preset} states no checkbox.indicator(NONE).min_size[0]"))?;
        let records = harness.state().registry.records();
        let rects = |kind: &str| -> Vec<egui::Rect> {
            records
                .iter()
                .filter(|r| r.info.kind == kind)
                .map(|r| r.rect)
                .collect()
        };
        let (checkboxes, radios) = (rects("checkbox (unchecked)"), rects("RadioButton"));
        assert!(
            !checkboxes.is_empty() && radios.len() == 2,
            "{preset}: the controls were not recorded"
        );
        let button = rects("button (enabled)");
        let tallest_label =
            r.checkbox.label(WidgetState::NONE).size_px * native_theme_egui::line_height(&r) + 1.0;
        // the room the theme states round them (kde-more.md K183)
        let container = r.checkbox.container(WidgetState::NONE);
        let [top, _, bottom, _] =
            native_theme_egui::padding_of(&container).map(Option::unwrap_or_default);
        let tallest_label = tallest_label + top + bottom;
        for rect in checkboxes.iter().chain(&radios) {
            assert!(
                rect.height() >= indicator - 0.01,
                "{preset}: {rect:?} is shorter than the indicator"
            );
            assert!(
                rect.height() <= indicator.max(tallest_label),
                "{preset}: {rect:?} is taller than the indicator and its label"
            );
            assert!(
                button.iter().all(|b| rect.height() < b.height()),
                "{preset}: {rect:?} is as tall as a push button"
            );
        }
        // One control per row, each row `layout.widget_gap` below the one above: a row as tall as
        // a push button would leave more room between the controls than the gap.
        let gap = r
            .layout
            .widget_gap
            .ok_or_else(|| format!("{preset} states no layout.widget_gap"))?;
        let mut rows: Vec<egui::Rect> = [
            "checkbox (unchecked)",
            "checkbox (checked)",
            "checkbox (disabled)",
        ]
        .iter()
        .flat_map(|kind| rects(kind))
        .collect();
        rows.sort_by(|a, b| a.top().total_cmp(&b.top()));
        for pair in rows.windows(2).chain(radios.windows(2)) {
            let [above, below] = pair else { continue };
            assert!(
                (below.top() - above.bottom() - gap).abs() < 0.5,
                "{preset}: {below:?} lies {} below {above:?}, widget_gap is {gap}",
                below.top() - above.bottom()
            );
        }
    }
    Ok(())
}

/// A note of the atlas a widget's record carries under *Not themeable* is a line of prose that
/// names the value's home, not the note's `Debug` form: the Basic text area's frame of corners
/// whose radii differ corner by corner.
#[test]
fn a_records_atlas_note_is_prose_naming_the_home() -> Result<(), String> {
    use native_theme::{CornerCurve, CornerRadius, Corners, InputRule, PartPatch, ThemePatch};
    let corners = Corners {
        radius: CornerRadius::PerCorner {
            top_left: 2.0,
            top_right: 6.0,
            bottom_right: 6.0,
            bottom_left: 6.0,
        },
        curve: CornerCurve::Circular,
    };
    let (harness, _) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |_| {
        Some(ThemePatch::new().text_area(InputRule::new().field(PartPatch::new().corners(corners))))
    })?;
    let notes: Vec<String> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "TextEdit (multiline)")
        .flat_map(|r| r.info.not_themeable.iter())
        .filter(|(what, _)| *what == "frame")
        .map(|(_, note)| note.clone())
        .collect();
    assert_eq!(
        notes,
        vec!["text_area.field(NONE).corners: stated in a form egui cannot draw".to_owned()],
        "the text area's frame notes"
    );
    Ok(())
}

/// A field's line on one side (0.8.3 spec, the egui part, E8), 1 and 2 px, on the Basic page's
/// text area and its focused single-line field, under kde-breeze light: the field's frame
/// strokes no side, and the line is painted on that side alone, inside the edge
/// (`pages::paint_field_edges`, `native_theme_egui::paint_edges`), as wide as stated.
#[test]
fn a_fields_line_on_one_side_is_painted_on_that_side_alone() -> Result<(), String> {
    use native_theme::{
        Color, InputRule, Paint, PartPatch, Stroke, StrokeAlign, StrokeSide, ThemePatch,
    };
    let colour = Color::rgb(0.5, 0.25, 0.75);
    let painted = native_theme_egui::to_color32(colour);
    for (field, id) in [
        ("text area", "basic.text_area.field"),
        ("single-line field", "basic.text_inputs.focused"),
    ] {
        for side in 0..4 {
            for width in [1.0_f32, 2.0] {
                let at = format!("{field}, {width} px on side {side}");
                let line = |i: usize| {
                    if i == side {
                        StrokeSide {
                            width,
                            paint: Paint::Solid(colour),
                        }
                    } else {
                        StrokeSide::default()
                    }
                };
                let stroke = Stroke::sides(line(0), line(1), line(2), line(3), StrokeAlign::Inside);
                let rule = InputRule::new().field(PartPatch::new().stroke(stroke));
                let patch = if field == "text area" {
                    ThemePatch::new().text_area(rule)
                } else {
                    ThemePatch::new().input(rule)
                };
                let (harness, _) =
                    open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |_| {
                        Some(patch)
                    })?;
                let rect = element_rect(&harness, id)?;
                let strokes: Vec<egui::Stroke> =
                    frames_at(&harness, rect).iter().map(|f| f.1).collect();
                assert_eq!(strokes, [egui::Stroke::NONE], "{at}: the frame");
                let bands: Vec<egui::Rect> = harness
                    .output()
                    .shapes
                    .iter()
                    .filter_map(|clipped| match &clipped.shape {
                        egui::Shape::Rect(s)
                            if s.fill == painted && rect.expand(1.0).contains_rect(s.rect) =>
                        {
                            Some(s.rect)
                        }
                        _ => None,
                    })
                    .collect();
                let want = match side {
                    0 => egui::Rect::from_min_max(
                        rect.min,
                        egui::pos2(rect.max.x, rect.min.y + width),
                    ),
                    1 => egui::Rect::from_min_max(
                        egui::pos2(rect.max.x - width, rect.min.y),
                        rect.max,
                    ),
                    2 => egui::Rect::from_min_max(
                        egui::pos2(rect.min.x, rect.max.y - width),
                        rect.max,
                    ),
                    _ => egui::Rect::from_min_max(
                        rect.min,
                        egui::pos2(rect.min.x + width, rect.max.y),
                    ),
                };
                assert_eq!(bands, [want], "{at}: the bands painted");
            }
        }
    }
    Ok(())
}

/// The inside of a list frame a pill rounds is a pill, the largest radius egui holds, not that
/// radius less the frame's stroke; a frame of a length radius keeps the radius less its stroke.
#[test]
fn a_pill_list_frames_inside_is_a_pill() -> Result<(), String> {
    use native_theme::{
        Corners, ListRule, ListVariant, PartPatch, Preset, Stroke, Theme, ThemeContext, ThemePatch,
    };
    let theme = Theme::preset(Preset::KdeBreeze);
    let r = theme.resolve(&ThemeContext::light());
    let width = r.layout.border_width;
    if width <= 0.0 {
        return Err(format!(
            "kde-breeze's layout.border_width is {width}, no stroke to subtract"
        ));
    }
    let border = r
        .colors
        .window
        .border
        .ok_or("kde-breeze states no window border")?;
    let frame_of = |corners: Corners| {
        let patch = ThemePatch::new().list(
            ListRule::new().variant(ListVariant::Plain).container(
                PartPatch::new()
                    .corners(corners)
                    .stroke(Stroke::uniform(width, border)),
            ),
        );
        let patched = theme
            .clone()
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let rest = native_theme::WidgetState::NONE;
        crate::pages::basic::list_frame(Some(&patched), ListVariant::Plain, rest)
    };
    let pill = f32::from(u8::MAX);
    let (frame, inner) = frame_of(Corners::pill());
    assert_eq!(
        (frame.stroke.width, frame.corner_radius, inner),
        (width, egui::CornerRadius::same(u8::MAX), pill),
        "a pill frame's inside is not a pill"
    );
    let length = 4.0 * width;
    let (frame, inner) = frame_of(Corners::uniform(length));
    assert_eq!(
        (frame.stroke.width, inner),
        (width, length - width),
        "a frame of radius {length} has not its radius less its stroke inside"
    );
    Ok(())
}

/// The Basic page applies the leaves egui never reads from the style, per call, as the connector
/// spec asks of the application (§5.3, §5.4), of the installed 0.8.0 theme: each push button is
/// at least `button.body(NONE).min_size` where stated, each text field
/// `input.field(NONE).min_size[1]` tall where stated; the disabled field is filled with
/// `input.field(DISABLED).fill` where a rule states it, else its fill at rest, at
/// `input.disabled_opacity`, its frame built in the disabled cell; and the link's text is
/// underlined, at rest, exactly where `link.label(NONE)` states an underline decoration.
#[test]
fn the_basic_page_applies_the_per_call_leaves() -> Result<(), String> {
    use crate::demo::{drawn_fill, drawn_state_fill};
    use native_theme::{DecorationKind, TextStated, WidgetState};
    // whether a preset states `button.body(NONE).min_size`'s width, its height and
    // `input.field(NONE).min_size[1]`, so no check below passes on an unstated value alone
    let mut stated = [false; 3];
    for preset in ["kde-breeze", "material-3"] {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        harness.remove_cursor();
        harness.run_steps(2);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .cloned()
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?;
        let [min_width, min_height] = r.button.body(WidgetState::NONE).min_size;
        let field_height = r.input.field(WidgetState::NONE).min_size[1];
        for (seen, value) in stated.iter_mut().zip([min_width, min_height, field_height]) {
            *seen |= value.is_some();
        }
        let rect_of = |kind: &str| {
            harness
                .state()
                .registry
                .records()
                .iter()
                .find(|r| r.info.kind == kind)
                .map(|r| r.rect)
                .unwrap_or_else(|| panic!("{preset}: no record of kind {kind}"))
        };
        for kind in [
            "button (enabled)",
            "button (suggested action)",
            "button (disabled)",
            "tooltip button",
        ] {
            let rect = rect_of(kind);
            assert!(
                min_width.is_none_or(|w| rect.width() >= w - 0.01)
                    && min_height.is_none_or(|h| rect.height() >= h - 0.01),
                "{preset}: {kind} is {rect:?}, under button.body(NONE).min_size \
                 {min_width:?} x {min_height:?}"
            );
        }
        for kind in [
            "TextEdit (hint)",
            "TextEdit (single line)",
            "TextEdit (disabled)",
        ] {
            let rect = rect_of(kind);
            assert!(
                field_height.is_none_or(|h| rect.height() >= h - 0.01),
                "{preset}: {kind} is {rect:?}, under input.field(NONE).min_size[1] {field_height:?}"
            );
        }
        let disabled = rect_of("TextEdit (disabled)");
        // material-3's outlined field has no disabled container (docs/platform-facts.md §2.4),
        // so it keeps its fill at rest. egui fades the disabled field by
        // `input.disabled_opacity` on top (docs/platform-facts.md §2.1.6).
        let opacity = r
            .input
            .disabled_opacity
            .ok_or_else(|| format!("{preset} states no input.disabled_opacity"))?;
        let fill = drawn_state_fill(&r.input.field(WidgetState::DISABLED))
            .or_else(|| drawn_fill(&r.input.field(WidgetState::NONE)))
            .map(|fill| fill.gamma_multiply(opacity));
        let shapes = harness.output().shapes.clone();
        let filled = shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Rect(r) => {
                Some(r.fill) == fill && disabled.contains_rect(r.rect.shrink(1.0))
            }
            _ => false,
        });
        assert!(
            fill.is_some() && filled,
            "{preset}: the disabled field is not filled with {fill:?}"
        );
        let rest = r.link.label(WidgetState::NONE);
        let underline = rest.stated.contains(TextStated::DECORATION)
            && rest.decoration.kind == DecorationKind::Underline;
        let underlined: Vec<bool> = shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.job.text == "Link" => Some(
                    text.galley
                        .job
                        .sections
                        .iter()
                        .all(|s| s.format.underline.width > 0.0),
                ),
                _ => None,
            })
            .collect();
        assert_eq!(
            underlined,
            vec![underline],
            "{preset}: the link's underline at rest is not link.label(NONE)'s decoration"
        );
    }
    for (seen, leaf) in stated.into_iter().zip([
        "button.body(NONE).min_size[0]",
        "button.body(NONE).min_size[1]",
        "input.field(NONE).min_size[1]",
    ]) {
        if !seen {
            return Err(format!(
                "neither kde-breeze nor material-3 states {leaf}: its check checked nothing"
            ));
        }
    }
    Ok(())
}

/// M9-106 and M9-108: the per-call leaves the connector leaves to the application
/// (`src/mapping.md`: `dialog.panel.min_size`, `dialog.panel.max_size`,
/// `button.body(NONE).min_size[0]` and `input.field(NONE).min_size[1]`, DERIVED) reach the palette pages
/// as they reach Basic. Under windows-11 set directly, which states every one: the Overlays
/// page's modal is at least the 0.8.0 theme's `dialog.panel.min_size` and at most its
/// `max_size`, under a patch whose least width is past the unpatched preset's
/// `dialog.panel.max_size[0]`; every `Role::Button` kind of the Buttons and Overlays pages built with
/// `Button::new` is at least the 0.8.0 theme's `button.body(NONE).min_size[0]` wide, there and
/// under kde-breeze, whose minimum is wider than egui's buttons; and every `TextEdit (…)` of the
/// Inputs page at least `input.field(NONE).min_size[1]` tall, there and under adwaita and
/// material-3, whose fields are taller than egui's. egui's own kinds and its small button keep egui's sizes, as the gpui showcase's small
/// button keeps gpui-component's, each saying so under *Not themeable*.
#[test]
fn the_palette_pages_apply_the_per_call_leaves() -> Result<(), String> {
    fn rects(harness: &Harness<'_, App>, kind: &str) -> Vec<egui::Rect> {
        let rects: Vec<egui::Rect> = harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == kind)
            .map(|r| r.rect)
            .collect();
        assert!(!rects.is_empty(), "no record of kind {kind}");
        rects
    }
    fn assert_noted(harness: &Harness<'_, App>, kind: &str, leaf: &str) {
        let notes: Vec<String> = harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == kind)
            .flat_map(|r| r.info.not_themeable.iter())
            .map(|(what, note)| format!("{what}: {note}"))
            .collect();
        assert!(
            notes
                .iter()
                .any(|n| n.contains(leaf) && n.contains("not applied")),
            "{kind}: no Not themeable line says {leaf} is not applied: {notes:?}"
        );
    }
    let wide_enough = |harness: &Harness<'_, App>, kinds: &[&str]| -> Result<(), String> {
        let [min_width, _] = harness
            .state()
            .atlas
            .resolved(harness.ctx.theme())
            .ok_or("no 0.8.0 theme installed")?
            .button
            .body(native_theme::WidgetState::NONE)
            .min_size;
        let min_width = min_width.ok_or("no button.body(NONE).min_size[0] stated")?;
        assert!(min_width > 0.0, "a least width that is no case");
        for kind in kinds {
            for rect in rects(harness, kind) {
                assert!(
                    rect.width() >= min_width - 0.01,
                    "{kind} is {rect:?}, narrower than button.body(NONE).min_size[0] {min_width}"
                );
            }
        }
        Ok(())
    };

    // windows-11's buttons are as wide as its 64 px already; kde-breeze's 82 px is wider.
    for preset in ["windows-11", "kde-breeze"] {
        let harness = open_page_under(Page::Buttons, egui::Theme::Light, preset);
        wide_enough(
            &harness,
            &[
                "button (enabled)",
                "button (icon and text)",
                "button (frameless)",
                "button (shortcut text)",
                "button (suggested action)",
                "button (disabled)",
            ],
        )?;
        for kind in [
            "ui.button",
            "ui.small_button",
            "ui.toggle_value",
            "button (small)",
        ] {
            assert_noted(&harness, kind, "button.body(NONE).min_size");
        }
    }

    // windows-11's `dialog.panel` widths patched past the unpatched preset's
    // `dialog.panel.max_size[0]`, so a modal sized by the unpatched extents is too narrow
    let mut plain_max_w = None;
    let (mut harness, r) = open_patched(Page::Overlays, egui::Theme::Light, "windows-11", |r| {
        use native_theme::{DialogPatch, PartPatch, ThemePatch, WidgetPatchMap};
        let [max_w, _] = r.dialog.panel.max_size;
        plain_max_w = max_w;
        let min_w = max_w? + 50.0;
        Some(
            ThemePatch::new().widget_rules(
                WidgetPatchMap::new().dialog(
                    DialogPatch::new().panel(
                        PartPatch::new()
                            .min_size([Some(min_w), r.dialog.panel.min_size[1]])
                            .max_size([Some(min_w + 50.0), r.dialog.panel.max_size[1]]),
                    ),
                ),
            ),
        )
    })?;
    let panel = &r.dialog.panel;
    let ([Some(min_w), Some(min_h)], [Some(max_w), Some(max_h)]) = (panel.min_size, panel.max_size)
    else {
        return Err("windows-11 states not every dialog.panel extent".to_owned());
    };
    assert!(
        plain_max_w.is_some_and(|plain| min_w > plain),
        "the patched dialog.panel.min_size[0] {min_w} is not past the unpatched \
         dialog.panel.max_size[0] {plain_max_w:?}"
    );
    wide_enough(
        &harness,
        &[
            "open window button",
            "open modal button",
            "open popup button",
            "tooltip button",
        ],
    )?;
    harness.get_by_label("Open modal").click();
    harness.run_steps(SETTLE);
    let least = r.button.body(native_theme::WidgetState::NONE).min_size[0]
        .ok_or("no button.body(NONE).min_size[0] stated")?;
    for label in ["OK", "Cancel"] {
        let wide = harness.get_by_label(label).rect().width();
        assert!(
            wide >= least - 0.01,
            "{label} is {wide} wide, under {least}"
        );
    }
    for modal in rects(&harness, "modal") {
        assert!(
            modal.width() >= min_w - 0.01
                && modal.width() <= max_w + 0.01
                && modal.height() >= min_h - 0.01
                && modal.height() <= max_h + 0.01,
            "the modal is {:?}, outside dialog.panel.min_size..max_size {min_w}..{max_w} x \
             {min_h}..{max_h}",
            modal.size(),
        );
    }
    harness.key_press(egui::Key::Escape);
    harness.run_steps(SETTLE);
    harness.get_by_label("Open popup").click();
    harness.run_steps(SETTLE);
    wide_enough(&harness, &["popup item"])?;

    // windows-11's fields are as tall as egui's one row and margin already; adwaita's, which
    // states no vertical padding, and material-3's, the tallest stated, are taller than that.
    for preset in ["windows-11", "adwaita", "material-3"] {
        let harness = open_page_under(Page::Inputs, egui::Theme::Light, preset);
        let [_, min_height] = harness
            .state()
            .atlas
            .resolved(harness.ctx.theme())
            .ok_or("no 0.8.0 theme installed")?
            .input
            .field(native_theme::WidgetState::NONE)
            .min_size;
        let min_height =
            min_height.ok_or_else(|| format!("{preset}: no input.field(NONE).min_size[1]"))?;
        assert!(min_height > 0.0, "{preset}: a least height that is no case");
        for kind in [
            "TextEdit (single line)",
            "TextEdit (multiline)",
            "TextEdit (password)",
            "TextEdit (hint)",
            "TextEdit (disabled)",
        ] {
            for rect in rects(&harness, kind) {
                assert!(
                    rect.height() >= min_height - 0.01,
                    "{preset}: {kind} is {rect:?}, under input.field(NONE).min_size[1] \
                     {min_height}"
                );
            }
        }
        for kind in [
            "ui.text_edit_singleline",
            "ui.text_edit_multiline",
            "ui.code_editor",
        ] {
            assert_noted(&harness, kind, "input.field(NONE).min_size[1]");
        }
    }
    Ok(())
}

/// The Overlays page's modal lays its buttons out in the installed 0.8.0 theme's
/// `dialog.button_order`, or its message says that the theme states none; the unpatched
/// kde-breeze states primary left, and patched to primary right, "Cancel" is drawn left of
/// "OK".
#[test]
fn the_modal_takes_the_08_button_order_or_says_it_is_unstated() -> Result<(), String> {
    use crate::pages::overlays::modal_message;
    use native_theme::{DialogButtonOrder, DialogPatch, ThemePatch, WidgetPatchMap};
    let message = modal_message(None);
    assert!(
        message.contains("states no dialog.button_order"),
        "the message does not say the order is unstated: {message}"
    );
    for order in [
        DialogButtonOrder::PrimaryRight,
        DialogButtonOrder::PrimaryLeft,
    ] {
        let said = modal_message(Some(order));
        assert!(!said.contains("states no"), "a stated order said unstated");
    }

    let unpatched = open_page_under(Page::Overlays, egui::Theme::Light, "kde-breeze")
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .map(|r| r.dialog.button_order)
        .ok_or("no 0.8.0 theme installed")?;
    assert_eq!(
        unpatched,
        Some(DialogButtonOrder::PrimaryLeft),
        "the unpatched kde-breeze is not primary left, so the patch proves nothing"
    );
    let (mut harness, r) = open_patched(Page::Overlays, egui::Theme::Light, "kde-breeze", |_| {
        Some(
            ThemePatch::new().widget_rules(
                WidgetPatchMap::new()
                    .dialog(DialogPatch::new().button_order(DialogButtonOrder::PrimaryRight)),
            ),
        )
    })?;
    assert_eq!(r.dialog.button_order, Some(DialogButtonOrder::PrimaryRight));
    harness.get_by_label("Open modal").click();
    harness.run_steps(SETTLE);
    let (cancel, ok) = (
        harness.get_by_label("Cancel").rect(),
        harness.get_by_label("OK").rect(),
    );
    assert!(
        cancel.center().x < ok.center().x,
        "Cancel at {cancel:?} is not left of OK at {ok:?} under the patched primary right"
    );
    Ok(())
}

/// The Overlays page's menu-bar icons are drawn at the installed 0.8.0 theme's
/// `menu.icon(NONE).size`: under kde-breeze with the bundled Material set and the size patched to
/// twice the preset's own, which the unpatched `menu.icon(NONE).size` is not, the
/// `ui.menu_image_button`, an icon alone in its button, is wider than unpatched by what the icon
/// grows; and without an installed 0.8.0 theme no size is taken.
#[cfg(feature = "material-icons")]
#[test]
fn the_menu_icons_take_the_08_menu_icon_size() -> Result<(), String> {
    use crate::pages::overlays::menu_icon_size;
    use native_theme::{IconPatch, MenuRule, ThemePatch, WidgetState};
    assert_eq!(menu_icon_size(None), None);
    let width = |harness: &Harness<'_, App>| -> Result<f32, String> {
        harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == "ui.menu_image_button")
            .map(|r| r.rect.width())
            .ok_or_else(|| "no ui.menu_image_button drawn".to_owned())
    };
    let material = |harness: &mut Harness<'static, App>| {
        harness.state_mut().settings.icon = IconSetChoice::Material;
        harness.run_steps(SETTLE);
    };

    let mut plain = open_page_under(Page::Overlays, egui::Theme::Light, "kde-breeze");
    material(&mut plain);
    let old = menu_icon_size(plain.state().atlas.resolved(egui::Theme::Light))
        .ok_or("the unpatched kde-breeze states no menu.icon(NONE).size")?;
    let (mut harness, r) = open_patched(Page::Overlays, egui::Theme::Light, "kde-breeze", |r| {
        let size = menu_icon_size(Some(r))?;
        Some(ThemePatch::new().menu(MenuRule::new().icon(IconPatch::new().size(2.0 * size))))
    })?;
    material(&mut harness);
    let size = menu_icon_size(Some(&r)).ok_or("the patch states no menu.icon(NONE).size")?;
    assert_eq!(size, r.menu.icon(WidgetState::NONE).size);
    assert!(
        (size - old).abs() > 0.5,
        "the patched {size} is the unpatched menu.icon(NONE).size {old}"
    );
    // the button holds its icon and padding alone, so it grows by what the icon grows
    let (unpatched, patched) = (width(&plain)?, width(&harness)?);
    assert!(
        (patched - unpatched - size / 2.0).abs() < 0.5,
        "the image button grows from {unpatched} to {patched}, not by the icon's growth from \
         the preset's {} to the patched menu.icon(NONE).size {size}",
        size / 2.0
    );
    Ok(())
}

/// The least sizes the Buttons and Inputs pages give are the installed 0.8.0 theme's, not the
/// unpatched preset's: under kde-breeze with `button.body(NONE).min_size[0]` patched to
/// half as wide again as the preset's own, which the first row of the Buttons page still holds
/// (a `Button` is no wider than the room its row has left), and `input.field(NONE).min_size[1]`
/// to twice the preset's own ([`open_patched`]), so neither is the unpatched theme's any more,
/// every button the
/// Buttons page builds with `Button::new` is at least the patched width and every field of the
/// Inputs page at least the patched height, where unpatched the plain button is narrower and
/// the single-line field lower than that.
#[test]
fn the_least_sizes_are_the_08_themes() -> Result<(), String> {
    // The body holds four showcase harnesses at once, which overflows the 2 MiB stack a test
    // thread gets by default (SIGABRT); it passed with `RUST_MIN_STACK=16777216`, so it runs on
    // a thread given that 16 MiB stack.
    const STACK: usize = 16 * 1024 * 1024;
    let body = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(least_sizes_are_the_08_themes)
        .map_err(|e| format!("the test thread did not start: {e}"))?;
    match body.join() {
        Ok(result) => result,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

/// [`the_least_sizes_are_the_08_themes`]'s body.
fn least_sizes_are_the_08_themes() -> Result<(), String> {
    use native_theme::{ButtonRule, InputRule, PartPatch, ThemePatch, WidgetState};
    let rect_of = |harness: &Harness<'_, App>, kind: &str| -> Result<egui::Rect, String> {
        harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == kind)
            .map(|r| r.rect)
            .ok_or_else(|| format!("no record of kind {kind}"))
    };

    let plain = open_page_under(Page::Buttons, egui::Theme::Light, "kde-breeze");
    let old_width = plain
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .and_then(|r| r.button.body(WidgetState::NONE).min_size[0])
        .ok_or("the unpatched kde-breeze states no button.body(NONE).min_size[0]")?;
    let wider =
        |r: &native_theme::ResolvedTheme| {
            let [width, _] = r.button.body(WidgetState::NONE).min_size;
            Some(ThemePatch::new().button(
                ButtonRule::new().body(PartPatch::new().min_size([Some(1.5 * width?), None])),
            ))
        };
    let (basic, _) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", wider)?;
    let (harness, r) = open_patched(Page::Buttons, egui::Theme::Light, "kde-breeze", wider)?;
    let [width, _] = r.button.body(WidgetState::NONE).min_size;
    let width = width.ok_or("the patch states no button.body(NONE).min_size[0]")?;
    assert!(
        width > old_width,
        "the patched {width} is not wider than the unpatched button.body(NONE).min_size[0] \
         {old_width}"
    );
    let unpatched = rect_of(&plain, "button (enabled)")?.width();
    assert!(
        unpatched < width - 0.01,
        "the plain button is {unpatched} wide unpatched, so the patch proves nothing"
    );
    for kind in [
        "button (enabled)",
        "button (icon and text)",
        "button (frameless)",
        "button (shortcut text)",
        "button (suggested action)",
        "button (disabled)",
    ] {
        let rect = rect_of(&harness, kind)?;
        assert!(
            rect.width() >= width - 0.01,
            "{kind} is {rect:?}, narrower than the patched button.body(NONE).min_size[0] {width}"
        );
    }
    for kind in [
        "button (enabled)",
        "button (suggested action)",
        "button (disabled)",
        "tooltip button",
        "toggle button (on)",
    ] {
        let rect = rect_of(&basic, kind)?;
        assert!(
            rect.width() >= width - 0.01,
            "Basic: {kind} is {rect:?}, narrower than the patched button.body(NONE).min_size[0] \
             {width}"
        );
    }

    let plain = open_page_under(Page::Inputs, egui::Theme::Light, "kde-breeze");
    let old_height = plain
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .and_then(|r| r.input.field(WidgetState::NONE).min_size[1])
        .ok_or("the unpatched kde-breeze states no input.field(NONE).min_size[1]")?;
    let taller =
        |r: &native_theme::ResolvedTheme| {
            let [_, height] = r.input.field(WidgetState::NONE).min_size;
            Some(ThemePatch::new().input(
                InputRule::new().field(PartPatch::new().min_size([None, Some(2.0 * height?)])),
            ))
        };
    let (basic, _) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", taller)?;
    let (harness, r) = open_patched(Page::Inputs, egui::Theme::Light, "kde-breeze", taller)?;
    let [_, height] = r.input.field(WidgetState::NONE).min_size;
    let height = height.ok_or("the patch states no input.field(NONE).min_size[1]")?;
    assert!(
        height > old_height,
        "the patched {height} is not taller than the unpatched input.field(NONE).min_size[1] \
         {old_height}"
    );
    let unpatched = rect_of(&plain, "TextEdit (single line)")?.height();
    assert!(
        unpatched < height - 0.01,
        "the single-line field is {unpatched} tall unpatched, so the patch proves nothing"
    );
    for kind in [
        "TextEdit (single line)",
        "TextEdit (multiline)",
        "TextEdit (password)",
        "TextEdit (hint)",
        "TextEdit (disabled)",
    ] {
        let rect = rect_of(&harness, kind)?;
        assert!(
            rect.height() >= height - 0.01,
            "{kind} is {rect:?}, under the patched input.field(NONE).min_size[1] {height}"
        );
    }
    for kind in [
        "TextEdit (hint)",
        "TextEdit (single line)",
        "TextEdit (disabled)",
        "TextEdit (focused)",
        "spin box",
    ] {
        let rect = rect_of(&basic, kind)?;
        assert!(
            rect.height() >= height - 0.01,
            "Basic: {kind} is {rect:?}, under the patched input.field(NONE).min_size[1] {height}"
        );
    }
    Ok(())
}

/// The Inputs page builds each field's frame inside its `Role::Input` scope, as
/// `native_theme_egui::input_frame` and `native_theme_egui::text_area_frame` ask, so the frame takes the field's border,
/// not the button's the base style holds: under the 0.8.0 material-3, whose button has no line
/// and whose field has one, each field's frame (the `Shape::Rect` in the field's fill inside its
/// rectangle) is stroked at `input.field(NONE)`'s (`text_area.field(NONE)`'s) stroke width and
/// rounded by its corners.
#[test]
fn the_inputs_page_frames_its_fields_in_their_own_border() -> Result<(), String> {
    use crate::demo::drawn_fill;
    use native_theme::WidgetState;
    use native_theme_egui::{radius_of, stroke_width_of};
    let harness = open_page_under(Page::Inputs, egui::Theme::Light, "material-3");
    let r = harness
        .state()
        .atlas
        .resolved(harness.ctx.theme())
        .ok_or("no 0.8.0 theme installed")?;
    let (input, area) = (
        r.input.field(WidgetState::NONE),
        r.text_area.field(WidgetState::NONE),
    );
    assert_ne!(
        stroke_width_of(&input),
        stroke_width_of(&r.button.body(WidgetState::NONE)),
        "the case this covers: a field's line that is not the button's"
    );
    let fill = drawn_fill(&input).ok_or("no input.field(NONE).fill")?;
    for (kind, field) in [
        ("TextEdit (single line)", &input),
        ("TextEdit (password)", &input),
        ("TextEdit (hint)", &input),
        ("TextEdit (multiline)", &area),
    ] {
        let width = stroke_width_of(field).ok_or_else(|| format!("{kind}: no stroke width"))?;
        let radius = radius_of(field).ok_or_else(|| format!("{kind}: no corner radius"))?;
        let place = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == kind)
            .map(|r| r.rect)
            .ok_or_else(|| format!("no record of kind {kind}"))?;
        let frames: Vec<(f32, egui::CornerRadius)> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r)
                    if r.fill == fill
                        && place.expand(0.01).contains_rect(r.rect)
                        && r.rect.width() > 0.5 * place.width() =>
                {
                    Some((r.stroke.width, r.corner_radius))
                }
                _ => None,
            })
            .collect();
        let want = (
            width,
            native_theme_egui::convert::to_corner_radius(egui::CornerRadius::ZERO, radius),
        );
        assert_eq!(frames, vec![want], "{kind}: its frame at {place:?}");
    }
    Ok(())
}

/// The showcase on `tab` with `preset` installed in place of the one it opened with, through the
/// Theme row's path under the Preferences dialog's text-scaling override `factor`
/// ([`install_under`]), at rest: a preset of another platform, which `--theme` does not take
/// here, at the scale an OS setting or that override installs.
fn open_scaled(preset: &str, tab: &str, factor: f32) -> Harness<'static, App> {
    open_scaled_in(egui::Theme::Light, preset, tab, factor)
}

/// [`open_scaled`] in `theme`.
fn open_scaled_in(
    theme: egui::Theme,
    preset: &str,
    tab: &str,
    factor: f32,
) -> Harness<'static, App> {
    let mut harness = open(theme, cli(&[("--theme", TEST_PRESET), ("--tab", tab)]));
    harness.run_steps(4);
    let mut prefs = harness.state().atlas.asked().clone();
    prefs.text_scaling_factor = factor;
    harness.state_mut().settings.prefs = Some(prefs);
    install_under(&mut harness, theme, preset);
    harness
}

/// A stated row height of the 0.8.0 theme `r`, resolved at its text scale, as the gpui
/// connector's table, list and menu rows take one (`geometry::table_row_height`,
/// `with_height_rule`): verbatim at
/// a text scale of 1 or less; above 1 at least the line box of `label`, its own line height
/// where the theme states one, else its size, which the resolve has scaled already, at the
/// theme's line height (`native_theme_egui::line_height`), rounded up, with `padding` (the row's top and
/// bottom together).
fn rule(
    r: &native_theme::ResolvedTheme,
    stated: f32,
    label: &native_theme::TextStyle,
    padding: f32,
) -> f32 {
    if r.context.text_scale <= 1.0 {
        return stated;
    }
    let line = if label.stated.contains(native_theme::TextStated::LINE_HEIGHT) {
        label.line_height
    } else {
        label.size_px * native_theme_egui::line_height(r)
    };
    stated.max(line.ceil() + padding)
}

/// Each of `weights` held under the family the showcase registers a face at that weight in
/// (`demo::weight_family`), with egui's own proportional face added there, so that family is in
/// the fonts on every host and in every feature set: the showcase registers the OS's face only
/// where the OS has one (`demo::Semibold`), and where the fonts hold none `demo::weighted_family`
/// asks for the proportional family, which is also what a text drawn at the body's weight is
/// in. With the family held, a text at another weight is in it exactly when the page asks for
/// its weight. Added after the last install, whose `set_fonts` would drop it, and in effect
/// from the next pass.
fn hold_weights(harness: &mut Harness<'_, App>, weights: &[u16]) {
    let own = egui::FontDefinitions::default();
    let face = own.families[&egui::FontFamily::Proportional][0].clone();
    let data = own.font_data[&face].clone();
    for weight in weights {
        harness.ctx.add_font(egui::epaint::text::FontInsert::new(
            &format!("test-weight-{weight}"),
            egui::FontData::clone(&data),
            vec![egui::epaint::text::InsertFontFamily {
                family: crate::demo::weight_family(*weight),
                priority: egui::epaint::text::FontPriority::Lowest,
            }],
        ));
    }
    harness.run_steps(2);
}

/// The family a text at `weight` over a `body`-weight body is asked in, with the face at that
/// weight held ([`hold_weights`]): the proportional one at the body's weight, else the one the
/// showcase registers at `weight` (`demo::weighted_family`).
fn weighted(weight: u16, body: u16) -> egui::FontFamily {
    if weight == body {
        egui::FontFamily::Proportional
    } else {
        crate::demo::weight_family(weight)
    }
}

/// The font a table's header is drawn in once the installed atlas of `harness` is built again
/// with a fixture font plan ([`OldAtlas::with_plan`](crate::app::OldAtlas::with_plan)): a
/// face at the body's family, weight and slant and one at the header label's, both egui's own
/// proportional bytes, so the atlas names the header's face (`ThemeAtlas::font_family`) on
/// every host whatever faces its OS has. `list.header_label(NONE)`'s scaled size
/// (`native_theme_egui::list_header_font`) in that family, which must be a `Name`.
fn planned_header_font(harness: &mut Harness<'_, App>) -> Result<egui::FontId, String> {
    use native_theme_egui::fonts::{FontBytes, FontPlan};
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?
        .clone();
    let label = r.list.header_label(native_theme::WidgetState::NONE);
    let body = &r.typography.body;
    let bytes = || FontBytes::Static(epaint_default_fonts::UBUNTU_LIGHT);
    let plan = FontPlan::new()
        .face(&body.family, body.weight, body.style, bytes())
        .face(&label.family, label.weight, label.style, bytes());
    let atlas = harness.state().atlas.with_plan(plan)?;
    let ctx = harness.ctx.clone();
    harness.state_mut().adopt_pair(&ctx, atlas);
    harness.run_steps(4);
    let family = harness.state().atlas.font_family(&label);
    if !matches!(family, egui::FontFamily::Name(_)) {
        return Err(format!(
            "the atlas names no face of its own for the header: {family:?}"
        ));
    }
    let size = native_theme_egui::list_header_font(&r)
        .map_err(|e| e.to_string())?
        .size;
    Ok(egui::FontId::new(size, family))
}

/// The font of the painted galley of `text` whose centre lies in one of `within` (a title
/// larger than its cell is centred on it, its top left outside it).
fn galley_font(harness: &Harness<'_, App>, text: &str, within: &[egui::Rect]) -> egui::FontId {
    let shapes = flat_shapes(harness);
    let found = shapes.iter().find_map(|shape| match shape {
        egui::Shape::Text(shape)
            if shape.galley.job.text == text
                && within.iter().any(|r| {
                    r.contains(egui::Rect::from_min_size(shape.pos, shape.galley.size()).center())
                }) =>
        {
            shape
                .galley
                .job
                .sections
                .first()
                .map(|s| s.format.font_id.clone())
        }
        _ => None,
    });
    found.unwrap_or_else(|| panic!("no {text:?} galley was painted"))
}

/// M9-102, M9-103: a table's header is drawn in its font at its weight and at the scaled size,
/// on all three tables, each of the installed 0.8.0 theme: under material-3 at a text-scaling
/// factor of 1.5, the Basic table's "Name" and the Data and Theme Map tables' header labels are
/// in `list.header_label(NONE)`'s size (`native_theme_egui::list_header_font`) and the face the
/// atlas draws it in, its weight stated apart from the body's. The atlas is built with a
/// fixture font plan ([`planned_header_font`]), so a header drawn at the body's weight fails
/// here whatever faces the OS has.
#[test]
fn the_tables_headers_are_drawn_at_their_weight_and_the_scaled_size() -> Result<(), String> {
    let preset = "material-3";
    let mut basic = open_page_scaled(Page::Basic, preset, 1.5);
    let r = basic
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?
        .clone();
    let label = r.list.header_label(native_theme::WidgetState::NONE);
    let body = native_theme_egui::font_weight(&r).map_err(|e| e.to_string())?;
    assert_eq!(r.context.text_scale, 1.5, "the override is installed");
    let want = planned_header_font(&mut basic)?;
    assert_ne!(
        label.weight, body,
        "{preset}: the header's weight is not the body's"
    );
    let cell = basic.state().registry.places()["basic.table.header.name"];
    assert_eq!(
        galley_font(&basic, "Name", &[cell]),
        want,
        "{preset}: the Basic table's header"
    );
    for (tab, page, kind, title) in [
        ("data", Page::Data, "table header", "Theme"),
        ("theme-map", Page::ThemeMap, "theme map header", "Leaf"),
    ] {
        let mut page = open_page_scaled(page, preset, 1.5);
        let r = page
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or("no 0.8.0 theme installed")?
            .clone();
        let label = r.list.header_label(native_theme::WidgetState::NONE);
        let body = native_theme_egui::font_weight(&r).map_err(|e| e.to_string())?;
        assert!(
            label.stated.contains(native_theme::TextStated::WEIGHT) && label.weight != body,
            "{preset}: the 0.8.0 header's weight is not stated apart from the body's"
        );
        let want = planned_header_font(&mut page)?;
        let cells: Vec<egui::Rect> = page
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == kind)
            .map(|r| r.rect)
            .collect();
        assert_eq!(
            galley_font(&page, title, &cells),
            want,
            "{preset} {tab}: the header is not list.header_label(NONE)'s font"
        );
    }
    Ok(())
}

/// The Data and Theme Map tables' headers read the installed 0.8.0 theme: under kde-breeze with
/// `list.header_label(NONE)` patched to twice the preset's size and to `colors.window.border`, a
/// colour of the same theme ([`open_patched`]), neither of which the unpatched preset's
/// `list.header_label(NONE)` states, "Theme" and "Leaf" are drawn at the patched size in the
/// patched colour.
#[test]
fn the_tables_headers_take_the_patched_08_header_label() -> Result<(), String> {
    use native_theme::{ListRule, TextPatch, ThemePatch, WidgetState};
    for (page, kind, title) in [
        (Page::Data, "table header", "Theme"),
        (Page::ThemeMap, "theme map header", "Leaf"),
    ] {
        let mut plain = None;
        let (harness, r) = open_patched(page, egui::Theme::Light, "kde-breeze", |r| {
            plain = Some(r.list.header_label(WidgetState::NONE));
            let size = r.list.header_label(WidgetState::NONE).size_px;
            Some(
                ThemePatch::new().list(
                    ListRule::new().header_label(
                        TextPatch::new()
                            .size_px(2.0 * size)
                            .color(r.colors.window.border?),
                    ),
                ),
            )
        })?;
        let plain = plain.ok_or("the patch read no unpatched header label")?;
        let label = r.list.header_label(WidgetState::NONE);
        let colour = native_theme_egui::text_color_of(&label)
            .ok_or("the patch states no list.header_label(NONE).color")?;
        assert!(
            Some(colour) != native_theme_egui::text_color_of(&plain)
                && label.size_px != plain.size_px,
            "the patched header is the unpatched preset's, so the test could not tell them apart"
        );
        let cells: Vec<egui::Rect> = harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == kind)
            .map(|r| r.rect)
            .collect();
        assert_eq!(
            galley_font(&harness, title, &cells).size,
            label.size_px,
            "{kind}: not at the patched size"
        );
        let painted = flat_shapes(&harness)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Text(text)
                    if text.galley.job.text == title
                        && cells.iter().any(|r| {
                            r.contains(
                                egui::Rect::from_min_size(text.pos, text.galley.size()).center(),
                            )
                        }) =>
                {
                    text.galley.job.sections.first().map(|s| s.format.color)
                }
                _ => None,
            });
        assert_eq!(painted, Some(colour), "{kind}: not in the patched colour");
    }
    Ok(())
}

/// M9-107: the Text page's text-role labels are drawn at the weight they name, of the installed
/// 0.8.0 theme (`demo::role_text`): under windows-11, whose display weight is not its
/// body's, each role's label names the 0.8.0 weight and is drawn in the face registered at it,
/// at its role's size. The faces at the
/// roles' weights are held on every host ([`hold_weights`]), so a label drawn at the body's
/// weight fails here whatever faces the OS has.
#[test]
fn the_text_role_labels_are_drawn_at_their_weight() -> Result<(), String> {
    use native_theme_egui::TextRole;
    const ROLES: [(TextRole, &str); 4] = [
        (TextRole::Caption, "Caption"),
        (TextRole::SectionHeading, "Section heading"),
        (TextRole::DialogTitle, "Dialog title"),
        (TextRole::Display, "Display"),
    ];
    let mut harness = open_page_scaled(Page::Text, "windows-11", 1.0);
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?
        .clone();
    let weights: Vec<u16> = ROLES
        .iter()
        .map(|(role, _)| native_theme_egui::text_role_weight(&r, *role))
        .collect();
    hold_weights(&mut harness, &weights);
    let body = native_theme_egui::font_weight(&r).map_err(|e| e.to_string())?;
    assert_ne!(
        native_theme_egui::text_role_weight(&r, TextRole::Display),
        body,
        "windows-11's display weight is not the body's"
    );
    let labels: Vec<egui::Rect> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "text role label")
        .map(|r| r.rect)
        .collect();
    for (role, name) in ROLES {
        let weight = native_theme_egui::text_role_weight(&r, role);
        let text = format!("{name}, weight {weight}");
        let want = egui::FontId::new(
            native_theme_egui::text_role_font(&r, role).size,
            weighted(weight, body),
        );
        assert_eq!(galley_font(&harness, &text, &labels), want, "{text}");
    }
    Ok(())
}

/// The tables' header rows are `list_header_height` tall where the theme states one
/// (material-3, macos-monterey), and that height holds the line under them, else a row of the
/// header font ([`UNSTATED_PRESET`]), `list.header(NONE)`'s padding above and below its line
/// box, a side the theme leaves unstated the cells' margin, the line below it: so the Basic
/// table's titles' cells (`basic.table.header`, `table::Look::header_height`); in the Data and
/// Theme Map
/// tables, all of the installed 0.8.0 theme, the header and the line under it together are as
/// tall, the line below a header sized to its content ([`table_row`]). There the header and its
/// line push the first
/// body row down by exactly that height, the body's top the line's bottom rounded to whole
/// pixels as egui's scroll area lays its content: each text is centred on its cell's inner rect,
/// the cell less its margin and a body row's grid line, or starts at its top where egui's face
/// draws it taller (`pages/data.rs`, `centred_cells`; egui_extras-0.38.0 `src/table.rs`,
/// `TableBuilder`, "Sizes and coordinates"), so the distance between the header's centre and the
/// first row's is the two inner rects', on egui's layout grid ([`CENTRE_SLACK`]). At a text-scaling
/// factor of 1.5 a stated height grows to hold its label, as gpui's table rows grow
/// ([`rule`]), and an unstated Basic header is a row of the header font at its scaled size.
#[test]
fn the_tables_headers_take_the_themes_header_height() -> Result<(), String> {
    for (preset, factor) in [
        ("material-3", 1.0),
        (UNSTATED_PRESET, 1.0),
        ("material-3", 1.5),
        (UNSTATED_PRESET, 1.5),
        ("macos-monterey", 1.5),
    ] {
        let basic = open_page_scaled(Page::Basic, preset, factor);
        let rb = basic
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or("no 0.8.0 theme installed")?
            .clone();
        let stated = native_theme_egui::list_header_height(&rb);
        assert_eq!(
            stated.is_some(),
            preset != UNSTATED_PRESET,
            "{preset}: the preset's header height"
        );
        let none = native_theme::WidgetState::NONE;
        let header_label = rb.list.header_label(none);
        let [top, _, bottom, _] = native_theme_egui::padding_of(&rb.list.header(none));
        // an unstated side the margin's, as egui_extras lays a cell
        let margin = list_table(&basic)?.cell_margin;
        let padding =
            top.unwrap_or(f32::from(margin.top)) + bottom.unwrap_or(f32::from(margin.bottom));
        let size = native_theme_egui::list_header_font(&rb)
            .map_err(|e| e.to_string())?
            .size;
        let line = list_table(&basic)?.header_stroke.width;
        let want = match stated {
            Some(h) => rule(&rb, h, &header_label, padding + line),
            None => crate::demo::line_box(&rb, &header_label, size) + padding,
        };
        // the titles' cells; a stated height holds the line under them too, a padding does not
        // (`table::Look::header_height`)
        let placed = basic.state().registry.places()["basic.table.header"];
        let held = if stated.is_some() { line } else { 0.0 };
        assert!(
            (placed.height() + held - want).abs() <= 0.5,
            "{preset} at {factor}: the Basic table's header is {} tall and its line {held}, \
             want {want}",
            placed.height()
        );

        for (tab, page, header_kind, cell_kind) in [
            ("data", Page::Data, "table header", "table cell"),
            (
                "theme-map",
                Page::ThemeMap,
                "theme map header",
                "theme map cell",
            ),
        ] {
            use native_theme::WidgetState;
            let page = open_page_scaled(page, preset, factor);
            let r = page
                .state()
                .atlas
                .resolved(egui::Theme::Light)
                .ok_or("no 0.8.0 theme installed")?
                .clone();
            let l = &r.list;
            let stated = native_theme_egui::list_header_height(&r);
            assert_eq!(
                stated.is_some(),
                preset != UNSTATED_PRESET,
                "{preset}: the 0.8.0 preset's header height"
            );
            let item = l.item_label(WidgetState::NONE);
            let size = native_theme_egui::list_header_font(&r)
                .map_err(|e| format!("{preset}: {e}"))?
                .size;
            let header = table_row(&page, &r, true, size)?;
            let row = table_row(&page, &r, false, item.size_px)?;
            let records = page.state().registry.records();
            let centre = |kind: &str| {
                records
                    .iter()
                    .filter(|r| r.info.kind == kind)
                    .map(|r| r.rect.center().y)
                    .fold(f32::INFINITY, f32::min)
            };
            let header_centre = centre(header_kind);
            let pushed = centre(cell_kind) - header_centre;
            // each text on its inner rect's centre, the cell less the margin; the line under the
            // header between the two; the body's scroll area lays its content from the line's
            // bottom rounded to whole pixels (egui 0.37.0
            // `src/containers/scroll_area.rs:880-883`)
            let table = list_table(&page)?;
            let margin = table.cell_margin;
            let (top, bottom) = (f32::from(margin.top), f32::from(margin.bottom));
            let line = table.header_stroke.width;
            let inner = |outer: f32| outer - top - bottom;
            let px = page.ctx.pixels_per_point();
            let header_bottom = header_centre + 0.5 * inner(header - line) + bottom + line;
            let body_top = (header_bottom * px).round() / px;
            // the row less its grid line (`table::Look::row_height`); a label taller than that
            // room, as egui's face draws it, starts at its top (egui's centred layout)
            let label = records
                .iter()
                .find(|r| r.info.kind == cell_kind)
                .map(|r| r.rect.height())
                .ok_or_else(|| format!("{preset} {tab}: no cell recorded"))?;
            let room = inner(row - table.row_stroke.width);
            let want = body_top - header_centre + top + 0.5 * room.max(label);
            assert!(
                (pushed - want).abs() <= CENTRE_SLACK,
                "{preset} at {factor} {tab}: the first row's centre lies {pushed} below the \
                 header's, want {want} (a {header} header over a {row} row; the titles {:?}, \
                 the cells {:?}; margin {margin:?}, row padding {:?}, label {} {} {:?})",
                records
                    .iter()
                    .filter(|r| r.info.kind == header_kind)
                    .map(|r| r.rect)
                    .collect::<Vec<_>>(),
                records
                    .iter()
                    .filter(|r| r.info.kind == cell_kind)
                    .map(|r| r.rect)
                    .take(2)
                    .collect::<Vec<_>>(),
                native_theme_egui::padding_of(&l.row(table_query())),
                item.size_px,
                item.line_height,
                item.stated
            );
        }
    }
    Ok(())
}

/// The painted galley of `text` whose centre lies in one of `within`, where it is drawn.
fn galley_rect(harness: &Harness<'_, App>, text: &str, within: &[egui::Rect]) -> egui::Rect {
    let shapes = flat_shapes(harness);
    let found = shapes.iter().find_map(|shape| match shape {
        egui::Shape::Text(shape)
            if shape.galley.job.text == text
                && within.iter().any(|r| {
                    r.contains(egui::Rect::from_min_size(shape.pos, shape.galley.size()).center())
                }) =>
        {
            Some(shape.galley.rect.translate(shape.pos.to_vec2()))
        }
        _ => None,
    });
    found.unwrap_or_else(|| panic!("no {text:?} galley was painted"))
}

/// Every table centres its text in its row's height, as the gpui showcase's table centres each
/// cell's text in its row (`showcase-gpui/demo.rs`, `files_table`'s cells,
/// `.h_full().flex().items_center()`): under material-3, whose `list.header(NONE).min_size[1]`
/// is taller than the header's line, the galleys of the Basic table's "Name", the Data table's "Theme"
/// and the Theme Map's "Leaf" are each centred within half a pixel in their title's cell (its
/// record) less `list.header(NONE)`'s padding above and below, the margin's where unstated, as
/// `table::Look::title` lays a title by the header's own padding on all four sides; under
/// windows-11, whose `list.row(NONE).min_size[1]` is taller than a body line, so are the Data table's and
/// the Theme Map's first body texts in their row, which begins below the title's cell and the
/// line under it, [`table_row`] of the installed 0.8.0 theme tall, a text's centre its cell's
/// inner rect's, the row less the cells' margin.
#[test]
fn the_tables_centre_their_text_in_its_row() -> Result<(), String> {
    let mut wrong = Vec::new();
    let mut check = |what: String, galley: egui::Rect, row: egui::Rect| {
        if (galley.center().y - row.center().y).abs() > 0.5 {
            wrong.push(format!(
                "{what}: the text's centre is at {}, the row's at {} ({row:?})",
                galley.center().y,
                row.center().y
            ));
        }
    };

    // a title's room: its cell less `list.header(NONE)`'s padding above and below, the margin's
    // where unstated (`table::Look::title`)
    let titled = |r: &native_theme::ResolvedTheme, cell: egui::Rect, margin: egui::Margin| {
        let [top, _, bottom, _] = native_theme_egui::padding_of(&r.list.header(table_query()));
        egui::Rect::from_x_y_ranges(
            cell.x_range(),
            cell.top() + top.unwrap_or(f32::from(margin.top))
                ..=cell.bottom() - bottom.unwrap_or(f32::from(margin.bottom)),
        )
    };
    let basic = open_page_under(Page::Basic, egui::Theme::Light, "material-3");
    let places = basic.state().registry.places();
    let cell = places["basic.table.header.name"];
    let name = galley_rect(&basic, "Name", &[cell]);
    let rb = basic
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?
        .clone();
    check(
        "material-3 basic header".to_string(),
        name,
        titled(&rb, cell, list_table(&basic)?.cell_margin),
    );

    for (preset, body) in [("material-3", false), ("windows-11", true)] {
        for (tab, page, header_kind, cell_kind) in [
            ("data", Page::Data, "table header", "table cell"),
            (
                "theme-map",
                Page::ThemeMap,
                "theme map header",
                "theme map cell",
            ),
        ] {
            use native_theme::WidgetState;
            let page = open_page_under(page, egui::Theme::Light, preset);
            let r = page
                .state()
                .atlas
                .resolved(egui::Theme::Light)
                .ok_or("no 0.8.0 theme installed")?
                .clone();
            let item = r.list.item_label(WidgetState::NONE);
            let records = page.state().registry.records();
            let table = list_table(&page)?;
            // a cell's inner rect, the cell less its margin
            let inner = |outer: egui::Rect| outer - table.cell_margin;
            let rects = |kind: &str| -> Vec<egui::Rect> {
                records
                    .iter()
                    .filter(|r| r.info.kind == kind)
                    .map(|r| r.rect)
                    .collect()
            };
            let line = table.header_stroke.width;
            // a title's record is its whole cell, the header row's height
            let header = rects(header_kind)
                .first()
                .copied()
                .ok_or_else(|| format!("{preset} {tab}: no title recorded"))?;
            let title = if tab == "data" { "Theme" } else { "Leaf" };
            let galley = galley_rect(&page, title, &[header]);
            check(
                format!("{preset} {tab} header"),
                galley,
                titled(&r, header, table.cell_margin),
            );
            if body {
                let (manifest, json) = manifest_and_json(&page)?;
                let first = if tab == "data" {
                    "kde-breeze".to_string()
                } else {
                    let row = manifest.rows.first().ok_or("mapping.toml has no row")?;
                    let ([leaf, ..], _) = crate::info::row_cells(row, (&json, preset));
                    leaf
                };
                let row_height = table_row(&page, &r, false, item.size_px)?;
                let row = egui::Rect::from_x_y_ranges(
                    0.0..=crate::WINDOW_SIZE.x,
                    header.bottom() + line..=header.bottom() + line + row_height,
                );
                let galley = galley_rect(&page, &first, &rects(cell_kind));
                check(format!("{preset} {tab} first row"), galley, inner(row));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// How far a table row's measured height may lie from its expected one: the layout's float
/// error, far below a pixel, so a row grown by a wrapped line or the spacing between rows fails.
const ROW_SLACK: f32 = 0.01;

/// How far a centred cell's measured centre may lie from its expected one: egui rounds the
/// frame a centred widget is laid in to its layout grid (egui `src/layout.rs:635`, `round_ui`;
/// `emath::GUI_ROUNDING`), so a centre can move by up to half a grid step, and the distance
/// between two centres by one.
const CENTRE_SLACK: f32 = egui::emath::GUI_ROUNDING;

/// The Data table at text scales 1, 1.5 and the largest the Preferences offer
/// (`chrome::TEXT_SCALE_MAX`), and the Theme Map at 1, lie across the central panel on every
/// bundled preset: every header and body cell, its text cut short or whole, lies
/// wholly inside the panel's width (the page scrolls only vertically, `app.rs`,
/// `ScrollArea::vertical`), where a column as wide as its longest text pushed the Theme Map's
/// last ones past the panel's edge, out of view. So at a scale of 1 the Theme Map's view across
/// (`pages/theme_map.rs`) holds the whole table with no scrolling; at 1.5 and the largest,
/// [`the_tables_keep_their_columns_at_the_largest_text_scale`] holds every cell reachable. A cell's
/// whole rectangle is read (`Record::whole`), not the part the view's clip leaves, so a cell the
/// edge cuts partway fails too.
#[test]
fn the_data_and_theme_map_tables_lie_inside_the_central_panel() {
    let mut wrong = Vec::new();
    // The presets of the 0.8.0 model, which the Theme Map reads, installed as the picker
    // installs them.
    for key in native_theme::Preset::ALL.iter().map(|p| p.as_str()) {
        for (tab, kinds, factors) in [
            (
                "data",
                ["table header", "table cell"],
                &[1.0, 1.5, crate::chrome::TEXT_SCALE_MAX][..],
            ),
            ("theme-map", ["theme map header", "theme map cell"], &[1.0]),
        ] {
            for &factor in factors {
                let Ok(kind) = Page::from_key(tab) else {
                    wrong.push(format!("{tab}: no such page"));
                    continue;
                };
                let page = open_page_scaled(kind, key, factor);
                let records = page.state().registry.records();
                let panel = records
                    .iter()
                    .find(|r| r.info.kind == "Central panel")
                    .map(|r| r.rect)
                    .expect("the central panel records itself");
                let cells: Vec<egui::Rect> = records
                    .iter()
                    .filter(|r| kinds.contains(&r.info.kind))
                    .map(|r| r.whole)
                    .collect();
                assert!(!cells.is_empty(), "{key} {tab}: no cells");
                let outside: Vec<&egui::Rect> = cells
                    .iter()
                    .filter(|r| r.left() < panel.left() || r.right() > panel.right())
                    .collect();
                if let Some(first) = outside.first() {
                    wrong.push(format!(
                        "{key} at {factor} {tab}: {} cells outside the panel's x {} to {}, \
                         e.g. {first:?}",
                        outside.len(),
                        panel.left(),
                        panel.right()
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// At a text scale of 1.5 and at the largest the Preferences offer (`chrome::TEXT_SCALE_MAX`), on
/// every bundled preset, the Theme Map, shown with its longest leaf in view (its verdict's rows,
/// scrolled to it), keeps its Value and Sinks columns at least as wide as their headers' text
/// (each header drawn whole at some view across), and where it is wider than its view, the view
/// moves across, and every cell is wholly in view at one of the views it is moved through to its
/// right end, or, a cell wider than the view, spans it there. Cells are read by their whole
/// rectangles (`Record::whole`), not the parts the view's clip leaves, within half a pixel. The
/// Data table at these scales is held by
/// [`the_data_and_theme_map_tables_lie_inside_the_central_panel`]. One test per preset of the
/// 0.8.0 model, which the Theme Map reads.
mod the_tables_keep_their_columns_at_the_largest_text_scale {
    use super::*;
    per_preset!(the_tables_keep_their_columns_under);
}

fn the_tables_keep_their_columns_under(preset: native_theme::Preset) -> Result<(), String> {
    let manifest = Manifest::parse(MANIFEST).map_err(|e| format!("the manifest parses: {e}"))?;
    let longest = manifest
        .rows
        .iter()
        .max_by_key(|r| r.home.chars().count())
        .ok_or("the manifest has rows")?;
    let mut wrong = Vec::new();
    // The preset installed as the picker installs it.
    let runs = [1.5, crate::chrome::TEXT_SCALE_MAX].map(|factor| (preset.as_str(), factor));
    for (preset, factor) in runs {
        let key = preset;
        let mut map = open_page_scaled(Page::ThemeMap, preset, factor);
        map.state_mut().demo_state.theme_map_filter = Some(longest.verdict);
        map.run_steps(2);
        map.hover_at(centre_of(&map, "theme map"));
        let painted = |map: &Harness<'_, App>, text: &str| -> Vec<bool> {
            map.output()
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(s) if s.galley.text() == text => Some(s.galley.elided),
                    _ => None,
                })
                .collect()
        };
        for _ in 0..80 {
            if !painted(&map, &longest.home).is_empty() {
                break;
            }
            map.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -120.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            map.run_steps(2);
        }
        if painted(&map, &longest.home).is_empty() {
            wrong.push(format!(
                "{key} at {factor}: {} not scrolled into view",
                longest.home
            ));
            continue;
        }
        // Each cell of a row in the table's view, by its row's top and its column, whether it
        // is wholly in view across: its whole rectangle (`Record::whole`, not the part the
        // view's clip leaves) inside the view (the table's record as its clip leaves it), or,
        // a cell wider than the view, across all of it; each header, whether it is drawn whole;
        // and the first header's left edge, which moves as the view scrolls across. A row the
        // view clips away below is laid out but not shown (its clipped rectangle has no
        // height), and is left out: the view scrolls across here, not down. With no view
        // recorded no cell is in view, and the test fails.
        type Cells = std::collections::BTreeMap<(i64, usize), bool>;
        let table_left = |map: &Harness<'_, App>| {
            map.state()
                .registry
                .records()
                .iter()
                .find(|r| r.info.kind == "theme map header")
                .map(|r| r.whole.left())
        };
        let in_view = |map: &Harness<'_, App>| -> (Cells, Vec<Vec<bool>>) {
            let records = map.state().registry.records();
            let view = records
                .iter()
                .find(|r| r.info.kind == "theme map")
                .map_or(egui::Rect::NOTHING, |r| r.rect);
            let mut cells = Cells::new();
            let mut row = (i64::MIN, 0);
            for r in records
                .iter()
                .filter(|r| ["theme map header", "theme map cell"].contains(&r.info.kind))
            {
                // by its whole rectangle's centre: each cell is centred in its row
                // (`pages/data.rs`, `centred_cells`), whatever its height and its clip
                let top = (r.whole.center().y * 32.0).round() as i64;
                row = if top == row.0 {
                    (top, row.1 + 1)
                } else {
                    (top, 0)
                };
                if r.rect.height() > 0.0 {
                    // half a pixel: egui lays a column's edges out on its pixel grid
                    let slack = 0.5 / map.ctx.pixels_per_point();
                    let (left, right) = (r.whole.left(), r.whole.right());
                    let inside = left >= view.left() - slack && right <= view.right() + slack;
                    let across = r.whole.width() > view.width()
                        && left <= view.left() + slack
                        && right >= view.right() - slack;
                    cells.insert(row, view.width() > 0.0 && (inside || across));
                }
            }
            let titles = ["Value", "Sinks / upstream"]
                .into_iter()
                .map(|title| painted(map, title))
                .collect();
            (cells, titles)
        };
        // The scrolling down settled, in the harness's quarter-second steps, so the rows lie
        // where they lie at every view across (only the view across moves from here). Then the
        // view is moved across in steps of `STEP`, each read: a cell narrower than the view by
        // more than `STEP` is wholly in view at one of them at least, a column in the middle of
        // a table far wider than the view being wholly in view only between its two ends.
        const STEP: f32 = 40.0;
        map.run_steps(8);
        let (first, first_titles) = in_view(&map);
        let left_at_start = table_left(&map);
        let mut reached = first.clone();
        let mut titles = first_titles.clone();
        let mut left = left_at_start;
        let mut still = 0;
        for _ in 0..400 {
            map.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(-STEP, 0.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            map.run_steps(2);
            let (cells, shown) = in_view(&map);
            for (key, whole) in cells {
                *reached.entry(key).or_insert(false) |= whole;
            }
            for (seen, now) in titles.iter_mut().zip(shown) {
                if now == [false] {
                    *seen = now;
                }
            }
            // the right end: three steps with no move
            let now = table_left(&map);
            still = if now == left { still + 1 } else { 0 };
            if still == 3 {
                break;
            }
            left = now;
        }
        // a table wider than the view moved across
        let cut_at_start = first.values().any(|whole| !whole);
        if cut_at_start && !matches!((left_at_start, left), (Some(a), Some(b)) if b < a) {
            wrong.push(format!(
                "{} at {factor}: the Theme Map does not fit its view, yet the view across did \
                 not move: its first header's left edge {left_at_start:?}, then {left:?}",
                preset
            ));
        }
        for (ix, title) in ["Value", "Sinks / upstream"].into_iter().enumerate() {
            if titles.get(ix).is_none_or(|seen| seen != &[false]) {
                wrong.push(format!(
                    "{} at {factor}: the {title:?} header is never drawn whole across the table, \
                     at the start elided {:?}",
                    preset,
                    first_titles.get(ix)
                ));
            }
        }
        let unreached: Vec<&(i64, usize)> = reached
            .iter()
            .filter(|(_, whole)| !**whole)
            .map(|(key, _)| key)
            .collect();
        if first.is_empty() || !unreached.is_empty() {
            wrong.push(format!(
                "{} at {factor}: {} of {} Theme Map cells never wholly in view across the \
                 table, e.g. {:?}",
                preset,
                unreached.len(),
                reached.len(),
                unreached.first()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A Theme Map colour value too long for its Value column is cut short on its one line, beside
/// its swatch, and shows its whole text on hover, as the column's other texts are: at the
/// largest text scale under the test preset, scrolled to the longest leaf of a colour (the Leaf
/// column as wide as the room the other columns leave at their headers' widths, the longest
/// homes cut short), the Value column is about its header's width, narrower than a colour's
/// swatch and hex. Every colour value's galley in view is one row, and one cut short is hovered.
#[test]
fn a_narrow_colour_cell_is_cut_short_and_whole_on_hover() {
    let mut map = open_page_scaled(Page::ThemeMap, TEST_PRESET, crate::chrome::TEXT_SCALE_MAX);
    let (manifest, json) = manifest_and_json(&map).expect("the manifest parses");
    let longest = manifest
        .rows
        .iter()
        .filter(|r| {
            let ([_, value, ..], _) = crate::info::row_cells(r, (&json, TEST_PRESET));
            value.starts_with('#')
        })
        .max_by_key(|r| r.home.chars().count())
        .expect("the manifest has a colour's row");
    map.state_mut().demo_state.theme_map_filter = Some(longest.verdict);
    map.run_steps(2);
    // Down to the longest leaf, as `the_tables_keep_their_columns_at_the_largest_text_scale`
    // scrolls to it.
    map.hover_at(centre_of(&map, "theme map"));
    let leaf_shown = |map: &Harness<'_, App>| {
        map.output()
            .shapes
            .iter()
            .any(|c| matches!(&c.shape, egui::Shape::Text(s) if s.galley.text() == longest.home))
    };
    for _ in 0..80 {
        if leaf_shown(&map) {
            break;
        }
        map.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -120.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        map.run_steps(2);
    }
    map.run_steps(8);
    // The scrolling leaves the pointer on whatever cell stopped under it, whose tooltip may
    // already be open: the pointer gone and the tooltip closed, the hover below opens its own.
    map.remove_cursor();
    map.run_steps(8);
    assert!(
        leaf_shown(&map),
        "{} is not scrolled into view",
        longest.home
    );
    // The colour values' galleys painted in a body cell in view: a colour's value is its hex
    // (`Rgba`'s `Display`).
    let cells: Vec<egui::Rect> = map
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "theme map cell" && r.rect.height() > 0.0)
        .map(|r| r.rect)
        .collect();
    let shown: Vec<(egui::Pos2, std::sync::Arc<egui::Galley>)> = map
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(s)
                if s.galley.text().starts_with('#')
                    && cells
                        .iter()
                        .any(|c| c.contains(s.pos + egui::vec2(0.0, 1.0))) =>
            {
                Some((s.pos, s.galley.clone()))
            }
            _ => None,
        })
        .collect();
    assert!(!shown.is_empty(), "no colour value is painted in view");
    for (_, galley) in &shown {
        assert_eq!(
            galley.rows.len(),
            1,
            "the colour value {:?} is laid out on {} rows in a one-line cell",
            galley.text(),
            galley.rows.len()
        );
    }
    let Some((pos, galley)) = shown.iter().find(|(_, g)| g.elided) else {
        panic!(
            "no colour value is cut short in the Value column: {:?}",
            shown.iter().map(|(_, g)| g.text()).collect::<Vec<_>>()
        );
    };
    // The cell's own label carries the whole text too (its `WidgetInfo`): the tooltip is a
    // second node with it.
    let whole = galley.text().to_string();
    let before = map.query_all_by_label(&whole).count();
    hover_and_settle(&mut map, *pos + galley.rect.center().to_vec2());
    map.run_steps(4);
    assert!(
        map.query_all_by_label(&whole).count() > before,
        "hovering the cut colour value shows no text reading {whole:?}"
    );
}

/// The query of a table's part at rest (`ListVariant::Table`), as the showcase's tables ask it.
fn table_query() -> native_theme::ListQuery {
    use native_theme::{ListKind, ListQuery, ListVariant, WidgetState};
    ListQuery::new(WidgetState::NONE).variant(ListKind {
        variant: ListVariant::Table,
        alternate: false,
    })
}

/// The height of a body row with its grid line, or `header`, the header with the line under
/// it, of the tables (`table::Look::row_height`, `header_height`, 0.8.3 E7's "Heights"), of the
/// installed 0.8.0 theme `r` in `harness`, a table's ([`table_query`]): the stated height,
/// `list.row(NONE).min_size[1]` (the header's `list.header(NONE).min_size[1]`), as [`rule`]
/// grows it with the part's padding above and below and its line; where the theme states none,
/// the line box of the label (`list.item_label(NONE)`, `list.header_label(NONE)`) drawn at
/// `drawn`, that padding and the line; at least the cells' margin and the line; on egui's
/// layout grid. A
/// side of the padding the theme leaves unstated is the List scope's cell margin's
/// ([`list_table`]). A line box is the style's stated `line_height`, else its size times
/// `typography.line_height_multiplier`.
fn table_row(
    harness: &Harness<'_, App>,
    r: &native_theme::ResolvedTheme,
    header: bool,
    drawn: f32,
) -> Result<f32, String> {
    let table = list_table(harness)?;
    let (margin_top, margin_bottom) = (
        f32::from(table.cell_margin.top),
        f32::from(table.cell_margin.bottom),
    );
    let q = table_query();
    let l = &r.list;
    let [_, stated_row] = l.row(q).min_size;
    let (part, style, stated) = if header {
        let part = l.header(q);
        let stated = part.min_size[1];
        (part, l.header_label(q), stated)
    } else {
        (l.row(q), l.item_label(q), stated_row)
    };
    let [top, _, bottom, _] = native_theme_egui::padding_of(&part);
    let padding = top.unwrap_or(margin_top) + bottom.unwrap_or(margin_bottom);
    let line_box = if style.stated.contains(native_theme::TextStated::LINE_HEIGHT) {
        style.line_height
    } else {
        drawn * r.typography.line_height_multiplier
    };
    // the header's line, and a body row's grid line, which its stated height holds (kde-more.md
    // K152) and egui_extras lays in a gap of its own below it (`TableStyle::row_stroke`)
    let line = if header {
        table.header_stroke.width
    } else {
        table.row_stroke.width
    };
    // a stated height holds the line, a padding does not (`table::Look::header_height`)
    let height = match stated {
        Some(h) => rule(r, h, &style, padding + line),
        None => line_box + padding + line,
    };
    // at least the cells' margin and the line, an inner height of 0
    // (`table::Look::header_overrun`)
    Ok(egui::emath::GuiRounding::round_ui(
        height.max(margin_top + margin_bottom + line),
    ))
}

/// The style of the tables in the installed theme's List scope, in light ([`scope_style`]).
fn list_table(harness: &Harness<'_, App>) -> Result<egui::style::TableStyle, String> {
    scope_style(harness, native_theme_egui::Role::List).map(|style| style.visuals.table)
}

/// docs/todo.md's G1/G2 item for M9c ("the egui showcase's body rows grow past
/// `list.row_height`"): the Data and Theme Map tables' body rows are each exactly a row tall,
/// [`table_row`] of the installed 0.8.0 theme, one after another with no spacing between
/// them, at text scales 1 and 1.5, where the theme states `list.row(NONE).min_size[1]`
/// (windows-11, macos-monterey) and where it states none ([`TEST_PRESET`], and adwaita and
/// kde-breeze, whose line box is not a whole number of points): every cell is one line in its
/// line box, in a clipped column, where a cell not clipped grows its row to its text's galley,
/// a whole number of pixels tall (egui_extras-0.38.0 `src/layout.rs`, `StripLayout::add`).
#[test]
fn the_data_and_theme_map_rows_are_the_themes_row_height() -> Result<(), String> {
    let mut wrong = Vec::new();
    let mut covered = std::collections::BTreeSet::new();
    for (preset, factor) in [
        ("windows-11", 1.0),
        ("macos-monterey", 1.0),
        ("adwaita", 1.0),
        ("kde-breeze", 1.0),
        (TEST_PRESET, 1.0),
        ("windows-11", 1.5),
        ("macos-monterey", 1.5),
        ("adwaita", 1.5),
        ("kde-breeze", 1.5),
        (TEST_PRESET, 1.5),
    ] {
        for (tab, page, kind) in [
            ("data", Page::Data, "table cell"),
            ("theme-map", Page::ThemeMap, "theme map cell"),
        ] {
            let page = open_page_scaled(page, preset, factor);
            let r = page
                .state()
                .atlas
                .resolved(egui::Theme::Light)
                .ok_or("no 0.8.0 theme installed")?
                .clone();
            assert_eq!(r.context.text_scale, factor, "{preset}: the text scale");
            let item = r.list.item_label(native_theme::WidgetState::NONE);
            let [_, stated] = r.list.row(table_query()).min_size;
            covered.insert(stated.is_some());
            let want = table_row(&page, &r, false, item.size_px)?;
            let cells: Vec<egui::Rect> = page
                .state()
                .registry
                .records()
                .iter()
                .filter(|r| r.info.kind == kind)
                .map(|r| r.rect)
                .collect();
            // Each row's cells by their whole rectangle's centre: every cell is centred in its
            // row, whatever its height (`pages/data.rs`, `centred_cells`), and a row the view
            // cuts at its bottom keeps its whole cells' centres (`Record::whole`).
            let whole: Vec<egui::Rect> = page
                .state()
                .registry
                .records()
                .iter()
                .filter(|r| r.info.kind == kind)
                .map(|r| r.whole)
                .collect();
            let mut centres: Vec<f32> = whole.iter().map(|r| r.center().y).collect();
            centres.sort_by(f32::total_cmp);
            centres.dedup_by(|a, b| (*a - *b).abs() <= CENTRE_SLACK);
            assert!(
                centres.len() >= 4,
                "{preset} at {factor} {tab}: rows {centres:?}"
            );
            let pitches: Vec<f32> = centres.windows(2).map(|pair| pair[1] - pair[0]).collect();
            if pitches
                .iter()
                .any(|pitch| (pitch - want).abs() > CENTRE_SLACK)
            {
                wrong.push(format!(
                    "{preset} at {factor} {tab}: rows {pitches:?} tall, want {want}"
                ));
            }
            let tallest = cells.iter().map(egui::Rect::height).fold(0.0, f32::max);
            if tallest > want + ROW_SLACK {
                wrong.push(format!(
                    "{preset} at {factor} {tab}: a cell {tallest} tall in a {want} row"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(
        covered.len(),
        2,
        "the presets do not cover a stated and an unstated row height"
    );
    Ok(())
}

/// A Theme Map cell too long for its column is cut short with egui's ellipsis and shows its
/// whole text under the pointer, as egui's truncated `Label` does
/// (`egui/src/widgets/label.rs:285-294`, `show_tooltip_when_elided`, on by default): under
/// windows-11 the last column's longest sinks are cut, and hovering one paints its text whole
/// in the tooltip, beside the cut one in the cell.
#[test]
fn a_theme_map_cell_cut_short_shows_its_whole_text_on_hover() {
    let mut page = open_page_under(Page::ThemeMap, egui::Theme::Light, "windows-11");
    let cells: Vec<egui::Rect> = page
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "theme map cell")
        .map(|r| r.rect)
        .collect();
    let in_a_cell = |pos: egui::Pos2| cells.iter().any(|r| r.contains(pos));
    // A cell whose text no other cell in view paints: the rows of one 0.7.2 leaf's homes share
    // their sinks' text.
    let shapes = &page.output().shapes;
    let painted_once = |wanted: &str| {
        shapes
            .iter()
            .filter(|c| matches!(&c.shape, egui::Shape::Text(t) if t.galley.text() == wanted))
            .count()
            == 1
    };
    let cut = shapes.iter().find_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text)
            if text.galley.elided && in_a_cell(text.pos) && painted_once(text.galley.text()) =>
        {
            Some((
                text.galley.text().to_string(),
                text.galley.rect.translate(text.pos.to_vec2()),
            ))
        }
        _ => None,
    });
    let Some((text, rect)) = cut else {
        panic!("no Theme Map cell is cut short");
    };
    let delay = page.ctx.global_style().interaction.tooltip_delay;
    page.hover_at(rect.center());
    // the pointer rests past the tooltip delay, in the harness's quarter-second steps
    // (`egui_kittest/src/builder.rs:40`)
    page.run_steps(3 + (delay / 0.25).ceil() as usize);
    let painted: Vec<bool> = page
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => Some(shape.galley.elided),
            _ => None,
        })
        .collect();
    assert_eq!(
        painted,
        vec![true, false],
        "{text:?}: the cut cell and its whole text in the tooltip"
    );
}

/// 0.8.3 (S §3.1, the text line; K150): under kde-breeze the Basic list's rows are the item
/// label's stated line, 18, and the row's padding, 3 above and 3 below: each of the three rows
/// the list shows 24 high, each 24 below the one before, as Breeze lays a framed list's rows at
/// 0, 24, 48, 72 and 96.
#[test]
fn the_basic_list_rows_are_the_stated_text_line_and_padding() {
    let harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    let places = harness.state().registry.places();
    let rows: Vec<egui::Rect> = (1..=3)
        .filter_map(|n| places.get(&format!("basic.list.row_{n}")).copied())
        .collect();
    assert_eq!(rows.len(), 3, "three rows placed: {places:?}");
    for (k, row) in rows.iter().enumerate() {
        assert_eq!(row.height(), 24.0, "row {k}: {row:?}");
        assert_eq!(
            row.top() - rows[0].top(),
            24.0 * k as f32,
            "row {k}: {row:?}"
        );
    }
}

/// M9x CI item I2 (M9-170): each Basic list row's label is placed for the layout dump as the
/// text it paints, centred down its row, as the iced and gpui showcases place theirs: under
/// windows-11 (rows `list.row(NONE).min_size[1]` 40, no vertical padding), `basic.list.row_N.text` is where
/// the row's "Item N" galley is painted, as tall as its line, narrower than its row and centred
/// in it to half a point.
#[test]
fn the_basic_list_labels_are_placed_as_painted_centred_down_their_rows() {
    let harness = open_page_under(Page::Basic, egui::Theme::Light, "windows-11");
    let places = harness.state().registry.places();
    let shapes = &harness.output().shapes;
    for n in 1..=3 {
        let row_id = format!("basic.list.row_{n}");
        let (Some(row), Some(label)) = (places.get(&row_id), places.get(&format!("{row_id}.text")))
        else {
            panic!("{row_id} or its label is not placed: {places:?}");
        };
        let text = format!("Item {n}");
        let painted = shapes.iter().find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(t) if t.galley.text() == text && row.contains(t.pos) => Some(t.pos),
            _ => None,
        });
        assert_eq!(
            painted,
            Some(label.min),
            "{row_id}: its galley is painted at its label"
        );
        assert!(
            label.width() < row.width(),
            "{row_id}: the label {label:?} is its text's"
        );
        assert!(
            (label.center().y - row.center().y).abs() <= 0.5,
            "{row_id}: the label {label:?} is off the centre of the row {row:?}"
        );
    }
}

/// The Basic page's tabs under kde-breeze are as high as Breeze's at each text scale: the larger
/// of the font's height and 8, and 30 (kde-more.md K182: 30 at 12 pt, 32 at 13.5 pt), the
/// selected one too, every tab keeping the room of the selected tab's line (S §2).
#[test]
fn the_basic_tabs_are_as_high_as_breezes_at_each_text_scale() -> Result<(), String> {
    for (factor, want) in [(1.0, 30.0), (1.2, 30.0), (1.35, 32.0), (1.4, 34.0)] {
        let harness = open_page_scaled(Page::Basic, "kde-breeze", factor);
        for tab in ["basic.tabs.one", "basic.tabs.two"] {
            let height = element_rect(&harness, tab)?.height();
            assert!(
                (height - want).abs() < 0.01,
                "{tab} at {factor}: {height}, Breeze's {want}"
            );
        }
    }
    Ok(())
}

/// The Basic page's tab labels under kde-breeze stand on Qt's baseline row at each text scale:
/// `tab.label(NONE).centre_baseline` below the tab's middle, floor(D × (y + H / 2 +
/// `centre_baseline`) + ½), y the tab's top as its frame is painted (kde-more.md K259), as `native_theme_egui_widgets::tab::label_on_row`
/// lays them, not on the row egui's centred text line gives.
#[test]
fn the_basic_tab_labels_stand_on_qts_baseline_row() -> Result<(), String> {
    use native_theme::WidgetState as S;
    let mut wrong = Vec::new();
    for factor in [0.7_f32, 0.9, 1.0, 1.05, 1.1, 1.35, 1.4] {
        let harness = open_page_scaled(Page::Basic, "kde-breeze", factor);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or("no 0.8.0 theme installed")?
            .clone();
        let below = (r.tab.label(S::NONE).centre_baseline).ok_or("no baseline offset")?;
        let ppp = harness.ctx.pixels_per_point();
        let shapes = flat_shapes(&harness);
        for tab in ["basic.tabs.one", "basic.tabs.two"] {
            let rect = element_rect(&harness, tab)?;
            let text = shapes
                .iter()
                .find_map(|s| match s {
                    egui::Shape::Text(t)
                        if rect.contains_rect(t.galley.rect.translate(t.pos.to_vec2())) =>
                    {
                        Some(t.clone())
                    }
                    _ => None,
                })
                .ok_or_else(|| format!("{tab} at {factor}: no label painted in {rect:?}"))?;
            let row = text.galley.rows.first().ok_or("no row")?;
            let glyph = row.glyphs.first().ok_or("no glyph")?;
            let baseline = (text.pos.y * ppp).round() + (row.pos.y + glyph.pos.y) * ppp;
            // from the top the tab's frame is painted at, the nearest whole pixel
            let top = (rect.top() * ppp).round() / ppp;
            let want = (ppp * (top + 0.5 * rect.height() + below) + 0.5).floor();
            if (baseline - want).abs() > 0.01 {
                wrong.push(format!("{tab} at {factor}: on row {baseline}, not {want}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The Basic page's text area under kde-breeze at 10.5, 11 and 13.5 pt (the text scales of the
/// showcase's 10 pt body) has its lines `text_area.text(NONE).line_height` apart, the text line
/// Qt lays a `QPlainTextEdit`'s blocks at (kde-more.md K174), as
/// `native_theme_egui::text_area_line` lays them, not the line box of
/// `typography.line_height_multiplier`; and its text's place, `basic.text_area.field.text`, is
/// its three lines high.
#[test]
fn the_basic_text_area_is_laid_at_its_own_line() -> Result<(), String> {
    use native_theme::WidgetState as S;
    let mut wrong = Vec::new();
    for points in [10.5_f32, 11.0, 13.5] {
        let harness = open_page_scaled(Page::Basic, "kde-breeze", points / 10.0);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or("no 0.8.0 theme installed")?
            .clone();
        let line = r.text_area.text(S::NONE);
        assert!(
            line.stated.contains(native_theme::TextStated::LINE_HEIGHT),
            "{points} pt: kde-breeze states the text area's line"
        );
        let want = line.line_height;
        let galley = flat_shapes(&harness)
            .into_iter()
            .find_map(|s| match s {
                egui::Shape::Text(t) if t.galley.text() == crate::pages::basic::AREA_TEXT => {
                    Some(t.galley)
                }
                _ => None,
            })
            .ok_or_else(|| format!("{points} pt: no text area text painted"))?;
        let ys: Vec<f32> = galley.rows.iter().map(|row| row.pos.y).collect();
        let apart: Vec<f32> = ys.windows(2).map(|w| w[1] - w[0]).collect();
        if apart.len() != 2 || apart.iter().any(|d| *d != want) {
            wrong.push(format!("{points} pt: rows {apart:?} apart, want {want}"));
        }
        let place = place_of(&harness, "basic.text_area.field.text");
        if place.height() != 3.0 * want {
            wrong.push(format!(
                "{points} pt: the text placed {} high, want {}",
                place.height(),
                3.0 * want
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The Basic page's single-line fields under kde-breeze at the sizes K253 measured, 7 to 14 pt
/// (text scales of the showcase's 10 pt body; 10.5, 11 and 13.5 pt among them), lay their text,
/// the hint's too, at the line the `Role::Input` scope sets for a field
/// (`style::roles::field_line`; kde-more.md K253): `input.text(NONE).line_height`, or the
/// font's own row where that is taller, as the scope's spacing is at least none (at 13.5 pt
/// the row is 25 where the line is 24); not the line box of `typography.line_height_multiplier`
/// (`line_box_rows`, gone), which was 12 at 7 pt and 16 at 9 pt where the field's line is 13 and
/// 17. Each text's place, `basic.text_inputs.<field>.text`, is that line high.
#[test]
fn the_basic_fields_are_laid_at_the_fields_line() -> Result<(), String> {
    use native_theme::WidgetState as S;
    let fields = [
        ("placeholder", "Placeholder"),
        ("filled", "Text"),
        ("disabled", "Disabled"),
        ("focused", "Focused"),
    ];
    let mut wrong = Vec::new();
    for points in [7.0_f32, 8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 13.5, 14.0] {
        let harness = open_page_scaled(Page::Basic, "kde-breeze", points / 10.0);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or("no 0.8.0 theme installed")?
            .clone();
        let line = r.input.text(S::NONE);
        assert!(
            line.stated.contains(native_theme::TextStated::LINE_HEIGHT),
            "{points} pt: kde-breeze states a field's line"
        );
        let shapes = flat_shapes(&harness);
        for (field, shown) in fields {
            let id = format!("basic.text_inputs.{field}");
            let at = element_rect(&harness, &id)?;
            let galley = shapes
                .iter()
                .find_map(|s| match s {
                    egui::Shape::Text(t)
                        if t.galley.text() == shown
                            && at.contains(t.pos + egui::vec2(1.0, 1.0)) =>
                    {
                        Some(t.galley.clone())
                    }
                    _ => None,
                })
                .ok_or_else(|| format!("{points} pt: no {field} text painted"))?;
            let font = (galley.job.sections.first())
                .map(|section| section.format.font_id.clone())
                .ok_or_else(|| format!("{points} pt: {field}'s text has no font"))?;
            // the row epaint lays the text in without a line of its own
            let row = harness.ctx.fonts_mut(|f| {
                let plain = f.layout_no_wrap(shown.to_owned(), font, egui::Color32::BLACK);
                plain.size().y
            });
            let want = line.line_height.max(row);
            let high = galley.size().y;
            if high != want {
                wrong.push(format!("{points} pt: {field}'s line {high}, want {want}"));
            }
            let place = place_of(&harness, &format!("{id}.text"));
            if place.height() != want {
                wrong.push(format!(
                    "{points} pt: {field}'s text placed {} high, want {want}",
                    place.height()
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// Every element of `docs/showcase-elements.toml` the showcase places, and every instance it
/// records, on every page under every bundled preset in both schemes, has a size of no less than
/// zero: a negative height or width is no element's. An instance wholly outside its clip, a row
/// scrolled out of view, was recorded inside out (`demo::visible_part`): 2032 instances in light
/// alone, page tabs past the bar's end, rows of scroll areas below their view (the review saw
/// material-3's `basic.tabs.one` -26 high).
#[test]
fn every_element_of_every_preset_has_a_size_of_no_less_than_zero() {
    let mut faults = Vec::new();
    for preset in native_theme::Preset::ALL.iter().map(|p| p.as_str()) {
        for (page, scheme) in Page::ALL
            .into_iter()
            .flat_map(|page| [egui::Theme::Light, egui::Theme::Dark].map(|s| (page, s)))
        {
            let harness = open_page_under(page, scheme, preset);
            let registry = &harness.state().registry;
            let placed = registry
                .places()
                .iter()
                .map(|(id, rect)| (id.clone(), *rect));
            let recorded = registry.records().iter().map(|record| {
                let id = record.info.element.clone();
                (
                    id.unwrap_or_else(|| record.info.kind.to_string()),
                    record.rect,
                )
            });
            for (id, rect) in placed.chain(recorded) {
                let size = rect.size();
                if !(size.x >= 0.0 && size.y >= 0.0) {
                    faults.push(format!("{preset} {scheme:?} {page:?}: {id} is {size:?}"));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// The side panel's Widget Info hint is wrapped at the panel's width, as gpui's panel wraps it,
/// not cut at its edge: the whole text is laid out no wider than the pickers above it, which
/// are as wide as the panel.
#[test]
fn the_widget_info_hint_wraps_in_the_panel() -> Result<(), String> {
    let harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    let panel = element_rect(&harness, "chrome.side_panel.settings.theme")?;
    let hint = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.job.text == crate::info::INFO_HINT => {
                Some((text.pos, text.galley.clone(), clipped.clip_rect))
            }
            _ => None,
        })
        .ok_or("no hint painted")?;
    let (pos, galley, clip) = hint;
    let laid = egui::Rect::from_min_size(pos, galley.size());
    assert!(
        laid.right() <= panel.right() + 0.5,
        "the hint {laid:?} runs past the panel {panel:?}"
    );
    assert!(
        clip.contains_rect(laid),
        "the hint {laid:?} is cut by {clip:?}"
    );
    Ok(())
}

/// Breeze joins its unselected tabs into one bar, round only at its outer ends (compare-egui-2's
/// report, row 8): under kde-breeze the Basic page's last tab, unselected, keeps its upper right
/// corner and squares the one it meets the first tab with, and the page tabs' second, between two
/// others, is square, in both schemes.
#[test]
fn unselected_tabs_are_round_only_at_the_bars_ends() -> Result<(), String> {
    use native_theme::WidgetState;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let harness = open_page_under(Page::Basic, theme, "kde-breeze");
        let r = harness
            .state()
            .atlas
            .resolved(theme)
            .cloned()
            .ok_or("kde-breeze's 0.8.0 theme is installed")?;
        let rest = r.tab.tab(WidgetState::NONE);
        let fill = native_theme_egui::fill_of(&rest, "tab.tab(NONE).fill")
            .map_err(|e| format!("{e:?}"))?
            .ok_or("no stated fill")?;
        let corners_at = |element: &str| -> Result<Vec<egui::CornerRadius>, String> {
            let place = element_rect(&harness, element)?;
            Ok(harness
                .output()
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(rect) if rect.fill == fill && near_rect(rect.rect, place) => {
                        Some(rect.corner_radius)
                    }
                    _ => None,
                })
                .collect())
        };
        let last = corners_at("basic.tabs.two")?;
        let middle = corners_at("chrome.page_tabs.buttons")?;
        let [last] = last.as_slice() else {
            return Err(format!("{theme:?}: the last tab's fills {last:?}"));
        };
        assert!(last.ne > 0, "{theme:?}: the bar's end is round: {last:?}");
        assert_eq!(
            (last.nw, last.sw, last.se),
            (0, 0, 0),
            "{theme:?}: {last:?}"
        );
        assert_eq!(middle, [egui::CornerRadius::ZERO], "{theme:?}");
    }
    Ok(())
}

/// The Basic page's selected tab is rounded on its two top corners by the radius kde-breeze
/// states for `tab.tab(SELECTED)`, in both schemes: the one filled rectangle at its place in the
/// selected tab's fill; and its line along the top keeps to those corners: the tab's own
/// rounded shape in the line's colour, clipped to the line's band, not a band whose own corners
/// epaint would clamp to half its thickness, square over the tab's corners.
#[test]
fn the_basic_selected_tab_takes_its_stated_corners() -> Result<(), String> {
    use native_theme::WidgetState;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let harness = open_page_under(Page::Basic, theme, "kde-breeze");
        let r = harness
            .state()
            .atlas
            .resolved(theme)
            .cloned()
            .ok_or("kde-breeze's 0.8.0 theme is installed")?;
        let selected = r.tab.tab(WidgetState::SELECTED);
        // the upper corners: Breeze's lower ones are square (K249)
        let radius = match selected.corners.radius {
            native_theme::CornerRadius::PerCorner {
                top_left,
                top_right,
                ..
            } if top_left == top_right => Some(top_left),
            _ => native_theme_egui::radius_of(&selected),
        }
        .ok_or("no stated corners")?;
        let fill = native_theme_egui::fill_of(&selected, "tab.tab(SELECTED).fill")
            .map_err(|e| format!("{e:?}"))?
            .ok_or("no stated fill")?;
        let top = native_theme_egui::convert::to_corner_radius(egui::CornerRadius::ZERO, radius);
        let place = element_rect(&harness, "basic.tabs.one")?;
        let found: Vec<egui::CornerRadius> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == fill && near_rect(rect.rect, place) => {
                    Some(rect.corner_radius)
                }
                _ => None,
            })
            .collect();
        let rounded = egui::CornerRadius {
            sw: 0,
            se: 0,
            ..top
        };
        assert_eq!(found, [rounded], "{theme:?}");
        let line =
            crate::demo::indicator_line(&r, true).ok_or("kde-breeze states the tab's line")?;
        if !line.top {
            return Err("kde-breeze's line is not on top: the test proves nothing".into());
        }
        let band: Vec<(egui::Rect, egui::CornerRadius, egui::Rect)> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect)
                    if rect.fill == line.colour && rect.rect.intersects(place) =>
                {
                    Some((rect.rect, rect.corner_radius, clipped.clip_rect))
                }
                _ => None,
            })
            .collect();
        let [(rect, corners, clip)] = band.as_slice() else {
            return Err(format!("{theme:?}: the line's shapes {band:?}"));
        };
        assert!(near_rect(*rect, place), "{theme:?}: {rect:?} at {place:?}");
        assert_eq!(*corners, rounded, "{theme:?}");
        assert!(
            near(clip.top(), place.top()) || clip.top() < place.top(),
            "{theme:?}: {clip:?}"
        );
        assert!(
            near(clip.bottom(), place.top() + line.width),
            "{theme:?}: {clip:?}"
        );
    }
    Ok(())
}

/// The Basic page's selected tab under kde-breeze is open to its page (kde-more.md K249): its
/// outline, in `tab.tab(SELECTED)`'s line colour, is drawn on the top and the two sides and
/// stops at the tab's bottom, where egui's `Button` would close it; the tab's own frame has no
/// line, so the tab keeps its size.
#[test]
fn the_basic_selected_tab_is_open_to_its_page() -> Result<(), String> {
    use native_theme::WidgetState;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let harness = open_page_under(Page::Basic, theme, "kde-breeze");
        let r = harness
            .state()
            .atlas
            .resolved(theme)
            .cloned()
            .ok_or("kde-breeze's 0.8.0 theme is installed")?;
        let selected = r.tab.tab(WidgetState::SELECTED);
        let native_theme::Stroke::Complex(sides) = &selected.stroke else {
            return Err(
                "kde-breeze's selected tab states one stroke: the test proves nothing".into(),
            );
        };
        let native_theme::Paint::Solid(colour) = sides.top.paint else {
            return Err(format!(
                "{theme:?}: the top line's paint {:?}",
                sides.top.paint
            ));
        };
        let colour = native_theme_egui::to_color32(colour);
        let place = element_rect(&harness, "basic.tabs.one")?;
        let lines: Vec<(egui::Rect, egui::Rect)> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect)
                    if rect.stroke.color == colour
                        && rect.stroke.width > 0.0
                        && rect.rect.intersects(place) =>
                {
                    Some((rect.rect, clipped.clip_rect))
                }
                _ => None,
            })
            .collect();
        let [(rect, clip)] = lines.as_slice() else {
            return Err(format!(
                "{theme:?}: the outline's shapes {lines:?} at {place:?}"
            ));
        };
        assert!(
            near(rect.top(), place.top()),
            "{theme:?}: {rect:?} at {place:?}"
        );
        assert!(
            near(rect.left(), place.left()) && near(rect.right(), place.right()),
            "{theme:?}: {rect:?} at {place:?}"
        );
        assert!(
            clip.bottom() <= place.bottom() + 0.01 && rect.bottom() > place.bottom(),
            "{theme:?}: the bottom line is drawn: {rect:?} clipped to {clip:?} at {place:?}"
        );
    }
    Ok(())
}

/// M9-110: the Basic list's and table's fills keep inside their frame's rounded corners, on the
/// 0.8.0 model; a highlight that states its corners (kde-breeze's list, issue #4's L4, and its
/// table, square) is the row inset by its margin, rounded by them, whatever it meets. The
/// frame (`pages/basic.rs`, `list_frame`) is rounded by `list.container(NONE).corners` and has
/// no margin, so its content lies inside its stroke, where the frame's inner radius is the
/// radius less the width. Under adwaita, kde-breeze and macos-tahoe set
/// directly, whose list frames are rounded: the table's header fill is rounded by the inner
/// radius at the top and square at the bottom, the selected last row at the bottom and square
/// at the top; the list's selected row at the corners where it meets the frame, the first row
/// at the top, the last row shown at the bottom (the disabled row, never selected: its hover's
/// highlight), and square in between. On the right only where
/// the bar floats over the rows (adwaita, macos-tahoe), so a row is the list's width:
/// kde-breeze's bar takes its groove beside them. macos-tahoe's 0.5 pt line puts the frame's
/// inside on a half point, and the list's scroll area lays its rows out on whole pixels
/// (`egui/src/containers/scroll_area.rs:797-803`), half a point off it: a row there still meets
/// the frame. Under kde-breeze, which states the header's section fills, a section with the
/// pointer on it, and pressed, is filled rounded by the inner radius where it meets the frame:
/// the first section's top-left corner, the last's top-right, square elsewhere. Each fill is the
/// `Shape::Rect` at its element's place in its colour.
#[test]
fn the_basic_list_and_table_fills_keep_inside_the_frames_corners() -> Result<(), String> {
    use crate::demo::{drawn_fill, drawn_state_fill};
    use crate::pages::basic::{LIST_DISABLED, LIST_VISIBLE, TABLE_ROWS, TABLE_SELECTED};
    use native_theme::{ListKind, ListQuery, ListVariant, PartStated, WidgetState};
    use native_theme_egui::{radius_of, stroke_width_of};

    /// The corners of the one filled rectangle at `place`, in `fill` where given.
    fn corners_of(
        harness: &Harness<'_, App>,
        place: egui::Rect,
        fill: Option<egui::Color32>,
    ) -> egui::CornerRadius {
        let found: Vec<egui::CornerRadius> = flat_shapes(harness)
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(r)
                    if fill.map_or(r.fill.a() > 0, |fill| r.fill == fill)
                        && near_rect(r.rect, place) =>
                {
                    Some(r.corner_radius)
                }
                _ => None,
            })
            .collect();
        let near: Vec<(egui::Rect, egui::Color32)> = flat_shapes(harness)
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(r) if r.fill.a() > 0 && r.rect.intersects(place) => {
                    Some((r.rect, r.fill))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            found.len(),
            1,
            "the fills at {place:?} in {fill:?}; filled there: {near:?}"
        );
        found[0]
    }
    /// The corners of the rectangles filled in `fill` over the centre of `place`, as tall as
    /// it, all alike: egui_extras' fill of the cell, and a section's where the theme states the
    /// same colour for it.
    fn corners_over(
        harness: &Harness<'_, App>,
        place: egui::Rect,
        fill: egui::Color32,
    ) -> egui::CornerRadius {
        let found: Vec<egui::CornerRadius> = flat_shapes(harness)
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(r)
                    if r.fill == fill
                        && r.rect.contains(place.center())
                        && near(r.rect.top(), place.top())
                        && near(r.rect.bottom(), place.bottom()) =>
                {
                    Some(r.corner_radius)
                }
                _ => None,
            })
            .collect();
        assert!(
            !found.is_empty() && found.iter().all(|c| *c == found[0]),
            "the fills over {place:?}: {found:?}"
        );
        found[0]
    }
    /// `row` inset by the highlight `part`'s margin on each side it states.
    fn lit(part: &native_theme::PartStyle, row: egui::Rect) -> egui::Rect {
        let side = |bit: PartStated, v: f32| {
            if part.stated.contains(bit) { v } else { 0.0 }
        };
        let m = &part.margin;
        egui::Rect::from_min_max(
            egui::pos2(
                row.left() + side(PartStated::MARGIN_LEFT, m.left),
                row.top() + side(PartStated::MARGIN_TOP, m.top),
            ),
            egui::pos2(
                row.right() - side(PartStated::MARGIN_RIGHT, m.right),
                row.bottom() - side(PartStated::MARGIN_BOTTOM, m.bottom),
            ),
        )
    }
    let corners = |nw, ne, sw, se| egui::CornerRadius { nw, ne, sw, se };
    let radius = |r: f32| native_theme_egui::convert::to_corner_radius(egui::CornerRadius::ZERO, r);
    let query = |variant: ListVariant, state: WidgetState| {
        ListQuery::new(state).variant(ListKind {
            variant,
            alternate: false,
        })
    };
    assert_eq!(
        TABLE_SELECTED + 1,
        TABLE_ROWS.len(),
        "the table's last row is selected"
    );
    let last = LIST_VISIBLE - 1;
    assert!(last > 1, "the list shows a row between its first and last");
    let mut bars = Vec::new();
    let mut off_grid = false;
    let mut stated_corners = Vec::new();
    for preset in ["adwaita", "kde-breeze", "macos-tahoe"] {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let row = place_of(&harness, &format!("basic.table.row_{}", TABLE_SELECTED + 1));
        click_row(&mut harness, row);
        let r = harness.state().atlas.resolved(egui::Theme::Light).cloned();
        assert!(r.is_some(), "{preset}'s 0.8.0 theme is installed");
        let Some(r) = r else { continue };
        let l = &r.list;
        let mut inner_of = |variant: ListVariant| {
            let frame = l.container(query(variant, WidgetState::NONE));
            let width = stroke_width_of(&frame).unwrap_or_default();
            off_grid |= width.fract() != 0.0;
            // the table's frame (`table::Table`) holds its padding too
            let [top, _, _, left] = native_theme_egui::padding_of(&frame);
            let padding = match variant {
                ListVariant::Table => top.unwrap_or_default().max(left.unwrap_or_default()),
                _ => 0.0,
            };
            radius((radius_of(&frame).unwrap_or_default() - width - padding).max(0.0)).nw
        };
        let (inner, table_inner) = (inner_of(ListVariant::Plain), inner_of(ListVariant::Table));
        assert!(
            inner > 0,
            "{preset}: the list's frame is rounded inside its line"
        );
        let floats = r.scrollbar.overlay_mode;
        bars.push(floats);
        let places = harness.state().registry.places().clone();

        // The table (`table::Table`): egui_extras fills the header cell by cell, the first
        // section rounded top-left by the frame's inner radius, the last top-right; a row's
        // highlight is square where it states no corners, and after the rows the frame's two
        // lower corners are filled outside their arcs in what lies behind the table and its
        // line is stroked once more, so no row fill shows past an arc.
        let table_rest = query(ListVariant::Table, WidgetState::NONE);
        if let Some(header) = drawn_fill(&l.header(table_rest)) {
            for (id, want) in [
                ("basic.table.header.name", corners(table_inner, 0, 0, 0)),
                ("basic.table.header.size", corners(0, table_inner, 0, 0)),
            ] {
                assert_eq!(
                    corners_over(&harness, places[id], header),
                    want,
                    "{preset}: the table's header at {id}"
                );
            }
        }
        let table_lit = l.highlight(query(ListVariant::Table, WidgetState::SELECTED));
        let selected = places[format!("basic.table.row_{}", TABLE_SELECTED + 1).as_str()];
        // cut to the table's own rectangle, inside the frame's line and padding, as
        // `table::Rows::row` cuts a row's fills
        let container = l.container(table_rest);
        let [pt, pr, pb, pl] =
            native_theme_egui::padding_of(&container).map(Option::unwrap_or_default);
        let line_in =
            table_frame(&harness, "Table")?.shrink(stroke_width_of(&container).unwrap_or_default());
        let table_in = egui::Rect::from_min_max(
            line_in.min + egui::vec2(pl, pt),
            line_in.max - egui::vec2(pr, pb),
        );
        // and laid on whole pixels, as the tessellator would
        let selected = egui::emath::GuiRounding::round_to_pixels(
            lit(&table_lit, selected).intersect(table_in),
            harness.ctx.pixels_per_point(),
        );
        // the highlight, over the row's own fill where the theme states one
        assert_eq!(
            corners_of(&harness, selected, drawn_fill(&table_lit)),
            radius_of(&table_lit).map_or(egui::CornerRadius::ZERO, radius),
            "{preset}: the table's selected last row"
        );
        let frame = places["basic.table.frame"];
        let shapes = flat_shapes(&harness);
        let lit_at = shapes
            .iter()
            .position(|s| {
                matches!(s, egui::Shape::Rect(r) if r.fill.a() > 0 && near_rect(r.rect, selected))
            })
            .ok_or_else(|| format!("{preset}: the selected row's highlight"))?;
        let after = shapes.get(lit_at..).unwrap_or_default();
        let arc = radius_of(&l.container(table_rest)).unwrap_or_default();
        let corner_fills = after
            .iter()
            .filter(|s| match s {
                egui::Shape::Mesh(m) => {
                    let one = m.vertices.first().map(|v| v.color);
                    m.vertices.len() > 2
                        && m.vertices.iter().all(|v| {
                            Some(v.color) == one
                                && frame.expand(0.01).contains(v.pos)
                                && v.pos.y >= frame.bottom() - arc - 0.01
                        })
                }
                _ => false,
            })
            .count();
        assert_eq!(
            corner_fills, 2,
            "{preset}: the frame's two lower corners after the rows"
        );
        if let Some(width) = stroke_width_of(&l.container(table_rest)) {
            let width = drawn_width(&harness, width);
            let ppp = harness.ctx.pixels_per_point();
            let edge = egui::emath::GuiRounding::round_to_pixels(frame, ppp);
            assert!(
                after.iter().any(|s| matches!(s, egui::Shape::Rect(r)
                    if r.stroke.width == width && r.fill.a() == 0 && near_rect(r.rect, edge))),
                "{preset}: the frame's line once more over the corners"
            );
        }

        let list_lit = l.highlight(query(ListVariant::Plain, WidgetState::SELECTED));
        let stated = radius_of(&list_lit);
        stated_corners.push(stated.is_some());
        for row in 0..=last {
            let left = |at: bool| if at { inner } else { 0 };
            let right = |at: bool| if at && floats { inner } else { 0 };
            let (top, bottom) = (row == 0, row == last);
            let want = stated.map_or(
                corners(left(top), right(top), left(bottom), right(bottom)),
                radius,
            );
            let id = format!("basic.list.row_{}", row + 1);
            // the last row shown is the disabled one, never selected: its hover's highlight,
            // laid as the selected one's
            let dead = row == LIST_DISABLED;
            let place = harness.state().registry.places()[id.as_str()];
            let (part, want) = if dead {
                let hovered = WidgetState::DISABLED.union(WidgetState::HOVER);
                let part = l.highlight(query(ListVariant::Plain, hovered));
                let want = radius_of(&part).map_or(
                    corners(left(top), right(top), left(bottom), right(bottom)),
                    radius,
                );
                harness.state_mut().demo_state.basic_list = None;
                harness.hover_at(place.center());
                (part, want)
            } else {
                harness.state_mut().demo_state.basic_list = Some(row);
                (list_lit.clone(), want)
            };
            harness.run_steps(4);
            // a theme stating it transparent (macos-tahoe) draws none: no corners
            if dead && drawn_state_fill(&part).is_none_or(|fill| fill.a() == 0) {
                continue;
            }
            let place = harness.state().registry.places()[id.as_str()];
            let what = if dead { "hovered" } else { "selected" };
            assert_eq!(
                corners_of(&harness, lit(&part, place), None),
                want,
                "{preset}: the list's {what} {id}"
            );
        }

        // A hovered or pressed header section's fill, where the theme states one (kde-breeze
        // alone of the three): the first section's top-left corner, the last's top-right.
        // kde-breeze states both in one colour: which fill pressed takes is
        // `a_header_section_takes_the_pressed_fill_else_the_hovered_one`'s. The table holds a
        // selected row, so each section is asked `SELECTED` too (0.8.3 E7, CA 10).
        let section = |state: WidgetState| {
            drawn_state_fill(&l.header(query(
                ListVariant::Table,
                state.union(WidgetState::SELECTED),
            )))
        };
        let (Some(hovered), Some(pressed)) = (
            section(WidgetState::HOVER),
            section(WidgetState::HOVER.union(WidgetState::PRESSED)),
        ) else {
            assert_ne!(preset, "kde-breeze", "kde-breeze states both section fills");
            continue;
        };
        for (id, want) in [
            ("basic.table.header.name", corners(table_inner, 0, 0, 0)),
            ("basic.table.header.size", corners(0, table_inner, 0, 0)),
        ] {
            let place = places[id];
            // the section reaches down through the header's line (kde-more.md K218)
            let line = list_table(&harness)?.header_stroke.width;
            let section = place.with_max_y(place.max.y + line);
            harness.hover_at(place.center());
            harness.run_steps(3);
            assert_eq!(
                corners_of(&harness, section, Some(hovered)),
                want,
                "{preset}: the hovered {id}"
            );
            harness.drag_at(place.center());
            harness.run_steps(3);
            assert_eq!(
                corners_of(&harness, section, Some(pressed)),
                want,
                "{preset}: the pressed {id}"
            );
            harness.drop_at(place.center());
            harness.run_steps(3);
        }
    }
    assert!(
        stated_corners.contains(&true) && stated_corners.contains(&false),
        "a highlight with corners of its own and one without: {stated_corners:?}"
    );
    assert!(
        bars.contains(&true) && bars.contains(&false),
        "a floating bar and one beside the rows: {bars:?}"
    );
    assert!(off_grid, "a list line off the whole-pixel grid");
    Ok(())
}

/// The first point of the outline of `rect`, rounded by `radius`, that lies past an arc of
/// `inside`, a rounded rectangle of radius `inner`: in the square of one of its corners, and
/// farther than `inner` from that arc's centre, by more than egui's layout grid moves a
/// rectangle's two edges (`emath-0.38.0/src/gui_rounding.rs`, `GUI_ROUNDING`).
fn past_an_arc(
    rect: egui::Rect,
    radius: egui::CornerRadius,
    (inside, inner): (egui::Rect, f32),
) -> Option<egui::Pos2> {
    const STEPS: u8 = 8;
    let slack = egui::Vec2::splat(egui::emath::GUI_ROUNDING).length();
    let most = 0.5 * rect.width().min(rect.height());
    let corners = [
        (rect.left_top(), [1.0, 1.0], radius.nw),
        (rect.right_top(), [-1.0, 1.0], radius.ne),
        (rect.left_bottom(), [1.0, -1.0], radius.sw),
        (rect.right_bottom(), [-1.0, -1.0], radius.se),
    ];
    corners.into_iter().find_map(|(corner, [x, y], radius)| {
        let radius = f32::from(radius).min(most);
        (0..=STEPS).find_map(|step| {
            let turn = std::f32::consts::FRAC_PI_2 * f32::from(step) / f32::from(STEPS);
            let at = corner + radius * egui::vec2(x * (1.0 - turn.cos()), y * (1.0 - turn.sin()));
            // how far in from the inside's nearer edges the point lies
            let dx = (at.x - inside.left()).min(inside.right() - at.x);
            let dy = (at.y - inside.top()).min(inside.bottom() - at.y);
            let past = dx < inner && dy < inner && (inner - dx).hypot(inner - dy) > inner + slack;
            past.then_some(at)
        })
    })
}

/// Each two shapes painted one after the other that are rectangles, or rectangles drawn as one
/// shape, as `native_scroll` draws a bar's track and its thumb: each one's whole box, and the
/// fill of its first rectangle.
fn box_pairs(harness: &Harness<'_, App>) -> impl Iterator<Item = [(egui::Rect, egui::Color32); 2]> {
    let boxed = |shape: &egui::Shape| {
        let rect = |shape: &egui::Shape| match shape {
            egui::Shape::Rect(r) => Some((r.rect, r.fill)),
            _ => None,
        };
        match shape {
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .filter_map(rect)
                .reduce(|(all, fill), (next, _)| (all.union(next), fill)),
            shape => rect(shape),
        }
    };
    harness
        .output()
        .shapes
        .windows(2)
        .filter_map(move |pair| Some([boxed(&pair[0].shape)?, boxed(&pair[1].shape)?]))
}

/// A wheel turned over whatever the pointer is on, moving its content by `delta`.
fn wheel(harness: &mut Harness<'_, App>, delta: egui::Vec2) {
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
}

/// The design ruling on probes P1 to P8, R1 (kde-more.md K303, the probe row KP-1): a press on a
/// row of the Basic list the view shows in part scrolls nothing; one double-click interval
/// (kde-breeze's `timings.double_click_ms`, 400, K83) after the press the list scrolls the least
/// that shows it whole, its bottom at the view's; under windows-11, which states no interval, a
/// press scrolls nothing.
#[test]
fn a_press_on_the_basic_list_shows_its_row_whole_one_double_click_interval_later()
-> Result<(), String> {
    for (preset, waits) in [("kde-breeze", true), ("windows-11", false)] {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, preset);
        let interval = harness
            .state()
            .atlas
            .resolved(egui::Theme::Dark)
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?
            .timings
            .double_click_ms;
        assert_eq!(
            interval.is_some(),
            waits,
            "{preset}: the interval {interval:?}"
        );
        let first =
            |harness: &Harness<'static, App>| harness.state().registry.places()["basic.list.row_1"];
        let start = first(&harness);
        let row = start.height();
        // the view half a row down: the fourth row shown in its top half
        harness.hover_at(start.center());
        harness.step();
        wheel(&mut harness, egui::vec2(0.0, -0.5 * row));
        harness.run_steps(30);
        let top = first(&harness).top();
        assert!(
            (top - (start.top() - 0.5 * row)).abs() < 0.5,
            "{preset}: the view half a row down, the first row at {top}"
        );
        let at = egui::pos2(start.center().x, start.top() + 2.75 * row);
        harness.hover_at(at);
        harness.step();
        // the press 0.05 s on, the release 0.05 s after it, a pass 0.05 s short of the
        // interval's end, in egui's input time (`RawInput::time`)
        let pressed = harness.ctx.input(|i| i.time) + 0.05;
        for (pressed_now, time) in [(true, pressed), (false, pressed + 0.05)] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: pressed_now,
                modifiers: egui::Modifiers::NONE,
            });
            harness.input_mut().time = Some(time);
            harness.step();
        }
        assert_eq!(
            harness.state().demo_state.basic_list,
            Some(3),
            "{preset}: the click chooses the fourth row"
        );
        harness.input_mut().time = Some(pressed + 0.35);
        harness.step();
        assert!(
            (first(&harness).top() - top).abs() < 0.5,
            "{preset}: no scroll before the interval's end"
        );
        // the harness's own steps again (`RawInput::time` none: egui adds `predicted_dt`)
        harness.input_mut().time = None;
        harness.run_steps(30);
        let want = if waits { start.top() - row } else { top };
        let now = first(&harness).top();
        assert!(
            (now - want).abs() < 0.5,
            "{preset}: the first row at {now}, not {want}: the fourth row's bottom at the view's \
             where the theme states an interval, else no scroll"
        );
        // a key's scroll comes at once, the row's bottom at the view's too (kde-more.md K298)
        harness.key_press(egui::Key::ArrowDown);
        harness.run_steps(30);
        assert_eq!(
            harness.state().demo_state.basic_list,
            Some(4),
            "{preset}: Down"
        );
        let now = first(&harness).top();
        let want = start.top() - 2.0 * row;
        assert!(
            (now - want).abs() < 0.5,
            "{preset}: after Down the first row at {now}, not {want}"
        );
    }
    Ok(())
}

/// R1 as the probe row KP-16 amends it, on the Basic list under kde-breeze: a wheel during the
/// wait a press on a row shown in part started (a quarter row back up, the row still in part)
/// ends it, so the list does not scroll at the interval's end and stays where the wheel left it;
/// a key that chooses a row during a wait ends it too (Down, its own scroll at once), as does one
/// that changes nothing (F5, KP-17); the Tab that takes the focus out of the list does not.
#[test]
fn a_wheel_or_a_key_during_the_basic_lists_wait_ends_it() -> Result<(), String> {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
    let first =
        |harness: &Harness<'static, App>| harness.state().registry.places()["basic.list.row_1"];
    let start = first(&harness);
    let row = start.height();
    harness.hover_at(start.center());
    harness.step();
    wheel(&mut harness, egui::vec2(0.0, -0.5 * row));
    harness.run_steps(30);
    let at = egui::pos2(start.center().x, start.top() + 2.75 * row);
    let press = |harness: &mut Harness<'static, App>| {
        harness.hover_at(at);
        harness.step();
        let pressed = harness.ctx.input(|i| i.time) + 0.05;
        for (pressed_now, time) in [(true, pressed), (false, pressed + 0.05)] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: pressed_now,
                modifiers: egui::Modifiers::NONE,
            });
            harness.input_mut().time = Some(time);
            harness.step();
        }
        pressed
    };
    let pressed = press(&mut harness);
    assert_eq!(
        harness.state().demo_state.basic_list,
        Some(3),
        "the click chooses the fourth row"
    );
    wheel(&mut harness, egui::vec2(0.0, 0.25 * row));
    harness.input_mut().time = Some(pressed + 0.15);
    harness.step();
    harness.input_mut().time = Some(pressed + 0.2);
    harness.step();
    harness.input_mut().time = None;
    harness.run_steps(30);
    let want = start.top() - 0.25 * row;
    let now = first(&harness).top();
    assert!(
        (now - want).abs() < 0.5,
        "the first row at {now}, not {want}: the wheel's place, no scroll at the wait's end"
    );
    let _ = press(&mut harness);
    assert!(
        harness.state().demo_state.basic_list_wait.is_some(),
        "the second press waits"
    );
    harness.key_press(egui::Key::ArrowDown);
    harness.step();
    assert_eq!(harness.state().demo_state.basic_list, Some(4), "Down");
    assert_eq!(
        harness.state().demo_state.basic_list_wait,
        None,
        "Down ends the wait"
    );
    // KP-17: a key that changes nothing ends it too; the Tab that takes the focus out does not
    let _ = press(&mut harness);
    harness.key_press(egui::Key::F5);
    harness.step();
    assert_eq!(
        harness.state().demo_state.basic_list_wait,
        None,
        "F5 ends the wait"
    );
    let _ = press(&mut harness);
    for _ in 0..crate::pages::basic::LIST_ROWS * 2 {
        if !harness.state().demo_state.basic_list_focused {
            break;
        }
        harness.key_press(egui::Key::Tab);
        harness.step();
    }
    assert!(
        !harness.state().demo_state.basic_list_focused,
        "Tab takes the focus out of the list"
    );
    assert!(
        harness.state().demo_state.basic_list_wait.is_some(),
        "the focus leaving keeps the wait"
    );
    // KP-17 (1): a key pressed while another widget holds the focus is not the list's
    harness.key_press(egui::Key::F5);
    harness.step();
    assert!(
        harness.state().demo_state.basic_list_wait.is_some(),
        "F5 to another widget keeps the wait"
    );
    harness.input_mut().time = None;
    Ok(())
}

/// Review S, question (b): the Basic list is one stop of the Tab key, as KDE's list: one Tab or
/// one Shift+Tab from any of its rows takes the focus out of it, the arrows moving inside it.
#[test]
fn the_basic_list_is_one_tab_stop() -> Result<(), String> {
    for (row, back) in [(0, false), (1, false), (0, true), (1, true)] {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
        let start = harness.state().registry.places()["basic.list.row_1"];
        let at = egui::pos2(
            start.center().x,
            start.top() + (row as f32 + 0.5) * start.height(),
        );
        harness.hover_at(at);
        harness.step();
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            harness.step();
        }
        harness.run_steps(SETTLE);
        assert!(
            harness.state().demo_state.basic_list_focused,
            "row {row}: the press focused the list"
        );
        let modifiers = if back {
            egui::Modifiers::SHIFT
        } else {
            egui::Modifiers::NONE
        };
        harness.key_press_modifiers(modifiers, egui::Key::Tab);
        harness.run_steps(SETTLE);
        assert!(
            !harness.state().demo_state.basic_list_focused,
            "row {row}, back {back}: one Tab leaves the list"
        );
        assert_eq!(
            harness.state().demo_state.basic_list_current,
            Some(row),
            "row {row}: the current item kept"
        );
    }
    Ok(())
}

/// KP-17 on the Basic list under kde-breeze: Ctrl+Tab and Escape, which both leave the list the
/// focus, each end the wait a press on a row started, as any key the list receives; Escape
/// leaves the current item and the selection too, a second Escape the same (KP-P20.7).
#[test]
fn ctrl_tab_and_escape_end_the_basic_lists_wait() -> Result<(), String> {
    for (modifiers, key) in [
        (egui::Modifiers::CTRL, egui::Key::Tab),
        (egui::Modifiers::NONE, egui::Key::Escape),
    ] {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
        let start = harness.state().registry.places()["basic.list.row_1"];
        // the second row: the third is the disabled one
        let at = egui::pos2(start.center().x, start.top() + 1.5 * start.height());
        harness.hover_at(at);
        let time = harness.ctx.input(|i| i.time) + 0.05;
        harness.input_mut().time = Some(time);
        harness.step();
        for (pressed, time) in [(true, time + 0.02), (false, time + 0.04)] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            harness.input_mut().time = Some(time);
            harness.step();
        }
        assert!(
            harness.state().demo_state.basic_list_wait.is_some(),
            "{key:?}: the press waits"
        );
        harness.key_press_modifiers(modifiers, key);
        harness.step();
        assert_eq!(
            harness.state().demo_state.basic_list_wait,
            None,
            "{modifiers:?} {key:?} ends the wait"
        );
        harness.input_mut().time = None;
        for _ in 0..2 {
            harness.key_press_modifiers(modifiers, key);
            harness.run_steps(SETTLE);
            let shown = &harness.state().demo_state;
            assert!(shown.basic_list_focused, "{modifiers:?} {key:?}: focused");
            if key == egui::Key::Escape {
                assert_eq!(shown.basic_list_current, Some(1), "Escape: current kept");
                assert_eq!(shown.basic_list, Some(1), "Escape: selection kept");
            }
        }
    }
    Ok(())
}

/// KP-17 (3) on the Basic list under kde-breeze: a press on the scroll bar's handle that moves
/// nothing ends no wait, in a list the wheel scrolled first to a place egui's reckoning of a
/// pressed handle does not keep to the bit (0.37 of a row).
#[test]
fn a_press_on_the_basic_lists_handle_that_moves_nothing_keeps_the_wait() -> Result<(), String> {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
    let places = |harness: &Harness<'static, App>, id: &str| harness.state().registry.places()[id];
    let start = places(&harness, "basic.list.row_1");
    let row = start.height();
    harness.hover_at(start.center());
    harness.step();
    wheel(&mut harness, egui::vec2(0.0, -0.37 * row));
    harness.run_steps(30);
    let at = egui::pos2(start.center().x, start.top() + 2.75 * row);
    // a hover, a press and its release 20 ms apart from `time` on
    let click = |harness: &mut Harness<'static, App>, at: egui::Pos2, time: f64| {
        harness.hover_at(at);
        harness.input_mut().time = Some(time);
        harness.step();
        for (pressed, time) in [(true, time + 0.02), (false, time + 0.04)] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            harness.input_mut().time = Some(time);
            harness.step();
        }
    };
    let time = harness.ctx.input(|i| i.time) + 0.05;
    click(&mut harness, at, time);
    assert!(
        harness.state().demo_state.basic_list_wait.is_some(),
        "the press on a row waits"
    );
    let offset = harness.state().demo_state.basic_list_offset;
    let handle = places(&harness, "basic.list.scrollbar.thumb").center();
    click(&mut harness, handle, time + 0.1);
    let now = harness.state().demo_state.basic_list_offset;
    let moved = offset.zip(now).map(|(was, now)| (now - was).abs());
    assert!(
        moved.is_some_and(|moved| moved < 0.01),
        "the press moved {offset:?} to {now:?}"
    );
    assert!(
        harness.state().demo_state.basic_list_wait.is_some(),
        "the press on the handle keeps the wait"
    );
    harness.input_mut().time = None;
    Ok(())
}

/// The Basic list's solid scroll bar keeps inside its frame's arcs, at rest and scrolled to the
/// end, under material-3, whose groove has a fill out to the frame's line, and under kde-breeze,
/// whose groove has none and whose thumb lies farther in than the inside's radius, so the bar is
/// the inside's whole height. The frame's inside is its place less its line, rounded by
/// `list.container(NONE)`'s radius less that line; the groove is the first of the shapes
/// `native_scroll` draws for the track, the whole room beside the rows, and the thumb, after it,
/// is in the theme's fill of a view without the focus. No corner of one that has a fill lies past
/// an arc; the groove is the inside's height less, at each end, how far down the arc a square end
/// meets it, the groove's where it has a fill, else the thumb's; the parity list's bar is the one
/// drawn.
#[test]
fn the_basic_lists_scroll_bar_keeps_inside_the_frames_corners() -> Result<(), String> {
    use crate::pages::basic::{LIST_ROWS, LIST_VISIBLE};
    use native_theme::WidgetState;
    const SLACK: f32 = egui::emath::GUI_ROUNDING;
    let close = |a: f32, b: f32| (a - b).abs() <= SLACK;
    let mut wrong = Vec::new();
    let mut shortened = Vec::new();
    for preset in ["material-3", "kde-breeze"] {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?;
        let part = r.list.container(WidgetState::NONE);
        let vertical = |state| {
            native_theme::StyleQuery::new(state).orientation(native_theme::Orientation::Vertical)
        };
        let thumb_fill =
            crate::demo::drawn_fill(&r.scrollbar.thumb(vertical(WidgetState::UNFOCUSED_VIEW)))
                .ok_or_else(|| format!("{preset}: no thumb fill"))?;
        let clear = crate::demo::drawn_fill(&r.scrollbar.track(vertical(WidgetState::NONE)))
            == Some(egui::Color32::TRANSPARENT);
        let width = native_theme_egui::stroke_width_of(&part).unwrap_or_default();
        let inner = native_theme_egui::radius_of(&part).unwrap_or_default() - width;
        let style = scope_style(&harness, native_theme_egui::Role::List)?;
        let scroll = style.spacing.scroll;
        assert!(
            inner > 0.0 && !scroll.floating,
            "{preset}: the list's frame is rounded inside its line, and its bar is solid"
        );
        // the arc's height at the bar's outer side, from its centre's circle
        let off = if clear { scroll.bar_outer_margin } else { 0.0 };
        let inset = if off < inner {
            let across = inner - off;
            inner - (inner * inner - across * across).sqrt()
        } else {
            0.0
        };
        shortened.push(inset > 0.0);
        let places = harness.state().registry.places().clone();
        let row = places["basic.list.row_1"].height();
        harness.hover_at(places["basic.list.row_1"].center());
        harness.run_steps(SETTLE);
        for at_end in [false, true] {
            if at_end {
                let rest = (LIST_ROWS - LIST_VISIBLE) as f32 * row;
                wheel(&mut harness, egui::vec2(0.0, -rest));
                harness.run_steps(30);
            }
            let at = format!("{preset}, at the end {at_end}");
            let places = harness.state().registry.places();
            let inside = places["basic.list.frame"].shrink(width);
            let found: Vec<[egui::Rect; 2]> = box_pairs(&harness)
                .filter(|[(groove, _), (_, fill)]| {
                    inside.expand(SLACK).contains_rect(*groove)
                        && close(groove.right(), inside.right())
                        && close(groove.width(), scroll.allocated_width())
                        && *fill == thumb_fill
                })
                .map(|[(groove, _), (thumb, _)]| [groove, thumb])
                .collect();
            let [groove, thumb] = match found.as_slice() {
                [one] => *one,
                _ => return Err(format!("{at}: the list's bars are {found:?}")),
            };
            if !close(thumb.width(), scroll.bar_width) {
                wrong.push(format!("{at}: the thumb is {thumb:?}"));
            }
            for (what, rect) in [("groove", groove), ("thumb", thumb)] {
                if what == "groove" && clear {
                    continue;
                }
                if let Some(point) = past_an_arc(rect, egui::CornerRadius::ZERO, (inside, inner)) {
                    wrong.push(format!(
                        "{at}: the {what} {rect:?} lies past an arc of radius {inner} of \
                         {inside:?} at {point:?}"
                    ));
                }
            }
            let track = inside.y_range().shrink(inset);
            if !close(groove.top(), track.min) || !close(groove.bottom(), track.max) {
                wrong.push(format!("{at}: the groove {groove:?}, want {track:?}"));
            }
            let (end, want) = if at_end {
                (thumb.bottom(), track.max)
            } else {
                (thumb.top(), track.min)
            };
            // the thumb is drawn on whole pixels, one of them a point here
            if (end - want).abs() > 0.5 {
                wrong.push(format!("{at}: the thumb {thumb:?} on {track:?}"));
            }
            for (id, rect) in [
                ("basic.list.scrollbar", groove),
                ("basic.list.scrollbar.thumb", thumb),
            ] {
                let place = places[id];
                let sides = [
                    (place.left(), rect.left()),
                    (place.top(), rect.top()),
                    (place.right(), rect.right()),
                    (place.bottom(), rect.bottom()),
                ];
                if !sides.iter().all(|(placed, drawn)| close(*placed, *drawn)) {
                    wrong.push(format!(
                        "{at}: {id} is placed at {place:?}, drawn at {rect:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(
        shortened,
        [true, false],
        "a bar the arcs shorten, and one they do not"
    );
    Ok(())
}

/// The Data table's first column is clipped, so its cells do not grow their rows, and is never
/// narrower than its widest text (`pages/data.rs`, `TableRows::widest`): under every bundled
/// preset, at text scales 1 and the largest the Preferences offer (`chrome::TEXT_SCALE_MAX`),
/// and at the largest reached from 1 on one page, whose first frame laid the column out at 1, no
/// text in it is cut short, at rest and after its resize line is dragged to the right, which
/// widens it, and then far to the left, and the column is then exactly as wide as the most its
/// texts take, a body text rounded up to a whole point, the title with what the header's side
/// padding exceeds the cell margin by (`table::Look::title_width`): the line can be dragged that
/// far and no farther.
#[test]
fn the_data_tables_first_column_keeps_its_widest_text() -> Result<(), String> {
    use crate::pages::data::{ROWS, TITLES};
    let [title, _] = TITLES;
    let texts = || std::iter::once(title).chain(ROWS.into_iter().map(|(theme, _)| theme));
    // egui lays a column's edges out on its grid
    const SLACK: f32 = 0.05;
    let records = |page: &Harness<'_, App>, kind: &str| -> Vec<egui::Rect> {
        page.state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == kind)
            .map(|r| r.whole)
            .collect()
    };
    // Each text of the first column as painted there: the room it takes in the column's inner
    // width, and whether it is cut short. A body text takes its width; the title its width and
    // what `list.header(NONE)`'s left and right padding exceed the cell margin by, an unstated
    // side the margin's (`table::Look::title_width`).
    let first_column = |page: &Harness<'_, App>| -> Result<Vec<(f32, bool)>, String> {
        let cells: Vec<egui::Rect> = records(page, "table header")
            .into_iter()
            .chain(records(page, "table cell"))
            .step_by(2)
            .collect();
        let r = page
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or("no 0.8.0 theme installed")?;
        let margin = list_table(page)?.cell_margin;
        let (ml, mr) = (f32::from(margin.left), f32::from(margin.right));
        let [_, right, _, left] = native_theme_egui::padding_of(&r.list.header(table_query()));
        let excess = left.unwrap_or(ml) - ml + right.unwrap_or(mr) - mr;
        let shapes = flat_shapes(page);
        texts()
            .map(|text| {
                shapes
                    .iter()
                    .find_map(|shape| match shape {
                        egui::Shape::Text(s)
                            if s.galley.text() == text
                                && cells.iter().any(|cell| {
                                    cell.contains(
                                        egui::Rect::from_min_size(s.pos, s.galley.size()).center(),
                                    )
                                }) =>
                        {
                            // a body text rounded up to a whole point, as the page rounds it
                            // (`pages::data::widest_text`)
                            let room = if text == title {
                                s.galley.size().x + excess
                            } else {
                                s.galley.size().x.ceil()
                            };
                            Some((room.max(0.0), s.galley.elided))
                        }
                        _ => None,
                    })
                    .ok_or_else(|| format!("{text:?} is not painted in the first column"))
            })
            .collect()
    };
    // The first column's inner width, its title's cell less the margin, and the middle of the
    // line after it, in the gap before the second title's cell.
    let column = |page: &Harness<'_, App>| -> Result<(f32, egui::Pos2), String> {
        let table = list_table(page)?;
        let margin = table.cell_margin;
        let line = table.resize_stroke.unwrap_or(table.column_stroke).width;
        let heads = records(page, "table header");
        let [first, second] = heads.as_slice() else {
            return Err(format!("the table's headers are {heads:?}"));
        };
        Ok((
            first.width() - f32::from(margin.left) - f32::from(margin.right),
            egui::pos2(second.left() - 0.5 * line, first.center().y),
        ))
    };
    let mut wrong = Vec::new();
    for preset in native_theme::Preset::ALL.iter().map(|p| p.as_str()) {
        for (from, factor) in [
            (None, 1.0),
            (None, crate::chrome::TEXT_SCALE_MAX),
            (Some(1.0), crate::chrome::TEXT_SCALE_MAX),
        ] {
            let mut page = open_page_scaled(Page::Data, preset, from.unwrap_or(factor));
            if from.is_some() {
                let mut prefs = page.state().atlas.asked().clone();
                prefs.text_scaling_factor = factor;
                page.state_mut().settings.prefs = Some(prefs);
                install_under(&mut page, egui::Theme::Light, preset);
            }
            let at = format!("{preset} at {factor} from {from:?}");
            let widest =
                |texts: &[(f32, bool)]| texts.iter().map(|(width, _)| *width).fold(0.0, f32::max);
            let at_rest = first_column(&page).map_err(|e| format!("{at}: {e}"))?;
            let (width, line) = column(&page)?;
            if at_rest.iter().any(|(_, elided)| *elided) || width < widest(&at_rest) - SLACK {
                wrong.push(format!("{at}: {width} wide at rest over {at_rest:?}"));
            }
            let drag = |page: &mut Harness<'_, App>, from: egui::Pos2, x: f32| {
                let to = egui::pos2(x, from.y);
                page.hover_at(from);
                page.run_steps(2);
                page.drag_at(from);
                page.run_steps(2);
                page.hover_at(to);
                page.run_steps(4);
                page.drop_at(to);
                page.run_steps(4);
            };
            // first to the right, so the line is shown to move with the pointer
            let frame = records(&page, "Table");
            let [frame] = frame.as_slice() else {
                return Err(format!("{at}: the tables are {frame:?}"));
            };
            drag(&mut page, line, 0.5 * (line.x + frame.right()));
            let (wider, line) = column(&page)?;
            if wider <= width + SLACK {
                wrong.push(format!(
                    "{at}: {wider} wide when dragged to the right, {width} before"
                ));
            }
            drag(&mut page, line, frame.left());
            let dragged = first_column(&page).map_err(|e| format!("{at}, dragged: {e}"))?;
            let (width, _) = column(&page)?;
            if dragged.iter().any(|(_, elided)| *elided) || (width - widest(&dragged)).abs() > SLACK
            {
                wrong.push(format!("{at}: {width} wide when dragged over {dragged:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// How wide the widgets crate draws a line `width` points wide: no narrower than a pixel.
fn drawn_width(harness: &Harness<'_, App>, width: f32) -> f32 {
    width.max(1.0 / harness.ctx.pixels_per_point())
}

/// The frame `table::Table` draws round the table the page records as `kind`, its first title
/// recorded as `title`, in light: the smallest rectangle round that title stroked as wide as
/// the frame's line, in any state's colour, and not filled, as the line is drawn after the
/// table, a line narrower than a pixel one pixel wide; where the frame has no line, the
/// smallest round it filled in its fill.
fn table_frame(harness: &Harness<'_, App>, kind: &str) -> Result<egui::Rect, String> {
    let title = if kind == "theme map" {
        "theme map header"
    } else {
        "table header"
    };
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?;
    let rest = native_theme::WidgetState::NONE;
    let table = native_theme::ListVariant::Table;
    let (frame, _) = crate::pages::basic::list_frame(Some(r), table, rest);
    let record = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == title)
        .map(|r| r.whole)
        .ok_or_else(|| format!("the table {kind:?} records no title"))?;
    flat_shapes(harness)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Rect(s)
                if s.rect.expand(0.5).contains_rect(record)
                    && if frame.stroke.is_empty() {
                        s.fill == frame.fill
                    } else {
                        s.stroke.width == drawn_width(harness, frame.stroke.width)
                            && s.stroke.color.a() > 0
                            && s.fill.a() == 0
                    } =>
            {
                Some(s.rect)
            }
            _ => None,
        })
        .min_by(|a, b| a.area().total_cmp(&b.area()))
        .ok_or_else(|| format!("no frame round the table {kind:?}'s title at {record:?}"))
}

/// Whether the theme `r` states the line between two titles of a table: `separator.thickness`
/// and a `list.header_separator` fill (`table::Look::title`).
fn reads_separator(r: &native_theme::ResolvedTheme) -> bool {
    r.separator.thickness > 0.0
        && crate::demo::drawn_fill(&r.list.header_separator(native_theme::ListQuery::from(
            native_theme::ListVariant::Table,
        )))
        .is_some()
}

/// The Data and Theme Map pages' tables (`table::Table`) are painted from the «list» scope's
/// `visuals.table`, under kde-breeze, windows-11 and macos-monterey in light: the header's fill,
/// the line under it, the lines between the columns over the rows (the Theme Map's
/// `column_stroke`, the Data table's `resize_stroke` at rest, its first column being resizable;
/// over the header the Theme Map's column line gives way to the line between two titles where
/// the theme states one), the second body row's stripe, and on the Data table the selected row
/// and the row under the pointer, each value read from the scope's style ([`scope_style`]),
/// which the connector's own tests hold to the theme. Round each table is the frame
/// `list_frame` gives, filled once and its line drawn once, the table inside its line and
/// padding, the Theme Map's vertical bar inside it where it takes room; the header's fill,
/// egui_extras' in each cell, is rounded by the frame's inner radius at the corners its cells
/// touch, the top right one not where the bar lies between them; a row's fill is one square
/// rectangle across the table, the Data table's last row's too when selected, which has no fill
/// at rest; under the pointer the hovered cell's alone is filled (kde-more.md K275 (1)). The three presets together state each of these, a bar of each
/// kind and rounded corners.
#[test]
fn the_egui_extras_tables_are_painted_from_the_scopes_table_style() -> Result<(), String> {
    use native_theme::{ListVariant, WidgetState};
    /// egui lays a cell's edges out on its grid and the last column a tenth of a point short.
    const SLACK: f32 = 0.5;
    let close = |a: f32, b: f32| (a - b).abs() <= SLACK;
    let own = egui::Theme::Light.default_style().visuals.table;
    let mut covered = std::collections::BTreeSet::new();
    let mut wrong = Vec::new();
    for preset in ["kde-breeze", "windows-11", "macos-monterey"] {
        for (page, container_kind, header_kind, cell_kind, columns) in [
            (Page::Data, "Table", "table header", "table cell", 2_usize),
            (
                Page::ThemeMap,
                "theme map",
                "theme map header",
                "theme map cell",
                4,
            ),
        ] {
            let data = matches!(page, Page::Data);
            let at = format!("{preset} {page:?}");
            let mut harness = open_page_under(page, egui::Theme::Light, preset);
            let r = harness
                .state()
                .atlas
                .resolved(egui::Theme::Light)
                .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?
                .clone();
            let style = scope_style(&harness, native_theme_egui::Role::List)?;
            let (visuals, table) = (&style.visuals, style.visuals.table);
            let scroll = style.spacing.scroll;
            for (written, name) in [
                (table.header_fill != own.header_fill, "header_fill"),
                (table.header_stroke != own.header_stroke, "header_stroke"),
                (table.column_stroke != own.column_stroke, "column_stroke"),
                (table.resize_stroke != own.resize_stroke, "resize_stroke"),
                (table.stripe_fill != own.stripe_fill, "stripe_fill"),
                (
                    table.selected_row_fill != own.selected_row_fill,
                    "selected_row_fill",
                ),
                (
                    table.hovered_row_fill != own.hovered_row_fill,
                    "hovered_row_fill",
                ),
            ] {
                if written {
                    covered.insert(name);
                }
            }

            // Where the model lays the table: its frame's inside, its header and its first rows.
            let rest = native_theme::WidgetState::NONE;
            let (frame, inner_radius) =
                crate::pages::basic::list_frame(Some(&r), ListVariant::Table, rest);
            let records = harness.state().registry.records();
            let framed = table_frame(&harness, container_kind).map_err(|e| format!("{at}: {e}"))?;
            // inside the frame's line and its padding (`table::Table`)
            let [pt, pr, pb, pl] = native_theme_egui::padding_of(&r.list.container(table_query()))
                .map(Option::unwrap_or_default);
            let line_in = framed.shrink(frame.stroke.width);
            let inside = egui::Rect::from_min_max(
                line_in.min + egui::vec2(pl, pt),
                line_in.max - egui::vec2(pr, pb),
            );
            let inner_radius = (inner_radius - pt.max(pl)).max(0.0);
            let bar = if data { 0.0 } else { scroll.allocated_width() };
            let right = inside.right() - bar;
            let label = r.list.header_label(table_query());
            let item = r.list.item_label(WidgetState::NONE);
            let header_tall = table_row(&harness, &r, true, label.size_px)?;
            let row_tall = table_row(&harness, &r, false, item.size_px)?;
            let line = table.header_stroke.width;
            let px = harness.ctx.pixels_per_point();
            let header = egui::Rangef::new(inside.top(), inside.top() + header_tall - line);
            let body_top = ((header.max + line) * px).round() / px;
            // a row's fill stops at its grid line, which egui_extras lays below it in a gap of
            // its own (`TableStyle::row_stroke`, 0.8.3 E7)
            let row = |i: usize| {
                let top = body_top + i as f32 * row_tall;
                egui::Rangef::new(top, top + row_tall - table.row_stroke.width)
            };
            let cells: Vec<egui::Rect> = records
                .iter()
                .filter(|r| r.info.kind == cell_kind)
                .map(|r| r.whole)
                .collect();
            // Each line between two columns lies in the gap before the next title's cell.
            let between = if data {
                visuals.table_resize_stroke()
            } else {
                table.column_stroke
            };
            let lines_x: Vec<f32> = records
                .iter()
                .filter(|r| r.info.kind == header_kind)
                .skip(1)
                .map(|r| r.whole.left() - 0.5 * between.width)
                .collect();
            if lines_x.len() + 1 != columns {
                return Err(format!("{at}: {} column lines", lines_x.len()));
            }
            // the last column, as its title spans it
            let last_title = records
                .iter()
                .filter(|r| r.info.kind == header_kind)
                .map(|r| r.whole)
                .next_back();

            let rects = |harness: &Harness<'_, App>| -> Vec<egui::epaint::RectShape> {
                flat_shapes(harness)
                    .into_iter()
                    .filter_map(|shape| match shape {
                        egui::Shape::Rect(r) => Some(r),
                        _ => None,
                    })
                    .collect()
            };
            // The fills of `row` in `colour`: what is wrong with them, a cell's each where
            // egui_extras paints them (the header's fill), side by side across the table,
            // rounded by `corners` at the first and the last cell; else one across the table,
            // square, as `table::Rows::row` paints a row's (the frame's corners are drawn over
            // it, `the_theme_maps_scrolled_table_keeps_inside_the_frames_corners`).
            let row_fill = |harness: &Harness<'_, App>,
                            what: &str,
                            row: egui::Rangef,
                            colour: egui::Color32,
                            ([first, last], cells): ([egui::CornerRadius; 2], bool)|
             -> Option<String> {
                // a fill of no colour paints nothing to find
                if colour.a() == 0 {
                    return None;
                }
                let columns = if cells { columns } else { 1 };
                let mut found: Vec<(egui::Rect, egui::CornerRadius)> = rects(harness)
                    .iter()
                    .filter(|r| {
                        r.fill == colour
                            && close(r.rect.top(), row.min)
                            && close(r.rect.bottom(), row.max)
                            && r.rect.left() >= inside.left() - SLACK
                            && r.rect.right() <= right + SLACK
                    })
                    .map(|r| (r.rect, r.corner_radius))
                    .collect();
                found.sort_by(|a, b| a.0.left().total_cmp(&b.0.left()));
                let side_by_side = found
                    .windows(2)
                    .all(|pair| close(pair[0].0.right(), pair[1].0.left()));
                let spans = found
                    .first()
                    .is_some_and(|(r, _)| close(r.left(), inside.left()))
                    && found.last().is_some_and(|(r, _)| close(r.right(), right));
                let rounded = found.iter().enumerate().all(|(i, (_, got))| {
                    let mut want = egui::CornerRadius::ZERO;
                    if i == 0 {
                        (want.nw, want.sw) = (first.nw, first.sw);
                    }
                    if i + 1 == columns {
                        (want.ne, want.se) = (last.ne, last.se);
                    }
                    *got == want
                });
                let right_fill = found.len() == columns && side_by_side && spans && rounded;
                (!right_fill).then(|| {
                    format!(
                        "{at}: {what} in {row:?}, {colour:?}, from {} to {right}, rounded \
                         {first:?} {last:?}: {found:?}; in that colour: {:?}",
                        inside.left(),
                        rects(harness)
                            .iter()
                            .filter(|r| r.fill == colour)
                            .map(|r| r.rect)
                            .collect::<Vec<_>>()
                    )
                })
            };

            // The frame round the table, its fill ending where the line's align says, and the
            // vertical bar inside it.
            let ends = |part: &native_theme::PartStyle| {
                let [top, right, bottom, left] = native_theme_egui::fill_insets_of(part);
                (egui::vec2(left, top), egui::vec2(right, bottom))
            };
            let (from, to) = ends(&r.list.container(table_query()));
            let filled = egui::Rect::from_min_max(framed.min + from, framed.max - to);
            let framing = rects(&harness)
                .iter()
                .filter(|r| {
                    let less = f32::from(frame.corner_radius.nw) - f32::from(r.corner_radius.nw);
                    near_rect(r.rect, filled)
                        && r.fill == frame.fill
                        && (0.0..=from.x.ceil()).contains(&less)
                })
                .count();
            if framing != 1 {
                wrong.push(format!("{at}: {framing} frames at {framed:?}"));
            }
            // the frame's line, drawn once after the table and its corners (`table::Table`)
            if !frame.stroke.is_empty() {
                let lines = rects(&harness)
                    .iter()
                    .filter(|r| {
                        // in the focused view's colour while the window has the focus
                        near_rect(r.rect, framed)
                            && r.stroke.width == drawn_width(&harness, frame.stroke.width)
                            && r.stroke.color.a() > 0
                            && r.fill.a() == 0
                            && r.corner_radius == frame.corner_radius
                    })
                    .count();
                if lines != 1 {
                    wrong.push(format!("{at}: the frame's line drawn {lines} times"));
                }
            }
            if bar > 0.0 {
                let query = native_theme::StyleQuery::new(WidgetState::UNFOCUSED_VIEW)
                    .orientation(native_theme::Orientation::Vertical);
                let (from, to) = ends(&r.scrollbar.thumb(query));
                let thumb = rects(&harness).iter().any(|r| {
                    r.fill.a() > 0
                        && close(
                            r.rect.right(),
                            inside.right() - scroll.bar_outer_margin - to.x,
                        )
                        && close(r.rect.width(), scroll.bar_width - from.x - to.x)
                        && r.rect.bottom() <= inside.bottom() + SLACK
                });
                if !thumb {
                    wrong.push(format!("{at}: no bar inside the frame {inside:?}"));
                }
                covered.insert("a bar that takes room");
            } else if !data {
                covered.insert("a bar that floats");
            }

            // The header: its fill, rounded where it meets the frame, and the line under it.
            let radius = native_theme_egui::convert::to_corner_radius(
                egui::CornerRadius::ZERO,
                inner_radius,
            );
            let square = egui::CornerRadius::ZERO;
            let nw = egui::CornerRadius {
                nw: radius.nw,
                ..square
            };
            let ne = egui::CornerRadius {
                ne: if bar > 0.0 { 0 } else { radius.ne },
                ..square
            };
            if table.header_fill.a() > 0 {
                wrong.extend(row_fill(
                    &harness,
                    "the header",
                    header,
                    table.header_fill,
                    ([nw, ne], true),
                ));
                if radius != square {
                    covered.insert("rounded corners");
                }
            }
            let segments: Vec<([egui::Pos2; 2], egui::Stroke)> = harness
                .output()
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::LineSegment { points, stroke } => Some((*points, *stroke)),
                    _ => None,
                })
                .collect();
            if !table.header_stroke.is_empty() {
                let y = header.max + 0.5 * line;
                let under = segments
                    .iter()
                    .filter(|(p, stroke)| {
                        *stroke == table.header_stroke
                            && p[0].y == p[1].y
                            && close(p[0].y, y)
                            && close(p[0].x, inside.left())
                            && close(p[1].x, right)
                    })
                    .count();
                if under != 1 {
                    wrong.push(format!("{at}: {under} lines under the header at {y}"));
                }
            }
            // The lines between the columns, in the header and in the first row: in the header
            // the line between two titles where the theme states one, no column or resize line
            // with it (`table::Look::title`, 0.8.3 E7 ruling 9)
            let separated = reads_separator(&r);
            if !between.is_empty() {
                for x in &lines_x {
                    for (y, want) in [
                        (
                            header.center(),
                            if separated { Vec::new() } else { vec![between] },
                        ),
                        (row(0).center(), vec![between]),
                    ] {
                        let found: Vec<egui::Stroke> = segments
                            .iter()
                            .filter(|(p, _)| {
                                p[0].x == p[1].x
                                    && close(p[0].x, *x)
                                    && p[0].y.min(p[1].y) <= y
                                    && y <= p[0].y.max(p[1].y)
                            })
                            .map(|(_, stroke)| *stroke)
                            .collect();
                        if found != want {
                            wrong.push(format!(
                                "{at}: the column line at {x}, {y} is {found:?}, not {want:?}"
                            ));
                        }
                    }
                }
            }

            // The second row's stripe (`table::Rows::row`, an odd `TableRow::index`).
            wrong.extend(row_fill(
                &harness,
                "the stripe",
                row(1),
                visuals.table_stripe_fill(),
                ([square, square], false),
            ));
            if !data {
                continue;
            }
            let selected = harness
                .state()
                .demo_state
                .table_selected
                .ok_or("the Data page selects no row")?;
            // the table focused: its selected row clicked again
            let selected_row = cells
                .get(selected * columns + columns - 1)
                .map(|cell| egui::Rect::from_x_y_ranges(cell.left()..=right, cell.y_range()))
                .ok_or("the selected row has no cell")?;
            click_row(&mut harness, selected_row);
            wrong.extend(row_fill(
                &harness,
                "the selected row",
                row(selected),
                visuals.table_selected_row_fill(),
                ([square, square], false),
            ));
            // The last row, neither striped nor selected at rest: under the pointer, then
            // selected.
            let rows = cells.len() / columns;
            let last = rows.checked_sub(1).ok_or("the Data table has no row")?;
            // in the last cell's empty part: its label takes the pointer from the cell under it
            let over = cells
                .last()
                .map(|cell| egui::pos2(0.5 * (cell.right() + right), cell.center().y))
                .ok_or("the Data table has no cell")?;
            harness.hover_at(over);
            harness.run_steps(3);
            // the hover is the hovered cell's alone, the last one's here, as a table's in
            // Breeze (kde-more.md K275 (1)), square
            let colour = visuals.table_hovered_row_fill();
            let cell = last_title.ok_or("the Data table has no title")?;
            let span = row(last);
            let lit: Vec<egui::Rect> = rects(&harness)
                .iter()
                .filter(|r| {
                    r.fill == colour
                        && close(r.rect.top(), span.min)
                        && close(r.rect.bottom(), span.max)
                        && r.corner_radius == square
                })
                .map(|r| r.rect)
                .collect();
            let the_cell = |r: &egui::Rect| close(r.left(), cell.left()) && close(r.right(), right);
            if colour.a() > 0 && !(lit.len() == 1 && lit.iter().all(the_cell)) {
                wrong.push(format!(
                    "{at}: the hovered cell {cell:?} to {right} in {colour:?}: {lit:?}"
                ));
            }
            // selected with the pointer gone, which would add `HOVER` to its state
            harness.remove_cursor();
            harness.state_mut().demo_state.table_selected = Some(last);
            harness.run_steps(3);
            wrong.extend(row_fill(
                &harness,
                "the selected last row",
                row(last),
                visuals.table_selected_row_fill(),
                ([square, square], false),
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let stated: Vec<&str> = covered.into_iter().collect();
    assert_eq!(
        stated,
        [
            "a bar that floats",
            "a bar that takes room",
            "column_stroke",
            "header_fill",
            "header_stroke",
            "hovered_row_fill",
            "resize_stroke",
            "rounded corners",
            "selected_row_fill",
            "stripe_fill",
        ],
        "what the three presets state of the tables' look"
    );
    Ok(())
}

/// No fade is painted over the Theme Map's rows where they run past their view: the table's rect
/// holds none of the gradients to transparent egui paints for one
/// (`egui-0.38.0/src/containers/scroll_area.rs`, `paint_fade_areas_impl`), under kde-breeze and
/// under material-3.
#[test]
fn the_theme_map_paints_no_fade_over_its_rows() -> Result<(), String> {
    for preset in ["kde-breeze", "material-3"] {
        let harness = open_page_under(Page::ThemeMap, egui::Theme::Light, preset);
        let records = harness.state().registry.records();
        let table = records
            .iter()
            .find(|r| r.info.kind == "theme map")
            .map(|r| r.whole)
            .ok_or_else(|| format!("{preset}: the table is not recorded"))?;
        let laid_out = records
            .iter()
            .filter(|r| r.info.kind == "theme map cell")
            .count();
        let all = Manifest::parse(MANIFEST)?.rows.len();
        assert!(
            laid_out < all,
            "{preset}: every row is in view, so nothing would fade"
        );
        // a fade is a rectangle's four corners from a colour to none (epaint-0.38.0
        // `Shape::gradient_rect`); the frame's corners (`table::Table`) are meshes of their own
        let fades: Vec<egui::Rect> = flat_shapes(&harness)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Mesh(mesh)
                    if mesh.vertices.len() == 4
                        && mesh
                            .vertices
                            .iter()
                            .any(|v| v.color == egui::Color32::TRANSPARENT)
                        && mesh
                            .vertices
                            .iter()
                            .any(|v| v.color != egui::Color32::TRANSPARENT) =>
                {
                    Some(mesh.calc_bounds())
                }
                _ => None,
            })
            .filter(|bounds| table.expand(1.0).contains_rect(*bounds))
            .collect();
        assert!(
            fades.is_empty(),
            "{preset}: fades at {fades:?} in {table:?}"
        );
    }
    Ok(())
}

/// Under kde-breeze, whose scroll bar takes room, the Theme Map's fills meet the frame's right
/// corners where the table's vertical bar is not shown, and so are rounded by the frame's inner
/// radius there too: in the usual window the rows overrun their view, the bar lies between the
/// cells and the frame, and the header's fill is square at its top right; in a window tall enough
/// for all the rows of the filter that shows the fewest, no bar is shown, the cells end at the
/// frame's inside, and the fill is rounded there; and back in the usual window it is square again.
/// Each is the last header cell's `Shape::Rect` in `header_fill`.
#[test]
fn the_theme_maps_right_corners_are_the_frames_where_no_bar_is_shown() -> Result<(), String> {
    use crate::info::Verdict;
    use native_theme::{ListVariant, WidgetState};
    /// egui lays a cell's edges out on its grid and the last column a tenth of a point short.
    const SLACK: f32 = 0.5;
    let close = |a: f32, b: f32| (a - b).abs() <= SLACK;
    let manifest = Manifest::parse(MANIFEST)?;
    let (count, shortest) = [
        Verdict::Direct,
        Verdict::Scoped,
        Verdict::Derived,
        Verdict::Unmappable,
    ]
    .into_iter()
    .map(|verdict| {
        let rows = manifest.rows.iter().filter(|r| r.verdict == verdict);
        (rows.count(), verdict)
    })
    .min_by_key(|(count, _)| *count)
    .ok_or("no verdict")?;

    let mut harness = open_page_under(Page::ThemeMap, egui::Theme::Light, "kde-breeze");
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("kde-breeze: no 0.8.0 theme installed")?
        .clone();
    let style = scope_style(&harness, native_theme_egui::Role::List)?;
    let fill = style.visuals.table.header_fill;
    let bar = style.spacing.scroll.allocated_width();
    let rest = native_theme::WidgetState::NONE;
    let (frame, inner_radius) = crate::pages::basic::list_frame(Some(&r), ListVariant::Table, rest);
    // the table lies inside the frame's line and its padding (`table::Table`), its corners
    // rounded by the radius less both
    let [top, right, bottom, left] = native_theme_egui::padding_of(
        &r.list
            .container(native_theme::ListQuery::from(ListVariant::Table)),
    )
    .map(Option::unwrap_or_default);
    let radius = native_theme_egui::convert::to_corner_radius(
        egui::CornerRadius::ZERO,
        (inner_radius - top.max(left)).max(0.0),
    );
    assert!(
        bar > 0.0 && radius.ne > 0 && fill.a() > 0,
        "kde-breeze's bar takes room, its frame is rounded inside and its header is filled"
    );
    let item = r.list.item_label(WidgetState::NONE);
    let row = table_row(&harness, &r, false, item.size_px)?;
    let usual = crate::WINDOW_SIZE;
    let tall = egui::vec2(usual.x, usual.y + count as f32 * row);

    harness.state_mut().demo_state.theme_map_filter = Some(shortest);
    for (window, shown) in [(usual, true), (tall, false), (usual, true)] {
        harness.set_size(window);
        harness.run_steps(8);
        let records = harness.state().registry.records();
        let inside = records
            .iter()
            .find(|r| r.info.kind == "theme map")
            .map(|r| {
                let line = r.whole.shrink(frame.stroke.width);
                egui::Rect::from_min_max(
                    line.min + egui::vec2(left, top),
                    line.max - egui::vec2(right, bottom),
                )
            })
            .ok_or("the table is not recorded")?;
        let titles: Vec<egui::Rect> = records
            .iter()
            .filter(|r| r.info.kind == "theme map header")
            .map(|r| r.whole)
            .collect();
        let cell = |title: Option<&egui::Rect>| -> Result<(egui::Rect, _), String> {
            let title = title.ok_or("the table has no header")?;
            let found: Vec<(egui::Rect, egui::CornerRadius)> = harness
                .output()
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(r) if r.fill == fill && r.rect.contains(title.center()) => {
                        Some((r.rect, r.corner_radius))
                    }
                    _ => None,
                })
                .collect();
            match found.as_slice() {
                [one] => Ok(*one),
                _ => Err(format!("{window:?}: a header cell's fills are {found:?}")),
            }
        };
        let ((first, left), (last, right)) = (cell(titles.first())?, cell(titles.last())?);
        let room = if shown { bar } else { 0.0 };
        assert!(
            close(first.left(), inside.left()) && close(last.right(), inside.right() - room),
            "{window:?}: the header spans {first:?} to {last:?} in {inside:?}, the bar's room {room}"
        );
        let rows = records
            .iter()
            .filter(|r| r.info.kind == "theme map cell")
            .count()
            / titles.len();
        assert_eq!(
            rows < count,
            shown,
            "{window:?}: {rows} rows laid out of {count}"
        );
        let square = egui::CornerRadius::ZERO;
        assert_eq!(
            left,
            egui::CornerRadius {
                nw: radius.nw,
                ..square
            },
            "{window:?}: the header's first cell"
        );
        assert_eq!(
            right,
            egui::CornerRadius {
                ne: if shown { 0 } else { radius.ne },
                ..square
            },
            "{window:?}: the header's last cell"
        );
    }
    Ok(())
}

/// The Theme Map's table keeps inside its frame's arcs where its rows overrun their view, under
/// material-3 and kde-breeze, whose bar takes room, and adwaita, whose bar floats over the cells
/// and is shown under the pointer: at rest and scrolled by one row, each of the frame's rounded
/// corners is filled outside its arc in one colour, what lies behind the table, after every fill
/// in the frame that reaches into it, as its clip shows it, and the frame's line is stroked once
/// after the four (`table::Table`); the body's view, which the bar is as tall as, ends inside
/// the frame's line and padding, and no fill ends below it. With the filter that shows the
/// fewest rows of those whose last row is striped, in a window in which they fit, the frame
/// hugs them, and its corners are still drawn over them; and back in the usual window the rows
/// overrun again.
#[test]
fn the_theme_maps_scrolled_table_keeps_inside_the_frames_corners() -> Result<(), String> {
    use crate::info::Verdict;
    use native_theme::WidgetState;
    /// egui lays a cell's edges out on its grid and the last column a tenth of a point short, and
    /// a scroll area its rows on whole pixels.
    const SLACK: f32 = 0.5;
    let close = |a: f32, b: f32| (a - b).abs() <= SLACK;
    let manifest = Manifest::parse(MANIFEST)?;
    // The body's second, fourth and following rows are striped (`table::Rows::row`, an odd
    // `TableRow::index`), so an even number of rows ends with a striped one, which reaches the
    // bottom corners: the verdict with the fewest rows, at least three, less one of them where
    // they are odd, so that the case does not hang on the manifest's counts.
    let (rows, shortest) = [
        Verdict::Direct,
        Verdict::Scoped,
        Verdict::Derived,
        Verdict::Unmappable,
    ]
    .into_iter()
    .map(|verdict| {
        let rows = manifest.rows.iter().filter(|r| r.verdict == verdict);
        (rows.count(), verdict)
    })
    .filter(|(count, _)| *count > 2)
    .min_by_key(|(count, _)| *count)
    .ok_or("no verdict has three rows")?;
    let drop_one = rows % 2 == 1;
    let count = if drop_one { rows - 1 } else { rows };

    /// In paint order, each rectangle filled inside `frame`, as its clip shows it, and each
    /// mesh of one colour inside it, at their places in the list of shapes.
    #[derive(Debug)]
    enum Drawn {
        Fill(egui::Rect),
        Corner(egui::Rect),
        Line,
    }
    fn drawn_in(harness: &Harness<'_, App>, frame: egui::Rect, line: f32) -> Vec<Drawn> {
        harness
            .output()
            .shapes
            .iter()
            .flat_map(|clipped| {
                fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
                    match shape {
                        egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
                        other => out.push(other.clone()),
                    }
                }
                let mut flat = Vec::new();
                walk(&clipped.shape, &mut flat);
                flat.into_iter().map(move |s| (s, clipped.clip_rect))
            })
            .filter_map(|(shape, clip)| match shape {
                // a blurred rectangle is a shadow's, laid round the frame, not a fill in it
                egui::Shape::Rect(r) if r.fill.a() > 0 && r.blur_width == 0.0 => {
                    let shown = r.rect.intersect(clip);
                    (shown.is_positive() && frame.expand(SLACK).contains_rect(shown))
                        .then_some(Drawn::Fill(shown))
                }
                egui::Shape::Rect(r)
                    if line > 0.0 && r.stroke.width == line && near_rect(r.rect, frame) =>
                {
                    Some(Drawn::Line)
                }
                egui::Shape::Mesh(m) => {
                    let one = m.vertices.first().map(|v| v.color)?;
                    let bounds = m.calc_bounds();
                    (m.vertices.len() > 2
                        && m.vertices.iter().all(|v| v.color == one)
                        && frame.expand(SLACK).contains_rect(bounds))
                    .then_some(Drawn::Corner(bounds))
                }
                _ => None,
            })
            .collect()
    }
    // the frame and its inside, less the line and `padding`
    let table = |harness: &Harness<'_, App>,
                 width: f32,
                 [top, right, bottom, left]: [f32; 4]|
     -> Result<(egui::Rect, egui::Rect), String> {
        let frame = table_frame(harness, "theme map")?;
        let line = frame.shrink(width);
        Ok((
            frame,
            egui::Rect::from_min_max(
                line.min + egui::vec2(left, top),
                line.max - egui::vec2(right, bottom),
            ),
        ))
    };
    let mut wrong = Vec::new();
    let mut floats = Vec::new();
    for preset in ["material-3", "kde-breeze", "adwaita"] {
        let mut harness = open_page_under(Page::ThemeMap, egui::Theme::Light, preset);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?
            .clone();
        let part = r.list.container(table_query());
        let width = native_theme_egui::stroke_width_of(&part).unwrap_or_default();
        let padding = native_theme_egui::padding_of(&part).map(Option::unwrap_or_default);
        let outer = native_theme_egui::radius_of(&part).unwrap_or_default();
        assert!(
            outer > width,
            "{preset}: the list's frame is rounded inside its line"
        );
        // the frame's corners, each the square its arc turns in
        let squares = |frame: egui::Rect| {
            let side = egui::Vec2::splat(outer);
            [
                egui::Rect::from_min_size(frame.left_top(), side),
                egui::Rect::from_min_size(frame.right_top() - egui::vec2(outer, 0.0), side),
                egui::Rect::from_min_size(frame.left_bottom() - egui::vec2(0.0, outer), side),
                egui::Rect::from_min_size(frame.right_bottom() - side, side),
            ]
        };
        // Each corner filled after every fill that reaches into its square, and the line after
        // the four.
        let corners_last = |drawn: &[Drawn], frame: egui::Rect, at: &str| -> Vec<String> {
            let mut wrong = Vec::new();
            let mut last_corner = None;
            for square in squares(frame) {
                let corner = drawn.iter().rposition(
                    |d| matches!(d, Drawn::Corner(b) if square.expand(SLACK).contains_rect(*b)),
                );
                let Some(corner) = corner else {
                    wrong.push(format!("{at}: no corner filled in {square:?}"));
                    continue;
                };
                last_corner = last_corner.max(Some(corner));
                let late = drawn.iter().skip(corner).find(
                    |d| matches!(d, Drawn::Fill(rect) if rect.intersect(square).is_positive()),
                );
                if let Some(late) = late {
                    wrong.push(format!("{at}: {late:?} after the corner in {square:?}"));
                }
            }
            if width > 0.0 {
                let line = drawn.iter().rposition(|d| matches!(d, Drawn::Line));
                if line.is_none() || line < last_corner {
                    wrong.push(format!(
                        "{at}: the frame's line is not stroked after its corners"
                    ));
                }
            }
            wrong
        };
        let style = scope_style(&harness, native_theme_egui::Role::List)?;
        let scroll = style.spacing.scroll;
        floats.push(scroll.floating);
        let header = table_row(
            &harness,
            &r,
            true,
            r.list.header_label(table_query()).size_px,
        )?;
        let row = table_row(
            &harness,
            &r,
            false,
            r.list.item_label(WidgetState::NONE).size_px,
        )?;

        // The bar: a thumb on its groove, the bar's whole room wide where it takes room.
        let (room, margin) = if scroll.floating {
            (scroll.bar_width, scroll.bar_outer_margin)
        } else {
            (scroll.allocated_width(), 0.0)
        };
        let bar = |harness: &Harness<'_, App>, inside: egui::Rect| {
            box_pairs(harness)
                .filter(|[(groove, _), (thumb, _)]| {
                    close(groove.right(), inside.right() - margin)
                        && groove.width() <= room + SLACK
                        && groove.top() > inside.top() + header - SLACK
                        && inside.expand(SLACK).contains_rect(*groove)
                        && groove.expand(SLACK).contains_rect(*thumb)
                })
                .collect::<Vec<_>>()
        };
        let (_, inside) = table(&harness, width, padding)?;
        harness.hover_at(egui::pos2(
            inside.right() - scroll.bar_outer_margin - 0.5 * scroll.bar_width,
            inside.center().y,
        ));
        harness.run_steps(30);
        let mut tops = Vec::new();
        for scrolled in [false, true] {
            if scrolled {
                // enough rows, an odd number, to move the thumb by a whole pixel
                wheel(&mut harness, egui::vec2(0.0, -11.0 * row));
                harness.run_steps(30);
            }
            let at = format!("{preset}, scrolled {scrolled}");
            let (frame, inside) = table(&harness, width, padding)?;
            let drawn = drawn_in(&harness, frame, width);
            wrong.extend(corners_last(&drawn, frame, &at));
            let parts = bar(&harness, inside);
            let [[(groove, _), (thumb, fill)]] = parts.as_slice() else {
                return Err(format!("{at}: the bar's parts are {parts:?}"));
            };
            if fill.a() == 0 {
                wrong.push(format!("{at}: the thumb is not shown"));
            }
            tops.push(thumb.top());
            if !close(groove.bottom(), inside.bottom()) {
                wrong.push(format!(
                    "{at}: the body's view ends at {}, not at {inside:?}'s bottom",
                    groove.bottom()
                ));
            }
            let lowest = drawn
                .iter()
                .filter_map(|d| match d {
                    // not the frame's own fill, round the whole inside
                    Drawn::Fill(rect)
                        if inside.intersects(*rect)
                            && !rect.contains_rect(inside.shrink(SLACK)) =>
                    {
                        Some(rect.bottom())
                    }
                    _ => None,
                })
                .fold(f32::NEG_INFINITY, f32::max);
            if lowest > groove.bottom() + SLACK {
                wrong.push(format!("{at}: a fill ends at {lowest}, below the view"));
            }
        }
        if let [rest, scrolled] = tops.as_slice()
            && scrolled <= rest
        {
            wrong.push(format!("{preset}: the wheel moved nothing: {tops:?}"));
        }

        // The rows fit, with less than a row to spare.
        harness.remove_cursor();
        if drop_one && let Ok(shown) = &mut harness.state_mut().manifest {
            let first = shown.rows.iter().position(|r| r.verdict == shortest);
            if let Some(first) = first {
                shown.rows.remove(first);
            }
        }
        harness.state_mut().demo_state.theme_map_filter = Some(shortest);
        harness.run_steps(8);
        let usual = crate::WINDOW_SIZE;
        // no grid line after the last row (`TableBody::rows`)
        let needed = header + count as f32 * row - style.visuals.table.row_stroke.width;
        let over = needed - table(&harness, width, padding)?.1.height();
        assert!(over > 0.0, "{preset}: the rows fit in the usual window");
        let tall = egui::vec2(usual.x, usual.y + over + 0.5 * row);
        for (window, fit) in [(usual, false), (tall, true), (usual, false)] {
            harness.set_size(window);
            harness.run_steps(8);
            let at = format!("{preset}, {window:?}");
            let (frame, inside) = table(&harness, width, padding)?;
            let hugs = close(inside.height(), needed);
            if hugs != fit {
                wrong.push(format!(
                    "{at}: the frame is {} tall inside, the rows {needed}",
                    inside.height()
                ));
            }
            wrong.extend(corners_last(&drawn_in(&harness, frame, width), frame, &at));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(
        floats,
        [false, false, true],
        "bars that take room, and one that floats"
    );
    Ok(())
}

/// E5 (issue #4's leftovers): a hovered, unselected row is outlined, inside the row's fill and
/// on its shape. The Basic list's first row, item 2 selected, on the 0.8.0 model: in
/// `list.highlight(HOVER).stroke` where a rule states it, kde-breeze light's 1 px line, else in
/// egui's own hovered row's, the List scope's `widgets.hovered.bg_stroke` (0.8.0 spec §10, rule 0:
/// adwaita states none), the one `Shape::Rect` so stroked inside its place, with its fill's
/// corners. The command palette's second row, the first highlighted: in the colour of
/// `list.highlight(HOVER).stroke` where a rule states one, as wide as it states, else
/// `layout.border_width`, round it on the frame egui fills it in, at that frame's place and
/// radius.
#[test]
fn a_hovered_list_row_is_outlined_where_the_theme_states_it() {
    for preset in ["kde-breeze", "adwaita"] {
        use native_theme::{PartStated, WidgetState};
        let mut harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        // The list on the 0.8.0 model: the hovered row's outline where a rule states it, else
        // egui's own hovered row's, the List scope's `widgets.hovered.bg_stroke`.
        let r = harness.state().atlas.resolved(egui::Theme::Light).cloned();
        assert!(r.is_some(), "{preset}'s 0.8.0 theme is installed");
        let Some(r) = r else { continue };
        let hover = r.list.highlight(WidgetState::HOVER);
        let stated = hover.from_state.contains(PartStated::STROKE);
        let list_outline = if stated {
            let width = native_theme_egui::stroke_width_of(&hover);
            let colour = native_theme_egui::state_stroke_color_of(&hover);
            assert_eq!(width, Some(1.0), "{preset}");
            colour.map(|c| egui::Stroke::new(1.0, c))
        } else {
            None
        };
        assert_eq!(
            stated,
            preset == "kde-breeze",
            "{preset}: which preset states the outline"
        );
        let hover_fill = crate::demo::drawn_state_fill(&hover);
        let stroked = |r: &egui::epaint::RectShape| r.stroke.width > 0.0 && r.stroke.color.a() > 0;
        let outline = native_theme_egui::state_stroke_color_of(&hover).map(|colour| {
            let width = native_theme_egui::stroke_width_of(&hover).unwrap_or(r.layout.border_width);
            egui::Stroke::new(width, colour)
        });
        assert_eq!(
            outline.is_some(),
            preset == "kde-breeze",
            "{preset}: which preset states the palette row's outline"
        );

        harness.state_mut().demo_state.basic_list = Some(1);
        harness.run_steps(SETTLE);
        let place = harness.state().registry.places()["basic.list.row_1"];
        harness.hover_at(place.center());
        harness.run_steps(3);
        let shapes: Vec<egui::epaint::RectShape> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) if place.contains_rect(r.rect) => Some(r.clone()),
                _ => None,
            })
            .collect();
        let fills: Vec<_> = shapes
            .iter()
            .filter(|r| hover_fill.is_none_or(|fill| r.fill == fill) && r.fill.a() > 0)
            .collect();
        assert_eq!(fills.len(), 1, "{preset}: the hovered row's fill");
        let lines: Vec<_> = shapes.iter().filter(|r| stroked(r)).collect();
        match list_outline {
            Some(stroke) => {
                assert_eq!(lines.len(), 1, "{preset}: the hovered row's outline");
                assert_eq!(lines[0].stroke, stroke, "{preset}");
                assert_eq!(lines[0].stroke_kind, egui::StrokeKind::Inside, "{preset}");
                assert_eq!(
                    lines[0].corner_radius, fills[0].corner_radius,
                    "{preset}: the outline on the fill's shape"
                );
            }
            None => {
                // egui's own hovered row's line, which the row's Widget Info names as egui's
                // own where egui draws one, and nothing else
                let named = harness
                    .state()
                    .registry
                    .records()
                    .iter()
                    .filter(|r| r.info.kind == "List row" && near_rect(r.rect, place))
                    .flat_map(|r| r.info.not_themeable.iter())
                    .any(|(what, note)| {
                        *what == crate::pages::basic::OWN_ROW && note.contains("stroke")
                    });
                assert!(lines.len() <= 1, "{preset}: {lines:?}");
                assert_eq!(
                    lines.len() == 1,
                    named,
                    "{preset}: egui's own outline {lines:?}, named in Widget Info {named}"
                );
            }
        }

        open_palette(&mut harness);
        let row = harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == "palette row")
            .nth(1)
            .map(|r| r.rect)
            .expect("a second palette row");
        assert_eq!(
            palette_selected(&harness),
            vec![0],
            "the first row is highlighted"
        );
        harness.hover_at(row.center());
        harness.run_steps(3);
        // Every rectangle so stroked in the pass, and egui's own frame of the row: the fill
        // the hovered `selectable_label` paints at the outline's place, with its radius.
        let shapes: Vec<egui::epaint::RectShape> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) => Some(r.clone()),
                _ => None,
            })
            .collect();
        let lines: Vec<_> = shapes
            .iter()
            .filter(|r| outline.is_some_and(|stroke| r.stroke == stroke))
            .collect();
        match outline {
            Some(_) => {
                assert_eq!(
                    lines.len(),
                    1,
                    "{preset}: the hovered palette row's outline"
                );
                let line = lines[0];
                assert_eq!(line.stroke_kind, egui::StrokeKind::Inside, "{preset}");
                assert!(
                    line.rect.contains_rect(row),
                    "{preset}: {:?} round the row {row:?}",
                    line.rect
                );
                assert!(
                    shapes.iter().any(|r| r.fill.a() > 0
                        && near_rect(r.rect, line.rect)
                        && r.corner_radius == line.corner_radius),
                    "{preset}: the outline on the row's frame"
                );
            }
            None => {
                // the row's frame, the smallest filled rectangle round the row, egui's own: no
                // line lies on it but the stroke egui draws with that fill
                let frame = shapes
                    .iter()
                    .filter(|r| r.fill.a() > 0 && r.rect.contains_rect(row))
                    .min_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
                    .map(|r| r.rect)
                    .expect("egui's frame of the hovered row");
                let others: Vec<_> = shapes
                    .iter()
                    .filter(|r| stroked(r) && r.fill.a() == 0 && near_rect(r.rect, frame))
                    .collect();
                assert!(others.is_empty(), "{preset}: {others:?}");
            }
        }
    }
}

/// E5: a hovered row the list's view cuts keeps its outline on its fill's shape: under
/// kde-breeze light, on the 0.8.0 model, the first row scrolled partly out at the top, its
/// highlight rounded by `list.highlight(HOVER).corners` and cut by the view, as Breeze clips a
/// row to the view, draws no line along the view's edge and no line pixel outside the fill's
/// arcs.
/// Both shapes are tessellated as epaint draws them, each clipped to its clip rectangle, and
/// sampled at every pixel's centre of the fill: the line covers no pixel more than the fill does.
#[test]
fn a_hovered_row_cut_by_the_list_view_is_outlined_on_its_fill() {
    /// How much of the pixel at `p` the meshes of `shape` cover: the largest vertex alpha
    /// interpolated over the triangles holding `p`, over the shape's own alpha; 0 outside its
    /// clip rectangle.
    fn coverage(
        ctx: &egui::Context,
        shape: &egui::epaint::ClippedShape,
        alpha: u8,
        p: egui::Pos2,
    ) -> f32 {
        let ppp = ctx.pixels_per_point();
        let mut most: f32 = 0.0;
        for clipped in ctx.tessellate(vec![shape.clone()], ppp) {
            let egui::epaint::Primitive::Mesh(mesh) = clipped.primitive else {
                continue;
            };
            if !clipped.clip_rect.contains(p) {
                continue;
            }
            for tri in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = tri.map(|i| mesh.vertices[i as usize]);
                let d =
                    (b.pos - a.pos).x * (c.pos - a.pos).y - (c.pos - a.pos).x * (b.pos - a.pos).y;
                if d.abs() < f32::EPSILON {
                    continue;
                }
                let u = ((b.pos - p).x * (c.pos - p).y - (c.pos - p).x * (b.pos - p).y) / d;
                let v = ((c.pos - p).x * (a.pos - p).y - (a.pos - p).x * (c.pos - p).y) / d;
                let w = 1.0 - u - v;
                if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                    let a_of = |vx: egui::epaint::Vertex| f32::from(vx.color.a());
                    most = most.max((u * a_of(a) + v * a_of(b) + w * a_of(c)) / f32::from(alpha));
                }
            }
        }
        most
    }
    use crate::demo::drawn_state_fill;
    use native_theme::WidgetState;
    use native_theme_egui::{state_stroke_color_of, stroke_width_of};
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    let r = harness.state().atlas.resolved(egui::Theme::Light).cloned();
    assert!(r.is_some(), "kde-breeze's 0.8.0 theme is installed");
    let Some(r) = r else { return };
    let hover = r.list.highlight(WidgetState::HOVER);
    let parts = (
        stroke_width_of(&hover),
        state_stroke_color_of(&hover),
        drawn_state_fill(&hover),
    );
    assert!(
        parts.0.is_some() && parts.1.is_some() && parts.2.is_some(),
        "kde-breeze fills and outlines a hovered row: {parts:?}"
    );
    let (Some(width), Some(edge), Some(hover_fill)) = parts else {
        return;
    };
    let outline = egui::Stroke::new(width, edge);
    harness.state_mut().demo_state.basic_list = Some(1);
    harness.run_steps(SETTLE);
    let place = harness.state().registry.places()["basic.list.row_1"];
    harness.hover_at(place.center());
    harness.run_steps(SETTLE);
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -(place.height() / 3.0).round()),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(3 * SETTLE);
    let row = harness.state().registry.places()["basic.list.row_1"];
    harness.hover_at(egui::pos2(row.center().x, row.bottom() - 2.0));
    harness.run_steps(SETTLE);
    let shapes = harness.output().shapes.clone();
    let fills: Vec<_> = shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.fill == hover_fill && r.rect.intersects(row) => Some((s, r)),
            _ => None,
        })
        .collect();
    assert_eq!(fills.len(), 1, "the hovered row's fill");
    let (fill_shape, fill) = fills[0];
    assert!(
        fill.rect.top() > row.top() && fill.rect.top() < row.bottom(),
        "the first row cut at the top: {:?} of {row:?}",
        fill.rect
    );
    assert!(
        fill.corner_radius.nw > 0,
        "the cut row's fill is rounded where it meets the frame"
    );
    let lines: Vec<_> = shapes
        .iter()
        .filter(|s| {
            matches!(&s.shape, egui::Shape::Rect(r)
                if r.stroke == outline && r.rect.intersects(row))
        })
        .collect();
    assert_eq!(lines.len(), 1, "the hovered row's outline");
    let ctx = harness.ctx.clone();
    let ppp = ctx.pixels_per_point();
    let fill_alpha = hover_fill.a();
    let mut drawn = 0;
    let mut outside = Vec::new();
    let (x0, x1) = (
        (fill.rect.left() * ppp).floor() as i32,
        (fill.rect.right() * ppp).ceil() as i32,
    );
    let (y0, y1) = (
        (fill.rect.top() * ppp).floor() as i32,
        (fill.rect.bottom() * ppp).ceil() as i32,
    );
    for y in y0..y1 {
        for x in x0..x1 {
            let p = egui::pos2((x as f32 + 0.5) / ppp, (y as f32 + 0.5) / ppp);
            let line = coverage(&ctx, lines[0], outline.color.a(), p);
            if line > 0.0 {
                drawn += 1;
            }
            let under = coverage(&ctx, fill_shape, fill_alpha, p);
            if line > under + 0.1 {
                outside.push((p, line, under));
            }
        }
    }
    assert!(drawn > 0, "the outline is drawn");
    assert!(
        outside.is_empty(),
        "line pixels outside the fill: {outside:?}"
    );
    let top_line = (x0..x1)
        .map(|x| egui::pos2((x as f32 + 0.5) / ppp, fill.rect.top() + 0.5 / ppp))
        .filter(|p| p.x > fill.rect.left() + 2.0 * fill.corner_radius.nw as f32)
        .filter(|p| p.x < fill.rect.right() - 2.0 * fill.corner_radius.ne as f32)
        .filter(|p| coverage(&ctx, lines[0], outline.color.a(), *p) > 0.0)
        .count();
    assert_eq!(top_line, 0, "no line along the view's edge");
}

/// E3 (issue #4's leftovers): the menu bar is filled with the installed 0.8.0 theme's
/// `menu_bar.bar(NONE).fill` (`chrome::menu_panel`; kde-breeze light #dee0e2, Breeze's tools
/// area, docs/platform-facts.md §2.13), not the window's, and the title of the open menu takes
/// the bar's open fill (`menu_bar.item(OPEN).fill`) with the pointer off it, where
/// `chrome::menu_bar` swaps `widgets.open` in; a closed title is not so filled. Under
/// kde-breeze with the bar's fill patched to magenta, which the unpatched
/// `menu_bar.bar(NONE).fill` is not, the bar is filled in magenta.
#[test]
fn the_menu_bar_takes_the_toolbar_fill_and_its_open_title_the_open_fill() -> Result<(), String> {
    on_a_large_stack(menu_bar_takes_the_toolbar_fill_and_its_open_title_the_open_fill)
}

/// `body` on a thread of 16 MiB, as [`the_least_sizes_are_the_08_themes`]: one that holds several
/// harnesses overflowed the 2 MiB a test thread gets by default (SIGABRT, 2026-12-16).
fn on_a_large_stack(body: fn() -> Result<(), String>) -> Result<(), String> {
    const STACK: usize = 16 * 1024 * 1024;
    let body = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(body)
        .map_err(|e| format!("the test thread did not start: {e}"))?;
    match body.join() {
        Ok(result) => result,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

/// [`the_menu_bar_takes_the_toolbar_fill_and_its_open_title_the_open_fill`]'s body.
fn menu_bar_takes_the_toolbar_fill_and_its_open_title_the_open_fill() -> Result<(), String> {
    use crate::demo::{drawn_fill, drawn_state_fill};
    use native_theme::{MenuBarRule, Paint, PartPatch, ThemePatch, WidgetState};
    fn check(harness: &mut Harness<'static, App>, want: egui::Color32) -> Result<(), String> {
        harness.state_mut().open_menu = Some("theme".to_string());
        harness.run_steps(4);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or("no 0.8.0 theme installed")?;
        let open = drawn_state_fill(&r.menu_bar.item(WidgetState::OPEN))
            .ok_or("kde-breeze states no open title fill")?;
        let rects: Vec<egui::epaint::RectShape> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) => Some(r.clone()),
                _ => None,
            })
            .collect();
        let bar = place_of(harness, "chrome.menu_bar");
        assert!(
            rects
                .iter()
                .any(|r| near_rect(r.rect, bar) && r.fill == want),
            "the menu bar's fill {want:?} at {bar:?}"
        );
        let filled = |id: &str| {
            let title = place_of(harness, id);
            rects
                .iter()
                .any(|r| r.rect.contains(title.center()) && r.fill == open)
        };
        assert!(filled("chrome.menu_bar.theme"), "the open title's fill");
        assert!(
            !filled("chrome.menu_bar.file"),
            "a closed title is not filled"
        );
        Ok(())
    }
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?;
    let fill =
        drawn_fill(&r.menu_bar.bar(WidgetState::NONE)).ok_or("kde-breeze states no bar fill")?;
    assert_eq!(fill, egui::Color32::from_rgb(0xde, 0xe0, 0xe2));
    assert_ne!(
        fill,
        harness.ctx.style_of(egui::Theme::Light).visuals.panel_fill
    );
    check(&mut harness, fill)?;
    let magenta = native_theme::Color::from_srgb8(255, 0, 255, 255);
    let (mut harness, _) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |_| {
        Some(
            ThemePatch::new()
                .menu_bar(MenuBarRule::new().bar(PartPatch::new().fill(Paint::Solid(magenta)))),
        )
    })?;
    assert_ne!(
        fill,
        egui::Color32::from_rgb(255, 0, 255),
        "the unpatched menu_bar.bar(NONE).fill is the patched fill, so the patch proves nothing"
    );
    check(&mut harness, egui::Color32::from_rgb(255, 0, 255))
}

/// S10 (E4's geometry; the 0.8.3 spec's E3 Frame): the open Theme menu's popup, framed by the
/// `Role::Menu` cell of the installed 0.8.0 theme, insets its first item by
/// `menu.panel(NONE).padding` on each side the theme states it, else by
/// `popover.panel.padding`, inside the popup's line, `menu.panel(NONE)`'s stroke where the
/// theme states it, else `popover.panel`'s: kde-breeze light 3 + 1 from the frame's edge on
/// the top and the left; adwaita states no menu panel padding, and its item lies
/// `popover.panel.padding` inside the line. Under kde-breeze with the menu panel's stroke
/// patched to magenta and its padding to twice the preset's, which the
/// unpatched `menu.panel(NONE)` stroke colour and padding are not, the frame is drawn in the
/// patched line and the item lies twice as far inside it. The frame is the `Shape::Rect` egui
/// paints for `Frame::popup` (`epaint::StrokeKind::Inside` on its outer rectangle,
/// `egui-0.37.0/src/containers/frame.rs:468-476`), in `menu.panel(NONE)`'s fill and line.
#[test]
fn the_open_menu_insets_its_first_item_by_the_panel_padding() -> Result<(), String> {
    use crate::demo::drawn_fill;
    use native_theme::{
        Color, Edges, MenuRule, PartPatch, ResolvedTheme, Stroke, ThemePatch, WidgetState,
    };
    use native_theme_egui::{padding_of, stroke_color_of, stroke_width_of};
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::epaint::RectShape>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            egui::Shape::Rect(r) => out.push(r.clone()),
            _ => {}
        }
    }
    // the first item's distance from the popup frame's edge, and the distance `r` puts it at:
    // the menu panel's padding where stated, else the popover's, with the menu panel's line
    // where stated, else the popover's
    fn inset(
        harness: &mut Harness<'static, App>,
        r: &ResolvedTheme,
        preset: &str,
    ) -> Result<(egui::Vec2, egui::Vec2), String> {
        harness.state_mut().open_menu = Some("theme".to_string());
        harness.run_steps(SETTLE);
        let panel = &r.popover.panel;
        let own = r.menu.panel(WidgetState::NONE);
        let line = egui::Stroke::new(
            stroke_width_of(&own)
                .or(stroke_width_of(panel))
                .ok_or(format!(
                    "{preset} states no menu or popover panel stroke width"
                ))?,
            stroke_color_of(&own)
                .or(stroke_color_of(panel))
                .ok_or(format!("{preset} states no menu or popover panel stroke"))?,
        );
        let fill = drawn_fill(&r.menu.panel(WidgetState::NONE))
            .ok_or(format!("{preset} states no menu.panel(NONE).fill"))?;
        let item = place_of(harness, "chrome.menu.theme.reload");
        let mut rects = Vec::new();
        harness
            .output()
            .shapes
            .iter()
            .for_each(|clipped| walk(&clipped.shape, &mut rects));
        let frames: Vec<_> = rects
            .iter()
            .filter(|f| {
                f.stroke == line
                    && f.fill == fill
                    && f.stroke_kind == egui::StrokeKind::Inside
                    && f.rect.contains_rect(item)
            })
            .collect();
        let [frame] = frames.as_slice() else {
            let round: Vec<_> = rects
                .iter()
                .filter(|f| f.rect.contains_rect(item))
                .map(|f| (f.rect, f.stroke, f.fill, f.stroke_kind))
                .collect();
            return Err(format!(
                "{preset}: {} popup frames round {item:?} in {line:?} and {fill:?}; the \
                 rectangles round it: {round:?}",
                frames.len()
            ));
        };
        let (menu, popover) = (
            padding_of(&r.menu.panel(WidgetState::NONE)),
            padding_of(panel),
        );
        let side = |i: usize, name: &str| -> Result<f32, String> {
            let stated = menu.get(i).copied().flatten();
            let fallback = popover.get(i).copied().flatten();
            stated
                .or(fallback)
                .map(|v| v + line.width)
                .ok_or(format!("{preset} states no padding on the {name}"))
        };
        Ok((
            item.min - frame.rect.min,
            egui::vec2(side(3, "left")?, side(0, "top")?),
        ))
    }
    for preset in ["kde-breeze", "adwaita"] {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or(format!("{preset}: no 0.8.0 theme installed"))?
            .clone();
        let menu = padding_of(&r.menu.panel(WidgetState::NONE));
        if preset == "kde-breeze" {
            assert_eq!(menu, [Some(3.0); 4], "{preset}: menu.panel(NONE).padding");
            assert_eq!(stroke_width_of(&r.popover.panel), Some(1.0));
        } else {
            assert_eq!(menu, [None; 4], "{preset} states no menu panel padding");
        }
        let (inset, want) = inset(&mut harness, &r, preset)?;
        assert!(
            near(inset.x, want.x) && near(inset.y, want.y),
            "{preset}: the first item {inset:?} from the frame's edge, want {want:?}"
        );
    }
    let (mut harness, r) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |r| {
        let [Some(top), Some(right), Some(bottom), Some(left)] =
            padding_of(&r.menu.panel(WidgetState::NONE))
        else {
            return None;
        };
        let width = stroke_width_of(&r.menu.panel(WidgetState::NONE))?;
        Some(
            ThemePatch::new().menu(
                MenuRule::new().panel(
                    PartPatch::new()
                        .stroke(Stroke::uniform(width, Color::new(1.0, 0.0, 1.0, 1.0)))
                        .padding(Edges::new(2.0 * top, 2.0 * right, 2.0 * bottom, 2.0 * left)),
                ),
            ),
        )
    })?;
    let plain = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    let old = plain
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?;
    let patched = stroke_color_of(&r.menu.panel(WidgetState::NONE));
    assert_ne!(
        patched,
        stroke_color_of(&old.menu.panel(WidgetState::NONE)),
        "the patched menu panel stroke is the unpatched menu.panel(NONE)'s, so the patch proves \
         nothing"
    );
    let menu = padding_of(&r.menu.panel(WidgetState::NONE));
    assert_eq!(menu, [Some(6.0); 4], "the patched menu.panel(NONE).padding");
    assert_ne!(
        padding_of(&old.menu.panel(WidgetState::NONE)),
        menu,
        "the unpatched menu.panel(NONE).padding is the patched one"
    );
    let (inset, want) = inset(&mut harness, &r, "patched kde-breeze")?;
    assert!(
        near(inset.x, want.x) && near(inset.y, want.y),
        "patched kde-breeze: the first item {inset:?} from the frame's edge, want {want:?}"
    );
    Ok(())
}

/// E7 (issue #4's leftovers): the Basic table's line under the header and its column line over
/// the header take a table's `list.header_separator` fill where the theme states it, the column line over
/// the rows `list.grid_color`: kde-breeze light's Breeze `WindowText` at `frameContrast`,
/// #23262933 (docs/platform-facts.md §2.15), laid once over the header's fill; adwaita states
/// none, and every line is the grid's.
#[test]
fn the_table_headers_lines_take_the_header_separator_colour() {
    use native_theme::ListVariant;
    for preset in ["kde-breeze", "adwaita"] {
        let harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let r = harness.state().atlas.resolved(egui::Theme::Light).cloned();
        assert!(r.is_some(), "{preset}'s 0.8.0 theme is installed");
        let Some(r) = r else { continue };
        let grid = native_theme_egui::to_color32(r.list.grid_color);
        let stated = crate::demo::drawn_fill(
            &r.list
                .header_separator(native_theme::ListQuery::from(ListVariant::Table)),
        );
        let head = if preset == "kde-breeze" {
            assert_eq!(
                stated,
                Some(egui::Color32::from_rgba_unmultiplied(
                    0x23, 0x26, 0x29, 0x33
                ))
            );
            stated.unwrap_or(grid)
        } else {
            assert_eq!(stated, None, "{preset}");
            grid
        };
        let header = place_of(&harness, "basic.table.header");
        let row = place_of(&harness, "basic.table.row_1");
        let segments: Vec<([egui::Pos2; 2], egui::Stroke)> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::LineSegment { points, stroke } => Some((*points, *stroke)),
                _ => None,
            })
            .collect();
        let under_header: Vec<_> = segments
            .iter()
            .filter(|(p, _)| {
                p[0].y == p[1].y
                    && (p[0].y - header.bottom()).abs() < 1.0
                    && near(p[0].x.min(p[1].x), header.left())
                    && near(p[0].x.max(p[1].x), header.right())
            })
            .collect();
        assert_eq!(under_header.len(), 1, "{preset}: the line under the header");
        assert_eq!(
            under_header[0].1.color, head,
            "{preset}: the line under the header"
        );
        // a column line egui_extras draws as a segment, a line between two titles
        // `table::Look::title` fills as a rectangle as wide as the line
        let thin: Vec<(egui::Rect, egui::Color32)> = flat_shapes(&harness)
            .into_iter()
            .filter_map(|s| match s {
                egui::Shape::Rect(s)
                    if s.fill.a() > 0 && s.rect.width() <= r.separator.thickness + 1e-3 =>
                {
                    Some((s.rect, s.fill))
                }
                _ => None,
            })
            .collect();
        let column = |y: f32| -> Vec<egui::Color32> {
            segments
                .iter()
                .filter(|(p, s)| {
                    p[0].x == p[1].x
                        && s.color.a() > 0
                        && p[0].y.min(p[1].y) <= y
                        && y <= p[0].y.max(p[1].y)
                        && header.x_range().contains(p[0].x)
                })
                .map(|(_, s)| s.color)
                .chain(
                    thin.iter()
                        .filter(|(rect, _)| {
                            rect.y_range().contains(y) && header.x_range().contains(rect.center().x)
                        })
                        .map(|(_, fill)| *fill),
                )
                .collect()
        };
        assert_eq!(
            column(header.center().y),
            vec![head],
            "{preset}: the column line over the header"
        );
        assert_eq!(
            column(row.center().y),
            vec![grid],
            "{preset}: the column line over the rows"
        );
    }
}

/// A table header section's fill (`table::Look::title`, decision 19 and 7.H.1 of
/// `docs/archive/todo_v0.7.2_kde-open-items-steps6-7-spec.md`), on the 0.8.0 model: kde-breeze
/// light states its hovered section's fill, `list.header(HOVER)`, which also answers the
/// pressed query, so the page's pressed section
/// (`the_basic_list_and_table_fills_keep_inside_the_frames_corners`) does not tell them apart.
/// The Basic table holds a selected row, so each of its sections is asked `SELECTED` too, as
/// Qt's table draws a section over a selected cell (0.8.3 E7, CA 10). Patched with a fill of
/// its own for `PRESSED`, which the query `HOVER | PRESSED | SELECTED` takes, `HOVER` and
/// `PRESSED` of one exclusive group (0.8.0 spec §3's evaluation, step 1), and differs from the
/// hovered one, the Basic table's first section drawn pressed takes it, hovered keeps its own,
/// and at rest takes `list.header(SELECTED)`'s, which kde-breeze states. A section at rest in
/// a table with no selected row is the widget crate's
/// `a_titles_section_lies_over_the_header_fill`; egui's own header without an installed
/// 0.8.0 theme its `without_an_atlas_the_table_is_egui_extras_own`.
#[test]
fn a_header_section_takes_the_pressed_fill_else_the_hovered_one() -> Result<(), String> {
    use native_theme::{ListRule, ListVariant, Paint, PartPatch, ThemePatch, WidgetState};

    let (harness, r) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |r| {
        Some(
            ThemePatch::new().list(
                ListRule::new()
                    .states(WidgetState::PRESSED)
                    .header(PartPatch::new().fill(Paint::Solid(r.colors.window.border?))),
            ),
        )
    })?;
    let table = |state: WidgetState| {
        let q = native_theme::ListQuery::new(state).variant(native_theme::ListKind {
            variant: ListVariant::Table,
            alternate: false,
        });
        crate::demo::drawn_state_fill(&r.list.header(q))
    };
    let selected = WidgetState::SELECTED;
    let rest = table(selected);
    let hovered = table(WidgetState::HOVER.union(selected));
    let pressed = table(
        WidgetState::HOVER
            .union(WidgetState::PRESSED)
            .union(selected),
    );
    let border = r.colors.window.border.map(native_theme_egui::to_color32);
    if rest.is_none() || hovered.is_none() || pressed != border || hovered == pressed {
        return Err(format!(
            "kde-breeze states the selected section {rest:?}, the hovered one {hovered:?}, the \
             patched pressed one {pressed:?}, want the window border {border:?} and two fills"
        ));
    }
    let mut harness = harness;
    let place = harness.state().registry.places()["basic.table.header.name"];
    // the section fills its title's box down through the header's line, which lies over it
    // (kde-more.md K218)
    let place = place.with_max_y(place.max.y + list_table(&harness)?.header_stroke.width);
    let section = |harness: &Harness<'_, App>| -> Vec<egui::Color32> {
        flat_shapes(harness)
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Rect(r)
                    if near_rect(r.rect, place)
                        && [rest, hovered, pressed].contains(&Some(r.fill)) =>
                {
                    Some(r.fill)
                }
                _ => None,
            })
            .collect()
    };
    assert_eq!(section(&harness), Vec::from_iter(rest), "at rest");
    harness.hover_at(place.center());
    harness.run_steps(3);
    assert_eq!(section(&harness), Vec::from_iter(hovered), "hovered");
    harness.drag_at(place.center());
    harness.run_steps(3);
    assert_eq!(section(&harness), Vec::from_iter(pressed), "pressed");
    harness.drop_at(place.center());
    harness.run_steps(3);
    Ok(())
}

/// The Basic list's and table's rows are drawn as the spec's list `row`, then `highlight` over
/// it (0.8.0 spec §5, "The list's `row` and `highlight`"): no bundled preset states a fill for a
/// row that is not an alternate one (each states the alternate stripe alone, and neither the list
/// nor the table is striped), so kde-breeze light is patched with one, the window border, for
/// the rows that are not alternate ones. Each visible list row and each table row is then
/// filled in it across its whole place, and the selected one's highlight fill is painted after
/// it, over it; the stripe stays the preset's.
#[test]
fn a_list_row_is_filled_in_its_stated_fill_under_its_highlight() -> Result<(), String> {
    use crate::demo::{drawn_fill, drawn_state_fill};
    use crate::pages::basic::{LIST_VISIBLE, TABLE_ROWS, TABLE_SELECTED};
    use native_theme::{
        ListKind, ListQuery, ListRule, ListVariant, Paint, PartPatch, Preset, Theme, ThemeContext,
        ThemePatch, WidgetState,
    };

    let row_of = |r: &native_theme::ResolvedTheme, alternate: bool| {
        let q = ListQuery::new(WidgetState::NONE).variant(ListKind {
            variant: ListVariant::Plain,
            alternate,
        });
        drawn_fill(&r.list.row(q))
    };
    let own = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    if row_of(&own, false).is_some() || row_of(&own, true).is_none() {
        return Err(
            "kde-breeze states a fill for a plain row, or no stripe: the patch \
                    proves nothing"
                .to_owned(),
        );
    }
    let (mut harness, r) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |r| {
        Some(
            ThemePatch::new().list(
                ListRule::new()
                    .alternate(false)
                    .row(PartPatch::new().fill(Paint::Solid(r.colors.window.border?))),
            ),
        )
    })?;
    let border = r.colors.window.border.map(native_theme_egui::to_color32);
    let fill = row_of(&r, false);
    if fill.is_none() || fill != border || row_of(&r, true) != row_of(&own, true) {
        return Err(format!(
            "the patched plain row's fill {fill:?} is not the window border {border:?}, or \
             the stripe changed"
        ));
    }
    harness.run_steps(SETTLE);
    let row = place_of(&harness, &format!("basic.table.row_{}", TABLE_SELECTED + 1));
    click_row(&mut harness, row);
    let selected_list = harness.state().demo_state.basic_list;
    let mut rows: Vec<(String, bool, ListVariant)> = (0..LIST_VISIBLE)
        .map(|i| {
            (
                format!("basic.list.row_{}", i + 1),
                Some(i) == selected_list,
                ListVariant::Plain,
            )
        })
        .collect();
    rows.extend((0..TABLE_ROWS.len()).map(|i| {
        (
            format!("basic.table.row_{}", i + 1),
            i == TABLE_SELECTED,
            ListVariant::Table,
        )
    }));
    let shapes: Vec<egui::epaint::RectShape> = flat_shapes(&harness)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(r) => Some(r),
            _ => None,
        })
        .collect();
    for (id, selected, variant) in rows {
        let place = harness.state().registry.places()[&id];
        let at = |colour: Option<egui::Color32>| {
            shapes.iter().position(|s| {
                Some(s.fill) == colour && place.contains_rect(s.rect) && s.rect.is_positive()
            })
        };
        let under = shapes
            .iter()
            .position(|s| Some(s.fill) == fill && near_rect(s.rect, place));
        assert!(
            under.is_some(),
            "{id}: not filled in the row's fill across its place"
        );
        if selected {
            // the table's row was clicked: the table holds the focus, the list lacks it (D38)
            let view = match variant {
                ListVariant::Table => WidgetState::NONE,
                _ => WidgetState::UNFOCUSED_VIEW,
            };
            let q = ListQuery::new(WidgetState::SELECTED.union(view)).variant(ListKind {
                variant,
                alternate: false,
            });
            let lit = drawn_state_fill(&r.list.highlight(q));
            assert!(
                lit.is_some() && lit != fill,
                "{id}: kde-breeze states the highlight"
            );
            let over = at(lit);
            assert!(
                over.is_some() && over > under,
                "{id}: the highlight {over:?} is not painted over the row {under:?}"
            );
        }
    }
    Ok(())
}

/// The swap of `docs/archive/todo_v0.7.2_kde-open-items-steps6-7-spec.md` 7.H.2, on the 0.8.0
/// model: a selected list or table row is asked with `UNFOCUSED_VIEW` while the window is not
/// active (0.8.0 spec §5, the list's `highlight`), a table's whose row was clicked. A pass with `RawInput::focused` false, which
/// egui_kittest otherwise keeps true, paints the table's and the list's selected rows under
/// kde-breeze light in `list.highlight(SELECTED | UNFOCUSED_VIEW).fill` lettered
/// `list.item_label(SELECTED | UNFOCUSED_VIEW).color`, which differ from the focused pair; a
/// focused pass again in `SELECTED`'s, each of the list's or the table's variant, only in the
/// view whose row was clicked last: the other lacks the focus, and its selected row keeps the
/// unfocused pair (D38). Each fill is the one filled rectangle inside its row's place, the
/// highlight inset by its margin.
#[test]
fn a_selected_row_takes_the_unfocused_pair_while_the_window_is_not_active() {
    use crate::demo::drawn_state_fill;
    use crate::pages::basic::TABLE_SELECTED;
    use native_theme::{ListKind, ListQuery, ListVariant, WidgetState};
    use native_theme_egui::state_text_color_of;

    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    let r = harness.state().atlas.resolved(egui::Theme::Light).cloned();
    assert!(r.is_some(), "kde-breeze's 0.8.0 theme is installed");
    let Some(r) = r else { return };
    let pair = |variant: ListVariant, state: WidgetState| {
        let q = ListQuery::new(state).variant(ListKind {
            variant,
            alternate: false,
        });
        (
            drawn_state_fill(&r.list.highlight(q)),
            state_text_color_of(&r.list.item_label(q)),
        )
    };
    let unfocused = WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW);
    for variant in [ListVariant::Plain, ListVariant::Table] {
        let (lit, dim) = (
            pair(variant, WidgetState::SELECTED),
            pair(variant, unfocused),
        );
        assert!(
            lit.0.is_some() && lit.1.is_some() && dim.0.is_some() && dim.1.is_some(),
            "kde-breeze states both pairs: {lit:?} {dim:?}"
        );
        assert_ne!(lit, dim, "{variant:?}: the unfocused pair differs");
    }
    let listed = harness.state().demo_state.basic_list;
    let listed = listed.map(|i| (format!("basic.list.row_{}", i + 1), ListVariant::Plain));
    assert!(listed.is_some(), "a list row is selected at the start");
    let table = (
        format!("basic.table.row_{}", TABLE_SELECTED + 1),
        ListVariant::Table,
    );
    let rows: Vec<(String, ListVariant)> = std::iter::once(table).chain(listed).collect();
    let painted = |harness: &Harness<'_, App>, id: &str| {
        let place = harness.state().registry.places()[id];
        let shapes = flat_shapes(harness);
        let fills: Vec<egui::Color32> = shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(r) if place.contains_rect(r.rect) && r.fill.a() > 0 => {
                    Some(r.fill)
                }
                _ => None,
            })
            .collect();
        let inks: Vec<egui::Color32> = shapes
            .iter()
            .filter_map(|shape| match shape {
                // a label's ink is its shape's where the galley leaves it to the painter
                egui::Shape::Text(t) if place.contains(t.pos) => {
                    t.galley.job.sections.first().map(|s| {
                        t.override_text_color.unwrap_or(
                            if s.format.color == egui::Color32::PLACEHOLDER {
                                t.fallback_color
                            } else {
                                s.format.color
                            },
                        )
                    })
                }
                _ => None,
            })
            .collect();
        (fills, inks)
    };
    // the table's row clicked, then the list's selected one: the view clicked holds the focus,
    // and only its selected row is lit in an active window (D38)
    for holder in 0..rows.len() {
        let row = place_of(&harness, &rows[holder].0);
        click_row(&mut harness, row);
        for focused in [false, true] {
            harness.input_mut().focused = focused;
            harness.run_steps(3);
            for (n, (id, variant)) in rows.iter().enumerate() {
                let state = if focused && n == holder {
                    WidgetState::SELECTED
                } else {
                    unfocused
                };
                let (fill, ink) = pair(*variant, state);
                let (fills, inks) = painted(&harness, id);
                assert_eq!(
                    fills,
                    Vec::from_iter(fill),
                    "{id}, focused {focused}, {} clicked: its fill",
                    rows[holder].0
                );
                let ink = ink.unwrap_or_default();
                assert!(
                    !inks.is_empty() && inks.iter().all(|c| *c == ink),
                    "{id}, focused {focused}, {} clicked: its text {inks:?}",
                    rows[holder].0
                );
            }
        }
    }
}

/// M9-150's class in egui: a stated row height holds its text at every text scale, as gpui's
/// list and menu rows do (`geometry::list_item`, `geometry::menu_item`: the stated height at a
/// factor of 1 or less, a minimum around the drawn text and padding above it) and as the iced
/// showcase's Basic list and window menu rows do. At 1 the Basic list's rows are
/// the installed 0.8.0 theme's `list.row(NONE).min_size[1]`, and
/// the window's menu rows the installed 0.8.0 theme's `menu.item(NONE).min_size[1]` (adwaita,
/// macos-monterey, material-3), macos-monterey's 22 px row too, whose 17.33 px menu font's line
/// box and stated 3 + 3 padding overrun it: the connector narrows the padding to fit
/// (`style::roles::fit_row_padding`), where egui's `Button`, which takes the stated height as
/// its least (`interact_size.y`), drew the row 27 tall; at 1.5 and 1.75 each is the
/// stated height or the line box of its font at its scaled size and line height, rounded up,
/// plus its padding (`list.row(NONE).padding`, the menu's button padding), whichever is more,
/// computed from the 0.8.0 theme at test time ([`rule`], its sizes scaled already): 1.75 puts macos-monterey's menu line box at 36.09, which
/// egui's own growth would leave a pixel short of the rounded-up 37.
#[test]
fn stated_list_and_menu_rows_hold_their_text_at_every_text_scale() -> Result<(), String> {
    use native_theme::WidgetState;
    use native_theme_egui::{padding_of, stroke_width_of};
    let mut faults = Vec::new();
    let mut seen = (0, 0);
    for (preset, factor) in ["adwaita", "macos-monterey", "material-3"]
        .into_iter()
        .flat_map(|preset| [(preset, 1.0), (preset, 1.5), (preset, 1.75)])
    {
        let mut harness = open_page_scaled(Page::Basic, preset, factor);
        harness.state_mut().open_menu = Some("theme".to_string());
        harness.run_steps(4);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or(format!("{preset}: no 0.8.0 theme installed"))?
            .clone();
        let places = harness.state().registry.places();
        let mut check = |id: &str, want: f32| match places.get(id) {
            Some(rect) if (rect.height() - want).abs() <= 0.05 => {}
            Some(rect) => faults.push(format!(
                "{preset} at {factor}: {id} is {} tall, want {want}",
                rect.height()
            )),
            None => faults.push(format!("{preset} at {factor}: {id} is not placed")),
        };
        let row = r.list.row(WidgetState::NONE);
        if let Some(h) = row.min_size[1] {
            seen.0 += 1;
            // the list's rows take the List scope's button padding on a side the theme leaves
            // unstated (`pages/basic.rs`, `row_metrics`), which the List role leaves the base
            // style's
            let own = harness.ctx.global_style().spacing.button_padding.y;
            let [top, _, bottom, _] = padding_of(&row);
            let padding = top.unwrap_or(own) + bottom.unwrap_or(own);
            check(
                "basic.list.row_1",
                egui::emath::GuiRounding::round_ui(rule(
                    &r,
                    h,
                    &r.list.item_label(WidgetState::NONE),
                    padding,
                )),
            );
        }
        let item = r.menu.item(WidgetState::NONE);
        if let Some(h) = item.min_size[1] {
            seen.1 += 1;
            // the menu scope's button padding above and below: each stated side with the
            // item's line width where the theme states one, egui's menu padding (none
            // vertically, `egui/src/containers/menu.rs:23`) on a side the theme leaves unstated
            // (src/style/base.rs, `button_padding_of`)
            let width = stroke_width_of(&item);
            let [top, _, bottom, _] = padding_of(&item);
            let padding: f32 = [top, bottom]
                .into_iter()
                .flatten()
                .flat_map(|side| std::iter::once(side).chain(width))
                .sum();
            check(
                "chrome.menu.theme.light",
                rule(&r, h, &r.menu.item_label(WidgetState::NONE), padding),
            );
        }
    }
    assert!(
        seen.0 > 0 && seen.1 > 0,
        "no preset states a row height: {seen:?}"
    );
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// M9-150's class for the expander: the installed 0.8.0 theme's stated
/// `expander.header(NONE).min_size[1]` follows the one rule every stated row height takes, the
/// stated height at a text scale of 1 or less and above 1 at least the line box of
/// `expander.header_label(NONE)` at its size, which the resolve has scaled already, and the
/// theme's line height, rounded up ([`rule`]), plus the header's own padding
/// (controller's ruling, 2026-10-23, M9c T6b). The Basic page's
/// expander (the companion crate's: painted under kde-breeze and adwaita, egui's own
/// `CollapsingHeader` under material-3 and ios-13), whose title is one line box tall
/// (`demo::lined`), is exactly the rule's height. The Containers page's two egui headers in the
/// expander scope are the stated height at 1, and above 1 the taller of the rule and their plain
/// title with its padding. At 1.5 kde-breeze's 13 px title (its 10 pt in whole pixels,
/// `typography.font_whole_pixels`) is 19.5, its line box 26.52 at its 1.36 line height, 27
/// rounded up, so a header with its 7 + 7 padding is 41, past the stated 40; its egui headers'
/// plain title is a 27 px row, also 41 with that padding. At 2 the line box is 35.36, 36
/// rounded up, so the rule is 50 where the title's 35 px row and its padding are 49: all three
/// headers are 50, the rule's height, not egui's own. At 2 adwaita's painted header is the
/// rule's 52 (36 and its 8 + 8) and its egui headers the rule's 54 (with 9 + 9; their title's
/// 35 px row 53), material-3's the rule's 61 (its 40 px row 60), and ios-13's 54 px row equals
/// its 53.95 line box rounded up, all three 58.
#[test]
fn the_expander_header_is_its_stated_height_by_the_row_rule() -> Result<(), String> {
    use native_theme::WidgetState;
    use native_theme_egui::{padding_of, stroke_width_of};
    let mut faults = Vec::new();
    for (preset, factor) in ["kde-breeze", "adwaita", "material-3", "ios-13"]
        .into_iter()
        .flat_map(|preset| [(preset, 1.0), (preset, 1.5), (preset, 2.0)])
    {
        let mut harness = open_page_scaled(Page::Basic, preset, factor);
        harness.run_steps(2);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or(format!("{preset}: no 0.8.0 theme installed"))?
            .clone();
        let e = &r.expander;
        let header = e.header(WidgetState::NONE);
        let label = e.header_label(WidgetState::NONE);
        let stated = header.min_size[1].ok_or(format!(
            "{preset} states no expander.header(NONE).min_size[1]"
        ))?;
        // the expander scope's vertical button padding above 1: §5's pair rule over the base
        // style's (src/style/cells.rs, `ExpanderCell::outside_padding`; src/convert.rs,
        // `button_padding_outside`), a stated side and, where the expander is framed, the
        // container's line width
        let own = harness.ctx.global_style().spacing.button_padding.y;
        let framed = e.frame_enabled == Some(true);
        let line: f32 = framed
            .then(|| stroke_width_of(&e.container(WidgetState::NONE)))
            .flatten()
            .into_iter()
            .sum();
        let [top, _, bottom, _] = padding_of(&header);
        let side = |stated: Option<f32>| stated.map_or(own, |v| v + line);
        let scope = f32::midpoint(side(top), side(bottom));
        // the painted header pads by each stated side, the scope's padding where unstated
        // (native-theme-egui-widgets `expander.rs`, `header`); egui's own by the scope's twice
        let painted = e.arrow_side.is_some()
            || e.arrow_gap.is_some()
            || e.content_indent.is_some()
            || e.frame_enabled.is_some();
        let padding = if painted {
            top.unwrap_or(scope) + bottom.unwrap_or(scope)
        } else {
            scope + scope
        };
        let want = rule(&r, stated, &label, padding);
        match harness
            .state()
            .registry
            .places()
            .get("basic.expander.details.header")
        {
            Some(rect) if (rect.height() - want).abs() <= 0.05 => {}
            Some(rect) => faults.push(format!(
                "{preset} at {factor}: the Basic header is {} tall, want {want}",
                rect.height()
            )),
            None => faults.push(format!(
                "{preset} at {factor}: the Basic header is not placed"
            )),
        }
        let mut harness = open_page_scaled(Page::Containers, preset, factor);
        harness.run_steps(2);
        // egui's own header is the taller of its least height, `interact_size.y`, and its title
        // and its padding above and below (`egui/src/containers/collapsing_header.rs:531-532`).
        // Above 1 the least height is the rule (`demo::grow_rows`), and the title is one row of
        // its face, which the connector never shortens to the theme's line box (§6.15), so a face
        // whose row is taller than the line box grows the header past the rule. The title's row
        // is read off its painted galley: the header is exactly the taller of the two, bounded
        // below by the rule and above by its title and padding.
        let rule = rule(&r, stated, &label, scope + scope);
        for (kind, title) in [
            (
                "CollapsingHeader (expander_icon)",
                "CollapsingHeader with expander_icon",
            ),
            ("ui.collapsing", "ui.collapsing, egui's own icon"),
        ] {
            // egui paints a header only where its clip shows it
            // (`egui/src/containers/collapsing_header.rs:598`), so the header is scrolled into
            // the page's view for its title to be painted; it is read by its whole rectangle
            // (`demo.rs`, `Record::whole`), as the view can be shorter than the header: under
            // ios-13 at 2 the Containers page's fixed nested panels leave its view 31.5 tall in
            // the 1280 x 720 window, the header 58.
            harness.get_by_label(title).scroll_to_me();
            harness.run_steps(4);
            let painted = harness
                .output()
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) if text.galley.text() == title => {
                        Some(text.galley.size().y)
                    }
                    _ => None,
                });
            let Some(row) = painted else {
                faults.push(format!(
                    "{preset} at {factor}: {kind}'s title is not painted"
                ));
                continue;
            };
            let want = if factor > 1.0 {
                rule.max(row + scope + scope)
            } else {
                stated
            };
            match harness
                .state()
                .registry
                .records()
                .iter()
                .find(|r| r.info.kind == kind)
            {
                Some(r) if (r.whole.height() - want).abs() <= 0.05 => {}
                Some(r) => faults.push(format!(
                    "{preset} at {factor}: {kind} is {} tall, want {want} (the rule {rule}, its \
                     title {row} and padding {scope} + {scope})",
                    r.whole.height()
                )),
                None => faults.push(format!("{preset} at {factor}: {kind} is not recorded")),
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// The Containers page's `CollapsingHeader` draws its arrow with `native_theme_egui::expander_icon` of the
/// installed 0.8.0 theme: under kde-breeze with `expander.arrow(NONE).color` patched to
/// `colors.window.border`, a colour of the same theme the unpatched `expander.arrow(NONE).color`
/// is not, a shape in the header is filled with it.
#[test]
fn the_containers_expander_takes_the_08_arrow_colour() -> Result<(), String> {
    use native_theme::{ExpanderRule, IconPatch, ThemePatch};
    const KIND: &str = "CollapsingHeader (expander_icon)";
    let (mut harness, r) =
        open_patched(Page::Containers, egui::Theme::Light, "kde-breeze", |r| {
            Some(ThemePatch::new().expander(
                ExpanderRule::new().arrow(IconPatch::new().color(r.colors.window.border?)),
            ))
        })?;
    let colour = native_theme_egui::border_color(&r).map_err(|e| e.to_string())?;
    let old = open_page_under(Page::Containers, egui::Theme::Light, "kde-breeze")
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .map(|r| {
            let arrow = r.expander.arrow(native_theme::WidgetState::NONE);
            arrow
                .stated
                .contains(native_theme::IconStated::COLOR)
                .then(|| native_theme_egui::to_color32(arrow.color))
        })
        .ok_or("no 0.8.0 theme installed")?;
    assert_ne!(
        Some(colour),
        old,
        "the patched arrow is the unpatched expander.arrow(NONE).color"
    );
    harness
        .get_by_label("CollapsingHeader with expander_icon")
        .scroll_to_me();
    harness.run_steps(4);
    let header = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == KIND)
        .map(|r| r.rect)
        .ok_or("the expander header is not recorded")?;
    let drawn = harness
        .output()
        .shapes
        .iter()
        .any(|clipped| match &clipped.shape {
            egui::Shape::Path(path) => {
                path.fill == colour && path.points.iter().all(|p| header.expand(0.5).contains(*p))
            }
            _ => false,
        });
    assert!(
        drawn,
        "no arrow in {colour:?} inside the header at {header:?}"
    );
    Ok(())
}

/// The focus ring a widget in no scope takes by the keyboard from `r`: `button.body`'s own where
/// it states one, else the theme's.
fn unscoped_ring(r: &native_theme::ResolvedTheme) -> Result<native_theme::FocusIndicator, String> {
    let body = r.button.body(native_theme::WidgetState::FOCUS_VISIBLE);
    if !body.stated.contains(native_theme::PartStated::FOCUS) {
        return Ok(r.focus_ring.clone());
    }
    body.focus
        .as_deref()
        .cloned()
        .ok_or_else(|| "button.body(FOCUS_VISIBLE) states no ring".to_owned())
}

/// Whether the widget `id` lies in the Basic table (its frame, as the last pass placed it), the
/// one view of the showcase that keeps Tab (kde-more.md K271 (5), K274).
fn in_basic_table(harness: &Harness<'static, App>, id: Option<egui::Id>) -> bool {
    let Some(frame) = harness
        .state()
        .registry
        .places()
        .get("basic.table.frame")
        .copied()
    else {
        return false;
    };
    let rect = id.and_then(|id| {
        harness
            .ctx
            .viewport(|v| v.prev_pass.widgets.get(id).map(|w| w.rect))
    });
    rect.is_some_and(|rect| frame.expand(1.0).contains_rect(rect))
}

/// The focus after a Tab of a walk that has `seen` the focus on those widgets: where it came
/// back to one of them in the Basic table, which keeps Tab ([`in_basic_table`]), egui's own move
/// to the next widget, which no key makes there, asked at the start of a pass (egui forgets one
/// asked between passes, the callback registered once per context), passes over the table's
/// other widgets, each move settled in `steps` passes; elsewhere the focus as it is, the walk's
/// error.
fn past_kept_tab(
    harness: &mut Harness<'static, App>,
    seen: &[Option<egui::Id>],
    steps: usize,
) -> Option<egui::Id> {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    let mut focused = harness.ctx.memory(|m| m.focused());
    if !seen.contains(&focused) || !in_basic_table(harness, focused) {
        return focused;
    }
    let key = egui::Id::unique("past a view that keeps Tab");
    let ask = harness.ctx.data(|d| d.get_temp::<Arc<AtomicBool>>(key));
    let ask = ask.unwrap_or_else(|| {
        let ask = Arc::new(AtomicBool::new(false));
        let asked = Arc::clone(&ask);
        harness.ctx.on_begin_pass(
            "past a view that keeps Tab",
            Arc::new(move |ui: &mut egui::Ui| {
                if asked.swap(false, Ordering::Relaxed) {
                    ui.memory_mut(|m| m.move_focus(egui::FocusDirection::Next));
                }
            }),
        );
        harness
            .ctx
            .data_mut(|d| d.insert_temp(key, Arc::clone(&ask)));
        ask
    });
    for _ in 0..seen.len() {
        if !in_basic_table(harness, focused) {
            break;
        }
        ask.store(true, Ordering::Relaxed);
        harness.run_steps(steps);
        focused = harness.ctx.memory(|m| m.focused());
    }
    focused
}

/// Tab pressed until the node labelled `label` has the focus, a focus that followed a key
/// (`native_theme_egui::focus_by_key`). An error where the focus comes back to a place it was
/// before without it.
fn tab_to_label(harness: &mut Harness<'static, App>, label: &str) -> Result<(), String> {
    let mut seen = Vec::new();
    loop {
        harness.key_press(egui::Key::Tab);
        harness.run_steps(3);
        if harness.query_all_by_label(label).any(|n| n.is_focused()) {
            return Ok(());
        }
        let focused = past_kept_tab(harness, &seen, 3);
        if harness.query_all_by_label(label).any(|n| n.is_focused()) {
            return Ok(());
        }
        if seen.contains(&focused) {
            return Err(format!(
                "{label}: {} Tab presses, then {focused:?} has the focus again",
                seen.len()
            ));
        }
        seen.push(focused);
    }
}

/// Tab pressed until a widget recorded as `kind` has the focus, then that widget scrolled into
/// view: its whole rect. An error where the focus comes back to a place it was before without it.
fn tab_to(harness: &mut Harness<'static, App>, kind: &str) -> Result<egui::Rect, String> {
    let mut seen = Vec::new();
    let id = loop {
        harness.key_press(egui::Key::Tab);
        harness.run_steps(SETTLE);
        let focused = past_kept_tab(harness, &seen, SETTLE);
        if let Some(record) = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| Some(r.id) == focused && r.info.kind == kind)
        {
            break record.id;
        }
        if seen.contains(&focused) {
            return Err(format!(
                "{kind}: {} Tab presses, then {focused:?} has the focus again",
                seen.len()
            ));
        }
        seen.push(focused);
    };
    harness
        .query_all(By::new().predicate(move |n| n.locate().0 == id.accesskit_id()))
        .next()
        .ok_or_else(|| format!("{kind}: no node"))?
        .scroll_to_me();
    harness.run_steps(3 + usize::from(crate::demo::REPLAY_PASSES));
    let focused = harness.ctx.memory(|m| m.focused());
    harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| Some(r.id) == focused && r.id == id)
        .map(|r| r.whole)
        .ok_or_else(|| format!("{kind}: not focused after its scroll"))
}

/// kde-more.md K252: the selected tab under kde-breeze at 7, 8, 9, 10, 10.5, 11, 12, 13.5 and 14
/// pt (the text scales of the showcase's 10 pt body) and at 1 and 1.25 pixels per point is
/// Breeze's height, H = max(30, F + 8) with F the font height, and its focus line lies where
/// Breeze draws it, from the label's text box: with H the tab's height, L the
/// text line and W the label's advance, in logical pixels from the tab's top left, the row
/// Y = ceil((H + L) / 2) + 2 and the columns x0 = floor((w - W) / 2) to x1 = ceil((w + W) / 2),
/// drawn on the device pixels whose centres lie in [x0 - 0.5, x1 + 0.5] x [Y - 0.5, Y + 0.5].
#[test]
fn a_tabs_focus_line_follows_its_text_box_at_every_size() -> Result<(), String> {
    use native_theme::WidgetState as S;
    let mut wrong = Vec::new();
    for points in [7.0_f32, 8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 13.5, 14.0] {
        for ppp in [1.0, 1.25] {
            let at = format!("{points} pt at {ppp}");
            let mut harness = open_page_scaled(Page::Basic, "kde-breeze", points / 10.0);
            harness.set_pixels_per_point(ppp);
            harness.run_steps(SETTLE);
            let tab = tab_to(&mut harness, "Tab · Basic")?;
            let r = harness
                .state()
                .atlas
                .resolved(egui::Theme::Light)
                .ok_or("no 0.8.0 theme installed")?
                .clone();
            let visible = S::FOCUSED | S::FOCUS_VISIBLE;
            if native_theme_egui::focus_underline_of(&r.tab.tab(visible)).is_none() {
                harness.key_press(egui::Key::Space);
                harness.run_steps(SETTLE);
            }
            let line = native_theme_egui::focus_underline_of(&r.tab.tab(visible | S::SELECTED))
                .ok_or("kde-breeze states a focus line on a tab")?;
            let shapes = flat_shapes(&harness);
            let width = shapes
                .iter()
                .find_map(|s| match s {
                    egui::Shape::Text(t) if tab.contains_rect(t.visual_bounding_rect()) => {
                        Some(t.galley.size().x)
                    }
                    _ => None,
                })
                .ok_or_else(|| format!("{at}: no label in the tab"))?;
            // the tab's font is the body's, whose text line the theme states (K173)
            assert_eq!(
                r.tab.label(S::NONE).size_px,
                r.typography.body.size_px,
                "{at}"
            );
            let text_line = r.typography.body.line_height;
            // the tab is Breeze's H = max(30, F + 8), F the font height, the line kde-breeze
            // states for a field's text (K253)
            let font_height = r.input.text(S::NONE).line_height;
            let high = (font_height + 8.0).max(30.0);
            if tab.height() != high {
                wrong.push(format!(
                    "{at}: the tab {} high, want {high} (F {font_height})",
                    tab.height()
                ));
            }
            let row = ((tab.height() + text_line) / 2.0).ceil() + 2.0;
            let x0 = ((tab.width() - width) / 2.0).floor();
            let x1 = ((tab.width() + width) / 2.0).ceil();
            // counted from the device pixel egui paints the tab from
            let device = |v: f32| (v * ppp + 0.5).floor() / ppp;
            let (left, top) = (device(tab.left()), device(tab.top()));
            let want = egui::Rect::from_min_max(
                egui::pos2(device(left + x0 - 0.5), device(top + row - 0.5)),
                egui::pos2(device(left + x1 + 0.5), device(top + row + 0.5)),
            );
            let drawn: Vec<egui::Rect> = shapes
                .iter()
                .filter_map(|s| match s {
                    egui::Shape::Rect(rect)
                        if rect.fill == line.color
                            && tab.contains_rect(rect.rect)
                            && rect.rect != tab =>
                    {
                        Some(rect.rect)
                    }
                    _ => None,
                })
                .collect();
            if drawn != vec![want] {
                wrong.push(format!(
                    "{at}: {drawn:?}, want {want:?} in {tab:?} (H {}, L {text_line}, W {width})",
                    tab.height()
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// Under kde-breeze the selected tab reached by Tab shows the focus line under its label (K164,
/// `FocusKind::Underline`): a fill in `tab.tab`'s focus colour, `focus.stroke`'s width thick, its
/// centre line `focus.offset` below the label's box (the label's advance by its line box, each
/// edge moved outward to a whole logical pixel), reaching half its width beyond the box's sides,
/// inside the tab; the same tab focused by the program shows none (keyboard only,
/// `native_theme_egui::focus_by_key`).
#[test]
fn a_tab_reached_by_tab_shows_its_focus_line() -> Result<(), String> {
    use native_theme::WidgetState as S;
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    let tab = tab_to(&mut harness, "Tab · Basic")?;
    let focused = harness.ctx.memory(|m| m.focused()).ok_or("no focus")?;
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?
        .clone();
    let is_selected = |harness: &Harness<'static, App>| {
        harness
            .query_all(By::new().predicate(move |n| n.locate().0 == focused.accesskit_id()))
            .next()
            .is_some_and(|n| {
                let node = n.accesskit_node();
                node.is_selected() == Some(true)
                    || node.toggled() == Some(egui::accesskit::Toggled::True)
            })
    };
    let visible = S::FOCUSED.union(S::FOCUS_VISIBLE);
    if !is_selected(&harness) {
        // the line is the selected tab's alone (a rule on `SELECTED`, design run 9 C8.9c): Space
        // selects the focused tab
        assert_eq!(
            native_theme_egui::focus_underline_of(&r.tab.tab(visible)),
            None,
            "an unselected tab states no line"
        );
        harness.key_press(egui::Key::Space);
        harness.run_steps(SETTLE);
        assert!(is_selected(&harness), "Space selects the focused tab");
    }
    let line = native_theme_egui::focus_underline_of(&r.tab.tab(visible.union(S::SELECTED)))
        .ok_or("kde-breeze states a focus line on a tab")?;
    assert!(line.keyboard_only, "K164: keyboard only");
    let shapes = flat_shapes(&harness);
    let label = shapes
        .iter()
        .find_map(|s| match s {
            egui::Shape::Text(t) if tab.contains_rect(t.visual_bounding_rect()) => {
                Some(egui::Rect::from_min_size(t.pos, t.galley.size()))
            }
            _ => None,
        })
        .ok_or("no label in the tab")?;
    let text = egui::Rect::from_min_max(label.min.floor(), label.max.ceil());
    let half = 0.5 * line.width;
    let centre = text.bottom() + line.offset;
    let round = |v: f32| (v + 0.5).floor();
    let want = egui::Rect::from_min_max(
        egui::pos2(round(text.left() - half), round(centre - half)),
        egui::pos2(round(text.right() + half), round(centre + half)),
    )
    .intersect(tab);
    // the tab's own fill, its pressed look while it has the focus, is the whole tab
    let drawn: Vec<egui::Rect> = shapes
        .iter()
        .filter_map(|s| match s {
            egui::Shape::Rect(rect)
                if rect.fill == line.color && tab.contains_rect(rect.rect) && rect.rect != tab =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect();
    assert_eq!(drawn, vec![want], "the line under {label:?} in {tab:?}");
    // the same tab focused by the program after the pointer moved, not by a key (an egui
    // button takes no focus from a click): no line
    harness.ctx.memory_mut(|m| m.surrender_focus(focused));
    harness.event(egui::Event::PointerMoved(tab.center()));
    harness.run_steps(SETTLE);
    assert_eq!(
        harness.ctx.memory(|m| m.focused()),
        None,
        "the focus let go"
    );
    harness.ctx.memory_mut(|m| m.request_focus(focused));
    harness.run_steps(SETTLE);
    assert_eq!(
        harness.ctx.memory(|m| m.focused()),
        Some(focused),
        "the tab has the focus again"
    );
    let lines: Vec<egui::Rect> = flat_shapes(&harness)
        .iter()
        .filter_map(|s| match s {
            egui::Shape::Rect(rect)
                if rect.fill == line.color
                    && tab.contains_rect(rect.rect)
                    && rect.rect.height() <= line.width + 1.0 =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        lines,
        Vec::new(),
        "a focus not by a key shows no line in {tab:?}"
    );
    Ok(())
}

/// Between the two groups of the Buttons page's tool bar stands `toolbar.separator`'s line, its
/// width, as high as the buttons, with the room its margin states at each side (K239); under a
/// theme that states none egui's own separator.
#[test]
fn a_tool_bars_groups_are_parted_by_the_stated_line() -> Result<(), String> {
    use native_theme::WidgetState as S;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let harness = open_page_under(Page::Buttons, theme, "kde-breeze");
        let r = harness
            .state()
            .atlas
            .resolved(theme)
            .ok_or("no 0.8.0 theme installed")?
            .clone();
        let part = r.toolbar.separator(S::NONE);
        let fill = crate::demo::drawn_fill(&part).ok_or("no fill")?;
        let width = part.min_size[0].ok_or("no width")?;
        assert_eq!(
            (width, part.margin.left, part.margin.right),
            (1.0, 4.0, 3.0)
        );
        let place = |kind: &str| -> Vec<egui::Rect> {
            let records = harness.state().registry.records();
            records
                .iter()
                .filter(|r| r.info.kind == kind)
                .map(|r| r.rect)
                .collect()
        };
        let room = place("tool bar separator");
        let [room] = room[..] else {
            return Err(format!("{room:?}"));
        };
        let buttons = place("tool button");
        let [_, copy, find] = buttons[..] else {
            return Err(format!("{buttons:?}"));
        };
        assert!(copy.right() <= room.left() && room.right() <= find.left());
        let lines: Vec<egui::Rect> = flat_shapes(&harness)
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Rect(s) if s.fill == fill && room.contains_rect(s.rect) => {
                    Some(s.rect)
                }
                _ => None,
            })
            .collect();
        let left = room.left() + 4.0;
        let want = egui::Rect::from_x_y_ranges(left..=left + width, copy.y_range());
        assert_eq!(lines, [want], "{theme:?}");
        assert_eq!(room.width(), 8.0, "{theme:?}");
    }
    let harness = open_page_under(Page::Buttons, egui::Theme::Light, "adwaita");
    let records = harness.state().registry.records();
    let own = records
        .iter()
        .find(|r| r.info.kind == "tool bar separator")
        .ok_or("no separator")?
        .rect;
    assert!(
        flat_shapes(&harness).iter().any(|s| matches!(s,
            egui::Shape::LineSegment { points: [a, b], .. }
                if a.x == b.x && own.x_range().contains(a.x) && own.y_range().contains(a.y))),
        "egui's own line in {own:?}"
    );
    Ok(())
}

/// The tabs of the Basic page's bar, in order: each one's id, its place, and whether it is selected
/// and has the focus.
fn basic_tabs(harness: &Harness<'static, App>) -> Vec<(egui::Id, egui::Rect, bool, bool)> {
    let focused = harness.ctx.memory(|m| m.focused());
    let records = harness.state().registry.records();
    records
        .iter()
        .filter(|r| r.info.kind == "Tab · Basic")
        .map(|r| {
            let id = r.id;
            let selected = harness
                .query_all(By::new().predicate(move |n| n.locate().0 == id.accesskit_id()))
                .next()
                .is_some_and(|n| {
                    let node = n.accesskit_node();
                    node.is_selected() == Some(true)
                        || node.toggled() == Some(egui::accesskit::Toggled::True)
                });
            (id, r.rect, selected, focused == Some(id))
        })
        .collect()
}

/// Under kde-breeze, whose focus line is the selected tab's alone (K231), a tab bar is one focus
/// stop: Tab reaches the selected tab and leaves the bar; Right and Left select the next and the
/// previous tab, the focus staying on the selected one, and stop at the ends; a click on another
/// tab takes the bar's focus along. Under a theme that says nothing of the kind egui's own keys
/// stay: Tab reaches each tab and selects none.
#[test]
fn the_focus_of_a_tab_bar_is_on_the_selected_tab() -> Result<(), String> {
    let marks = |harness: &Harness<'static, App>| -> Vec<(bool, bool)> {
        let tabs = basic_tabs(harness);
        tabs.iter().map(|t| (t.2, t.3)).collect()
    };
    let (on, off) = ((true, true), (false, false));
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    tab_to(&mut harness, "Tab · Basic")?;
    assert_eq!(marks(&harness), [on, off], "Tab reaches the selected tab");
    for (key, want) in [
        (egui::Key::ArrowRight, [off, on]),
        (egui::Key::ArrowRight, [off, on]),
        (egui::Key::ArrowLeft, [on, off]),
        (egui::Key::ArrowLeft, [on, off]),
        (egui::Key::ArrowRight, [off, on]),
    ] {
        harness.key_press(key);
        harness.run_steps(SETTLE);
        assert_eq!(marks(&harness), want, "{key:?}");
    }
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
    harness.run_steps(SETTLE);
    assert_eq!(marks(&harness), [off, (true, false)], "out of the bar");
    harness.key_press(egui::Key::Tab);
    harness.run_steps(SETTLE);
    assert_eq!(marks(&harness), [off, on], "back on the selected tab");
    harness.key_press(egui::Key::Tab);
    harness.run_steps(SETTLE);
    assert_eq!(marks(&harness), [off, (true, false)], "one stop");
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
    harness.run_steps(SETTLE);
    let first = basic_tabs(&harness).first().ok_or("no tab")?.1;
    harness.hover_at(first.center());
    harness.step();
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: first.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
    harness.run_steps(SETTLE);
    assert_eq!(marks(&harness), [on, off], "a click takes the focus along");

    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "adwaita");
    tab_to(&mut harness, "Tab · Basic")?;
    assert_eq!(marks(&harness), [on, off], "adwaita");
    harness.key_press(egui::Key::Tab);
    harness.run_steps(SETTLE);
    assert_eq!(marks(&harness), [(true, false), (false, true)], "adwaita");
    Ok(())
}

/// Under kde-breeze a tab changes by the fades `tab.tab` states (`demo::tab_fades`), 100 ms linear,
/// read 25 ms apart: an unselected tab's hover fill comes in through a quarter, a half and three
/// quarters (K198); of two tabs left one after the other only the last still fades out, the
/// first at rest at once; the focus line under the selected tab's label goes out the same way
/// when Tab takes the focus on (K203).
#[test]
fn a_tabs_hover_fill_and_focus_line_fade() -> Result<(), String> {
    use native_theme::WidgetState as S;
    use native_theme_egui::{Blend as _, fill_of};
    const KIND: &str = "Tab · Basic";
    const SHARES: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
    let cli = cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]);
    let mut harness = Harness::builder()
        .with_context_setup(emoji_fallbacks)
        .with_theme(egui::Theme::Light)
        .with_size(crate::WINDOW_SIZE)
        .with_step_dt(0.025)
        .build_eframe(move |cc| {
            App::new(cc, &cli).expect("the showcase starts under a bundled preset")
        });
    harness.run_steps(SETTLE);
    install_under(&mut harness, egui::Theme::Light, "kde-breeze");
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?
        .clone();
    if r.context.motion != native_theme::MotionPreference::Full {
        // the desktop the test runs on asks for less motion, so nothing fades
        return Ok(());
    }
    /// The share of the way from `from` to `to` that `got` is at, of [`SHARES`].
    fn share(from: egui::Color32, to: egui::Color32, got: egui::Color32) -> Option<f32> {
        SHARES.into_iter().find(|share| {
            let want = from.part_way(&to, *share).to_array();
            want.iter()
                .zip(got.to_array())
                .all(|(a, b)| a.abs_diff(b) <= 2)
        })
    }
    /// The fill of the one rectangle at `place`, transparent where none is drawn there.
    fn fill_at(harness: &Harness<'_, App>, place: egui::Rect) -> egui::Color32 {
        flat_shapes(harness)
            .iter()
            .find_map(|s| match s {
                egui::Shape::Rect(r) if near_rect(r.rect, place) => Some(r.fill),
                _ => None,
            })
            .unwrap_or_default()
    }
    let fill = |state| {
        fill_of(&r.tab.tab(state), "tab.tab.fill")
            .map(Option::unwrap_or_default)
            .map_err(|e| format!("{e:?}"))
    };
    let (rest, hover) = (fill(S::NONE)?, fill(S::HOVER)?);
    let tabs: Vec<egui::Rect> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "Tab · Page")
        .map(|r| r.rect)
        .collect();
    let idle: Vec<egui::Rect> = tabs
        .into_iter()
        .filter(|tab| fill_at(&harness, *tab) == rest)
        .collect();
    let [first, second, ..] = idle[..] else {
        return Err(format!("two tabs at rest: {idle:?}"));
    };
    // the fill at each pass, the repeated ones of its ends once
    let mut coming = Vec::new();
    harness.hover_at(first.center());
    for _ in 0..8 {
        harness.step();
        let got = fill_at(&harness, first);
        coming.push(share(rest, hover, got).ok_or(format!("{got:?} is on no way"))?);
    }
    coming.dedup();
    assert!(
        coming.ends_with(&[0.25, 0.5, 0.75, 1.0]),
        "the hover fill comes in: {coming:?}"
    );
    // the first left for the second, and that one on the next pass
    harness.hover_at(second.center());
    harness.step();
    harness.remove_cursor();
    // egui lets the hover go in the pass after the pointer's; the first, by its own time still on
    // its way out, is gone in the frame the second goes off in, whose first pass is discarded (a
    // pass is a step of the harness's clock)
    harness.run_steps(2);
    assert_eq!(fill_at(&harness, first), rest, "the earlier one at rest");
    assert_eq!(
        share(rest, hover, fill_at(&harness, second)),
        Some(0.75),
        "the last one on its way out, from its end"
    );

    let tab = tab_to(&mut harness, KIND)?;
    harness.key_press(egui::Key::Space);
    harness.run_steps(8);
    let line = native_theme_egui::focus_underline_of(
        &r.tab.tab(S::FOCUSED | S::FOCUS_VISIBLE | S::SELECTED),
    )
    .ok_or("kde-breeze states a focus line on a tab")?;
    let place = flat_shapes(&harness)
        .iter()
        .find_map(|s| match s {
            egui::Shape::Rect(r)
                if r.fill == line.color && tab.contains_rect(r.rect) && r.rect != tab =>
            {
                Some(r.rect)
            }
            _ => None,
        })
        .ok_or("no focus line under the selected tab's label")?;
    let mut going = Vec::new();
    harness.key_press(egui::Key::Tab);
    for _ in 0..8 {
        harness.step();
        let got = fill_at(&harness, place);
        let gone = share(line.color, egui::Color32::TRANSPARENT, got);
        going.push(gone.ok_or(format!("{got:?} is on no way"))?);
    }
    going.dedup();
    assert!(
        going.ends_with(&[0.25, 0.5, 0.75, 1.0]),
        "the focus line goes out: {going:?}"
    );
    Ok(())
}

/// An `EmbeddedView` takes the keyboard focus, and the ring round it is the theme's, as round any
/// other widget in no scope: on the Containers page, reached by Tab, under kde-breeze and under
/// windows-11, whose ring states an inner line, the view's ring and the base style's drag source's
/// (`ui.dnd_drag_source`) have the same pens at the same offset ([`unscoped_ring`]), the second
/// pen inside, and the corners of `paint_focus_ring` (`src/plugin.rs`): the ring's own where the
/// theme states them, else the base style's `widgets.active.corner_radius` grown by the offset.
#[test]
fn the_embedded_view_takes_the_themes_focus_ring() -> Result<(), String> {
    use egui::StrokeKind;
    use native_theme::{CornerRadius, Stroke};
    use native_theme_egui::convert::u8_from_f32_saturating;
    fn rects(shape: &egui::Shape, out: &mut Vec<egui::epaint::RectShape>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| rects(s, out)),
            egui::Shape::Rect(r) => out.push(r.clone()),
            _ => {}
        }
    }
    let mut inner_lines = 0usize;
    for preset in ["kde-breeze", "windows-11"] {
        let mut harness = open_page_under(Page::Containers, egui::Theme::Light, preset);
        let ring = unscoped_ring(
            harness
                .state()
                .atlas
                .resolved(egui::Theme::Light)
                .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?,
        )?;
        let pen = |stroke: &Stroke| match stroke {
            Stroke::None => Ok(None),
            Stroke::Uniform { width, color, .. } => Ok(Some(egui::Stroke::new(
                *width,
                native_theme_egui::to_color32(*color),
            ))),
            other => Err(format!("{preset}: the ring's stroke is {other:?}")),
        };
        let outer = pen(&ring.stroke)?.ok_or_else(|| format!("{preset} states no ring"))?;
        let inner = pen(&ring.inner_stroke)?;
        inner_lines += usize::from(inner.is_some());
        let mut pens = vec![(outer, StrokeKind::Outside)];
        pens.extend(inner.map(|inner| (inner, StrokeKind::Inside)));
        let base = harness
            .ctx
            .global_style()
            .visuals
            .widgets
            .active
            .corner_radius;
        let grown = |c: u8| u8_from_f32_saturating(f32::from(c) + ring.offset);
        let corners = match ring.corners.map(|c| c.radius) {
            None => egui::CornerRadius {
                nw: grown(base.nw),
                ne: grown(base.ne),
                sw: grown(base.sw),
                se: grown(base.se),
            },
            Some(CornerRadius::None) => egui::CornerRadius::ZERO,
            Some(CornerRadius::Uniform(v)) => egui::CornerRadius::same(u8_from_f32_saturating(v)),
            Some(other) => return Err(format!("{preset}: the ring's corners are {other:?}")),
        };
        for kind in ["EmbeddedView", "ui.dnd_drag_source"] {
            let rect = tab_to(&mut harness, kind)?.expand(ring.offset);
            let mut painted = Vec::new();
            for clipped in &harness.output().shapes {
                let mut found = Vec::new();
                rects(&clipped.shape, &mut found);
                painted.extend(
                    found
                        .into_iter()
                        .filter(|r| {
                            !r.stroke.is_empty()
                                && near_rect(r.rect, rect)
                                && clipped.clip_rect.contains_rect(rect)
                        })
                        .map(|r| (r.stroke, r.stroke_kind, r.corner_radius)),
                );
            }
            let want: Vec<_> = pens
                .iter()
                .map(|&(pen, side)| (pen, side, corners))
                .collect();
            assert_eq!(painted, want, "{preset}: the ring round {kind} at {rect:?}");
        }
    }
    assert!(
        inner_lines > 0,
        "neither ring states an inner line, so the test proves nothing of it"
    );
    Ok(())
}

/// The kinds drawn with egui's own selectable button (`Button::selectable`, frameless at rest
/// and framed when hovered), which are one border width narrower at rest on each side than
/// hovered under a theme whose buttons have a resting border: egui lays the frameless resting
/// button out with the inner margin of a frame, the button padding less the resting stroke's
/// width (`egui/src/widget_style.rs:163-165`), without painting that stroke
/// (`egui/src/widgets/button.rs:364-368`). No `Style` value keeps both a framed button's resting
/// border and a selectable's size, so it is egui's to change.
const GROWS_WHEN_HOVERED: &[&str] = &[
    "ui.toggle_value",
    "ui.selectable_label",
    "ui.selectable_value",
    "verdict",
];

/// No other widget changes size when hovered, as no native control does: on every page, under
/// every bundled preset in light and in dark, each installed on any platform
/// ([`open_page_under`]), each recorded widget keeps its rect with the pointer on it, but egui's
/// own selectables (`GROWS_WHEN_HOVERED`). One test per mode, page and preset.
mod no_widget_changes_size_when_hovered {
    /// A module per page of `$theme`'s mode, each a test per preset; the pages listed are
    /// every page.
    macro_rules! per_page_and_preset {
        ($theme:ident: $($module:ident = $page:ident),* $(,)?) => {
            const _: fn(super::super::Page) = |page| match page {
                $(super::super::Page::$page)|* => {}
            };
            $(mod $module {
                use super::super::super::*;
                per_preset!(
                    no_widget_changes_size_when_hovered_on,
                    Page::$page,
                    egui::Theme::$theme
                );
            })*
        };
    }
    mod light {
        per_page_and_preset!(Light:
            basic = Basic, buttons = Buttons, inputs = Inputs, selection = Selection,
            range = Range, data = Data, text = Text, containers = Containers,
            overlays = Overlays, colour = Colour, icons = Icons, theme_map = ThemeMap,
        );
    }
    mod dark {
        per_page_and_preset!(Dark:
            basic = Basic, buttons = Buttons, inputs = Inputs, selection = Selection,
            range = Range, data = Data, text = Text, containers = Containers,
            overlays = Overlays, colour = Colour, icons = Icons, theme_map = ThemeMap,
        );
    }
}

fn no_widget_changes_size_when_hovered_on(
    preset: native_theme::Preset,
    page: Page,
    theme: egui::Theme,
) -> Result<(), String> {
    let mut grew = Vec::new();
    let mut compared = 0usize;
    let preset = preset.as_str();
    let mut harness = open_page_under(page, theme, preset);
    harness.remove_cursor();
    harness.run_steps(2);
    let rest: Vec<(egui::Id, &'static str, egui::Rect)> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| !r.container && !GROWS_WHEN_HOVERED.contains(&r.info.kind))
        .map(|r| (r.id, r.info.kind, r.rect))
        .collect();
    for (id, kind, rect) in rest {
        if !rect.is_positive() {
            continue;
        }
        harness.hover_at(rect.center());
        harness.run_steps(3);
        let now = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.id == id)
            .map(|r| r.rect);
        if let Some(now) = now {
            compared += 1;
            if now.size() != rect.size() {
                grew.push(format!("{page:?}: {kind}: {rect:?} -> {now:?}"));
            }
        }
        harness.remove_cursor();
        harness.run_steps(2);
    }
    assert!(
        compared > 0,
        "{preset} {theme:?} {page:?}: no widget was compared"
    );
    assert!(
        grew.is_empty(),
        "{preset} {theme:?}: sized differently when hovered:\n  {}",
        grew.join("\n  ")
    );
    Ok(())
}

/// The side panel opens at the theme's `sidebar.width` (0.8.3 spec, the egui part, E8): Breeze's
/// settings list's 300 (K116), and 260, test data no platform states, which tells the theme's
/// width from `LEFT_PANEL_WIDTH`. A resizable panel keeps the width it opened at, so the panel's
/// stored state is cleared for it to open again under the patched theme.
#[test]
fn the_side_panel_opens_at_the_themes_sidebar_width() -> Result<(), String> {
    use native_theme::{SidebarPatch, ThemePatch, WidgetPatchMap};
    for width in [300.0, 260.0] {
        let (mut harness, r) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |_| {
            Some(
                ThemePatch::new()
                    .widget_rules(WidgetPatchMap::new().sidebar(SidebarPatch::new().width(width))),
            )
        })?;
        assert_eq!(r.sidebar.width, Some(width));
        harness
            .ctx
            .data_mut(|d| d.remove_by_type::<egui::PanelState>());
        harness.run_steps(4);
        let panel = harness
            .state()
            .registry
            .places()
            .get("chrome.side_panel")
            .copied()
            .ok_or("the side panel is not placed")?;
        assert_eq!(panel.width(), width, "the side panel as it opens");
    }
    Ok(())
}

/// The side panel keeps `LEFT_PANEL_WIDTH` whatever Widget Info shows: hovering each widget of
/// the Basic page in turn shows infos short enough to fit and long enough to scroll, and the
/// panel is as wide after each as it opened. Stepped at 60 passes a second, as a display
/// draws the scroll bar's show animation over several passes (`ScrollArea`'s
/// `animate_bool_responsive`, `egui/src/containers/scroll_area.rs:751-761`). One test per preset
/// and mode.
mod the_side_panel_keeps_its_width_when_widget_info_scrolls {
    use super::*;

    #[test]
    fn kde_breeze_light() -> Result<(), String> {
        the_side_panel_keeps_its_width_under("kde-breeze", egui::Theme::Light)
    }

    #[test]
    fn test_preset_dark() -> Result<(), String> {
        the_side_panel_keeps_its_width_under(TEST_PRESET, egui::Theme::Dark)
    }
}

fn the_side_panel_keeps_its_width_under(preset: &str, theme: egui::Theme) -> Result<(), String> {
    const STEP: f32 = 1.0 / 60.0;
    let cli = cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]);
    let mut harness = Harness::builder()
        .with_context_setup(emoji_fallbacks)
        .with_theme(theme)
        .with_size(crate::WINDOW_SIZE)
        .with_step_dt(STEP)
        .build_eframe(move |cc| {
            App::new(cc, &cli).expect("the showcase starts under a bundled preset")
        });
    harness.run_steps(4);
    let width_of = |h: &Harness<'_, App>| {
        h.state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == "Side panel")
            .map(|r| r.rect.width())
            .ok_or("the side panel is shown")
    };
    // The panel's record holds its splitter's line, in room its frame reserves after it: the
    // `splitter.divider_width` of the 0.8.0 theme it opened under. The panel is resizable, so
    // `preset`'s install keeps the width it opened at.
    let opened = crate::LEFT_PANEL_WIDTH
        + harness
            .state()
            .atlas
            .resolved(theme)
            .ok_or("no 0.8.0 theme installed")?
            .splitter
            .divider_width;
    assert_eq!(width_of(&harness)?, opened);
    install_under(&mut harness, theme, preset);
    // The harness turns animations off (`egui_kittest/src/lib.rs:144-150`); a display runs
    // them for egui's own `animation_time`.
    let animation_time = egui::Style::default().animation_time;
    harness
        .ctx
        .all_styles_mut(|style| style.animation_time = animation_time);
    harness.run_steps(4);
    assert_eq!(
        width_of(&harness)?,
        opened,
        "{preset} {theme:?}: the install changed the side panel's width"
    );
    let centres: Vec<(&'static str, egui::Pos2)> = harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| !r.container && r.rect.is_positive())
        .map(|r| (r.info.kind, r.rect.center()))
        .collect();
    let mut scrolled = false;
    for (kind, centre) in centres {
        harness.hover_at(centre);
        // Past `INFO_SETTLE` and the scroll bar's animation.
        harness.run_steps(40);
        scrolled |= harness.state().inspector_scrolls;
        assert_eq!(
            width_of(&harness)?,
            opened,
            "{preset} {theme:?}: the side panel changed width after {kind} was hovered"
        );
    }
    assert!(scrolled, "{preset} {theme:?}: no Widget Info scrolled");
    Ok(())
}

/// The side panel keeps `LEFT_PANEL_WIDTH` whatever a theme setting's drop-down shows: a
/// selected text wider than the panel is cut to its width with an ellipsis, as the drop-down's
/// rows are, and the content panel keeps its room. An icon-theme choice whose system theme was
/// unavailable was named with the reader's whole error, which on a desktop the detection does
/// not recognise, CI's runner among them, ran wider than the window: the panel widened to it and
/// pushed the content panel out of the window (M9c CI1). That label is short now,
/// `system (unavailable)` (`IconSetChoice`'s `Display`, M9c CI2), and an installed theme's name
/// can still run as long, so the test names one.
#[test]
fn a_setting_wider_than_the_side_panel_keeps_the_panel_its_width() {
    let mut harness = open(
        egui::Theme::Light,
        cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]),
    );
    harness.run_steps(4);
    let place = |h: &Harness<'_, App>, id: &str| {
        h.state()
            .registry
            .places()
            .get(id)
            .copied()
            .unwrap_or_else(|| panic!("{id} is not placed"))
    };
    let (panel, content) = (
        place(&harness, "chrome.side_panel"),
        place(&harness, "chrome.content"),
    );
    assert_eq!(
        panel.width(),
        crate::LEFT_PANEL_WIDTH,
        "the side panel as it opens"
    );
    let long = "an-icon-theme-named-at-length-".repeat(12);
    harness.state_mut().settings.icon = IconSetChoice::Freedesktop(long.clone());
    harness.run_steps(4);
    let drawn = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.job.text == long => Some(text.galley.clone()),
            _ => None,
        });
    let Some(drawn) = drawn else {
        panic!("the icon-theme drop-down does not show the choice");
    };
    // The choice's theme has no icons, so the toolbar above may change height: the panels'
    // horizontal extents are the claim.
    let (after, moved) = (
        place(&harness, "chrome.side_panel"),
        place(&harness, "chrome.content"),
    );
    assert_eq!(
        after.x_range(),
        panel.x_range(),
        "the side panel changed width"
    );
    assert_eq!(
        moved.x_range(),
        content.x_range(),
        "the content panel lost its room"
    );
    let combo = place(&harness, "chrome.side_panel.settings.icon_theme");
    assert!(
        combo.right() <= panel.right(),
        "the drop-down {combo:?} leaves the side panel {panel:?}"
    );
    assert!(drawn.elided, "the drop-down's text is not cut");
}

/// Where the system icon theme cannot be detected, the Icon theme drop-down's hover text says
/// why, as its `system` row's label, `system (unavailable)`, leaves the reason out, and the
/// Icons page names the freedesktop set `freedesktop (unavailable)`; where it is detected, no
/// hover text says it is unavailable. The detection is the test's (`App::detect_icon_theme`), so
/// both cases run on every host.
#[test]
fn the_icon_theme_drop_down_says_on_hover_why_the_system_theme_is_unavailable() {
    fn failing() -> native_theme::Result<String> {
        Err(native_theme::Error::PlatformUnsupported {
            platform: "the test's failing detection",
        })
    }
    fn detected() -> native_theme::Result<String> {
        Ok("breeze".to_string())
    }
    const REASON: &str =
        "System icon theme: unavailable (platform not supported: the test's failing detection)";
    for (detect, failed) in [
        (failing as fn() -> native_theme::Result<String>, true),
        (detected, false),
    ] {
        let mut harness = open(
            egui::Theme::Light,
            cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]),
        );
        harness.state_mut().detect_icon_theme = detect;
        harness.run_steps(4);
        let Some(combo) = harness
            .state()
            .registry
            .places()
            .get("chrome.side_panel.settings.icon_theme")
            .copied()
        else {
            panic!("the Icon theme drop-down is not placed");
        };
        hover_and_settle(&mut harness, combo.center());
        // One pass more than `hover_and_settle`'s three: egui opens the tooltip on the third,
        // once the pointer has been still for `tooltip_delay`, 0.5 s
        // (`egui-0.37.0/src/style.rs:1597`), two of kittest's 0.25 s steps after the hover's pass
        // (`egui_kittest-0.37.0/src/builder.rs:47`), as an invisible sizing pass
        // (`containers/popup.rs:629`, `containers/area.rs:691-693`), and egui 0.37 leaves an
        // invisible widget out of the AccessKit tree (`context.rs:655`, `is_accesskit_visible`),
        // so the hover text is in the tree from the fourth pass on (measured).
        harness.run_steps(1);
        assert_eq!(
            crate::pages::icons::set_label(native_theme::icons::IconSet::Freedesktop, None, detect),
            if failed {
                "freedesktop (unavailable)".to_string()
            } else {
                "freedesktop (breeze)".to_string()
            },
            "the Icons page's label for the system's freedesktop set"
        );
        if failed {
            assert!(
                harness.query_by_label(REASON).is_some(),
                "no hover text reads {REASON:?}"
            );
        } else {
            assert!(
                harness
                    .query_by_label_contains("System icon theme: unavailable")
                    .is_none(),
                "the system icon theme is detected, yet a hover text says it is unavailable"
            );
        }
    }
}

/// Where the system icon theme cannot be detected, the Icons page says why, in the shared crate's
/// text (`rows::icon_theme_unavailable`), as the iced and gpui showcases' Icons pages do; where it
/// is detected, it says nothing of the kind. The first arm takes the test's failing detection,
/// so it runs on every host; the second the system's own, which fails in the runner
/// environment (`scripts/run_in_runner_env.sh`) and on a desktop the detection does not know.
#[test]
fn the_icons_page_says_why_the_system_icon_theme_is_unavailable() {
    fn failing() -> native_theme::Result<String> {
        Err(native_theme::Error::PlatformUnsupported {
            platform: "the test's failing detection",
        })
    }
    for detect in [
        failing as fn() -> native_theme::Result<String>,
        native_theme::detect::system_icon_theme,
    ] {
        let mut harness = open(
            egui::Theme::Light,
            cli(&[("--theme", TEST_PRESET), ("--tab", "icons")]),
        );
        harness.state_mut().detect_icon_theme = detect;
        harness.run_steps(4);
        match detect() {
            Err(error) => {
                let reason = native_theme_showcase_support::rows::icon_theme_unavailable(&error);
                assert!(
                    harness.query_by_label(&reason).is_some(),
                    "the Icons page does not read {reason:?}"
                );
            }
            Ok(theme) => assert!(
                harness
                    .query_by_label_contains("System icon theme: unavailable")
                    .is_none(),
                "the system icon theme {theme:?} is detected, yet the Icons page says it is \
                 unavailable"
            ),
        }
    }
}

/// On the Basic page, `layout.section_gap` is the whole distance between two groups of a column
/// and between two columns, as on the iced and gpui Basic pages: the page lays five columns of
/// one width out that far apart, and in a column the space the page adds makes up the gap with
/// the `item_spacing` egui puts between widgets anyway.
#[test]
fn groups_and_columns_are_a_section_gap_apart() -> Result<(), String> {
    let harness = open_page_under(Page::Basic, egui::Theme::Light, "adwaita");
    let gap = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .and_then(|r| r.layout.section_gap)
        .ok_or("adwaita states layout.section_gap")?;
    let records = harness.state().registry.records();
    let rect = |kind: &str| {
        records
            .iter()
            .find(|r| r.info.kind == kind)
            .map(|r| r.rect)
            .unwrap_or_else(|| panic!("no {kind} record"))
    };
    let headings: Vec<egui::Rect> = records
        .iter()
        .filter(|r| r.info.kind == "heading")
        .map(|r| r.rect)
        .collect();
    // The Buttons group's last row, which ends with the dialog's default button, on a line of
    // its own where the row wraps, and the heading under it in the same column.
    let buttons = rect("toggle button (off)");
    let bottom = buttons
        .bottom()
        .max(rect("button (dialog default)").bottom());
    let Some(below) = headings
        .iter()
        .filter(|r| r.top() > bottom && (r.left() - buttons.left()).abs() < 0.5)
        .map(|r| r.top())
        .reduce(f32::min)
    else {
        panic!("no heading below the buttons");
    };
    assert!(
        (below - bottom - gap).abs() < 0.5,
        "the buttons and the next heading are {} apart, section_gap is {gap}",
        below - bottom
    );
    // Each column's first heading: five, one pitch apart, a pitch a column and a gap wide.
    let top = headings.iter().map(|r| r.top()).fold(f32::MAX, f32::min);
    let mut lefts: Vec<f32> = headings
        .iter()
        .filter(|r| (r.top() - top).abs() < 0.5)
        .map(|r| r.left())
        .collect();
    lefts.sort_by(f32::total_cmp);
    assert_eq!(lefts.len(), 5, "five columns: {lefts:?}");
    // One pitch apart, each left edge rounded to a whole pixel: two roundings apart at most.
    let pitch = (lefts[4] - lefts[0]) / 4.0;
    for pair in lefts.windows(2) {
        assert!(
            (pair[1] - pair[0] - pitch).abs() <= 1.0,
            "the columns are not one pitch apart: {lefts:?}"
        );
    }
    for (kind, column) in [
        ("TextEdit (hint)", 1),
        ("spin box", 2),
        ("Label (typography)", 3),
        ("Table", 4),
    ] {
        assert!(
            (rect(kind).left() - lefts[column]).abs() < 0.5,
            "{kind} is not at column {column}'s left edge: {lefts:?}"
        );
    }
    // A column is the pitch less the gap wide: the first row of buttons ends before it does.
    let row = rect("button (suggested action)").right();
    assert!(
        row <= lefts[1] - gap + 0.5,
        "the first column's buttons end at {row}, past its edge {}",
        lefts[1] - gap
    );
    Ok(())
}

/// 0.8.0 spec §10 rule 0 (M9-105 had none): under macos-tahoe's 0.8.0 theme, which states no
/// `layout.section_gap`, the Basic page puts egui's own gaps where the theme states none, as
/// `column_count` counts: adjacent columns' `Ui`s the page style's `item_spacing.x` apart, egui's
/// gap between columns (egui-0.37.0 `src/ui.rs:2665`), and in each column the second group's
/// heading `item_spacing.y` below the first group's bottom, egui's gap between the widgets of a
/// top-down `Ui` (`src/layout.rs:759`), and at its own `Ui`'s top.
#[test]
fn the_basic_columns_and_groups_are_egui_s_own_gap_apart_where_the_theme_states_none() {
    let harness = open_page_under(Page::Basic, egui::Theme::Light, "macos-tahoe");
    let state = harness.state();
    assert_eq!(
        state
            .atlas
            .resolved(egui::Theme::Light)
            .map(|r| r.layout.section_gap),
        Some(None),
        "macos-tahoe states no layout.section_gap"
    );
    let own = harness
        .ctx
        .style_of(egui::Theme::Light)
        .spacing
        .item_spacing;
    assert_eq!(
        column_rule(&harness, egui::Theme::Light).gap,
        own.x,
        "the rule counts egui's own gap between columns"
    );
    let places = state.registry.places();
    let columns: Vec<egui::Rect> = (1..)
        .map_while(|n| places.get(&format!("basic.column_{n}")).copied())
        .collect();
    assert!(columns.len() >= 3, "the columns: {columns:?}");
    // Each column's left edge is on a whole pixel and its width is the page's share, fraction
    // and all: two columns `own.x` apart are that within a pixel.
    for pair in columns.windows(2) {
        let gap = pair[1].left() - pair[0].right();
        assert!(
            (gap - own.x).abs() < 1.0,
            "two adjacent columns are {gap} apart, not {}: {columns:?}",
            own.x
        );
    }
    let records = state.registry.records();
    let groups = &state.registry.basic_groups;
    assert!(
        !groups.is_empty(),
        "the Basic page lays no group out in a Ui of its own"
    );
    for (n, column) in columns.iter().enumerate() {
        // The next column starts at this one's right edge, rounded to a whole pixel.
        let inside =
            |r: &egui::Rect| r.left() >= column.left() - 0.5 && r.left() < column.right() - 1.0;
        let mut stack: Vec<egui::Rect> = groups
            .iter()
            .map(|(_, rect)| *rect)
            .filter(inside)
            .collect();
        stack.sort_by(|a, b| a.top().total_cmp(&b.top()));
        let [first, second, ..] = stack[..] else {
            panic!("column {n}: fewer than two groups");
        };
        let Some(heading) = records
            .iter()
            .filter(|r| r.info.kind == "heading" && second.contains_rect(r.rect))
            .map(|r| r.rect.top())
            .reduce(f32::min)
        else {
            panic!("column {n}: the second group has no heading");
        };
        assert!(
            (heading - first.bottom() - own.y).abs() < 0.5 && (heading - second.top()).abs() < 0.5,
            "column {n}: the second group's heading starts {} below the first group's bottom, \
             not {}, {} below its own Ui's top",
            heading - first.bottom(),
            own.y,
            heading - second.top()
        );
    }
}

/// Kinds the Basic page records for each group's controls, and how many of each.
const BASIC_CONTROLS: [(&str, &[(&str, usize)]); 20] = [
    (
        "Buttons",
        &[
            ("button (enabled)", 1),
            ("button (suggested action)", 1),
            ("button (disabled)", 1),
            ("tooltip button", 1),
            ("toggle button (off)", 1),
            ("toggle button (on)", 1),
            ("button (dialog default)", 1),
        ],
    ),
    (
        "Checkboxes",
        &[
            ("checkbox (unchecked)", 1),
            ("checkbox (checked)", 1),
            ("checkbox (disabled)", 1),
        ],
    ),
    ("Radio buttons", &[("RadioButton", 2)]),
    ("Drop-down", &[("ComboBox", 1)]),
    (
        "Text inputs",
        &[
            ("TextEdit (hint)", 1),
            ("TextEdit (single line)", 1),
            ("TextEdit (disabled)", 1),
            ("TextEdit (focused)", 1),
        ],
    ),
    ("Text area", &[("TextEdit (multiline)", 1)]),
    ("Slider", &[("Slider (horizontal)", 1)]),
    (
        "Switches",
        &[
            ("switch (off)", 1),
            ("switch (on)", 1),
            ("switch (disabled)", 1),
        ],
    ),
    ("Number input", &[("spin box", 1)]),
    ("Spinner", &[("Spinner", 1)]),
    ("Segmented control", &[("segmented control", 1)]),
    ("Card", &[("card", 1), ("card label", 1)]),
    (
        "Typography",
        &[
            ("Label (typography)", 4),
            ("Link", 1),
            ("Label (monospace)", 1),
        ],
    ),
    ("Separator", &[("Separator (horizontal)", 1)]),
    ("Progress bar", &[("ProgressBar", 1)]),
    ("List", &[("List", 1)]),
    // The icon buttons; the chosen set's open folder, where the set has one, is not counted: a
    // freedesktop theme the test's machine lacks shows none, never another set's.
    ("Icons", &[("icon button", 3), ("icon button, checked", 1)]),
    ("Tabs", &[("Tab · Basic", 2)]),
    (
        "Expander",
        &[
            ("Expander (expanded)", 1),
            ("expander body", 1),
            ("Expander (collapsed)", 1),
        ],
    ),
    ("Table", &[("Table", 1)]),
];

/// The Basic page shows every group of its spec (SC BASIC2), each in its column and in order:
/// under three presets, each group's heading is a label at its column's left edge below the
/// group before it, each column right of the one before, and every control of the group lies
/// between its heading and the next one. The list holds eight rows and shows three, the second
/// selected, its frame three rows and its border tall.
#[test]
fn the_basic_page_has_every_group_in_its_column() {
    use crate::pages::basic::{GROUPS, arrangement, column_count};
    let named: Vec<&str> = BASIC_CONTROLS.iter().map(|(group, _)| *group).collect();
    assert_eq!(
        GROUPS.to_vec(),
        named,
        "the controls are listed per group, in order"
    );
    for (preset, expected) in [("kde-breeze", 5), ("material-3", 4), ("adwaita", 5)] {
        let harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let count = column_count(
            &column_rule(&harness, egui::Theme::Light),
            harness.state().demo_state.content_width,
            harness.state().demo_state.segmented_width,
        );
        assert_eq!(count, expected, "{preset}: the column count");
        let columns: Vec<Vec<&str>> = arrangement(count)
            .iter()
            .map(|members| {
                members
                    .iter()
                    .filter_map(|&ix| GROUPS.get(ix).copied())
                    .collect()
            })
            .collect();
        let records = harness.state().registry.records();
        let page_left = records
            .iter()
            .find(|r| r.info.kind == "Central panel")
            .map(|r| r.rect.left())
            .unwrap_or_else(|| panic!("{preset}: no Central panel record"));
        let heading = |name: &str| {
            harness
                .query_all_by_role_and_label(Role::Label, name)
                .map(|n| n.rect())
                .find(|r| r.left() >= page_left)
                .unwrap_or_else(|| panic!("{preset}: no heading {name:?} on the page"))
        };
        let mut column_left = f32::MIN;
        for column in &columns {
            let tops: Vec<egui::Rect> = column.iter().map(|name| heading(name)).collect();
            let left = tops[0].left();
            assert!(
                left > column_left,
                "{preset}: {column:?} is not right of the column before"
            );
            column_left = left;
            for (i, (name, rect)) in column.iter().zip(&tops).enumerate() {
                assert!(
                    (rect.left() - left).abs() < 0.5,
                    "{preset}: {name:?} is not at its column's left edge"
                );
                let next = tops.get(i + 1).map_or(f32::MAX, |r| r.top());
                assert!(
                    rect.top() < next,
                    "{preset}: {name:?} is not above the next group"
                );
                let Some((_, controls)) = BASIC_CONTROLS.iter().find(|(g, _)| g == name) else {
                    panic!("{name:?} lists no controls");
                };
                for (kind, count) in *controls {
                    let found: Vec<egui::Rect> = records
                        .iter()
                        .filter(|r| r.info.kind == *kind)
                        .map(|r| r.rect)
                        .collect();
                    assert_eq!(found.len(), *count, "{preset}: {kind} under {name:?}");
                    // A record's rect is what is shown of the widget: one the page scrolled
                    // out of view has none to place.
                    for r in found.into_iter().filter(|r| r.is_positive()) {
                        assert!(
                            r.top() >= rect.bottom() - 0.5
                                && r.bottom() <= next + 0.5
                                && r.left() >= left - 0.5,
                            "{preset}: {kind} at {r:?} is not under {name:?} at {rect:?}"
                        );
                    }
                }
            }
        }
        // The list's rows, which a page that scrolls may show only in part (material-3's).
        if harness.state().page_scrolls {
            continue;
        }
        // The list's frame line: `list.container(NONE)`'s stroke where the installed 0.8.0
        // theme states its width and colour, else egui's own frame's, none (`list_frame`).
        let line = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .and_then(|r| {
                let part = r.list.container(native_theme::WidgetState::NONE);
                native_theme_egui::stroke_width_of(&part)
                    .filter(|_| native_theme_egui::stroke_color_of(&part).is_some())
            })
            .unwrap_or(egui::Frame::NONE.stroke.width);
        let list = records
            .iter()
            .find(|r| r.info.kind == "List")
            .map(|r| r.rect)
            .unwrap_or_else(|| panic!("{preset}: no List record"));
        let rows: Vec<egui::Rect> = records
            .iter()
            .filter(|r| r.info.kind == "List row")
            .map(|r| r.rect)
            .collect();
        assert_eq!(rows.len(), 8, "{preset}: the list's rows");
        // A record holds the rect a widget can be hovered in, clipped to what is shown
        // (`Response::interact_rect`): a row scrolled out of the list has none.
        let shown = rows.iter().filter(|r| r.is_positive()).count();
        assert_eq!(shown, 3, "{preset}: the rows the list shows");
        let row = rows[0].height();
        assert!(
            (list.height() - (3.0 * row + 2.0 * line)).abs() < 0.5,
            "{preset}: the list is {} tall, three {row} rows and a {line} border",
            list.height()
        );
        assert!(
            (list.width() - crate::pages::basic::BASIC_WIDE).abs() < 0.5,
            "{preset}: the list is {} wide",
            list.width()
        );
        assert_eq!(
            harness.state().demo_state.basic_list,
            Some(1),
            "Item 2 is selected"
        );
    }
}

/// The Basic page never needs sideways scrolling at the window's default size, 1280 × 720, in
/// both modes, under the three Linux presets, installed through the Theme row's path
/// ([`open_page_under`]): every element it places ends inside
/// the content panel, and it lays out the columns its rule counts from the panel's width. It may
/// be taller than its area (material-3 is): it then scrolls, and the test reports it. The
/// columns are as far apart as `column_count` counts them (M9-105), so the page fits at a
/// content width just above a count boundary too, where the counted columns hold the widest
/// control with nothing to spare: under macos-tahoe, which states no `layout.section_gap`,
/// installed directly (a preset of another platform here), at the five- and four-column
/// boundaries. It fits under every bundled preset at a text scale of 2.25 too (item 15(1) of the
/// round 2-3 review).
#[test]
fn the_basic_page_fits_the_window_across() {
    use crate::pages::basic::column_count;
    for preset in ["kde-breeze", "material-3", "adwaita"] {
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let harness = open_page_under(Page::Basic, theme, preset);
            fits_across(&harness, theme, preset);
        }
    }
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        for columns in [5, 4] {
            let mut harness = open_page_under(Page::Basic, theme, "macos-tahoe");
            let rule = column_rule(&harness, theme);
            assert_eq!(
                harness
                    .state()
                    .atlas
                    .resolved(theme)
                    .map(|r| r.layout.section_gap),
                Some(None),
                "macos-tahoe {theme:?} states a section gap"
            );
            let width =
                count_boundary(&rule, harness.state().demo_state.segmented_width, columns) + 1.0;
            set_content_width(&mut harness, width);
            let state = harness.state();
            assert!(
                (state.demo_state.content_width - width).abs() < 0.5,
                "macos-tahoe {theme:?}: the content is {} wide, not {width}",
                state.demo_state.content_width
            );
            assert_eq!(
                column_count(
                    &column_rule(&harness, theme),
                    state.demo_state.content_width,
                    state.demo_state.segmented_width,
                ),
                columns,
                "macos-tahoe {theme:?}: {width} is just above the {columns}-column boundary"
            );
            fits_across(&harness, theme, &format!("macos-tahoe at {width}"));
        }
    }
    // Every bundled preset at the largest text scale (item 15(1) of the round 2-3 review).
    for preset in native_theme::Preset::ALL.iter().map(|p| p.as_str()) {
        let harness = open_page_scaled(Page::Basic, preset, 2.25);
        fits_across(&harness, egui::Theme::Light, &format!("{preset} at 2.25"));
    }
}

/// [`the_basic_page_fits_the_window_across`]'s checks on `harness` as it is: the page counts
/// its columns from the content panel's width, lays that many out, and places every element
/// inside the panel.
fn fits_across(harness: &Harness<'_, App>, theme: egui::Theme, what: &str) {
    use crate::pages::basic::column_count;
    let state = harness.state();
    let places = state.registry.places();
    let Some(panel) = places.get("chrome.content").copied() else {
        panic!("{what} {theme:?}: no content panel placed");
    };
    assert!(
        (panel.width() - state.demo_state.content_width).abs() < 0.5,
        "{what} {theme:?}: the panel is {} wide, the page counts from {}",
        panel.width(),
        state.demo_state.content_width
    );
    let columns = places
        .keys()
        .filter(|id| id.starts_with("basic.column_"))
        .count();
    let count = column_count(
        &column_rule(harness, theme),
        state.demo_state.content_width,
        state.demo_state.segmented_width,
    );
    assert_eq!(columns, count, "{what} {theme:?}: the columns laid out");
    for (id, rect) in places.iter().filter(|(id, _)| id.starts_with("basic.")) {
        assert!(
            rect.right() <= panel.right() + 0.5,
            "{what} {theme:?}: {id} ends at {}, past the panel's {}",
            rect.right(),
            panel.right()
        );
    }
    if state.page_scrolls {
        println!("{what} {theme:?}: the Basic page scrolls");
    }
}

/// The least content width at which `column_count` lays `columns` columns out under `rule`,
/// with a Segmented control `segmented` wide, to a hundredth of a point.
fn count_boundary(rule: &crate::pages::basic::ColumnRule, segmented: f32, columns: usize) -> f32 {
    use crate::pages::basic::column_count;
    let (mut fewer, mut enough) = (0.0_f32, 4.0 * crate::WINDOW_SIZE.x);
    assert!(
        column_count(rule, enough, segmented) >= columns,
        "{columns} columns at no width"
    );
    while enough - fewer > 0.01 {
        let mid = 0.5 * (fewer + enough);
        if column_count(rule, mid, segmented) >= columns {
            enough = mid;
        } else {
            fewer = mid;
        }
    }
    enough
}

/// The window resized so the content panel is `width` wide: the side panel keeps its width, so
/// the panel grows with the window.
fn set_content_width(harness: &mut Harness<'_, App>, width: f32) {
    let mut window = crate::WINDOW_SIZE;
    for _ in 0..3 {
        let now = harness.state().demo_state.content_width;
        if (now - width).abs() < 0.01 {
            return;
        }
        window.x += width - now;
        harness.set_size(window);
        harness.run_steps(4);
    }
}

// ---------------------------------------------------------------------------
// The selected tab's outward corners: tab.active_outward_corner_radius
// ---------------------------------------------------------------------------

/// The showcase on its Basic page in `theme`, windows-11 installed through the Theme row's path
/// (`install_under`: a preset of another platform, which `--theme` does not take here), then
/// its 0.8.0 themes changed and installed as an install keeps them (`OldAtlas::edited`,
/// `App::adopt_pair`), at rest: each 0.8.0 theme, which the three tab bars read
/// (`demo::TabLook::of`), with `tab.active_outward_corner_radius` set to `radius` and
/// `edit_next` made of it. The preset
/// states 4 (G3 T15); the tests set the radius on the resolved themes, whose fields are public,
/// to try it unstated and at other values too.
fn open_curving_out(
    theme: egui::Theme,
    radius: Option<f32>,
    edit_next: impl Fn(&mut native_theme::ResolvedTheme),
) -> Result<Harness<'static, App>, String> {
    open_curving_out_at(theme, radius, 1.0, edit_next)
}

/// [`open_curving_out`] at `pixels_per_point` physical pixels per point.
fn open_curving_out_at(
    theme: egui::Theme,
    radius: Option<f32>,
    pixels_per_point: f32,
    edit_next: impl Fn(&mut native_theme::ResolvedTheme),
) -> Result<Harness<'static, App>, String> {
    let mut harness = open_at(
        theme,
        cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]),
        pixels_per_point,
    );
    harness.run_steps(4);
    install_under(&mut harness, theme, "windows-11");
    let atlas = harness.state().atlas.edited(|r| {
        r.tab.active_outward_corner_radius = radius;
        edit_next(r);
    })?;
    let ctx = harness.ctx.clone();
    harness.state_mut().adopt_pair(&ctx, atlas);
    harness.run_steps(4);
    harness.remove_cursor();
    harness.run_steps(2);
    Ok(harness)
}

/// The fill and the outline the selected tab `one_id` of the bar `bar_id` of [`TAB_BARS`] has
/// its flares painted in: the Basic bar's the ones egui draws that tab's frame in, its tab
/// scope's selected button's, which the connector writes from the installed 0.8.0 theme's
/// `tab.tab(SELECTED)` (`demo::TabLook::of`), on each of the three bars.
fn flare_paint(
    harness: &Harness<'_, App>,
    one_id: &str,
) -> Result<(egui::Color32, egui::Stroke), String> {
    let one = harness
        .state()
        .registry
        .places()
        .get(one_id)
        .copied()
        .ok_or_else(|| format!("{one_id} is not placed"))?;
    harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(s) if near_rect(s.rect, one) => Some((s.fill, s.stroke)),
            _ => None,
        })
        .ok_or_else(|| format!("{one_id}: no frame is painted on the tab"))
}

/// The three tab bars `demo::tab_bar` draws: each bar's element, its first tab's, which is the
/// selected one at start, and its second tab's.
const TAB_BARS: [[&str; 3]; 3] = [
    ["basic.tabs.bar", "basic.tabs.one", "basic.tabs.two"],
    [
        "chrome.page_tabs",
        "chrome.page_tabs.basic",
        "chrome.page_tabs.buttons",
    ],
    [
        "chrome.side_panel.inspector_tabs",
        "chrome.side_panel.inspector_tabs.widget",
        "chrome.side_panel.inspector_tabs.theme",
    ],
];

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn near_rect(a: egui::Rect, b: egui::Rect) -> bool {
    near(a.min.x, b.min.x)
        && near(a.min.y, b.min.y)
        && near(a.max.x, b.max.x)
        && near(a.max.y, b.max.y)
}

/// The shapes `harness` painted last, in paint order, each `Shape::Vec` opened into its
/// members: `table::Table` sets a row's and a title's fills as one `Shape::Vec` in a shape it
/// reserved before the cells.
fn flat_shapes(harness: &Harness<'_, App>) -> Vec<egui::Shape> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            other => out.push(other.clone()),
        }
    }
    let mut out = Vec::new();
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// The circles of the frame clipped to `square`, with their places in its paint order.
fn circles_in(
    shapes: &[egui::epaint::ClippedShape],
    square: egui::Rect,
) -> Vec<(usize, egui::epaint::CircleShape)> {
    shapes
        .iter()
        .enumerate()
        .filter_map(|(ix, clipped)| match &clipped.shape {
            egui::Shape::Circle(circle) if near_rect(clipped.clip_rect, square) => {
                Some((ix, *circle))
            }
            _ => None,
        })
        .collect()
}

/// The nearest and the farthest of `centre` that epaint tessellates the shapes clipped to
/// `square` at, the anti-aliasing fringe included.
fn tessellated_extent(
    harness: &Harness<'_, App>,
    square: egui::Rect,
    centre: egui::Pos2,
) -> (f32, f32) {
    let clipped: Vec<_> = harness
        .output()
        .shapes
        .iter()
        .filter(|s| near_rect(s.clip_rect, square))
        .cloned()
        .collect();
    let ppp = harness.ctx.pixels_per_point();
    let distances: Vec<f32> = harness
        .ctx
        .tessellate(clipped, ppp)
        .into_iter()
        .filter_map(|p| match p.primitive {
            egui::epaint::Primitive::Mesh(mesh) => Some(mesh),
            egui::epaint::Primitive::Callback(_) | egui::epaint::Primitive::Clear(_) => None,
        })
        .flat_map(|mesh| mesh.vertices.into_iter().map(|v| v.pos.distance(centre)))
        .collect();
    assert!(!distances.is_empty(), "nothing tessellated in {square:?}");
    (
        distances.iter().copied().fold(f32::INFINITY, f32::min),
        distances.iter().copied().fold(0.0, f32::max),
    )
}

/// The page tab of `page` as drawn: the part the strip's view leaves (`Record::rect`) and its
/// whole rectangle (`Record::whole`); the page tabs are recorded in `Page::ALL`'s order.
fn page_tab(harness: &Harness<'_, App>, page: Page) -> (egui::Rect, egui::Rect) {
    let index = Page::ALL
        .iter()
        .position(|p| *p == page)
        .expect("a page of Page::ALL");
    harness
        .state()
        .registry
        .records()
        .iter()
        .filter(|r| r.info.kind == "Tab · Page")
        .nth(index)
        .map(|r| (r.rect, r.whole))
        .unwrap_or_else(|| panic!("{page:?}: no page tab is recorded"))
}

/// `page`'s tab's left and right edges as shown and whole, unrounded, for a failure's message.
fn tab_edges(harness: &Harness<'_, App>, page: Page) -> String {
    let (shown, whole) = page_tab(harness, page);
    format!(
        "shown {} to {}, whole {} to {}",
        shown.left(),
        shown.right(),
        whole.left(),
        whole.right()
    )
}

/// Whether `page`'s tab lies wholly in the strip's view: the view leaves all of it, within half
/// a pixel, as the tests read egui's edges on its pixel grid: a tab scrolled to the view's end
/// can end a fraction of a pixel past it (the
/// no-default-features build: the Theme Map's tab whole to 1183.0313 in a view ending at 1183;
/// under `scripts/run_in_runner_env.sh`'s fonts, to 1204.25 in one ending at 1204).
fn page_tab_in_view(harness: &Harness<'_, App>, page: Page) -> bool {
    let (shown, whole) = page_tab(harness, page);
    let slack = 0.5 / harness.ctx.pixels_per_point();
    whole.width() > 0.0
        && (shown.left() - whole.left()).abs() <= slack
        && (shown.right() - whole.right()).abs() <= slack
}

/// The page tab strip brings the open page's tab wholly into view, as the iced showcase's strip
/// scrolls to it (`reveal_open_tab`), whichever way the page was opened: under material-3 at
/// the window's size, whose tabs are wider than the strip, the Theme Map's tab after the
/// showcase opens on it (`--tab theme-map`) and after a theme install, then the Basic tab and the
/// Theme Map's again after `Action::ShowPage`, which the palette, the menus and the pages
/// menu run. A sideways scroll of the user's own stands until the open page or the tabs change:
/// after a wheel over the strip, the Theme Map's tab is where the wheel moved it.
#[test]
fn the_page_tabs_scroll_the_open_tab_into_view() {
    let mut harness = open_scaled("material-3", "theme-map", 1.0);
    harness.run_steps(SETTLE);
    let cut = Page::ALL
        .iter()
        .filter(|p| !page_tab_in_view(&harness, **p))
        .count();
    assert!(
        cut > 0,
        "material-3: every page tab fits the strip, so none needs a scroll"
    );
    assert!(
        page_tab_in_view(&harness, Page::ThemeMap),
        "opened on theme-map: its tab is not wholly in view, {}",
        tab_edges(&harness, Page::ThemeMap)
    );
    let ctx = harness.ctx.clone();
    for page in [Page::Basic, Page::ThemeMap] {
        harness.state_mut().run_action(Action::ShowPage(page), &ctx);
        harness.run_steps(SETTLE);
        assert!(
            page_tab_in_view(&harness, page),
            "{page:?} shown: its tab is not wholly in view, {}",
            tab_edges(&harness, page)
        );
    }
    let before = page_tab(&harness, Page::ThemeMap).1;
    harness.hover_at(before.center());
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(before.width(), 0.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(SETTLE);
    let after = page_tab(&harness, Page::ThemeMap).1;
    assert!(
        after.left() > before.left() + ROW_SLACK,
        "a wheel over the strip moved nothing, or the strip scrolled back: the Theme Map's tab \
         at {} before, {} after",
        before.left(),
        after.left()
    );
}

/// docs/platform-facts.md §2.11 `active_outward_corner_radius`: under windows-11 with a radius
/// of 4 and its outline of 1, each of the three tab bars draws the selected tab's two flares
/// with the numbers every connector's test shares (GPUI Kit 0.8.0 spec §12.2) -- the left about
/// `(x0 - 3, y1 - 4)`, clipped to `[x0 - 3, x0 + 1] x [y1 - 4, y1]`, the right about
/// `(x1 + 3, y1 - 4)`, clipped to `[x1 - 1, x1 + 3] x [y1 - 4, y1]`; in each, the fill an
/// annulus from 3 to `4 * sqrt(2) + 1` in the selected tab's fill, then the outline one from 3
/// to 4 in its outline's colour ([`flare_paint`]: each bar's from the 0.8.0 tab scope).
/// epaint strokes a circle outside its
/// radius (`epaint-0.36.2` `src/tessellator.rs:1531`), so each annulus is a circle of its inner
/// radius stroked as wide as the annulus, and tessellated it reaches from 3 to
/// `4 * sqrt(2) + 1`. Under them, after every tab, a strip in the fill lays over the selected
/// tab's bottom edge, `[x0 + 1, x1 - 1] x [y1 - 1, y1]`. The first tab starts 4 further in than
/// with the radius unstated, and the Basic bar, as wide as its tabs, ends 4 after its last.
#[test]
fn the_tab_bars_draw_the_selected_tabs_outward_corners() -> Result<(), String> {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let square_feet = open_curving_out(theme, None, |_| {})?;
        let harness = open_curving_out(theme, Some(4.0), |_| {})?;
        let state = harness.state();
        assert_eq!(
            state
                .atlas
                .resolved(theme)
                .map(|r| r.tab.active_outward_corner_radius),
            Some(Some(4.0))
        );
        let far = 4.0 * std::f32::consts::SQRT_2 + 1.0;
        let shapes = &harness.output().shapes;
        let places = state.registry.places();
        let place = |places: &std::collections::BTreeMap<String, egui::Rect>, id: &str| {
            places
                .get(id)
                .copied()
                .unwrap_or_else(|| panic!("{theme:?}: {id} is not placed"))
        };
        for [bar_id, one_id, two_id] in TAB_BARS {
            let (bar, one, two) = (
                place(places, bar_id),
                place(places, one_id),
                place(places, two_id),
            );
            let (fill, outline) = flare_paint(&harness, one_id)?;
            assert_eq!(
                outline.width, 1.0,
                "{theme:?} {bar_id}: windows-11's outline"
            );
            let outline = outline.color;
            let drawn = egui::emath::GuiRounding::round_to_pixels(one, 1.0);
            let (x0, x1, y1) = (drawn.min.x, drawn.max.x, drawn.max.y);
            // (the square's left edge, the centre's x)
            let feet = [(x0 - 3.0, x0 - 3.0), (x1 - 1.0, x1 + 3.0)];
            let mut flares = Vec::new();
            for (left, cx) in feet {
                let square = egui::Rect::from_min_max(
                    egui::pos2(left, y1 - 4.0),
                    egui::pos2(left + 4.0, y1),
                );
                let centre = egui::pos2(cx, y1 - 4.0);
                let circles = circles_in(shapes, square);
                let expected = [(far - 3.0, fill), (1.0, outline)];
                assert_eq!(
                    circles.len(),
                    expected.len(),
                    "{theme:?} {one_id}: the flare in {square:?} is {circles:?}"
                );
                for ((ix, circle), (width, colour)) in circles.into_iter().zip(expected) {
                    assert!(
                        circle.center.distance(centre) < 1e-3
                            && near(circle.radius, 3.0)
                            && near(circle.stroke.width, width)
                            && circle.stroke.color == colour
                            && circle.fill == egui::Color32::TRANSPARENT,
                        "{theme:?} {one_id}: {circle:?} is not a ring from 3, {width} wide in \
                         {colour:?}, about {centre:?}"
                    );
                    flares.push(ix);
                }
                let (nearest, farthest) = tessellated_extent(&harness, square, centre);
                assert!(
                    (2.0..=3.5).contains(&nearest) && (far - 0.5..=far + 1.0).contains(&farthest),
                    "{theme:?} {one_id}: the flare is drawn from {nearest} to {farthest}, not \
                     from 3 to {far}"
                );
            }
            let strip =
                egui::Rect::from_min_max(egui::pos2(x0 + 1.0, y1 - 1.0), egui::pos2(x1 - 1.0, y1));
            let strips: Vec<usize> = shapes
                .iter()
                .enumerate()
                .filter_map(|(ix, clipped)| match &clipped.shape {
                    egui::Shape::Rect(r) if r.fill == fill && near_rect(r.rect, strip) => Some(ix),
                    _ => None,
                })
                .collect();
            let [strip_ix] = strips[..] else {
                panic!("{theme:?} {one_id}: the strip over its bottom edge is {strips:?}");
            };
            // Everything drawn within a tab, the strip and the flares aside.
            let in_tabs: Vec<usize> = shapes
                .iter()
                .enumerate()
                .filter(|(ix, clipped)| {
                    let at = clipped.shape.visual_bounding_rect();
                    *ix != strip_ix
                        && !flares.contains(ix)
                        && at.is_positive()
                        && [one, two]
                            .iter()
                            .any(|tab| tab.expand(0.5).contains_rect(at))
                })
                .map(|(ix, _)| ix)
                .collect();
            for tab in [one, two] {
                assert!(
                    shapes.iter().any(|c| {
                        let at = c.shape.visual_bounding_rect();
                        at.is_positive() && tab.expand(0.5).contains_rect(at)
                    }),
                    "{theme:?} {bar_id}: nothing drawn in the tab at {tab:?}"
                );
            }
            let first_flare = flares.iter().copied().min().unwrap_or_default();
            assert!(
                in_tabs.iter().all(|ix| *ix < strip_ix) && strip_ix < first_flare,
                "{theme:?} {bar_id}: the tabs at {in_tabs:?}, the strip at {strip_ix}, the \
                 flares at {flares:?}"
            );
            let before = square_feet.state().registry.places();
            let (bar_before, one_before) = (place(before, bar_id), place(before, one_id));
            assert!(
                near(
                    (one.min.x - bar.min.x) - (one_before.min.x - bar_before.min.x),
                    4.0
                ),
                "{theme:?} {one_id}: the first tab starts {} in, {} with the radius unstated",
                one.min.x - bar.min.x,
                one_before.min.x - bar_before.min.x
            );
        }
        let (bar, two) = (
            place(places, "basic.tabs.bar"),
            place(places, "basic.tabs.two"),
        );
        assert!(
            near(bar.max.x - two.max.x, 4.0),
            "{theme:?}: the Basic bar ends {} after its last tab",
            bar.max.x - two.max.x
        );
    }
    Ok(())
}

/// At a fractional scale, 1.25 physical pixels per point, each flare is placed from the selected
/// tab's rectangle rounded to physical pixels, the one epaint strokes the tab's frame on, so the
/// curve meets the side edge it continues: in each of the three bars the two flares' circles lie
/// about `(x0 - 3, y1 - 4)` and `(x1 + 3, y1 - 4)` of the rounded rectangle, clipped to their
/// squares about it; and some selected tab lies off the pixel grid, so the rounding shows.
#[test]
fn at_a_fractional_scale_the_flares_sit_on_the_tabs_pixel_grid() -> Result<(), String> {
    use egui::emath::GuiRounding as _;
    let ppp = 1.25;
    let harness = open_curving_out_at(egui::Theme::Light, Some(4.0), ppp, |_| {})?;
    assert!(near(harness.ctx.pixels_per_point(), ppp));
    let shapes = &harness.output().shapes;
    let places = harness.state().registry.places();
    let mut off_grid = Vec::new();
    for [_, one_id, _] in TAB_BARS {
        let Some(one) = places.get(one_id).copied() else {
            panic!("{one_id} is not placed");
        };
        let tab = one.round_to_pixels(ppp);
        if !near_rect(tab, one) {
            off_grid.push(one_id);
        }
        let (x0, x1, y1) = (tab.min.x, tab.max.x, tab.max.y);
        // (the square's left edge, the centre's x)
        for (left, cx) in [(x0 - 3.0, x0 - 3.0), (x1 - 1.0, x1 + 3.0)] {
            let square =
                egui::Rect::from_min_max(egui::pos2(left, y1 - 4.0), egui::pos2(left + 4.0, y1));
            let centre = egui::pos2(cx, y1 - 4.0);
            let circles = circles_in(shapes, square);
            assert!(
                circles.len() == 2
                    && circles
                        .iter()
                        .all(|(_, circle)| circle.center.distance(centre) < 1e-3),
                "{one_id} at {one:?}, {tab:?} rounded: the flare in {square:?} is {circles:?}, \
                 not two rings about {centre:?}"
            );
        }
    }
    assert!(
        !off_grid.is_empty(),
        "no selected tab lies off the pixel grid at {ppp}, so the rounding is not seen"
    );
    Ok(())
}

/// Without an outline (`tab.tab(SELECTED)`'s stroke none on the installed 0.8.0 theme), each
/// flare is the fill alone, an annulus from the radius, 4, to `4 * sqrt(2) + 1`, in a square at
/// the tab's outer edge, and no strip covers a bottom edge the tab does not have.
#[test]
fn without_an_outline_the_fill_begins_at_the_radius() -> Result<(), String> {
    use native_theme::{PartPatch, Stroke, TabRule, ThemePatch, WidgetState};
    let harness = open_curving_out(egui::Theme::Light, Some(4.0), |r| {
        r.apply_patch(
            &ThemePatch::new().tab(
                TabRule::new()
                    .states(WidgetState::SELECTED)
                    .tab(PartPatch::new().stroke(Stroke::None)),
            ),
        );
    })?;
    let far = 4.0 * std::f32::consts::SQRT_2 + 1.0;
    let shapes = &harness.output().shapes;
    for [bar_id, one_id, _] in TAB_BARS {
        let (fill, outline) = flare_paint(&harness, one_id)?;
        assert_eq!(outline.width, 0.0, "{bar_id}: the outline is still drawn");
        let one = harness
            .state()
            .registry
            .places()
            .get(one_id)
            .copied()
            .ok_or_else(|| format!("{one_id} is not placed"))?;
        let drawn = egui::emath::GuiRounding::round_to_pixels(one, 1.0);
        let (x0, x1, y1) = (drawn.min.x, drawn.max.x, drawn.max.y);
        for (left, cx) in [(x0 - 4.0, x0 - 4.0), (x1, x1 + 4.0)] {
            let square =
                egui::Rect::from_min_max(egui::pos2(left, y1 - 4.0), egui::pos2(left + 4.0, y1));
            let centre = egui::pos2(cx, y1 - 4.0);
            let circles = circles_in(shapes, square);
            assert!(
                matches!(circles[..], [(_, circle)] if circle.center.distance(centre) < 1e-3
                    && near(circle.radius, 4.0)
                    && near(circle.stroke.width, far - 4.0)
                    && circle.stroke.color == fill),
                "{one_id}: the flare in {square:?} is {circles:?}"
            );
        }
        assert!(
            !shapes.iter().any(|c| matches!(&c.shape,
                egui::Shape::Rect(r) if r.fill == fill && near(r.rect.max.y, y1)
                    && near(r.rect.height(), 0.0))),
            "{one_id}: a strip over a bottom edge of no width"
        );
    }
    Ok(())
}

/// With the radius unstated on the installed 0.8.0 theme, or stated as one no tab bar draws (0,
/// not finite), no circle is drawn and no strip: the selected tab keeps its bottom edge, where
/// the unpatched windows-11 0.8.0 theme states 4.
#[test]
fn without_the_radius_the_tab_bars_draw_no_flares() -> Result<(), String> {
    let mut plain = open(
        egui::Theme::Light,
        cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]),
    );
    install_under(&mut plain, egui::Theme::Light, "windows-11");
    let unpatched = plain
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?
        .tab
        .active_outward_corner_radius;
    assert_eq!(
        unpatched,
        Some(4.0),
        "the unpatched windows-11 states no radius of 4, so the case proves nothing"
    );
    for radius in [None, Some(0.0), Some(f32::NAN)] {
        let harness = open_curving_out(egui::Theme::Light, radius, |_| {})?;
        let shapes = &harness.output().shapes;
        let circles: Vec<_> = shapes
            .iter()
            .filter(|c| match &c.shape {
                egui::Shape::Circle(circle) => TAB_BARS.iter().any(|[bar, ..]| {
                    harness
                        .state()
                        .registry
                        .places()
                        .get(*bar)
                        .is_some_and(|b| b.expand(8.0).contains(circle.center))
                }),
                _ => false,
            })
            .collect();
        assert!(circles.is_empty(), "{radius:?}: circles drawn: {circles:?}");
        for [_, one_id, _] in TAB_BARS {
            let (fill, _) = flare_paint(&harness, one_id)?;
            let one = harness
                .state()
                .registry
                .places()
                .get(one_id)
                .copied()
                .ok_or_else(|| format!("{one_id} is not placed"))?;
            let strip = egui::Rect::from_min_max(
                egui::pos2(one.min.x + 1.0, one.max.y - 1.0),
                egui::pos2(one.max.x - 1.0, one.max.y),
            );
            assert!(
                !shapes.iter().any(|c| matches!(&c.shape,
                    egui::Shape::Rect(r) if r.fill == fill && near_rect(r.rect, strip))),
                "{radius:?} {one_id}: a strip over the bottom edge"
            );
        }
    }
    Ok(())
}

/// With a bottom indicator and the radius both stated, no strip is painted, since the line
/// covers the bottom edge, and the flares are painted over the line as without it, on each of
/// the three bars: the installed 0.8.0 theme's `tab.indicator(SELECTED)`'s fill and exact height
/// and `tab.indicator_side`.
#[test]
fn a_bottom_indicator_lies_under_the_flares() -> Result<(), String> {
    use native_theme::{
        Color, Paint, PartPatch, TabIndicatorSide, TabRule, ThemePatch, WidgetState,
    };
    let magenta = Color::from_srgb8(255, 0, 255, 255);
    let harness = open_curving_out(egui::Theme::Light, Some(4.0), |r| {
        r.apply_patch(
            &ThemePatch::new().tab(
                TabRule::new().states(WidgetState::SELECTED).indicator(
                    PartPatch::new()
                        .fill(Paint::Solid(magenta))
                        .min_size([None, Some(2.0)])
                        .max_size([None, Some(2.0)]),
                ),
            ),
        );
        r.tab.indicator_side = Some(TabIndicatorSide::Bottom);
    })?;
    let shapes = &harness.output().shapes;
    let accent = egui::Color32::from_rgb(255, 0, 255);
    for [_, one_id, _] in TAB_BARS {
        let (fill, _) = flare_paint(&harness, one_id)?;
        let one = harness
            .state()
            .registry
            .places()
            .get(one_id)
            .copied()
            .ok_or_else(|| format!("{one_id} is not placed"))?;
        let drawn = egui::emath::GuiRounding::round_to_pixels(one, 1.0);
        let (x0, x1, y1) = (drawn.min.x, drawn.max.x, drawn.max.y);
        let strip =
            egui::Rect::from_min_max(egui::pos2(x0 + 1.0, y1 - 1.0), egui::pos2(x1 - 1.0, y1));
        assert!(
            !shapes.iter().any(|c| matches!(&c.shape,
                egui::Shape::Rect(r) if r.fill == fill && near_rect(r.rect, strip))),
            "{one_id}: a strip under the bottom line"
        );
        let line = egui::Rect::from_min_max(egui::pos2(one.min.x, one.max.y - 2.0), one.max);
        let lines: Vec<usize> = shapes
            .iter()
            .enumerate()
            .filter_map(|(ix, c)| match &c.shape {
                egui::Shape::Rect(r) if r.fill == accent && near_rect(r.rect, line) => Some(ix),
                _ => None,
            })
            .collect();
        let [line_ix] = lines[..] else {
            return Err(format!("{one_id}: the bottom line is {lines:?}"));
        };
        for left in [x0 - 3.0, x1 - 1.0] {
            let square =
                egui::Rect::from_min_max(egui::pos2(left, y1 - 4.0), egui::pos2(left + 4.0, y1));
            let circles = circles_in(shapes, square);
            assert_eq!(
                circles.len(),
                2,
                "{one_id}: the flare in {square:?} is {circles:?}"
            );
            assert!(
                circles.iter().all(|(ix, _)| line_ix < *ix),
                "{one_id}: the line at {line_ix} over the flares at {circles:?}"
            );
        }
    }
    Ok(())
}

/// The Basic page's column rule makes room for both of the selected tab's flares, as the gpui
/// page's does: under windows-11's 0.8.0 theme, whose widest fixed-width control is the two
/// tabs, a page whose fifth holds the two tabs and 4px more lays out five columns, and four once
/// the theme states an outward corner radius of 4, whose two flares need 8; five again for a
/// radius the tab bar draws no flares for, 0, negative or not finite. The page counts on the
/// installed 0.8.0 theme: a patched radius lays out fewer columns.
#[test]
fn the_basic_page_makes_room_for_both_flares() -> Result<(), String> {
    use crate::pages::basic::{ColumnRule, column_count};
    use native_theme::{Preset, Theme, ThemeContext, WidgetState};
    let own = egui::Style::default();
    let mut stated = Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    stated.tab.active_outward_corner_radius = Some(4.0);
    let mut unstated = stated.clone();
    unstated.tab.active_outward_corner_radius = None;
    let rule = ColumnRule::of(Some(&unstated), &own);
    let gutter = if rule.overlay { 0.0 } else { rule.groove };
    let tab_min = stated.tab.tab(WidgetState::NONE).min_size[0]
        .ok_or("windows-11 states no tab.tab(NONE).min_size[0]")?;
    let tabs = tab_min + tab_min + stated.tab.item_gap.unwrap_or_default();
    assert_eq!(
        rule.widest, tabs,
        "windows-11's widest fixed-width control is the two tabs"
    );
    let content = 5.0 * (tabs + 4.0) + 4.0 * rule.gap + rule.margin + rule.margin + gutter;
    assert_eq!(
        column_count(&rule, content, 0.0),
        5,
        "without outward corners the two tabs fit a fifth"
    );
    assert_eq!(
        column_count(&ColumnRule::of(Some(&stated), &own), content, 0.0),
        4,
        "the two tabs and both flares do not fit a fifth"
    );
    for radius in [0.0, -1.0, f32::NAN] {
        let mut undrawn = stated.clone();
        undrawn.tab.active_outward_corner_radius = Some(radius);
        assert_eq!(
            column_count(&ColumnRule::of(Some(&undrawn), &own), content, 0.0),
            5,
            "a radius of {radius} keeps room for flares the bar does not draw"
        );
    }
    // The page counts on the installed 0.8.0 theme: kde-breeze, whose tabs curve out on
    // neither model, patched to a radius whose two flares fill a fifth of the page, lays out
    // fewer columns than it does unpatched.
    let laid = |harness: &Harness<'_, App>| {
        harness
            .state()
            .registry
            .places()
            .keys()
            .filter(|id| id.starts_with("basic.column_"))
            .count()
    };
    let stock = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    assert_eq!(
        stock
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .map(|r| r.tab.active_outward_corner_radius),
        Some(None),
        "kde-breeze's tabs curve out"
    );
    let flare = stock.state().demo_state.content_width / 10.0;
    let (patched, r) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |_| {
        Some(
            native_theme::ThemePatch::new().widget_rules(
                native_theme::WidgetPatchMap::new()
                    .tab(native_theme::TabPatch::new().active_outward_corner_radius(flare)),
            ),
        )
    })?;
    assert_eq!(r.tab.active_outward_corner_radius, Some(flare));
    assert!(
        laid(&patched) < laid(&stock),
        "kde-breeze: {} columns under a patched outward radius of {flare}, {} without",
        laid(&patched),
        laid(&stock)
    );
    Ok(())
}

/// 0.8.0 spec §10 rule 0, per length: the Basic page's column rule takes a layout length the theme
/// leaves unstated as the space egui itself puts at that place, never 0 — the page margin as
/// egui's own central panel margin (egui-0.37.0 `src/containers/frame.rs:191-193`,
/// `inner_margin(8)`), the gap between columns and between a row's widgets as the page style's
/// `item_spacing.x` (`Ui::columns`, `src/ui.rs:2665`) — under kde-breeze's 0.8.0 theme with its
/// window margin, section gap and widget gap unstated, and without a 0.8.0 theme; a stated length
/// is the theme's. The page style's item spacing is set apart from egui's default, so the rule is
/// seen to read it.
#[test]
fn the_column_rule_takes_an_unstated_layout_length_as_egui_s_own() -> Result<(), String> {
    use crate::pages::basic::ColumnRule;
    use native_theme::{Preset, Theme, ThemeContext};
    let mut own = egui::Style::default();
    own.spacing.item_spacing = egui::vec2(5.0, 2.0);
    let stated = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let mut unstated = stated.clone();
    unstated.layout.window_margin = None;
    unstated.layout.section_gap = None;
    unstated.layout.widget_gap = None;
    for (what, r) in [("unstated", Some(&unstated)), ("no 0.8.0 theme", None)] {
        let rule = ColumnRule::of(r, &own);
        assert_eq!(rule.margin, 8.0, "{what}: egui's own central panel margin");
        assert_eq!(rule.gap, 5.0, "{what}: egui's own gap between columns");
        assert_eq!(
            rule.widget_gap, 5.0,
            "{what}: egui's own gap between a row's widgets"
        );
    }
    let rule = ColumnRule::of(Some(&stated), &own);
    let layout = &stated.layout;
    assert_eq!(
        Some(rule.margin),
        layout.window_margin,
        "kde-breeze's window margin"
    );
    assert_eq!(
        Some(rule.gap),
        layout.section_gap,
        "kde-breeze's section gap (kde.md U33)"
    );
    let adwaita = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_eq!(
        Some(ColumnRule::of(Some(&adwaita), &own).gap),
        adwaita.layout.section_gap,
        "adwaita's section gap"
    );
    assert_eq!(
        Some(rule.widget_gap),
        layout.widget_gap,
        "kde-breeze's widget gap"
    );
    let margin = layout
        .window_margin
        .ok_or("kde-breeze states no window margin")?;
    assert_ne!(margin, 8.0, "kde-breeze's margin is not egui's own");
    Ok(())
}

/// 0.8.0 spec §10 rule 0 for the scroll bar (G2 review fix 3): the connector writes the egui scroll
/// style only where the theme states both the groove's and the thumb's width (`style/derived.rs`,
/// `apply_base`), else egui's own `ScrollStyle` stays, so the column rule takes the bar's
/// floating and its width both from the theme only then, and else both from the page style:
/// under every bundled preset in both schemes the rule's bar is the one the installed style
/// lays out, floating where egui's style floats and as wide as it allocates (its `bar_width`
/// where it floats, `allocated_width()` where it does not); and with a page style whose scroll
/// style is set apart from egui's default, the rule takes the theme's bar exactly where both
/// widths are stated, and the page style's where either is not (every bundled preset states
/// both today, in both schemes, so only a theme of the future reaches the page style's bar).
#[test]
fn the_column_rule_takes_the_scroll_bar_the_connector_lays_out() -> Result<(), String> {
    use crate::pages::basic::ColumnRule;
    use native_theme::{Orientation, Preset, StyleQuery, WidgetState};
    let vertical = || StyleQuery::<()>::new(WidgetState::NONE).orientation(Orientation::Vertical);
    let mut own = egui::Style::default();
    own.spacing.scroll.floating = !own.spacing.scroll.floating;
    own.spacing.scroll.bar_width += 3.0;
    for preset in Preset::ALL.iter().map(|p| p.as_str()) {
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let harness = open_page_under(Page::Basic, theme, preset);
            let r = harness
                .state()
                .atlas
                .resolved(theme)
                .ok_or_else(|| format!("{preset} {theme:?}: no 0.8.0 theme installed"))?;
            let style = harness.ctx.style_of(theme);
            let laid = &style.spacing.scroll;
            let rule = column_rule(&harness, theme);
            assert_eq!(
                rule.overlay, laid.floating,
                "{preset} {theme:?}: the rule's bar floats where the installed style's does not, \
                 or the reverse"
            );
            let width = if laid.floating {
                laid.bar_width
            } else {
                laid.allocated_width()
            };
            assert!(
                (rule.groove - width).abs() < 1e-4,
                "{preset} {theme:?}: the rule's groove {} against the installed style's {width}",
                rule.groove
            );
            let groove = r.scrollbar.track(vertical()).min_size[0];
            let thumb = r.scrollbar.thumb(vertical()).min_size[0];
            let apart = ColumnRule::of(Some(r), &own);
            match (groove, thumb) {
                (Some(groove), Some(_)) => {
                    assert_eq!(
                        (apart.overlay, apart.groove),
                        (r.scrollbar.overlay_mode, groove),
                        "{preset} {theme:?}: both widths stated, the bar is not the theme's"
                    );
                }
                _ => assert_eq!(
                    (apart.overlay, apart.groove),
                    (own.spacing.scroll.floating, own.spacing.scroll.bar_width),
                    "{preset} {theme:?}: a width unstated, the bar is not the page style's"
                ),
            }
        }
    }
    Ok(())
}

/// 0.8.0 spec §10 rule 0 for `tab.item_gap` (ES-G2d question 3): the column rule counts the two
/// tabs the gap the tab bar lays them out apart, `tab.item_gap` where stated and else the page
/// style's `item_spacing.x`, which the tab scope keeps (`demo::TabLook::of`), never 0: under
/// windows-11's 0.8.0 theme, whose widest fixed-width control is the two tabs, with its tab gap
/// unstated, the widest control grows with the page style's `item_spacing.x`, set to two
/// different values; with the gap stated, it is the theme's whatever the style's.
#[test]
fn the_column_rule_counts_an_unstated_tab_gap_as_the_rows_own() -> Result<(), String> {
    use crate::pages::basic::ColumnRule;
    use native_theme::{Preset, Theme, ThemeContext, WidgetState};
    let stated = Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let mut unstated = stated.clone();
    unstated.tab.item_gap = None;
    let tab_min = stated.tab.tab(WidgetState::NONE).min_size[0]
        .ok_or("windows-11 states no tab.tab(NONE).min_size[0]")?;
    let flare = crate::demo::outward_radius(&stated).unwrap_or_default();
    let item_gap = stated
        .tab
        .item_gap
        .ok_or("windows-11 states no tab.item_gap")?;
    let mut widest = Vec::new();
    for x in [5.0, 13.0] {
        let mut own = egui::Style::default();
        own.spacing.item_spacing.x = x;
        let tabs = 2.0 * tab_min + 2.0 * flare;
        let rule = ColumnRule::of(Some(&unstated), &own);
        assert_eq!(
            rule.widest,
            tabs + x,
            "item_spacing.x {x}: windows-11's two tabs with the gap unstated are not the widest \
             control, or not that gap apart"
        );
        assert_eq!(
            ColumnRule::of(Some(&stated), &own).widest,
            tabs + item_gap,
            "item_spacing.x {x}: a stated tab gap is not the theme's"
        );
        widest.push(rule.widest);
    }
    assert_ne!(
        widest.first(),
        widest.last(),
        "the rule reads no item spacing"
    );
    Ok(())
}

/// The Basic page's tabs on the 0.8.0 model (`demo::TabLook::of`): under each bundled preset
/// that leaves `tab.item_gap` unstated (ios-13, macos-monterey, macos-tahoe, material-3), the two
/// tabs stand the tab scope's own `item_spacing.x` apart (0.8.0 spec §10 rule 0), the gap egui lays
/// a row's widgets out by and where stated the connector's `layout.widget_gap`, not side by side
/// as 0.7.2 drew them, and the bar's Widget Info names it; under one stating it (kde-breeze),
/// the stated gap. A patched `tab.tab(NONE).min_size[0]` widens the tabs, so the page reads the
/// 0.8.0 theme.
#[test]
fn the_basic_tabs_stand_the_tab_scopes_gap_apart() -> Result<(), String> {
    use native_theme::{PartPatch, Preset, TabRule, ThemePatch};
    let mut unstated = Vec::new();
    for preset in Preset::ALL.iter().map(|p| p.as_str()) {
        let harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let state = harness.state();
        let r = state
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?;
        // The tab scope's `item_spacing.x`: `tab.item_gap`, else the base style's, which the
        // connector writes from `layout.widget_gap`, else egui's own (egui-0.37.0
        // `src/style.rs:1565`).
        let gap = match r.tab.item_gap {
            Some(gap) => gap,
            None => {
                unstated.push(preset);
                r.layout
                    .widget_gap
                    .unwrap_or(egui::Style::default().spacing.item_spacing.x)
            }
        };
        let places = state.registry.places();
        let [one, two] = ["basic.tabs.one", "basic.tabs.two"].map(|id| places.get(id).copied());
        let (Some(one), Some(two)) = (one, two) else {
            return Err(format!("{preset}: a Basic tab is not placed"));
        };
        assert!(
            near(two.left() - one.right(), gap),
            "{preset}: the Basic tabs stand {} apart, the tab scope's gap is {gap}",
            two.left() - one.right()
        );
        if r.tab.item_gap.is_none() {
            assert!(gap > 0.0, "{preset}: the tab scope's own gap is {gap}");
            let why: Vec<&str> = state
                .registry
                .records()
                .iter()
                .filter(|record| record.info.kind == "TabBar · Basic")
                .flat_map(|record| record.info.not_themeable.iter())
                .filter(|(what, why)| {
                    *what == "the gap between tabs" && why.contains("tab.item_gap")
                })
                .map(|(_, why)| why.as_str())
                .collect();
            assert!(
                !why.is_empty(),
                "{preset}: the Basic bar's Widget Info names no unstated tab gap"
            );
            // the gap's home: layout.widget_gap where the theme states it, else egui's own
            assert!(
                why.iter().all(|why| {
                    why.contains("layout.widget_gap") == r.layout.widget_gap.is_some()
                        && why.contains("egui's own") == r.layout.widget_gap.is_none()
                }),
                "{preset}: the unstated tab gap named {why:?}, layout.widget_gap {:?}",
                r.layout.widget_gap
            );
        }
    }
    assert_eq!(
        unstated,
        ["macos-monterey", "macos-tahoe", "material-3", "ios-13"],
        "the presets leaving tab.item_gap unstated"
    );
    let stock = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    let one = stock
        .state()
        .registry
        .places()
        .get("basic.tabs.one")
        .copied()
        .ok_or("kde-breeze: the first Basic tab is not placed")?;
    let wide = 2.0 * one.width();
    let (patched, r) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |_| {
        Some(
            ThemePatch::new()
                .tab(TabRule::new().tab(PartPatch::new().min_size([Some(wide), None]))),
        )
    })?;
    assert_eq!(
        r.tab.tab(native_theme::WidgetState::NONE).min_size[0],
        Some(wide)
    );
    let one = patched
        .state()
        .registry
        .places()
        .get("basic.tabs.one")
        .copied()
        .ok_or("kde-breeze patched: the first Basic tab is not placed")?;
    assert!(
        near(one.width(), wide),
        "kde-breeze: the first Basic tab is {} wide under a least width of {wide}",
        one.width()
    );
    Ok(())
}

/// A page's section headings are set in the installed 0.8.0 theme's section-heading role
/// (`native_theme_egui::text_role_font`, `text_role_line_height`, `text_role_weight`), as the iced
/// showcase's section titles are: its size and line height, and at the body's weight
/// (`native_theme_egui::font_weight`) in the proportional family; at another weight (adwaita's) in the face
/// registered at that weight, where the fonts hold one, and the proportional family where they
/// do not.
#[test]
fn section_headings_take_the_section_heading_role() -> Result<(), String> {
    let mut other_weight = Vec::new();
    for preset in ["kde-breeze", TEST_PRESET, "adwaita"] {
        let harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .cloned()
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?;
        let role = native_theme_egui::TextRole::SectionHeading;
        let size = native_theme_egui::text_role_font(&r, role).size;
        let line_height = native_theme_egui::text_role_line_height(&r, role);
        // The page's own "Buttons" heading, not the page tab of that name.
        let headings: Vec<egui::Rect> = harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == "heading")
            .map(|r| r.rect)
            .collect();
        let shapes = harness.output().shapes.clone();
        let heading = shapes.iter().find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text)
                if text.galley.job.text == "Buttons"
                    && headings.iter().any(|r| r.contains(text.pos)) =>
            {
                text.galley.job.sections.first().map(|s| s.format.clone())
            }
            _ => None,
        });
        let Some(format) = heading else {
            panic!("{preset}: no \"Buttons\" heading was painted");
        };
        assert_eq!(format.font_id.size, size, "{preset}: heading size");
        assert_eq!(
            format.line_height,
            Some(line_height),
            "{preset}: heading line height"
        );
        let weight = native_theme_egui::text_role_weight(&r, role);
        let body = native_theme_egui::font_weight(&r).map_err(|e| format!("{preset}: {e}"))?;
        if weight == body {
            assert_eq!(
                format.font_id.family,
                egui::FontFamily::Proportional,
                "{preset}: a heading at the body's weight is in the body's face"
            );
        } else {
            other_weight.push(preset);
            let named = crate::demo::weight_family(weight);
            let held = harness
                .ctx
                .fonts(|f| f.definitions().families.contains_key(&named));
            let expected = if held {
                named
            } else {
                egui::FontFamily::Proportional
            };
            assert_eq!(
                format.font_id.family, expected,
                "{preset}: a heading at {weight} over a {body} body"
            );
        }
    }
    assert!(
        other_weight.contains(&"adwaita"),
        "adwaita's heading is not at the body's weight: {other_weight:?}"
    );
    Ok(())
}

/// `--pointer X,Y` is two whole logical pixels; anything else holds no pointer and is kept for
/// `main` to report, a missing value included.
#[test]
fn the_pointer_flag_is_a_point() {
    let parse = |args: &[&str]| CliArgs::parse(args.iter().map(|a| (*a).to_string()));
    let held = parse(&["--pointer", "349,175", "--press"]);
    assert_eq!((held.pointer, held.press), (Some((349, 175)), true));
    assert_eq!(held.bad_pointer, None);
    for bad in ["349", "x,1", "1,-2", ""] {
        let cli = parse(&["--pointer", bad]);
        assert_eq!(cli.pointer, None, "{bad:?}");
        assert_eq!(cli.bad_pointer.as_deref(), Some(bad), "{bad:?}");
    }
    assert_eq!(parse(&["--pointer"]).bad_pointer.as_deref(), Some(""));
    assert_eq!(parse(&["--press"]).pointer, None);
    assert_eq!(parse(&["--press"]).bad_pointer, None);
}

/// `--pointer` holds the pointer over a control and `--press` holds the primary button down
/// there (`App::raw_input_hook`), for captures where nothing can drive the pointer: the Basic
/// page's first button is filled with the installed 0.8.0 theme's `button.body(HOVER).fill`,
/// and pressed with `button.body(PRESSED).fill`, each stated under kde-breeze light.
#[test]
fn a_held_pointer_hovers_and_presses_the_control_under_it() -> Result<(), String> {
    use native_theme::WidgetState;
    let args = [("--theme", TEST_PRESET), ("--tab", "basic")];
    let mut probe = open(egui::Theme::Light, cli(&args));
    install_under(&mut probe, egui::Theme::Light, "kde-breeze");
    let Some(rect) = probe
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "button (enabled)")
        .map(|r| r.rect)
    else {
        panic!("no button (enabled) record");
    };
    let r = probe
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .cloned()
        .ok_or("no 0.8.0 theme installed")?;
    let fill = |state| {
        crate::demo::drawn_state_fill(&r.button.body(state))
            .ok_or_else(|| format!("kde-breeze states no button fill for {state:?}"))
    };
    let (hovered, pressed) = (fill(WidgetState::HOVER)?, fill(WidgetState::PRESSED)?);
    for (press, fill) in [(false, Some(hovered)), (true, Some(pressed))] {
        let mut args = cli(&args);
        args.pointer = Some((rect.center().x as u16, rect.center().y as u16));
        args.press = press;
        let mut harness = open(egui::Theme::Light, args);
        install_under(&mut harness, egui::Theme::Light, "kde-breeze");
        for _ in 0..16u32 {
            let ctx = harness.ctx.clone();
            let mut input = std::mem::take(harness.input_mut());
            input.time = Some(held_step_time(&ctx));
            eframe::App::raw_input_hook(harness.state_mut(), &ctx, &mut input);
            *harness.input_mut() = input;
            harness.step();
        }
        let drawn = harness
            .output()
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) if r.rect == rect => Some(r.fill),
                _ => None,
            });
        assert_eq!(drawn, fill, "press {press}: the button's fill");
    }
    Ok(())
}

/// The Basic page's plain buttons are the widgets crate's, as the toggle pair beside them (the
/// comparison with Breeze, row 11): under kde-breeze light, whose push button casts a shadow row
/// below it (kde-more.md K7), the plain, tooltip and dialog default buttons each paint as many
/// shapes reaching past their box as the toggle that is off, which paints some.
#[test]
fn the_basic_plain_buttons_cast_the_toggles_shadow() -> Result<(), String> {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    harness.run_steps(4);
    let places = harness.state().registry.places();
    let outer = |id: &str| -> Result<usize, String> {
        let rect = places
            .get(id)
            .copied()
            .ok_or_else(|| format!("{id} is not placed"))?;
        Ok(harness
            .output()
            .shapes
            .iter()
            .filter(|c| !matches!(c.shape, egui::Shape::Text(_)))
            .map(|c| c.shape.visual_bounding_rect())
            .filter(|b| b.intersects(rect) && !rect.expand(0.5).contains_rect(*b))
            .filter(|b| b.width() < 2.0 * rect.width())
            .count())
    };
    let off = outer("basic.buttons.toggle_off")?;
    assert!(
        off > 0,
        "the toggle casts no shadow, so this proves nothing"
    );
    for id in [
        "basic.buttons.default",
        "basic.buttons.tooltip",
        "basic.buttons.dialog_default",
    ] {
        assert_eq!(outer(id)?, off, "{id} is not drawn as the toggle beside it");
    }
    Ok(())
}

/// The Basic page's dialog default button is the widgets crate's: under kde-breeze light, which
/// gives it a look of its own, the default kind, filled at rest in its own fill
/// (`default_button`'s, `button.body(DEFAULT).fill`), not the push button's; under adwaita
/// light, whose 0.8.0 theme gives it none, the primary kind, filled with the primary button's
/// fill at rest, as the gpui showcase's. The presets are installed by the test, since `--theme`
/// takes only the platform's presets.
#[test]
fn the_dialog_default_button_is_drawn_in_its_state() -> Result<(), String> {
    use native_theme::{ButtonQuery, WidgetState};
    const KIND: &str = "button (dialog default)";
    // The fill painted at the button's place, egui's `Shape::Rect` there.
    let painted = |harness: &Harness<'_, App>| -> Result<Option<egui::Color32>, String> {
        let rect = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == KIND)
            .map(|r| r.rect)
            .ok_or_else(|| format!("no {KIND} record"))?;
        Ok(harness
            .output()
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) if r.rect == rect => Some(r.fill),
                _ => None,
            }))
    };
    let mut breeze = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    breeze.run_steps(4);
    let r = breeze
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("kde-breeze: no 0.8.0 theme installed")?;
    let d = native_theme_egui::default_button(r)
        .ok()
        .flatten()
        .ok_or("kde-breeze light gives the default button no look of its own")?;
    assert_ne!(
        Some(d.fill),
        crate::demo::drawn_fill(&r.button.body(WidgetState::NONE)),
        "the default fill is not told apart"
    );
    assert_eq!(
        painted(&breeze)?,
        Some(d.fill),
        "kde-breeze: the default button's own fill"
    );

    let mut adwaita = open_page_under(Page::Basic, egui::Theme::Light, "adwaita");
    adwaita.run_steps(4);
    let rect = adwaita
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == KIND)
        .map(|r| r.rect)
        .ok_or_else(|| format!("no {KIND} record under adwaita"))?;
    let r = adwaita
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("adwaita: no 0.8.0 theme installed")?;
    assert_eq!(native_theme_egui::default_button(r), Ok(None));
    let primary = crate::demo::drawn_fill(&r.button.body(ButtonQuery::primary()))
        .ok_or("adwaita states no primary fill")?;
    assert_ne!(
        Some(primary),
        crate::demo::drawn_fill(&r.button.body(WidgetState::NONE)),
        "the primary fill is not told apart"
    );
    let fill = adwaita
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(r) if r.rect == rect => Some(r.fill),
            _ => None,
        });
    assert_eq!(
        fill,
        Some(primary),
        "adwaita: the selected (primary) button"
    );
    Ok(())
}

/// A held pointer is moved there once and then left still, so the Basic page's tooltip, which
/// egui shows only under a pointer at rest, opens under it: a move on every pass would keep it
/// shut.
#[test]
fn a_held_pointer_opens_the_tooltip_under_it() {
    let args = [("--theme", TEST_PRESET), ("--tab", "basic")];
    let mut probe = open(egui::Theme::Light, cli(&args));
    install_under(&mut probe, egui::Theme::Light, "kde-breeze");
    let Some(rect) = probe
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "tooltip button")
        .map(|r| r.rect)
    else {
        panic!("no tooltip button record");
    };
    let mut args = cli(&args);
    args.pointer = Some((rect.center().x as u16, rect.center().y as u16));
    let mut harness = open(egui::Theme::Light, args);
    install_under(&mut harness, egui::Theme::Light, "kde-breeze");
    assert!(
        harness.query_by_label("A tooltip").is_none(),
        "the tooltip is open before the pointer is held"
    );
    for _ in 0..16u32 {
        let ctx = harness.ctx.clone();
        let mut input = std::mem::take(harness.input_mut());
        input.time = Some(held_step_time(&ctx));
        eframe::App::raw_input_hook(harness.state_mut(), &ctx, &mut input);
        *harness.input_mut() = input;
        harness.step();
    }
    assert!(
        harness.query_by_label("A tooltip").is_some(),
        "no tooltip under the held pointer"
    );
}

/// A captured window (`--capture`) is drawn at rest wherever the real pointer is: the window's
/// pointer moved over the tooltip button, in the input `raw_input_hook` is handed (the
/// harness's own `hover_at` queues its event past the hook), hovers nothing, opens no tooltip
/// and chooses no Widget Info, while the same pointer does all three in a window that is not
/// captured.
#[test]
fn a_capture_is_drawn_at_rest_under_the_pointer() {
    let args = [("--theme", TEST_PRESET), ("--tab", "basic")];
    for capturing in [false, true] {
        let mut args = cli(&args);
        args.capture = capturing;
        let mut harness = open(egui::Theme::Light, args);
        install_under(&mut harness, egui::Theme::Light, "kde-breeze");
        let Some(rect) = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == "tooltip button")
            .map(|r| r.rect)
        else {
            panic!("no tooltip button record");
        };
        for step in 0..16u32 {
            let ctx = harness.ctx.clone();
            let mut input = std::mem::take(harness.input_mut());
            input.time = Some(held_step_time(&ctx));
            if step == 0 {
                input.events.push(egui::Event::PointerMoved(rect.center()));
            }
            eframe::App::raw_input_hook(harness.state_mut(), &ctx, &mut input);
            *harness.input_mut() = input;
            harness.step();
        }
        let hovered = harness.ctx.pointer_hover_pos().is_some();
        let tooltip = harness.query_by_label("A tooltip").is_some();
        let shown = shown_kind(&harness);
        if capturing {
            assert!(
                !hovered && !tooltip && shown.is_none(),
                "captured: hovered {hovered}, tooltip {tooltip}, Widget Info {shown:?}"
            );
        } else {
            assert!(
                hovered && tooltip && shown == Some("tooltip button"),
                "not captured: hovered {hovered}, tooltip {tooltip}, Widget Info {shown:?}"
            );
        }
    }
}

/// Reduce motion switched off after the user switched it on is installed: the atlas's
/// `reduce_motion` was the user's request, so it goes back to the OS's reading. Where the OS
/// requests reduced motion itself, the atlas keeps it on and the test cannot tell the two apart.
#[test]
fn a_switch_off_of_the_users_reduce_motion_request_installs() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let ctx = harness.ctx.clone();
    let mut prefs = AccessibilityPreferences::default();
    prefs.reduce_motion = true;
    harness.state_mut().settings.prefs = Some(prefs);
    harness.state_mut().install(&ctx);
    harness
        .state_mut()
        .run_action(Action::OpenPreferences, &ctx);
    harness.run_steps(SETTLE);
    assert!(
        harness.state().atlas.accessibility().reduce_motion,
        "the user's request was not installed"
    );
    harness
        .get_by_role_and_label(Role::Switch, "Reduce motion")
        .click();
    harness.run_steps(SETTLE);
    assert_eq!(
        harness.state().atlas.accessibility().reduce_motion,
        native_theme::detect::accessibility_preferences().reduce_motion,
        "the switch off kept the user's earlier request in the atlas"
    );
}

/// Preferences' flags are switches, as the gpui showcase's Settings rows are (parity item 20):
/// the companion crate's, in `Role::Switch`, so a set flag is a toggled switch named by its
/// row's title, and a click flips it; each sits right of its title.
#[test]
fn a_set_preference_is_a_selected_switch() -> Result<(), String> {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let ctx = harness.ctx.clone();
    let mut prefs = AccessibilityPreferences::default();
    prefs.reduce_motion = true;
    harness.state_mut().settings.prefs = Some(prefs);
    harness.state_mut().install(&ctx);
    harness
        .state_mut()
        .run_action(Action::OpenPreferences, &ctx);
    harness.run_steps(SETTLE);
    for (kind, title, on) in [
        ("switch · reduce motion", "Reduce motion", true),
        ("switch · high contrast", "High contrast", false),
        ("switch · reduce transparency", "Reduce transparency", false),
    ] {
        let seams = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == kind)
            .map(|r| r.info.seams.clone());
        assert_eq!(
            seams,
            Some(vec![Seam::Role(
                native_theme_egui::Role::Switch,
                RoleVariant::Normal
            )]),
            "{kind}"
        );
        let switch = harness.get_by_role_and_label(Role::Switch, title);
        let toggled = if on {
            egui::accesskit::Toggled::True
        } else {
            egui::accesskit::Toggled::False
        };
        assert_eq!(switch.accesskit_node().toggled(), Some(toggled), "{title}");
    }
    harness
        .get_by_role_and_label(Role::Switch, "High contrast")
        .click();
    harness.run_steps(SETTLE);
    assert!(
        harness
            .state()
            .settings
            .prefs
            .as_ref()
            .is_some_and(|p| p.high_contrast),
        "the switch did not set the flag"
    );

    // The OS's request, as the installed atlas's effective preferences carry it, with none of
    // the user's: the desktop's settings, read with reduced motion, the context's source. The
    // switch shows the user's request, so it is off, and a change of another switch stores no
    // request for Reduce motion.
    let preset = native_theme::Preset::from_name(TEST_PRESET).ok_or("no 0.8.0 preset")?;
    let mut os = native_theme::ThemeContext::light();
    os.motion = native_theme::MotionPreference::Reduced;
    let system = Ok(native_theme::Theme::preset(preset).with_context(os));
    let atlas = preset_atlas_on(TEST_PRESET, &system).map_err(|e| e.to_string())?;
    assert!(atlas.asked().reduce_motion, "the OS's request is asked for");
    harness.state_mut().settings.prefs = None;
    harness.state_mut().adopt_pair(&ctx, atlas);
    harness.run_steps(SETTLE);
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Switch, "Reduce motion")
            .accesskit_node()
            .toggled(),
        Some(egui::accesskit::Toggled::False),
        "an OS request shows as the user's"
    );
    assert!(
        harness
            .query_by_label(
                "reduce_motion: every style's animation time is zero and its scroll animation \
                 is off; off is no request: an OS request still stops the animations"
            )
            .is_some(),
        "the Reduce motion row does not say that off is no request"
    );
    harness
        .get_by_role_and_label(Role::Switch, "High contrast")
        .click();
    harness.run_steps(SETTLE);
    assert_eq!(
        harness
            .state()
            .settings
            .prefs
            .as_ref()
            .map(|p| (p.reduce_motion, p.high_contrast)),
        Some((false, true)),
        "the OS's request was stored as the user's"
    );
    Ok(())
}

/// The Icons page's `ui.image` is drawn at the toolbar icon size, not at the page's width,
/// which would push every icon row below the fold.
#[cfg(feature = "lucide-icons")]
#[test]
fn the_icons_page_image_is_icon_sized() -> Result<(), String> {
    let harness = open_page(Page::Icons, egui::Theme::Light);
    let r = harness
        .state()
        .atlas
        .resolved(harness.ctx.theme())
        .ok_or("no 0.8.0 theme installed")?;
    let size = native_theme_egui::icon_size(r, native_theme_egui::icons::IconContext::Toolbar)
        .map_err(|e| e.to_string())?;
    let rect = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|r| r.info.kind == "ui.image")
        .map(|r| r.rect)
        .ok_or("the preset's Lucide set has no ActionSave")?;
    assert!(
        rect.width() <= size + 1.0 && rect.height() <= size + 1.0,
        "ui.image is {rect:?}, the toolbar icon size {size}"
    );
    Ok(())
}

fn manifest_and_json(
    harness: &Harness<'_, App>,
) -> Result<(Manifest, crate::info::InfoTheme), String> {
    let manifest = Manifest::parse(MANIFEST)?;
    let json = crate::info::info_theme(&harness.state().atlas, &harness.ctx)?;
    Ok((manifest, json))
}

/// Whether `text` holds a clause label of the archived egui connector spec's §13 test table,
/// a `T`, digits and an opening parenthesis (`T18(a)`), the form of `mapping.toml`'s
/// `tested_by`.
fn names_a_clause(text: &str) -> bool {
    text.match_indices('T').any(|(at, _)| {
        let rest = text.get(at + 1..).unwrap_or_default();
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        digits > 0 && rest.get(digits..).is_some_and(|tail| tail.starts_with('('))
    })
}

/// The names of the `#[test]` functions in `source`, a Rust file's text.
fn test_functions(source: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut test = false;
    for line in source.lines().map(str::trim) {
        if line == "#[test]" {
            test = true;
        } else if let Some(rest) = line.strip_prefix("fn ").filter(|_| test) {
            names.insert(
                rest.split(['(', '<'])
                    .next()
                    .unwrap_or_default()
                    .to_string(),
            );
            test = false;
        }
    }
    names
}

/// The Theme Map says what checks a per-call route in words a reader can follow: no row's text
/// holds a §13 clause label such as `T18(a)`, which only the archived spec explains, and every
/// row that `mapping.toml` checks through `tested_by` names a test of the connector by its
/// function name, one of the `#[test]` functions of `info::CONNECTOR_TESTS`; so does each
/// clause's text Widget Info's route line takes (`info::checked_by`).
#[test]
fn the_theme_map_names_the_tests_that_check_a_per_call_route() {
    let harness = open_page(Page::ThemeMap, egui::Theme::Light);
    let read = manifest_and_json(&harness);
    assert!(read.is_ok(), "{read:?}");
    let Ok((manifest, json)) = read else { return };
    let mut tests = BTreeSet::new();
    for (source, path) in crate::info::CONNECTOR_TESTS {
        let read = test_functions(source);
        assert!(!read.is_empty(), "{path}: no test function was read");
        tests.extend(read);
    }
    let mut wrong = Vec::new();
    for row in &manifest.rows {
        let (cells, _) = crate::info::row_cells(row, (&json, TEST_PRESET));
        if let Some(cell) = cells.iter().find(|cell| names_a_clause(cell)) {
            wrong.push(format!("{}: {cell:?} names a clause", row.home));
        }
        if let Some(label) = &row.tested_by {
            let sinks = &cells[3];
            if !tests.iter().any(|name| sinks.contains(name.as_str())) {
                wrong.push(format!(
                    "{} ({label}): {sinks:?} names no connector test",
                    row.home
                ));
            }
            let line = crate::info::checked_by(label);
            if names_a_clause(&line) || !tests.iter().any(|name| line.contains(name.as_str())) {
                wrong.push(format!("{label}: Widget Info's route reads {line:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn leaving_every_target_keeps_what_is_shown() {
    let mut harness = open_page(Page::Buttons, egui::Theme::Light);
    let pos = centre_of(&harness, "button (enabled)");
    hover_and_settle(&mut harness, pos);
    let shown = shown_id(&harness).expect("shown");
    let hold = harness.state().hold_zone.expect("hold zone");
    hover_and_settle(&mut harness, hold.center());
    assert_eq!(
        shown_id(&harness),
        Some(shown),
        "moving into the inspector's content replaced the info"
    );
    harness.remove_cursor();
    harness.run_steps(3);
    assert_eq!(
        shown_id(&harness),
        Some(shown),
        "the pointer leaving the window replaced the info"
    );
}

#[test]
fn crossing_is_not_hovering() {
    let mut harness = Harness::builder()
        .with_context_setup(emoji_fallbacks)
        .with_theme(egui::Theme::Light)
        .with_size(crate::WINDOW_SIZE)
        .with_step_dt(0.05)
        .build_eframe(|cc| {
            App::new(cc, &cli(&[("--theme", TEST_PRESET), ("--tab", "buttons")]))
                .expect("the showcase starts under a bundled preset")
        });
    harness.run_steps(4);
    let before = shown_id(&harness);
    harness.hover_at(centre_of(&harness, "button (enabled)"));
    // Every pass while the choice waits out INFO_SETTLE asks for a repaint no later than
    // INFO_SETTLE, so the settle completes with no further input. Checked on every such pass,
    // not only the first: the first also carries egui's own repaint for the hover.
    let delay = |h: &Harness<'_, App>| {
        h.output()
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|v| v.repaint_delay)
            .expect("root viewport")
    };
    for pass in 0..3 {
        // 150 ms in all: under INFO_SETTLE
        harness.step();
        assert!(
            delay(&harness) <= INFO_SETTLE,
            "pass {pass} of the settle asked for a repaint in {:?}",
            delay(&harness)
        );
    }
    assert_eq!(
        shown_id(&harness),
        before,
        "a target hovered for less than INFO_SETTLE replaced the info"
    );
    for pass in 3..7 {
        // 350 ms: past it, with no further input
        harness.step();
        if harness
            .state()
            .registry
            .shown()
            .is_some_and(|s| Some(s.id) != before)
        {
            break;
        }
        assert!(
            delay(&harness) <= INFO_SETTLE,
            "pass {pass} of the settle asked for a repaint in {:?}",
            delay(&harness)
        );
    }
    assert_eq!(shown_kind(&harness), Some("button (enabled)"));
}

#[test]
fn a_target_no_longer_drawn_never_wins() {
    let mut harness = open_page(Page::Buttons, egui::Theme::Light);
    let pos = centre_of(&harness, "button (enabled)");
    hover_and_settle(&mut harness, pos);
    let button = shown_id(&harness).expect("shown");
    // The pointer leaves first, so only the page switch can take the button's info away
    // (leaving every target keeps what is shown); the switch is the app's own action, whose
    // `run_action` calls `screen_changed`.
    harness.remove_cursor();
    harness.run_steps(1);
    assert_eq!(
        shown_id(&harness),
        Some(button),
        "leaving the window replaced the info"
    );
    let ctx = harness.ctx.clone();
    harness
        .state_mut()
        .run_action(Action::ShowPage(Page::Text), &ctx);
    harness.run_steps(3);
    let records: Vec<egui::Id> = harness
        .state()
        .registry
        .records()
        .iter()
        .map(|r| r.id)
        .collect();
    assert!(!records.contains(&button));
    assert_ne!(
        shown_id(&harness),
        Some(button),
        "the previous page's button is still shown"
    );

    let mut harness = open_page(Page::Overlays, egui::Theme::Light);
    harness.get_by_label("Open popup").click();
    harness.run_steps(SETTLE);
    let pos = centre_of(&harness, "popup item");
    hover_and_settle(&mut harness, pos);
    let item = shown_id(&harness).expect("shown");
    let pos = centre_of(&harness, "popup item");
    harness.get_by_label("Open popup").click();
    harness.run_steps(SETTLE);
    harness.hover_at(pos);
    harness.run_steps(3);
    assert_ne!(
        shown_id(&harness),
        Some(item),
        "a closed popup's item is still shown"
    );
}

/// §10.4's rule, restated clause by clause from the spec's wording over the parsed rows, by
/// home (the 0.8.0 spec §11 item 4: a Widget Info leaf is a home), not through `info.rs`: a
/// misreading of the spec in either spelling makes the two differ.
fn expected_leaves(manifest: &Manifest, seam: &Seam) -> BTreeSet<String> {
    let widget_of = |home: &str| home.split('.').next().unwrap_or_default().to_string();
    // "every row with a sink that carries neither `scope` nor `surface` — the base-owner
    // table — and every row of the foundation (the model's global homes: `colors.`,
    // `typography.`, `layout.`, `focus_ring.`, `icons.`, `caret.`, `timings.`) that carries no
    // sink, `unmappable` or checked through `tested_by`"
    let foundation = [
        "colors",
        "typography",
        "layout",
        "focus_ring",
        "icons",
        "caret",
        "timings",
    ];
    let base: BTreeSet<String> = manifest
        .rows
        .iter()
        .filter(|r| {
            let owner = r
                .sinks
                .iter()
                .any(|s| s.scope.is_none() && s.surface.is_none());
            let lost_or_per_call = r.sinks.is_empty()
                && foundation.contains(&widget_of(&r.home).as_str())
                && (r.verdict == Verdict::Unmappable || r.tested_by.is_some());
            owner || lost_or_per_call
        })
        .map(|r| r.home.clone())
        .collect();
    match seam {
        Seam::Base => base,
        // "every row whose home starts with `R.key()` and a dot, and every other row with a
        // sink carrying `scope = R.key()`"; "A `Role` seam lists the base style's rows too".
        Seam::Role(role, _) => {
            let key = role.key();
            let mut homes = base;
            for row in &manifest.rows {
                if row.home.starts_with(&format!("{key}."))
                    || row.sinks.iter().any(|s| s.scope.as_deref() == Some(key))
                {
                    homes.insert(row.home.clone());
                }
            }
            // and the marks its widgets draw (the 0.8.3 spec's E12): the check box its check
            // and half-checked mark, the drop-down and the expander their arrow; a menu item
            // its check mark and a submenu its arrow (E3)
            let marks: &[&str] = match key {
                "checkbox" => &["marks.check", "marks.mixed"],
                "combo_box" | "expander" => &["marks.arrow"],
                "menu" => &["marks.arrow", "marks.check"],
                _ => &[],
            };
            homes.extend(marks.iter().map(|home| home.to_string()));
            homes
        }
        // "every row with a sink carrying `surface = S.key()`, and every row of each widget
        // those rows' homes belong to".
        Seam::Surface(surface) => {
            let key = surface.key();
            let on_surface: Vec<&crate::info::Row> = manifest
                .rows
                .iter()
                .filter(|r| r.sinks.iter().any(|s| s.surface.as_deref() == Some(key)))
                .collect();
            let widgets: BTreeSet<String> = on_surface.iter().map(|r| widget_of(&r.home)).collect();
            on_surface
                .iter()
                .map(|r| r.home.clone())
                .chain(
                    manifest
                        .rows
                        .iter()
                        .filter(|r| widgets.contains(&widget_of(&r.home)))
                        .map(|r| r.home.clone()),
                )
                .collect()
        }
    }
}

/// The value at a dotted leaf, through a JSON pointer rather than the info module's walk.
fn leaf_value(json: &serde_json::Value, leaf: &str) -> Option<serde_json::Value> {
    json.pointer(&format!("/{}", leaf.replace('.', "/")))
        .cloned()
}

#[test]
fn the_info_is_the_manifest() {
    let manifest = Manifest::parse(MANIFEST).expect("the manifest parses");
    let mut seams = vec![Seam::Base];
    for role in native_theme_egui::Role::all() {
        for variant in RoleVariant::all() {
            seams.push(Seam::Role(*role, *variant));
        }
    }
    seams.extend(Surface::all().iter().map(|s| Seam::Surface(*s)));
    for preset in native_theme::Preset::ALL {
        let key = preset.as_str();
        for context in [
            native_theme::ThemeContext::light(),
            native_theme::ThemeContext::dark(),
        ] {
            let resolved = native_theme::Theme::preset(*preset).resolve(&context);
            // The values the info must print, read here and not through the info module: a
            // global home's colour or name, through a JSON pointer into the serialised form.
            let expected = serde_json::to_value(&resolved).unwrap_or_default();
            let json = crate::info::InfoTheme::new(resolved);
            assert!(json.is_ok(), "{key}: {json:?}");
            let Ok(json) = json else { continue };
            for seam in &seams {
                let rows = manifest.rows_for(seam);
                let listed: BTreeSet<String> = rows.iter().map(|r| r.home.clone()).collect();
                assert_eq!(
                    listed,
                    expected_leaves(&manifest, seam),
                    "{key} {:?} {seam:?}",
                    context.scheme
                );
                assert!(!rows.is_empty(), "{seam:?} lists no row");
                for row in rows {
                    let printed = crate::info::manifest_rows(
                        row,
                        (&json, key),
                        &crate::info::as_stated,
                        std::slice::from_ref(seam),
                    );
                    let homes: Vec<&str> = printed.iter().map(|r| r.leaf.as_str()).collect();
                    assert_eq!(homes, row.homes_on(key), "{key} {}", row.home);
                    let lines = printed
                        .iter()
                        .flat_map(|r| r.lines())
                        .collect::<Vec<_>>()
                        .join("\n");
                    for shown in &printed {
                        assert!(
                            !shown.value.starts_with("error: "),
                            "{key} {}: {}",
                            row.home,
                            shown.value
                        );
                        // The first line, whole: a substring would let `#12` pass for `#1`.
                        let at = leaf_value(&expected, &shown.leaf);
                        if let Some(serde_json::Value::String(value)) = at {
                            assert_eq!(
                                shown.lines().first(),
                                Some(&format!("{} {value}", shown.leaf)),
                                "{key} {seam:?} {}",
                                row.home
                            );
                        }
                    }
                    // An unmappable row's route names why, on a preset the row holds on: its
                    // upstream line, after the name of what lacks the route and before any note
                    // after a `;`.
                    if row.verdict == Verdict::Unmappable && !printed.is_empty() {
                        let upstream = row.upstream.as_deref().unwrap_or_default();
                        let why = upstream
                            .split_once(": ")
                            .map_or(upstream, |(_, why)| why)
                            .split(';')
                            .next()
                            .unwrap_or_default();
                        assert!(
                            row.sub_tag.is_some() && !why.is_empty() && lines.contains(why),
                            "{}: {lines:?}",
                            row.home
                        );
                    }
                }
            }
        }
    }

    // After a preset switch the shown info prints the new preset's values.
    let other = native_theme::Preset::list_for_platform()
        .into_iter()
        .map(|preset| preset.as_str())
        .find(|k| *k != TEST_PRESET)
        .expect("a second preset");
    // Light held, so the install cannot move the pass to the other scheme's values.
    let mut harness = open(
        egui::Theme::Light,
        cli(&[
            ("--theme", TEST_PRESET),
            ("--tab", Page::Buttons.key()),
            ("--variant", "light"),
        ]),
    );
    harness.run_steps(4);
    let pos = centre_of(&harness, "button (enabled)");
    hover_and_settle(&mut harness, pos);
    harness.state_mut().settings.theme = ThemeChoice::Preset(other.to_string());
    let ctx = harness.ctx.clone();
    harness.state_mut().install(&ctx);
    harness.run_steps(3);
    let shown = harness.state().registry.shown().cloned().expect("shown");
    // What the inspector prints from: the app's JSON, which it keeps between installs.
    let app = harness.state();
    let json = app.json.get(&app.atlas, &harness.ctx).clone();
    assert!(json.is_ok(), "{json:?}");
    let Ok(json) = json else { return };
    let elements = crate::elements::showcase_elements().unwrap_or_default();
    let scheme = (&app.atlas, &harness.ctx);
    let view = crate::info::InfoView::of(&shown, &elements, &manifest, (&json, other), scheme);
    // Each row of a global home that is a colour or a name prints the new preset's value, read
    // through a JSON pointer, and at least one of them differs from the previous preset's.
    let scheme_of = |key: &str| {
        let context = match harness.ctx.theme() {
            egui::Theme::Light => native_theme::ThemeContext::light(),
            egui::Theme::Dark => native_theme::ThemeContext::dark(),
        };
        native_theme::Preset::ALL
            .iter()
            .find(|p| p.as_str() == key)
            .map(|p| native_theme::Theme::preset(*p).resolve(&context))
            .and_then(|r| serde_json::to_value(&r).ok())
            .unwrap_or_default()
    };
    let (now, before) = (scheme_of(other), scheme_of(TEST_PRESET));
    let mut changed = 0usize;
    let mut compared = 0usize;
    for row in &view.rows {
        // A family's row names what egui draws (`every_font_label_names_the_drawn_family`).
        if row.leaf.ends_with(".family") {
            continue;
        }
        if let Some(serde_json::Value::String(value)) = leaf_value(&now, &row.leaf) {
            compared += 1;
            assert_eq!(row.value, value, "{other}: {}", row.leaf);
            if leaf_value(&before, &row.leaf) != Some(serde_json::Value::String(value)) {
                changed += 1;
            }
        }
    }
    assert!(
        compared > 0 && changed > 0,
        "the info shows the previous preset's values: {compared} compared, {changed} changed"
    );

    // What the spec names outright, kept by hand: `panel_left` lists every `sidebar` row
    // (§10.4, "`sidebar` for `panel_left`"), a role lists the base style's rows (§3.4), and the
    // base style lists every sinkless `colors.` row, the global colours'.
    let listed = |seam: &Seam| -> BTreeSet<String> {
        manifest
            .rows_for(seam)
            .iter()
            .map(|r| r.home.clone())
            .collect()
    };
    let panel_left = listed(&Seam::Surface(Surface::Panel(
        native_theme_egui::PanelSide::Left,
    )));
    let sidebar: Vec<&String> = manifest
        .rows
        .iter()
        .map(|r| &r.home)
        .filter(|l| l.starts_with("sidebar."))
        .collect();
    assert!(
        !sidebar.is_empty() && sidebar.iter().all(|l| panel_left.contains(*l)),
        "panel_left does not list every sidebar row"
    );
    let base = listed(&Seam::Base);
    let button = listed(&Seam::Role(
        native_theme_egui::Role::Button,
        RoleVariant::Normal,
    ));
    assert!(
        base.is_subset(&button),
        "a role does not list the base style's rows"
    );
    assert!(
        manifest
            .rows
            .iter()
            .filter(|r| r.sinks.is_empty() && r.home.starts_with("colors."))
            .all(|r| base.contains(&r.home)),
        "the base style does not list every sinkless colors row"
    );
}

/// Every file of the showcase, as it is written.
fn showcase_raw_sources() -> Vec<(String, String)> {
    fn walk(dir: &Path, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).expect("the showcase directory") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let raw = std::fs::read_to_string(&path).expect("read");
                out.push((path.display().to_string(), raw));
            }
        }
    }
    let mut out = Vec::new();
    walk(
        Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/showcase-egui"
        )),
        &mut out,
    );
    out
}

/// Every file of the showcase, blanked as the gpui detector blanks its source.
fn showcase_sources() -> Vec<(String, String)> {
    showcase_raw_sources()
        .into_iter()
        .map(|(path, raw)| (path, blanked(&raw)))
        .collect()
}

/// The body of every string literal in `raw`, comments and char literals skipped: the walk
/// `blanked` makes, keeping what it blanks between the quotes.
fn string_literals(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while let Some(rest) = raw.get(at..).filter(|rest| !rest.is_empty()) {
        if let Some(after) = rest.strip_prefix("//") {
            at += 2 + after.find('\n').unwrap_or(after.len());
        } else if let Some(len) = char_literal_len(rest) {
            at += len;
        } else if let Some(hashes) = raw_string_hashes(rest) {
            let close = format!("\"{}", "#".repeat(hashes));
            let from = hashes + 2;
            match rest.get(from..).and_then(|t| t.find(&close)) {
                Some(ix) => {
                    out.push(rest[from..from + ix].to_string());
                    at += from + ix + close.len();
                }
                None => at = raw.len(),
            }
        } else if let Some(body) = rest.strip_prefix('"') {
            let len = end_of_string(body, "\"");
            out.push(body.get(..len.saturating_sub(1)).unwrap_or("").to_string());
            at += 1 + len;
        } else {
            at += char_len(rest);
        }
    }
    out
}

/// Parity decision 5: no rendered string holds a character the installed proportional fonts
/// lack, which egui would draw as a replacement square. The strings are the showcase's own
/// literals — every file but this one, whose literals are test data — and every field of
/// `mapping.toml` that Widget Info and the Theme Map print; the fonts are the chain the atlas
/// installed, as epaint resolves a character through it (`FontsView::has_glyph`,
/// `epaint/src/text/fonts.rs:852-854`).
#[test]
fn every_rendered_character_is_in_the_installed_fonts() {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let mut texts: Vec<String> = showcase_raw_sources()
        .into_iter()
        .filter(|(path, _)| !path.ends_with("tests.rs"))
        .flat_map(|(_, raw)| string_literals(&raw))
        .collect();
    assert!(
        texts.iter().any(|t| t.contains("Hover any widget")),
        "the scan read no string of the showcase"
    );
    let manifest = Manifest::parse(MANIFEST).expect("the manifest parses");
    for row in &manifest.rows {
        texts.push(row.home.clone());
        texts.extend(
            [&row.tested_by, &row.sub_tag, &row.upstream]
                .into_iter()
                .flatten()
                .cloned(),
        );
        for sink in &row.sinks {
            texts.push(sink.path.clone());
            texts.extend(
                [&sink.scope, &sink.variant, &sink.surface, &sink.when]
                    .into_iter()
                    .flatten()
                    .cloned(),
            );
        }
        for (preset, why) in &row.exceptions {
            texts.extend([preset.clone(), why.clone()]);
        }
    }
    for (path, why) in &manifest.unwritten {
        texts.extend([path.clone(), why.clone()]);
    }
    let chars: BTreeSet<char> = texts
        .iter()
        .flat_map(|t| t.chars())
        .filter(|c| !c.is_control())
        .collect();
    // Each character has a glyph in a face of the Body family's chain, read from the faces'
    // own character maps. Not `Fonts::has_glyph`: it reports a character missing when the
    // face that has it also holds epaint's replacement glyph, `◻`
    // (`epaint/src/text/font.rs:719-722`), as DejaVu Sans does where it is the substitute.
    let font = egui::TextStyle::Body.resolve(&harness.ctx.global_style());
    let missing: Vec<char> = harness.ctx.fonts_mut(|fonts| {
        use skrifa::MetadataProvider as _;
        let definitions = fonts.definitions();
        let faces: Vec<skrifa::FontRef<'_>> = definitions
            .families
            .get(&font.family)
            .into_iter()
            .flatten()
            .filter_map(|key| definitions.font_data.get(key))
            .filter_map(|data| skrifa::FontRef::from_index(data.bytes(), data.index).ok())
            .collect();
        chars
            .iter()
            .copied()
            .filter(|c| !faces.iter().any(|face| face.charmap().map(*c).is_some()))
            .collect()
    });
    assert!(
        missing.is_empty(),
        "characters the installed proportional fonts lack: {missing:?}"
    );
}

/// `raw` with every comment, string literal and char literal blanked to spaces,
/// its length and line breaks kept (the gpui detector's `blanked`,
/// `connectors/native-theme-gpui/src/showcase.rs:1054`, ported line for line).
fn blanked(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut at = 0usize;
    while let Some(rest) = raw.get(at..).filter(|rest| !rest.is_empty()) {
        let len = if let Some(after) = rest.strip_prefix("//") {
            2 + after.find('\n').unwrap_or(after.len())
        } else if let Some(len) = char_literal_len(rest) {
            len
        } else if let Some(hashes) = raw_string_hashes(rest) {
            let close = format!("\"{}", "#".repeat(hashes));
            let from = hashes + 2;
            match rest.get(from..).and_then(|t| t.find(&close)) {
                Some(ix) => from + ix + close.len(),
                None => rest.len(),
            }
        } else if let Some(body) = rest.strip_prefix('"') {
            1 + end_of_string(body, "\"")
        } else {
            let len = char_len(rest);
            out.push_str(rest.get(..len).unwrap_or(""));
            at += len;
            continue;
        };
        for c in rest.get(..len).unwrap_or(rest).chars() {
            if c == '\n' {
                out.push('\n');
            } else {
                for _ in 0..c.len_utf8() {
                    out.push(' ');
                }
            }
        }
        at += len;
    }
    out
}

/// The gpui detector's helpers (`connectors/native-theme-gpui/src/showcase.rs:301-357`).
fn char_literal_len(from: &str) -> Option<usize> {
    let body = from.strip_prefix('\'')?;
    if let Some(escaped) = body.strip_prefix('\\') {
        let skip = char_len(escaped);
        let end = escaped[skip..].find('\'')?;
        return Some("'\\".len() + skip + end + "'".len());
    }
    let first = body.chars().next()?;
    body[first.len_utf8()..]
        .starts_with('\'')
        .then_some("'".len() + first.len_utf8() + "'".len())
}
fn raw_string_hashes(from: &str) -> Option<usize> {
    let after_r = from.strip_prefix('r')?;
    let hashes = after_r.len() - after_r.trim_start_matches('#').len();
    after_r[hashes..].starts_with('"').then_some(hashes)
}
fn end_of_string(body: &str, delim: &str) -> usize {
    let mut ix = 0;
    while ix < body.len() {
        let tail = &body[ix..];
        if tail.starts_with('\\') {
            ix += tail.chars().take(2).map(char::len_utf8).sum::<usize>();
        } else if tail.starts_with(delim) {
            return ix + delim.len();
        } else {
            ix += char_len(tail);
        }
    }
    ix
}
fn char_len(s: &str) -> usize {
    match s.chars().next() {
        Some(c) => c.len_utf8(),
        None => 0,
    }
}

/// §10.4's last rule, held lexically: the seams are applied only inside `demo.rs`'s helpers,
/// each of which takes a seam once and both applies and records it. The chrome builds its
/// elements through those helpers too, so no other file — `chrome.rs` included — calls a seam
/// and records it from a second spelling.
#[test]
fn every_seam_is_recorded() {
    const SEAMS: &[&str] = &[
        ".native_scope(",
        ".native_set_style(",
        ".native_frame(",
        "role_modifier(",
        ".surface_frame(",
    ];
    let mut in_demo = 0;
    for (path, source) in showcase_sources() {
        if path.ends_with("demo.rs") {
            in_demo += SEAMS
                .iter()
                .map(|s| source.matches(s).count())
                .sum::<usize>();
            continue;
        }
        for seam in SEAMS {
            if let Some(at) = source.find(seam) {
                let line = source
                    .get(..at)
                    .map(|s| s.matches('\n').count() + 1)
                    .unwrap_or_default();
                panic!(
                    "{path}:{line}: {seam} applied outside demo.rs's helpers, which apply and \
                     record each seam once"
                );
            }
        }
    }
    assert!(in_demo > 0, "the detector read no seam call in demo.rs");
}

/// `IconCache`'s condition, held lexically: the images it keeps name the connector's icon URIs,
/// which `ThemeAtlas::install` and `ThemeAtlas::clear` forget (`forget_icons`), so outside the
/// tests an atlas is installed, cleared or its icons forgotten only in `App::adopt_pair`, which
/// every install goes through, and `App::adopt_pair` clears the cache beside it. A spelling of these calls the patterns miss (an
/// atlas bound to a name other than `atlas`) is left to review.
#[test]
fn only_app_adopt_installs_or_clears_an_atlas() {
    const CALLS: &[&str] = &[
        "atlas.install(",
        "ThemeAtlas::install(",
        "atlas.clear(",
        "ThemeAtlas::clear(",
        "forget_icons(",
    ];
    let mut in_adopt = 0;
    let mut adopt_clears_the_cache = false;
    for (path, source) in showcase_sources() {
        if path.ends_with("tests.rs") {
            continue;
        }
        // `App::adopt_pair`'s body, from its first brace to the one that closes it.
        let adopt = path
            .ends_with("app.rs")
            .then(|| source.find("fn adopt_pair("))
            .flatten()
            .and_then(|start| {
                let open = start + source.get(start..)?.find('{')?;
                let mut depth = 0usize;
                for (i, c) in source.get(open..)?.char_indices() {
                    match c {
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth == 0 {
                                return Some(open..open + i);
                            }
                        }
                        _ => {}
                    }
                }
                None
            });
        if let Some(body) = adopt.as_ref().and_then(|body| source.get(body.clone())) {
            adopt_clears_the_cache |= body.contains("self.icon_cache.clear()");
        }
        for call in CALLS {
            for (at, _) in source.match_indices(call) {
                if adopt.as_ref().is_some_and(|body| body.contains(&at)) {
                    in_adopt += 1;
                    continue;
                }
                let line = source
                    .get(..at)
                    .map(|s| s.matches('\n').count() + 1)
                    .unwrap_or_default();
                panic!(
                    "{path}:{line}: {call} outside App::adopt_pair, which clears the showcase's \
                     IconCache beside it"
                );
            }
        }
    }
    assert!(
        in_adopt > 0,
        "the detector read no install in App::adopt_pair"
    );
    assert!(
        adopt_clears_the_cache,
        "App::adopt_pair installs the atlas but does not clear the showcase's IconCache"
    );
}

#[test]
fn every_role_and_surface_is_demonstrated() {
    let manifest = Manifest::parse(MANIFEST).expect("the manifest parses");
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut surfaces: BTreeSet<String> = BTreeSet::new();
    // Records live one pass, so they are collected after every step that shows something: an
    // open popup, window or menu, a shown tooltip, then the modal last, since a click behind a
    // modal lands on its backdrop and closes it (§10.4).
    let mut collect = |harness: &Harness<'_, App>| {
        for record in harness.state().registry.records() {
            for seam in &record.info.seams {
                match seam {
                    Seam::Role(role, variant) => {
                        seen.insert((role.key().to_string(), variant.key().to_string()));
                    }
                    Seam::Surface(surface) => {
                        surfaces.insert(surface.key().to_string());
                    }
                    Seam::Base => {}
                }
            }
        }
    };
    for page in Page::ALL {
        let mut harness = open_page(page, egui::Theme::Light);
        collect(&harness);
        // The tooltip first: egui shows no tooltip while a popup or menu is open.
        if harness.query_all_by_label("Tooltip").next().is_some() {
            let pos = harness.get_by_label("Tooltip").rect().center();
            hover_and_settle(&mut harness, pos);
            collect(&harness);
        }
        for label in ["Open popup", "Open window", "Page menu"] {
            if harness.query_all_by_label(label).next().is_some() {
                harness.get_by_label(label).click();
                harness.run_steps(2);
                collect(&harness);
            }
        }
        if harness.query_all_by_label("Open modal").next().is_some() {
            // the page menu, open, may lie over the button
            harness.key_press(egui::Key::Escape);
            harness.run_steps(2);
            harness.get_by_label("Open modal").click();
            harness.run_steps(2);
            collect(&harness);
        }
        harness.get_by_role_and_label(Role::Button, "View").click();
        harness.run_steps(2);
        collect(&harness);
    }
    // The variants a role carries: `Normal` always; every other variant where the manifest
    // declares a sink in that cell (§13.1's `variant`).
    let mut missing = Vec::new();
    for role in native_theme_egui::Role::all() {
        let key = role.key();
        let mut variants = vec!["normal"];
        for v in RoleVariant::all().iter().map(|v| v.key()) {
            if v != "normal"
                && manifest.rows.iter().any(|r| {
                    r.sinks
                        .iter()
                        .any(|s| s.scope.as_deref() == Some(key) && s.variant.as_deref() == Some(v))
                })
            {
                variants.push(v);
            }
        }
        for v in variants {
            if !seen.contains(&(key.to_string(), v.to_string())) {
                missing.push(format!("{key} {v}"));
            }
        }
    }
    for surface in Surface::all() {
        if !surfaces.contains(surface.key()) {
            missing.push(surface.key().to_string());
        }
    }
    assert!(missing.is_empty(), "never recorded: {missing:?}");
}

#[test]
fn the_chrome_reports_itself() -> Result<(), String> {
    // Under every bundled preset, installed on any platform.
    let mut ownless = Vec::new();
    let mut expected = Vec::new();
    for preset in native_theme::Preset::ALL.iter().map(|p| p.as_str()) {
        let (parts, tabs_fill) = chrome_reports_itself_under(preset)?;
        ownless.extend(parts.into_iter().map(|kind| (preset, kind)));
        if tabs_fill {
            expected.extend(
                CHROME_WITHOUT_A_POINT
                    .iter()
                    .copied()
                    .filter(|(listed, _)| *listed == preset),
            );
        }
    }
    assert_eq!(
        ownless, expected,
        "the chrome parts with no point of their own"
    );
    Ok(())
}

/// The chrome parts egui leaves no point of their own where the page tabs fill their strip
/// ([`page_tabs_fill_their_strip`]), by preset: macos-tahoe's page tab row (no margin,
/// `layout.container_margin` unstated; its tabs as tall as the strip and `item_spacing.x` 8
/// apart), where every gap, narrower than twice egui's interact radius of 5, is within the
/// radius of a tab or the Pages button, which egui so counts under the pointer. Whether the
/// tabs reach as far as that button depends on the widths of the host's font: in a narrower
/// one the strip keeps points between the last tab and the button, and has to show itself.
const CHROME_WITHOUT_A_POINT: &[(&str, &str)] = &[("macos-tahoe", "TabBar · Pages")];

/// Each point's centre from `from` to `to`.
fn point_centres(from: f32, to: f32) -> impl Iterator<Item = f32> {
    (0_u16..)
        .map(move |i| from + f32::from(i) + 0.5)
        .take_while(move |v| *v < to)
}

/// Whether the page tabs and the Pages button leave no point of their strip: at each point's
/// centre across it one of them, with egui's interact radius `radius` around it, covers the
/// strip's whole height.
fn page_tabs_fill_their_strip(harness: &Harness<'_, App>, radius: f32) -> Result<bool, String> {
    let rects = |kinds: &[&str]| -> Vec<egui::Rect> {
        harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| kinds.contains(&r.info.kind))
            .map(|r| r.rect)
            .collect()
    };
    let strip = rects(&["TabBar · Pages"])
        .first()
        .copied()
        .ok_or("no TabBar · Pages record")?;
    let items: Vec<egui::Rect> = rects(&["Tab · Page", "Menu button · Pages"])
        .into_iter()
        .map(|r| r.expand(radius))
        .filter(|r| r.top() <= strip.top() && r.bottom() >= strip.bottom())
        .collect();
    Ok(point_centres(strip.left(), strip.right())
        .all(|x| items.iter().any(|r| r.x_range().contains(x))))
}

/// Each chrome part under `preset` light has a point of its own, and hovered there Widget Info
/// shows it: a point inside the part, inside no smaller record and outside the interact radius
/// of every smaller one that senses a click or a drag. egui counts a widget under the pointer
/// where its interact rect contains the pointer (`hit_test`'s `contains_pointer`,
/// `interact_rect.contains(pos)`, `egui-0.37.0/src/hit_test.rs`), and also the one widget a
/// click or a drag would go to, the closest within the interact radius (`hit_test_on_close`;
/// `interact`, `egui-0.37.0/src/interaction.rs`, chains `hits.click` and `hits.drag` into
/// `contains_pointer`), so the radius keeps a point from a clickable record alone, not from a
/// container. The points are each point's centre of the part, fine enough for the few points a
/// margin leaves. The parts with no such point come back, and whether the page tabs fill their
/// strip ([`page_tabs_fill_their_strip`]).
fn chrome_reports_itself_under(preset: &str) -> Result<(Vec<&'static str>, bool), String> {
    let mut harness = open_page_under(Page::Buttons, egui::Theme::Light, preset);
    let radius = harness.ctx.global_style().interaction.interact_radius;
    let tabs_fill = page_tabs_fill_their_strip(&harness, radius)?;
    // The inspector's content is the hold zone, where nothing is chosen (§10.4).
    let hold = harness
        .state()
        .hold_zone
        .ok_or("the inspector reports no content rect")?;
    let mut ownless = Vec::new();
    for kind in [
        "Menu bar",
        "Toolbar",
        "Side panel",
        "Status bar",
        "TabBar · Pages",
        "TabBar · Inspector",
    ] {
        let records: Vec<(egui::Id, egui::Rect)> = harness
            .state()
            .registry
            .records()
            .iter()
            .map(|r| (r.id, r.rect))
            .collect();
        let (id, rect) = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == kind)
            .map(|r| (r.id, r.rect))
            .ok_or_else(|| format!("{preset}: no {kind} record"))?;
        // A point inside the target and inside no smaller record: the element's own surface.
        // The records around it (the chrome bar around the menu bar and the toolbar, the side
        // panel around the inspector's tabs, the central panel around the page tabs) contain it
        // too, and lose to it by area (§10.4, innermost hovered wins).
        let smaller: Vec<egui::Rect> = records
            .iter()
            .filter(|(other, r)| *other != id && r.area() <= rect.area())
            .map(|(other, r)| {
                let sense = harness.ctx.read_response(*other).map(|r| r.sense);
                if sense.is_some_and(|s| s.senses_click() || s.senses_drag()) {
                    r.expand(radius)
                } else {
                    *r
                }
            })
            .filter(|r| r.intersects(rect))
            .collect();
        let Some(point) = point_centres(rect.left(), rect.right())
            .flat_map(|x| point_centres(rect.top(), rect.bottom()).map(move |y| egui::pos2(x, y)))
            .find(|p| !hold.contains(*p) && !smaller.iter().any(|r| r.contains(*p)))
        else {
            ownless.push(kind);
            continue;
        };
        hover_and_settle(&mut harness, point);
        assert_eq!(
            shown_kind(&harness),
            Some(kind),
            "{preset}: hovered at {point:?}"
        );
    }
    let pos = centre_of(&harness, "button (enabled)");
    hover_and_settle(&mut harness, pos);
    let title = harness.state().status_title();
    assert_eq!(title, "button (enabled)", "{preset}");
    assert!(
        harness.query_all_by_label(&title).next().is_some(),
        "{preset}: the status bar does not show the title"
    );
    Ok((ownless, tabs_fill))
}

/// The exact call list of §13.2; a numeric literal among a call's arguments is the finding.
const SIZE_CALLS: &[&str] = &[
    "add_space",
    "set_min_size",
    "set_max_size",
    "set_width",
    "set_min_width",
    "set_max_width",
    "set_height",
    "set_min_height",
    "set_max_height",
    "set_width_range",
    "set_height_range",
    "default_size",
    "default_width",
    "default_height",
    "min_size",
    "max_size",
    "exact_size",
    "fixed_size",
    "min_width",
    "max_width",
    "min_height",
    "max_height",
    "desired_width",
    "desired_height",
    "fit_to_exact_size",
    "inner_margin",
    "outer_margin",
    "corner_radius",
    "stroke",
    "size",
    "spacing",
];
const CONSTRUCTORS: &[&str] = &[
    "vec2(",
    "Vec2::new(",
    "Vec2::splat(",
    "Margin::",
    "CornerRadius::",
    "Stroke::new(",
    "Color32::from_",
    "FontId::new(",
    "FontId::proportional(",
    "FontId::monospace(",
];
/// The sites the rule does not reach, by the enclosing `fn`, with the reason
/// (the gpui showcase's `ALLOWED_STYLE_LITERALS`,
/// `connectors/native-theme-gpui/src/showcase.rs:4628`). `tests.rs`, which holds the detector's
/// own sample source, is not scanned, so it needs no entry.
const ALLOWED_STYLE_LITERALS: &[(&str, &str)] = &[
    (
        "demo_colour",
        "the colour a Colour-page editor starts from is the datum on display",
    ),
    (
        "icons_indicator",
        "the 0.5 of Vec2::splat(0.5) is the centre Image::rotate turns about (§4.10)",
    ),
    (
        "button_min_size",
        "the 0.0 is no least height: a Button raises its own to interact_size.y, \
         button.body(NONE).min_size[1] in the button scope (egui 0.36.2 src/widgets/button.rs:306-309)",
    ),
    (
        "input_min_size",
        "the 0.0 is no least width: a TextEdit is its desired_width wide",
    ),
];
/// The three named constants of §10.4, and the gpui-component literals the parity decisions
/// allow (each cites the upstream line it mirrors), exempt as definitions.
const NAMED_CONSTANTS: &[&str] = &["LEFT_PANEL_WIDTH", "WINDOW_SIZE", "INFO_SETTLE"];

#[test]
fn the_showcase_hardcodes_no_style_values() {
    let sample = blanked("fn probe(ui: &mut egui::Ui) { ui.add_space(8.0); }");
    assert_eq!(
        style_literals(&sample),
        vec!["1: add_space(8.0), in fn probe".to_string()],
        "the detector cannot read its own sample"
    );
    let mut findings = Vec::new();
    let mut calls_seen = 0usize;
    // The tests' own pointer offsets are not style values: `tests.rs` is not scanned.
    for (path, source) in showcase_sources()
        .into_iter()
        .filter(|(path, _)| !path.ends_with("tests.rs"))
    {
        calls_seen += SIZE_CALLS
            .iter()
            .map(|c| source.matches(&format!(".{c}(")).count())
            .sum::<usize>();
        for finding in style_literals(&source) {
            findings.push(format!("{path}:{finding}"));
        }
    }
    assert!(calls_seen > 0, "the detector read no call it checks");
    assert!(
        findings.is_empty(),
        "style values hardcoded:\n{}",
        findings.join("\n")
    );
}

/// Every `SIZE_CALLS` call and `CONSTRUCTORS` use in `source` whose argument list
/// holds a numeric literal, as `line: what, in fn`, unless its enclosing `fn`
/// is allow-listed or it is one of the three named constants' definitions.
fn style_literals(source: &str) -> Vec<String> {
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    let patterns: Vec<String> = SIZE_CALLS
        .iter()
        .map(|c| format!(".{c}("))
        .chain(CONSTRUCTORS.iter().map(|c| (*c).to_string()))
        .collect();
    let mut out = Vec::new();
    for pattern in &patterns {
        let mut from = 0;
        while let Some(rel) = source.get(from..).and_then(|s| s.find(pattern.as_str())) {
            let at = from + rel;
            from = at + pattern.len();
            // A constructor is a whole name: `Vec2::new(` inside `egui::Vec2::new(` counts,
            // inside `MyVec2::new(` it does not.
            if !pattern.starts_with('.')
                && source
                    .get(..at)
                    .and_then(|s| s.chars().next_back())
                    .is_some_and(is_ident)
            {
                continue;
            }
            // The argument list: from the first `(` at or after the name to its matching `)`.
            let Some(open) = source.get(at..).and_then(|s| s.find('(')).map(|ix| at + ix) else {
                continue;
            };
            let mut depth = 0usize;
            let mut close = None;
            for (ix, c) in source.get(open..).unwrap_or("").char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' => {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            close = Some(open + ix);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let Some(close) = close else { continue };
            let args = source.get(open + 1..close).unwrap_or("");
            // A numeric literal: a digit that starts a token — not inside an identifier, and not
            // a tuple field (`x.0`).
            let chars: Vec<char> = args.chars().collect();
            let literal = chars.iter().enumerate().any(|(ix, c)| {
                c.is_ascii_digit()
                    && match ix.checked_sub(1).and_then(|p| chars.get(p)) {
                        None => true,
                        Some(prev) if is_ident(*prev) => false,
                        Some('.') => !ix
                            .checked_sub(2)
                            .and_then(|p| chars.get(p))
                            .is_some_and(|pp| is_ident(*pp) || *pp == ')'),
                        Some(_) => true,
                    }
            });
            if !literal {
                continue;
            }
            // The enclosing item: the last `fn <name>` or `const <NAME>` before the call.
            let before = source.get(..at).unwrap_or("");
            let item = |keyword: &str| {
                before
                    .rmatch_indices(keyword)
                    .find(|(ix, _)| {
                        before
                            .get(..*ix)
                            .and_then(|s| s.chars().next_back())
                            .is_none_or(|c| !is_ident(c))
                    })
                    .map(|(ix, _)| {
                        let name: String = before
                            .get(ix + keyword.len()..)
                            .unwrap_or("")
                            .chars()
                            .take_while(|c| is_ident(*c))
                            .collect();
                        (ix, name)
                    })
            };
            let (kind, name) = match (item("fn "), item("const ")) {
                (Some((f, name)), Some((c, _))) if f > c => ("fn", name),
                (_, Some((_, name))) => ("const", name),
                (Some((_, name)), None) => ("fn", name),
                (None, None) => ("item", String::new()),
            };
            if kind == "fn"
                && ALLOWED_STYLE_LITERALS
                    .iter()
                    .any(|(allowed, _)| *allowed == name)
            {
                continue;
            }
            if kind == "const" && NAMED_CONSTANTS.contains(&name.as_str()) {
                continue;
            }
            let line = before.matches('\n').count() + 1;
            let start = at + usize::from(pattern.starts_with('.'));
            let what = source.get(start..=close).unwrap_or("");
            out.push(format!("{line}: {what}, in {kind} {name}"));
        }
    }
    out
}

/// A duration home reads as a length does, with its unit: `timings.tooltip_show_ms` shows the
/// 0.8.0 theme's tooltip delay with " ms", and its route is that of its `mapping.toml` row.
#[test]
fn a_ms_home_reads_its_value() -> Result<(), String> {
    use native_theme::{Preset, Theme, ThemeContext};
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let delay = r.timings.tooltip_show_ms;
    assert!(delay.is_some(), "kde-breeze states a tooltip delay");
    let shown = crate::info::InfoTheme::new(r)?;
    let (text, _) = shown.value("timings.tooltip_show_ms", &crate::info::as_stated);
    assert_eq!(Some(text), delay.map(|ms| format!("{ms} ms")));
    let manifest = Manifest::parse(MANIFEST)?;
    let row = manifest
        .rows
        .iter()
        .find(|r| r.home == "timings.tooltip_show_ms")
        .ok_or("mapping.toml has no timings.tooltip_show_ms row")?;
    let how = crate::info::how_line(&manifest, "timings.tooltip_show_ms", &[Seam::Base]);
    assert!(
        row.sinks.iter().any(|s| how.contains(&s.path)),
        "the route {how:?} is not the timings.tooltip_show_ms row's"
    );
    Ok(())
}

/// `docs/showcase-elements.toml`, as the showcase reads it.
fn listed_elements() -> Vec<crate::elements::ShowcaseElement> {
    let elements = crate::elements::showcase_elements();
    assert!(elements.is_ok(), "the element list parses: {elements:?}");
    elements.unwrap_or_default()
}

/// Whether this build loads the icons of `set`: without its feature none does, so the showcase
/// draws no icon element (a tool button shows its label instead).
fn icon_set_built(set: native_theme::icons::IconSet) -> bool {
    use native_theme::icons::IconSet;
    match set {
        IconSet::Material => cfg!(feature = "material-icons"),
        IconSet::Lucide => cfg!(feature = "lucide-icons"),
        _ => cfg!(feature = "system-icons"),
    }
}

/// Whether the showcase draws the icon element `id` of the list from `set`: whether `set` names
/// the icon. `None` for an element that is no icon. The named chrome icons have no SF Symbol and
/// no Segoe glyph (`demo::ChromeIcon`), and SF Symbols has no open folder
/// (`native_theme::icons::icon_name`); every other icon is of a role each set has to name.
fn icon_drawn_from(id: &str, set: native_theme::icons::IconSet) -> Option<bool> {
    use crate::demo::ChromeIcon;
    use native_theme::icons::{IconProvider as _, IconRole, icon_name};
    let named = match id {
        "chrome.toolbar.command_palette.icon" => ChromeIcon::SquareTerminal.icon_name(set),
        "chrome.toolbar.reload_theme.icon" => ChromeIcon::RotateCw.icon_name(set),
        "chrome.status_bar.toggle.icon" => ChromeIcon::PanelLeft.icon_name(set),
        "basic.icons.small" | "basic.icons.toolbar" | "basic.icons.large" => {
            icon_name(IconRole::FolderOpen, set)
        }
        _ if id.ends_with(".icon") => return Some(icon_set_built(set)),
        _ => return None,
    };
    Some(icon_set_built(set) && named.is_some())
}

/// R11 §C: the layout dump holds exactly the list's elements the showcase draws. On the Basic
/// page at rest every element of the list is drawn but those shown only under a condition
/// (`when`: an open menu, a hover, a tooltip), and the showcase places no id the list lacks;
/// each parent the list measures an element against is placed where the element is. Under
/// adwaita, whose page has the five columns the list names (`basic.column_5`). An icon is drawn
/// exactly where the chosen set names it ([`icon_drawn_from`]): under the icon choice the theme
/// makes, the host's own set where no Adwaita icon theme is installed, and under each bundled
/// set this build carries, which has every icon on any platform. A chrome button without its
/// icon shows its label in its place.
#[test]
fn the_layout_dump_names_every_listed_element_the_basic_page_draws() {
    use native_theme::icons::IconSet;
    let elements = listed_elements();
    let ids: BTreeSet<&str> = elements.iter().map(|e| e.id.as_str()).collect();
    let bundled = [
        (IconSet::Material, IconSetChoice::Material),
        (IconSet::Lucide, IconSetChoice::Lucide),
    ]
    .into_iter()
    .filter(|(set, _)| icon_set_built(*set))
    .map(|(_, choice)| Some(choice));
    let choices: Vec<Option<IconSetChoice>> = std::iter::once(None).chain(bundled).collect();
    for (theme, choice) in [egui::Theme::Light, egui::Theme::Dark]
        .into_iter()
        .flat_map(|theme| choices.iter().map(move |choice| (theme, choice)))
    {
        let mut harness = open_page_under(Page::Basic, theme, "adwaita");
        if let Some(choice) = choice {
            harness.state_mut().settings.pick_icon(Some(choice.clone()));
            harness.run_steps(SETTLE);
        }
        let (set, _) = harness.state().chosen_icons();
        let under = format!("{theme:?}, {}", set.name());
        let places = harness.state().registry.places();
        let unknown: Vec<&String> = places
            .keys()
            .filter(|id| !ids.contains(id.as_str()))
            .collect();
        assert!(
            unknown.is_empty(),
            "{under}: placed but not listed: {unknown:?}"
        );
        let missing: Vec<&str> = elements
            .iter()
            .filter(|e| e.when.is_none() && !places.contains_key(&e.id))
            .filter(|e| icon_drawn_from(&e.id, set) != Some(false))
            .map(|e| e.id.as_str())
            .collect();
        assert!(
            missing.is_empty(),
            "{under}: listed but not placed: {missing:?}"
        );
        for element in &elements {
            let placed = places.get(&element.id);
            let parent = places.get(&element.parent);
            assert!(
                placed.is_none()
                    || element.parent == "window"
                    || parent.is_some()
                    || icon_drawn_from(&element.parent, set) == Some(false),
                "{under}: {} is placed but its parent {} is not",
                element.id,
                element.parent
            );
            if icon_drawn_from(&element.id, set) != Some(false) {
                continue;
            }
            assert!(
                placed.is_none(),
                "{under}: {} is placed, but the set has no such icon",
                element.id
            );
            let button = element
                .id
                .strip_suffix(".icon")
                .filter(|id| id.starts_with("chrome.toolbar.") || id.starts_with("chrome.status_"));
            if let Some(button) = button {
                let kinds: Vec<&str> = harness
                    .state()
                    .registry
                    .records()
                    .iter()
                    .filter(|r| r.info.element.as_deref() == Some(button))
                    .map(|r| r.info.kind)
                    .collect();
                assert!(
                    !kinds.is_empty() && kinds.iter().all(|k| k.contains("labelled")),
                    "{under}: {button} without its icon shows no label: {kinds:?}"
                );
            }
        }
    }
}

/// R12: `--open-menu theme` opens the Theme menu before the first settled frame, so the dump
/// holds the list's Theme-menu elements (`when = "the Theme menu is open ..."`), its popup and
/// every row, each below the one before; and a run without the flag holds none of them.
#[test]
fn open_menu_theme_places_the_theme_menus_rows() {
    let elements = listed_elements();
    let menu: Vec<&str> = elements
        .iter()
        .filter(|e| e.when.as_deref().is_some_and(|w| w.contains("Theme menu")))
        .map(|e| e.id.as_str())
        .collect();
    assert!(!menu.is_empty(), "the list names the Theme menu's elements");
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut shown = open(theme, cli(&[("--tab", "basic"), ("--open-menu", "theme")]));
        shown.run_steps(4);
        let places = shown.state().registry.places();
        let missing: Vec<&&str> = menu
            .iter()
            .filter(|id| !places.contains_key(**id))
            .collect();
        assert!(
            missing.is_empty(),
            "{theme:?}: Theme menu elements not placed: {missing:?}"
        );
        let rows: Vec<egui::Rect> = menu
            .iter()
            .filter(|id| id.starts_with("chrome.menu.theme.") && !id.ends_with(".shortcut"))
            .filter_map(|id| places.get(*id).copied())
            .collect();
        for pair in rows.windows(2) {
            assert!(
                pair[1].top() >= pair[0].bottom() - 0.5,
                "{theme:?}: the Theme menu's rows are not one under another: {rows:?}"
            );
        }
        let mut closed = open(theme, cli(&[("--tab", "basic")]));
        closed.run_steps(4);
        let places = closed.state().registry.places();
        assert!(
            !menu.iter().any(|id| places.contains_key(*id)),
            "{theme:?}: a run without --open-menu places the Theme menu"
        );
    }
}

/// R11 §B: the hovered Basic-page button shows the list's name and state as its title and one
/// row per leaf of the list, in its order, each with a route; parts and the layout boxes are
/// never Widget Info's targets.
#[test]
fn widget_info_shows_the_listed_elements_rows() -> Result<(), String> {
    let elements = listed_elements();
    let mut harness = open_page(Page::Basic, egui::Theme::Light);
    let pos = centre_of(&harness, "button (enabled)");
    hover_and_settle(&mut harness, pos);
    let shown = harness.state().registry.shown().cloned();
    assert_eq!(
        shown.as_ref().and_then(|s| s.info.element.as_deref()),
        Some("basic.buttons.default")
    );
    let listed = elements.iter().find(|e| e.id == "basic.buttons.default");
    let (manifest, json) = manifest_and_json(&harness)?;
    if let (Some(shown), Some(listed)) = (shown, listed) {
        let scheme = (&harness.state().atlas, &harness.ctx);
        let view =
            crate::info::InfoView::of(&shown, &elements, &manifest, (&json, TEST_PRESET), scheme);
        assert_eq!(view.title, "Button · Normal");
        let leaves: Vec<&str> = view.rows.iter().map(|r| r.leaf.as_str()).collect();
        let want: Vec<&str> = listed.homes.iter().map(String::as_str).collect();
        assert_eq!(leaves, want);
        assert!(
            view.rows
                .iter()
                .all(|r| r.how.starts_with("egui: ") || r.how.starts_with("not reachable: ")),
            "{:#?}",
            view.rows
        );
        let first = want
            .first()
            .copied()
            .ok_or("basic.buttons.default: its list row names no home")?;
        assert!(
            harness.query_all_by_label_contains(first).next().is_some(),
            "the Widget tab does not show the button's first row"
        );
    }
    const LAYOUT_BOXES: [&str; 7] = [
        "chrome.window",
        "chrome.content",
        "basic.page",
        "basic.column_1",
        "basic.column_2",
        "basic.column_3",
        "basic.column_4",
    ];
    for record in harness.state().registry.records() {
        let Some(id) = record.info.element.as_deref() else {
            continue;
        };
        let part = elements.iter().any(|e| e.id == id && e.part);
        assert!(!part, "the part {id} is a Widget Info target");
        assert!(
            !LAYOUT_BOXES.contains(&id) || !record.target,
            "the layout box {id} is a Widget Info target"
        );
    }
    Ok(())
}

/// The Basic tabs, the page tabs and the inspector's tabs take their least width, the selected
/// tab's line and its outward corners per call from the installed 0.8.0 theme
/// (`demo::TabLook::of`), so those rows' routes name the showcase's call, not the 0.7.2
/// connector helpers' tests `mapping.toml` names (`tested_by = "T18(a)"`); an element that is
/// no tab keeps the manifest's route.
#[test]
fn the_tab_routes_name_the_call_that_draws_them() -> Result<(), String> {
    use crate::info::{TAB_ELEMENTS, TAB_PER_CALL_ROUTES};
    let manifest = Manifest::parse(MANIFEST)?;
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::Tab,
        RoleVariant::Normal,
    )];
    let elements = listed_elements();
    let mut checked = 0usize;
    let mut wrong = Vec::new();
    for id in TAB_ELEMENTS {
        let element = elements
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| format!("{id} is not listed"))?;
        for (home, _) in TAB_PER_CALL_ROUTES {
            if !element.homes.iter().any(|h| h == home) {
                continue;
            }
            checked += 1;
            let how = crate::info::listed_how(&manifest, id, home, &seams);
            if !how.contains("(demo::") || how.contains("install_tests") {
                wrong.push(format!("{id} {home}: {how:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(
        checked, 24,
        "each bar's outward radius, its selected tab's six homes and the other tab's least width, \
         on three bars"
    );
    let home = "tab.active_outward_corner_radius";
    assert_eq!(
        crate::info::listed_how(&manifest, "basic.page", home, &seams),
        crate::info::how_line(&manifest, home, &seams),
        "the Basic page's layout box takes a tab's route"
    );
    Ok(())
}

/// The edit switch's checked outline colour, `toolbar.button(CHECKED).stroke.color`, which a
/// `mapping.toml` row also holds, is routed to the widget that draws it while the switch is on
/// ([`crate::info::widget_button_route`]), not to the row (N40).
#[test]
fn the_edit_switchs_checked_outline_colour_names_its_pen() -> Result<(), String> {
    let manifest = Manifest::parse(MANIFEST)?;
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::Button,
        RoleVariant::Normal,
    )];
    let home = "toolbar.button(CHECKED).stroke.color";
    let how = crate::info::listed_how(&manifest, "basic.icons.edit", home, &seams);
    assert_ne!(how, crate::info::how_line(&manifest, home, &seams));
    assert!(
        how.starts_with("egui: native-theme-egui-widgets button::Button (ButtonKind::Tool)")
            && how.contains("this home's at rest while on"),
        "{how}"
    );
    Ok(())
}

/// The On toggle's `button.body(NONE).stroke.color` and `.width`, which `mapping.toml` rows
/// also hold, are routed to the widget, which draws the toggle in the checked state's outline
/// in their place ([`crate::info::widget_button_route`]), not to the rows (N50).
#[test]
fn the_on_toggles_rest_outline_colour_names_the_checked_pen() -> Result<(), String> {
    let manifest = Manifest::parse(MANIFEST)?;
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::Button,
        RoleVariant::Normal,
    )];
    for (home, checked) in [
        (
            "button.body(NONE).stroke.color",
            "button.body(CHECKED).stroke.color",
        ),
        (
            "button.body(NONE).stroke.width",
            "button.body(CHECKED).stroke.width",
        ),
    ] {
        let how = crate::info::listed_how(&manifest, "basic.buttons.toggle_on", home, &seams);
        assert_ne!(
            how,
            crate::info::how_line(&manifest, home, &seams),
            "{home}"
        );
        assert!(
            how.starts_with(&format!(
                "not drawn: the toggle is on, drawn in {checked} in its place"
            )),
            "{home}: {how}"
        );
    }
    Ok(())
}

/// The tool buttons' and the side-panel toggle's own homes, the primary and the dialog's
/// default button's own outline and corners, the On toggle's hovered and pressed checked looks
/// and the Copy box's hovered width, which no `mapping.toml` row holds (the list's
/// `model_only_homes`), are routed to the call that applies them, not shown as held by no row:
/// each such home a listed tool button, its icon, the toggle, its icon, the three buttons, the
/// On toggle's label, the Copy box and the Pages menu button's icon list is pinned to its own
/// route, the line of the call that
/// draws it or says why not ([`crate::info::TOOL_BUTTON_ROUTES`], [`crate::info::TOGGLE_ROUTES`],
/// the per-call routes, and on a button the widgets crate draws,
/// [`crate::info::widget_button_route`]'s, which
/// `the_widget_buttons_routes_name_what_the_widget_draws` pins), so a route moved to another
/// home fails; a model-only home of theirs pinned to no route fails, and so does a pin no listed
/// home reaches.
#[test]
fn the_model_only_button_homes_name_the_call_that_draws_them() -> Result<(), String> {
    use crate::info as i;
    let manifest = Manifest::parse(MANIFEST)?;
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::Button,
        RoleVariant::Normal,
    )];
    // An element's own routes, by its id, before the tool buttons' and the toggle's.
    let own: &[(&str, &str, &str)] = &[
        (
            "basic.icons.save",
            "toolbar.button(DISABLED).fill",
            i::SAVE_DISABLED_FILL,
        ),
        (
            "basic.icons.save",
            "toolbar.button(DISABLED).corners",
            i::SAVE_DISABLED_CORNERS,
        ),
        (
            "basic.icons.save",
            "toolbar.button(NONE).fill",
            i::SAVE_REST_FILL,
        ),
        (
            "basic.icons.save",
            "toolbar.button(NONE).corners",
            i::SAVE_REST_CORNERS,
        ),
        (
            "basic.icons.save",
            "toolbar.button_label(DISABLED).color",
            i::SAVE_DISABLED_LABEL,
        ),
        (
            "basic.icons.save",
            "toolbar.button_icon(DISABLED).color",
            i::SAVE_ICON_DISABLED,
        ),
        (
            "basic.icons.save.icon",
            "toolbar.button_icon(DISABLED).color",
            i::SAVE_ICON_DISABLED,
        ),
        (
            "basic.icons.save.icon",
            "toolbar.button_label(DISABLED).color",
            i::SAVE_DISABLED_LABEL,
        ),
        (
            "chrome.page_tabs.menu.icon",
            "button.label(NONE; variant=Flat).color",
            i::MENU_ICON_LABEL,
        ),
        (
            "chrome.page_tabs.menu.icon",
            "button.icon(NONE; variant=Flat).color",
            i::MENU_ICON_COLOUR,
        ),
        (
            "chrome.page_tabs.menu.icon",
            "button.icon(HOVER; variant=Flat).color",
            i::MENU_ICON_HOVER,
        ),
        (
            "chrome.page_tabs.menu.icon",
            "button.icon(PRESSED; variant=Flat).color",
            i::MENU_ICON_PRESSED,
        ),
        (
            "chrome.info.copy",
            "button.body(NONE; variant=Flat).padding.top",
            i::COPY_PAD_FLAT,
        ),
        (
            "chrome.info.copy",
            "button.body(NONE; variant=Flat).padding.right",
            i::COPY_PAD_FLAT,
        ),
        (
            "chrome.info.copy",
            "button.body(NONE; variant=Flat).padding.bottom",
            i::COPY_PAD_FLAT,
        ),
        (
            "chrome.info.copy",
            "button.body(NONE; variant=Flat).padding.left",
            i::COPY_PAD_FLAT,
        ),
        (
            "chrome.status_bar.toggle.icon",
            "button.label(NONE; variant=Flat).color",
            i::TOGGLE_ICON_LABEL,
        ),
        (
            "chrome.status_bar.toggle.icon",
            "button.label(CHECKED; variant=Flat).color",
            i::TOGGLE_ICON_LABEL,
        ),
        (
            "basic.icons.edit",
            "toolbar.button_icon(NONE).color",
            i::EDIT_ICON_REST,
        ),
        (
            "basic.icons.edit",
            "toolbar.button_icon(HOVER).color",
            i::EDIT_ICON_HOVER,
        ),
        (
            "basic.icons.edit",
            "toolbar.button_icon(PRESSED).color",
            i::EDIT_ICON_PRESSED,
        ),
        (
            "basic.icons.edit.icon",
            "toolbar.button_icon(NONE).color",
            i::EDIT_ICON_REST,
        ),
        (
            "basic.icons.edit.icon",
            "toolbar.button_icon(HOVER).color",
            i::EDIT_ICON_HOVER,
        ),
        (
            "basic.icons.edit.icon",
            "toolbar.button_icon(PRESSED).color",
            i::EDIT_ICON_PRESSED,
        ),
    ];
    // The routes of every tool button and its icon.
    let tool: &[(&str, &str)] = &[
        (
            "button.body(NONE; variant=Flat).padding.top",
            i::TOOL_PAD_FLAT,
        ),
        (
            "button.body(NONE; variant=Flat).padding.right",
            i::TOOL_PAD_FLAT,
        ),
        (
            "button.body(NONE; variant=Flat).padding.bottom",
            i::TOOL_PAD_FLAT,
        ),
        (
            "button.body(NONE; variant=Flat).padding.left",
            i::TOOL_PAD_FLAT,
        ),
        ("toolbar.button(NONE).fill", i::TOOL_REST_FILL),
        ("toolbar.button(NONE).corners", i::TOOL_REST_CORNERS),
        ("toolbar.button(NONE).stroke.color", i::TOOL_REST_EDGE),
        ("toolbar.button(NONE).stroke.width", i::TOOL_REST_EDGE),
        ("toolbar.button(HOVER).stroke.width", i::TOOL_HOVER_WIDTH),
        (
            "toolbar.button(PRESSED).stroke.width",
            i::TOOL_PRESSED_WIDTH,
        ),
        ("toolbar.button_label(HOVER).color", i::TOOL_HOVER_LABEL),
        ("toolbar.button_label(PRESSED).color", i::TOOL_PRESSED_LABEL),
        ("toolbar.button(HOVER|CHECKED).fill", i::TOOL_NEVER_ON),
        ("toolbar.button(PRESSED|CHECKED).fill", i::TOOL_NEVER_ON),
        ("toolbar.button_label(CHECKED).color", i::TOOL_NEVER_ON),
        (
            "toolbar.button_label(HOVER|CHECKED).color",
            i::TOOL_NEVER_ON,
        ),
        (
            "toolbar.button_label(PRESSED|CHECKED).color",
            i::TOOL_NEVER_ON,
        ),
        ("toolbar.button_icon(NONE).color", i::TOOL_ICON_REST),
        ("toolbar.button_icon(HOVER).color", i::TOOL_ICON_HOVER),
        ("toolbar.button_icon(PRESSED).color", i::TOOL_ICON_PRESSED),
        ("toolbar.button_icon(CHECKED).color", i::EDIT_ICON_CHECKED),
        (
            "toolbar.button_icon(HOVER|CHECKED).color",
            i::EDIT_ICON_HOVER_CHECKED,
        ),
        (
            "toolbar.button_icon(PRESSED|CHECKED).color",
            i::EDIT_ICON_PRESSED_CHECKED,
        ),
    ];
    // The routes of the side-panel toggle's icon colour, on the toggle and its icon; its frame,
    // label and padding take the widget's (`info::widget_button_route`).
    let toggle: &[(&str, &str)] = &[
        (
            "button.icon(HOVER|CHECKED; variant=Flat).color",
            i::TOGGLE_ICON_HOVER,
        ),
        (
            "button.icon(PRESSED|CHECKED; variant=Flat).color",
            i::TOGGLE_ICON_PRESSED,
        ),
        (
            "button.icon(HOVER; variant=Flat).color",
            i::TOGGLE_ICON_CLOSED_HOVER,
        ),
        (
            "button.icon(PRESSED; variant=Flat).color",
            i::TOGGLE_ICON_CLOSED_PRESSED,
        ),
        ("button.icon(NONE; variant=Flat).color", i::TOGGLE_ICON_REST),
        (
            "button.icon(CHECKED; variant=Flat).color",
            i::TOGGLE_ICON_OPEN,
        ),
    ];
    // The routes of the other flat buttons, the Pages menu button and Widget Info's Copy, whose
    // padding is its own.
    let flat: &[(&str, &str)] = &[
        (
            "button.body(NONE; variant=Flat).padding.top",
            i::TOOL_PAD_FLAT,
        ),
        (
            "button.body(NONE; variant=Flat).padding.right",
            i::TOOL_PAD_FLAT,
        ),
        (
            "button.body(NONE; variant=Flat).padding.bottom",
            i::TOOL_PAD_FLAT,
        ),
        (
            "button.body(NONE; variant=Flat).padding.left",
            i::TOOL_PAD_FLAT,
        ),
        ("button.label(NONE; variant=Flat).color", i::FLAT_REST_LABEL),
        (
            "button.body(NONE; variant=Flat).corners",
            i::FLAT_REST_CORNERS,
        ),
        ("button.body(HOVER; variant=Flat).fill", i::FLAT_HOVER_FILL),
        (
            "button.body(PRESSED; variant=Flat).fill",
            i::FLAT_PRESSED_FILL,
        ),
        (
            "button.label(HOVER; variant=Flat).color",
            i::FLAT_HOVER_LABEL,
        ),
        (
            "button.label(PRESSED; variant=Flat).color",
            i::FLAT_PRESSED_LABEL,
        ),
        (
            "button.body(HOVER; variant=Flat).stroke.color",
            i::FLAT_HOVER_EDGE,
        ),
        (
            "button.body(PRESSED; variant=Flat).stroke.color",
            i::FLAT_PRESSED_EDGE,
        ),
        (
            "button.body(HOVER; variant=Flat).stroke.width",
            i::FLAT_HOVER_WIDTH,
        ),
        (
            "button.body(PRESSED; variant=Flat).stroke.width",
            i::FLAT_PRESSED_WIDTH,
        ),
        (
            "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color",
            i::FLAT_FOCUS_PEN,
        ),
        (
            "button.body(FOCUS_VISIBLE; variant=Flat).stroke.width",
            i::FLAT_FOCUS_PEN,
        ),
    ];
    let model_only: Vec<String> = native_theme_showcase_support::elements::model_only_homes()?
        .into_iter()
        .map(|entry| entry.home)
        .collect();
    let mut checked = 0usize;
    let mut wrong = Vec::new();
    let mut reached = BTreeSet::new();
    for element in listed_elements().iter().filter(|e| {
        e.id.starts_with("chrome.toolbar.")
            || e.id.starts_with("basic.icons.")
            || e.id.starts_with("chrome.status_bar.toggle")
            || e.id.starts_with("basic.buttons.toggle_on")
            || e.id == "basic.buttons.primary"
            || e.id == "basic.buttons.dialog_default"
            || e.id == "chrome.info.copy"
            || e.id.starts_with("chrome.page_tabs.menu")
    }) {
        let id = element.id.as_str();
        let group = if id.starts_with("chrome.toolbar.") || id.starts_with("basic.icons.") {
            tool
        } else if id.starts_with("chrome.status_bar.toggle") {
            toggle
        } else if id == "chrome.info.copy" || id == "chrome.page_tabs.menu" {
            flat
        } else {
            &[]
        };
        for home in element.homes.iter().filter(|h| model_only.contains(h)) {
            checked += 1;
            let pinned = own
                .iter()
                .position(|(e, h, _)| *e == id && h == home)
                .map(|at| {
                    (
                        Some(at),
                        own.get(at)
                            .map_or(String::new(), |(_, _, line)| (*line).to_owned()),
                    )
                })
                .or_else(|| crate::info::widget_button_route(id, home).map(|line| (None, line)))
                .or_else(|| {
                    group
                        .iter()
                        .find(|(h, _)| h == home)
                        .map(|(_, line)| (None, (*line).to_owned()))
                });
            let Some((at, line)) = pinned else {
                wrong.push(format!("{id} {home}: pinned to no route"));
                continue;
            };
            reached.extend(at);
            let how = crate::info::listed_how(&manifest, id, home, &seams);
            if how != line {
                wrong.push(format!("{id} {home}: {how:?}, pinned {line:?}"));
            }
        }
    }
    for (at, (id, home, _)) in own.iter().enumerate() {
        if !reached.contains(&at) {
            wrong.push(format!(
                "{id} {home}: pinned, but no listed model-only home"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(checked > 0, "no listed element lists such a home");
    // Another element that listed one of their homes would not take their route.
    for (element, routes) in [
        ("chrome.page_tabs.menu", &crate::info::TOGGLE_ROUTES[..]),
        (
            "basic.buttons.default",
            &crate::info::FLAT_BUTTON_ROUTES[..],
        ),
        (
            "basic.buttons.default",
            &crate::info::TOOL_BUTTON_ROUTES[..],
        ),
        ("basic.icons.heading", &crate::info::TOOL_BUTTON_ROUTES[..]),
        (
            "basic.buttons.default",
            &crate::info::TOOL_PADDING_ROUTES[..],
        ),
        ("chrome.info.copy", &crate::info::TOOL_PADDING_ROUTES[..]),
    ] {
        for (home, line) in routes {
            let how = crate::info::listed_how(&manifest, element, home, &seams);
            assert_ne!(how, *line, "{element} takes the route of {home}");
        }
    }
    for element in [
        "chrome.toolbar.command_palette",
        "chrome.page_tabs.menu",
        "basic.icons.copy",
    ] {
        for home in [
            "button.body(NONE).fill",
            "button.body(CHECKED; variant=Flat).fill",
            "toolbar.button(CHECKED).fill",
        ] {
            assert_eq!(
                crate::info::widget_button_route(element, home),
                None,
                "{element} takes the widget's route of {home}"
            );
        }
    }
    Ok(())
}

/// Each branch of the widgets crate's button route ([`crate::info::widget_button_route`]) on
/// the buttons it draws is pinned to its line: a home drawn names the kind and the state it is
/// drawn in, and one the widget never draws names what it draws in its place, the variant's,
/// the tool button's part, the checked state's while on, or the frame it hides at rest, so a
/// branch that routed a home to another line fails.
#[test]
fn the_widget_buttons_routes_name_what_the_widget_draws() {
    let call = "native-theme-egui-widgets button.rs, Button::ui, Look::of, Look::lay";
    let lays = |kind: &str, what: &str, role: &str, when: &str| {
        let stated = match (when.strip_suffix(" while on"), when) {
            (None, "at rest") => "where stated; else the scope's own",
            (None, _) => "where a rule states it for that state; else the scope's own",
            (Some("at rest"), _) => {
                "where a rule for CHECKED states it; else egui's own selected button's"
            }
            (Some(_), _) => {
                "where a rule for that state with CHECKED states it, or one for CHECKED alone; \
                 else egui's own selected button's"
            }
        };
        format!(
            "egui: native-theme-egui-widgets button::Button (ButtonKind::{kind}) lays {what} of \
             the theme's answer for the state it is drawn in over the {role} scope's entry for \
             that state, each pass: this home's {when}, {stated}"
        )
    };
    let cases: [(&str, &str, String); 13] = [
        (
            "basic.buttons.primary",
            "button.body(HOVER; variant=Primary).stroke.width",
            format!(
                "{} ({call})",
                lays(
                    "Primary",
                    "the outline's width",
                    "button",
                    "under the pointer"
                )
            ),
        ),
        (
            "basic.buttons.primary.label",
            "button.label(NONE; variant=Primary).color",
            format!(
                "{} ({call})",
                lays("Primary", "the label's colour", "button", "at rest")
            ),
        ),
        (
            "basic.buttons.primary",
            "button.body(FOCUS_VISIBLE).stroke.color",
            format!(
                "not drawn: the button is the Primary kind, drawn in \
                 button.body(FOCUS_VISIBLE; variant=Primary).stroke.color in its place, which a \
                 rule naming no variant feeds as it feeds this home ({call})"
            ),
        ),
        (
            "basic.buttons.toggle_on",
            "button.body(PRESSED|CHECKED).fill",
            format!(
                "{} ({call})",
                lays(
                    "Push",
                    "the fill",
                    "button",
                    "pressed on it (HOVER|PRESSED) while on"
                )
            ),
        ),
        (
            "basic.buttons.toggle_on",
            "button.body(PRESSED).fill",
            format!(
                "not drawn: the toggle is on, drawn in button.body(PRESSED|CHECKED).fill in its \
                 place, to which a rule for this state contributes as the theme's rules order \
                 them ({call})"
            ),
        ),
        (
            "basic.buttons.toggle_off",
            "button.body(CHECKED).fill",
            format!("not drawn: the button is never on ({call})"),
        ),
        (
            "basic.icons.edit",
            "button.label(CHECKED).color",
            format!(
                "egui: native-theme-egui-widgets button::Button (ButtonKind::Tool) letters the \
                 tool button in it while on, in every state, where a rule for CHECKED states it \
                 and the toolbar states the label's colour neither at rest while on nor in the \
                 state drawn ({call})"
            ),
        ),
        (
            "basic.icons.edit.label",
            "toolbar.button_label(HOVER|CHECKED).color",
            format!(
                "{}, or button.label(CHECKED).color where a rule for CHECKED states it ({call})",
                lays(
                    "Tool",
                    "the label's colour",
                    "toolbar",
                    "under the pointer while on"
                )
            ),
        ),
        (
            "basic.icons.edit",
            "toolbar.button(NONE).fill",
            format!(
                "not drawn while off: the frame is hidden at rest unless the theme states \
                 toolbar.button(NONE).fill, which shows it; while on, \
                 toolbar.button(CHECKED).fill in its place ({call})"
            ),
        ),
        (
            "basic.icons.edit",
            "toolbar.button(HOVER).stroke.width",
            format!(
                "{}, while off; while on, toolbar.button(HOVER|CHECKED).stroke.width in its \
                 place ({call})",
                lays(
                    "Tool",
                    "the outline's width",
                    "toolbar",
                    "under the pointer"
                )
            ),
        ),
        (
            "chrome.status_bar.toggle",
            "button.body(CHECKED; variant=Flat).stroke.color",
            format!(
                "{} ({call})",
                lays(
                    "Flat",
                    "the outline's colour, a translucent one composited over the fill drawn",
                    "button",
                    "at rest while on"
                )
            ),
        ),
        (
            "chrome.status_bar.toggle",
            "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color",
            format!(
                "{}, while off; while on, \
                 button.body(FOCUS_VISIBLE|CHECKED; variant=Flat).stroke.color in its place \
                 ({call})",
                lays(
                    "Flat",
                    "the outline's colour, a translucent one composited over the fill drawn",
                    "button",
                    "focused after a key"
                )
            ),
        ),
        (
            "chrome.status_bar.toggle",
            "button.body(NONE; variant=Flat).padding.left",
            format!(
                "not drawn: the button is padded by its scope's own spacing.button_padding, the \
                 push button's button.body(NONE).padding where stated, not the Flat variant's \
                 ({call})"
            ),
        ),
    ];
    for (element, home, line) in cases {
        assert_eq!(
            crate::info::widget_button_route(element, home).as_deref(),
            Some(line.as_str()),
            "{element} {home}"
        );
    }
    for (element, home) in [
        ("basic.buttons.primary", "button.body(NONE).padding.top"),
        (
            "basic.icons.edit.icon",
            "toolbar.button_icon(CHECKED).color",
        ),
        (
            "chrome.status_bar.toggle",
            "button.icon(CHECKED; variant=Flat).color",
        ),
        ("basic.buttons.toggle_on", "button.body(NONE).min_size[0]"),
    ] {
        assert_eq!(
            crate::info::widget_button_route(element, home),
            None,
            "{element} {home}"
        );
    }
}

/// The Pages menu button, padded as the tool buttons are (`demo::tool_button`, which pads by the
/// left and top sides alone), takes the tool buttons' padding routes, its right and bottom sides
/// not drawn where the left and top stand for them, not `mapping.toml`'s rows; Widget Info's
/// Copy, which `info::widget_tab` pads per side, takes its own: each push padding side drawn,
/// each flat one not drawn; the side-panel toggle, the widgets crate's flat button, which its
/// scope pads, takes `mapping.toml`'s rows for the push padding and the widget's route, not
/// drawn, for the flat one.
#[test]
fn the_flat_buttons_padding_routes_name_what_pads_them() -> Result<(), String> {
    use crate::info as i;
    let manifest = Manifest::parse(MANIFEST)?;
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::Button,
        RoleVariant::Normal,
    )];
    let copy = [
        ("button.body(NONE).padding.top", i::COPY_PAD_TOP),
        ("button.body(NONE).padding.right", i::COPY_PAD_RIGHT),
        ("button.body(NONE).padding.bottom", i::COPY_PAD_BOTTOM),
        ("button.body(NONE).padding.left", i::COPY_PAD_LEFT),
        (
            "button.body(NONE; variant=Flat).padding.top",
            i::COPY_PAD_FLAT,
        ),
        (
            "button.body(NONE; variant=Flat).padding.right",
            i::COPY_PAD_FLAT,
        ),
        (
            "button.body(NONE; variant=Flat).padding.bottom",
            i::COPY_PAD_FLAT,
        ),
        (
            "button.body(NONE; variant=Flat).padding.left",
            i::COPY_PAD_FLAT,
        ),
    ];
    let mut wrong = Vec::new();
    for (home, _) in &i::TOOL_PADDING_ROUTES {
        let element = "chrome.status_bar.toggle";
        let how = crate::info::listed_how(&manifest, element, home, &seams);
        let want = if home.contains("variant=Flat") {
            crate::info::widget_button_route(element, home)
                .ok_or(format!("{element} {home}: no widget route"))?
        } else {
            crate::info::how_line(&manifest, home, &seams)
        };
        if how != want {
            wrong.push(format!("{element} {home}: {how:?}, not {want:?}"));
        }
    }
    for (element, routes) in [
        ("chrome.page_tabs.menu", &i::TOOL_PADDING_ROUTES[..]),
        ("chrome.info.copy", &copy[..]),
    ] {
        let listed = listed_elements()
            .into_iter()
            .find(|e| e.id == element)
            .ok_or(format!("the list has no {element}"))?;
        for (home, line) in routes {
            if !listed.homes.iter().any(|h| h == home) {
                wrong.push(format!("{element} lists no {home}"));
            }
            let how = crate::info::listed_how(&manifest, element, home, &seams);
            if how != *line {
                wrong.push(format!("{element} {home}: {how:?}, not {line:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Widget Info's Copy box keeps the scope's own button padding on a side the theme leaves
/// unstated (0.8.0 spec §10, rule 0), as egui's other buttons do, and takes each stated side: on
/// every preset in both schemes, each side of `info::copy_padding` is `button.body(NONE).padding`'s
/// where stated, else `Spacing::button_padding`'s, `y` above and below and `x` left and right;
/// at least one preset leaves a side unstated, so the fallback is tested; without a 0.8.0 theme
/// all four are the scope's own.
#[test]
fn the_copy_box_keeps_egui_s_padding_where_the_theme_states_none() -> Result<(), String> {
    use native_theme::{Preset, Theme, ThemeContext, WidgetState};
    let own = egui::Style::default().spacing.button_padding;
    assert_eq!(
        crate::info::copy_padding(own, None),
        [own.y, own.x, own.y, own.x]
    );
    let mut unstated = Vec::new();
    let mut wrong = Vec::new();
    for &preset in Preset::ALL {
        for (scheme, context) in [
            ("light", ThemeContext::light()),
            ("dark", ThemeContext::dark()),
        ] {
            let r = Theme::preset(preset).resolve(&context);
            let stated = native_theme_egui::padding_of(&r.button.body(WidgetState::NONE));
            let drawn = crate::info::copy_padding(own, Some(&r));
            for ((side, stated), (drawn, egui)) in ["top", "right", "bottom", "left"]
                .into_iter()
                .zip(stated)
                .zip(drawn.into_iter().zip([own.y, own.x, own.y, own.x]))
            {
                if stated.is_none() {
                    unstated.push(format!("{preset:?} {scheme} {side}"));
                }
                if drawn != stated.unwrap_or(egui) {
                    wrong.push(format!(
                        "{preset:?} {scheme} {side}: {drawn}, stated {stated:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(
        !unstated.is_empty(),
        "every preset states every side of the push button's padding, so the fallback is untested"
    );
    Ok(())
}

/// The Basic switches' label homes, which no `mapping.toml` row holds, are routed to the
/// companion crate's switch that reads them ([`crate::info::SWITCH_LABEL_ROUTES`]), not shown
/// as unreachable: every `switch.label` home the three switches and their labels list, each
/// with its claim, painted by the switch, or not read by it with its reason.
#[test]
fn the_switch_label_routes_name_the_switch_that_draws_them() -> Result<(), String> {
    const READ: &str = "egui: native-theme-egui-widgets Switch";
    const CLAIMS: [(&str, Option<&str>); 4] = [
        ("switch.label(NONE)", None),
        ("switch.label(NONE).color", None),
        ("switch.label(CHECKED).color", None),
        ("switch.label(DISABLED|CHECKED).color", None),
    ];
    let manifest = Manifest::parse(MANIFEST)?;
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::Switch,
        RoleVariant::Normal,
    )];
    let mut checked = 0usize;
    let mut wrong = Vec::new();
    for element in listed_elements()
        .iter()
        .filter(|e| e.id.starts_with("basic.switches."))
    {
        for home in element
            .homes
            .iter()
            .filter(|h| h.starts_with("switch.label("))
        {
            checked += 1;
            let how = crate::info::listed_how(&manifest, &element.id, home, &seams);
            let claimed = match CLAIMS.iter().find(|(h, _)| *h == home.as_str()) {
                Some((_, None)) => {
                    how.starts_with(READ) && how.contains(" paints it") && !how.contains("not read")
                }
                Some((_, Some(unread))) => how.starts_with(unread),
                None => false,
            };
            if !claimed || how.contains("not reachable") {
                wrong.push(format!("{} {home}: {how:?}", element.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(
        checked, 12,
        "the font and the colour of each of the three switches and of its label"
    );
    Ok(())
}

/// A tab's label is drawn at the weight the theme states for it, so the tabs' Widget Info names
/// the call that applies it (`demo::tab_label`) for the label's weight, its other fields
/// by their `mapping.toml` rows: on material-3, whose `tab.label(NONE).weight` is stated apart
/// from the body's, each page tab and inspector tab is in the face registered at that weight
/// (`demo::weighted_family`), the faces held on every host ([`hold_weights`]).
#[test]
fn a_tab_label_is_drawn_at_its_stated_weight() -> Result<(), String> {
    use crate::info::{TAB_ELEMENTS, TAB_LABEL_PER_CALL};
    let manifest = Manifest::parse(MANIFEST)?;
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::Tab,
        RoleVariant::Normal,
    )];
    let home = "tab.label(NONE)";
    let plain = crate::info::how_line(&manifest, home, &seams);
    for id in TAB_ELEMENTS {
        let how = crate::info::listed_how(&manifest, id, home, &seams);
        for (_, route) in TAB_LABEL_PER_CALL {
            assert!(how.contains(route), "{id}: {how:?}");
        }
        assert_ne!(
            how, plain,
            "{id}: the label's weight keeps the manifest's route"
        );
    }
    assert!(
        !plain.contains("demo::tab_label"),
        "an element that is no tab keeps the manifest's routes: {plain:?}"
    );

    let preset = "material-3";
    let mut basic = open_page_under(Page::Basic, egui::Theme::Light, preset);
    let r = basic
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?
        .clone();
    let weight = native_theme_egui::role_font_weight(&r, native_theme_egui::Role::Tab)
        .map_err(|e| e.to_string())?;
    let body = native_theme_egui::font_weight(&r).map_err(|e| e.to_string())?;
    assert_ne!(weight, body, "{preset}: the tab's weight is not the body's");
    hold_weights(&mut basic, &[weight]);
    for (id, label) in [
        ("chrome.page_tabs.basic", "Basic"),
        ("chrome.page_tabs.buttons", "Buttons"),
        ("chrome.side_panel.inspector_tabs.widget", "Widget"),
        ("chrome.side_panel.inspector_tabs.theme", "Theme"),
    ] {
        let tab = basic.state().registry.places()[id];
        assert_eq!(
            galley_font(&basic, label, &[tab]).family,
            weighted(weight, body),
            "{preset}: {id} is not at tab.label(NONE).weight"
        );
    }
    Ok(())
}

/// The face a tab's label is drawn in at its stated weight is one `demo::Semibold::register`
/// registers, not only one a test holds ([`hold_weights`]): on material-3 with its tab label
/// patched to a weight no other text of it is drawn at, with that weight's family dropped from
/// the fonts (as an install's `set_fonts` drops what was added before it), a registration
/// handed egui's own proportional face for every face it asks for (`Semibold::register_with`)
/// binds that family from the patched theme and not from the unpatched one, so the page tabs
/// are drawn in it.
#[cfg(feature = "system-fonts")]
#[test]
fn the_tab_labels_weight_face_is_registered_by_semibold() -> Result<(), String> {
    let preset = "material-3";
    let mut basic = open_page_under(Page::Basic, egui::Theme::Light, preset);
    let unpatched = basic.state().atlas.clone();
    let patch = native_theme::ThemePatch::from_toml("[[widgets.tab.rules]]\nlabel.weight = 800\n")
        .map_err(|e| e.to_string())?;
    let atlas = unpatched.patched(&patch)?;
    let ctx = basic.ctx.clone();
    basic.state_mut().adopt_pair(&ctx, atlas.clone());
    basic.run_steps(4);
    let r = atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?;
    let weight = native_theme_egui::role_font_weight(r, native_theme_egui::Role::Tab)
        .map_err(|e| e.to_string())?;
    let body = native_theme_egui::font_weight(r).map_err(|e| e.to_string())?;
    assert_eq!(weight, 800, "{preset}: the patched tab weight");
    assert_ne!(weight, body, "{preset}: the tab's weight is not the body's");
    let family = crate::demo::weight_family(weight);
    let own = egui::FontDefinitions::default();
    let name = own
        .families
        .get(&egui::FontFamily::Proportional)
        .and_then(|names| names.first())
        .ok_or("egui has no proportional face")?;
    let data = own.font_data.get(name).ok_or("egui's face has no data")?;
    let (bytes, index) = ((*data.font).as_ref().to_vec(), data.index);
    let bound = |ctx: &egui::Context| ctx.fonts(|f| f.definitions().families.contains_key(&family));

    let mut fonts = ctx.fonts(|f| f.definitions().clone());
    fonts.families.remove(&family);
    ctx.set_fonts(fonts);
    basic.run_steps(2);
    assert!(!bound(&ctx), "{preset}: the family is still bound");
    basic
        .state_mut()
        .semibold
        .register_with(&ctx, &unpatched, |_, _, _| Some((bytes.clone(), index)));
    basic.run_steps(2);
    assert!(
        !bound(&ctx),
        "{preset}: the unpatched theme asks for a face at the patched tab weight"
    );
    basic
        .state_mut()
        .semibold
        .register_with(&ctx, &atlas, |_, _, _| Some((bytes.clone(), index)));
    basic.run_steps(2);
    assert!(
        bound(&ctx),
        "{preset}: the tab weight's face is not registered"
    );
    let tab = basic.state().registry.places()["chrome.page_tabs.basic"];
    assert_eq!(
        galley_font(&basic, "Basic", &[tab]).family,
        family,
        "{preset}: the Basic tab is not in the registered face"
    );
    Ok(())
}

/// The Basic page paints the List's frame per call (`pages::basic::list_frame`) and rounds the
/// rows' fills where they meet it (`inner_corners`), and the widget crate's `table::Table` the
/// table's frame and the corners of the fills that meet it, so their routes name that call, not
/// the `Role::List` scope's style field `mapping.toml` names for the connector: the
/// frames' and the rows' radius and width (the frames' fill and line colour are per-call rows of
/// the manifest already).
#[test]
fn the_list_and_table_frame_routes_name_the_call_that_paints_them() {
    let manifest = Manifest::parse(MANIFEST).expect("the manifest parses");
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::List,
        RoleVariant::Normal,
    )];
    let mut checked = 0usize;
    let mut wrong = Vec::new();
    for element in listed_elements() {
        let id = element.id.as_str();
        let painted = [
            "basic.list.frame",
            "basic.table.frame",
            "basic.table.header",
        ]
        .contains(&id)
            || id.starts_with("basic.table.row_")
            || id.starts_with("basic.list.row_");
        if !painted {
            continue;
        }
        for leaf in [
            "list.container(NONE).corners",
            "list.container(NONE).stroke.width",
        ] {
            if !element.homes.iter().any(|l| l == leaf) {
                continue;
            }
            checked += 1;
            let how = crate::info::listed_how(&manifest, &element.id, leaf, &seams);
            let call = if id.starts_with("basic.table.") {
                "table::Table"
            } else if id.ends_with(".frame") {
                "list_frame"
            } else {
                "inner_corners"
            };
            if !how.contains(call) || how.contains("visuals.") {
                wrong.push(format!("{} {leaf}: {how:?}", element.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(
        checked, 14,
        "the two frames', the table's header and last row's and the List's three rows' two \
         leaves"
    );
    // Only the rows' ids name their elements by prefix: an element under the header or a frame
    // is not that element.
    for (id, call) in [
        ("basic.table.header.name", "inner_corners"),
        ("basic.list.frame.edge", "list_frame"),
    ] {
        let how = crate::info::listed_how(&manifest, id, "list.container(NONE).corners", &seams);
        assert!(
            !how.contains(call),
            "{id} takes another element's route: {how:?}"
        );
    }
}

/// The table's Widget Info names the two homes of where its rows and its grid end
/// (`list.rows_end_at_last_column`, `list.grid_line_after_last_column`, K256), fields of 0.8.3
/// alone, by what the widget crate's `table::Table` draws of each, stated or not (lanes after core
/// 11, item 3).
#[test]
fn the_tables_routes_name_where_its_rows_and_grid_end() {
    let manifest = Manifest::parse(MANIFEST).expect("the manifest parses");
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::List,
        RoleVariant::Normal,
    )];
    let frame = listed_elements()
        .into_iter()
        .find(|e| e.id == "basic.table.frame")
        .expect("the table's frame is listed");
    for (home, line) in [
        ("list.rows_end_at_last_column", crate::info::TABLE_ROWS_END),
        (
            "list.grid_line_after_last_column",
            crate::info::TABLE_FAR_LINE,
        ),
    ] {
        assert!(
            frame.homes.iter().any(|h| h == home),
            "the table's frame lists no {home}"
        );
        let how = crate::info::listed_how(&manifest, "basic.table.frame", home, &seams);
        assert_eq!(how, line, "{home}");
        for part in ["table::Table", "unstated", "egui_extras"] {
            assert!(how.contains(part), "{home}: {how:?} names no {part}");
        }
    }
}

/// The Basic page's table alone is egui_extras' (`table::Table`, in its `Role::List` scope): no
/// other listed element of the page names a field of the list scope's `visuals.table`, the
/// List's in that scope, every other in none, and the table's cell sides, header fill and the
/// width of its grid's lines name the fields egui_extras draws them from.
#[test]
fn the_basic_table_alone_names_the_table_style() {
    let manifest = Manifest::parse(MANIFEST).expect("the manifest parses");
    let list = [crate::demo::Seam::Role(
        native_theme_egui::Role::List,
        RoleVariant::Normal,
    )];
    let mut checked = 0usize;
    let mut wrong = Vec::new();
    for element in listed_elements() {
        let id = element.id.as_str();
        if !id.starts_with("basic.") || id.starts_with("basic.table.") {
            continue;
        }
        let in_list = id.starts_with("basic.list.");
        let seams = if in_list { list.as_slice() } else { &[] };
        for home in &element.homes {
            checked += usize::from(in_list);
            let how = crate::info::listed_how(&manifest, id, home, seams);
            if how.contains("visuals.table") {
                wrong.push(format!("{id} {home}: {how:?}"));
            }
        }
    }
    assert!(checked > 0, "no element of the List is listed");
    for (id, home, field) in [
        (
            "basic.table.row_1",
            "list.row(NONE).padding.left",
            "visuals.table.cell_margin.left",
        ),
        (
            "basic.table.row_1",
            "list.row(NONE).padding.right",
            "visuals.table.cell_margin.right",
        ),
        (
            "basic.table.header",
            "list.header(NONE).fill",
            "visuals.table.header_fill",
        ),
        (
            "basic.table.frame",
            "separator.thickness",
            "visuals.table.header_stroke.width",
        ),
        (
            "basic.table.header",
            "separator.thickness",
            "visuals.table.header_stroke.width",
        ),
    ] {
        let how = crate::info::listed_how(&manifest, id, home, &list);
        if !how.contains(field) {
            wrong.push(format!("{id} {home}: {how:?}, not {field}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A selected list or table row takes its unfocused look per call (a List row in
/// `pages::basic::RowLook::of`, a table row in the widget crate's `table::Rows::row` and its
/// label in `table::Look::body`, the highlight and the label queried with `UNFOCUSED_VIEW`), so
/// the routes of its and its label's `colors.selection.unfocused_*` homes name that call and
/// when it takes them.
#[test]
fn the_selected_rows_unfocused_pair_routes_name_row_look() {
    let manifest =
        Manifest::parse(MANIFEST).unwrap_or_else(|error| panic!("the manifest parses: {error}"));
    let seams = [crate::demo::Seam::Role(
        native_theme_egui::Role::List,
        RoleVariant::Normal,
    )];
    let mut checked = 0usize;
    let mut wrong = Vec::new();
    for element in listed_elements() {
        let id = element.id.as_str();
        if !(id.starts_with("basic.table.row_") || id.starts_with("basic.list.row_")) {
            continue;
        }
        for leaf in [
            "colors.selection.unfocused_background",
            "colors.selection.unfocused_foreground",
        ] {
            if !element.homes.iter().any(|l| l == leaf) {
                continue;
            }
            checked += 1;
            let how = crate::info::listed_how(&manifest, id, leaf, &seams);
            let call = match (id.starts_with("basic.table."), leaf) {
                (false, _) => "RowLook::of",
                (true, "colors.selection.unfocused_background") => "table::Rows::row",
                (true, _) => "table::Look::body",
            };
            if !how.contains(call) || !how.contains("not focused") {
                wrong.push(format!("{id} {leaf}: {how:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(
        checked, 5,
        "the table's and the List's selected rows' two leaves and the List's label's text colour"
    );
}

/// The family drawn in a family's place is the substitute the atlas's note for that family
/// names: none for a family with no note, or whose note names no substitute (`demo::drawn_family`
/// over the `(family, substitute)` pairs `demo::unavailable_families` takes from the notes).
#[test]
fn the_drawn_family_is_the_notes_substitute() {
    use crate::demo::drawn_family;
    let unavailable = [("Segoe UI", Some("Adwaita Sans")), ("Cascadia Mono", None)];
    assert_eq!(drawn_family(&unavailable, "Segoe UI"), Some("Adwaita Sans"));
    assert_eq!(drawn_family(&unavailable, "Noto Sans"), None);
    assert_eq!(drawn_family(&unavailable, "Cascadia Mono"), None);
    assert_eq!(drawn_family(&[], "Segoe UI"), None);
}

/// A family the font plan loads is drawn as its notes say (`demo::planned_drawing`, over
/// literal notes): as stated with none; in the substitute a `FontFamilyUnavailable` note names;
/// in egui's own face where that note names none, where the substitute's face failed epaint's
/// parse (a `FontDataInvalid` note under the theme's family, which the substitute's face is
/// registered under), and, as "in no face egui can draw", where the family's own face did.
#[test]
fn a_planned_family_is_drawn_as_its_notes_say() {
    use crate::demo::planned_drawing;
    use native_theme_showcase_support::status::DrawnFamily;
    let own = ("proportional", Some("Ubuntu-Light"));
    let generic = |held_weights| DrawnFamily::Generic {
        toolkit: "egui",
        kind: "proportional",
        family: Some("Ubuntu-Light"),
        held_weights,
    };
    let substituted = [("Segoe UI", Some("Adwaita Sans"))];
    let unsubstituted = [("Segoe UI", None)];
    assert_eq!(
        planned_drawing(&[], &[], "Noto Sans", own),
        DrawnFamily::Stated
    );
    assert_eq!(
        planned_drawing(&substituted, &[], "Segoe UI", own),
        DrawnFamily::Named("Adwaita Sans")
    );
    assert_eq!(
        planned_drawing(&unsubstituted, &[], "Segoe UI", own),
        generic(None)
    );
    assert_eq!(
        planned_drawing(&substituted, &["Segoe UI"], "Segoe UI", own),
        generic(None)
    );
    assert_eq!(
        planned_drawing(&[], &["Noto Sans"], "Noto Sans", own),
        generic(Some(&[]))
    );
    assert_eq!(
        planned_drawing(&[], &["Hack"], "Noto Sans", own),
        DrawnFamily::Stated
    );
}

/// A face the showcase adds at another weight than the body's that fails epaint's parse is
/// skipped and noted, where epaint panicked at the next pass loading it ("Error parsing ...
/// TTF/OTF font file", `epaint/src/text/fonts.rs:990`, in release too): 64 zero bytes added
/// at weight 650 leave the pass running, that weight's family unbound, so text at it is
/// drawn in the body's face (`demo::weighted_family`), and the Theme tab's Notes list it.
#[cfg(feature = "system-fonts")]
#[test]
fn a_weight_face_epaint_cannot_parse_is_skipped_and_noted() {
    let mut harness = open_page(Page::Basic, egui::Theme::Light);
    let ctx = harness.ctx.clone();
    let family = crate::demo::weight_family(650);
    harness.state_mut().semibold.add_face(
        &ctx,
        ("Broken Sans", 650),
        family.clone(),
        vec![0; 64],
        0,
    );
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| harness.run_steps(2)));
    assert!(
        ran.is_ok(),
        "the pass after adding an unparsable face panicked"
    );
    assert!(
        !ctx.fonts(|f| f.definitions().families.contains_key(&family)),
        "the unparsable face's family is bound"
    );
    assert_eq!(
        harness.state().semibold.invalid(),
        [("Broken Sans".to_string(), 650)]
    );
    harness.state_mut().inspector_tab = crate::chrome::InspectorTab::Theme;
    harness.run_steps(2);
    let noted = harness
        .query_all(By::new().predicate(|n| {
            n.value().is_some_and(|v| {
                v.starts_with("FontDataInvalid\n") && v.contains("Broken Sans") && v.contains("650")
            })
        }))
        .count();
    assert_eq!(
        noted, 1,
        "the Theme tab's Notes do not list the skipped face"
    );
}

/// A face asked for under two of the showcase's families at one weight is noted once, as the
/// connector notes a face of its plan once (`Note::FontDataInvalid`): the semibold family and
/// `weight_family(600)` both ask for the face at weight 600 where a text role is drawn at 600
/// (windows-11), so the same unparsable face reaches `add_face` twice.
#[cfg(feature = "system-fonts")]
#[test]
fn a_face_skipped_under_two_families_is_noted_once() {
    let mut harness = open_page(Page::Basic, egui::Theme::Light);
    let ctx = harness.ctx.clone();
    for family in [
        egui::FontFamily::Name(crate::demo::SEMIBOLD_FAMILY.into()),
        crate::demo::weight_family(600),
    ] {
        harness
            .state_mut()
            .semibold
            .add_face(&ctx, ("Broken Sans", 600), family, vec![0; 64], 0);
    }
    assert_eq!(
        harness.state().semibold.invalid(),
        [("Broken Sans".to_string(), 600)]
    );
    harness.state_mut().inspector_tab = crate::chrome::InspectorTab::Theme;
    harness.run_steps(2);
    let noted = harness
        .query_all(By::new().predicate(|n| {
            n.value().is_some_and(|v| {
                v.starts_with("FontDataInvalid\n") && v.contains("Broken Sans") && v.contains("600")
            })
        }))
        .count();
    assert_eq!(
        noted, 1,
        "the Theme tab's Notes list the skipped face more than once"
    );
}

/// The fonts of the galleys of `text` painted in the inspector: across the side panel's width and
/// below its Widget and Theme tabs, so a tab's own label and the theme settings' are not among
/// them, and a line the inspector's scroll area holds below the window is.
fn inspector_fonts(harness: &Harness<'_, App>, text: &str) -> Vec<egui::FontId> {
    let records = harness.state().registry.records();
    let panel = records
        .iter()
        .find(|r| r.info.kind == "Side panel")
        .map(|r| r.rect)
        .expect("the side panel records itself");
    let below = records
        .iter()
        .filter(|r| r.info.kind == "Tab · Inspector")
        .map(|r| r.rect.bottom())
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(below.is_finite(), "the inspector records its tabs");
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape)
                if shape.galley.job.text == text
                    && panel.x_range().contains(shape.pos.x)
                    && shape.pos.y >= below =>
            {
                shape
                    .galley
                    .job
                    .sections
                    .first()
                    .map(|s| s.format.font_id.clone())
            }
            _ => None,
        })
        .collect()
}

/// M9-122: the Theme tab draws its section names as the Widget tab draws its own, in
/// `InfoText`'s semibold at the side panel's text size, so switching tabs keeps one heading
/// style; the font is read from the Widget tab's painted "Theme" section name, and the
/// section-heading role the names were drawn in is a size apart under the preset.
#[test]
fn the_theme_tabs_section_names_are_the_widget_tabs_semibold() -> Result<(), String> {
    let mut harness = open_page(Page::Basic, egui::Theme::Light);
    let pos = centre_of(&harness, "toggle button (on)");
    hover_and_settle(&mut harness, pos);
    let shown = inspector_fonts(&harness, "Theme");
    let [want] = shown.as_slice() else {
        panic!("the Widget tab paints one \"Theme\" section name: {shown:?}");
    };
    let heading = native_theme_egui::text_role_font(
        harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or("no 0.8.0 theme installed")?,
        native_theme_egui::TextRole::SectionHeading,
    );
    assert_ne!(
        heading.size, want.size,
        "{TEST_PRESET}: the section-heading role is the panel's size, so the test shows nothing"
    );
    harness.state_mut().inspector_tab = crate::chrome::InspectorTab::Theme;
    harness.run_steps(2);
    for name in [
        "Theme",
        "Notes",
        "Fonts",
        "Window",
        "Fields left at egui's own value",
    ] {
        assert_eq!(
            inspector_fonts(&harness, name),
            std::slice::from_ref(want),
            "the Theme tab's {name:?} section name"
        );
    }
    Ok(())
}

/// The label of the theme's `stated` family the showcase must show, read from what the
/// harness has installed: the stated name alone where the atlas holds no
/// `Note::FontFamilyUnavailable` or `Note::FontDataInvalid` for it; the platform's substitute
/// where its note names one (`status::family_label`); egui's generic family in egui's own first
/// face of it, as the fonts the pass draws with hold it, where its note names none, where a
/// face registered under it failed epaint's parse, or wherever the build loads no system font
/// (feature `system-fonts` off), `monospace` for the monospace font, else `proportional`.
fn drawn_label(harness: &Harness<'_, App>, stated: &str, mono: bool) -> String {
    use native_theme_showcase_support::status::{DrawnFamily, family_label};
    let (kind, chain) = if mono {
        ("monospace", egui::FontFamily::Monospace)
    } else {
        ("proportional", egui::FontFamily::Proportional)
    };
    let own = harness.ctx.fonts(|f| {
        f.definitions()
            .families
            .get(&chain)
            .and_then(|faces| faces.first().cloned())
    });
    if !cfg!(feature = "system-fonts") {
        return DrawnFamily::Unloaded {
            toolkit: "egui",
            kind,
            family: own.as_deref(),
        }
        .label(stated);
    }
    let notes = harness.state().atlas.notes();
    let noted = notes.iter().find_map(|note| match note {
        native_theme_egui::Note::FontFamilyUnavailable {
            family, substitute, ..
        } if &**family == stated => Some(substitute.clone()),
        _ => None,
    });
    let dropped = notes.iter().any(|note| {
        matches!(note, native_theme_egui::Note::FontDataInvalid { family, .. }
            if &**family == stated)
    });
    let generic = |held_weights| {
        DrawnFamily::Generic {
            toolkit: "egui",
            kind,
            family: own.as_deref(),
            held_weights,
        }
        .label(stated)
    };
    match noted {
        Some(Some(substitute)) if !dropped => family_label(stated, Some(&substitute)),
        Some(_) => generic(None),
        None if dropped => generic(Some(&[])),
        None => stated.to_string(),
    }
}

/// The value of Widget Info's row for `leaf`, the text after the leaf on its first line: a
/// row is a `Label`, whose text is its AccessKit value (`egui/src/response.rs:962-964`).
fn info_row_value(harness: &Harness<'_, App>, leaf: &str) -> String {
    let prefix = format!("{leaf} ");
    harness
        .query_all(By::new().predicate(|n| n.value().is_some_and(|v| v.starts_with(&prefix))))
        .filter_map(|n| n.accesskit_node().value())
        .find_map(|value| {
            value
                .lines()
                .next()
                .and_then(|line| line.strip_prefix(&prefix))
                .map(str::to_string)
        })
        .unwrap_or_else(|| panic!("Widget Info shows no {leaf} row"))
}

/// Every font label names the family egui draws, as the atlas records it: the status bar's
/// font item, the Theme tab's `font_family` and `mono_font_family` rows, Widget Info's
/// `typography.body.family` row (hover a Basic group heading), its `switch.label(NONE)` row (the
/// Basic "Off" switch), its `typography.monospace` row (the Basic "Monospace" line) and its
/// `button.label(NONE)` row (the Basic "Button"), under windows-11, set directly as `--theme` does not
/// take it here. Conditioned on the host: where the system lacks "Segoe UI", the
/// atlas notes it and the labels name the substitute drawn in its place (fontconfig's match on
/// Linux); where it has it, the stated name alone; and without feature `system-fonts`,
/// egui's own face. The expected texts are read from the installed atlas ([`drawn_label`]).
#[test]
fn every_font_label_names_the_drawn_family() -> Result<(), String> {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "windows-11");
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .cloned()
        .ok_or("windows-11: no 0.8.0 theme installed")?;
    let (body_family, mono_family) = (&r.typography.body.family, &r.typography.monospace.family);
    let body = drawn_label(&harness, body_family, false);
    println!("windows-11's {body_family:?} is shown as {body:?}");
    let mono = drawn_label(&harness, mono_family, true);
    println!("windows-11's {mono_family:?} is shown as {mono:?}");
    let button_family = r.button.label(native_theme::WidgetState::NONE).family;
    let button = drawn_label(&harness, &button_family, false);
    let switch_family = r.switch.label(native_theme::WidgetState::NONE).family;
    let switch = drawn_label(&harness, &switch_family, false);
    // A `Label`'s text is its AccessKit value (`egui/src/response.rs:962-964`).
    let values = |harness: &Harness<'_, App>| -> Vec<String> {
        harness
            .query_all(By::new().predicate(|n| n.value().is_some()))
            .filter_map(|n| n.accesskit_node().value())
            .collect()
    };
    let font_item = format!(
        "{body} {}",
        native_theme_showcase_support::status::defined_size(&r.typography.body)
    );
    let environment = values(&harness)
        .into_iter()
        // The preset item names the selection, windows-11.
        .find(|v| v.contains(" · ") && v.contains("windows-11"))
        .ok_or("no environment line")?;
    assert!(
        environment.split(" · ").any(|item| item == font_item),
        "the status bar does not name the drawn family as {font_item:?}: {environment}"
    );
    harness.state_mut().inspector_tab = crate::chrome::InspectorTab::Theme;
    harness.run_steps(2);
    let shown = values(&harness);
    for (key, label) in [("font_family", &body), ("mono_font_family", &mono)] {
        let row = format!("{key}\n{label}");
        assert!(
            shown.contains(&row),
            "the Theme tab shows no {row:?}: {:?}",
            shown
                .iter()
                .filter(|v| v.starts_with(key))
                .collect::<Vec<_>>()
        );
    }
    harness.state_mut().inspector_tab = crate::chrome::InspectorTab::Widget;
    harness.run_steps(2);
    let mut row = |kind: &str, leaf: &str| {
        let pos = centre_of(&harness, kind);
        hover_and_settle(&mut harness, pos);
        info_row_value(&harness, leaf)
    };
    assert_eq!(row("heading", "typography.body.family"), body);
    for (kind, leaf, label) in [
        ("switch (off)", "switch.label(NONE)", &switch),
        ("Label (monospace)", "typography.monospace", &mono),
        ("button (enabled)", "button.label(NONE)", &button),
    ] {
        let font = row(kind, leaf);
        assert!(
            font.starts_with(&format!("{label} ")),
            "the {leaf} row does not name the drawn family {label:?}: {font}"
        );
    }
    Ok(())
}

/// What egui draws a font whose stated family is not the one the font plan loaded for its kind
/// in, as the showcase must name it: the face of the installed 0.8.0 light theme's
/// `typography.body` (or `typography.monospace` for the monospace font), that family labelled by [`drawn_label`]
/// (connector `fonts.rs`: the plan registers the light variant's two default families, and
/// every `FontId` the connector hands out names `Proportional` or `Monospace`).
fn other_font_label(
    harness: &Harness<'_, App>,
    stated: &str,
    mono: bool,
) -> Result<String, String> {
    // The plan loads the installed 0.8.0 light theme's families.
    let light = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 light theme installed")?;
    let (font, planned) = if mono {
        (
            "the light variant's typography.monospace",
            light.typography.monospace.family.to_string(),
        )
    } else {
        (
            "the light variant's typography.body",
            light.typography.body.family.to_string(),
        )
    };
    let family = drawn_label(harness, &planned, mono);
    Ok(
        native_theme_showcase_support::status::DrawnFamily::OtherFont {
            toolkit: "egui",
            font,
            family: &family,
        }
        .label(stated),
    )
}

/// A widget font whose stated family is not the body's is named by the face egui draws it in,
/// the body's, which is where egui draws every font but the monospace one (the connector's
/// never-`Name` invariant, spec §8.1, §5.8 item 7): `button.label(NONE).family` set to "Noto Serif"
/// on kde-breeze, as a reader's own widget font would state it (KDE's `menuFont`, Windows'
/// menu font), hover the Basic "Button".
#[test]
fn a_widget_font_of_another_family_is_named_by_the_face_egui_draws() -> Result<(), String> {
    use native_theme::{ButtonRule, TextPatch, ThemePatch};
    let (mut harness, _) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |_| {
        Some(
            ThemePatch::new()
                .button(ButtonRule::new().label(TextPatch::new().family("Noto Serif".into()))),
        )
    })?;
    let label = other_font_label(&harness, "Noto Serif", false)?;
    let pos = centre_of(&harness, "button (enabled)");
    hover_and_settle(&mut harness, pos);
    let font = info_row_value(&harness, "button.label(NONE)");
    assert!(
        font.starts_with(&format!("{label} ")),
        "the button.label(NONE) row does not name the face egui draws, {label:?}: {font}"
    );
    Ok(())
}

/// Under a dark theme whose `typography.body.family` is not the light one's, the status bar and
/// the Theme tab name the face egui draws, the light theme's: the connector's font plan reads
/// the light theme alone (`native_theme_egui::font_plan_from_system(light)`). No bundled preset or OS reader
/// gives the two schemes other families; the test sets one on the installed 0.8.0 themes.
#[test]
fn a_dark_family_of_its_own_is_named_by_the_face_egui_draws() -> Result<(), String> {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Dark, "kde-breeze");
    let edited = harness.state().atlas.edited(|r| {
        if r.context.scheme == native_theme::Scheme::Dark {
            r.typography.body.family = "Noto Serif".into();
        }
    })?;
    let ctx = harness.ctx.clone();
    harness.state_mut().adopt_pair(&ctx, edited);
    harness.run_steps(4);
    assert_eq!(harness.ctx.theme(), egui::Theme::Dark);
    let label = other_font_label(&harness, "Noto Serif", false)?;
    let body = harness
        .state()
        .atlas
        .resolved(egui::Theme::Dark)
        .map(|r| r.typography.body.clone())
        .ok_or("no 0.8.0 dark theme installed")?;
    assert_eq!(&*body.family, "Noto Serif");
    let values = |harness: &Harness<'_, App>| -> Vec<String> {
        harness
            .query_all(By::new().predicate(|n| n.value().is_some()))
            .filter_map(|n| n.accesskit_node().value())
            .collect()
    };
    let font_item = format!(
        "{label} {}",
        native_theme_showcase_support::status::defined_size(&body)
    );
    let environment = values(&harness)
        .into_iter()
        .find(|v| v.contains(" · ") && v.contains("kde-breeze"))
        .ok_or("no environment line")?;
    assert!(
        environment.split(" · ").any(|item| item == font_item),
        "the status bar does not name the face egui draws as {font_item:?}: {environment}"
    );
    harness.state_mut().inspector_tab = crate::chrome::InspectorTab::Theme;
    harness.run_steps(2);
    let row = format!("font_family\n{label}");
    assert!(
        values(&harness).contains(&row),
        "the Theme tab shows no {row:?}"
    );
    Ok(())
}

/// The dump is the object `docs/showcase-elements.toml` describes: the kind, the preset, the
/// variant, the scale and a rectangle per placed element.
#[test]
fn the_layout_dump_is_the_lists_object() {
    let harness = open_page(Page::Basic, egui::Theme::Dark);
    let app = harness.state();
    let json = crate::app::layout_json(
        app.registry.places(),
        app.preset_key(),
        harness.ctx.theme(),
        harness.ctx.pixels_per_point(),
    );
    assert_eq!(json["kind"], "egui");
    assert_eq!(json["preset"], TEST_PRESET);
    assert_eq!(json["variant"], "dark");
    let window = &json["elements"]["chrome.window"];
    assert_eq!(window["x"], 0.0);
    assert_eq!(window["w"], f64::from(crate::WINDOW_SIZE.x));
    assert_eq!(window["h"], f64::from(crate::WINDOW_SIZE.y));
}

/// M8-44: a layout dump (`--dump-layout`) records the chrome at rest wherever the real pointer
/// is. The window's pointer moved over the tooltip button, in the input `raw_input_hook` is
/// handed, leaves the dump byte for byte the one written with no pointer: Widget Info holds its
/// hint (`chrome.info.hint`) and no hovered widget's rows, and the status bar names no hovered
/// widget (`chrome.status_bar.shown`). The same pointer does change the layout of a window that
/// is not dumped, which is what makes the first half mean something.
#[test]
fn a_layout_dump_is_the_same_under_the_pointer() {
    let args = || cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]);
    let at = {
        let mut harness = open(egui::Theme::Light, args());
        install_under(&mut harness, egui::Theme::Light, "kde-breeze");
        let Some(rect) = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.kind == "tooltip button")
            .map(|r| r.rect)
        else {
            panic!("no tooltip button record");
        };
        rect.center()
    };
    // The pointer is over the window before the dump's layout has had the time to settle, as
    // the desktop's is when the window opens under it: the harness's first passes, which
    // `build_eframe` runs, and the install's take no time (`with_step_dt`), so the steps below
    // set the clock.
    let run = |dump: Option<&std::path::Path>, pointer: bool| {
        let mut args = args();
        args.dump_layout = dump.map(|path| path.display().to_string());
        let mut harness = Harness::builder()
            .with_context_setup(emoji_fallbacks)
            .with_theme(egui::Theme::Light)
            .with_size(crate::WINDOW_SIZE)
            .with_step_dt(0.0)
            .build_eframe(move |cc| {
                App::new(cc, &args).expect("the showcase starts under a bundled preset")
            });
        let built = harness.ctx.input(|i| i.time);
        install_under(&mut harness, egui::Theme::Light, "kde-breeze");
        assert_eq!(
            harness.ctx.input(|i| i.time),
            built,
            "the install's passes took no time"
        );
        for step in 0..16u32 {
            let ctx = harness.ctx.clone();
            let mut input = std::mem::take(harness.input_mut());
            input.time = Some(held_step_time(&ctx));
            if pointer && step == 0 {
                input.events.push(egui::Event::PointerMoved(at));
            }
            eframe::App::raw_input_hook(harness.state_mut(), &ctx, &mut input);
            *harness.input_mut() = input;
            harness.step();
        }
        let app = harness.state();
        crate::app::layout_json(
            app.registry.places(),
            app.preset_key(),
            harness.ctx.theme(),
            harness.ctx.pixels_per_point(),
        )
    };
    let dumps: Vec<String> = [false, true]
        .into_iter()
        .map(|pointer| {
            let path = std::env::temp_dir().join(format!(
                "showcase-egui-dump-{}-{pointer}.json",
                std::process::id()
            ));
            let last = run(Some(&path), pointer);
            let text = std::fs::read_to_string(&path).expect("the layout dump was written");
            std::fs::remove_file(&path).expect("the layout dump is removed");
            // The dump is the layout the run ended in, as the control below measures it (`{:#}`
            // is `serde_json::to_string_pretty`, which the dump is written with): one written
            // before the pointer reached the page would make the equality vacuous.
            assert!(
                text == format!("{last:#}"),
                "pointer {pointer}: the dump is not the layout the run settled \
                 in:\n{text}\n---\n{last:#}"
            );
            text
        })
        .collect();
    assert!(
        dumps[0] == dumps[1],
        "the pointer changed the layout dump:\n{}\n---\n{}",
        dumps[0],
        dumps[1]
    );
    let dump: serde_json::Value = serde_json::from_str(&dumps[0]).expect("the layout dump is JSON");
    let elements = &dump["elements"];
    assert!(
        elements.get("chrome.info.hint").is_some(),
        "the dump holds no Widget Info hint"
    );
    for id in ["chrome.info.title", "chrome.status_bar.shown"] {
        assert!(elements.get(id).is_none(), "the dump at rest holds {id}");
    }
    assert_ne!(
        run(None, false),
        run(None, true),
        "the pointer does not change the layout of a window that is not dumped either, so \
         the dump half of this test proves nothing"
    );
}

/// The macOS system menu's actions are drained and dropped while the window is shielded from the
/// keyboard, so its key equivalents (⌘, ⌘B and ⌘K), which never pass through `raw_input_hook`, run
/// nothing in a captured or dumped window; unshielded they all run, in order. The flags shield
/// as `CliArgs::shields_keyboard` says.
#[test]
fn the_system_menus_actions_are_dropped_while_the_keyboard_is_shielded() {
    use crate::chrome::Action;
    let sent = [
        Action::OpenPreferences,
        Action::ToggleSidePanel,
        Action::OpenCommandPalette,
    ];
    let args = |argv: &[&str]| CliArgs::parse(argv.iter().map(|a| (*a).to_string()));
    for (argv, shielded) in [
        (&[][..], false),
        (&["--capture"][..], true),
        (&["--screenshot", "p"], true),
        (&["--dump-layout", "f"], true),
    ] {
        let shields = args(argv).shields_keyboard();
        assert_eq!(shields, shielded, "{argv:?} shields the keyboard");
        let mut channel = sent.into_iter();
        let run = crate::app::system_menu_actions(channel.by_ref(), shields);
        assert_eq!(
            channel.next(),
            None,
            "{argv:?}: an action is left on the channel"
        );
        let want: &[Action] = if shielded { &[] } else { &sent };
        assert_eq!(run, want, "{argv:?}: the system menu's actions run");
    }
}

/// Keys typed while a capture runs reach the window the desktop gives the focus, and changed
/// what a capture recorded (the Basic page's focused field read "Focusedones?"): under
/// `--capture`, `--screenshot` and `--dump-layout` the window takes no keyboard input
/// (`App::raw_input_hook`, `CliArgs::shields_keyboard`). Text typed into the focused field and
/// the side-panel toggle's shortcut, handed to the hook as eframe hands them, change nothing;
/// the same keys in a run that neither captures nor dumps type into the field and hide the
/// panel, which is what makes the first half mean something. A `--screenshot` run shields the
/// keyboard as a `--capture` one does; it is not opened here, since off macOS and Windows it
/// ends the run when it captures.
#[test]
fn a_captured_or_dumped_window_takes_no_keyboard_input() {
    let dump = std::env::temp_dir().join(format!(
        "showcase-egui-keyboard-{}.json",
        std::process::id()
    ));
    let shot = CliArgs::parse(["--screenshot".to_string(), "p.png".to_string()]);
    assert!(shot.shields_keyboard(), "--screenshot takes keyboard input");
    let runs = [
        ("--capture", true),
        ("--dump-layout", true),
        ("no flag", false),
    ];
    for (flag, shielded) in runs {
        let mut args = cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]);
        match flag {
            "--capture" => args.capture = true,
            "--dump-layout" => args.dump_layout = Some(dump.display().to_string()),
            _ => {}
        }
        assert_eq!(args.shields_keyboard(), shielded, "{flag}");
        let mut harness = open(egui::Theme::Light, args);
        harness.run_steps(SETTLE);
        let before = harness.state().demo_state.basic_focused.clone();
        let ctx = harness.ctx.clone();
        let mut input = std::mem::take(harness.input_mut());
        input.events.push(egui::Event::Text("ones?".to_string()));
        input.events.push(egui::Event::Key {
            key: egui::Key::B,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        });
        eframe::App::raw_input_hook(harness.state_mut(), &ctx, &mut input);
        *harness.input_mut() = input;
        harness.run_steps(SETTLE);
        let app = harness.state();
        let typed = app.demo_state.basic_focused != before;
        assert_eq!(
            typed, !shielded,
            "{flag}: the focused field holds {:?}, from {before:?}",
            app.demo_state.basic_focused
        );
        assert_eq!(
            app.side_panel_visible, shielded,
            "{flag}: the side-panel toggle's shortcut"
        );
    }
    let _ = std::fs::remove_file(&dump);
}

/// A `--dump-layout` run whose layout never settles gives up at the shared crate's
/// `CAPTURE_WAIT` after its first pass, with the dump's flag and path, as the gpui and iced
/// showcases give up theirs (the showcases' one exit rule): not before, still after a
/// `--screenshot` alone is written, and never once the dump is written or where the run asked
/// for none.
#[test]
fn a_dump_that_is_never_written_fails_after_its_bound() {
    use native_theme_showcase_support::CAPTURE_WAIT;
    use native_theme_showcase_support::cli::{Output, Outputs};

    let both =
        CliArgs::parse(["--dump-layout", "f.json", "--screenshot", "p.png"].map(str::to_string));
    let mut outputs = Outputs::new(&both);
    let bound = CAPTURE_WAIT.as_secs_f64();
    let given_up =
        |outputs: &Outputs, waited: f64| crate::app::dump_given_up(outputs, "f.json", waited);
    assert_eq!(given_up(&outputs, bound - 0.5), None, "gave up early");
    let failure = given_up(&outputs, bound);
    assert!(
        failure.as_deref().is_some_and(|f| f.starts_with(&format!(
            "--dump-layout f.json: no layout was written within {} s",
            CAPTURE_WAIT.as_secs()
        ))),
        "{failure:?}"
    );
    let _ = outputs.written(Output::Screenshot);
    assert!(
        given_up(&outputs, bound).is_some(),
        "a written screenshot ended the wait for the dump"
    );
    let _ = outputs.written(Output::Dump);
    assert_eq!(given_up(&outputs, bound), None, "a written dump failed");
    let none = Outputs::new(&CliArgs::default());
    assert_eq!(given_up(&none, bound), None, "a run with no dump failed");
}

/// `--screenshot`'s frame check needs the display's scale factor, which egui may not know:
/// `content_px` refuses then, before the shared crate's `check_frame_capture` is called, and
/// otherwise gives the content in physical pixels at that scale.
#[test]
fn a_capture_without_the_scale_factor_is_refused() {
    let ctx = egui::Context::default();
    let content = |pixels_per_point: Option<f32>| {
        let mut input = egui::RawInput::default();
        let info = input.viewports.entry(egui::ViewportId::ROOT).or_default();
        info.inner_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            crate::WINDOW_SIZE,
        ));
        info.native_pixels_per_point = pixels_per_point;
        // The pass's font atlas upload is nobody's to apply here.
        ctx.run_ui(input, |_| {}).textures_delta.clear();
        crate::app::content_px(&ctx)
    };
    assert_eq!(
        content(None),
        Err("the display's scale factor is unknown".to_string())
    );
    assert_eq!(content(Some(1.25)), Ok(((1600, 900), 1.25)));
}

/// The Basic page's edit-mode switch starts checked and a click switches it: its AccessKit node
/// "Edit" is selected at start and not after a click. Under kde-breeze light, set directly (a
/// preset of another platform is refused on the command line), which states the toolbar's
/// checked fill and the checked text: the fill handed to the button (`pages::basic::edit_look`)
/// is `toolbar_button_checked_background` and is painted over the button while it is on, and the
/// text colour its scope takes, which tints its icon as it loads, is the checked text; off, it
/// is handed no fill and not painted in that one. Under windows-11 light, whose checked text is
/// not the toolbar's own, Edit's label, under an icon theme that gives no icon, is painted in the
/// checked text while on, and Copy's beside it is not.
#[test]
fn the_basic_edit_button_starts_checked_and_switches() -> Result<(), String> {
    use crate::pages::basic::{ToggleOn, edit_look};
    use native_theme::WidgetState;
    use native_theme_egui::state_stroke_color_of;
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    harness.run_steps(SETTLE);
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .cloned()
        .ok_or("kde-breeze's 0.8.0 theme is not installed")?;
    // Each colour from its home in kde-breeze light's preset: `toolbar.button(CHECKED).fill`,
    // [Colors:Button] ForegroundNormal 35,38,41 at 0.125 (platform-facts.md §2.13), and
    // `button.label(CHECKED).color`, ButtonText 35,38,41 in every state (platform-facts.md §2.3).
    let fill = Some(egui::Color32::from_rgba_unmultiplied(
        0x23, 0x26, 0x29, 0x20,
    ));
    let text = Some(egui::Color32::from_rgb(0x23, 0x26, 0x29));
    assert_eq!(
        edit_look(Some(&r)),
        ToggleOn { fill, text },
        "Edit while on: (the fill handed to the button, the text colour)"
    );
    assert_eq!(
        edit_look(None),
        ToggleOn {
            fill: None,
            text: None
        },
        "Edit without an installed 0.8.0 theme: egui's own selected button"
    );
    let selected = |harness: &Harness<'_, App>| {
        harness
            .get_by_role_and_label(Role::Button, "Edit")
            .accesskit_node()
            .toggled()
            == Some(egui::accesskit::Toggled::True)
    };
    // Whether the toolbar's checked fill is painted over the button's rectangle.
    let filled = |harness: &Harness<'_, App>| {
        let edit = harness
            .state()
            .registry
            .places()
            .get("basic.icons.edit")
            .copied();
        assert!(edit.is_some(), "basic.icons.edit is not placed");
        let edit = edit.unwrap_or(egui::Rect::NOTHING);
        harness
            .output()
            .shapes
            .iter()
            .any(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) => {
                    Some(r.fill) == fill && r.brush.is_none() && edit.contains_rect(r.rect)
                }
                _ => false,
            })
    };
    assert!(
        harness.state().demo_state.basic_edit,
        "Edit is not on at start"
    );
    assert!(selected(&harness), "Edit's node is not selected at start");
    assert!(
        filled(&harness),
        "Edit while on is not filled with the toolbar's checked fill"
    );
    // E9: at rest, while on, lined in the pen `toolbar.button(CHECKED)` states: kde-breeze
    // light's #d1d1d2, 1 px; under the pointer in the one `CHECKED | HOVER` states, #3daee9
    let pen_of = |state: WidgetState| {
        let part = r.toolbar.button(state);
        native_theme_egui::stroke_width_of(&part)
            .zip(state_stroke_color_of(&part))
            .map(|(width, colour)| egui::Stroke::new(width, colour))
    };
    let pen = egui::Stroke::new(1.0, egui::Color32::from_rgb(0xd1, 0xd1, 0xd2));
    assert_eq!(pen_of(WidgetState::CHECKED), Some(pen));
    let hover_pen = pen_of(WidgetState::CHECKED.union(WidgetState::HOVER));
    assert!(
        hover_pen.is_some() && hover_pen != Some(pen),
        "kde-breeze states the hovered checked pen apart from the one at rest: {hover_pen:?}"
    );
    let lined_in = |harness: &Harness<'_, App>, pen: egui::Stroke| {
        let edit = harness.state().registry.places()["basic.icons.edit"];
        harness
            .output()
            .shapes
            .iter()
            .any(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) => r.stroke == pen && edit.contains_rect(r.rect),
                _ => false,
            })
    };
    let lined = |harness: &Harness<'_, App>| lined_in(harness, pen);
    assert!(
        lined(&harness),
        "Edit while on, at rest, is not lined in the checked pen"
    );
    let edit_place = harness.state().registry.places()["basic.icons.edit"];
    harness.hover_at(edit_place.center());
    harness.run_steps(3);
    assert!(
        hover_pen.is_some_and(|hover| lined_in(&harness, hover)),
        "Edit while on, hovered, is not lined in the hovered checked pen {hover_pen:?}"
    );

    harness.get_by_role_and_label(Role::Button, "Edit").click();
    harness.run_steps(SETTLE);
    assert!(
        !harness.state().demo_state.basic_edit,
        "a click did not turn Edit off"
    );
    assert!(!selected(&harness), "Edit's node is selected after a click");
    assert!(
        !filled(&harness),
        "Edit while off is filled with the toolbar's checked fill"
    );
    assert!(
        !lined(&harness),
        "Edit while off is lined in the checked pen"
    );
    harness.get_by_role_and_label(Role::Button, "Edit").click();
    harness.run_steps(SETTLE);
    assert!(
        harness.state().demo_state.basic_edit,
        "a second click did not turn Edit on again"
    );

    // Under windows-11 light the checked text (#ffffff) is not the toolbar scope's own text, so
    // the colour Edit's label is painted in tells them apart. A freedesktop theme that does not
    // exist gives no icon on any platform (`find_icon` never falls back to hicolor), so Copy and
    // Edit show their labels.
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "windows-11");
    harness.state_mut().settings.icon = IconSetChoice::Freedesktop("no-such-icon-theme".into());
    harness.run_steps(SETTLE);
    // windows-11 light's `button.label(CHECKED).color`: the accent's foreground, #ffffff (the
    // preset's `accent_foreground`, from 0.7.2's windows-11.toml `button.checked_text_color`).
    let checked = Some(egui::Color32::WHITE);
    assert!(
        harness.state().demo_state.basic_edit,
        "Edit is not on at start"
    );
    let copy = painted_label_colour(&harness, "Copy", "basic.icons.copy");
    let edit = painted_label_colour(&harness, "Edit", "basic.icons.edit");
    assert!(
        copy.is_some() && edit.is_some(),
        "windows-11: Copy's or Edit's label is not painted (an icon in its place?): {copy:?}, {edit:?}"
    );
    assert!(
        checked.is_some() && checked != copy,
        "windows-11's checked text {checked:?} is the toolbar's own text {copy:?}, so this part \
         proves nothing"
    );
    assert_eq!(
        edit, checked,
        "windows-11: Edit while on is not lettered in button.label(CHECKED).color"
    );
    Ok(())
}

/// The Basic page's edit-mode switch while on is lettered in `toolbar.button_label(CHECKED)`
/// where a rule states it, ahead of the push button's checked label: macos-monterey states the
/// toolbar's checked label and not `button.label(CHECKED)`, so egui's own selected text
/// (`visuals.selection.stroke`, white) would letter the switch over its light grey checked fill.
/// Under an icon theme that gives no icon, Edit's label is painted, in light and dark.
#[test]
fn the_basic_edit_button_is_lettered_in_the_toolbars_checked_label() -> Result<(), String> {
    use crate::pages::basic::edit_look;
    // macos-monterey's `toolbar.button_label(CHECKED).color`: the toolbar-bezel button as an on
    // toggle, #424242 light, #ececec dark (os-probe run 45634379188,
    // `controls-toolbar_states_sheet.toml`, `*.normal.toolbar_toggle_on` `label`).
    for (theme, stated) in [
        (
            egui::Theme::Light,
            egui::Color32::from_rgb(0x42, 0x42, 0x42),
        ),
        (egui::Theme::Dark, egui::Color32::from_rgb(0xec, 0xec, 0xec)),
    ] {
        let mut harness = open_page_under(Page::Basic, theme, "macos-monterey");
        harness.state_mut().settings.icon = IconSetChoice::Freedesktop("no-such-icon-theme".into());
        harness.run_steps(SETTLE);
        let r = harness
            .state()
            .atlas
            .resolved(theme)
            .cloned()
            .ok_or("macos-monterey's 0.8.0 theme is not installed")?;
        assert!(
            harness.state().demo_state.basic_edit,
            "Edit is not on at start"
        );
        assert_eq!(
            edit_look(Some(&r)).text,
            Some(stated),
            "macos-monterey {theme:?}: Edit's text colour while on"
        );
        let edit = painted_label_colour(&harness, "Edit", "basic.icons.edit");
        assert_eq!(
            edit,
            Some(stated),
            "macos-monterey {theme:?}: Edit while on is not lettered in \
             toolbar.button_label(CHECKED).color"
        );
    }
    Ok(())
}

/// Whether a rectangle filled in `fill`, with no texture, is painted inside the place `id`.
fn filled_in(harness: &Harness<'_, App>, id: &str, fill: egui::Color32) -> bool {
    let Some(place) = harness.state().registry.places().get(id).copied() else {
        return false;
    };
    harness
        .output()
        .shapes
        .iter()
        .any(|clipped| match &clipped.shape {
            egui::Shape::Rect(r) => {
                r.fill == fill && r.brush.is_none() && place.contains_rect(r.rect)
            }
            _ => false,
        })
}

/// The Basic page's edit-mode switch while on, under the pointer and pressed, takes the fill and
/// the label macos-monterey light states for the checked toolbar button in that state, in the
/// state it is drawn in (`native_theme_egui_widgets::button::Button`, `ButtonKind::Tool`):
/// at rest `toolbar.button(CHECKED)`'s #dfdfdf and label #424242, hovered `(HOVER|CHECKED)`'s
/// #c6c6c6 and #343434, pressed `(PRESSED|CHECKED)`'s #b9b9b9 and #343434, the toolbar-bezel
/// button as an on toggle (os-probe run 45634379188, `controls-toolbar_states_sheet.toml`,
/// `aqua.{normal,hovered,pressed}.toolbar_toggle_on` `fill`, `label`;
/// native-theme/src/presets/macos.rs, `toolbar_checked_off_accent`,
/// `toolbar_checked_label`), not egui's selected fill in every state.
#[test]
fn the_basic_edit_button_takes_the_checked_toolbar_buttons_hovered_and_pressed_looks()
-> Result<(), String> {
    let grey = |v: u8| egui::Color32::from_rgb(v, v, v);
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "macos-monterey");
    harness.state_mut().settings.icon = IconSetChoice::Freedesktop("no-such-icon-theme".into());
    harness.run_steps(SETTLE);
    assert!(
        harness.state().demo_state.basic_edit,
        "Edit is not on at start"
    );
    harness.remove_cursor();
    harness.run_steps(3);
    let id = "basic.icons.edit";
    let look = |harness: &Harness<'_, App>, fill: u8, text: u8, what: &str| {
        assert!(
            filled_in(harness, id, grey(fill)),
            "Edit while on, {what}, is not filled in #{fill:02x}{fill:02x}{fill:02x}"
        );
        assert_eq!(
            painted_label_colour(harness, "Edit", id),
            Some(grey(text)),
            "Edit while on, {what}: its label"
        );
    };
    look(&harness, 0xdf, 0x42, "at rest");
    let at = harness
        .state()
        .registry
        .places()
        .get(id)
        .copied()
        .ok_or("basic.icons.edit is not placed")?
        .center();
    harness.hover_at(at);
    harness.run_steps(3);
    look(&harness, 0xc6, 0x34, "hovered");
    harness.drag_at(at);
    harness.run_steps(3);
    look(&harness, 0xb9, 0x34, "pressed");
    Ok(())
}

/// A toolbar button at rest is filled and rounded as `toolbar.button(NONE)` states, on the
/// Basic page's icon row and in the chrome's toolbar: macos-tahoe light's rest capsule, #ffffff,
/// a pill, egui's largest radius (os-probe run 45634379188, macOS 26, toolbar states sheet,
/// `aqua.normal.toolbar_button` `fill`, `*.normal.toolbar_image` `box`;
/// native-theme/src/presets/macos.rs, `toolbar_button_rest`, `toolbar_button_corners`),
/// not the Ghost's transparent one; kde-breeze, which states no rest fill, keeps the Ghost.
#[test]
fn a_toolbar_button_at_rest_is_the_stated_capsule() -> Result<(), String> {
    let capsule = |harness: &Harness<'_, App>, id: &str| {
        let Some(place) = harness.state().registry.places().get(id).copied() else {
            return false;
        };
        harness
            .output()
            .shapes
            .iter()
            .any(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) => {
                    r.fill == egui::Color32::WHITE
                        && r.corner_radius == egui::CornerRadius::same(u8::MAX)
                        && place.contains_rect(r.rect)
                }
                _ => false,
            })
    };
    let ids = ["basic.icons.copy", "chrome.toolbar.command_palette"];
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "macos-tahoe");
    harness.run_steps(SETTLE);
    harness.remove_cursor();
    harness.run_steps(3);
    for id in ids {
        assert!(
            capsule(&harness, id),
            "macos-tahoe light: {id} at rest is not the white capsule"
        );
        assert!(
            every_record_notes(&harness, id, &[crate::demo::TOOL_REST_NOTE.0]),
            "macos-tahoe light: {id}'s record does not note its rest"
        );
    }
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    harness.run_steps(SETTLE);
    harness.remove_cursor();
    harness.run_steps(3);
    for id in ids {
        assert!(
            !capsule(&harness, id),
            "kde-breeze light: {id} at rest is filled, though the theme states no rest fill"
        );
        assert!(
            every_record_notes(&harness, id, &[crate::demo::GHOST_NOTE.0]),
            "kde-breeze light: {id}'s record does not note it Ghost"
        );
    }
    Ok(())
}

/// A toolbar button's icon is loaded in `toolbar.button_icon(<state>).color` where the theme
/// states it, in the state of its previous response: macos-monterey light's #676767 at rest and
/// #666666 hovered (os-probe run 45634379188, `controls-toolbar_states_sheet.toml`,
/// `aqua.{normal,hovered}.toolbar_image` `ink`; native-theme/src/presets/macos.rs,
/// `toolbar_icon`). Checked, in the colour a rule states for `CHECKED` in the state: macos-monterey
/// light's #4b4b4b at rest, #3b3b3b hovered and pressed, macos-tahoe's #ffffff in each (os-probe
/// run 45663039135, `controls-toolbar_states_sheet.toml`,
/// `aqua.{normal,hovered,pressed}.toolbar_image_on` `icon`; macos.rs, `toolbar_checked_icon`), so
/// macos-tahoe's checked icon is never loaded in its resting #4d4d4d, in any state. kde-breeze
/// states none at rest, and the icon keeps the colour it is loaded in, and under the pointer its
/// one-colour icon lightened, #595d61 in light (kde-more.md K268). So the Basic page's Copy, a
/// bundled Material icon, is painted from another texture under the pointer than at rest. The
/// Copy icon is a bundled Material one, so the test needs that set.
#[cfg(feature = "material-icons")]
#[test]
fn a_toolbar_buttons_icon_takes_the_stated_icon_colour() -> Result<(), String> {
    use crate::demo::tool_icon_color;
    use native_theme::{Preset, Theme, ThemeContext};
    let grey = |v: u8| Some(egui::Color32::from_rgb(v, v, v));
    let monterey = Theme::preset(Preset::MacosMonterey).resolve(&ThemeContext::light());
    let r = Some(&monterey);
    assert_eq!(tool_icon_color(r, (false, false), false), grey(0x67));
    assert_eq!(tool_icon_color(r, (true, false), false), grey(0x66));
    assert_eq!(tool_icon_color(r, (false, false), true), grey(0x4b));
    assert_eq!(tool_icon_color(r, (true, false), true), grey(0x3b));
    assert_eq!(tool_icon_color(r, (false, true), true), grey(0x3b));
    let tahoe = Theme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
    assert_eq!(
        tool_icon_color(Some(&tahoe), (false, false), false),
        grey(0x4d)
    );
    for was in [(false, false), (true, false), (false, true)] {
        assert_eq!(
            tool_icon_color(Some(&tahoe), was, true),
            grey(0xff),
            "{was:?}"
        );
    }
    let breeze = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    assert_eq!(tool_icon_color(Some(&breeze), (false, false), false), None);
    assert_eq!(
        tool_icon_color(Some(&breeze), (true, false), false),
        Some(egui::Color32::from_rgb(0x59, 0x5d, 0x61))
    );
    assert_eq!(tool_icon_color(None, (false, false), false), None);

    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "macos-monterey");
    harness.state_mut().settings.icon = IconSetChoice::Material;
    harness.run_steps(SETTLE);
    harness.remove_cursor();
    harness.run_steps(3);
    let id = "basic.icons.copy";
    let place = harness
        .state()
        .registry
        .places()
        .get(id)
        .copied()
        .ok_or("basic.icons.copy is not placed")?;
    let textures = |harness: &Harness<'_, App>| -> Vec<egui::TextureId> {
        harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) if place.contains_rect(r.rect) => {
                    r.brush.as_ref().map(|b| b.fill_texture_id)
                }
                _ => None,
            })
            .collect()
    };
    let rest = textures(&harness);
    harness.hover_at(place.center());
    harness.run_steps(3);
    let hovered = textures(&harness);
    assert!(
        rest.len() == 1 && hovered.len() == 1,
        "Copy's icon is not painted once: at rest {rest:?}, hovered {hovered:?}"
    );
    assert_ne!(
        rest, hovered,
        "Copy's icon is painted from one texture at rest and hovered, though the theme states \
         another icon colour hovered"
    );
    Ok(())
}

/// A checked toolbar button's icon takes the plain query's answer at `(<state> | CHECKED)`,
/// egui having no treatment of `CHECKED` for a button's image: on every preset with
/// `toolbar.button_icon`'s colour first stated by a rule of no state, a rule for
/// `HOVER | CHECKED` (`PRESSED | CHECKED`) colours the hovered (pressed) checked icon, as
/// `home_patch_toml` (`tools/showcase-support`) states that home, and so does a rule for
/// `HOVER` (`PRESSED`) alone, which that query matches; neither colours it at rest
/// (`demo::tool_icon_color`). So does the open side-panel toggle's icon, by `button`'s icon
/// colour (`chrome::toggle_icon_colour`).
#[test]
fn a_checked_tool_icon_takes_a_rule_for_its_state_with_checked() -> Result<(), String> {
    use crate::demo::tool_icon_color;
    use native_theme::{Preset, Theme, ThemeContext, ThemePatch};
    type Read = fn(&native_theme::ResolvedTheme, (bool, bool)) -> Option<egui::Color32>;
    let magenta = Some(egui::Color32::from_rgb(0xff, 0, 0xff));
    let sites: [(&str, &str, Read); 2] = [
        ("toolbar", "button_icon.color", |r, was| {
            tool_icon_color(Some(r), was, true)
        }),
        ("button", "icon.color", |r, was| {
            crate::chrome::toggle_icon_colour(Some(r), true, was)
        }),
    ];
    let mut misses = Vec::new();
    for (widget, property, read) in sites {
        let base = format!("[[widgets.{widget}.rules]]\nstates = []\n{property} = \"#101010\"\n");
        for (was, flag) in [((true, false), "hover"), ((false, true), "pressed")] {
            for states in [format!("\"{flag}\", \"checked\""), format!("\"{flag}\"")] {
                let patch = format!(
                    "{base}[[widgets.{widget}.rules]]\nstates = [{states}]\n{property} = \"#ff00ff\"\n"
                );
                let patch = ThemePatch::from_toml(&patch).map_err(|e| e.to_string())?;
                for &preset in Preset::ALL {
                    let r = Theme::preset(preset)
                        .with_patch(patch.clone())
                        .resolve(&ThemeContext::light());
                    let got = read(&r, was);
                    let at_rest = read(&r, (false, false));
                    if got != magenta || at_rest == magenta {
                        misses.push(format!(
                            "{widget} {preset:?}, a rule for [{states}]: {got:?}, not \
                             {magenta:?} (at rest {at_rest:?})"
                        ));
                    }
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// A checked-look site keeps its look at rest under the pointer and pressed only where the
/// theme states its value for `CHECKED` by neither of 0.8.0 spec §2's two queries (`from_state`),
/// as the widgets crate's button reads it (`native_theme_egui_widgets::button::Button`, whose
/// own tests hold the same on every preset): the Basic page's toggle and edit switch and the
/// side-panel toggle, all on, under kde-breeze light with each fill and label colour first
/// stated by a rule of no state, which clears the bit of the query at `CHECKED` alone, and then by
/// a rule for `CHECKED | HOVER` (`CHECKED | PRESSED`) alone, are filled, and the toggle and the
/// switch lettered, in that rule's colour under the pointer (pressed), never at rest; a rule for
/// `HOVER` (`PRESSED`) alone in its place leaves them in their look at rest in that state. The
/// icons' colours take the plain query's answer
/// (`a_checked_tool_icon_takes_a_rule_for_its_state_with_checked`).
#[test]
fn a_checked_look_takes_a_rule_for_its_state_with_checked() -> Result<(), String> {
    use native_theme::ThemePatch;
    let magenta = egui::Color32::from_rgb(0xff, 0, 0xff);
    let buttons = [
        ("basic.buttons.toggle_on", Some("On")),
        ("basic.icons.edit", Some("Edit")),
        ("chrome.status_bar.toggle", None),
    ];
    let base = "[[widgets.button.rules]]\nstates = []\nbody.fill = \"#101010\"\n\
                label.color = \"#101010\"\n[[widgets.toolbar.rules]]\nstates = []\n\
                button.fill = \"#101010\"\nbutton_label.color = \"#101010\"\n";
    let mut misses = Vec::new();
    for flag in ["hover", "pressed"] {
        for (states, stated) in [
            (format!("\"checked\", \"{flag}\""), true),
            (format!("\"{flag}\""), false),
        ] {
            let patch = format!(
                "{base}[[widgets.button.rules]]\nstates = [{states}]\nbody.fill = \"#ff00ff\"\n\
                 label.color = \"#ff00ff\"\n[[widgets.toolbar.rules]]\nstates = [{states}]\n\
                 button.fill = \"#ff00ff\"\nbutton_label.color = \"#ff00ff\"\n"
            );
            let patch = ThemePatch::from_toml(&patch).map_err(|e| e.to_string())?;
            let (mut harness, _) =
                open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |_| {
                    Some(patch)
                })?;
            harness.state_mut().settings.icon =
                IconSetChoice::Freedesktop("no-such-icon-theme".into());
            harness.run_steps(SETTLE);
            assert!(
                harness.state().demo_state.basic_edit && harness.state().side_panel_visible,
                "the edit switch and the side panel open on"
            );
            for (id, label) in buttons {
                harness.remove_cursor();
                harness.run_steps(3);
                if filled_in(&harness, id, magenta) {
                    misses.push(format!("[{states}]: {id} is magenta at rest"));
                }
                let at = place_of(&harness, id).center();
                if flag == "hover" {
                    harness.hover_at(at);
                } else {
                    harness.drag_at(at);
                }
                harness.run_steps(3);
                let filled = filled_in(&harness, id, magenta);
                let lettered =
                    label.map(|text| painted_label_colour(&harness, text, id) == Some(magenta));
                if stated && (!filled || lettered == Some(false)) {
                    misses.push(format!(
                        "[{states}]: {id} {flag} is not filled and lettered in magenta"
                    ));
                }
                if !stated && (filled || lettered == Some(true)) {
                    misses.push(format!("[{states}]: {id} {flag} takes the rule's magenta"));
                }
                if flag == "pressed" {
                    harness.drop_at(at + egui::vec2(0.0, 400.0));
                    harness.run_steps(3);
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// The side-panel toggle's notes name a checked fill, label colour or outline unstated at rest
/// but drawn under the pointer or pressed (`chrome::toggle_stated_notes`): on every preset with
/// the value first stated by a rule of no state, a rule for `CHECKED | HOVER` (`CHECKED |
/// PRESSED`) gives a note naming that state's home, `CHECKED|HOVER` (`CHECKED|HOVER|PRESSED`, the
/// state the widgets crate's button asks pressed), and a rule for `HOVER` (`PRESSED`) alone gives
/// none.
#[test]
fn the_side_toggle_notes_a_checked_value_stated_for_its_state_only() -> Result<(), String> {
    use crate::chrome::toggle_stated_notes;
    use native_theme::{Preset, Theme, ThemeContext, ThemePatch};
    let mut misses = Vec::new();
    for (slot, property, base, value, home) in [
        (
            0,
            "body.fill",
            "\"#101010\"",
            "\"#ff00ff\"",
            "button.body(CHECKED|",
        ),
        (
            1,
            "label.color",
            "\"#101010\"",
            "\"#ff00ff\"",
            "button.label(CHECKED|",
        ),
        (
            2,
            "body.stroke",
            "{ width = 1.0, color = \"#101010\" }",
            "{ width = 2.0, color = \"#ff00ff\" }",
            "button.body(CHECKED|",
        ),
    ] {
        let base = format!("[[widgets.button.rules]]\nstates = []\n{property} = {base}\n");
        for (flag, name) in [("hover", "HOVER"), ("pressed", "HOVER|PRESSED")] {
            for (states, stated) in [
                (format!("\"checked\", \"{flag}\""), true),
                (format!("\"{flag}\""), false),
            ] {
                let patch = format!(
                    "{base}[[widgets.button.rules]]\nstates = [{states}]\n{property} = {value}\n"
                );
                let patch = ThemePatch::from_toml(&patch).map_err(|e| e.to_string())?;
                for &preset in Preset::ALL {
                    let r = Theme::preset(preset)
                        .with_patch(patch.clone())
                        .resolve(&ThemeContext::light());
                    let notes = toggle_stated_notes(Some(&r));
                    let note = notes.get(slot).cloned().flatten();
                    let named = note
                        .as_ref()
                        .is_some_and(|(_, text)| text.contains(&format!("{home}{name};")));
                    if note.is_some() != stated || (stated && !named) {
                        misses.push(format!("{property}, {preset:?}, [{states}]: {note:?}"));
                    }
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// The Basic page's Edit switch under macos-tahoe light, a bundled Material icon: checked, its
/// icon is not painted as it is unchecked at rest, tinted in the resting
/// `toolbar.button_icon(NONE).color` #4d4d4d: it takes the colour the rule for `CHECKED`
/// states, #ffffff (os-probe run 45663039135; macos.rs, `toolbar_checked_icon`), the button
/// tinting the icon loaded white (`Button::image_tint_follows_icon_color`). The icon is a
/// bundled Material one, so the test needs that set.
#[cfg(feature = "material-icons")]
#[test]
fn the_checked_edit_icon_is_not_painted_in_the_resting_icon_colour() -> Result<(), String> {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "macos-tahoe");
    harness.state_mut().settings.icon = IconSetChoice::Material;
    harness.run_steps(SETTLE);
    harness.remove_cursor();
    harness.run_steps(3);
    let textures = |harness: &Harness<'_, App>| -> Result<Vec<_>, String> {
        let place = harness
            .state()
            .registry
            .places()
            .get("basic.icons.edit")
            .copied()
            .ok_or("basic.icons.edit is not placed")?;
        Ok(harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) if place.contains_rect(r.rect) => {
                    r.brush.as_ref().map(|b| (b.fill_texture_id, r.fill))
                }
                _ => None,
            })
            .collect())
    };
    assert!(harness.state().demo_state.basic_edit, "Edit starts checked");
    let checked = textures(&harness)?;
    harness.state_mut().demo_state.basic_edit = false;
    harness.run_steps(3);
    let rest = textures(&harness)?;
    assert!(
        checked.len() == 1 && rest.len() == 1,
        "Edit's icon is not painted once: checked {checked:?}, at rest {rest:?}"
    );
    assert_ne!(
        checked, rest,
        "the checked Edit icon is painted in the resting icon colour"
    );
    Ok(())
}

/// The Basic page's Save, a disabled tool button, under macos-tahoe light, a bundled Material
/// icon: its icon loads in `toolbar.button_icon(DISABLED).color`, #bfbfbf (os-probe run
/// 45634379188, `aqua.normal.toolbar_image_disabled` `icon`; native-theme/src/presets/
/// macos.rs, `toolbar_icon_disabled`), not the rest #4d4d4d, and it is framed in
/// `toolbar.button(DISABLED).fill`, #ffffff, macos-tahoe dimming by no opacity
/// (`colors.disabled_opacity` 1, docs/platform-facts.md §2.1.6); the pointer over it leaves that
/// frame, egui drawing a disabled button in its resting entry alone. With the disabled fill and
/// icon colour patched to marks for `DISABLED` alone, it is framed in the fill mark, the fill the
/// connector's Disabled toolbar cell gives the scope, and its icon is painted from the texture
/// Save's icon loaded in the icon mark takes. Each painted texture is the one a load of Save's
/// key in that colour returns in the same context, a cache hit, so an icon loaded in any other
/// colour fails. A colour stated at rest alone (kde-breeze patched) gives no disabled icon colour.
#[cfg(feature = "material-icons")]
#[test]
fn the_disabled_tool_button_takes_the_stated_disabled_look() -> Result<(), String> {
    use native_theme::icons::IconRole;
    use native_theme::{
        Color, IconPatch, IconStated, Paint, PartPatch, Preset, Theme, ThemeContext, ThemePatch,
        ToolbarRule, WidgetState,
    };
    use native_theme_egui::icons::{IconKey, custom_icon_to_image};
    const ID: &str = "basic.icons.save";
    let grey = |v: u8| egui::Color32::from_rgb(v, v, v);
    let tahoe = Theme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
    assert_eq!(
        crate::demo::disabled_tool_icon_color(&tahoe),
        Some(grey(0xbf))
    );
    assert_eq!(
        crate::demo::tool_icon_color(Some(&tahoe), (false, false), false),
        Some(grey(0x4d))
    );
    assert_eq!(tahoe.colors.disabled_opacity, 1.0);
    // A colour stated by a rule that requires no state is stated at rest, not for DISABLED.
    let mut rest_only = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    rest_only.apply_patch(
        &ThemePatch::new().toolbar(
            ToolbarRule::new()
                .button_icon(IconPatch::new().color(Color::from_srgb8(0x9b, 0x57, 0x13, 0xff))),
        ),
    );
    assert!(
        rest_only
            .toolbar
            .button_icon(WidgetState::DISABLED)
            .stated
            .contains(IconStated::COLOR)
    );
    assert_eq!(
        crate::demo::disabled_tool_icon_color(&rest_only),
        None,
        "a colour stated at rest is taken for the disabled icon"
    );
    // A grayscale icon is the grey of the stated colour, at the stated opacity.
    let mut greyed = tahoe.clone();
    let red = IconPatch::new()
        .color(Color::from_srgb8(0xd4, 0x22, 0x35, 0xff))
        .opacity(0.5)
        .rendering_mode(native_theme::IconRenderingMode::Grayscale);
    greyed.apply_patch(
        &ThemePatch::new().toolbar(
            ToolbarRule::new()
                .states(WidgetState::DISABLED)
                .button_icon(red),
        ),
    );
    assert_eq!(
        crate::demo::disabled_tool_icon_color(&greyed),
        Some(grey(98).gamma_multiply(0.5))
    );
    // The frame's fills and the icon's textures painted inside Save's place.
    let painted = |harness: &Harness<'_, App>| {
        let place = place_of(harness, ID);
        let mut fills = Vec::new();
        let mut textures = Vec::new();
        for clipped in &harness.output().shapes {
            if let egui::Shape::Rect(r) = &clipped.shape
                && place.expand(1.0).contains_rect(r.rect)
            {
                match &r.brush {
                    Some(brush) => textures.push(brush.fill_texture_id),
                    None if r.rect.width() + 2.0 >= place.width() => fills.push(r.fill),
                    None => {}
                }
            }
        }
        (fills, textures)
    };
    // The texture of Save's icon loaded in `colour` as the page loads it (`demo::role_image` in
    // `demo::loaded_in`), at the shown theme's toolbar icon size, from the chosen set and theme,
    // as egui paints it: at the pixel size of its square, its aspect not kept
    // (egui-0.37.0 src/widgets/image.rs, Image::paint_at).
    let loaded_in = |harness: &Harness<'_, App>, colour| -> Result<egui::TextureId, String> {
        let app = harness.state();
        let r = app.atlas.shown(&harness.ctx).ok_or("no 0.8.0 theme")?;
        let size = crate::demo::tool_icon_size(Some(r)).ok_or("no toolbar icon size")?;
        let (set, icon_theme) = app.chosen_icons();
        let role = IconRole::ActionSave;
        let mut key = IconKey::role(role, set).size(size).tint(colour);
        if let Some(name) = icon_theme.as_deref() {
            key = key.icon_theme(name);
        }
        let image =
            custom_icon_to_image(&harness.ctx, &role, &key).ok_or("the set has no Save icon")?;
        let side = (harness.ctx.pixels_per_point() * size).round() as u32;
        let hint = egui::SizeHint::Size {
            width: side,
            height: side,
            maintain_aspect_ratio: false,
        };
        let source = image.source(&harness.ctx).clone();
        match source.load(&harness.ctx, egui::TextureOptions::default(), hint) {
            Ok(egui::load::TexturePoll::Ready { texture }) => Ok(texture.id),
            Ok(egui::load::TexturePoll::Pending { .. }) => {
                Err("Save's icon is still loading".to_owned())
            }
            Err(error) => Err(format!("Save's icon is not loaded: {error}")),
        }
    };
    let settle = |harness: &mut Harness<'static, App>| {
        harness.state_mut().settings.icon = IconSetChoice::Material;
        harness.run_steps(SETTLE);
        harness.remove_cursor();
        harness.run_steps(3);
    };
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "macos-tahoe");
    settle(&mut harness);
    let (fills, textures) = painted(&harness);
    assert_eq!(
        fills,
        [grey(0xff)],
        "Save is not framed in toolbar.button(DISABLED).fill"
    );
    assert_eq!(
        textures,
        [loaded_in(&harness, grey(0xbf))?],
        "Save's icon is not loaded in toolbar.button_icon(DISABLED).color"
    );
    let at = place_of(&harness, ID).center();
    harness.hover_at(at);
    harness.run_steps(3);
    assert_eq!(
        painted(&harness).0,
        [grey(0xff)],
        "Save under the pointer leaves its disabled frame"
    );

    let fill = Color::from_srgb8(0x13, 0x57, 0x9b, 0xff);
    let icon = Color::from_srgb8(0x9b, 0x57, 0x13, 0xff);
    let patch = ThemePatch::new().toolbar(
        ToolbarRule::new()
            .states(WidgetState::DISABLED)
            .button(PartPatch::new().fill(Paint::Solid(fill)))
            .button_icon(IconPatch::new().color(icon)),
    );
    let pair = harness.state().atlas.clone().patched(&patch)?;
    let ctx = harness.ctx.clone();
    harness.state_mut().adopt_pair(&ctx, pair);
    harness.run_steps(4);
    settle(&mut harness);
    let (marked_fills, marked_textures) = painted(&harness);
    assert_eq!(
        marked_fills,
        [egui::Color32::from_rgb(0x13, 0x57, 0x9b)],
        "Save is not framed in the patched toolbar.button(DISABLED).fill"
    );
    assert_eq!(
        marked_textures,
        [loaded_in(
            &harness,
            egui::Color32::from_rgb(0x9b, 0x57, 0x13)
        )?],
        "Save's icon is not loaded in the patched toolbar.button_icon(DISABLED).color"
    );
    Ok(())
}

/// The Basic page's Save, a disabled tool button, under kde-breeze, material-3 and windows-11
/// light, a bundled Material icon: each states `toolbar.button_label(DISABLED).color`, so the
/// toolbar's Disabled cell letters it in that
/// label (the lib's `a_disabled_tool_button_is_lettered_in_the_disabled_label`), and its icon,
/// loaded in the scope's text colour, or, where the theme states its greys (kde-breeze, kde-more.md
/// K224), in `toolbar.button_icon(DISABLED).color` and greyed, drawn at half its strength, is painted from the texture Save's icon loaded in that colour takes (a
/// cache hit of the same key in the same context, so an icon loaded in any other colour fails),
/// not the label at rest.
#[cfg(feature = "material-icons")]
#[test]
fn the_disabled_tool_button_takes_the_stated_disabled_label() -> Result<(), String> {
    use native_theme::icons::IconRole;
    use native_theme::{IconStated, TextStated, WidgetState};
    use native_theme_egui::icons::{IconKey, custom_icon_to_gray_image, custom_icon_to_image};
    use native_theme_egui::to_color32;
    const ID: &str = "basic.icons.save";
    for preset in ["kde-breeze", "material-3", "windows-11"] {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        harness.state_mut().settings.icon = IconSetChoice::Material;
        harness.run_steps(SETTLE);
        harness.remove_cursor();
        harness.run_steps(3);
        let r = harness
            .state()
            .atlas
            .shown(&harness.ctx)
            .cloned()
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?;
        let label = r.toolbar.button_label(WidgetState::DISABLED);
        if !label.from_state.contains(TextStated::COLOR) {
            return Err(format!(
                "{preset} states no toolbar.button_label(DISABLED).color"
            ));
        }
        let icon = r.toolbar.button_icon(WidgetState::DISABLED);
        let own = icon.from_state.contains(IconStated::COLOR);
        assert_eq!(own, preset == "kde-breeze", "{preset}'s disabled icon");
        // kde-breeze's are its greys, drawn at half their strength (K224).
        let (want, tint) = if own {
            let tint = egui::Color32::WHITE.gamma_multiply(0.5);
            (to_color32(icon.color), tint)
        } else {
            (to_color32(label.color), egui::Color32::WHITE)
        };
        let rest = to_color32(r.toolbar.button_label(WidgetState::NONE).color);
        if want == rest && !own {
            return Err(format!("{preset}: the disabled label is the label at rest"));
        }
        let size = crate::demo::tool_icon_size(Some(&r)).ok_or("no toolbar icon size")?;
        let (set, icon_theme) = harness.state().chosen_icons();
        let role = IconRole::ActionSave;
        let load = |ctx: &egui::Context, colour, side: u32| -> Result<egui::TextureId, String> {
            let mut key = IconKey::role(role, set).size(size).tint(colour);
            if let Some(name) = icon_theme.as_deref() {
                key = key.icon_theme(name);
            }
            let image = if own && colour == want {
                custom_icon_to_gray_image(ctx, &role, &key)
            } else {
                custom_icon_to_image(ctx, &role, &key)
            };
            let image = image.ok_or("the set has no Save icon")?;
            let hint = egui::SizeHint::Size {
                width: side,
                height: side,
                maintain_aspect_ratio: false,
            };
            let source = image.source(ctx).clone();
            match source.load(ctx, egui::TextureOptions::default(), hint) {
                Ok(egui::load::TexturePoll::Ready { texture }) => Ok(texture.id),
                Ok(egui::load::TexturePoll::Pending { .. }) => {
                    Err("Save's icon is still loading".to_owned())
                }
                Err(error) => Err(format!("Save's icon is not loaded: {error}")),
            }
        };
        // Save in view where the page lays it out below the fold (material-3's): egui paints
        // only what the window shows (`egui-0.37.0/src/widgets/button.rs:369-374`).
        let save_node = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.element.as_deref() == Some(ID))
            .map(|r| r.id.accesskit_id())
            .ok_or_else(|| format!("{preset}: Save is not recorded"))?;
        harness
            .query_all(By::new().predicate(move |n| n.locate().0 == save_node))
            .next()
            .ok_or_else(|| format!("{preset}: Save has no AccessKit node"))?
            .scroll_to_me();
        // The scroll lands on the third pass after the request (as the page scroll tests).
        harness.run_steps(3);
        let place = place_of(&harness, ID);
        let painted: Vec<_> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) if place.expand(1.0).contains_rect(r.rect) => r
                    .brush
                    .as_ref()
                    .map(|b| (b.fill_texture_id, r.rect.size(), r.fill)),
                _ => None,
            })
            .collect();
        // Loaded at the pixel size egui paints it at (egui-0.37.0 src/widgets/image.rs,
        // Image::paint_at), its aspect not kept.
        let side = |extent: f32| (harness.ctx.pixels_per_point() * extent).round() as u32;
        let [(texture, painted_size, drawn_in)] = painted[..] else {
            return Err(format!(
                "{preset}: Save's icon is not painted once: {painted:?}"
            ));
        };
        if own {
            assert_eq!(drawn_in, tint, "{preset}: not at the stated opacity");
        }
        let in_label = load(&harness.ctx, want, side(painted_size.x))?;
        let at_rest = load(&harness.ctx, rest, side(painted_size.x))?;
        assert_eq!(
            texture, in_label,
            "{preset}: Save's icon is not loaded in {want:?} \
             (at rest {at_rest:?}, size {size}, painted {painted_size:?})"
        );
    }
    Ok(())
}

/// The Basic page's Save, a disabled tool button, under kde-breeze light with an OS icon theme
/// whose `document-save` sets its own colour in its stylesheet, as Breeze's does
/// (`current-color-scheme`, #232629), which a load in a tint keeps (`IconKey::tint`), beside a
/// red: the theme states the greys of a disabled icon's colours at half their strength
/// (kde-more.md K224), and Save's painted texture is the one the icon's greys take
/// ([`crate::demo::disabled_tool_gray_image`]; a cache hit of the same bytes in the same
/// context). Under the theme patched to state `toolbar.button_icon(DISABLED).color` and no greys
/// the icon is drawn in that over its own colours ([`crate::demo::disabled_tool_tint`],
/// [`crate::demo::role_image_in`]), as gpui draws it: its bytes hold that colour's hex and no
/// `currentColor`, and it is not the texture of the icon loaded in the colour alone, which keeps
/// the stylesheet's. The theme is a fixture in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn an_os_icon_on_the_disabled_tool_button_takes_the_stated_disabled_look() -> std::io::Result<()> {
    const NAME: &str =
        "tests::an_os_icon_on_the_disabled_tool_button_takes_the_stated_disabled_look";
    const STYLED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style><path class="ColorScheme-Text" fill="currentColor" d="M3 3h16v16H3z"/><path fill="#d42235" d="M6 6h4v4H6z"/></svg>"##;
    if native_theme_test_fixtures::in_child() {
        return disabled_os_icon_in_the_label().map_err(std::io::Error::other);
    }
    native_theme_test_fixtures::run(
        NAME,
        native_theme_test_fixtures::Child::kde("styled"),
        |icons| {
            native_theme_test_fixtures::write_scalable_theme(
                icons,
                "styled",
                &[("document-save", STYLED)],
            )
        },
    )
}

/// The edit-mode switch's OS icon, whose own stylesheet colours it (Breeze's
/// `current-color-scheme`), is loaded white and so takes the switch's tint once: its texture is
/// the icon coloured white (`demo::role_image_in`), not the icon in its stylesheet's colour,
/// which the tint would multiply a second time. The theme is a fixture in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn a_coloured_os_icon_on_the_edit_switch_is_tinted_once() -> std::io::Result<()> {
    const NAME: &str = "tests::a_coloured_os_icon_on_the_edit_switch_is_tinted_once";
    const STYLED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style><path class="ColorScheme-Text" fill="currentColor" d="M3 3h16v16H3z"/></svg>"##;
    if native_theme_test_fixtures::in_child() {
        return edit_os_icon_tinted_once().map_err(std::io::Error::other);
    }
    native_theme_test_fixtures::run(
        NAME,
        native_theme_test_fixtures::Child::kde("styled"),
        |icons| {
            native_theme_test_fixtures::write_scalable_theme(
                icons,
                "styled",
                &[("document-edit", STYLED)],
            )
        },
    )
}

/// The child's part of [`a_coloured_os_icon_on_the_edit_switch_is_tinted_once`].
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn edit_os_icon_tinted_once() -> Result<(), String> {
    use native_theme::icons::{IconRole, IconSet};
    const ID: &str = "basic.icons.edit";
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    harness.state_mut().settings.icon = IconSetChoice::Freedesktop("styled".into());
    harness.run_steps(SETTLE);
    harness.remove_cursor();
    harness.run_steps(3);
    let r = harness
        .state()
        .atlas
        .shown(&harness.ctx)
        .cloned()
        .ok_or("no 0.8.0 theme installed")?;
    let size = crate::demo::tool_icon_size(Some(&r)).ok_or("no toolbar icon size")?;
    let place = place_of(&harness, ID);
    let painted: Vec<_> = harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(r) if place.expand(1.0).contains_rect(r.rect) => {
                r.brush.as_ref().map(|b| b.fill_texture_id)
            }
            _ => None,
        })
        .collect();
    let [texture] = painted[..] else {
        return Err(format!("Edit's icon is not painted once: {painted:?}"));
    };
    // the texture's name is the URI it was loaded from, read before a pass that paints no
    // Edit lets egui's loader free it
    let painted = harness
        .ctx
        .tex_manager()
        .read()
        .meta(texture)
        .map(|meta| meta.name.clone())
        .ok_or("Edit's icon has no texture")?;
    let role = IconRole::ActionEdit;
    let mut white = None;
    let mut out = harness.ctx.run_ui(egui::RawInput::default(), |ui| {
        white = crate::demo::role_image_in(
            ui,
            (role, IconSet::Freedesktop),
            Some("styled"),
            size,
            egui::Color32::WHITE,
        );
    });
    // The font atlas's upload, which no renderer takes here.
    out.textures_delta.clear();
    let white = white.ok_or("the fixture has no Edit icon")?;
    let white = white.source(&harness.ctx).clone();
    let egui::ImageSource::Bytes { uri, bytes } = &white else {
        return Err(format!("the white Edit icon is no SVG: {white:?}"));
    };
    let text = String::from_utf8_lossy(bytes);
    if !text.contains("#ffffff") || text.contains("currentColor") {
        return Err(format!("the Edit icon is not coloured white: {text}"));
    }
    assert_eq!(painted, *uri, "Edit's icon is not loaded white");
    Ok(())
}

/// The child's part of [`an_os_icon_on_the_disabled_tool_button_takes_the_stated_disabled_look`].
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn disabled_os_icon_in_the_label() -> Result<(), String> {
    use native_theme::icons::{IconData, IconRole, IconSet};
    use native_theme::{
        IconPatch, IconRenderingMode, IconStated, TextStated, ThemePatch, ToolbarRule, WidgetState,
    };
    use native_theme_egui::icons::{
        IconKey, custom_icon_to_gray_image, custom_icon_to_image_source, to_image_source,
    };
    use native_theme_egui::to_color32;
    const ID: &str = "basic.icons.save";
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    harness.state_mut().settings.icon = IconSetChoice::Freedesktop("styled".into());
    harness.run_steps(SETTLE);
    harness.remove_cursor();
    harness.run_steps(3);
    let r = harness
        .state()
        .atlas
        .shown(&harness.ctx)
        .cloned()
        .ok_or("no 0.8.0 theme installed")?;
    let label = r.toolbar.button_label(WidgetState::DISABLED);
    if !label.from_state.contains(TextStated::COLOR) {
        return Err("kde-breeze states no toolbar.button_label(DISABLED).color".into());
    }
    let icon = r.toolbar.button_icon(WidgetState::DISABLED);
    if !icon.from_state.contains(IconStated::COLOR) {
        return Err("kde-breeze states no toolbar.button_icon(DISABLED).color".into());
    }
    let (set, icon_theme) = harness.state().chosen_icons();
    assert_eq!(
        (set, icon_theme.as_deref()),
        (IconSet::Freedesktop, Some("styled"))
    );
    let size = crate::demo::tool_icon_size(Some(&r)).ok_or("no toolbar icon size")?;
    let role = IconRole::ActionSave;
    let key = IconKey::role(role, set)
        .size(size)
        .tint(to_color32(icon.color))
        .icon_theme("styled");
    // The one picture painted at Save, the tint it is painted in, and its side in pixels: it is
    // loaded at the pixel size egui paints it at (egui-0.37.0 src/widgets/image.rs,
    // Image::paint_at), its aspect not kept.
    let painted = |harness: &Harness<'_, App>| -> Result<_, String> {
        let place = place_of(harness, ID);
        let painted: Vec<_> = harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) if place.expand(1.0).contains_rect(r.rect) => r
                    .brush
                    .as_ref()
                    .map(|b| (b.fill_texture_id, r.fill, r.rect.width())),
                _ => None,
            })
            .collect();
        let [(texture, tint, width)] = painted[..] else {
            return Err(format!("Save's icon is not painted once: {painted:?}"));
        };
        let side = (harness.ctx.pixels_per_point() * width).round() as u32;
        Ok((texture, tint, side))
    };
    let texture_of = |ctx: &egui::Context, source: egui::ImageSource<'_>, side: u32| {
        let hint = egui::SizeHint::Size {
            width: side,
            height: side,
            maintain_aspect_ratio: false,
        };
        match source.load(ctx, egui::TextureOptions::default(), hint) {
            Ok(egui::load::TexturePoll::Ready { texture }) => Ok(texture.id),
            Ok(egui::load::TexturePoll::Pending { .. }) => {
                Err("Save's icon is still loading".to_owned())
            }
            Err(error) => Err(format!("Save's icon is not loaded: {error}")),
        }
    };
    let (texture, tint, side) = painted(&harness)?;
    let grey = custom_icon_to_gray_image(&harness.ctx, &role, &key).ok_or("no greys")?;
    let grey = grey.source(&harness.ctx).clone();
    assert_eq!(
        (texture, tint),
        (
            texture_of(&harness.ctx, grey, side)?,
            egui::Color32::WHITE.gamma_multiply(0.5)
        ),
        "Save's OS icon is not the greys of its own colours at half their strength"
    );

    // A theme that states the colour and no greys: the icon in that one colour.
    let patch = ThemePatch::new().toolbar(
        ToolbarRule::new()
            .states(WidgetState::DISABLED)
            .button_icon(IconPatch::new().rendering_mode(IconRenderingMode::Monochrome)),
    );
    let pair = harness.state().atlas.clone().patched(&patch)?;
    let ctx = harness.ctx.clone();
    harness.state_mut().adopt_pair(&ctx, pair);
    harness.run_steps(SETTLE);
    let want = to_color32(icon.color).gamma_multiply(icon.opacity);
    assert_ne!(want, to_color32(label.color));
    let shown = harness.state().atlas.shown(&harness.ctx);
    assert_eq!(
        shown.and_then(crate::demo::disabled_tool_tint),
        Some(want),
        "the patched theme's"
    );
    let key = key.tint(want);
    let (texture, _, side) = painted(&harness)?;
    let texture_of = |source| texture_of(&harness.ctx, source, side);
    let in_label = custom_icon_to_image_source(&harness.ctx, &role, &key)
        .ok_or("the fixture has no Save icon")?;
    let egui::ImageSource::Bytes { bytes, .. } = &in_label else {
        return Err(format!("the fixture's Save icon is no SVG: {in_label:?}"));
    };
    let text = String::from_utf8_lossy(bytes);
    if !text.contains("currentColor") {
        return Err(format!(
            "the stylesheet's currentColor is filled in: {text}"
        ));
    }
    let [red, green, blue, alpha] = want.to_srgba_unmultiplied();
    let coloured = native_theme::icons::colorize_monochrome_svg(
        bytes,
        native_theme::Color::from_srgb8(red, green, blue, alpha),
    );
    let hex = format!("#{red:02x}{green:02x}{blue:02x}");
    let coloured_text = String::from_utf8_lossy(&coloured);
    assert!(
        coloured_text.contains(&hex) && !coloured_text.contains("currentColor"),
        "the icon is not coloured in the label: {coloured_text}"
    );
    let coloured = to_image_source(
        &harness.ctx,
        &key,
        &IconData::Svg(std::borrow::Cow::Owned(coloured)),
    )
    .ok_or("the coloured icon has no source")?;
    let kept = texture_of(in_label)?;
    assert_eq!(
        texture,
        texture_of(coloured)?,
        "Save's OS icon is not drawn in toolbar.button_icon(DISABLED).color over its own"
    );
    assert_ne!(
        texture, kept,
        "Save's OS icon is drawn in its own stylesheet colour"
    );
    Ok(())
}

/// The Basic page's icon buttons on the 0.8.0 model, under every bundled preset in light: Copy,
/// Paste and Delete stand their margins (`toolbar.button(NONE).margin`) and the toolbar scope's
/// item gap apart, `toolbar.item_gap` where the theme
/// states it, else `layout.widget_gap`, which the connector's base style carries, and so no
/// gap of the showcase's own is needed (the 0.7.2 `demo::toolbar_gap`). Copy's label, in place
/// of an icon the chosen set lacks, sits each stated side of `button.body(NONE).padding` in from
/// the frame's edge as egui draws that padding ([`egui_button_inset`]): under macos-monterey and
/// macos-tahoe, whose toolbar buttons keep a half-point border at rest, half a point short of it,
/// egui's own whole-point margin, not a padding the showcase reads wrongly. Under kde-breeze,
/// which states `toolbar.button(HOVER)`'s outline, a hovered Copy is lined in it.
#[test]
fn the_basic_icon_buttons_are_the_toolbars_gap_apart_and_outlined_on_hover() -> Result<(), String> {
    use native_theme::{Preset, WidgetState};
    use native_theme_egui::{state_stroke_color_of, stroke_width_of};
    let mut rounded_away = false;
    for preset in Preset::ALL.iter().map(|p| p.as_str()) {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        harness.state_mut().settings.icon = IconSetChoice::Freedesktop("no-such-icon-theme".into());
        harness.run_steps(SETTLE);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .cloned()
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?;
        let gap =
            r.toolbar.item_gap.or(r.layout.widget_gap).ok_or_else(|| {
                format!("{preset} states neither toolbar.item_gap nor widget_gap")
            })?;
        // Copy in view where the page lays it out below the fold (material-3's): egui paints
        // only what the window shows (`egui-0.37.0/src/widgets/button.rs:369-374`).
        let copy_node = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.info.element.as_deref() == Some("basic.icons.copy"))
            .map(|r| r.id.accesskit_id())
            .ok_or_else(|| format!("{preset}: Copy is not recorded"))?;
        harness
            .query_all(By::new().predicate(move |n| n.locate().0 == copy_node))
            .next()
            .ok_or_else(|| format!("{preset}: Copy has no AccessKit node"))?
            .scroll_to_me();
        // The scroll lands on the third pass after the request (as the page scroll tests).
        harness.run_steps(3);
        let places = harness.state().registry.places();
        let [copy, paste, delete] = ["copy", "paste", "delete"].map(|id| {
            places
                .get(&format!("basic.icons.{id}"))
                .copied()
                .unwrap_or(egui::Rect::NOTHING)
        });
        assert!(
            copy.is_positive() && paste.is_positive() && delete.is_positive(),
            "{preset}: an icon button is not placed"
        );
        // and the room of each one's margin between them (kde-more.md K149)
        let part = r.toolbar.button(WidgetState::NONE);
        let margin = |bit: native_theme::PartStated, v: f32| {
            if part.stated.contains(bit) { v } else { 0.0 }
        };
        let between = margin(native_theme::PartStated::MARGIN_RIGHT, part.margin.right)
            + margin(native_theme::PartStated::MARGIN_LEFT, part.margin.left);
        if near(copy.top(), paste.top()) {
            assert!(
                near(paste.left() - copy.right(), gap + between),
                "{preset}: Copy and Paste {} apart, the toolbar's gap is {gap} and the margins \
                 {between}",
                paste.left() - copy.right()
            );
        }
        let pad = scope_style(&harness, native_theme_egui::Role::Toolbar)?
            .spacing
            .button_padding;
        let shapes = &harness.output().shapes;
        let frame = shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(s) if near_rect(s.rect, copy) => Some(s.stroke.width),
                _ => None,
            })
            .ok_or_else(|| {
                format!("{preset}: Copy's frame is not painted on its place {copy:?}")
            })?;
        let label = shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(s) if s.galley.job.text == "Copy" && copy.contains(s.pos) => {
                    Some(s.pos)
                }
                _ => None,
            })
            .ok_or_else(|| format!("{preset}: Copy's label is not painted in its place"))?;
        for (side, padding, inset) in [
            ("left", pad.x, label.x - copy.left()),
            ("top", pad.y, label.y - copy.top()),
        ] {
            let drawn = egui_button_inset(padding, frame);
            rounded_away |= !near(drawn, padding);
            assert!(
                near(inset, drawn),
                "{preset}: Copy's label sits {inset} in from its {side} edge, egui draws a \
                 padding of {padding} inside a {frame} pt frame {drawn} in"
            );
        }
        let hovered = r.toolbar.button(WidgetState::HOVER);
        if preset == "kde-breeze" {
            let pen = stroke_width_of(&hovered)
                .zip(state_stroke_color_of(&hovered))
                .map(|(width, colour)| egui::Stroke::new(width, colour))
                .ok_or("kde-breeze no longer states the toolbar's hover outline")?;
            harness.hover_at(copy.center());
            harness.run_steps(3);
            let lined = harness
                .output()
                .shapes
                .iter()
                .any(|clipped| match &clipped.shape {
                    egui::Shape::Rect(s) => {
                        s.stroke == pen && copy.expand(1.0).contains_rect(s.rect)
                    }
                    _ => false,
                });
            assert!(lined, "kde-breeze: a hovered Copy is not lined in {pen:?}");
        }
    }
    assert!(
        rounded_away,
        "no preset's icon button has a border egui's whole-point margin rounds away from its \
         padding (macos-monterey's half point), so the inset's rule is not shown"
    );
    Ok(())
}

/// The Basic page's tool buttons are one height under every bundled preset, in light and dark:
/// Copy, Paste and Delete (`demo::toolbar_button`), Save, disabled
/// (`demo::disabled_toolbar_button`), and the edit switch off, the widgets crate's tool button
/// (`native_theme_egui_widgets::button::Button`, `ButtonKind::Tool`), each its content and the
/// toolbar scope's own `spacing.button_padding` above and below, never the bar's height. On, the
/// switch is drawn in the toolbar's Selected cell, whose resting line may be another width:
/// egui's whole-point margin of that line ([`egui_button_inset`]) is all it differs by.
#[test]
fn the_basic_tool_buttons_are_one_size() -> Result<(), String> {
    use native_theme::Preset;
    let ids = ["copy", "paste", "delete", "edit", "save"].map(|id| format!("basic.icons.{id}"));
    let line = |harness: &Harness<'static, App>, rect: egui::Rect| {
        harness
            .output()
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(s) if near_rect(s.rect, rect) => Some(s.stroke.width),
                _ => None,
            })
    };
    let mut misses = Vec::new();
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        for preset in Preset::ALL.iter().map(|p| p.as_str()) {
            let mut harness = open_page_under(Page::Basic, theme, preset);
            harness.run_steps(SETTLE);
            let pad = scope_style(&harness, native_theme_egui::Role::Toolbar)?
                .spacing
                .button_padding
                .y;
            for on in [false, true] {
                harness.state_mut().demo_state.basic_edit = on;
                harness.run_steps(4);
                // The row in view where the page lays it out below the fold (material-3's):
                // egui paints only what the window shows; the scroll lands on the third pass.
                let copy_node = harness
                    .state()
                    .registry
                    .records()
                    .iter()
                    .find(|r| r.info.element.as_deref() == Some("basic.icons.copy"))
                    .map(|r| r.id.accesskit_id())
                    .ok_or_else(|| format!("{preset}: Copy is not recorded"))?;
                harness
                    .query_all(By::new().predicate(move |n| n.locate().0 == copy_node))
                    .next()
                    .ok_or_else(|| format!("{preset}: Copy has no AccessKit node"))?
                    .scroll_to_me();
                harness.run_steps(3);
                let places = harness.state().registry.places();
                let rects: Vec<egui::Rect> = ids
                    .iter()
                    .map(|id| places.get(id).copied().unwrap_or(egui::Rect::NOTHING))
                    .collect();
                let [copy, paste, delete, edit, save] = rects[..] else {
                    return Err("five tool buttons".to_owned());
                };
                let mut want = copy.height();
                if on {
                    let (Some(off), Some(lit)) = (line(&harness, copy), line(&harness, edit))
                    else {
                        misses.push(format!(
                            "{preset} {theme:?}: a resting frame is not painted"
                        ));
                        continue;
                    };
                    want += 2.0 * (egui_button_inset(pad, lit) - egui_button_inset(pad, off));
                }
                let level = [paste, delete, save]
                    .iter()
                    .all(|r| r.is_positive() && near(r.height(), copy.height()));
                if !copy.is_positive() || !level || !near(edit.height(), want) {
                    misses.push(format!("{preset} {theme:?}, edit on {on}: {rects:?}"));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// The widget visuals of a `role` scope, `RoleVariant::Normal`, in light, of the atlas
/// installed in `harness`, as `demo::scoped` applies the scope: in a context of their own, so
/// the harness's passes stay as they are.
fn scope_widgets(
    harness: &Harness<'_, App>,
    role: native_theme_egui::Role,
) -> Result<egui::style::Widgets, String> {
    scope_style(harness, role).map(|style| style.visuals.widgets)
}

/// The style of `role`'s scope as `demo::scoped` sets it, in light, under the atlas `harness`
/// installed, in a context of its own (as [`scope_widgets`]).
fn scope_style(
    harness: &Harness<'_, App>,
    role: native_theme_egui::Role,
) -> Result<egui::Style, String> {
    scope_style_in(harness, role, RoleVariant::Normal)
}

/// The style of `role`'s scope in `variant` as `demo::scoped` sets it, in light, under the atlas
/// `harness` installed (as [`scope_style`]).
fn scope_style_in(
    harness: &Harness<'_, App>,
    role: native_theme_egui::Role,
    variant: RoleVariant,
) -> Result<egui::Style, String> {
    let atlas =
        native_theme_egui::ThemeAtlas::from_ctx(&harness.ctx).ok_or("no atlas installed")?;
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    let mut reg = crate::demo::Registry::default();
    let mut style = None;
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        crate::demo::scoped(&mut reg, ui, role, variant, "scope", |ui| {
            style = Some(ui.style().as_ref().clone());
            ui.label("")
        });
    });
    // The font atlas's upload, which no renderer takes here (`epaint/src/textures.rs:337`).
    out.textures_delta.clear();
    style.ok_or_else(|| format!("the {role:?} scope ran no pass"))
}

/// In a disabled `Ui` the Basic page's tab bar and list are drawn as kde-breeze states them for
/// `DISABLED`: the strip, the selected tab's fill, line and label, the other's label; the list's
/// frame, its selected row's highlight and its rows' text.
#[test]
fn a_disabled_strip_and_list_take_the_disabled_parts() -> Result<(), String> {
    use native_theme::{ListVariant, WidgetState as S};
    use native_theme_egui::{fill_of, text_color_of};
    let harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    let atlas = harness.state().atlas.clone();
    let r = atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?;
    let ctx = harness.ctx.clone();
    let mut reg = crate::demo::Registry::default();
    let mut state = crate::pages::DemoState::default();
    let input = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 2400.0),
        )),
        focused: true,
        ..Default::default()
    };
    let mut shapes = Vec::new();
    let chosen = harness.state().chosen_icons();
    for _ in 0..3 {
        std::mem::take(&mut reg);
        let mut out = ctx.run_ui(input(), |ui| {
            ui.disable();
            crate::pages::basic::show(&mut reg, &mut state, &atlas, ui, &chosen);
        });
        out.textures_delta.clear();
        shapes = out.shapes;
    }
    let place = |kind: &str| {
        let found = reg.records().iter().find(|w| w.info.kind == kind);
        found.map(|w| w.rect).ok_or(format!("no {kind}"))
    };
    let filled = |within: egui::Rect| -> Vec<egui::Color32> {
        let mut fills = Vec::new();
        for clipped in &shapes {
            if let egui::Shape::Rect(s) = &clipped.shape
                && within.expand(0.5).contains_rect(s.rect)
            {
                fills.push(s.fill);
            }
        }
        fills
    };
    let lettered = |within: egui::Rect, text: &str| {
        shapes.iter().find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(t) if t.galley.text() == text && within.contains(t.pos) => {
                Some(t.override_text_color.unwrap_or(t.fallback_color))
            }
            _ => None,
        })
    };
    let fill = |part| fill_of(&part, "a part").ok().flatten();
    let off = S::DISABLED;

    let bar = place("TabBar · Basic")?;
    let fills = filled(bar);
    for (what, part) in [
        ("the strip", r.tab.bar(off)),
        ("the selected tab", r.tab.tab(off | S::SELECTED)),
        ("its line", r.tab.indicator(off | S::SELECTED)),
    ] {
        let want = fill(part).ok_or(format!("{what}: no fill stated"))?;
        assert!(fills.contains(&want), "{what}: {want:?} in {fills:?}");
    }
    let selected = text_color_of(&r.tab.label(off | S::SELECTED));
    assert_eq!(lettered(bar, "One"), selected);
    assert_eq!(lettered(bar, "Two"), text_color_of(&r.tab.label(off)));

    let list = place("List")?;
    let q = |state| crate::pages::basic::list_query(ListVariant::Plain, state);
    let fills = filled(list);
    let chosen = fill(r.list.highlight(q(off | S::SELECTED))).ok_or("the highlight")?;
    assert!(fills.contains(&chosen), "{chosen:?} in {fills:?}");
    let ground = fill(r.list.container(q(off))).ok_or("the list's fill")?;
    assert!(fills.contains(&ground), "{ground:?} in {fills:?}");
    for (text, chosen) in [("Item 1", S::NONE), ("Item 2", S::SELECTED)] {
        let want = text_color_of(&r.list.item_label(q(off | chosen)));
        assert_eq!(lettered(list, text), want, "{text}");
    }
    Ok(())
}

/// The chrome toolbar's tool buttons are outlined hovered and pressed in the «toolbar» scope's
/// hovered and pressed button's stroke, which `demo::tool_button` leaves to the scope: where
/// a rule states `toolbar.button(HOVER)` and `toolbar.button(PRESSED)`'s stroke, its width
/// (kde-breeze light patched to twice its stated hover width, which the unpatched
/// `toolbar.button(HOVER)` width is not), and where none does, the scope's own hovered
/// and pressed button's (windows-11 light states neither, and its scope's own button is
/// outlined, 0.8.0 spec §10 rule 0). The Command Palette
/// button, hovered and then pressed, is painted in that pen.
#[test]
fn a_chrome_tool_buttons_outline_is_the_toolbar_scopes() -> Result<(), String> {
    use native_theme::{PartPatch, PartStated, Stroke, ThemePatch, ToolbarRule, WidgetState};
    use native_theme_egui::{state_stroke_color_of, stroke_width_of};
    const ID: &str = "chrome.toolbar.command_palette";
    /// Whether the button, hovered and then pressed, is painted in `hovered` and `pressed`.
    fn lined(
        harness: &mut Harness<'static, App>,
        [hovered, pressed]: [egui::Stroke; 2],
    ) -> [bool; 2] {
        let place = place_of(harness, ID);
        let painted = |harness: &Harness<'static, App>, pen: egui::Stroke| {
            harness
                .output()
                .shapes
                .iter()
                .any(|clipped| match &clipped.shape {
                    egui::Shape::Rect(s) => {
                        s.stroke == pen && place.expand(1.0).contains_rect(s.rect)
                    }
                    _ => false,
                })
        };
        harness.hover_at(place.center());
        harness.run_steps(3);
        let hover = painted(harness, hovered);
        harness.drag_at(place.center());
        harness.run_steps(3);
        let press = painted(harness, pressed);
        [hover, press]
    }
    let mut old = None;
    let (mut harness, r) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |r| {
        old = stroke_width_of(&r.toolbar.button(WidgetState::HOVER));
        let width = 2.0 * old?;
        let pen = PartPatch::new().stroke(Stroke::uniform(width, r.colors.window.border?));
        Some(
            ThemePatch::new()
                .toolbar(
                    ToolbarRule::new()
                        .states(WidgetState::HOVER)
                        .button(pen.clone()),
                )
                .toolbar(ToolbarRule::new().states(WidgetState::PRESSED).button(pen)),
        )
    })?;
    let old = old.ok_or("the unpatched kde-breeze states no toolbar.button(HOVER) width")?;
    let pens = [WidgetState::HOVER, WidgetState::PRESSED].map(|state| {
        let part = r.toolbar.button(state);
        stroke_width_of(&part)
            .zip(state_stroke_color_of(&part))
            .map(|(width, colour)| egui::Stroke::new(width, colour))
    });
    let [Some(hovered), Some(pressed)] = pens else {
        return Err(format!(
            "the patched kde-breeze states no toolbar button pen: {pens:?}"
        ));
    };
    assert!(
        !near(hovered.width, old) && !near(pressed.width, old),
        "the patched width {} is the unpatched toolbar.button(HOVER) width {old}, so the patch \
         proves nothing",
        hovered.width
    );
    assert_eq!(
        lined(&mut harness, [hovered, pressed]),
        [true; 2],
        "patched kde-breeze: [hovered, pressed] Command Palette lined in {hovered:?}, {pressed:?}"
    );

    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "windows-11");
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("windows-11: no 0.8.0 theme installed")?;
    for state in [WidgetState::HOVER, WidgetState::PRESSED] {
        assert!(
            !r.toolbar
                .button(state)
                .from_state
                .contains(PartStated::STROKE),
            "windows-11 now states toolbar.button({state:?})'s stroke"
        );
    }
    let own = scope_widgets(&harness, native_theme_egui::Role::Toolbar)?;
    let (hovered, pressed) = (own.hovered.bg_stroke, own.active.bg_stroke);
    assert!(
        hovered.width > 0.0 && pressed.width > 0.0,
        "windows-11's toolbar scope draws no outline of its own, so this part proves nothing"
    );
    assert_eq!(
        lined(&mut harness, [hovered, pressed]),
        [true; 2],
        "windows-11: [hovered, pressed] Command Palette lined in the scope's own {hovered:?}, \
         {pressed:?}"
    );
    Ok(())
}

/// The flat buttons — the Buttons page's frameless button and the status bar's side-panel
/// toggle, a Ghost button — are outlined hovered and focused in the flat button's stated
/// outlines (`demo::flat`, `native_theme_egui::flat_button`): kde-breeze light patched with a rule for the
/// flat variant that states `HOVER`'s and `FOCUS_VISIBLE`'s stroke, which the push button's
/// `HOVER` and `FOCUS_VISIBLE` strokes are not. Each button, hovered and then focused, is
/// painted in that pen.
#[test]
fn a_flat_buttons_stated_hover_and_focus_outlines_are_drawn() -> Result<(), String> {
    use native_theme::{
        ButtonQuery, ButtonRule, ButtonVariant, PartPatch, Stroke, ThemePatch, WidgetState,
    };
    use native_theme_egui::{state_stroke_color_of, stroke_width_of};
    /// Whether `place`, hovered and then focused by Tab on the button labelled `label`, is
    /// painted in `hovered` and `focused`.
    fn lined(
        harness: &mut Harness<'static, App>,
        place: egui::Rect,
        label: &str,
        [hovered, focused]: [egui::Stroke; 2],
    ) -> Result<[bool; 2], String> {
        let painted = |harness: &Harness<'static, App>, pen: egui::Stroke| {
            harness
                .output()
                .shapes
                .iter()
                .any(|clipped| match &clipped.shape {
                    egui::Shape::Rect(s) => {
                        s.stroke == pen && place.expand(1.0).contains_rect(s.rect)
                    }
                    _ => false,
                })
        };
        harness.hover_at(place.center());
        harness.run_steps(3);
        let hover = painted(harness, hovered);
        // a focus that followed a key, which the widgets crate's button draws as
        // `FOCUS_VISIBLE` (spec E4)
        harness.remove_cursor();
        tab_to_label(harness, label)?;
        let focus = painted(harness, focused);
        Ok([hover, focus])
    }
    let magenta = native_theme::Color::new(1.0, 0.0, 1.0, 1.0);
    let green = native_theme::Color::new(0.0, 1.0, 0.0, 1.0);
    let (mut harness, r) = open_patched(Page::Buttons, egui::Theme::Light, "kde-breeze", |_| {
        let flat = |state: WidgetState, width: f32, colour| {
            ButtonRule::new()
                .variant(ButtonVariant::Flat)
                .states(state)
                .body(PartPatch::new().stroke(Stroke::uniform(width, colour)))
        };
        Some(
            ThemePatch::new()
                .button(flat(WidgetState::HOVER, 3.0, magenta))
                .button(flat(WidgetState::FOCUS_VISIBLE, 4.0, green)),
        )
    })?;
    let pen = |part: &native_theme::PartStyle| {
        stroke_width_of(part)
            .zip(state_stroke_color_of(part))
            .map(|(width, colour)| egui::Stroke::new(width, colour))
    };
    let at = |state: WidgetState| ButtonQuery::flat().with_state(state);
    let pens = [WidgetState::HOVER, WidgetState::FOCUS_VISIBLE]
        .map(|state| pen(&r.button.body(at(state))));
    let [Some(hovered), Some(focused)] = pens else {
        return Err(format!(
            "the patched kde-breeze states no flat button pen: {pens:?}"
        ));
    };
    for state in [WidgetState::HOVER, WidgetState::FOCUS_VISIBLE] {
        let push = pen(&r.button.body(state));
        assert!(
            push != Some(hovered) && push != Some(focused),
            "the push button's {state:?} pen {push:?} is the flat one, so the patch proves nothing"
        );
    }
    let frameless = harness
        .state()
        .registry
        .records()
        .iter()
        .find(|record| record.info.kind == "button (frameless)")
        .map(|record| record.rect)
        .ok_or("no record of the frameless button")?;
    assert_eq!(
        lined(&mut harness, frameless, "Frameless", [hovered, focused])?,
        [true; 2],
        "[hovered, focused] frameless button lined in {hovered:?}, {focused:?}"
    );
    let toggle = place_of(&harness, "chrome.status_bar.toggle");
    assert_eq!(
        lined(
            &mut harness,
            toggle,
            "Toggle Side Panel",
            [hovered, focused]
        )?,
        [true; 2],
        "[hovered, focused] side-panel toggle lined in {hovered:?}, {focused:?}"
    );
    Ok(())
}

/// How far egui 0.37.0 puts a framed button's content in from the frame's edge, for a
/// `Spacing::button_padding` side of `padding` and a resting border `stroke` wide: the frame's
/// inner margin is whole points (`Margin`'s sides are `i8`, `From<Vec2>` rounds,
/// `epaint-0.37.0/src/margin.rs:108-120`), the padding rounded, less the border's width rounded
/// (`Frame::apply_stroke_and_expansion_without_layout_shift`,
/// `egui-0.37.0/src/containers/frame.rs:313-323`, called by the button's style,
/// `src/theme/default_style.rs:54-72`; Rust rounds half away from zero), and the border's own
/// width outside it (`Frame::total_margin`, `frame.rs:362-366`): a half-point border so takes a
/// whole point from the padding and gives half of it back.
fn egui_button_inset(padding: f32, stroke: f32) -> f32 {
    padding.round() + (-stroke).round() + stroke
}

/// The colour the label `text` is painted in inside the place `id` (the first such galley's first
/// section: the shape's override, else the section's colour, its placeholder the shape's fallback).
fn painted_label_colour(harness: &Harness<'_, App>, text: &str, id: &str) -> Option<egui::Color32> {
    let place = harness.state().registry.places().get(id).copied()?;
    harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape)
                if shape.galley.job.text == text && place.contains(shape.pos) =>
            {
                let section = shape.galley.job.sections.first()?.format.color;
                Some(shape.override_text_color.unwrap_or(
                    if section == egui::Color32::PLACEHOLDER {
                        shape.fallback_color
                    } else {
                        section
                    },
                ))
            }
            _ => None,
        })
}

// --- The chrome's icons from a fixture icon theme --------------------------------------------

/// M7-15: the side-panel toggle's freedesktop icon loads from the icon theme the chrome chose
/// under whichever name that theme has, on any desktop: Adwaita's `sidebar-show-symbolic`
/// (`gtk-names`) and Breeze's `sidebar-expand-left` (`breeze-names`), on Sway and on GNOME. The
/// themes are fixtures in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_panel_icon_loads_from_a_theme_of_either_convention() -> std::io::Result<()> {
    const NAME: &str = "tests::the_panel_icon_loads_from_a_theme_of_either_convention";
    if native_theme_test_fixtures::in_child() {
        let ctx = egui::Context::default();
        let mut loaded = Vec::new();
        let mut cache = crate::demo::IconCache::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            for theme in ["gtk-names", "breeze-names"] {
                let image = crate::demo::named_image(
                    &mut cache,
                    ui,
                    crate::demo::ChromeIcon::PanelLeft,
                    native_theme::icons::IconSet::Freedesktop,
                    Some(theme),
                    16.0,
                );
                loaded.push((theme, image.is_some()));
            }
        });
        // The font atlas's upload, which no renderer takes here (`epaint/src/textures.rs:337`).
        out.textures_delta.clear();
        assert_eq!(
            loaded,
            [("gtk-names", true), ("breeze-names", true)],
            "on {:?}",
            std::env::var("XDG_CURRENT_DESKTOP")
        );
        // Its alt text names the icon, whichever name each theme holds it under.
        let mut cache = crate::demo::IconCache::default();
        let harness = Harness::builder()
            .with_context_setup(emoji_fallbacks)
            .build_ui(|ui| {
                for theme in ["gtk-names", "breeze-names"] {
                    if let Some(image) = crate::demo::named_image(
                        &mut cache,
                        ui,
                        crate::demo::ChromeIcon::PanelLeft,
                        native_theme::icons::IconSet::Freedesktop,
                        Some(theme),
                        16.0,
                    ) {
                        ui.add(image);
                    }
                }
            });
        assert_eq!(harness.get_all_by_label("panel-left").count(), 2);
        return Ok(());
    }
    const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
    for desktop in ["sway", "GNOME"] {
        let child = native_theme_test_fixtures::Child {
            desktop,
            icon_theme: None,
        };
        native_theme_test_fixtures::run(NAME, child, |icons| {
            native_theme_test_fixtures::write_scalable_theme(
                icons,
                "gtk-names",
                &[("sidebar-show-symbolic", SVG)],
            )?;
            native_theme_test_fixtures::write_scalable_theme(
                icons,
                "breeze-names",
                &[("sidebar-expand-left", SVG)],
            )
        })?;
    }
    Ok(())
}

/// The loads and frame builds of the showcase's icon cache from the `from`th on.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn icon_loads_since(harness: &Harness<'_, App>, from: usize) -> Vec<crate::demo::IconLoad> {
    harness
        .state()
        .icon_cache
        .loads
        .get(from..)
        .unwrap_or_default()
        .to_vec()
}

/// How many times each load or build of `loads` was made.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn icon_load_counts(
    loads: &[crate::demo::IconLoad],
) -> std::collections::HashMap<crate::demo::IconLoad, usize> {
    let mut counts = std::collections::HashMap::new();
    for load in loads {
        *counts.entry(load.clone()).or_insert(0) += 1;
    }
    counts
}

/// M9-104: the Icons page loads the chosen icon theme's loading indicator once, not in every
/// pass, and builds each frame's image once per frame and scheme. The passes of opening and
/// eight steps under a fixture freedesktop theme whose indicator is a three-frame sprite sheet
/// load it once (before the cache, once a pass: 14) and build no frame twice; an install and
/// eight steps load it once more, since the install forgets what the cache keeps; a mode switch
/// and eight steps load it once in the new scheme's colours and build only that scheme's frames.
/// The theme is a fixture in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_icons_page_loads_its_indicator_once() -> std::io::Result<()> {
    use crate::demo::IconLoad;
    const NAME: &str = "tests::the_icons_page_loads_its_indicator_once";
    if native_theme_test_fixtures::in_child() {
        let mut harness = open(
            egui::Theme::Light,
            cli(&[
                ("--theme", TEST_PRESET),
                ("--variant", "light"),
                ("--tab", "icons"),
                ("--icon-set", "indicator"),
            ]),
        );
        let ctx = harness.ctx.clone();
        let mut from = 0;
        for (phase, scheme) in [
            ("opening and eight steps", egui::Theme::Light),
            ("an install", egui::Theme::Light),
            ("a mode switch", egui::Theme::Dark),
        ] {
            match phase {
                "an install" => harness.state_mut().install(&ctx),
                "a mode switch" => harness.state_mut().set_mode(ModeChoice::Dark, &ctx),
                _ => {}
            }
            harness.run_steps(8);
            let loads = icon_loads_since(&harness, from);
            from += loads.len();
            let indicators = loads
                .iter()
                .filter(|load| matches!(load, IconLoad::Indicator(..)))
                .collect::<Vec<_>>();
            assert_eq!(indicators.len(), 1, "{phase}: {indicators:?}");
            let frames = loads
                .iter()
                .filter(|load| matches!(load, IconLoad::Frame(..)))
                .cloned()
                .collect::<Vec<_>>();
            assert!(!frames.is_empty(), "{phase}: no frame was built");
            let counts = icon_load_counts(&frames);
            assert!(counts.values().all(|n| *n == 1), "{phase}: {counts:?}");
            assert!(
                frames
                    .iter()
                    .all(|frame| matches!(frame, IconLoad::Frame(_, s, _) if *s == scheme)),
                "{phase}: {frames:?}"
            );
        }
        return Ok(());
    }
    // Three 16 × 16 frames, one above the other (native-theme `parse_sprite_sheet`).
    const SHEET: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 48"><path fill="currentColor" d="M2 2h12v12H2zM2 18h12v12H2zM2 34h12v12H2z"/></svg>"#;
    let child = native_theme_test_fixtures::Child {
        desktop: "sway",
        icon_theme: None,
    };
    native_theme_test_fixtures::run(NAME, child, |icons| {
        native_theme_test_fixtures::write_indicator_theme(icons, "indicator", SHEET)
    })
}

/// docs/todo.md's `named_image` item (M9c): the chrome's named freedesktop icons — the
/// toolbar's Command Palette and Reload System Theme, the status bar's side-panel toggle — are
/// read from the icon theme once per key, not in every pass. The passes of opening and eight
/// steps load each key once (before the cache, once a pass: 14); an install and eight steps load
/// each once more, since the install forgets what the cache keeps; a mode switch and eight steps
/// load only the new text colour's keys, once each. The theme is a fixture in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_chromes_named_icons_load_once_per_key() -> std::io::Result<()> {
    use crate::demo::IconLoad;
    const NAME: &str = "tests::the_chromes_named_icons_load_once_per_key";
    if native_theme_test_fixtures::in_child() {
        let mut harness = open(
            egui::Theme::Light,
            cli(&[
                ("--theme", TEST_PRESET),
                ("--variant", "light"),
                ("--icon-set", "named"),
            ]),
        );
        let ctx = harness.ctx.clone();
        let mut from = 0;
        let mut first = Vec::new();
        for phase in ["opening and eight steps", "an install", "a mode switch"] {
            match phase {
                "an install" => harness.state_mut().install(&ctx),
                "a mode switch" => harness.state_mut().set_mode(ModeChoice::Dark, &ctx),
                _ => {}
            }
            harness.run_steps(8);
            let loads = icon_loads_since(&harness, from);
            from += loads.len();
            let named = loads
                .iter()
                .filter(|load| matches!(load, IconLoad::Named(..)))
                .cloned()
                .collect::<Vec<_>>();
            let counts = icon_load_counts(&named);
            assert_eq!(counts.len(), 3, "{phase}: {counts:?}");
            assert!(counts.values().all(|n| *n == 1), "{phase}: {counts:?}");
            match phase {
                "opening and eight steps" => first = named,
                "an install" => assert_eq!(icon_load_counts(&first), counts, "{phase}"),
                _ => assert!(
                    named.iter().all(|load| !first.contains(load)),
                    "{phase}: {named:?} against {first:?}"
                ),
            }
        }
        return Ok(());
    }
    const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
    let child = native_theme_test_fixtures::Child {
        desktop: "sway",
        icon_theme: None,
    };
    native_theme_test_fixtures::run(NAME, child, |icons| {
        native_theme_test_fixtures::write_scalable_theme(
            icons,
            "named",
            &[
                ("utilities-terminal", SVG),
                ("object-rotate-right", SVG),
                ("sidebar-show", SVG),
            ],
        )
    })
}

/// The freedesktop icons the showcase loads itself, the chrome's named ones and the Icons page's
/// loading indicator, take the colours of the theme drawn, as the connector's own do, in an icon
/// theme that follows the colour scheme: in each scheme the window's text in place of the
/// sheet's, in colours no icon theme ships, and from one cache, with one tint, so the colours key
/// what it keeps. The same icons of a theme that does not follow the scheme keep their own. The
/// themes are fixtures in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_showcases_own_icons_take_the_schemes_colours() -> std::io::Result<()> {
    const NAME: &str = "tests::the_showcases_own_icons_take_the_schemes_colours";
    if native_theme_test_fixtures::in_child() {
        return own_icons_in_the_schemes_colours().map_err(std::io::Error::other);
    }
    const STYLED: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22"><style id="current-color-scheme">.ColorScheme-Text { color:#232629; }</style><path class="ColorScheme-Text" fill="currentColor" d="M3 3h16v16H3z"/></svg>"#;
    native_theme_test_fixtures::run(
        NAME,
        native_theme_test_fixtures::Child::kde("schemed"),
        |icons| {
            for (theme, turning) in [("schemed", "schemed-busy"), ("plain", "plain-busy")] {
                let files = [("sidebar-show", STYLED)];
                native_theme_test_fixtures::write_scalable_theme(icons, theme, &files)?;
                native_theme_test_fixtures::write_indicator_theme(icons, turning, STYLED)?;
            }
            native_theme_test_fixtures::follow_color_scheme(icons, "schemed")?;
            native_theme_test_fixtures::follow_color_scheme(icons, "schemed-busy")
        },
    )
}

/// The child's part of [`the_showcases_own_icons_take_the_schemes_colours`].
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn own_icons_in_the_schemes_colours() -> Result<(), String> {
    use native_theme::icons::IconSet;
    use native_theme::{Preset, Theme, ThemeContext, ThemePatch};
    let resolved = |context: ThemeContext, text: &str| {
        let patch = format!("[colors.window]\nforeground = \"{text}\"\n");
        let patch = ThemePatch::from_toml(&patch).map_err(|e| e.to_string())?;
        Ok::<_, String>(
            Theme::preset(Preset::KdeBreeze)
                .with_patch(patch)
                .resolve(&context),
        )
    };
    let schemes = [
        (egui::Theme::Light, "#13579b"),
        (egui::Theme::Dark, "#e8c9a1"),
    ];
    let light = resolved(ThemeContext::light(), "#13579b")?;
    let dark = resolved(ThemeContext::dark(), "#e8c9a1")?;
    let atlas = native_theme_egui::ThemeAtlas::builder(&light, &light, &dark, &dark)
        .build()
        .map_err(|e| format!("{e:?}"))?;
    let ctx = egui::Context::default();
    atlas.install(&ctx);
    let svg = |image: Option<egui::Image<'static>>| {
        let image = image.ok_or("no image")?;
        match image.source(&ctx) {
            egui::ImageSource::Bytes { bytes, .. } => {
                Ok(String::from_utf8_lossy(&bytes).into_owned())
            }
            other => Err(format!("no SVG: {other:?}")),
        }
    };
    let mut cache = crate::demo::IconCache::default();
    for (scheme, text) in schemes {
        ctx.set_theme(scheme);
        for (theme, turning, want) in [
            ("schemed", "schemed-busy", text),
            ("plain", "plain-busy", "#232629"),
        ] {
            let what = format!("{scheme:?} {theme}");
            let mut drawn = Vec::new();
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.visuals_mut().override_text_color = Some(egui::Color32::RED);
                let set = IconSet::Freedesktop;
                let icon = crate::demo::ChromeIcon::PanelLeft;
                let named = crate::demo::named_image(&mut cache, ui, icon, set, Some(theme), 16.0);
                let key =
                    native_theme_egui::icons::IconKey::name("indicator", set).icon_theme(turning);
                let frame = cache
                    .indicator(ui.ctx(), &key, (set, Some(turning)), true)
                    .and_then(|(_, frame)| frame);
                drawn = vec![("named", named), ("indicator", frame)];
            });
            // The font atlas's upload, which no renderer takes here.
            out.textures_delta.clear();
            assert_eq!(drawn.len(), 2, "{what}");
            for (part, image) in drawn {
                let svg = svg(image).map_err(|e| format!("{what} {part}: {e}"))?;
                assert!(svg.contains(want), "{what} {part}: no {want} in {svg}");
            }
        }
    }
    Ok(())
}

/// A named freedesktop icon drawn at two sizes that `IconKey::size` rounds to one key, 16 and
/// 16.4 points, is fitted to each: the cache keeps the image as loaded and each draw fits its
/// clone, as the indicator's frames are. A source of one point square makes `calc_size` the
/// fitted size itself (`egui/src/widgets/image.rs`, `ImageFit::Exact`). The theme is a fixture
/// in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn a_named_icon_takes_each_size_it_is_drawn_at() -> std::io::Result<()> {
    const NAME: &str = "tests::a_named_icon_takes_each_size_it_is_drawn_at";
    if native_theme_test_fixtures::in_child() {
        let ctx = egui::Context::default();
        let mut cache = crate::demo::IconCache::default();
        let mut drawn = Vec::new();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            for size in [16.0, 16.4] {
                let image = crate::demo::named_image(
                    &mut cache,
                    ui,
                    crate::demo::ChromeIcon::PanelLeft,
                    native_theme::icons::IconSet::Freedesktop,
                    Some("named"),
                    size,
                );
                let fitted = image.map(|image| {
                    image.calc_size(egui::Vec2::INFINITY, Some(egui::Vec2::splat(1.0)))
                });
                drawn.push((size, fitted));
            }
        });
        // The font atlas's upload, which no renderer takes here (`epaint/src/textures.rs:337`).
        out.textures_delta.clear();
        for (size, fitted) in drawn {
            assert_eq!(fitted, Some(egui::Vec2::splat(size)), "drawn at {size}");
        }
        return Ok(());
    }
    const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
    let child = native_theme_test_fixtures::Child {
        desktop: "sway",
        icon_theme: None,
    };
    native_theme_test_fixtures::run(NAME, child, |icons| {
        native_theme_test_fixtures::write_scalable_theme(icons, "named", &[("sidebar-show", SVG)])
    })
}

/// `App::icons_chosen`: the cache is forgotten where the icon choice changes, and only there.
/// Under kde-breeze with fixture `breeze` and `breeze-dark` themes, the choice follows the
/// scheme, so a mode switch changes it: Light, Dark and Light again load the `breeze` indicator
/// twice (once, were the switch to keep the cache). A pick in the side panel's Icon theme
/// drop-down changes it too: Material, then `breeze`, whose indicator the cache would still
/// hold, loads it a third time. The themes are fixtures in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_icon_cache_is_forgotten_where_the_icon_choice_changes() -> std::io::Result<()> {
    use crate::demo::IconLoad;
    use native_theme::icons::IconSet;
    const NAME: &str = "tests::the_icon_cache_is_forgotten_where_the_icon_choice_changes";
    if native_theme_test_fixtures::in_child() {
        let mut harness = open(
            egui::Theme::Light,
            cli(&[
                ("--theme", "kde-breeze"),
                ("--variant", "light"),
                ("--tab", "icons"),
            ]),
        );
        assert_eq!(
            Ok(harness.state().atlas.name()),
            preset_name("kde-breeze").as_deref(),
            "the child runs under kde-breeze"
        );
        let ctx = harness.ctx.clone();
        let loaded = |harness: &Harness<'_, App>, theme: &str| {
            let load = IconLoad::Indicator(IconSet::Freedesktop, Some(theme.to_string()));
            icon_loads_since(harness, 0)
                .iter()
                .filter(|l| **l == load)
                .count()
        };
        harness.run_steps(SETTLE);
        assert_eq!(
            harness.state().settings.icon,
            IconSetChoice::Default("breeze".to_string()),
            "the choice follows kde-breeze's light icon theme"
        );
        assert_eq!(loaded(&harness, "breeze"), 1, "opening");
        harness.state_mut().set_mode(ModeChoice::Dark, &ctx);
        harness.run_steps(SETTLE);
        assert_eq!(loaded(&harness, "breeze-dark"), 1, "the switch to Dark");
        harness.state_mut().set_mode(ModeChoice::Light, &ctx);
        harness.run_steps(SETTLE);
        assert_eq!(loaded(&harness, "breeze"), 2, "the switch back to Light");

        for row in ["Material (bundled)", "breeze"] {
            harness
                .get_by_role_and_label(Role::ComboBox, "Icon theme")
                .click();
            harness.run_steps(SETTLE);
            harness.get_by_label(row).scroll_to_me();
            harness.run_steps(SETTLE);
            harness.get_by_label(row).click();
            harness.run_steps(SETTLE);
        }
        assert_eq!(
            harness.state().settings.icon,
            IconSetChoice::Freedesktop("breeze".to_string())
        );
        assert_eq!(
            loaded(&harness, "breeze"),
            3,
            "the picks of Material and breeze"
        );
        return Ok(());
    }
    const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
    // On KDE, which kde-breeze is offered on (`native-theme/src/presets.rs`, `linux-kde`).
    let child = native_theme_test_fixtures::Child {
        desktop: "KDE",
        icon_theme: None,
    };
    native_theme_test_fixtures::run(NAME, child, |icons| {
        native_theme_test_fixtures::write_indicator_theme(icons, "breeze", SVG)?;
        native_theme_test_fixtures::write_indicator_theme(icons, "breeze-dark", SVG)
    })
}

/// The Theme row offers `default`, then this platform's presets the 0.8.0 model has a `Preset`
/// of, and no community preset of the 0.7.2 model, whose colours are palettes in the 0.8.0 one:
/// every preset row is one of `Preset::ALL`, the list the gpui showcase's parity lists are
/// asserted against too.
#[test]
fn the_theme_row_offers_the_08_models_presets_of_this_platform() {
    use native_theme::Preset;
    let harness = open_default();
    let rows = harness.state().theme_rows();
    assert!(
        matches!(rows.first(), Some((ThemeChoice::Default, _))),
        "the first row is default: {rows:?}"
    );
    let offered: BTreeSet<&str> = rows
        .iter()
        .filter_map(|(choice, _)| match choice {
            ThemeChoice::Preset(key) => Some(key.as_str()),
            ThemeChoice::Default => None,
        })
        .collect();
    let here: BTreeSet<&str> = native_theme::Preset::list_for_platform()
        .into_iter()
        .map(|preset| preset.as_str())
        .collect();
    assert_eq!(offered, here);
    assert!(offered.contains(TEST_PRESET));
    for key in &offered {
        assert!(
            Preset::ALL.iter().any(|preset| preset.as_str() == *key),
            "{key} is no preset of the 0.8.0 model"
        );
    }
}

/// `--palette` lays a bundled palette over the preset in the 0.8.0 model alone: both scheme
/// slots' installed 0.8.0 theme take the palette's name, its scheme and its window colour, read
/// from `Palette::from_name`, not a literal, which the unpatched 0.8.0 preset resolved alone in
/// the same context does not have; the status bar names both, as the gpui showcase's does. The Palette row's
/// `none` brings back the preset's own colours in each scheme.
#[test]
fn a_palette_is_laid_over_the_preset_in_the_08_model_only() -> Result<(), String> {
    let dracula = native_theme::Palette::from_name("dracula").ok_or("dracula is bundled")?;
    assert_eq!(
        dracula.scheme,
        native_theme::Scheme::Dark,
        "dracula is not dark, so locking the light slot to it proves nothing"
    );
    let mut harness = open(
        egui::Theme::Light,
        cli(&[("--theme", TEST_PRESET), ("--palette", "dracula")]),
    );
    harness.run_steps(SETTLE);
    {
        let app = harness.state();
        assert_eq!(app.settings.palette, Some("dracula"));
        assert_eq!(app.theme_error, None);
        let preset = native_theme::Theme::preset(
            native_theme::Preset::from_name(TEST_PRESET).ok_or("no 0.8.0 preset")?,
        );
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let next = app
                .atlas
                .resolved(theme)
                .ok_or("no 0.8.0 theme installed")?;
            assert_eq!(next.name, dracula.name, "{theme:?}");
            assert!(next.is_dark(), "{theme:?}: dracula did not lock the scheme");
            assert_eq!(
                next.colors.window.background,
                Some(dracula.window_bg),
                "{theme:?}: the window background is not dracula's"
            );
            let alone = preset.resolve(&next.context);
            assert!(
                alone.is_dark(),
                "{theme:?}: the context is not the palette's scheme"
            );
            assert_ne!(
                alone.colors.window.background, next.colors.window.background,
                "{theme:?}: the preset alone has the palette's window background"
            );
        }
        let status = crate::chrome::environment(app, &harness.ctx).join(" · ");
        assert!(
            status.contains(&format!("{TEST_PRESET} + dracula")),
            "the status bar does not name the palette: {status}"
        );
    }
    let ctx = harness.ctx.clone();
    harness.state_mut().choose_palette(None, &ctx);
    harness.run_steps(SETTLE);
    let app = harness.state();
    assert_eq!(app.theme_error, None);
    for (theme, dark) in [(egui::Theme::Light, false), (egui::Theme::Dark, true)] {
        let next = app
            .atlas
            .resolved(theme)
            .ok_or("no 0.8.0 theme installed")?;
        assert_ne!(next.name, dracula.name, "{theme:?}");
        assert_eq!(next.is_dark(), dark, "{theme:?}");
    }
    Ok(())
}

/// A palette that locks the scheme, catppuccin-mocha's dark, over [`TEST_PRESET`] (offered on
/// every host; B8 saw it over kde-breeze) with light asked for (`--variant light`): the window follows the scheme the theme was resolved in
/// (`context.scheme`), as the gpui showcase's does. The status bar names it dark, not the light
/// asked for, and egui draws the light slot in its own dark style (`Visuals::dark_mode`, and
/// the dark text transfer function, egui-0.37.0 `src/style.rs`, `Visuals::dark`), so its text
/// is rasterised as in the dark run rather than thinner; with no palette the light slot keeps
/// egui's light style and the status bar says light.
#[test]
fn a_palette_that_locks_the_scheme_is_shown_in_its_scheme() -> Result<(), String> {
    let mocha = native_theme::Palette::from_name("catppuccin-mocha")
        .ok_or("catppuccin-mocha is bundled")?;
    assert_eq!(
        mocha.scheme,
        native_theme::Scheme::Dark,
        "catppuccin-mocha is not dark, so locking the light slot to it proves nothing"
    );
    let dark_own = egui::Theme::Dark.default_style().visuals;
    let light_own = egui::Theme::Light.default_style().visuals;
    for (palette, dark) in [(Some("catppuccin-mocha"), true), (None, false)] {
        let mut pairs = vec![("--theme", TEST_PRESET)];
        if let Some(palette) = palette {
            pairs.push(("--palette", palette));
        }
        let mut harness = open(egui::Theme::Light, cli(&pairs));
        harness.run_steps(SETTLE);
        let app = harness.state();
        assert_eq!(app.theme_error, None, "{palette:?}");
        assert_eq!(harness.ctx.theme(), egui::Theme::Light, "{palette:?}");
        let next = app
            .atlas
            .shown(&harness.ctx)
            .ok_or("no 0.8.0 theme installed")?;
        assert_eq!(next.is_dark(), dark, "{palette:?}: the resolved scheme");
        let status = crate::chrome::environment(app, &harness.ctx).join(" · ");
        let mode = if dark { "dark" } else { "light" };
        let named = match palette {
            Some(palette) => format!("{TEST_PRESET} + {palette} {mode}"),
            None => format!("{TEST_PRESET} {mode}"),
        };
        assert!(
            status.contains(&named),
            "{palette:?}: the status bar does not say {named:?}: {status}"
        );
        let visuals = harness.ctx.style_of(egui::Theme::Light).visuals.clone();
        let own = if dark { &dark_own } else { &light_own };
        assert_eq!(visuals.dark_mode, dark, "{palette:?}: Visuals::dark_mode");
        assert_eq!(
            visuals.text_options.color_transfer_function, own.text_options.color_transfer_function,
            "{palette:?}: the text transfer function"
        );
    }
    Ok(())
}

/// High contrast shows what the user asked for: turned on under [`TEST_PRESET`], which defines
/// no High level, the preferences the install asked for hold it, the installed 0.8.0 theme is
/// resolved at Normal, and why is kept for the Preferences dialog's row
/// (`ContrastHeld::sentence`, docs/archive/v0.8.0-spec.md §6).
#[test]
fn high_contrast_shows_the_request_and_why_the_theme_holds_it_back() -> Result<(), String> {
    use native_theme::Contrast;
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let mut prefs = harness.state().atlas.asked().clone();
    prefs.high_contrast = true;
    harness.state_mut().settings.prefs = Some(prefs);
    let ctx = harness.ctx.clone();
    // The light slot read below is the one drawn (`open_page_under`'s mode).
    harness.state_mut().set_mode(ModeChoice::Light, &ctx);
    harness.state_mut().install(&ctx);
    harness.run_steps(SETTLE);
    assert_eq!(harness.ctx.theme(), egui::Theme::Light);
    let atlas = &harness.state().atlas;
    assert!(atlas.asked().high_contrast);
    let next = atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme installed")?;
    assert_eq!(next.context.contrast, Contrast::Normal);
    let held = atlas
        .contrast_held(egui::Theme::Light)
        .ok_or("the held contrast is not kept")?;
    assert_eq!(
        (held.asked, held.used, held.by_palette),
        (Contrast::High, Contrast::Normal, false)
    );
    assert!(
        held.sentence()
            .contains("resolved at Normal contrast, not the High asked for"),
        "{}",
        held.sentence()
    );
    Ok(())
}

/// The showcase starts under `default`, the desktop's own theme as the 0.8.0 model reads it;
/// where that read fails (a build without the reader features), the platform's preset is
/// installed in its place, the Theme row shows that preset, never `default`, and the banner
/// reports the read's error.
#[test]
fn a_failed_desktop_read_starts_the_platform_preset_and_says_so() {
    let mut harness = open(egui::Theme::Light, CliArgs::default());
    harness.run_steps(SETTLE);
    let app = harness.state();
    match crate::app::read_system() {
        Err(error) => {
            assert_eq!(
                app.settings.theme,
                ThemeChoice::Preset(app.default_preset.clone())
            );
            assert_eq!(
                app.default_preset,
                native_theme::Preset::detect().as_str(),
                "the platform's preset stands in"
            );
            let shown = app.theme_error.clone().unwrap_or_default();
            assert!(
                shown.contains(&error) && shown.contains("fallback"),
                "the banner: {shown:?}"
            );
        }
        Ok(system) => {
            assert_eq!(app.settings.theme, ThemeChoice::Default);
            assert_eq!(app.default_preset, system.preset_id().as_str());
        }
    }
}

/// Widget Info and the Theme Map read the theme the pages draw (`OldAtlas::shown`): the
/// inactive window's while the viewport is unfocused, the active one's while it is focused.
#[test]
fn widget_info_reads_the_theme_the_pages_draw() -> Result<(), String> {
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    for focused in [false, true] {
        let input = harness.input_mut();
        input.focused = focused;
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .focused = Some(focused);
        harness.run_steps(3);
        let app = harness.state();
        let shown = app.atlas.shown(&harness.ctx).ok_or("no 0.8.0 theme")?;
        assert_eq!(shown.context.window_active, focused, "the pages' theme");
        let info = app
            .json
            .get(&app.atlas, &harness.ctx)
            .as_ref()
            .map_err(Clone::clone)?;
        assert_eq!(&info.theme, shown, "focused {focused}: Widget Info's theme");
    }
    Ok(())
}

/// The page groups' helpers on the 0.8.0 model read the installed 0.8.0 theme the window shows:
/// `value` its values, `lined` its line height, `role_text` a text role's size and
/// line height, `metric` a layout gap; beside it the theme for an inactive window.
#[test]
fn the_next_helpers_read_the_installed_08_theme() -> Result<(), String> {
    use native_theme_egui::TextRole;
    let mut harness = open_default();
    harness.run_steps(SETTLE);
    let atlas =
        crate::app::OldAtlas::from_ctx(&harness.ctx).ok_or("no atlas kept in the context")?;
    let theme = harness.ctx.theme();
    let active = atlas.resolved(theme).ok_or("no 0.8.0 theme")?.clone();
    let inactive = atlas.inactive(theme);
    assert!(active.context.window_active && !inactive.context.window_active);
    assert_eq!(inactive.name, active.name);

    // A context of its own, holding the showcase's atlas as `App::adopt_pair` keeps it, whose
    // viewport reports no focus: the active theme is shown.
    let ctx = egui::Context::default();
    ctx.set_theme(theme);
    ctx.data_mut(|d| d.insert_temp(egui::Id::NULL, atlas.clone()));
    let mut read = None;
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let style = ui.style().clone();
        let job = |text: egui::RichText| {
            egui::WidgetText::from(text)
                .into_layout_job(&style, egui::FontSelection::Default, egui::Align::Center)
                .sections
                .first()
                .map(|s| (s.format.font_id.size, s.format.line_height))
        };
        let body = egui::TextStyle::Body.resolve(&style).size;
        read = Some((
            crate::demo::value(ui, |r| r.name.to_string()),
            job(crate::demo::lined(ui, "x", egui::TextStyle::Body)),
            body,
            job(crate::demo::role_text(ui, TextRole::SectionHeading, "x")),
            crate::demo::metric(ui, |layout| layout.widget_gap),
        ));
    });
    // No painter takes the pass's textures.
    output.textures_delta.clear();
    let (name, lined, body, role, gap) = read.ok_or("the pass ran no UI")?;
    assert_eq!(name.as_deref(), Some(&*active.name));
    assert_eq!(
        lined.and_then(|(_, line_height)| line_height),
        Some(body * native_theme_egui::line_height(&active))
    );
    assert_eq!(
        role,
        Some((
            native_theme_egui::text_role_font(&active, TextRole::SectionHeading).size,
            Some(native_theme_egui::text_role_line_height(
                &active,
                TextRole::SectionHeading
            ))
        ))
    );
    assert_eq!(gap, active.layout.widget_gap);
    Ok(())
}

/// Each widget of the Containers page, scrolled to through AccessKit's `ScrollIntoView`
/// (`Node::scroll_to_me`), ends above the status bar, the widgets of its nested scroll areas
/// too (`demo::nested_scroll`): under [`TEST_PRESET`] light the 1280 × 720 window leaves the
/// "ScrollArea (both)" area reaching under the status bar once its rows are scrolled to, and
/// egui scrolls only that inner area to a row (measured: a row at y 679-695, the bar's top
/// 677). The status bar's own widgets are not the page's and are left out.
#[test]
fn a_containers_widget_scrolled_to_ends_above_the_status_bar() -> Result<(), String> {
    let harness = open_page_under(Page::Containers, egui::Theme::Light, TEST_PRESET);
    let (nested, _) = scrolled_to_above_the_status_bar(harness, &["scrolled label"], false)?;
    assert!(
        nested > 0,
        "no widget of a nested scroll area was scrolled to, so the test proves nothing"
    );
    Ok(())
}

/// The same for the other pages with a scroll area nested in the page's (ES-G3b item 2): the
/// Basic page's list, the Data page's two tables, whose egui_extras body is a scroll area of its
/// own though it scrolls neither way (a row out of the page's view at the far end is not laid
/// out, so it is no node to scroll to), and the Theme Map's table across its horizontal area
/// (`demo::nested_scroll`, `demo::nested_scroll_in`). Under [`TEST_PRESET`] light, at a
/// text-scaling factor of 2, each page's nested widgets are scrolled to from the page's far end;
/// on the Basic and Data pages at least one lay out of the page's view before its scroll, so the
/// page's own scroll is seen to follow the inner one. The Theme Map's table lays out only the
/// rows in its own view (`TableBody::rows`), so every nested widget its tree holds is in the
/// page's view already (measured: 24, none out of it): there the test sees only that none is
/// scrolled out of it.
#[test]
fn a_nested_scroll_areas_widget_scrolled_to_ends_above_the_status_bar() -> Result<(), String> {
    for (page, kinds, out_of_view) in [
        (Page::Basic, &["List row"][..], true),
        (
            Page::Data,
            &[
                "table cell",
                "table header",
                "table cell (disabled)",
                "table header (disabled)",
            ][..],
            true,
        ),
        (
            Page::ThemeMap,
            &["theme map cell", "theme map header"][..],
            false,
        ),
    ] {
        let harness = open_page_scaled(page, TEST_PRESET, 2.0);
        let (nested, hidden) = scrolled_to_above_the_status_bar(harness, kinds, true)?;
        assert!(
            nested > 0 && (hidden > 0 || !out_of_view),
            "{page:?}: {nested} widgets of a nested scroll area scrolled to, {hidden} of them out \
             of the page's view before, so the test proves nothing"
        );
    }
    Ok(())
}

/// Each widget of `harness`'s page, scrolled to through AccessKit's `ScrollIntoView`
/// (`Node::scroll_to_me`), ends above the status bar and, where `far`, in the page's whole view,
/// below the page tabs too; a widget recorded as one of `nested_kinds`, a nested scroll area's,
/// where `far` first after the page is scrolled to the end farther from it, its first or its
/// last widget (the nearer one where it is not laid out there), so the page itself has to scroll
/// back to it. How many nested widgets were scrolled to, and how many
/// of those lay out of the page's view before their scroll. The chrome's widgets, those above the
/// page tabs' foot at start (where the page, scrolled to its top, shows none), the status bar's
/// and the side panel's, are not the page's and are left out.
fn scrolled_to_above_the_status_bar(
    mut harness: Harness<'static, App>,
    nested_kinds: &[&str],
    far: bool,
) -> Result<(usize, usize), String> {
    let status = place_of(&harness, "chrome.status_bar");
    let side = place_of(&harness, "chrome.side_panel");
    let top = place_of(&harness, "chrome.page_tabs").bottom();
    let ids: Vec<(egui::accesskit::NodeId, f32)> = harness
        .query_all(By::new().predicate(|n| WIDGET_ROLES.contains(&n.role())))
        .filter(|n| {
            let r = n.rect();
            r.top() >= top - 0.5 && !status.contains_rect(r) && !side.intersects(r)
        })
        .map(|n| (n.accesskit_node().locate().0, n.rect().center().y))
        .collect();
    // In the tree's order; the page's ends its topmost and its lowest widget.
    let first = ids.iter().min_by(|a, b| a.1.total_cmp(&b.1));
    let last = ids.iter().max_by(|a, b| a.1.total_cmp(&b.1));
    let ends = first.zip(last).map(|(a, b)| (*a, *b));
    let scroll_to = |harness: &mut Harness<'static, App>, id: egui::accesskit::NodeId| {
        let node = harness
            .query_all(By::new().predicate(move |n| n.locate().0 == id))
            .next()?;
        let before = node.rect();
        node.scroll_to_me();
        // A nested area's scroll and then the page's, each animated: 12 passes (measured: after
        // the page scroll tests' 3, a Basic list row at text scale 2 lay 3 pt under the status
        // bar, the page's scroll still under way).
        harness.run_steps(12);
        let after = harness
            .query_all(By::new().predicate(move |n| n.locate().0 == id))
            .next()
            .map(|n| n.rect());
        Some((before, after))
    };
    let (mut nested, mut hidden) = (0, 0);
    for (id, y) in ids.iter().copied() {
        let kind = harness
            .state()
            .registry
            .records()
            .iter()
            .find(|r| r.id.accesskit_id() == id)
            .map(|r| r.info.kind);
        let inner = kind.is_some_and(|k| nested_kinds.contains(&k));
        if far
            && inner
            && let Some(((first, first_y), (last, last_y))) = ends
        {
            // from the farther end, or the nearer one where the farther leaves it not laid out
            let ends = if (y - first_y).abs() > (last_y - y).abs() {
                [first, last]
            } else {
                [last, first]
            };
            for end in ends {
                scroll_to(&mut harness, end);
                let laid_out = By::new().predicate(move |n| n.locate().0 == id);
                if harness.query_all(laid_out).next().is_some() {
                    break;
                }
            }
        }
        let Some((before, after)) = scroll_to(&mut harness, id) else {
            continue;
        };
        let rect = after.ok_or_else(|| format!("node {id:?} is gone after its scroll"))?;
        nested += usize::from(inner);
        let out = |r: egui::Rect| r.top() < top - 0.5 || r.bottom() > status.top() + 0.5;
        hidden += usize::from(inner && out(before));
        // Without `far`, only the foot: the Containers page's claim, the status bar's top.
        let missed = if far {
            out(rect)
        } else {
            rect.bottom() > status.top() + 0.5
        };
        assert!(
            !missed,
            "node {id:?} ({kind:?}) at {rect:?} after its scroll (before {before:?}), the page's \
             view {top}..{}",
            status.top()
        );
    }
    Ok((nested, hidden))
}

/// The page tabs hide no tab behind the Pages menu button: under [`TEST_PRESET`] light, whose
/// twelve tabs are wider than the 1280 × 720 window's row (measured: 1172 pt of tabs in a view
/// 894 wide), the row scrolls, its view ending left of the button, so no tab's shown part
/// reaches the button, and the open tab is scrolled wholly into view (`demo::tab_bar`'s
/// `reveal_selected_tab`): the Icons tab, out of view with Basic open, shown whole once open,
/// and the last tab, Theme Map, as well.
#[test]
fn the_page_tabs_hide_no_tab_behind_the_page_menu() -> Result<(), String> {
    let mut hidden = false;
    for page in [Page::Basic, Page::Icons, Page::ThemeMap] {
        let harness = open_page_under(page, egui::Theme::Light, TEST_PRESET);
        let menu = place_of(&harness, "chrome.page_tabs.menu");
        let tabs: Vec<(egui::Rect, egui::Rect)> = harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == "Tab · Page")
            .map(|r| (r.rect, r.whole))
            .collect();
        assert_eq!(tabs.len(), Page::ALL.len(), "{page:?}: one tab per page");
        for (shown, whole) in &tabs {
            assert!(
                !shown.is_positive() || shown.right() <= menu.left(),
                "{page:?}: a tab shown at {shown:?} reaches the Pages button at {menu:?}"
            );
            hidden |= whole.right() > menu.left();
        }
        let open = Page::ALL
            .iter()
            .position(|p| *p == page)
            .and_then(|i| tabs.get(i))
            .ok_or_else(|| format!("{page:?}: no tab of its own"))?;
        // within half a point: the view's edge and a tab's fractional width round apart
        assert!(
            open.0.expand(0.5).contains_rect(open.1),
            "{page:?}: the open tab shows {:?} of {:?}",
            open.0,
            open.1
        );
    }
    assert!(
        hidden,
        "no tab lies past the Pages button, so the row does not overflow and this proves nothing"
    );
    Ok(())
}

/// The Basic table is a `table::Table`, whose rows are egui_extras' own: under each bundled
/// preset leaving the Table variant's `list.highlight(SELECTED).stroke` unstated, the selected
/// row has no outline, as egui_extras' own selected row has none (egui_extras-0.38.0
/// `src/layout.rs`, `StripLayout::add`, a fill alone), whatever the List scope's resting widget
/// line, which egui's own selectable list row would draw; and the "Table" record names no
/// outline of egui's own row (`pages::basic::OWN_ROW`). At least one such preset has a visible
/// resting line, so the test sees the table not take it.
#[test]
fn the_basic_tables_selected_row_has_no_outline_where_none_is_stated() -> Result<(), String> {
    use crate::pages::basic::{OWN_ROW, TABLE_SELECTED};
    use native_theme::{ListKind, ListQuery, ListVariant, PartStated, Preset, WidgetState};
    let mut own_stroke = false;
    for preset in Preset::ALL.iter().map(|p| p.as_str()) {
        let harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?;
        let lit = r
            .list
            .highlight(ListQuery::new(WidgetState::SELECTED).variant(ListKind {
                variant: ListVariant::Table,
                alternate: false,
            }));
        if lit.from_state.contains(PartStated::STROKE) {
            continue;
        }
        let notes: Vec<String> = harness
            .state()
            .registry
            .records()
            .iter()
            .filter(|r| r.info.kind == "Table")
            .flat_map(|r| r.info.not_themeable.iter())
            .filter(|(what, _)| *what == OWN_ROW)
            .map(|(_, note)| note.clone())
            .collect();
        let row = place_of(&harness, &format!("basic.table.row_{}", TABLE_SELECTED + 1));
        let lines: Vec<egui::Stroke> = flat_shapes(&harness)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(s)
                    if row.contains_rect(s.rect)
                        && s.stroke.width > 0.0
                        && s.stroke.color.a() > 0 =>
                {
                    Some(s.stroke)
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            lines,
            Vec::new(),
            "{preset}: the selected table row's outline, egui_extras' own, none"
        );
        assert!(
            notes.is_empty(),
            "{preset}: the Table record names egui's own row: {notes:?}"
        );
        let own = scope_widgets(&harness, native_theme_egui::Role::List)?
            .inactive
            .bg_stroke;
        own_stroke |= own.width > 0.0 && own.color.a() > 0;
    }
    assert!(
        own_stroke,
        "no preset leaves the selected table row's stroke unstated under a visible List scope \
         line, so the test proves nothing"
    );
    Ok(())
}

/// G2 review fix 7, 0.8.0 spec §10 rule 0: the Basic table's cell text sits the List scope's left
/// cell margin in from its row's left edge, never 0, as an egui_extras table's does:
/// `list.row(NONE).padding` where stated, else egui's own (egui-0.38.0
/// `src/style/table_style.rs`, `TableStyle::cell_margin`); its title lies inside its cell less
/// `list.header(NONE).padding`'s sides of the table (`ListVariant::Table`), the margin's where
/// unstated, laid by `list.header_align` there (`table::Look::title`), under every bundled
/// preset in light; at least one preset leaves the row's side unstated, so the test can see
/// egui's own.
#[test]
fn the_basic_tables_unstated_cell_padding_is_egui_extras_own() -> Result<(), String> {
    use native_theme::{ListKind, ListQuery, ListVariant, Preset, WidgetState};
    let mut unstated = Vec::new();
    for preset in Preset::ALL.iter().map(|p| p.as_str()) {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Light, preset);
        // a window tall enough for the whole page: under windows-11 the table's rows lie below
        // the usual one's view, and a label out of view is not painted
        harness.set_size(egui::vec2(crate::WINDOW_SIZE.x, 2.0 * crate::WINDOW_SIZE.y));
        harness.run_steps(4);
        let r = harness
            .state()
            .atlas
            .resolved(egui::Theme::Light)
            .ok_or_else(|| format!("{preset}: no 0.8.0 theme installed"))?;
        let q = ListQuery::new(WidgetState::NONE).variant(ListKind {
            variant: ListVariant::Table,
            alternate: false,
        });
        let own = f32::from(list_table(&harness)?.cell_margin.left);
        assert!(
            own > 0.0,
            "{preset}: the List scope's left cell margin is 0"
        );
        let own_right = f32::from(list_table(&harness)?.cell_margin.right);
        let sides = |part: &native_theme::PartStyle| {
            let [_, right, _, left] = native_theme_egui::padding_of(part);
            (left, right)
        };
        if sides(&r.list.row(q)).0.is_none() {
            unstated.push(preset);
        }
        let galley = |place: &str, text: &str| -> Result<(egui::Rect, egui::Rect), String> {
            let cell = place_of(&harness, place);
            flat_shapes(&harness)
                .into_iter()
                .find_map(|s| match s {
                    egui::Shape::Text(t) if t.galley.text() == text && cell.contains(t.pos) => {
                        Some((cell, egui::Rect::from_min_size(t.pos, t.galley.size())))
                    }
                    _ => None,
                })
                .ok_or_else(|| {
                    let at: Vec<egui::Rect> = flat_shapes(&harness)
                        .into_iter()
                        .filter_map(|s| match s {
                            egui::Shape::Text(t) if t.galley.text() == text => {
                                Some(egui::Rect::from_min_size(t.pos, t.galley.size()))
                            }
                            _ => None,
                        })
                        .collect();
                    format!("{preset}: {text:?} is not painted in {place} {cell:?}, but at {at:?}")
                })
        };
        // a body cell's text: the cell margin, which a row's stated side is
        let (cell, text) = galley("basic.table.row_1", "a.txt")?;
        assert!(
            (text.left() - cell.left() - own).abs() < 1e-3,
            "{preset}: \"a.txt\" sits {} in from its row's left edge, not the margin's {own}",
            text.left() - cell.left()
        );
        // a title: inside its cell less the header's sides, the margin's where unstated, laid
        // by `list.header_align` there (`table::Look::title`)
        let (left, right) = sides(&r.list.header(q));
        let (left, right) = (left.unwrap_or(own), right.unwrap_or(own_right));
        let (cell, text) = galley("basic.table.header.name", "Name")?;
        let room = (cell.left() + left)..=(cell.right() - right);
        let want = match r.list.header_align {
            Some(native_theme::TitleAlign::Center) => {
                0.5 * (room.start() + room.end() - text.width())
            }
            Some(native_theme::TitleAlign::End) => room.end() - text.width(),
            _ => *room.start(),
        }
        .max(*room.start());
        assert!(
            (text.left() - want).abs() < 1e-3,
            "{preset}: \"Name\" sits {} in from its cell's left edge, not {} (the header's sides \
             {left} and {right}, aligned {:?})",
            text.left() - cell.left(),
            want - cell.left(),
            r.list.header_align
        );
    }
    assert!(
        !unstated.is_empty(),
        "no preset leaves the table's left cell padding unstated, so the test proves nothing"
    );
    Ok(())
}

/// 0.8.0 spec §10 rule 0: a stated horizontal cell padding is drawn, in all three tables alike
/// (`table::Table`). Under kde-breeze with the table's `list.header(NONE)` and `list.row(NONE)`
/// padding patched to unequal sides, the header's unlike the row's, one header side larger than
/// the row's and the other smaller, each a multiple of the unpatched left cell margin: in the
/// Data, Theme Map and Basic tables the patched row sides are the cells' margin and each body
/// cell's content lies its left side in from its cell; each title lies inside its cell less the
/// header's own sides, both of them, centred there by kde-breeze's `list.header_align` (K170);
/// the line after the first column lies between the cells and takes its width as space
/// (egui-0.38.0 `src/style/table_style.rs`, `TableStyle`); the Data and Theme Map tables' first
/// column has room for its title with the header's two sides and for its widest body content
/// with the row's two (the Theme Map's among all the rows it shows, in view or not), and the
/// Theme Map's, an exact column, no more.
#[test]
fn the_tables_draw_a_stated_horizontal_cell_padding() -> Result<(), String> {
    // the body overflowed the 2 MiB stack a test thread gets by default (SIGABRT) in a debug
    // build (2026-12-16) and passed with `RUST_MIN_STACK=67108864`, so it runs on a thread given
    // 16 MiB, as [`the_least_sizes_are_the_08_themes`]
    const STACK: usize = 16 * 1024 * 1024;
    let body = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(tables_draw_a_stated_horizontal_cell_padding)
        .map_err(|e| format!("the test thread did not start: {e}"))?;
    match body.join() {
        Ok(result) => result,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

/// [`the_tables_draw_a_stated_horizontal_cell_padding`]'s body.
fn tables_draw_a_stated_horizontal_cell_padding() -> Result<(), String> {
    use native_theme::{Edges, ListRule, ListVariant, PartPatch, PartStyle, ThemePatch};
    const SLACK: f32 = 0.05;
    let plain = open_page_under(Page::Data, egui::Theme::Light, "kde-breeze");
    let own = f32::from(list_table(&plain)?.cell_margin.left);
    assert!(own > 0.0, "the List scope's left cell margin is 0");
    let (header_sides, body_sides) = ([4.0 * own, 3.0 * own], [2.0 * own, 5.0 * own]);
    assert!(
        header_sides[0] > body_sides[0] && header_sides[1] < body_sides[1],
        "one header side is larger than the row's, the other smaller"
    );
    // a title's galley, painted inside its cell
    let galley_in = |harness: &Harness<'_, App>, cell: egui::Rect, text: &str| {
        flat_shapes(harness)
            .into_iter()
            .find_map(|s| match s {
                egui::Shape::Text(t) if t.galley.text() == text && cell.contains(t.pos) => {
                    Some(egui::Rect::from_min_size(t.pos, t.galley.size()))
                }
                _ => None,
            })
            .ok_or_else(|| format!("{text:?} is not painted in {cell:?}"))
    };
    // a title inside its cell less the header's sides, centred there (K170), from the room's
    // start where it is wider than the room, as `table::Look::title` lays it: the Basic table's
    // "Name", 42 wide in the runner's DejaVu Sans, in a room of 40.5 its half of the table's
    // width leaves under this test's sides, 24 and 18 (kde-breeze's own, 6 and 6, leave 70.5)
    let title_laid = |r: &native_theme::ResolvedTheme,
                      what: &str,
                      cell: egui::Rect,
                      galley: egui::Rect|
     -> Result<(), String> {
        let room = (cell.left() + header_sides[0])..=(cell.right() - header_sides[1]);
        if r.list.header_align != Some(native_theme::TitleAlign::Center) {
            return Err(format!("{what}: kde-breeze centres its titles (K170)"));
        }
        let left = (0.5 * (room.start() + room.end() - galley.width())).max(*room.start());
        assert!(
            (galley.left() - left).abs() <= SLACK,
            "{what}: the title {galley:?} is not centred in {room:?}, nor at its start where \
             wider"
        );
        Ok(())
    };
    let patch = |r: &native_theme::ResolvedTheme| {
        let q = table_query();
        let across = |part: PartStyle, [left, right]: [f32; 2]| {
            let p = part.padding;
            PartPatch::new().padding(Edges::new(p.top, right, p.bottom, left))
        };
        Some(
            ThemePatch::new().list(
                ListRule::new()
                    .variant(ListVariant::Table)
                    .header(across(r.list.header(q), header_sides))
                    .row(across(r.list.row(q), body_sides)),
            ),
        )
    };
    let stated = |r: &native_theme::ResolvedTheme| -> Result<(), String> {
        let q = table_query();
        let sides = |part: &PartStyle| {
            let [_, right, _, left] = native_theme_egui::padding_of(part);
            [left, right]
        };
        let got = (sides(&r.list.header(q)), sides(&r.list.row(q)));
        let want = (header_sides.map(Some), body_sides.map(Some));
        if got == want {
            Ok(())
        } else {
            Err(format!(
                "the patched header and row sides are {got:?}, not {want:?}"
            ))
        }
    };

    // The Data table's first column is resizable and keeps a width it once had
    // (egui_extras-0.38.0 `src/table.rs`, `TableState::load`); the Theme Map's is as wide
    // as its widest content among the rows it shows, in view or not (`pages/theme_map.rs`).
    for (page, header_kind, cell_kind, columns, exact, titles) in [
        (
            Page::Data,
            "table header",
            "table cell",
            2_usize,
            false,
            ["Theme", "Platform"],
        ),
        (
            Page::ThemeMap,
            "theme map header",
            "theme map cell",
            4,
            true,
            ["Leaf", "Value"],
        ),
    ] {
        let rects = |harness: &Harness<'_, App>, kind: &str| -> Vec<egui::Rect> {
            harness
                .state()
                .registry
                .records()
                .iter()
                .filter(|r| r.info.kind == kind)
                .map(|r| r.whole)
                .collect()
        };
        let (harness, r) = open_patched(page, egui::Theme::Light, "kde-breeze", patch)?;
        stated(&r)?;
        let table = list_table(&harness)?;
        assert_eq!(
            [table.cell_margin.left, table.cell_margin.right].map(f32::from),
            body_sides,
            "{page:?}: the cells' margin is the patched row's sides"
        );
        // the line between the first column and the second, in a gap of its own
        let line = if exact {
            table.column_stroke.width
        } else {
            table.resize_stroke.unwrap_or(table.column_stroke).width
        };
        let (headers, cells) = (rects(&harness, header_kind), rects(&harness, cell_kind));
        if headers.len() != columns || cells.is_empty() || cells.len() % columns != 0 {
            return Err(format!(
                "{page:?}: {} titles and {} cells recorded, not {columns} and whole rows",
                headers.len(),
                cells.len()
            ));
        }
        let first = |row: &[egui::Rect]| row.first().copied().ok_or("an empty row");
        let second = |row: &[egui::Rect]| row.get(1).copied().ok_or("a row of one cell");
        // a title's record is its whole cell
        let (title_first, title_second) = (first(&headers)?, second(&headers)?);
        let table_left = title_first.left();
        let galley = galley_in(&harness, title_first, titles[0])?;
        title_laid(&r, &format!("{page:?}"), title_first, galley)?;
        title_laid(
            &r,
            &format!("{page:?}"),
            title_second,
            galley_in(&harness, title_second, titles[1])?,
        )?;
        assert!(
            (title_second.left() - title_first.right() - line).abs() <= SLACK,
            "{page:?}: the second title begins {} past the first, not its line's width {line}",
            title_second.left() - title_first.right()
        );
        let mut column = header_sides[0] + galley.width() + header_sides[1];
        for row in cells.chunks(columns) {
            let cell = first(row)?;
            assert!(
                (cell.left() - body_sides[0] - table_left).abs() <= SLACK,
                "{page:?}: a first-column cell's content begins {} past the table's left, not \
                 its left side {}",
                cell.left() - table_left,
                body_sides[0]
            );
            let at = second(row)?.left() - title_second.left();
            assert!(
                (at - body_sides[0]).abs() <= SLACK,
                "{page:?}: a second-column cell's content begins {at} past its column's left, \
                 not its left side {}",
                body_sides[0]
            );
            column = column.max(body_sides[0] + cell.width() + body_sides[1]);
        }
        if matches!(page, Page::ThemeMap) {
            // every row's home, the filter showing all, as its body cell draws it: the table
            // scrolled from top to bottom, each first-column cell in view read as drawn, its
            // width rounded up to a whole point as the page rounds its widest, with a body row's
            // two sides (`pages/theme_map.rs`, `widest`)
            let mut harness = harness;
            harness.hover_at(centre_of(&harness, "theme map"));
            let mut last: Vec<egui::Rect> = Vec::new();
            let mut bottom = false;
            for _ in 0..400 {
                let shown = rects(&harness, cell_kind);
                for row in shown.chunks(columns) {
                    let cell = first(row)?;
                    column = column.max(body_sides[0] + cell.width().ceil() + body_sides[1]);
                }
                if shown == last {
                    bottom = true;
                    break;
                }
                last = shown;
                harness.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -240.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::NONE,
                });
                harness.run_steps(2);
            }
            assert!(bottom, "{page:?}: the table never scrolled to its last row");
        }
        let width = title_first.width();
        if exact {
            assert!(
                (width - column).abs() <= SLACK,
                "{page:?}: the first column is {width} wide, not the room its title and its \
                 widest content take, {column}"
            );
        } else {
            assert!(
                width >= column - SLACK,
                "{page:?}: the first column is {width} wide, less than the room its title and \
                 its widest content take, {column}"
            );
        }
    }

    let (basic, r) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", patch)?;
    stated(&r)?;
    let table = list_table(&basic)?;
    assert_eq!(
        [table.cell_margin.left, table.cell_margin.right].map(f32::from),
        body_sides,
        "Basic: the cells' margin is the patched row's sides"
    );
    let name = place_of(&basic, "basic.table.header.name");
    title_laid(&r, "Basic", name, galley_in(&basic, name, "Name")?)?;
    // a row's place is its first cell
    let row = place_of(&basic, "basic.table.row_1");
    let text = galley_in(&basic, row, "a.txt")?;
    assert!(
        (text.left() - row.left() - body_sides[0]).abs() < SLACK,
        "the Basic table's \"a.txt\" sits {} in from its cell, not its left side {}",
        text.left() - row.left(),
        body_sides[0]
    );
    Ok(())
}

/// Whether a record of the page carries the note `what: note` in its Widget Info.
fn noted(harness: &Harness<'_, App>, (what, note): (&str, &str)) -> bool {
    harness.state().registry.records().iter().any(|r| {
        r.info
            .not_themeable
            .iter()
            .any(|(w, n)| *w == what && n == note)
    })
}

/// A header's top and bottom padding in the Basic, Data and Theme Map tables, all three
/// `table::Table`s, under [`UNSTATED_PRESET`], which states no height of a header or a row
/// (kde-breeze states its table rows' height, K150), its table's `list.row(NONE)` padding
/// patched to kde-breeze's and its `list.header(NONE)` padding from that: the three titles are
/// equally tall; one with half the row's top is half that top shorter than one padded as the
/// row; with the header's height stated as well, a title and its line are as tall as it states;
/// and no table says its header is taller than stated (`pages::data::HEADER_SHORT_NOTE`), nor
/// one unpatched. A header stated shorter than the cell margin above and below and its line is
/// the margin tall, its inner height 0, and every table says so.
#[test]
fn the_tables_say_where_a_header_is_taller_than_its_padding() -> Result<(), String> {
    // the body overflowed the 2 MiB stack a test thread gets by default (SIGABRT) once it
    // opened its pages under ios-13, so it runs on a thread given 16 MiB, as
    // [`the_least_sizes_are_the_08_themes`]
    const STACK: usize = 16 * 1024 * 1024;
    let body = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(tables_say_where_a_header_is_taller_than_its_padding)
        .map_err(|e| format!("the test thread did not start: {e}"))?;
    match body.join() {
        Ok(result) => result,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

/// [`the_tables_say_where_a_header_is_taller_than_its_padding`]'s body.
fn tables_say_where_a_header_is_taller_than_its_padding() -> Result<(), String> {
    use native_theme::{
        Edges, ListRule, ListVariant, PartPatch, Preset, Theme, ThemeContext, ThemePatch,
    };
    const SLACK: f32 = 0.05;
    let p = Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light())
        .list
        .row(table_query())
        .padding;
    let down = |share: f32, height: Option<f32>| {
        move |_: &native_theme::ResolvedTheme| {
            let row = PartPatch::new().padding(Edges::new(p.top, p.right, p.bottom, p.left));
            let header =
                PartPatch::new().padding(Edges::new(share * p.top, p.right, p.bottom, p.left));
            Some(
                ThemePatch::new().list(
                    ListRule::new()
                        .variant(ListVariant::Table)
                        .row(row)
                        .header(header.min_size([None, height])),
                ),
            )
        }
    };
    let short = crate::pages::data::HEADER_SHORT_NOTE;
    for page in [Page::Basic, Page::Data, Page::ThemeMap] {
        let plain = open_page_under(page, egui::Theme::Light, UNSTATED_PRESET);
        assert!(
            !noted(&plain, short),
            "{page:?}: the short header's note, unpatched"
        );
    }
    let (line, margin) = {
        let (patched, _) = open_patched(
            Page::Data,
            egui::Theme::Light,
            UNSTATED_PRESET,
            down(1.0, None),
        )?;
        let table = list_table(&patched)?;
        (
            table.header_stroke.width,
            f32::from(table.cell_margin.top) + f32::from(table.cell_margin.bottom),
        )
    };
    // the first title's height in the three tables, equal in all, and whether they say the
    // header is taller than stated, alike in all
    let heights = |share: f32, height: Option<f32>| -> Result<(f32, bool), String> {
        let patch = down(share, height);
        let mut built: Option<(f32, bool)> = None;
        for page in [Page::Basic, Page::Data, Page::ThemeMap] {
            let (harness, r) = open_patched(page, egui::Theme::Light, UNSTATED_PRESET, patch)?;
            assert_eq!(
                (
                    r.list.header(table_query()).min_size[1],
                    r.list.row(table_query()).min_size[1]
                ),
                (height, None),
                "the header's and the row's stated heights"
            );
            let title = match page {
                Page::Basic => place_of(&harness, "basic.table.header.name"),
                _ => {
                    let kind = if page == Page::Data {
                        "table header"
                    } else {
                        "theme map header"
                    };
                    harness
                        .state()
                        .registry
                        .records()
                        .iter()
                        .find(|r| r.info.kind == kind)
                        .map(|r| r.whole)
                        .ok_or_else(|| format!("{page:?}: no title recorded"))?
                }
            };
            let got = (title.height(), noted(&harness, short));
            if let Some(before) = built {
                assert!(
                    (before.0 - got.0).abs() <= SLACK && before.1 == got.1,
                    "{page:?}: a title {} tall, noted {}, after {before:?}",
                    got.0,
                    got.1
                );
            }
            built = Some(got);
        }
        built.ok_or_else(|| "no title measured".to_owned())
    };
    let (padded, noted_padded) = heights(1.0, None)?;
    assert!(!noted_padded, "a header padded as the row is not noted");
    let (half, noted_half) = heights(0.5, None)?;
    assert!(
        (padded - half - 0.5 * p.top).abs() <= SLACK && p.top > 0.0 && !noted_half,
        "a header with half the row's top: {half}, padded as the row {padded}, the row's top {}",
        p.top
    );
    let tall = padded + line;
    let (stated, noted_stated) = heights(0.5, Some(tall))?;
    assert!(
        (stated + line - tall).abs() <= SLACK && !noted_stated,
        "a header stated {tall} tall: a title {stated} tall and its line {line}"
    );
    let low = 0.5 * (margin + line);
    let (overrun, noted_low) = heights(1.0, Some(low))?;
    assert!(
        (overrun - margin).abs() <= SLACK && noted_low,
        "a header stated {low} tall, under the margin {margin} and its line {line}: a title \
         {overrun} tall, noted {noted_low}"
    );
    Ok(())
}

/// No bundled preset, light or dark, in an active or an inactive window, states a fill the
/// showcase's own drawing sites read (`demo::drawn_fill`, `demo::drawn_state_fill`) in a form
/// egui cannot paint, layers that are all gradients: where one did, the site would draw egui's
/// own with only the Theme tab's note naming the home (`demo::drawn_fills_unmapped`, which
/// holds the list of the parts the sites read).
#[test]
fn no_bundled_preset_leaves_a_drawn_fill_unmapped() {
    use native_theme::{Preset, Theme, ThemeContext};
    let mut unmapped = Vec::new();
    for preset in Preset::ALL {
        for (scheme, ctx) in [
            ("light", ThemeContext::light()),
            ("dark", ThemeContext::dark()),
        ] {
            for active in [true, false] {
                let r = Theme::preset(*preset).resolve(&ctx.clone().with_window_active(active));
                for note in crate::demo::drawn_fills_unmapped(&r) {
                    unmapped.push(format!("{preset:?} {scheme}, active {active}: {note:?}"));
                }
            }
        }
    }
    assert!(unmapped.is_empty(), "{unmapped:#?}");
}

/// The side-panel toggle's checked fill, `button.body(CHECKED; variant=Flat).fill`
/// (`chrome::toggle_checked`), stated as layers that are all gradients for the flat button
/// alone, is a drawn fill `demo::drawn_fills_unmapped` reports at its home, and so are the
/// hovered and pressed checked fills the rule answers too, which the widgets crate's button draws.
#[test]
fn the_toggles_checked_flat_fill_is_a_drawn_fill() -> Result<(), String> {
    use native_theme::{
        ButtonRule, ButtonVariant, Color, GradientStop, Paint, PaintLayer, PartPatch, Preset,
        Theme, ThemeContext, ThemePatch, WidgetState,
    };
    let gradient = Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 90.0,
        stops: std::sync::Arc::from(vec![
            GradientStop {
                offset: 0.0,
                color: Color::new(0.1, 0.2, 0.9, 1.0),
            },
            GradientStop {
                offset: 1.0,
                color: Color::TRANSPARENT,
            },
        ]),
        blend: Default::default(),
    }]);
    let patch = ThemePatch::new().button(
        ButtonRule::new()
            .variant(ButtonVariant::Flat)
            .states(WidgetState::CHECKED)
            .body(PartPatch::new().fill(gradient)),
    );
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let notes = crate::demo::drawn_fills_unmapped(&r);
    assert_eq!(
        notes,
        [
            "button.body(CHECKED; variant=Flat).fill",
            "button.body(HOVER|CHECKED; variant=Flat).fill",
            "button.body(PRESSED|CHECKED; variant=Flat).fill",
        ]
        .map(native_theme_egui::Note::unmapped),
    );
    Ok(())
}

/// A fill the theme states as layers that are all gradients, at a home a showcase drawing site
/// reads (`tab.indicator(SELECTED).fill`, the selected tab's line), at one a companion
/// widget reads (`switch.track(CHECKED).fill`, the switch), and at one both read
/// (`toolbar.button(CHECKED).fill`, the tool button that is on, which `demo::DRAWN_FILLS` and the
/// widgets crate's `Button` both read), is listed under the Theme tab's Notes as `Unmapped` at
/// its home, once (`demo::drawn_fills_unmapped`, `native_theme_egui_widgets::fills_unmapped`);
/// the unpatched preset lists none.
#[test]
fn the_theme_tab_lists_an_all_gradient_fill_at_its_home() -> Result<(), String> {
    on_a_large_stack(theme_tab_lists_an_all_gradient_fill_at_its_home)
}

/// [`the_theme_tab_lists_an_all_gradient_fill_at_its_home`]'s body.
fn theme_tab_lists_an_all_gradient_fill_at_its_home() -> Result<(), String> {
    use native_theme::{
        Color, GradientStop, Paint, PaintLayer, PartPatch, SwitchRule, TabRule, ThemePatch,
        ToolbarRule, WidgetState,
    };
    let homes = [
        "tab.indicator(SELECTED).fill",
        "switch.track(CHECKED).fill",
        "toolbar.button(CHECKED).fill",
    ];
    let noted = |harness: &Harness<'static, App>, home: &str| {
        let line = format!("{home}: stated in a form egui cannot draw");
        harness
            .query_all(By::new().predicate(|n| {
                n.value()
                    .is_some_and(|v| v.starts_with("Unmapped\n") && v.contains(&line))
            }))
            .count()
    };
    let mut stock = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    stock.state_mut().inspector_tab = crate::chrome::InspectorTab::Theme;
    stock.run_steps(2);
    for home in homes {
        assert_eq!(noted(&stock, home), 0, "kde-breeze notes {home}");
    }
    let gradient = Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 90.0,
        stops: std::sync::Arc::from(vec![
            GradientStop {
                offset: 0.0,
                color: Color::new(0.1, 0.2, 0.9, 1.0),
            },
            GradientStop {
                offset: 1.0,
                color: Color::TRANSPARENT,
            },
        ]),
        blend: Default::default(),
    }]);
    let fill = PartPatch::new().fill(gradient);
    let patch = |_: &native_theme::ResolvedTheme| {
        Some(
            ThemePatch::new()
                .tab(
                    TabRule::new()
                        .states(WidgetState::SELECTED)
                        .indicator(fill.clone()),
                )
                .switch(
                    SwitchRule::new()
                        .states(WidgetState::CHECKED)
                        .track(fill.clone()),
                )
                .toolbar(
                    ToolbarRule::new()
                        .states(WidgetState::CHECKED)
                        .button(fill.clone()),
                ),
        )
    };
    let (mut harness, _) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", patch)?;
    harness.state_mut().inspector_tab = crate::chrome::InspectorTab::Theme;
    harness.run_steps(2);
    for home in homes {
        assert_eq!(
            noted(&harness, home),
            1,
            "the Theme tab's Notes list {home} once"
        );
    }
    Ok(())
}

/// How much later than the pass before it a held pointer's step is, in seconds of input time.
const HELD_STEP: f64 = 0.5;

/// The input time of a held pointer's next step: `HELD_STEP` after the context's own, since
/// egui's input time is "Monotonically increasing" (`egui-0.38.0/src/data/input/raw_input.rs`,
/// `RawInput::time`) and the harness has run passes before the first step. A step is longer than
/// the context's `animation_time`, so a held step is read after every fade of the hover highlight
/// (`egui-0.38.0/src/style/interaction.rs`, `DelayedHighlight`) has ended.
fn held_step_time(ctx: &egui::Context) -> f64 {
    let animation_time = ctx.global_style().animation_time;
    assert!(
        HELD_STEP > f64::from(animation_time),
        "a held step of {HELD_STEP} s ends inside a fade of {animation_time} s"
    );
    ctx.input(|i| i.time) + HELD_STEP
}

/// The showcase on the Basic page under `preset` light, with `patch` over its 0.8.0 themes where
/// given (`OldAtlas::patched`), and the pointer held at `point`, pressed or not, for sixteen
/// passes.
fn held_at(
    preset: &str,
    patch: Option<&native_theme::ThemePatch>,
    point: egui::Pos2,
    press: bool,
) -> Result<Harness<'static, App>, String> {
    let mut args = cli(&[("--theme", TEST_PRESET), ("--tab", "basic")]);
    args.pointer = Some((point.x as u16, point.y as u16));
    args.press = press;
    let mut harness = open(egui::Theme::Light, args);
    install_under(&mut harness, egui::Theme::Light, preset);
    if let Some(patch) = patch {
        let patched = harness.state().atlas.patched(patch)?;
        let ctx = harness.ctx.clone();
        harness.state_mut().adopt_pair(&ctx, patched);
    }
    for _ in 0..16u32 {
        let ctx = harness.ctx.clone();
        let mut input = std::mem::take(harness.input_mut());
        input.time = Some(held_step_time(&ctx));
        eframe::App::raw_input_hook(harness.state_mut(), &ctx, &mut input);
        *harness.input_mut() = input;
        harness.step();
    }
    Ok(harness)
}

/// The rect the element `id` records.
fn element_rect(harness: &Harness<'_, App>, id: &str) -> Result<egui::Rect, String> {
    harness
        .state()
        .registry
        .records()
        .iter()
        .find(|record| record.info.element.as_deref() == Some(id))
        .map(|record| record.rect)
        .ok_or_else(|| format!("{id} records nothing"))
}

/// The fills and outlines of the filled frames egui painted over the centre of `rect` and
/// within a few points of it: a button's frame, whose edge a pen of another width than the
/// scope's moves (`egui-0.37.0/src/containers/frame.rs`,
/// `apply_stroke_and_expansion_without_layout_shift`).
fn frames_at(harness: &Harness<'_, App>, rect: egui::Rect) -> Vec<(egui::Color32, egui::Stroke)> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape)
                if shape.fill != egui::Color32::TRANSPARENT
                    && shape.brush.is_none()
                    && rect.expand(4.0).contains_rect(shape.rect)
                    && shape.rect.contains_rect(rect.shrink(4.0)) =>
            {
                Some((shape.fill, shape.stroke))
            }
            _ => None,
        })
        .collect()
}

/// Under windows-11 light, which states the primary button's outline at rest
/// (`button.body(NONE; variant=Primary).stroke`, `#ffffff14` laid inside), no rule for its
/// hovered state and none pressed (`button.body(PRESSED; variant=Primary).stroke` stated as
/// none), the primary button is outlined at rest in that pen composited over its fill, as egui
/// ends the fill at the stroke's inner edge, hovered in the button scope's own hovered entry,
/// egui's treatment of that state, never the resting pen (0.8.0 spec §10, rule 0), and pressed in
/// no pen.
#[test]
fn the_primary_buttons_unstated_hover_keeps_the_scopes_outline() -> Result<(), String> {
    use native_theme::{ButtonQuery, PartStated, Stroke, WidgetState};
    const ID: &str = "basic.buttons.primary";
    let mut probe = open_page_under(Page::Basic, egui::Theme::Light, "windows-11");
    probe.run_steps(SETTLE);
    let rect = element_rect(&probe, ID)?;
    let widgets = scope_widgets(&probe, native_theme_egui::Role::Button)?;
    let r = probe
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("windows-11: no 0.8.0 theme installed")?;
    let at = |state| r.button.body(ButtonQuery::primary().with_state(state));
    assert!(
        !at(WidgetState::HOVER)
            .from_state
            .contains(PartStated::STROKE),
        "windows-11 states the primary's hovered outline, so the test proves nothing"
    );
    let pressed = at(WidgetState::PRESSED);
    assert!(
        pressed.from_state.contains(PartStated::STROKE) && pressed.stroke == Stroke::None,
        "windows-11 states a pressed primary outline: {:?}",
        pressed.stroke
    );
    let rest = at(WidgetState::NONE);
    let pen = crate::demo::stated_pen(&rest).ok_or("windows-11 states no primary outline")?;
    let [(fill, drawn)] = frames_at(&probe, rect)[..] else {
        return Err(format!(
            "the primary's frame: {:?}",
            frames_at(&probe, rect)
        ));
    };
    assert!(pen.color.a() < u8::MAX, "{pen:?} is opaque");
    let over = egui::Stroke::new(pen.width, fill.blend(pen.color));
    assert_ne!(over, pen, "the pen composites to itself");
    assert_eq!(drawn, over, "at rest: the stated pen over the fill");
    let own = widgets.hovered.bg_stroke;
    assert_ne!(own, over, "hovered: the scope's entry is the resting pen");
    let strokes_held = |press| -> Result<Vec<egui::Stroke>, String> {
        let held = held_at("windows-11", None, rect.center(), press)?;
        Ok(frames_at(&held, rect).iter().map(|f| f.1).collect())
    };
    assert_eq!(
        strokes_held(false)?,
        [own],
        "hovered: the scope's own entry"
    );
    assert_ne!(
        widgets.active.bg_stroke,
        egui::Stroke::NONE,
        "pressed: the scope's entry is no pen"
    );
    assert_eq!(
        strokes_held(true)?,
        [egui::Stroke::NONE],
        "pressed: the stated none"
    );
    Ok(())
}

/// Under kde-breeze light with the primary button's hovered, pressed and focused outlines
/// patched in (`button.body(HOVER; variant=Primary).stroke` 3 px magenta, `(PRESSED;
/// variant=Primary)` 2 px green, `(FOCUS_VISIBLE; variant=Primary)` 4 px blue), the hovered
/// primary is drawn in the first, the pressed in the second and the one focused by Tab in the
/// third, each state's whole pen, its width too, not the resting one's.
#[test]
fn the_primary_button_takes_each_stated_states_pen() -> Result<(), String> {
    on_a_large_stack(primary_button_takes_each_stated_states_pen)
}

/// [`the_primary_button_takes_each_stated_states_pen`]'s body.
fn primary_button_takes_each_stated_states_pen() -> Result<(), String> {
    use native_theme::{
        ButtonRule, ButtonVariant, Color, PartPatch, Stroke, ThemePatch, WidgetState,
    };
    const ID: &str = "basic.buttons.primary";
    let magenta = Color::new(1.0, 0.0, 1.0, 1.0);
    let green = Color::new(0.0, 1.0, 0.0, 1.0);
    let blue = Color::new(0.0, 0.0, 1.0, 1.0);
    let rule = |state, width, colour| {
        ButtonRule::new()
            .variant(ButtonVariant::Primary)
            .states(state)
            .body(PartPatch::new().stroke(Stroke::uniform(width, colour)))
    };
    let patch = ThemePatch::new()
        .button(rule(WidgetState::HOVER, 3.0, magenta))
        .button(rule(WidgetState::PRESSED, 2.0, green))
        .button(rule(WidgetState::FOCUS_VISIBLE, 4.0, blue));
    let mut probe = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    probe.run_steps(SETTLE);
    let rect = element_rect(&probe, ID)?;
    for (press, want, what) in [
        (
            false,
            egui::Stroke::new(3.0, native_theme_egui::to_color32(magenta)),
            "hovered",
        ),
        (
            true,
            egui::Stroke::new(2.0, native_theme_egui::to_color32(green)),
            "pressed",
        ),
    ] {
        let held = held_at("kde-breeze", Some(&patch), rect.center(), press)?;
        let strokes: Vec<egui::Stroke> = frames_at(&held, rect).iter().map(|f| f.1).collect();
        assert_eq!(strokes, [want], "{what}");
    }

    let patch_for = patch.clone();
    let (mut harness, _) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |_| {
        Some(patch_for)
    })?;
    harness.run_steps(SETTLE);
    harness.remove_cursor();
    harness.run_steps(3);
    tab_to_label(&mut harness, "Primary")?;
    harness.run_steps(4);
    let rect = element_rect(&harness, ID)?;
    let strokes: Vec<egui::Stroke> = frames_at(&harness, rect).iter().map(|f| f.1).collect();
    assert_eq!(
        strokes,
        [egui::Stroke::new(4.0, native_theme_egui::to_color32(blue))],
        "focused"
    );
    Ok(())
}

/// Under macos-monterey light, which states no focused outline for the primary button
/// (`button.body(FOCUS_VISIBLE; variant=Primary).stroke`), the focused primary is drawn in the
/// button scope's own resting entry (0.8.0 spec §10, rule 0): a focus is no press, which egui's
/// `active` entry is.
#[test]
fn the_primary_buttons_unstated_focus_keeps_the_scopes_outline() -> Result<(), String> {
    use native_theme::{ButtonQuery, PartStated, WidgetState};
    const ID: &str = "basic.buttons.primary";
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "macos-monterey");
    harness.run_steps(SETTLE);
    let r = harness
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("macos-monterey: no 0.8.0 theme installed")?;
    assert!(
        !r.button
            .body(ButtonQuery::primary().with_state(WidgetState::FOCUS_VISIBLE))
            .from_state
            .contains(PartStated::STROKE),
        "macos-monterey states the primary's focused outline, so the test proves nothing"
    );
    harness.remove_cursor();
    harness.run_steps(3);
    let own = scope_widgets(&harness, native_theme_egui::Role::Button)?
        .inactive
        .bg_stroke;
    harness
        .query_all_by_label("Primary")
        .next()
        .ok_or("no node labelled Primary")?
        .focus();
    harness.run_steps(4);
    let rect = element_rect(&harness, ID)?;
    let strokes: Vec<egui::Stroke> = frames_at(&harness, rect).iter().map(|f| f.1).collect();
    assert_eq!(strokes, [own], "focused: the scope's own resting entry");
    Ok(())
}

/// The open side-panel toggle under kde-breeze light with `(CHECKED | HOVER; variant=Flat)`'s
/// outline patched to 3 px magenta and `(CHECKED | PRESSED; variant=Flat)`'s, a later rule, to
/// 2 px green: hovered it is drawn in the first and pressed in the second, the theme's answer
/// for `(CHECKED | HOVER)` and `(CHECKED | HOVER | PRESSED)` the widgets crate's flat button
/// asks (`Look::of`).
#[test]
fn the_open_toggle_is_outlined_in_its_hovered_and_active_pens() -> Result<(), String> {
    use native_theme::{
        ButtonRule, ButtonVariant, Color, PartPatch, Stroke, ThemePatch, WidgetState as S,
    };
    const ID: &str = "chrome.status_bar.toggle";
    let magenta = Color::new(1.0, 0.0, 1.0, 1.0);
    let green = Color::new(0.0, 1.0, 0.0, 1.0);
    let flat = |state: S, width, colour| {
        ButtonRule::new()
            .variant(ButtonVariant::Flat)
            .states(state)
            .body(PartPatch::new().stroke(Stroke::uniform(width, colour)))
    };
    let patch = ThemePatch::new()
        .button(flat(S::CHECKED | S::HOVER, 3.0, magenta))
        .button(flat(S::CHECKED | S::PRESSED, 2.0, green));
    let mut probe = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    probe.run_steps(SETTLE);
    assert!(
        probe.state().side_panel_visible,
        "the side panel starts open"
    );
    let rect = element_rect(&probe, ID)?;
    for (press, want, what) in [
        (
            false,
            egui::Stroke::new(3.0, native_theme_egui::to_color32(magenta)),
            "hovered",
        ),
        (
            true,
            egui::Stroke::new(2.0, native_theme_egui::to_color32(green)),
            "pressed",
        ),
    ] {
        let held = held_at("kde-breeze", Some(&patch), rect.center(), press)?;
        assert!(
            held.state().side_panel_visible,
            "{what}: the panel stays open"
        );
        let strokes: Vec<egui::Stroke> = frames_at(&held, rect).iter().map(|f| f.1).collect();
        assert_eq!(strokes, [want], "{what}");
    }
    Ok(())
}

/// The open side-panel toggle's pens follow the stated states (the widgets crate's flat button,
/// `native_theme_egui_widgets::button::Button`): under kde-breeze light, which states the flat
/// button's `FOCUS_VISIBLE` outline, focused by a key it is drawn in `(CHECKED |
/// FOCUS_VISIBLE)`'s pen, never in a patched `(CHECKED | PRESSED)` one; under macos-monterey
/// light, which states none for `FOCUS_VISIBLE`, with a checked, a checked-hovered and a
/// checked-pressed outline patched in, it is drawn at rest in the first, hovered in the second
/// and pressed in the third. A translucent checked pen laid inside is composited over the fill.
#[test]
fn the_open_toggles_pens_follow_the_stated_states() -> Result<(), String> {
    // the body overflowed the 2 MiB stack a test thread gets by default (SIGABRT) in a debug
    // build (2026-12-16) and passed with `RUST_MIN_STACK=67108864`, so it runs on a thread given
    // 16 MiB, as [`the_least_sizes_are_the_08_themes`]
    const STACK: usize = 16 * 1024 * 1024;
    let body = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(open_toggles_pens_follow_the_stated_states)
        .map_err(|e| format!("the test thread did not start: {e}"))?;
    match body.join() {
        Ok(result) => result,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

/// [`the_open_toggles_pens_follow_the_stated_states`]'s body.
fn open_toggles_pens_follow_the_stated_states() -> Result<(), String> {
    use native_theme::{
        ButtonQuery, ButtonRule, ButtonVariant, Color, PartPatch, Preset, Stroke, StrokeAlign,
        Theme, ThemeContext, ThemePatch, WidgetState as S,
    };
    const ID: &str = "chrome.status_bar.toggle";
    let magenta = Color::new(1.0, 0.0, 1.0, 1.0);
    let green = Color::new(0.0, 1.0, 0.0, 1.0);
    let flat = |state: S, stroke: Stroke| {
        ButtonRule::new()
            .variant(ButtonVariant::Flat)
            .states(state)
            .body(PartPatch::new().stroke(stroke))
    };
    let pen = |r: &native_theme::ResolvedTheme, state| {
        crate::demo::state_pen(&r.button.body(ButtonQuery::flat().with_state(state)))
    };
    let strokes = |harness: &Harness<'static, App>, rect| -> Vec<egui::Stroke> {
        frames_at(harness, rect).iter().map(|f| f.1).collect()
    };
    let magenta_pen = egui::Stroke::new(3.0, native_theme_egui::to_color32(magenta));

    let pressed =
        ThemePatch::new().button(flat(S::CHECKED | S::PRESSED, Stroke::uniform(3.0, magenta)));
    let breeze = Theme::preset(Preset::KdeBreeze)
        .with_patch(pressed.clone())
        .resolve(&ThemeContext::light());
    let focused = pen(&breeze, S::CHECKED | S::FOCUS_VISIBLE)
        .ok_or("kde-breeze states no checked focus outline for the flat button")?;
    assert_ne!(focused, magenta_pen, "the patch proves nothing");
    let (mut harness, _) = open_patched(Page::Basic, egui::Theme::Light, "kde-breeze", |_| {
        Some(pressed)
    })?;
    harness.run_steps(SETTLE);
    assert!(
        harness.state().side_panel_visible,
        "the side panel starts open"
    );
    harness.remove_cursor();
    harness.run_steps(3);
    tab_to_label(&mut harness, "Toggle Side Panel")?;
    harness.run_steps(4);
    let rect = element_rect(&harness, ID)?;
    assert_eq!(strokes(&harness, rect), [focused], "focused by a key");

    let monterey = ThemePatch::new()
        // a later rule is laid over an earlier one: the checked state's first
        .button(flat(S::CHECKED, Stroke::uniform(2.0, green)))
        .button(flat(S::CHECKED | S::HOVER, Stroke::uniform(4.0, green)))
        .button(flat(S::CHECKED | S::PRESSED, Stroke::uniform(3.0, magenta)));
    let stock = Theme::preset(Preset::MacosMonterey).resolve(&ThemeContext::light());
    assert_eq!(pen(&stock, S::FOCUS_VISIBLE), None);
    let mut probe = open_page_under(Page::Basic, egui::Theme::Light, "macos-monterey");
    probe.run_steps(SETTLE);
    let rect = element_rect(&probe, ID)?;
    let green = native_theme_egui::to_color32(green);
    for (point, down, want, what) in [
        (
            rect.center() + egui::vec2(0.0, -400.0),
            false,
            egui::Stroke::new(2.0, green),
            "at rest",
        ),
        (
            rect.center(),
            false,
            egui::Stroke::new(4.0, green),
            "hovered",
        ),
        (rect.center(), true, magenta_pen, "pressed"),
    ] {
        let held = held_at("macos-monterey", Some(&monterey), point, down)?;
        assert!(
            held.state().side_panel_visible,
            "{what}: the panel stays open"
        );
        assert_eq!(strokes(&held, rect), [want], "{what}");
    }

    let half = Color::new(0.0, 0.0, 0.0, 0.5);
    let inside = ThemePatch::new().button(flat(
        S::CHECKED,
        Stroke::uniform_aligned(1.0, half, StrokeAlign::Inside),
    ));
    let held = held_at(
        "kde-breeze",
        Some(&inside),
        rect.center() + egui::vec2(0.0, -400.0),
        false,
    )?;
    let rect = element_rect(&held, ID)?;
    let [(fill, stroke)] = frames_at(&held, rect)[..] else {
        return Err(format!("the toggle's frame: {:?}", frames_at(&held, rect)));
    };
    assert_eq!(
        stroke,
        egui::Stroke::new(1.0, fill.blend(native_theme_egui::to_color32(half))),
        "a translucent pen laid inside"
    );
    Ok(())
}

/// N26: the open side-panel toggle under kde-breeze light, which states the flat button's
/// checked fill and a pressed checked one of its own (`(CHECKED | PRESSED; variant=Flat)`, the
/// accent at 0.30), is filled pressed in the pressed one and hovered in `(CHECKED | HOVER;
/// variant=Flat)`'s, the theme's answer for each state the widgets crate's flat button asks
/// (`(CHECKED | HOVER | PRESSED)` pressed, `Look::of`), not in the resting checked fill in every
/// state.
#[test]
fn the_open_toggle_is_filled_in_its_hovered_and_pressed_checked_fills() -> Result<(), String> {
    use native_theme::{ButtonQuery, WidgetState as S};
    const ID: &str = "chrome.status_bar.toggle";
    let mut probe = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    probe.run_steps(SETTLE);
    assert!(
        probe.state().side_panel_visible,
        "the side panel starts open"
    );
    let rect = element_rect(&probe, ID)?;
    let r = probe
        .state()
        .atlas
        .resolved(egui::Theme::Light)
        .ok_or("no 0.8.0 theme is installed")?;
    let fill =
        |state| crate::demo::drawn_fill(&r.button.body(ButtonQuery::flat().with_state(state)));
    let rest =
        crate::demo::drawn_state_fill(&r.button.body(ButtonQuery::flat().with_state(S::CHECKED)))
            .ok_or("kde-breeze states no checked flat fill")?;
    let pressed = fill(S::CHECKED | S::HOVER | S::PRESSED).ok_or("no pressed checked flat fill")?;
    let hovered = fill(S::CHECKED | S::HOVER).ok_or("no hovered checked flat fill")?;
    assert_ne!(
        rest, pressed,
        "the resting and pressed checked fills are one, so this proves nothing"
    );
    for (press, want, what) in [(false, hovered, "hovered"), (true, pressed, "pressed")] {
        let held = held_at("kde-breeze", None, rect.center(), press)?;
        assert!(
            held.state().side_panel_visible,
            "{what}: the panel stays open"
        );
        let fills: Vec<egui::Color32> = frames_at(&held, rect).iter().map(|f| f.0).collect();
        assert_eq!(fills, [want], "{what}");
    }
    Ok(())
}

/// The Basic page's "On" toggle, the widgets crate's push button while on, takes the checked fill
/// and label of the state of its previous response (`native_theme_egui_widgets::button::Button`,
/// brief-W3 "Settled"): under a patch stating `button.body(CHECKED)`'s fill and label and the
/// `(CHECKED | HOVER)` and `(CHECKED | PRESSED)` ones, each its own, the pressed toggle is painted
/// in the pressed pair, the theme's answer for `(CHECKED | HOVER | PRESSED)` the widget asks, and
/// the hovered one in the hovered pair; under a patch stating only `(PRESSED)`'s fill and label,
/// the toggle keeps egui's own selected look pressed too, the suggested-action button's beside it
/// (rule 0a).
#[test]
fn the_toggle_that_is_on_takes_the_checked_fill_of_its_state() -> Result<(), String> {
    use crate::pages::basic::{ToggleOn, toggle_on_at};
    use native_theme::{
        ButtonQuery, ButtonRule, Color, Paint, PartPatch, Preset, TextPatch, Theme, ThemeContext,
        ThemePatch, WidgetState as S,
    };
    use native_theme_egui::to_color32;
    let [on, hover, press] = [
        Color::new(1.0, 0.0, 1.0, 1.0),
        Color::new(0.0, 0.0, 1.0, 1.0),
        Color::new(1.0, 1.0, 0.0, 1.0),
    ];
    let rule = |state: S, colour: Color| {
        ButtonRule::new()
            .states(state)
            .body(PartPatch::new().fill(Paint::Solid(colour)))
            .label(TextPatch::new().color(colour))
    };
    let patch = ThemePatch::new()
        .button(rule(S::CHECKED, on))
        .button(rule(S::CHECKED | S::HOVER, hover))
        .button(rule(S::CHECKED | S::PRESSED, press));
    let (key, _) = unchecked_preset()?;
    let preset = Preset::ALL
        .iter()
        .find(|p| p.as_str() == key)
        .ok_or("the preset is not bundled")?;
    let r = Theme::preset(*preset)
        .with_patch(patch.clone())
        .resolve(&ThemeContext::light());
    let checked = ButtonQuery::new(S::CHECKED);
    let pair = |c: Color| ToggleOn {
        fill: Some(to_color32(c)),
        text: Some(to_color32(c)),
    };
    assert_eq!(toggle_on_at(Some(&r), checked), pair(on));
    let none = ToggleOn {
        fill: None,
        text: None,
    };
    assert_eq!(toggle_on_at(None, checked), none);
    const ID: &str = "basic.buttons.toggle_on";
    // the toggle's fill and label as `harness` paints them
    let painted = |harness: &Harness<'static, App>, rect| -> Result<ToggleOn, String> {
        let [(fill, _)] = frames_at(harness, rect)[..] else {
            return Err(format!(
                "the toggle's frame: {:?}",
                frames_at(harness, rect)
            ));
        };
        Ok(ToggleOn {
            fill: Some(fill),
            text: painted_label_colour(harness, "On", ID),
        })
    };

    let mut probe = open_page_under(Page::Basic, egui::Theme::Light, key);
    probe.run_steps(SETTLE);
    let rect = element_rect(&probe, ID)?;
    let away = rect.center() + egui::vec2(0.0, 400.0);
    for (point, down, want, what) in [
        (away, false, on, "at rest"),
        (rect.center(), false, hover, "hovered"),
        (rect.center(), true, press, "pressed"),
    ] {
        let held = held_at(key, Some(&patch), point, down)?;
        assert_eq!(painted(&held, rect)?, pair(want), "{what}");
    }
    let pressed_only = ThemePatch::new().button(rule(S::PRESSED, press));
    for (point, down, what) in [
        (away, false, "at rest"),
        (rect.center(), false, "hovered"),
        (rect.center(), true, "pressed"),
    ] {
        let held = held_at(key, Some(&pressed_only), point, down)?;
        let (fill, text) = button_paint(
            &held,
            "button (suggested action)",
            "Primary",
            "basic.buttons.primary",
        )?;
        let own = ToggleOn {
            fill: Some(fill),
            text: Some(text),
        };
        assert_ne!(
            own.fill,
            Some(to_color32(press)),
            "{what}: the patch proves nothing"
        );
        assert_eq!(
            painted(&held, rect)?,
            own,
            "{what}, a rule for PRESSED alone"
        );
    }
    Ok(())
}

/// N6's wiring: the status bar loads the side-panel toggle's freedesktop icon in the colour the
/// theme states for the flat button's icon in the state it is in (`button.icon(CHECKED;
/// variant=Flat).color` while open, `(NONE; variant=Flat)` while closed, patched in), its icon
/// cache key tinted in it. The icon theme is a fixture in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_toggles_icon_is_loaded_in_the_stated_flat_icon_colour() -> Result<(), String> {
    use crate::demo::IconLoad;
    use native_theme::{ButtonRule, ButtonVariant, Color, IconPatch, ThemePatch, WidgetState};
    const NAME: &str = "tests::the_toggles_icon_is_loaded_in_the_stated_flat_icon_colour";
    if native_theme_test_fixtures::in_child() {
        let [on, off] = [
            Color::new(1.0, 0.0, 1.0, 1.0),
            Color::new(0.0, 1.0, 0.0, 1.0),
        ];
        let rule = |state: WidgetState, colour: Color| {
            ButtonRule::new()
                .variant(ButtonVariant::Flat)
                .states(state)
                .icon(IconPatch::new().color(colour))
        };
        let patch = ThemePatch::new()
            .button(rule(WidgetState::NONE, off))
            .button(rule(WidgetState::CHECKED, on));
        let mut harness = open(
            egui::Theme::Light,
            cli(&[
                ("--theme", TEST_PRESET),
                ("--variant", "light"),
                ("--icon-set", "named"),
            ]),
        );
        let patched = harness.state().atlas.patched(&patch)?;
        let ctx = harness.ctx.clone();
        harness.state_mut().adopt_pair(&ctx, patched);
        // The toggle's icon keys loaded since `from`, the last one.
        let last_toggle = |harness: &Harness<'_, App>, from: usize| {
            icon_loads_since(harness, from)
                .into_iter()
                .filter_map(|load| match load {
                    IconLoad::Named(key) if format!("{key:?}").contains("panel-left") => Some(key),
                    _ => None,
                })
                .next_back()
        };
        let from = harness.state().icon_cache.loads.len();
        harness.run_steps(4);
        assert!(
            harness.state().side_panel_visible,
            "the side panel starts open"
        );
        let open_key = last_toggle(&harness, from).ok_or("the open toggle loads no icon")?;
        let on = native_theme_egui::to_color32(on);
        assert_eq!(open_key.clone().tint(on), open_key, "open: tinted {on:?}");
        let from = harness.state().icon_cache.loads.len();
        harness.state_mut().side_panel_visible = false;
        harness.run_steps(4);
        let closed_key = last_toggle(&harness, from).ok_or("the closed toggle loads no icon")?;
        let off = native_theme_egui::to_color32(off);
        assert_eq!(
            closed_key.clone().tint(off),
            closed_key,
            "closed: tinted {off:?}"
        );
        return Ok(());
    }
    const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
    let child = native_theme_test_fixtures::Child {
        desktop: "sway",
        icon_theme: None,
    };
    native_theme_test_fixtures::run(NAME, child, |icons| {
        native_theme_test_fixtures::write_scalable_theme(
            icons,
            "named",
            &[
                ("utilities-terminal", SVG),
                ("object-rotate-right", SVG),
                ("sidebar-show", SVG),
            ],
        )
    })
    .map_err(|e| e.to_string())
}

/// The Pages menu's caret, a bundled Material icon, loads in `button.icon(NONE;
/// variant=Flat).color` where the theme states it (0.8.0 spec §10, rule 0), as the closed
/// side-panel toggle's icon does (`chrome::toggle_icon_colour`): kde-breeze light states none; with
/// that home patched to a mark, the caret is painted from the texture its key takes tinted in the
/// mark, a cache hit of the same key in the same context, so a caret loaded in any other colour
/// fails; with `button.icon(HOVER; variant=Flat).color` patched to another mark, the caret under
/// the pointer is painted from that mark's texture, in the state of the menu button's previous
/// response, as the toggle's icon is.
#[cfg(feature = "material-icons")]
#[test]
fn the_pages_menu_caret_loads_in_the_stated_flat_icon_colour() -> Result<(), String> {
    use native_theme::icons::IconRole;
    use native_theme::{ButtonRule, ButtonVariant, Color, IconPatch, ThemePatch, WidgetState};
    use native_theme_egui::icons::{IconKey, custom_icon_to_image};
    const ID: &str = "chrome.page_tabs.menu.icon";
    // The textures painted inside the caret's place.
    let painted = |harness: &Harness<'_, App>| -> Vec<egui::TextureId> {
        let place = place_of(harness, ID);
        harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) if place.expand(1.0).contains_rect(r.rect) => {
                    r.brush.as_ref().map(|b| b.fill_texture_id)
                }
                _ => None,
            })
            .collect()
    };
    // The texture of the caret loaded in `colour` as the page tabs load it (`demo::role_image`
    // in `demo::loaded_in`), at `icons.sizes.small`, from the chosen set and theme, as egui
    // paints it: at the pixel size of its square (egui-0.37.0 src/widgets/image.rs,
    // Image::paint_at).
    let loaded_in = |harness: &Harness<'_, App>, colour| -> Result<egui::TextureId, String> {
        let app = harness.state();
        let r = app.atlas.shown(&harness.ctx).ok_or("no 0.8.0 theme")?;
        let size = r.icons.sizes.small.ok_or("no small icon size")?;
        let (set, icon_theme) = app.chosen_icons();
        let role = IconRole::NavDown;
        let mut key = IconKey::role(role, set).size(size).tint(colour);
        if let Some(name) = icon_theme.as_deref() {
            key = key.icon_theme(name);
        }
        let image =
            custom_icon_to_image(&harness.ctx, &role, &key).ok_or("the set has no caret")?;
        let side = (harness.ctx.pixels_per_point() * size).round() as u32;
        let hint = egui::SizeHint::Size {
            width: side,
            height: side,
            maintain_aspect_ratio: false,
        };
        let source = image.source(&harness.ctx).clone();
        match source.load(&harness.ctx, egui::TextureOptions::default(), hint) {
            Ok(egui::load::TexturePoll::Ready { texture }) => Ok(texture.id),
            Ok(egui::load::TexturePoll::Pending { .. }) => {
                Err("the caret is still loading".to_owned())
            }
            Err(error) => Err(format!("the caret is not loaded: {error}")),
        }
    };
    let settle = |harness: &mut Harness<'static, App>| {
        harness.state_mut().settings.icon = IconSetChoice::Material;
        harness.run_steps(SETTLE);
        harness.remove_cursor();
        harness.run_steps(3);
    };
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    settle(&mut harness);
    let stock = harness
        .state()
        .atlas
        .shown(&harness.ctx)
        .cloned()
        .ok_or("kde-breeze: no 0.8.0 theme installed")?;
    assert_eq!(
        crate::chrome::toggle_icon_colour(Some(&stock), false, (false, false)),
        None,
        "kde-breeze light states a flat icon colour at rest, so this test proves nothing"
    );
    let before = painted(&harness);
    let mark = Color::from_srgb8(0x9b, 0x57, 0x13, 0xff);
    let hover_mark = Color::from_srgb8(0x13, 0x57, 0x9b, 0xff);
    let rule = |state, colour| {
        ButtonRule::new()
            .variant(ButtonVariant::Flat)
            .states(state)
            .icon(IconPatch::new().color(colour))
    };
    let patch = ThemePatch::new()
        .button(rule(WidgetState::NONE, mark))
        .button(rule(WidgetState::HOVER, hover_mark));
    let pair = harness.state().atlas.clone().patched(&patch)?;
    let ctx = harness.ctx.clone();
    harness.state_mut().adopt_pair(&ctx, pair);
    harness.run_steps(4);
    settle(&mut harness);
    let marked = loaded_in(&harness, egui::Color32::from_rgb(0x9b, 0x57, 0x13))?;
    assert_ne!(
        before,
        [marked],
        "the stock caret is painted from the mark's texture, so this test proves nothing"
    );
    assert_eq!(
        painted(&harness),
        [marked],
        "the caret is not loaded in the patched button.icon(NONE; variant=Flat).color"
    );
    let hovered = loaded_in(&harness, egui::Color32::from_rgb(0x13, 0x57, 0x9b))?;
    assert_ne!(hovered, marked, "the two marks load one texture");
    let pos = place_of(&harness, ID).center();
    harness.hover_at(pos);
    harness.run_steps(SETTLE);
    assert_eq!(
        painted(&harness),
        [hovered],
        "the caret under the pointer is not loaded in the patched \
         button.icon(HOVER; variant=Flat).color"
    );
    Ok(())
}

/// The On toggle and the edit switch treat a checked fill egui cannot paint by one rule (0.8.0 spec
/// §10, rule 0, per property; rule 4): under macos-tahoe light, which states the checked fills
/// at rest, hovered and pressed for both, a `(CHECKED | HOVER)` fill patched to layers that are
/// all gradients leaves the hovered one at the fill stated for `CHECKED` alone, that colour
/// alone, and each label as before (the widgets crate's button,
/// `native_theme_egui_widgets::button::Button`). Pressed, the widget asks `(CHECKED | HOVER |
/// PRESSED)`, which that rule, laid last, answers too: the fill stated for `CHECKED` alone there
/// as well, the label as before.
#[test]
fn a_checked_fill_egui_cannot_paint_leaves_the_other_checked_values() -> Result<(), String> {
    use crate::pages::basic::{edit_look, toggle_on_at};
    use native_theme::{
        ButtonQuery, ButtonRule, Color, GradientStop, Paint, PaintLayer, PartPatch, Preset, Theme,
        ThemeContext, ThemePatch, ToolbarRule, WidgetState as S,
    };
    let gradient = Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 90.0,
        stops: std::sync::Arc::from(vec![
            GradientStop {
                offset: 0.0,
                color: Color::new(0.1, 0.2, 0.9, 1.0),
            },
            GradientStop {
                offset: 1.0,
                color: Color::TRANSPARENT,
            },
        ]),
        blend: Default::default(),
    }]);
    let ctx = ThemeContext::light();
    let stock = Theme::preset(Preset::MacosTahoe).resolve(&ctx);
    let patch = ThemePatch::new()
        .button(
            ButtonRule::new()
                .states(S::CHECKED | S::HOVER)
                .body(PartPatch::new().fill(gradient.clone())),
        )
        .toolbar(
            ToolbarRule::new()
                .states(S::CHECKED | S::HOVER)
                .button(PartPatch::new().fill(gradient)),
        );
    let on = ButtonQuery::new(S::CHECKED);
    let toggle_at = |state: S| toggle_on_at(Some(&stock), on.with_state(state));
    let pressed = S::HOVER | S::PRESSED;
    let (toggle_rest, toggle_pressed) = (toggle_at(S::NONE), toggle_at(pressed));
    let tool_fill = |state: S| crate::demo::drawn_fill(&stock.toolbar.button(S::CHECKED | state));
    let (edit_rest, edit_pressed) = (edit_look(Some(&stock)).fill, tool_fill(pressed));
    if toggle_rest.fill.is_none()
        || toggle_rest.fill == toggle_pressed.fill
        || edit_rest.is_none()
        || edit_rest == edit_pressed
    {
        return Err("macos-tahoe no longer states its checked fills apart".to_owned());
    }
    let patched = Theme::preset(Preset::MacosTahoe)
        .with_patch(patch.clone())
        .resolve(&ctx);
    let gradient_at = |state: S| {
        native_theme_egui::fill_of(&patched.button.body(on.with_state(state)), "a test").is_err()
            && native_theme_egui::fill_of(&patched.toolbar.button(S::CHECKED | state), "a test")
                .is_err()
    };
    if !gradient_at(S::HOVER) || !gradient_at(pressed) {
        return Err("the patch no longer answers the hovered and the pressed state".to_owned());
    }
    let mut probe = open_page_under(Page::Basic, egui::Theme::Light, "macos-tahoe");
    probe.run_steps(SETTLE);
    for (id, rest, label) in [
        ("basic.buttons.toggle_on", toggle_rest.fill, "On"),
        ("basic.icons.edit", edit_rest, "Edit"),
    ] {
        let rect = element_rect(&probe, id)?;
        for (press, what) in [(false, "hovered"), (true, "pressed")] {
            let held = held_at("macos-tahoe", Some(&patch), rect.center(), press)?;
            let fills: Vec<Option<egui::Color32>> =
                frames_at(&held, rect).iter().map(|f| Some(f.0)).collect();
            assert_eq!(fills, [rest], "{id} {what}");
            let before = held_at("macos-tahoe", None, rect.center(), press)?;
            assert_eq!(
                painted_label_colour(&held, label, id),
                painted_label_colour(&before, label, id),
                "{id} {what}: the label"
            );
        }
    }
    Ok(())
}
