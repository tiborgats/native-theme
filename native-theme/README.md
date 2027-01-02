# native-theme

[![License: (MIT OR Apache-2.0 OR 0BSD) AND Apache-2.0 AND OFL-1.1 AND Unicode-3.0](https://img.shields.io/badge/license-%28MIT%20%7C%20Apache--2.0%20%7C%200BSD%29%20AND%20Apache--2.0%20AND%20OFL--1.1%20AND%20Unicode--3.0-blue.svg)](#license)

Cross-platform theme model for Rust GUI toolkits: semantic colour roles,
typography, icons, layout metrics, timings, motion tokens, focus ring, caret,
elevations, the shapes of the check marks and arrows, window chrome, and 34
widgets queried by state, variant, size, surface, position, or orientation.

[How it fits](#how-it-fits) · [Quick start](#quick-start) · [Core concepts](#core-concepts) · [Platform readers](#platform-readers) · [Common recipes](#common-recipes) · [Icon sets](#icon-sets) · [Feature flags](#feature-flags)

## What it does

`native-theme` builds any of **8 compiled platform presets** (`kde-breeze`,
`adwaita`, `windows-11`, `macos-monterey`, `macos-tahoe`, `macos-golden-gate`,
`material-3`, `ios-13`), optionally recoloured with one of **15 bundled
palettes**, reads the live OS theme from KDE Plasma, GNOME (`xdg-desktop-portal`), macOS, and
Windows, and resolves a `ResolvedTheme` for a given `ThemeContext` — reporting
every value the theme states and nothing it does not.

Theme switching in the connector showcase apps:

| gpui | iced | egui |
|---|---|---|
| ![gpui theme switching](../connectors/native-theme-gpui/docs/assets/theme-switching.gif "gpui") | ![Iced theme switching](../connectors/native-theme-iced/docs/assets/theme-switching.gif "iced") | ![egui theme switching](../connectors/native-theme-egui/docs/assets/theme-switching.gif "egui") |

## How it fits

Most applications add their GUI framework's connector crate instead of depending
on `native-theme` directly — each connector pulls `native-theme` in transitively
and re-exports it:

| Your GUI framework | Add this crate |
|---|---|
| [gpui](https://www.gpui.rs) | [`native-theme-gpui`](../connectors/native-theme-gpui/) |
| [iced](https://iced.rs) | [`native-theme-iced`](../connectors/native-theme-iced/) |
| [egui](https://www.egui.rs) | [`native-theme-egui`](../connectors/native-theme-egui/) |
| egui + extra theme-driven widgets (switch, segmented control, slider, …) | [`native-theme-egui-widgets`](../connectors/native-theme-egui-widgets/) alongside `native-theme-egui` |
| Building a new connector or reading theme data directly | `native-theme` (this crate) |

## Quick start

```toml
[dependencies]
native-theme = { version = "0.8", features = ["native"] }
```

Read the live OS theme (or the current platform's preset where it cannot be
read) and query its resolved tokens:

```rust,no_run
use native_theme::{Theme, WidgetState};

let theme = Theme::from_system_or_default();
let resolved = theme.resolve_current();                 // ResolvedTheme for the OS's context
let accent = resolved.colors.accent.fill;               // Color
let window = resolved.colors.window.background;         // Option<Color> (None if unstated)
let hovered = resolved.button.body(WidgetState::HOVER); // PartStyle
let is_dark = resolved.is_dark();
```

No feature flags are required to build bundled presets or palettes; enable
`native` (or an individual reader feature) for live OS reading. See
[Feature flags](#feature-flags).

## Core concepts

![Theme resolution pipeline: a Theme's layers (Preset, OS settings, palette and accent, patches and transforms) resolve with a ThemeContext into a ResolvedTheme of global tokens and 34 widgets](docs/assets/theme-pipeline.svg)

- **`Theme`** — a layered recipe evaluated only when resolved. Layers stack from
  lowest to highest priority: a `Preset`, optional OS settings
  (`Theme::from_system()`), an optional `Palette` (or light/dark pair), an
  explicit accent, `ThemePatch` overrides, and custom transforms. Construct one
  with `Theme::preset(…)`, `Theme::for_current_platform()`,
  `Theme::from_system()`, `Theme::from_system_with_preset(…)`,
  `Theme::from_system_or_default()`, or `Theme::from_toml(…)` (feature `toml`).
- **`ThemeContext`** — the rendering context a theme is resolved for: colour
  scheme (light/dark), contrast level, motion preference, reduced transparency,
  whether the application blurs what lies behind its panels, bold text, button
  shapes, differentiate without colour, window activity, text scale, reading
  direction, the display's scale, and on Linux whether X11 or Wayland draws the
  window. Build one with
  `ThemeContext::light()`, `::dark()`, and `.with_*` methods; a theme read
  from the OS carries the system's context via `Theme::context()`.
- **`ResolvedTheme`** — returned by `theme.resolve(&ctx)` (or
  `theme.resolve_current()`). Holds `colors`, `typography` (already scaled by
  `ctx.text_scale`), `icons`, `layout`, `timings`, `motion_tokens`,
  `focus_ring`, `caret`, `elevations`, `marks` (the check marks and arrows),
  `window`, and the 34 widgets.
- **Widget part queries** — stateful widgets are queried by state, variant,
  size, surface, position, or orientation:
  `resolved.button.body(WidgetState::HOVER)`,
  `resolved.checkbox.indicator(WidgetState::CHECKED | WidgetState::HOVER)`,
  `resolved.button.body(ButtonQuery::primary().pill().size(ControlSize::Large).state(WidgetState::HOVER))`.
  Each returned style (`PartStyle`, `TextStyle`, `IconStyle`) exposes `stated`
  (which properties the theme defines) and `from_state` (which came from a
  state-specific rule). Unstated properties are never invented — connectors keep
  their toolkit's default there.
- **`Preset`** — one of the 8 compiled platform presets (`Preset::ALL`,
  `Preset::detect()`, `Preset::from_name("kde-breeze")`, `as_str`,
  `display_name`). `material-3` and `ios-13` have no OS reader:
  `Preset::detect()` gives them on Android and iOS, and elsewhere an
  application chooses them. `material-3` works on any platform (its Material
  Symbols load with the `material-icons` feature), while `ios-13` uses SF
  Symbols, which load only on macOS: elsewhere, iOS included, its icons are
  `None` and never replaced by another set.
- **`Palette`** — 20 semantic colour slots that recolour any preset while
  preserving its geometry, fonts, and materials. Apply one palette across both
  schemes (`with_palette`), or separate light and dark palettes
  (`with_palettes`). The `palettes` feature (on by default) bundles 15 palettes
  (`Palette::BUNDLED_NAMES`, `Palette::from_name`, `Palette::catppuccin_mocha()`,
  etc.): Catppuccin (Latte, Frappé, Macchiato, Mocha), Dracula, Alucard, Nord,
  Solarized (Light, Dark), Tokyo Night and Tokyo Night Day, Gruvbox (Light,
  Dark), One Dark and One Light, each for one scheme. 0.7.2's community presets
  became these palettes; see the [CHANGELOG](../CHANGELOG.md).
- **`ThemePatch`** — sparse overrides applied to every resolved theme, in
  either scheme, after the preset's builder: corner/spacing scales, font
  families, colour roles, layout metrics, timings, marks, the caret, the window,
  widget part rules (appended after the preset's own), and custom tokens (`with_patch`, or `ThemePatch::from_toml` with feature
  `toml`).
- **`Error`** — unified error type for all fallible calls, categorized by
  `kind()` into `Platform`, `Parse`, `Validation`, or `Io`.

## Platform readers

`Theme::from_system()` reads live OS settings and overlays them onto the
platform's preset; anything the OS reader does not supply stays at the preset's
value.

| Platform | Feature | Reads | Preset |
|---|---|---|---|
| KDE Plasma | `kde` | `kdeglobals`, the colour scheme files, `kwinrc`'s window border size, `breezerc`'s animations and busy bars, `kcminputrc`'s pointer theme and size and fontconfig's hint style (plus portal accent when `portal` is enabled) | `kde-breeze` |
| GNOME, Budgie | `portal` | XDG Desktop Portal settings and `gsettings`: scheme, contrast, accent, fonts and how text is drawn, text scale, icon and pointer theme, title bar buttons, caret blink, double click and drag distance, scroll bars, animations | `adwaita` |
| macOS 11+ | `macos` | `NSColor` (light & dark appearances), `NSFont`, scroller style, accessibility options, full keyboard access, font smoothing | `macos-monterey` (< 26; measured on 14 and 15), `macos-tahoe` (26), `macos-golden-gate` (27+) |
| Windows | `windows` | `UISettings`, system metrics, the family of WinUI's text (its size is WinUI's 14 px, not the message font's), the caret's blink, two registry values (a submenu's delay, the accent on title bars) | `windows-11` |

Colour overrides from an OS reader apply only to the `(Scheme, Contrast)` they
were read for (KDE: the active scheme at normal contrast, and with Plasma's
automatic switch of global themes on, the other global theme's scheme with the
user's accent laid in; macOS: both
appearances, at the contrast level the system is in; Windows: the active scheme under high contrast and, with the accent
on title bars switched on, the title bar's in both schemes at normal contrast;
portal: none); other contexts use the preset's colours. On other Linux desktops,
`from_system()` returns `adwaita` with the detected scheme and motion
preference, and at the text scale of the desktop's own settings on Cinnamon
(`text-scaling-factor`), MATE and Xfce (their font resolution over 96). LXQt
has no setting that enlarges its programs' text, and none of the four has one
for high contrast. When a platform's reader
feature is disabled, `from_system()` returns `Error::FeatureDisabled` on KDE,
macOS and Windows — use `Theme::from_system_or_default()` to fall back cleanly
to the platform's preset — and on GNOME and Budgie `adwaita` with the detected
scheme and motion preference, with a diagnostic that the desktop's settings are
not read.

Use `Theme::from_system_with_preset(preset)` to apply live OS readings over a
different preset, and inspect `Theme::diagnostics()` for non-fatal fallbacks
(including an `"OS version"` diagnostic when running on an OS version outside
the preset's verified range, such as Windows 10 under `windows-11`).

On Linux, tell the theme what draws the window where your toolkit knows it:
`theme.context().clone().with_display_backend(DisplayBackend::X11)` (or
`Wayland`) is the context to resolve. X11's font size holds the system's text
scale already, so a window on X11, through Xwayland in a Wayland session too,
must not apply it again. Without the call the session's type decides.

The macOS presets state the opaque look of the menu, the popover, the dialog and
the title bar, the one macOS gives them under Reduce Transparency. An application
that blurs what lies behind them itself resolves
`theme.context().clone().with_backdrop_blur(true)` and gets their translucent
look, unless the user has Reduce Transparency on. Without such a blur that look
is wrong: the content behind a menu would be read through it.

## Common recipes

### Build a bundled preset

```rust
use native_theme::{Preset, Theme, ThemeContext};

let resolved = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
let accent = resolved.colors.accent.fill; // Color
```

### Recolour a preset with a palette

```rust
use native_theme::{Palette, Preset, Theme, ThemeContext};

// Single palette locks both schemes to its own (Mocha is dark).
let mocha = Theme::preset(Preset::MacosTahoe).with_palette(Palette::catppuccin_mocha());

// Light + dark pair follows the resolved ThemeContext scheme.
let adaptive = Theme::preset(Preset::Adwaita)
    .with_palettes(Palette::catppuccin_latte(), Palette::catppuccin_mocha());
let light = adaptive.resolve(&ThemeContext::light());
```

Named palette constructors require the default `palettes` feature.

### Layer user overrides with a patch

```rust
use native_theme::{
    ButtonRule, ButtonVariant, Color, Paint, PartPatch, Preset, Theme, ThemeContext,
    ThemePatch, WidgetState,
};

fn main() -> native_theme::Result<()> {
    let orange = Color::from_hex("#ff6600")?;
    let patch = ThemePatch::new()
        .corner_scale(1.25)
        .font_family("Inter")
        .button(
            ButtonRule::new()
                .variant(ButtonVariant::Primary)
                .states(WidgetState::HOVER)
                .body(PartPatch::new().fill(Paint::Solid(orange))),
        );
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_accent(orange)
        .with_patch(patch);
    let resolved = theme.resolve(&ThemeContext::light());
    Ok(())
}
```

### Set the size of the body text

Under `windows-11` text is WinUI's 14 px, where Win32's own controls have 12. A UI
font given as a system setting sets another size, which the body text and every
label of that size follow; paddings and least heights stay the preset's:

```rust,no_run
use native_theme::{FontSize, OsFont, Theme};

let theme = Theme::from_system_or_default();
let mut settings = theme.system_overrides().cloned().unwrap_or_default();
settings.ui_font.get_or_insert_with(OsFont::default).size = Some(FontSize::Px(12.0));
let theme = theme.with_system_overrides(settings);
```

Do it again on each theme read from the system. The user's text scale still
applies over the size given.

### Load a TOML theme file over live OS settings

With the `toml` feature, a theme file declares a base preset (`"auto"` resolves
to `Preset::detect()`), optional accent/palette, and patch sections. Because
parsing reads nothing from the OS, combine it with `Theme::from_system()` when
you want live system overrides underneath:

```rust,no_run
use native_theme::Theme;

fn main() -> native_theme::Result<()> {
    let file = Theme::from_toml(r##"
        name = "Orange"
        base = "auto"
        accent = "#ff6600"

        [metrics]
        corner_scale = 1.25
    "##)?;
    let system = Theme::from_system()?;
    let theme = file
        .with_context(system.context().clone())
        .with_system_overrides(system.system_overrides().cloned().unwrap_or_default());
    let resolved = theme.resolve_current();
    Ok(())
}
```

`ThemePatch::from_toml` parses patch sections alone (`[metrics]`, `[typography]`,
`[colors]`, `[layout]`, `[timings]`, `[caret]`, `[window]`, `[marks]`, `[widgets]`,
`[custom_colors]`, `[custom_metrics]`), and
`Palette::from_toml` parses a 20-slot palette. Unknown keys, non-finite numbers,
negative sizes, or opacity outside `0..=1` return `Error::InvalidTheme`.

### Cheap dark-mode check

```rust,no_run
use native_theme::detect::{detect_is_dark, system_is_dark};

// Cached: queries the OS once until detect::invalidate_caches().
if system_is_dark() {
    // …
}

// Uncached: queries the OS on every call (use when polling).
let dark_now = detect_is_dark();
```

### Watch for OS theme changes

With the `watch` feature:

```rust,no_run
use native_theme::watch::on_theme_change;

fn main() -> native_theme::Result<()> {
    let _subscription = on_theme_change(|_event| {
        // Runs on a background thread after clearing detection caches. The
        // event carries no theme: signal the UI thread to call
        // Theme::from_system() again.
    })?;
    Ok(())
}
```

Keep `_subscription` alive; dropping it stops the watcher.

Two systems report some settings to no watcher, or not surely: Windows the text
scale, the animation switch, the caret's blink time, the double-click time and a
few more, and macOS full keyboard access, font smoothing and the shapes of
toolbar buttons. `UnwatchedSettings` holds them (on the other platforms it holds
nothing). Read it before the first theme, keep it, and read it again each time
one of your windows is activated:

```rust,no_run
use native_theme::{Theme, watch::UnwatchedSettings};

/// The theme to apply on the activation of a window, if it may have changed.
fn on_window_activated(last: &mut UnwatchedSettings) -> native_theme::Result<Option<Theme>> {
    let now = UnwatchedSettings::read();
    if now == *last {
        return Ok(None);
    }
    *last = now;
    native_theme::detect::invalidate_caches();
    Theme::from_system().map(Some)
}
```

On Windows a toolkit gives a window's title bar the system's scheme. An
application that shows a scheme of its own gives it that one with
`native_theme::set_title_bar_scheme(window_handle, scheme)`, again after each
theme change and each activation.

On a Linux desktop without a reader the watcher needs the `portal` feature. On
Cinnamon, MATE and Xfce it also keeps the desktop's own tool running
(`gsettings monitor`, `xfconf-query -m`) until the subscription is dropped or
the program ends, as the portal does not forward their text scale.

## Icon sets

| Material spinner | Lucide spinner |
|---|---|
| ![Material spinner](docs/assets/spinner-material.gif "Material spinner") | ![Lucide spinner](docs/assets/spinner-lucide.gif "Lucide spinner") |

Semantic `IconRole` variants load through typed per-set loaders. Each loader
requires its matching feature (and returns `None` without it):
`MaterialLoader` (`material-icons`), `LucideLoader` (`lucide-icons`), and the
platform loaders (`system-icons`, which also enables `material-icons`):
`FreedesktopLoader` (Linux), `SfSymbolsLoader` (macOS), and `SegoeFluentLoader`
(Windows). `resolved.icons` reports the resolved theme's icon set, freedesktop
theme name, and standard sizes (`icons.sizes`). `FreedesktopLoader` loads SVG
and PNG files: an icon a theme has only as `.xpm` is not found. Breeze has
none: breeze-icons 6.33.0 ships only SVG files. With
`FreedesktopLoader::scheme_colors(IconColors::from_theme(&resolved))` an icon
of an icon theme that follows the colour scheme, as Breeze does, loads in the
resolved theme's colours, as KDE's icon loader colours it.

```rust,no_run
use native_theme::icons::{FreedesktopLoader, IconRole, MaterialLoader};

// Bundled set (no OS dependencies).
let copy = MaterialLoader::new(IconRole::ActionCopy).load();

// Active Linux desktop icon theme.
let sys = FreedesktopLoader::new(IconRole::ActionCopy).load();

// Explicit named freedesktop icon theme.
let breeze_dark = FreedesktopLoader::new(IconRole::ActionCopy)
    .theme("breeze-dark")
    .load();
```

Show a spinner's still frame where the OS asks for reduced motion
(`MaterialLoader::load_indicator()` requires `material-icons`):

```rust,no_run
use native_theme::detect::prefers_reduced_motion;
use native_theme::icons::MaterialLoader;

if let Some(anim) = MaterialLoader::load_indicator() {
    if prefers_reduced_motion() {
        let _static_fallback = anim.first_frame();
    } else {
        // Play the animation (AnimatedIcon::Frames or ::Transform).
    }
}
```

Check `resolved.context.motion` for the resolved theme's motion setting.
Connectors provide playback helpers (see the `native-theme-gpui` and
`native-theme-iced` READMEs, and `native-theme-egui`'s
`icons::animated_frame_index` and `icons::spin_angle`).

## Feature flags

| Feature | Default | Purpose |
|---|---|---|
| `palettes` | yes | 15 bundled palettes (`Palette::BUNDLED_NAMES`, `from_name`, named constructors) |
| `serde` | no | `Serialize`/`Deserialize` on input types (`Color`, `Palette`, `ThemePatch`, `WidgetState`, …) and `Serialize` on `ResolvedTheme` |
| `toml` | no | `Theme::from_toml`, `Palette::from_toml`, `ThemePatch::from_toml` (implies `serde`) |
| `kde` / `portal` / `macos` / `windows` | no | Individual OS theme readers |
| `linux-kde` / `linux-portal` | no | Aliases for `kde` and `portal` |
| `linux` | no | Meta-feature: `linux-kde` + `linux-portal` |
| `native` | no | Meta-feature: `linux` + `macos` + `windows` (target-gated per OS) |
| `watch` | no | Runtime OS theme-change watcher (`watch::on_theme_change`) for enabled readers, and with `portal` for the Linux desktops without one |
| `system-icons` | no | Platform icon loaders (freedesktop, SF Symbols, Segoe Fluent / stock icons); also enables `material-icons` |
| `material-icons` / `lucide-icons` | no | Bundled Material Symbols and Lucide SVG icon sets |
| `svg-rasterize` | no | Rasterize SVG icons to RGBA via `resvg` |
| `system-fonts` | no | Resolve platform typeface bytes via `fontdb` (`fonts::system_face`) and Core Text on macOS |
| `text-width` | no | The widths KDE's Qt gives a shaped text, `QFontMetrics::boundingRect` (`fonts::qt_bounding_width`, and `fonts::qt_bounding_width_items` for a text Qt splits into items of several scripts or directions, the items `fonts::qt_text_items` gives where Qt's split was measured), its advance (`fonts::qt_advance`), where Qt starts the pen of a centred text (`fonts::qt_centred_pen_x`) and lays a button's icon and text (`fonts::qt_push_button_with_icon_x`, `fonts::qt_tool_button_with_icon_x`), and the natural width a tab and a tool button size their label by (`fonts::qt_natural_width`, with `fonts::qt_strip_mnemonics`, the character the overhang is read by `fonts::qt_text_end`, the white space Qt adds none after `fonts::qt_is_space` and the space's advance `fonts::qt_space_advance`; `fonts::TextWidthFace` for a face that measures more than one text, and `TextWidthFace::at_default_instance` for a face with variation axes drawn at its default instance; `fonts::qt_shaping_language` the language Qt shapes in), where Qt draws a mnemonic's line (`fonts::qt_mnemonic_line`, below the baseline `fonts::qt_line_ascent` gives from the line box's top, cut at the label where `fonts::qt_mark_kerns` says its mark kerns), from the face's tables via `ttf-parser`, and the characters' Unicode general categories via `unicode-general-category` |
| `text-search` | no | The form in which WinUI's combo box compares typed letters with its items (`win_ui_search_key`): without case, accents, width and the difference of hiragana and katakana, via `icu_normalizer` |

OS-specific dependencies are target-gated — enabling `native` on macOS pulls
only macOS dependencies. The default build has a single unconditional dependency
(`unicase`) and no proc-macros.

The `macos` reader and SF Symbols loader require **macOS 11 or later**
([`performAsCurrentDrawingAppearance(_:)`](https://developer.apple.com/documentation/appkit/nsappearance/performascurrentdrawingappearance(_:))
and
[`NSImage(systemSymbolName:accessibilityDescription:)`](https://developer.apple.com/documentation/appkit/nsimage/init(systemsymbolname:accessibilitydescription:))).
On an older version the reader gives `Error::PlatformUnsupported` and the loader
no icon.

**MSRV:** Rust 1.88.0.

## Links

- [API reference on docs.rs](https://docs.rs/native-theme)
- Connectors: [`native-theme-gpui`](../connectors/native-theme-gpui/), [`native-theme-iced`](../connectors/native-theme-iced/), [`native-theme-egui`](../connectors/native-theme-egui/), [`native-theme-egui-widgets`](../connectors/native-theme-egui-widgets/)
- [CHANGELOG](../CHANGELOG.md)

## License

Licensed under any of

- [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0)
- [MIT License](https://opensource.org/licenses/MIT)
- [0BSD License](https://opensource.org/license/0bsd)

at your option.

This crate also includes two modules ported from Apache-2.0 sources (Material
dynamic colour roles and Android's font-scale converter), data made from the
Unicode CLDR under the Unicode License v3 (Qt's locale tables, which give the
language a text is shaped in; [`LICENSE-UNICODE`](LICENSE-UNICODE)) and a test
font under the SIL Open Font License 1.1 (`tests/fixtures/fonts/`), each noted
in [`NOTICE`](NOTICE), so its Cargo license expression is
`(MIT OR Apache-2.0 OR 0BSD) AND Apache-2.0 AND OFL-1.1 AND Unicode-3.0`.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be triple licensed as above, without any additional terms or conditions.
