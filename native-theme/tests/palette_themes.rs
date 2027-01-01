//! Each bundled palette over each preset, in the palette's own scheme
//! (docs/todo.md, backlog 3649). These themes have no snapshot: with the
//! environment variable [`FOLDER`] naming a folder, the test writes each there
//! as `<preset>+<palette>.json`, in a snapshot's form, and in an inactive
//! window as `<preset>+<palette>.inactive.json`, with each preset's own
//! `<preset>.<scheme>.inactive.json` beside them, and
//! `scripts/check_contrast.py --palettes` reads them.

use std::path::{Path, PathBuf};

use native_theme::{
    Color, ListQuery, Paint, Palette, Preset, ResolvedTheme, Scheme, StatusKind, StatusQuery,
    Stroke, Theme, ThemeContext, WidgetState,
};

/// A test's result.
type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The environment variable that names the folder the themes are written to.
const FOLDER: &str = "NATIVE_THEME_PALETTE_THEMES";

/// Writes `theme` to `folder` as `<name>.json`.
fn write(folder: &Path, name: &str, theme: &ResolvedTheme) -> TestResult {
    let mut text = serde_json::to_string_pretty(theme)?;
    text.push('\n');
    std::fs::write(folder.join(format!("{name}.json")), text)?;
    Ok(())
}

/// Without the lock a dark palette would be laid over the light scheme of the
/// context, and the contrasts read from these files would be of a theme no
/// application shows.
#[test]
fn each_palette_over_each_preset() -> TestResult {
    let folder = std::env::var_os(FOLDER).map(PathBuf::from);
    if let Some(folder) = &folder {
        std::fs::create_dir_all(folder)?;
        for (scheme, context) in [
            ("light", ThemeContext::light()),
            ("dark", ThemeContext::dark()),
        ] {
            let inactive = context.with_window_active(false);
            for preset in Preset::ALL {
                let name = format!("{}.{scheme}.inactive", preset.as_str());
                write(folder, &name, &Theme::preset(*preset).resolve(&inactive))?;
            }
        }
    }
    assert_eq!(Palette::BUNDLED_NAMES.len(), 15, "the bundled palettes");
    for name in Palette::BUNDLED_NAMES {
        let palette = Palette::from_name(name).ok_or("a bundled name without a palette")?;
        let scheme = palette.scheme;
        let other = match scheme {
            Scheme::Light => ThemeContext::dark(),
            Scheme::Dark => ThemeContext::light(),
        };
        for preset in Preset::ALL {
            let over = format!("{}+{name}", preset.as_str());
            let custom = Theme::preset(*preset).with_palette(palette.clone());
            let theme = custom.resolve(&other);
            assert_eq!(theme.context.scheme, scheme, "{over}");
            assert_eq!(theme.name, palette.name, "{over}");
            if let Some(folder) = &folder {
                write(folder, &over, &theme)?;
                let inactive = custom.resolve(&other.clone().with_window_active(false));
                write(folder, &format!("{over}.inactive"), &inactive)?;
            }
        }
    }
    Ok(())
}

/// The fill and the text of each status role.
fn statuses(theme: &ResolvedTheme) -> [(&'static str, Color, Color); 4] {
    let colors = &theme.colors;
    [
        ("error", colors.error.fill, colors.error.foreground),
        ("warning", colors.warning.fill, colors.warning.foreground),
        ("success", colors.success.fill, colors.success.foreground),
        ("info", colors.info.fill, colors.info.foreground),
    ]
}

/// No palette has a text for its status colours. The crate's choice on them
/// has the contrast WCAG 2.2 asks of a text of normal size (SC 1.4.3, 4.5),
/// and is the preset's own text where that has it. Kept always, white would
/// stand on Catppuccin Frappé's teal at 1.92. (Material's own text is its
/// scheme of the palette's accent, so it is not compared.)
#[test]
fn a_status_text_is_readable_on_every_palette_s_colour() -> TestResult {
    for name in Palette::BUNDLED_NAMES {
        let palette = Palette::from_name(name).ok_or("a bundled name without a palette")?;
        let ctx = ThemeContext::default().with_scheme(palette.scheme);
        for preset in Preset::ALL {
            let plain = Theme::preset(*preset).resolve(&ctx);
            let theme = Theme::preset(*preset)
                .with_palette(palette.clone())
                .resolve(&ctx);
            for ((role, fill, text), (_, _, own)) in
                statuses(&theme).into_iter().zip(statuses(&plain))
            {
                let over = format!("{}+{name} {role}", preset.as_str());
                let fill = fill.composite_over(palette.window_bg);
                let contrast = |text: Color| text.composite_over(fill).contrast_ratio(fill);
                let ratio = contrast(text);
                assert!(ratio >= 4.5, "{over}: {ratio}");
                if *preset != Preset::Material3 && contrast(own) >= 4.5 {
                    assert_eq!(text, own, "{over}");
                }
            }
        }
    }
    Ok(())
}

/// An explicit accent over a palette is the informational fill on Windows and
/// GNOME. Its text there is chosen as on the palette's own colour: white would
/// stand on this yellow at 1.67.
#[test]
fn an_information_text_is_readable_on_an_explicit_accent() -> TestResult {
    for name in Palette::BUNDLED_NAMES {
        let palette = Palette::from_name(name).ok_or("a bundled name without a palette")?;
        let ctx = ThemeContext::default().with_scheme(palette.scheme);
        for preset in Preset::ALL {
            let theme = Theme::preset(*preset)
                .with_palette(palette.clone())
                .with_accent(Color::from_srgb8(0xf5, 0xc2, 0x11, 0xff))
                .resolve(&ctx);
            let info = theme.colors.info;
            let fill = info.fill.composite_over(palette.window_bg);
            let ratio = info.foreground.composite_over(fill).contrast_ratio(fill);
            assert!(ratio >= 4.5, "{}+{name}: {ratio}", preset.as_str());
        }
    }
    Ok(())
}

/// Kirigami moves a badge's text towards its fill through the colours between
/// the two: over Tokyo Night Day's warning that would be a light blue at 1.56.
#[test]
fn a_kde_badge_s_text_is_readable_on_every_palette() -> TestResult {
    for name in Palette::BUNDLED_NAMES {
        let palette = Palette::from_name(name).ok_or("a bundled name without a palette")?;
        let ctx = ThemeContext::default().with_scheme(palette.scheme);
        let window = palette.window_bg;
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_palette(palette)
            .resolve(&ctx);
        for kind in [
            StatusKind::Error,
            StatusKind::Warning,
            StatusKind::Success,
            StatusKind::Information,
        ] {
            let query = StatusQuery::from(kind);
            let fill = solid(&theme.badge.container(query).fill)
                .ok_or("a badge without a fill")?
                .composite_over(window);
            let ratio = theme.badge.label(query).color.contrast_ratio(fill);
            assert!(ratio >= 4.5, "{name} {kind:?}: {ratio}");
        }
    }
    Ok(())
}

/// The shades libadwaita and Kirigami give a link of the palette's link are
/// readable on every palette or are not drawn: Kirigami's pressed one, half
/// as light, would stand on Dracula's window at 1.33.
#[test]
fn a_link_s_shade_is_readable_or_the_palette_s_link() -> TestResult {
    for name in Palette::BUNDLED_NAMES {
        let palette = Palette::from_name(name).ok_or("a bundled name without a palette")?;
        let ctx = ThemeContext::default().with_scheme(palette.scheme);
        for preset in [Preset::Adwaita, Preset::KdeBreeze, Preset::Windows11] {
            let theme = Theme::preset(preset)
                .with_palette(palette.clone())
                .resolve(&ctx);
            for state in [
                WidgetState::HOVER,
                WidgetState::PRESSED,
                WidgetState::VISITED,
            ] {
                let text = theme.link.label(state).color;
                let least = [palette.window_bg, palette.view_bg]
                    .map(|ground| text.contrast_ratio(ground))
                    .into_iter()
                    .fold(f32::INFINITY, f32::min);
                assert!(
                    least >= 4.5 || text == palette.link,
                    "{}+{name} {state:?}: {least}",
                    preset.as_str()
                );
            }
        }
    }
    Ok(())
}

/// The colour of a fill of one colour.
fn solid(fill: &Paint) -> Option<Color> {
    match fill {
        Paint::Solid(color) => Some(*color),
        _ => None,
    }
}

/// On Windows a flyout's ground is the palette's `surface_bg` inside its
/// `border`, and by one of the two it stands apart from the window.
#[test]
fn a_windows_flyout_stands_apart_from_every_palette_s_window() -> TestResult {
    for name in Palette::BUNDLED_NAMES {
        let palette = Palette::from_name(name).ok_or("a bundled name without a palette")?;
        let ctx = ThemeContext::default().with_scheme(palette.scheme);
        let window = palette.window_bg;
        let theme = Theme::preset(Preset::Windows11)
            .with_palette(palette.clone())
            .resolve(&ctx);
        for (part, panel) in [
            ("menu", theme.menu.panel(WidgetState::NONE)),
            ("drop-down list", theme.combo_box.list(WidgetState::NONE)),
            ("popover", theme.popover.panel.clone()),
        ] {
            let line = match panel.stroke {
                Stroke::Uniform { width, color, .. } if width > 0.0 => Some(color),
                _ => None,
            };
            let ground = solid(&panel.fill);
            assert_eq!(ground, Some(palette.surface_bg), "{name}: the {part}");
            assert_eq!(line, Some(palette.border), "{name}: the {part}'s line");
            assert!(
                ground != Some(window) || line != Some(window),
                "{name}: the {part} is the window's colour, {window:?}"
            );
        }
    }
    Ok(())
}

/// On Windows the layers of a row's states keep WinUI's order on every
/// palette: pressed is fainter than hovered, selected as strong as hovered,
/// and each is another colour than the ground.
#[test]
fn a_windows_row_s_states_stay_apart_on_every_palette() -> TestResult {
    let states = [
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::SELECTED,
    ];
    for name in Palette::BUNDLED_NAMES {
        let palette = Palette::from_name(name).ok_or("a bundled name without a palette")?;
        let ctx = ThemeContext::default().with_scheme(palette.scheme);
        let theme = Theme::preset(Preset::Windows11)
            .with_palette(palette.clone())
            .resolve(&ctx);
        for (part, ground, fills) in [
            (
                "list row",
                palette.view_bg,
                states.map(|state| theme.list.highlight(ListQuery::new(state)).fill),
            ),
            (
                "drop-down row",
                palette.surface_bg,
                states.map(|state| theme.combo_box.item(state).fill),
            ),
            (
                "side bar item",
                palette.sidebar_bg,
                states.map(|state| theme.sidebar.item(state).fill),
            ),
        ] {
            let [hover, pressed, selected] = fills.map(|fill| {
                solid(&fill).map(|fill| fill.composite_over(ground).contrast_ratio(ground))
            });
            let over = format!("{name}: {part}: {hover:?} {pressed:?} {selected:?}");
            assert!(pressed > Some(1.0), "{over}");
            assert!(hover > pressed, "{over}");
            assert_eq!(hover, selected, "{over}");
        }
    }
    Ok(())
}

/// How far the fill `fill` takes `ground` from itself, in 8-bit steps of the
/// channel it changes the most.
fn step(fill: Color, ground: Color) -> f32 {
    let on = fill.composite_over(ground);
    [on.r - ground.r, on.g - ground.g, on.b - ground.b]
        .into_iter()
        .fold(0.0, |most: f32, part| most.max(part.abs()))
        * 255.0
}

/// On Windows a control's fill is a layer over the palette's window at
/// WinUI's alpha: `surface_bg` in light, `foreground` in dark. On every
/// palette it is seen at rest, its states stand in WinUI's order (in light
/// fainter from rest to hovered to pressed, which a disabled one equals; in
/// dark hovered, rest, disabled, pressed from the strongest on), and a field
/// is another colour at rest than focused. A check box, whose fill at rest is
/// hardly seen in WinUI either, has its line there.
#[test]
fn a_windows_control_s_states_stay_apart_on_every_palette() -> TestResult {
    for name in Palette::BUNDLED_NAMES {
        let palette = Palette::from_name(name).ok_or("a bundled name without a palette")?;
        let ctx = ThemeContext::default().with_scheme(palette.scheme);
        let window = palette.window_bg;
        let theme = Theme::preset(Preset::Windows11)
            .with_palette(palette.clone())
            .resolve(&ctx);
        let steps = [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::DISABLED,
        ]
        .map(|state| solid(&theme.button.body(state).fill).map(|fill| step(fill, window)));
        let [rest, hover, pressed, disabled] = steps;
        let over = format!("{name}: {steps:?}");
        assert!(pressed > Some(2.0), "{over}");
        match palette.scheme {
            Scheme::Light => {
                assert!(rest > hover && hover > pressed, "{over}");
                assert_eq!(pressed, disabled, "{over}");
            }
            Scheme::Dark => {
                assert!(hover > rest && rest > disabled, "{over}");
                assert!(disabled > pressed, "{over}");
            }
        }
        let field = |state| solid(&theme.input.field(state).fill);
        let [rest, focused] = [WidgetState::NONE, WidgetState::FOCUSED]
            .map(|state| field(state).map(|fill| fill.composite_over(window)));
        let apart = rest.zip(focused).map(|(rest, focused)| step(rest, focused));
        assert!(apart > Some(2.0), "{name}: {apart:?}");

        let indicator = |state| solid(&theme.checkbox.indicator(state).fill);
        let [rest, hover, pressed] = [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED]
            .map(|state| indicator(state).map(|fill| step(fill, window)));
        let over = format!("{name}: {rest:?} {hover:?} {pressed:?}");
        assert!(rest < hover && hover < pressed, "{over}");
        let line = match theme.checkbox.indicator(WidgetState::NONE).stroke {
            Stroke::Uniform { width, color, .. } if width > 0.0 => Some(step(color, window)),
            _ => None,
        };
        assert!(line > Some(20.0), "{name}: {line:?}");
    }
    Ok(())
}

/// On Windows a message's ground is the palette's window as far towards the
/// kind's colour as WinUI's is. Its text reaches 4.5 there, or keeps the part
/// of its contrast on the window WinUI's text keeps. The two palettes whose
/// own text on their own window has 4.13 and 4.52 keep less: no tint leaves
/// them 4.5 (docs/contrast.toml has their pairs).
#[test]
fn a_windows_message_is_tinted_and_read_on_every_palette() -> TestResult {
    let kinds = [
        StatusKind::Error,
        StatusKind::Warning,
        StatusKind::Success,
        StatusKind::Information,
    ];
    let read = |theme: &ResolvedTheme, window: Color, text: Color| {
        kinds.map(|kind| {
            solid(&theme.message.container(kind).fill).map(|fill| {
                let ground = fill.composite_over(window);
                let on = |ground: Color| text.composite_over(ground).contrast_ratio(ground);
                (step(ground, window), on(ground), on(ground) / on(window))
            })
        })
    };
    for name in Palette::BUNDLED_NAMES {
        let palette = Palette::from_name(name).ok_or("a bundled name without a palette")?;
        let ctx = ThemeContext::default().with_scheme(palette.scheme);
        let plain = Theme::preset(Preset::Windows11).resolve(&ctx);
        let theme = Theme::preset(Preset::Windows11)
            .with_palette(palette.clone())
            .resolve(&ctx);
        let plain_window = plain
            .colors
            .window
            .background
            .ok_or("a window without a background")?;
        let own = read(&plain, plain_window, plain.typography.body.color);
        let got = read(&theme, palette.window_bg, palette.foreground);
        for ((kind, got), own) in kinds.into_iter().zip(got).zip(own) {
            let (apart, ratio, kept) = got.ok_or("a message without a ground")?;
            let (_, _, own_kept) = own.ok_or("a message without a ground")?;
            let over = format!("{name} {kind:?}: {apart} {ratio} {kept} {own_kept}");
            assert!(apart > 2.0, "{over}");
            if matches!(*name, "solarized-light" | "tokyo-night-day") {
                assert!(ratio > 3.0 && kept > 0.9, "{over}");
            } else {
                assert!(ratio >= 4.5 || kept >= own_kept, "{over}");
            }
        }
    }
    Ok(())
}

/// Without a palette each preset's status text is its own: libadwaita's, the
/// crate's default where KDE and macOS state none, and WinUI's.
#[test]
fn without_a_palette_the_status_texts_are_the_preset_s() {
    let white = [0xff, 0xff, 0xff, 0xff];
    let black_80 = [0, 0, 0, 0xcc];
    let black_e4 = [0, 0, 0, 0xe4];
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for preset in [
            Preset::Adwaita,
            Preset::KdeBreeze,
            Preset::MacosMonterey,
            Preset::MacosTahoe,
            Preset::MacosGoldenGate,
            Preset::Windows11,
        ] {
            let want = match (preset, ctx.scheme) {
                (Preset::Windows11, Scheme::Light) => [white; 4],
                (Preset::Windows11, Scheme::Dark) => [black_e4; 4],
                _ => [white, black_80, white, white],
            };
            let theme = Theme::preset(preset).resolve(&ctx);
            let got = statuses(&theme).map(|(_, _, text)| text.to_srgb8());
            assert_eq!(got, want, "{preset:?} {:?}", ctx.scheme);
        }
    }
}
