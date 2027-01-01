# native-theme

[![Crates.io](https://img.shields.io/crates/v/native-theme.svg)](https://crates.io/crates/native-theme)
[![docs.rs](https://img.shields.io/docsrs/native-theme)](https://docs.rs/native-theme)
[![CI](https://github.com/tiborgats/native-theme/actions/workflows/ci.yml/badge.svg)](https://github.com/tiborgats/native-theme/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0 OR 0BSD](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0%20%7C%200BSD-blue.svg)](#license)
[![core MSRV: 1.88.0](https://img.shields.io/badge/core%20MSRV-1.88.0-blue.svg)](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/)

Cross-platform native theme loading for Rust GUI applications. Reads live OS
themes on Linux (KDE Plasma, GNOME/Budgie), macOS, and Windows — or builds any
of **8 compiled platform presets** (`kde-breeze`, `adwaita`, `windows-11`,
`macos-monterey`, `macos-tahoe`, `macos-golden-gate`, `material-3`, `ios-13`),
optionally recoloured with **15 bundled palettes** (Catppuccin, Nord, Dracula,
Tokyo Night, and more) — and resolves a `ResolvedTheme` for the active context
with every value the theme states and nothing invented where it does not.

**Contents:** [Pick your path](#pick-your-path) · [Quick start](#quick-start) · [How the 6 crates fit together](#how-the-6-crates-fit-together) · [How a theme resolves](#how-a-theme-resolves) · [Showcases](#see-it-in-action) · [Icon sets](#icon-sets) · [Project docs](#project-docs)

**gpui**

![gpui theme switching](connectors/native-theme-gpui/docs/assets/theme-switching.gif "gpui")

**iced**

![iced theme switching](connectors/native-theme-iced/docs/assets/theme-switching.gif "iced")

**egui**

![egui theme switching](connectors/native-theme-egui/docs/assets/theme-switching.gif "egui")

## Pick your path

| Your GUI framework | Add this crate | MSRV |
|---|---|---|
| [gpui](https://www.gpui.rs) (`gpui-component` / GPUI Kit) | [`native-theme-gpui`](connectors/native-theme-gpui/) | 1.100 |
| [iced](https://iced.rs) | [`native-theme-iced`](connectors/native-theme-iced/) | 1.88 |
| [egui](https://www.egui.rs) | [`native-theme-egui`](connectors/native-theme-egui/) | 1.95 |
| egui + extra theme-drawn widgets (switch, segmented control, slider, …) | [`native-theme-egui-widgets`](connectors/native-theme-egui-widgets/), beside `native-theme-egui` | 1.95 |
| Writing a new connector or using theme data directly | [`native-theme`](native-theme/) | 1.88 |
| Build-time codegen for custom icon roles (`build.rs`) | [`native-theme-build`](native-theme-build/) | 1.88 |

Every connector depends on `native-theme` and re-exports it, so an application
normally adds just one dependency.

**OS reader coverage:** KDE Plasma, GNOME and Budgie on Linux, macOS, and
Windows. Other Linux desktops get the `adwaita` preset in the OS's light or
dark mode, and on Cinnamon, MATE, Xfce and LXQt at its text scale. Where `XDG_CURRENT_DESKTOP` is unset or names no desktop the crate
knows, the desktop portal's backend names the desktop, KDE or GNOME (with the
`portal` feature), and where no backend answers, the user's `kdeglobals` makes
it KDE (with the `kde` feature).

## Quick start

Add the connector for your framework. Enable the `native` feature to read live
OS themes (bundled presets need no feature):

```toml
[dependencies]
native-theme-iced = { version = "0.8", features = ["native"] }
```

Then follow your connector's Quick start:

- **[gpui Quick start](connectors/native-theme-gpui/README.md#quick-start)**
- **[iced Quick start](connectors/native-theme-iced/README.md#quick-start)**
- **[egui Quick start](connectors/native-theme-egui/README.md#quick-start)**
- **[Core `native-theme` Quick start](native-theme/README.md#quick-start)**

Without `native`, `Theme::from_system()` returns `Error::FeatureDisabled` on
KDE, macOS, and Windows, and the `adwaita` preset on GNOME and Budgie (with a
diagnostic that the desktop's settings are not read) and other Linux desktops;
`Theme::from_system_or_default()` gives the platform's preset where
`from_system()` fails.

## How the 6 crates fit together

![native-theme crate relations](docs/assets/crate-relations.svg)

## How a theme resolves

![native-theme resolution pipeline](docs/assets/theme-pipeline.svg)

- **`Theme`** — a layered recipe resolved on demand: a base [`Preset`], optional
  live OS settings (`Theme::from_system()`), an optional [`Palette`] (single or
  light/dark pair) and accent colour, sparse [`ThemePatch`] overrides, and
  post-resolve transforms.
- **`ThemeContext`** — the resolve-time environment: scheme (light/dark),
  contrast, motion, reduced transparency, the application's own blur behind its
  panels, text scale, reading direction (LTR/RTL), active/inactive window, the
  display's scale, X11 or Wayland, and accessibility flags.
- **`ResolvedTheme`** — returned by `theme.resolve(&ctx)` or
  `theme.resolve_current()`. Provides semantic colour roles, typography, icons,
  layout metrics, timings, motion tokens, focus ring, caret, elevations, the
  shapes of the check marks and arrows, window chrome, and **34 widgets**.
  Stateful widgets are queried per state, variant, size, surface, position, or
  orientation — e.g. `resolved.button.body(WidgetState::HOVER)` or
  `resolved.checkbox.indicator(WidgetState::CHECKED | WidgetState::HOVER)`.
  Each part says which properties the theme states (`stated`) and which a
  rule for the asked state wrote (`from_state`). A property the theme does not
  state is unstated, never a value made up for it, and a connector keeps its
  toolkit's own there.
- **`Preset`** — one of the 8 compiled platform presets (`Preset::KdeBreeze`,
  `Adwaita`, `Windows11`, `MacosMonterey`, `MacosTahoe`, `MacosGoldenGate`,
  `Material3`, `Ios13`), built with `Theme::preset(Preset::KdeBreeze)`;
  `Preset::ALL` lists them, `Preset::detect()` gives the running platform's and
  `Preset::from_name("kde-breeze")` finds one by name.
- **`Palette`** — 20 colour slots that recolour any preset while keeping its
  platform geometry, fonts, and materials:
  `Theme::preset(Preset::MacosTahoe).with_palette(Palette::catppuccin_mocha())`,
  or a light and a dark one that follow the scheme,
  `.with_palettes(Palette::catppuccin_latte(), Palette::catppuccin_mocha())`
  (15 bundled palettes behind the default `palettes` feature).
- **`ThemePatch`** — sparse overrides for corner/spacing scales, font families,
  colour roles, layout, timings, marks, widget rules, and custom tokens (`with_patch`). With the `toml`
  feature, `ThemePatch::from_toml` reads a patch and `Theme::from_toml` a whole
  theme file.

Under `windows-11` text is WinUI's 14 px, its scroll bars float over the content;
before 0.8.4 text read from Windows was 12 px and the bars took room. The
[way back to 12 px](native-theme/README.md#set-the-size-of-the-body-text) is a few
lines; what else moved is in the [CHANGELOG](CHANGELOG.md). `material-3` and
`ios-13` still hold values that 0.8.5 corrects.

[`Preset`]: native-theme/README.md#core-concepts
[`Palette`]: native-theme/README.md#core-concepts
[`ThemePatch`]: native-theme/README.md#core-concepts

## See it in action

Run any showcase gallery with live theme, palette, and icon switching (add
`--features watch` to follow live OS theme changes):

| Framework | Command | Screenshots |
|---|---|---|
| **gpui** | `cargo run -p native-theme-gpui --example showcase-gpui` | [`native-theme-gpui` gallery](connectors/native-theme-gpui/README.md#gallery) |
| **iced** | `cargo run -p native-theme-iced --example showcase-iced --features iced_aw` | [`native-theme-iced` gallery](connectors/native-theme-iced/README.md#gallery) |
| **egui** | `cargo run -p native-theme-egui --example showcase-egui` | [`native-theme-egui` gallery](connectors/native-theme-egui/README.md#gallery) |

## Icon sets

| Material spinner | Lucide spinner |
|---|---|
| ![Material spinner](native-theme/docs/assets/spinner-material.gif "Material spinner") | ![Lucide spinner](native-theme/docs/assets/spinner-lucide.gif "Lucide spinner") |

Semantic icon roles (such as `IconRole::StatusBusy` or `IconRole::DialogSuccess`)
resolve to platform-appropriate glyphs:

- **Material Symbols** and **Lucide** bundled for offline use
- **freedesktop** on Linux — reads the active desktop icon theme (Breeze, Adwaita, …)
- **SF Symbols** on macOS and **Segoe Fluent Icons** on Windows
- Animated loading indicators respect the OS `prefers-reduced-motion` setting

See [`native-theme` icon docs](native-theme/README.md#icon-sets) for the icon API,
and [`native-theme-build`](native-theme-build/) for generating custom icon roles at build time.

## Project docs

- [CHANGELOG](CHANGELOG.md) — release notes and v0.8.0 migration guide
- [CONTRIBUTING](CONTRIBUTING.md) — dev setup, pre-commit gates, PR workflow
- [SECURITY](SECURITY.md) — supported versions and vulnerability reporting
- [ROADMAP](ROADMAP.md) — completed milestones and upcoming 0.8.x work

## License

Licensed under any of

- [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0)
- [MIT License](https://opensource.org/licenses/MIT)
- [0BSD License](https://opensource.org/license/0bsd)

at your option.

The `native-theme` crate also includes two files ported from Apache-2.0 sources
(Material's dynamic colour, `m3_role`, and Android's font-scale converter),
data made from the Unicode CLDR under the Unicode License v3 (Qt's locale
tables, which give the language a text is shaped in) and a test font
under the SIL Open Font License 1.1, each noted in
[`native-theme/NOTICE`](native-theme/NOTICE), so its own SPDX expression adds
`AND Apache-2.0 AND OFL-1.1 AND Unicode-3.0`. The `native-theme-egui` crate
includes code ported from Microsoft's Windows Terminal under the MIT License,
noted in [`connectors/native-theme-egui/NOTICE`](connectors/native-theme-egui/NOTICE),
so its own adds `AND MIT`.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be triple licensed as above, without any additional terms or conditions.
