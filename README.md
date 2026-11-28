# native-theme

[![Crates.io](https://img.shields.io/crates/v/native-theme.svg)](https://crates.io/crates/native-theme)
[![docs.rs](https://img.shields.io/docsrs/native-theme)](https://docs.rs/native-theme)
[![CI](https://github.com/tiborgats/native-theme/actions/workflows/ci.yml/badge.svg)](https://github.com/tiborgats/native-theme/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0 OR 0BSD](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0%20%7C%200BSD-blue.svg)](#license)
[![core MSRV: 1.88.0](https://img.shields.io/badge/core%20MSRV-1.88.0-blue.svg)](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/)

Cross-platform native theme loading for Rust GUI applications. Reads OS themes
on Linux (KDE, GNOME), macOS, and Windows, or builds any of the seven bundled
platform presets (`kde-breeze`, `adwaita`, `windows-11`, `macos-monterey`,
`macos-tahoe`, `material-3` and `ios-13`), optionally coloured by one of 15
bundled palettes (Catppuccin, Nord, Dracula, Tokyo Night and others), and hands
your UI code a `ResolvedTheme` for the context it is drawn in: what each
widget looks like in each state, every value the theme states, and nothing it
does not state.

**gpui**

![gpui theme switching](connectors/native-theme-gpui/docs/assets/theme-switching.gif "gpui")

**iced**

![Iced theme switching](connectors/native-theme-iced/docs/assets/theme-switching.gif "iced")

**egui**

![egui theme switching](connectors/native-theme-egui/docs/assets/theme-switching.gif "egui")

## Pick your path

| Your GUI framework | Add this crate |
|---|---|
| [gpui](https://www.gpui.rs) | [`native-theme-gpui`](connectors/native-theme-gpui/) |
| [iced](https://iced.rs) | [`native-theme-iced`](connectors/native-theme-iced/) |
| [egui](https://www.egui.rs) | [`native-theme-egui`](connectors/native-theme-egui/) |
| egui, plus widgets drawn from the theme where egui's own cannot follow it (switch, segmented control, slider, …) | [`native-theme-egui-widgets`](connectors/native-theme-egui-widgets/), beside `native-theme-egui` |
| Writing a new framework connector | [`native-theme`](native-theme/) directly |

The connectors pull `native-theme` in transitively, so you only add one
dependency for the common case. The core crates and the iced connector build
with Rust 1.88; the gpui, egui and egui-widgets crates need Rust 1.95.

The OS readers cover KDE Plasma and GNOME (Budgie too) on Linux, macOS and
Windows. Any other Linux desktop gets the `adwaita` preset in the OS's light or
dark mode. Where `XDG_CURRENT_DESKTOP` is unset or names no desktop the crate
knows, the desktop portal's backend names the desktop, KDE or GNOME (with the
`portal` feature), and where no backend answers, the user's `kdeglobals` makes
it KDE (with the `kde` feature).

## Quick start

Add the connector for your framework. Reading the OS theme needs its `native`
feature; the bundled presets need none:

```toml
[dependencies]
native-theme-iced = { version = "0.8", features = ["native"] }
```

Then follow that crate's Quick start, which installs the theme in a running
application: [gpui](connectors/native-theme-gpui/README.md#quick-start),
[iced](connectors/native-theme-iced/README.md#quick-start),
[egui](connectors/native-theme-egui/README.md#quick-start). Without `native`,
`Theme::from_system()` returns `Error::FeatureDisabled` on KDE, GNOME, macOS
and Windows, and the `adwaita` preset on another Linux desktop;
`Theme::from_system_or_default()` gives the platform's preset where it fails.

## How the 6 crates fit together

![native-theme crate relations](docs/assets/crate-relations.svg)

## Core concepts

- **`Theme`** — a recipe: a `Preset` with layers over it, lowest first: the
  system's settings (`Theme::from_system()` reads them), a palette or a light
  and a dark one, an explicit accent, patches and transforms. Nothing is
  resolved until you ask.
- **`ResolvedTheme`** — what `theme.resolve(&ctx)` returns for one
  `ThemeContext` (scheme, contrast level, motion, reduced transparency, text
  scale, reading direction, an inactive window and the other accessibility
  flags); `theme.resolve_current()` resolves for the context the system is in.
  Your UI code reads from this: the colour roles, typography, icons, layout
  metrics, timings, the focus ring, the caret, the window's chrome and 27
  widgets. A widget whose look changes with its state is asked per state,
  variant, size, surface, position or orientation:
  `resolved.button.body(WidgetState::HOVER)`,
  `resolved.checkbox.indicator(WidgetState::CHECKED | WidgetState::HOVER)`.
  Each part says which properties the theme states (`stated`) and which a rule
  for the asked state wrote (`from_state`). A property the theme does not
  state is unstated, never a value made up for it, and a connector keeps its
  toolkit's own there.
- **`Preset`** — one of the seven compiled platform presets:
  `Theme::preset(Preset::KdeBreeze)`, `Preset::ALL`, `Preset::detect()` for
  the running platform's, `Preset::from_name("kde-breeze")`.
- **`Palette`** — 20 colour slots that recolour a preset while it keeps its own
  geometry, fonts and materials:
  `Theme::preset(Preset::MacosTahoe).with_palette(Palette::catppuccin_mocha())`,
  or a light and a dark one that follow the scheme,
  `.with_palettes(Palette::catppuccin_latte(), Palette::catppuccin_mocha())`.
  The 15 bundled palettes are behind the `palettes` feature, on by default.
- **`ThemePatch`** — a sparse change laid over the resolved theme: a corner or
  spacing scale, font families, colour roles, rules for a widget's parts
  (`with_patch`). A theme file is read by `Theme::from_toml` (feature `toml`).
- **Connector** — a small crate that maps `ResolvedTheme` onto a GUI framework's native theming system. You depend on one of these.

## See it in action

- **gpui** — full widget gallery with live theme switching
  - Run: `cargo run -p native-theme-gpui --example showcase-gpui`; add `--features watch` to have it follow the OS theme's changes
  - Screenshots: [`native-theme-gpui/README.md`](connectors/native-theme-gpui/README.md#gallery)
- **iced** — full widget gallery with live theme switching
  - Run: `cargo run -p native-theme-iced --example showcase-iced`; add `--features watch` to have it follow the OS theme's changes
  - Screenshots: [`native-theme-iced/README.md`](connectors/native-theme-iced/README.md#gallery)
- **egui** — the gpui showcase's application in egui, with live theme switching
  - Run: `cargo run -p native-theme-egui --example showcase-egui`; add `--features watch` to have it follow the OS theme's changes
  - Screenshots: [`native-theme-egui/README.md`](connectors/native-theme-egui/README.md#gallery)

## Icon sets

**Material spinner**

![Material spinner](native-theme/docs/assets/spinner-material.gif "Material spinner")

**Lucide spinner**

![Lucide spinner](native-theme/docs/assets/spinner-lucide.gif "Lucide spinner")

Semantic icon roles (like `StatusBusy` or `DialogSuccess`) map to platform-appropriate glyphs:

- **Material Symbols** and **Lucide** bundled for offline use
- **freedesktop** on Linux — reads the active icon theme (Breeze, Adwaita, …)
- **SF Symbols** on macOS, **Segoe Fluent Icons** on Windows (platform lookups)
- Animated indicators respect the OS `prefers-reduced-motion` preference

See [`native-theme` crate docs](native-theme/) for the icon-loading API.

## Project docs

- [CHANGELOG](CHANGELOG.md) — release notes per version
- [CONTRIBUTING](CONTRIBUTING.md) — dev setup, commit conventions, PR workflow
- [SECURITY](SECURITY.md) — vulnerability reporting policy
- [ROADMAP](ROADMAP.md) — what's planned next

## License

Licensed under any of

- [Apache License, Version 2.0](http://www.apache.org/licenses/LICENSE-2.0)
- [MIT License](http://opensource.org/licenses/MIT)
- [0BSD License](https://opensource.org/license/0bsd)

at your option.

The `native-theme` crate also holds two files ported from Apache-2.0 sources,
Material's dynamic colour (`m3_role`) and Android's font-scale converter, each
with its notice in [`native-theme/NOTICE`](native-theme/NOTICE), so its own
licence expression adds `AND Apache-2.0`.
<!-- open: native-theme/Cargo.toml's licence expression and NOTICE are set at the cut (plan M5 step 1.6); spec §9 names `(MIT OR Apache-2.0 OR 0BSD) AND Apache-2.0 AND MIT`, whose MIT part is for a `platform/win_ui.rs` not in the tree on 4d1bca745. Check this paragraph and the badge against the expression the cut writes. -->

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be triple licensed as above, without any additional terms or conditions.
