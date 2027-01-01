# Updating Platform Constants for New OS Versions

native-theme ships platform-specific values extracted from authoritative sources
(KDE Breeze metrics, Apple HIG measurements, WinUI3 Fluent specs, libadwaita/GTK4
defaults). When a new OS version ships (e.g., KDE Plasma 7, Windows 12, the next macOS or
GNOME release), these values may need updating.

Every preset is a builder in compiled Rust, one module per platform in
`native-theme/src/presets/`: `kde.rs` (`kde-breeze`), `adwaita.rs`,
`windows.rs` (`windows-11`), `macos.rs` (`macos-monterey`, `macos-tahoe` and
`macos-golden-gate`), `material.rs` (`material-3`) and `ios.rs` (`ios-13`),
with the scaffold they share in `helpers.rs`. A builder states each value with its source in a `//`
comment above it, a `docs/platform-facts.md` row by its section
(`platform-facts.md (§2.3)`), never a line number;
`scripts/check_preset_citations.py` reads every citation.

Each builder's golden snapshots, `native-theme/tests/snapshots/<preset>.<scheme>.json`
(and one per reader fixture), hold the theme it resolves. The snapshot tests
(`native-theme/src/presets/<platform>/snapshots.rs`, feature `serde`) fail on
any changed value; with the environment variable
`NATIVE_THEME_UPDATE_SNAPSHOTS` set they write the snapshots instead, and a
changed value is a snapshot diff justified by its citation in the same commit.

This guide covers the update procedure for each platform.

---

## A new generation, a new preset

One platform preset per visual generation. A new OS version of the same
generation updates the platform's preset; a new visual generation gets a new
preset beside it, whose key is the vendor's own name for the generation's
first OS version:

| Platform | The key names | Example |
|---|---|---|
| macOS | Apple's codename | `macos-monterey`, `macos-tahoe`, `macos-golden-gate` |
| Windows | Microsoft's version number | `windows-11` |
| iOS | the iOS version number | `ios-13` (the flat look of iOS 13 to 18) |
| Material | the design version | `material-3` |
| KDE, GNOME | the style, not the desktop | `kde-breeze`, `adwaita` |

The builder's module documentation states which OS versions its preset
covers, matching the version tags in `docs/platform-facts.md` (a
version-tagged cell gives each value to its version's preset; see its
Conventions). It is written only from a version map and checks with sources
for that platform, never guessed; until then it names the generation and
states no range. The style presets keep their style names and name the style
version they pin: the KDE and GNOME readers read the installed style, so the
style, not the desktop's version, is the generation.

On macOS and Windows the running OS version picks the generation's preset
through the generation tables in `native-theme/src/detect/generation.rs`,
`MACOS_GENERATIONS` and `WINDOWS_GENERATIONS`: each row is a preset, the
first OS version of its generation and `last_verified`, the newest version
its values were verified on. A new generation is a preset plus a row; a newer
version of the same generation, once checked against the preset, raises its
row's `last_verified`. Until then `Theme::diagnostics()` carries an "OS
version" entry naming the running version, the preset and how the two relate.

A new preset is a variant of `Preset` (`native-theme/src/preset.rs`: `ALL`,
`from_name`, `as_str`, `display_name`, `list_for_platform`), a builder module
registered in `native-theme/src/presets/mod.rs`, and its arms in
`preset.rs`'s `build` (the builder's `resolve`) and `contrast_levels` (the
builder's `CONTRAST_LEVELS`); the compiler asks for each match arm. It does
not ask in one place, whose last arm answers for every preset it does not
name: `Theme::read_system` in `preset.rs`, which sends a preset to its
platform's reader. Without an arm there, `Theme::from_system()` fails with
`PlatformUnsupported`. The macOS reader finds its preset by the name the row
of `MACOS_GENERATIONS` gives (`preset_of` in
`native-theme/src/reader/macos.rs`).

`scripts/check_known_errors.py` names the presets and their builders in two
tables (`FILES`, `BUILDER_OF`), and `native-theme/tests/invariants.rs` in
`PRESETS`; the READMEs of the repository and of the crates list them.

Its snapshot tests and its reader fixtures come with it.

---

## The OS probe (macOS, Windows)

Where Apple's or Microsoft's documentation gives no exact value, measure it.
`tools/os-probe` (`native-theme-os-probe`, never published) records what macOS
or Windows reports (fonts, colours, control sizes, system metrics) in a
`probe.toml`, and on macOS renders each control. It runs through
`.github/workflows/os-probe.yml`, dispatched by hand (`gh workflow run
os-probe.yml`), on each macOS and Windows runner image in the workflow's
matrix, and uploads one artifact per image, `os-probe-<image>`.

For a new OS version:

1. Add its runner image to the matrix once GitHub offers one.
2. Run the workflow and copy the run's artifacts into a new
   `docs/evidence/os-probe/<date>-run-<id>/`, with a `README.md` of its own and
   a row in `docs/evidence/README.md`'s table: GitHub deletes a run's artifacts
   after 90 days, and a recorded file is never edited afterwards.
3. Cite the probe's lines from `docs/platform-facts.md` with the new version's
   tag, and the builder's values from those rows.

---

## KDE (Breeze)

**Source:** the KDE Breeze repository (<https://invent.kde.org/plasma/breeze>):
`breezemetrics.h`, `breezestyle.cpp`, `breezehelper.cpp` and its shadow
helpers; Kirigami, qqc2-desktop-style, KWin and KColorScheme for what Qt
Quick, the window and the colour scheme draw; and Breeze drawn offscreen and
measured where no source states a value (`docs/evidence/breeze-offscreen/`,
the fact files `kde.md` and `kde-more.md`, which name each repository's tag)

**Files to update:**

- `native-theme/src/presets/kde.rs` -- the `kde-breeze` builder, which states
  Breeze's metrics, colours, shadows, marks and fades, each citing its source
  (`breezemetrics.h`, `breezestyle.cpp`, `breezehelper.cpp`, the `.colors`
  files, Kirigami's and KWin's files, or a measurement)
- `native-theme/src/kde/` and `native-theme/src/reader/kde.rs` -- the KDE
  reader: `kdeglobals`, the colour scheme files, `kwinrc`'s window border
  size, `breezerc`'s animations and busy bars, `kcminputrc`'s pointer theme
  and size and fontconfig's hint style, and what the reader hands the builder
  (rarely changes between versions)

**What to look for:**

- Changed default values in `breezemetrics.h` for button height, checkbox size,
  scrollbar width, slider groove thickness, menu item height, etc.
- New constants added to `breezemetrics.h` that the model has a home for.
- Changes to color group names or key names in `kdeglobals` format.
- The tooltip show delay (Qt's `SH_ToolTip_WakeUpDelay` and Kirigami's
  `Units.toolTipDelay`, 700), the in-window dialog's entrance
  (`Kirigami.Dialog` fades in while it rises), and whether a table header
  still sizes to its content (Breeze's `Header_MarginWidth`):
  `docs/platform-facts.md` §2.7, §2.22 and §2.15.
- The caret's blink: plasma-integration's `CursorBlinkRate` default (1000)
  and its bound (200..2000), and Qt's halving of the flash time (500):
  `docs/platform-facts.md` §2.4.

**Process:**

1. Clone or pull the latest Breeze source from <https://invent.kde.org/plasma/breeze>.
2. Compare the new `kstyle/breezemetrics.h`, and each other file
   `presets/kde.rs` cites, with the values it cites from them; a value
   measured on Breeze is measured again on the new release.
3. Update each changed value in the builder, with its `docs/platform-facts.md`
   row updated first and cited.
4. Run the tests: `cargo test -p native-theme --features kde,serde`; update the
   snapshots the change moves (`NATIVE_THEME_UPDATE_SNAPSHOTS=1`) and check
   that the diff is the change and nothing else.

---

## Windows

**Source:** Windows SDK headers, `GetSystemMetricsForDpi` API documentation,
WinUI3 Fluent Design specifications, the OS probe's reads
([The OS probe](#the-os-probe-macos-windows))

**Files to update:**

- `native-theme/src/presets/windows.rs` -- the `windows-11` builder, WinUI3's
  spacing and sizes included; a new Windows generation is a preset plus a row
  in `WINDOWS_GENERATIONS` ([A new generation, a new preset](#a-new-generation-a-new-preset))
- `native-theme/src/windows.rs` and `native-theme/src/reader/windows.rs` -- the
  Windows reader: the system metrics, read at 96 DPI in logical pixels, the
  colours, the fonts and the caret's blink time; the reader states no WinUI3
  design sizes

**What to look for:**

- New system metric indices added to `GetSystemMetricsForDpi`.
- Changed WinUI3 Fluent Design spacing values (padding, margins, control sizes).
- New `UIColorType` variants for additional system colors.
- Changes to default font (Segoe UI Variable) or font size.
- Changes to default corner radius values.
- The tooltip show delay (`ToolTipService` waits 2 × `SPI_GETMOUSEHOVERTIME`,
  800 at the hover time of 400 the OS probe reads), `ContentDialog`'s entrance
  (scale and fade), and whether WinUI has gained a column header:
  `docs/platform-facts.md` §2.7, §2.22 and §2.15.
- `GetCaretBlinkTime` on the runner image (530 on the WinUI host's), and
  whether WinUI's text box still stops blinking after 5 s:
  `docs/platform-facts.md` §2.4.

**Process:**

1. Review Windows SDK release notes for new `GetSystemMetrics` indices.
2. Review WinUI3 Fluent Design specs for updated spacing/sizing values.
3. Update the system metric reads in `native-theme/src/windows.rs`.
4. Update `native-theme/src/presets/windows.rs`, or, for a new visual
   generation, create its preset as
   [A new generation, a new preset](#a-new-generation-a-new-preset) says.
5. Test on the target Windows version: `cargo test -p native-theme --features windows,serde`.

**Note:** The Windows reader reads its system metrics (scrollbar width and thumb
length, border width, icon sizes) through `GetSystemMetricsForDpi`
at 96 DPI (`USER_DEFAULT_SCREEN_DPI`), which gives the unscaled value in logical
pixels, the model's unit; at the system DPI it would be device pixels. Verify
these still return correct values on the new Windows version. The fonts
(`NONCLIENTMETRICSW`) are likewise read through `SystemParametersInfoForDpi` at
96 DPI, so a point resolves to 96/72 logical pixels at any display scale.

---

## macOS

**Source:** Apple Human Interface Guidelines (HIG), AppKit release notes, the OS
probe's API reads and renders (`tools/os-probe`)

**Files to update:**

- `native-theme/src/presets/macos.rs` -- the builder of the macOS presets:
  `macos-monterey` (AppKit, macOS 12 to 15), `macos-tahoe` (the Liquid
  Glass generation, macOS 26) and `macos-golden-gate` (macOS 27: Tahoe's
  values but for those read otherwise on it); a new visual generation gets a preset of its
  own, named as [A new generation, a new preset](#a-new-generation-a-new-preset)
  says
- `native-theme/src/detect/generation.rs` -- `MACOS_GENERATIONS`, the
  generation table
- `native-theme/src/macos.rs` and `native-theme/src/reader/macos.rs` -- the
  macOS reader, which states only what macOS reports (the `NSColor` mappings,
  the fonts, the scroller style, the accessibility options) and no design size

**What to look for:**

- Changed default sizes in HIG (button heights, control padding, font sizes).
- New or renamed `NSColor` semantic color names.
- Changes to default system font family or size.
- Changes to the default corner radius.
- New accessibility or Dynamic Type behaviors.
- A documented tooltip delay or dialog motion: AppKit states neither, so the
  presets leave them unstated; and the `NSTableHeaderView` height the OS probe
  reads (28 on macOS 14, 15 and 26): `docs/platform-facts.md` §2.7, §2.22 and
  §2.15.
- A measured caret blink: no source gives macOS's yet, so the presets leave it
  unstated: `docs/platform-facts.md` §2.4.

**Process:**

1. Review Apple HIG for the new macOS version at
   <https://developer.apple.com/design/human-interface-guidelines/>.
2. Review AppKit release notes for changed/deprecated `NSColor` names.
3. Measure updated control sizes with the OS probe
   ([The OS probe](#the-os-probe-macos-windows)) where the HIG gives no exact value.
4. If semantic color names changed, update the `NSColor` reads in
   `native-theme/src/macos.rs`.
5. Update the builder, or create the new generation's preset and its row in
   `MACOS_GENERATIONS`.
6. Test on the target macOS version: `cargo test -p native-theme --features macos,serde`.

**Note:** The macOS reader holds no fallback values and no design constants: a
value macOS does not report comes from the generation's preset, and the
builder's snapshot tests run on any OS.

---

## GNOME (Adwaita / libadwaita)

**Source:** libadwaita source code (<https://gitlab.gnome.org/GNOME/libadwaita>),
GTK4 source, freedesktop portal specification

**Files to update:**

- `native-theme/src/presets/adwaita.rs` -- the `adwaita` builder
- `native-theme/src/gnome/mod.rs` and `native-theme/src/reader/portal.rs` --
  the GNOME reader: the portal's and gsettings' values (accent, color scheme,
  contrast, fonts, text scale, accessibility, the caret's blink, the icon
  theme); it holds no color or size constants

**What to look for:**

- Changed default values in libadwaita CSS or SCSS source files (colors, padding,
  corner radius, font sizes).
- Changed default font family (GNOME 48+ uses "Adwaita Sans" / "Adwaita Mono";
  earlier versions used "Cantarell" / "Source Code Pro").
- New CSS custom properties (`--window-bg-color`, `--accent-bg-color`, etc.).
- New freedesktop portal settings (accent-color, color-scheme, contrast).
- GTK's tooltip `HOVER_TIMEOUT` (500), the floating `AdwDialog`'s entrance
  (scale and fade), and the column view's title button, `min-height` 24 plus
  its padding (30): `docs/platform-facts.md` §2.7, §2.22 and §2.15.
- The defaults of `cursor-blink-time` (1200) and `cursor-blink-timeout`
  (10 s) in gsettings-desktop-schemas: `docs/platform-facts.md` §2.4.

**Process:**

1. Clone or pull latest libadwaita from <https://gitlab.gnome.org/GNOME/libadwaita>.
2. Compare the CSS variable defaults and the widget sizes with the values
   `presets/adwaita.rs` cites.
3. Update any changed values, each from its `docs/platform-facts.md` row.
4. If the portal or gsettings keys changed, update `gnome/mod.rs`.
5. Run the tests: `cargo test -p native-theme --features portal,serde`, and
   update the snapshots the change moves.

---

## Stating a value

A builder states a size, a colour or a timing only from a source in
`docs/platform-facts.md` (or another source its citation names). Where the
platform documents none, the value is left unstated: the model carries no
value made up for it, and a connector keeps its toolkit's own there. A value
a builder states without a source is cited `(uncited)`, which
`check_preset_citations.py` counts.

The bundled palettes (Catppuccin, Nord, Dracula, …) recolour a preset and
state no size, so a platform change reaches them through the preset they lie
over.

---

## Adding a New Platform

To add support for a new platform (e.g., a new Linux desktop environment):

COSMIC is used as the running example below because it is the closest real case:
`LinuxDesktop::CosmicDe` is already detected, but `read_linux_desktop` in
`native-theme/src/preset.rs` gives it no reader, so `Theme::from_system()`
returns the `adwaita` preset alone, in the OS's light or dark mode and
detected motion.

1. **Feature flag:** Add a new feature in `native-theme/Cargo.toml` with any
   required dependencies.
2. **Reader:** Create the module that reads the desktop's settings (as
   `native-theme/src/gnome/` does for GNOME) and a reader in
   `native-theme/src/reader/` whose `read` returns a `SystemSnapshot`: the
   preset the settings belong to, the context the system was in (its scheme,
   contrast, motion, text scale and other preferences) and the
   `SystemOverrides` it read, each optional (`native-theme/src/reader/mod.rs`).
3. **Preset:** A desktop with its own visual style gets a preset of its own
   ([A new generation, a new preset](#a-new-generation-a-new-preset)); one
   that draws an existing style lays its settings over that style's preset.
4. **Dispatch:** Add a variant to `LinuxDesktop` in
   `native-theme/src/detect.rs` if the desktop is not recognised yet; the
   icon-theme detection's `icon_theme_source()` in
   `native-theme/src/detect/icon_theme.rs` names every variant, so the
   compiler asks for its arm. Then give the desktop an arm in
   `read_linux_desktop` (`native-theme/src/preset.rs`), gated on the feature,
   and, for a preset of its own, in `Preset::detect`. The theme watcher picks its backend by desktop too,
   in `linux_backend()` in `native-theme/src/watch/mod.rs`, whose wildcard arm
   leaves a desktop it does not name unwatched.
5. **Tests:** Add the reader's fixtures and their snapshots, and tests for the
   reader.
6. **CI:** Add the platform to the CI matrix in `.github/workflows/ci.yml` if
   a runner is available.
