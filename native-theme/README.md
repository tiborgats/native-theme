# native-theme

[![License: MIT OR Apache-2.0 OR 0BSD](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0%20%7C%200BSD-blue.svg)](#license)

<!-- open: native-theme's own licence expression is set at the cut (plan M5 step 1.6); spec §9 names `(MIT OR Apache-2.0 OR 0BSD) AND Apache-2.0 AND MIT`. Check this badge and the License section against the expression the cut writes in native-theme/Cargo.toml. -->

## What it does

Cross-platform theme model for Rust GUI toolkits: semantic colour roles,
typography, icons, layout metrics, timings, the focus ring, the caret, the
window's chrome and 27 widgets, each part of a widget asked per state,
variant, size, surface, position or orientation. It builds any of seven
bundled platform presets in compiled Rust (`kde-breeze`, `adwaita`,
`windows-11`, `macos-monterey`, `macos-tahoe`, `material-3`, `ios-13`),
optionally coloured by one of 15 bundled palettes, reads the OS theme from
KDE Plasma, GNOME (via `xdg-desktop-portal`), macOS and Windows, and resolves
a `ResolvedTheme` for the context it is drawn in: every value the theme
states, and nothing it does not state.

Theme switching in the showcase application of each connector crate:

**gpui**

![gpui theme switching](../connectors/native-theme-gpui/docs/assets/theme-switching.gif "gpui")

**iced**

![Iced theme switching](../connectors/native-theme-iced/docs/assets/theme-switching.gif "iced")

**egui**

![egui theme switching](../connectors/native-theme-egui/docs/assets/theme-switching.gif "egui")

## How it fits

Most apps don't depend on this crate directly — they add the connector of their
GUI framework, which pulls `native-theme` in transitively and re-exports it:

| Your GUI framework | Add this crate |
|---|---|
| [gpui](https://www.gpui.rs) | [`native-theme-gpui`](../connectors/native-theme-gpui/) |
| [iced](https://iced.rs) | [`native-theme-iced`](../connectors/native-theme-iced/) |
| [egui](https://www.egui.rs) | [`native-theme-egui`](../connectors/native-theme-egui/) |
| egui, plus widgets drawn from the theme where egui's own cannot follow it (switch, segmented control, slider, …) | [`native-theme-egui-widgets`](../connectors/native-theme-egui-widgets/), beside `native-theme-egui` |
| Writing a new framework connector, or using the theme data without one | `native-theme`, this crate, directly |

## Quick start

Add the dependency:

```sh
cargo add native-theme
```

Read the live OS theme, or the platform's preset where it cannot be read, and
ask it what to draw:

```rust,no_run
use native_theme::{Theme, WidgetState};

let theme = Theme::from_system_or_default();
let resolved = theme.resolve_current();         // ResolvedTheme, for the OS's context
let accent = resolved.colors.accent.fill;       // Color
let window = resolved.colors.window.background; // Option<Color>: None where unstated
let hovered = resolved.button.body(WidgetState::HOVER); // PartStyle
let is_dark = resolved.is_dark();
```

For the OS readers, enable the `native` feature (or an individual `kde` /
`portal` / `macos` / `windows`) — see [Feature flags](#feature-flags) below.
No feature is needed to build the bundled presets.

## Core concepts

- **`Theme`** — a recipe, resolved only when asked: a `Preset` with layers
  over it, lowest first: the system's settings (`Theme::from_system()` reads
  them), a palette or a light and a dark one, an explicit accent, patches and
  transforms. `Theme::preset(…)`, `Theme::for_current_platform()`,
  `Theme::from_system()`, `Theme::from_system_with_preset(…)`,
  `Theme::from_system_or_default()`, and `Theme::from_toml(…)` (feature
  `toml`) make one.
- **`ThemeContext`** — what a theme is resolved for: the scheme (light or
  dark), the contrast level, the motion, reduced transparency, bold text,
  button shapes, differentiate without colour, an inactive window, the text
  scale and the reading direction. `ThemeContext::light()`, `::dark()` and the
  `with_*` methods build one; a theme the system read carries the system's
  (`Theme::context()`).
- **`ResolvedTheme`** — what `theme.resolve(&ctx)` returns, and
  `theme.resolve_current()` for the theme's own context: the colour roles
  (`colors`), `typography`, `icons`, `layout`, `timings`, `motion_tokens`,
  `focus_ring`, `caret`, `elevations`, the window's chrome (`window`) and the
  widgets. Its text sizes are already scaled by the context's text scale.
- **A widget's parts** — a widget whose look changes with its state is asked
  per state, variant, size, surface, position or orientation:
  `resolved.button.body(WidgetState::HOVER)`,
  `resolved.checkbox.indicator(WidgetState::CHECKED | WidgetState::HOVER)`,
  `resolved.button.body(ButtonQuery::primary().pill().size(ControlSize::Large).state(WidgetState::HOVER))`.
  Each answer (`PartStyle`, `TextStyle`, `IconStyle`) says which properties the
  theme states (`stated`) and which a rule for the asked state wrote
  (`from_state`). A property the theme does not state is unstated, never a
  value made up for it, and a connector keeps its toolkit's own there.
- **`Preset`** — one of the seven compiled platform presets: `Preset::ALL`,
  `Preset::detect()` for the running platform's, `Preset::from_name("kde-breeze")`,
  `as_str` and `display_name`. `material-3` and `ios-13` have no OS reader; an
  application chooses them as a look. `material-3` suits any platform, and its
  Material Symbols icons load with the `material-icons` feature. `ios-13` is a
  look for desktop apps on macOS: its SF Symbols load only on macOS, so on
  every other platform, iOS included, its icons are `None` and are never
  replaced by another set.
- **`Palette`** — 20 colour slots that recolour a preset while it keeps its
  own geometry, fonts and materials: one palette locks both schemes to its own
  (`with_palette`), a light and a dark one follow the scheme
  (`with_palettes`). The 15 bundled palettes (`Palette::BUNDLED_NAMES`,
  `Palette::from_name`, `Palette::catppuccin_mocha()` and the others) are
  behind the `palettes` feature, on by default: Catppuccin Latte, Frappé,
  Macchiato and Mocha, Dracula, Alucard, Nord, Solarized light and dark,
  Tokyo Night and Tokyo Night Day, Gruvbox light and dark, One Dark and One
  Light, each for one scheme. 0.7.2's ten community presets (`nord`,
  `dracula`, the Catppuccin four, …) are no longer whole themes: their
  upstream variants are these palettes, laid over a platform preset of the
  application's choice (the [CHANGELOG](../CHANGELOG.md) lists which variant
  went where).
- **`ThemePatch`** — a sparse change laid over the theme: a corner or
  spacing scale, font families, colour roles, rules for a widget's parts,
  custom colours and metrics (`with_patch`); `ThemePatch::from_toml` (feature
  `toml`) reads one from a file.
- **`Error`** — every fallible call's error, with its `kind()`
  (`Platform`, `Parse`, `Validation`, `Io`).

## Platform readers

`Theme::from_system()` reads the OS theme with the running platform's reader
and lays what it reads over that platform's preset; a value the reader does
not supply keeps the preset's.

| Platform | Feature | Reads | Preset |
|---|---|---|---|
| KDE Plasma | `kde` | `kdeglobals`; with `portal`, the portal's accent colour | `kde-breeze` |
| GNOME, Budgie | `portal` | the XDG Desktop Portal settings and gsettings | `adwaita` |
| macOS 11 and later | `macos` | `NSColor` under both appearances, `NSFont`, the scroller style and the accessibility options | `macos-monterey` before 26 (it covers 12 to 15), `macos-tahoe` from 26 |
| Windows | `windows` | `UISettings`, the system metrics, the fonts and the caret's blink time | `windows-11` |

A reader's colour overrides apply only in the scheme and contrast they were
read for: the KDE reader's in the scheme it read, at normal contrast, the
macOS reader's in both appearances, and the Windows reader's under high
contrast only; the portal reader states none of them. In a scheme no override
is stated for, the colours are the preset's.
The reader's context (the scheme, the contrast, the motion, the text scale
and the other preferences) becomes the theme's (`Theme::context`). On another
Linux desktop, `from_system()` returns the `adwaita` preset in the system's
scheme and motion, with no live reading; on KDE, GNOME, macOS and Windows
without the desktop's reader feature it returns `Error::FeatureDisabled`, and
`Theme::from_system_or_default()` gives the platform's preset in its place.

On macOS and Windows the preset is the one of the running OS version's visual
generation. `Theme::from_system_with_preset(preset)` lays the OS's settings
over another preset instead, under the OS's live colours, fonts and
accessibility settings. `Theme::diagnostics()` lists the reader's non-fatal
fallbacks, for debugging, among them a running OS version that lies outside
the verified generation of the preset it gets (macOS 27 under `macos-tahoe`,
Windows 10 under `windows-11`): an "OS version" entry naming the version, the
preset and how the two relate.

## Common recipes

### Build a bundled preset

```rust
use native_theme::{Preset, Theme, ThemeContext};

let resolved = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
let accent = resolved.colors.accent.fill; // Color
```

### Colour a preset with a palette

```rust
use native_theme::{Palette, Preset, Theme, ThemeContext};

// One palette locks both schemes to its own: Mocha is dark.
let mocha = Theme::preset(Preset::MacosTahoe).with_palette(Palette::catppuccin_mocha());
// A light and a dark palette follow the scheme the theme is resolved in.
let adaptive = Theme::preset(Preset::Adwaita)
    .with_palettes(Palette::catppuccin_latte(), Palette::catppuccin_mocha());
let light = adaptive.resolve(&ThemeContext::light());
```

The named constructors need the `palettes` feature (on by default).

### Layer user overrides on a theme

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

A patch states only what it changes, and it is laid over the theme before
the theme is resolved, so it reaches both schemes. A rule is appended to the
widget's parts after the preset's own rules.

### A theme file over the OS theme

With the `toml` feature, a standalone theme file names its base preset
(`"auto"` for `Preset::detect()`), an accent, a palette or a pair of them, and
the patch sections; it reads nothing from the system, so the caller lays it
over the live system:

<!-- open: this block needs the `toml` feature; the README's doctests are gated `all(doctest, feature = "watch")` in src/lib.rs at d521e0364, so step 6 adds `toml` to that gate (or the block is marked to need it). The sample is spec §7's own join of a file and the system. -->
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

`ThemePatch::from_toml` reads the patch sections alone (`[metrics]`,
`[typography]`, `[colors]`, `[widgets]`, `[custom_colors]`,
`[custom_metrics]`), and `Palette::from_toml` a palette. Unknown keys,
non-finite numbers, negative sizes and an opacity outside `0..=1` are
`Error::InvalidTheme`.

### Cheap dark-mode check

```rust,no_run
use native_theme::detect::{detect_is_dark, system_is_dark};

// Cached: the first call reads the OS, later calls return its answer.
if system_is_dark() {
    // …
}

// Uncached: reads the OS on every call, for polling.
let dark_now = detect_is_dark();
```

Neither runs the full theme-reader pipeline. `system_is_dark()` keeps its
answer until `detect::invalidate_caches()`, so a poll of it never sees the
user switch modes; poll `detect_is_dark()`, or follow the changes as the next
recipe does.

### Watch for OS theme changes

With the `watch` feature:

```rust,no_run
use native_theme::watch::on_theme_change;

fn main() -> native_theme::Result<()> {
    let _subscription = on_theme_change(|_event| {
        // Runs on a background thread. The event carries no theme: tell the
        // UI thread to call `Theme::from_system()` again. The watcher has
        // cleared the detection caches before it calls back.
    })?;
    Ok(())
}
```

Keep the subscription alive: dropping it stops watching.

## Icon sets

![Material spinner](docs/assets/spinner-material.gif "Material spinner")
![Lucide spinner](docs/assets/spinner-lucide.gif "Lucide spinner")

Semantic icon roles map to platform-appropriate glyphs via typed per-set
loaders. Each loader needs its set's feature and gives `None` without it:
`MaterialLoader` needs `material-icons` and `LucideLoader` `lucide-icons`;
the platform loaders need `system-icons` (which enables `material-icons` too)
and their platform: `FreedesktopLoader` Linux, `SfSymbolsLoader` macOS and
`SegoeFluentLoader` Windows. A resolved theme names its set and, for a
freedesktop set, its icon theme (`icons.set`, `icons.theme`), and the sizes it
draws them at (`icons.sizes`).

```rust,no_run
use native_theme::icons::{FreedesktopLoader, IconRole, MaterialLoader};

// Bundled set (no system dependencies).
let copy = MaterialLoader::new(IconRole::ActionCopy).load();

// System icon theme on Linux: the one the desktop has active.
let sys = FreedesktopLoader::new(IconRole::ActionCopy).load();

// A named icon theme instead of the active one.
let breeze_dark = FreedesktopLoader::new(IconRole::ActionCopy)
    .theme("breeze-dark")
    .load();
```

Animated spinners respect the OS `prefers-reduced-motion` preference
(`MaterialLoader::load_indicator()` needs `material-icons` too):

```rust,no_run
use native_theme::icons::MaterialLoader;
use native_theme::detect::prefers_reduced_motion;

if let Some(anim) = MaterialLoader::load_indicator() {
    if prefers_reduced_motion() {
        let _static_fallback = anim.first_frame();
    } else {
        // Play the animation — AnimatedIcon has Frames and Transform variants.
    }
}
```

A resolved theme's context says the same for the theme it was resolved for
(`resolved.context.motion`). Connector crates provide toolkit playback helpers
(see the `native-theme-gpui` and `native-theme-iced` READMEs, and
`native-theme-egui`'s `icons::animated_frame_index` and `icons::spin_angle`).

## Feature flags

```toml
[dependencies]
native-theme = { version = "0.8", features = ["native"] }
```

`native` is a meta-feature enabling every OS reader for the current target
(`kde` + `portal` + `macos` + `windows`). Individual features:

| Feature | Default | Role |
|---|---|---|
| `palettes` | yes | the 15 bundled palettes (`Palette::from_name`, `Palette::BUNDLED_NAMES`, the named constructors) |
| `serde` | no | `Serialize` and `Deserialize` on the input types (`Color`, `Palette`, `ThemePatch`, `WidgetState`, …), and `Serialize` on `ResolvedTheme` |
| `toml` | no | `Theme::from_toml`, `Palette::from_toml` and `ThemePatch::from_toml`; implies `serde` |
| `kde` / `portal` / `macos` / `windows` | no | Platform-specific theme readers |
| `linux-kde` / `linux-portal` | no | Aliases: `kde` and `portal` |
| `linux` | no | Meta-feature: `linux-kde` + `linux-portal` |
| `native` | no | Meta-feature: `linux` + `macos` + `windows` |
| `watch` | no | Runtime theme-change notifications (`watch::on_theme_change`), on the platforms whose reader feature is on |
| `system-icons` | no | Platform icon lookups: freedesktop icon themes (Linux), SF Symbols (macOS), Segoe Fluent Icons and stock icons (Windows), each platform's dependencies on that platform only; also enables `material-icons` |
| `material-icons` / `lucide-icons` | no | Bundle those icon sets |
| `svg-rasterize` | no | Rasterise SVG icons to RGBA via resvg |
| `system-fonts` | no | The platform's own typeface for a family: `fonts::system_face` over the system font database (fontdb), and on macOS the system UI font's file through Core Text |

<!-- open: the defaults are spec §9's (`default = ["palettes"]`), which the cut's step 6 sets; at d521e0364 `default` is `["palettes", "serde", "toml"]` with the comment that it returns to `["palettes"]` at the cut. -->

OS-specific dependencies are target-gated — `native` on macOS only pulls in
macOS-related deps. The default build has one unconditional dependency,
`unicase`, and no proc-macro (spec §9).

<!-- open: "one unconditional dependency, `unicase`, and no proc-macro" is spec §9's target for the cut's step 6 (pruned dependencies); confirm it against native-theme/Cargo.toml after step 6. -->

The `macos` reader and the SF Symbols icons need macOS 11 or later: the
reader reads each appearance's colours through
[`performAsCurrentDrawingAppearance(_:)`](https://developer.apple.com/documentation/appkit/nsappearance/performascurrentdrawingappearance(_:))
and the icons load through
[`NSImage(systemSymbolName:accessibilityDescription:)`](https://developer.apple.com/documentation/appkit/nsimage/init(systemsymbolname:accessibilitydescription:)),
both introduced in macOS 11.0.

The minimum supported Rust version is 1.88.0.

## Links

- [API reference on docs.rs](https://docs.rs/native-theme)
- Connectors: [`native-theme-gpui`](../connectors/native-theme-gpui/), [`native-theme-iced`](../connectors/native-theme-iced/), [`native-theme-egui`](../connectors/native-theme-egui/)
- [Showcase examples](../connectors/)
- [CHANGELOG](../CHANGELOG.md)

## License

Licensed under any of

- [Apache License, Version 2.0](http://www.apache.org/licenses/LICENSE-2.0)
- [MIT License](http://opensource.org/licenses/MIT)
- [0BSD License](https://opensource.org/license/0bsd)

at your option.

This crate also holds two files ported from Apache-2.0 sources, Material's
dynamic colour (`m3_role`) and Android's font-scale converter, each with its
notice in [`NOTICE`](NOTICE), so its own licence expression adds
`AND Apache-2.0`.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be triple licensed as above, without any additional terms or conditions.
